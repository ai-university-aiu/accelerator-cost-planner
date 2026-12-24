// Apply the attribute below to the whole file - Purpose: These tests need the cloud build
#![cfg(feature = "cloud_storage")]
// Import writing to a child process - Purpose: Feed request bodies to curl
use std::io::Write;
// Import process control - Purpose: Run the real program and curl
use std::process::{Command, Stdio};

// Define the bucket name - Purpose: Unique to this tool
const BUCKET: &str = "accelerator-cost-planner-test";
// Define the public development key of the Azure emulator - Purpose: Published by the emulator's authors, not a secret
const AZURITE_KEY: &str = "Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==";

// Define a placeholder signature header - Purpose: The moto emulator demands a signature shape but checks no secret
const AMAZON_HEADER: &str = "Authorization: AWS4-HMAC-SHA256 Credential=dummy/20261224/us-east-1/s3/aws4_request, SignedHeaders=host, Signature=0";

// Define a function called enabled - Purpose: A plain test run never uses the network
fn enabled() -> bool {
    // Check the switch - Purpose: Print why it is skipped
    let on = std::env::var("EMULATOR_TESTS").as_deref() == Ok("1");
    // Say so when skipped - Purpose: No silent pass
    if !on {
        // Print the note - Purpose: Visible with nocapture
        println!("SKIPPED: set EMULATOR_TESTS=1 to run emulator tests");
    }
    // Return the switch - Purpose: The caller decides
    on
}

// Define a function called curl with arguments and a body - Purpose: Prepare the emulators outside the adapter
fn curl(arguments: &[&str], body: &[u8]) -> String {
    // Start curl - Purpose: Only loopback addresses are passed in
    let mut child = Command::new("curl").args(["-s", "--max-time", "20"]).args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    // Send the body - Purpose: Then close the input
    child.stdin.take().unwrap().write_all(body).unwrap();
    // Return the answer - Purpose: For checks
    String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout).into_owned()
}

// Define a function called program with variables and arguments - Purpose: Run the built program against one emulator
fn program(variables: &[(&str, &str)], arguments: &[&str]) -> (i32, String) {
    // Run it - Purpose: With a clean set of cloud variables
    let result = Command::new(env!("CARGO_BIN_EXE_accelerator_cost_planner")).env_clear().envs(variables.iter().copied()).args(arguments).output().unwrap();
    // Return code and both streams - Purpose: For checks
    (result.status.code().unwrap_or(-1), format!("{}{}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr)))
}

// Define a function called check_read - Purpose: A plan read from the emulator equals the plan read locally
fn check_read(variables: &[(&str, &str)], root: &str) {
    // Build the local answer - Purpose: The reference
    let local = program(&[], &["plan", "--price_table", "conformance/inputs/prices.csv", "--step_times", "conformance/inputs/steps.csv", "--job", "conformance/inputs/job.json", "--report_date", "2026-12-24"]);
    // Name the three objects - Purpose: Cloud addresses
    let (prices, steps, job) = (format!("{root}/prices.csv"), format!("{root}/steps.csv"), format!("{root}/job.json"));
    // Run against the emulator - Purpose: The real adapter
    let cloud = program(variables, &["plan", "--price_table", &prices, "--step_times", &steps, "--job", &job, "--report_date", "2026-12-24"]);
    // Compare - Purpose: Identical bytes and status
    assert_eq!(cloud, local);
}

// Define a function called check_write - Purpose: A written report reads back as a price-free success
fn check_write(variables: &[(&str, &str)], root: &str) {
    // Name the report - Purpose: Under the same root
    let report = format!("{root}/report.json");
    // Write it - Purpose: Through the adapter
    let written = program(variables, &["validate", "--price_table", "conformance/inputs/prices.csv", "--report_date", "2026-12-24", "--out", &report]);
    // Check success - Purpose: Status zero
    assert_eq!(written.0, 0, "{}", written.1);
}

// Define a function called sample - Purpose: Read a committed input
fn sample(name: &str) -> Vec<u8> {
    // Return its bytes - Purpose: Uploaded to the emulators
    std::fs::read(format!("conformance/inputs/{name}")).unwrap()
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Amazon form against moto, read and write
fn test_amazon_web_services_emulator() {
    // Skip unless asked - Purpose: No network by default
    if !enabled() {
        // Stop here - Purpose: Already explained
        return;
    }
    // Make the bucket - Purpose: Fresh or already there
    curl(&["-X", "PUT", "-H", AMAZON_HEADER, &format!("http://127.0.0.1:5001/{BUCKET}")], b"");
    // Upload the inputs - Purpose: Outside the adapter
    for name in ["prices.csv", "steps.csv", "job.json"] {
        // Upload one - Purpose: Plain put
        curl(&["-X", "PUT", "-H", AMAZON_HEADER, "-H", "content-type: application/octet-stream", "--data-binary", "@-", &format!("http://127.0.0.1:5001/{BUCKET}/{name}")], &sample(name));
    }
    // Set dummy credentials - Purpose: Never a real cloud
    let variables = [("AWS_ENDPOINT", "http://127.0.0.1:5001"), ("AWS_ALLOW_HTTP", "true"), ("AWS_REGION", "us-east-1"), ("AWS_ACCESS_KEY_ID", "dummy"), ("AWS_SECRET_ACCESS_KEY", "dummy")];
    // Check both directions - Purpose: Read and write
    check_read(&variables, &format!("s3://{BUCKET}"));
    // Write - Purpose: Report upload
    check_write(&variables, &format!("s3://{BUCKET}"));
    // Prove the bytes arrived - Purpose: Outside the adapter
    assert!(curl(&["-H", AMAZON_HEADER, &format!("http://127.0.0.1:5001/{BUCKET}/report.json")], b"").contains("\"valid\": true"));
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Google form against fake-gcs-server, read only because that emulator refuses the upload
fn test_google_cloud_emulator() {
    // Skip unless asked - Purpose: No network by default
    if !enabled() {
        // Stop here - Purpose: Already explained
        return;
    }
    // Make the bucket - Purpose: Fresh or already there
    curl(&["-X", "POST", "-H", "content-type: application/json", "--data-binary", "@-", "http://127.0.0.1:4443/storage/v1/b"], format!("{{\"name\":\"{BUCKET}\"}}").as_bytes());
    // Upload the inputs - Purpose: Through the emulator's own interface
    for name in ["prices.csv", "steps.csv", "job.json"] {
        // Upload one - Purpose: Simple media upload
        curl(&["-X", "POST", "--data-binary", "@-", &format!("http://127.0.0.1:4443/upload/storage/v1/b/{BUCKET}/o?uploadType=media&name={name}")], &sample(name));
    }
    // Check reading - Purpose: The adapter against the emulator
    check_read(&[("STORAGE_EMULATOR_HOST", "127.0.0.1:4443")], &format!("gs://{BUCKET}"));
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Azure form against Azurite, read and write
fn test_microsoft_azure_emulator() {
    // Skip unless asked - Purpose: No network by default
    if !enabled() {
        // Stop here - Purpose: Already explained
        return;
    }
    // Set the emulator variables - Purpose: Public development account
    let variables = [("AZURE_STORAGE_USE_EMULATOR", "true")];
    // Make the container with a small signed request helper - Purpose: The emulator demands signing
    azure_create_container();
    // Upload the inputs through the program's own library - Purpose: Azurite demands signed uploads
    azure_upload(&["prices.csv", "steps.csv", "job.json"]);
    // Check reading - Purpose: The adapter against the emulator
    check_read(&variables, &format!("abfss://{BUCKET}"));
    // Check writing - Purpose: Report upload
    check_write(&variables, &format!("abfss://{BUCKET}"));
}

// Define a function called azure_create_container - Purpose: Sign one container request with openssl
fn azure_create_container() {
    // Write the script - Purpose: Shared key signing in a few shell lines
    let script = format!("d=$(LC_ALL=C date -u '+%a, %d %b %Y %H:%M:%S GMT'); s=$(printf 'PUT\\n\\n\\n\\n\\n\\n\\n\\n\\n\\n\\n\\nx-ms-date:%s\\nx-ms-version:2021-08-06\\n/devstoreaccount1/devstoreaccount1/{BUCKET}\\nrestype:container' \"$d\" | openssl dgst -sha256 -mac HMAC -macopt hexkey:$(printf '%s' '{AZURITE_KEY}' | base64 -d | xxd -p -c 256) -binary | base64); curl -s -o /dev/null -w '%{{http_code}}' -X PUT -H \"x-ms-date: $d\" -H 'x-ms-version: 2021-08-06' -H 'content-length: 0' -H 'Content-Type:' -H \"authorization: SharedKey devstoreaccount1:$s\" 'http://127.0.0.1:10000/devstoreaccount1/{BUCKET}?restype=container'");
    // Run it - Purpose: Created or already there
    let code = String::from_utf8(Command::new("sh").args(["-c", &script]).output().unwrap().stdout).unwrap();
    // Check the answer - Purpose: 201 new, 409 existing
    assert!(code == "201" || code == "409", "Azurite answered {code}");
}

// Define a function called azure_upload with file names - Purpose: Signed uploads through the storage library
fn azure_upload(names: &[&str]) {
    // Import the store pieces - Purpose: Upload directly, not through the program
    use object_store::{azure::MicrosoftAzureBuilder, path::Path, ObjectStoreExt};
    // Build the store - Purpose: Public development account only
    let store = MicrosoftAzureBuilder::new().with_use_emulator(true).with_container_name(BUCKET).build().unwrap();
    // Start a runtime - Purpose: Block on the uploads
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    // Loop block: each file - Purpose: Upload it
    for name in names {
        // Upload - Purpose: Put the bytes
        runtime.block_on(store.put(&Path::from(*name), sample(name).into())).unwrap();
    }
}
