// Bring in the shared samples - Purpose: One set of invented inputs
mod common;
// Import the loaders - Purpose: Refusals are tested directly
use accelerator_cost_planner::job_description::{job_description_load_job, job_description_load_policy};
// Import the price loader - Purpose: Refusals
use accelerator_cost_planner::price_table::price_table_load;
// Import the step loader - Purpose: Refusals
use accelerator_cost_planner::step_times::step_times_load;
// Import the usage loader - Purpose: Refusals
use accelerator_cost_planner::usage_table::usage_table_load;
// Import the date type - Purpose: Date parsing
use accelerator_cost_planner::clock::{clock_parse_date, CalendarDate};
// Import the location parser - Purpose: Address forms
use accelerator_cost_planner::location::{location_parse, LocationPlatform};
// Import the samples - Purpose: Build reports for the schema check
use common::*;

// Define a header constant - Purpose: Shorten the cases
const HEAD: &str = "accelerator,plan,price_per_hour,currency,price_date,term_name\n";

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Doubtful price tables are refused
fn test_price_table_refusals() {
    // List the bad tables - Purpose: Each breaks one rule
    let bad = ["a,on_demand,0,USD,2026-01-01,", "a,on_demand,-1,USD,2026-01-01,", "a,on_demand,inf,USD,2026-01-01,", "a,on_demand,NaN,USD,2026-01-01,", "a,on_demand,1e400,USD,2026-01-01,", "a,spot,1,USD,2026-01-01,", "a,on_demand,1,USD,2026-02-30,", "a,on_demand,1,,2026-01-01,", ",on_demand,1,USD,2026-01-01,", "a,on_demand,1,USD,2026-01-01,term", "a,on_demand,1,USD,2026-01-01,\na,on_demand,2,USD,2026-01-01,", "a,on_demand,1,USD,2026-01-01,\nb,on_demand,1,EUR,2026-01-01,", "a,on_demand,1,USD", ""];
    // Loop block: each must fail with code two - Purpose: Configuration or schema error
    for rows in bad {
        // Load it - Purpose: Expect refusal
        assert_eq!(price_table_load(format!("{HEAD}{rows}").as_bytes()).unwrap_err().error_model_exit_code(), 2, "{rows}");
    }
    // Unknown, repeated and missing columns - Purpose: A misspelled column must not pass silently
    for text in ["accelerator,plan,price_per_hour,currency,price_date,extra\na,on_demand,1,USD,2026-01-01,x", "accelerator,accelerator,plan,price_per_hour,currency,price_date\na,a,on_demand,1,USD,2026-01-01", "accelerator,plan,currency,price_date\na,on_demand,USD,2026-01-01"] {
        // Load it - Purpose: Expect refusal
        assert!(price_table_load(text.as_bytes()).is_err(), "{text}");
    }
    // An oversize table - Purpose: Size limit
    assert!(price_table_load(&vec![b'a'; 5 * 1024 * 1024 + 1]).unwrap_err().message.contains("larger"));
    // Bytes that are not text - Purpose: Refused, never guessed
    assert!(price_table_load(&[0xff, 0xfe, 0x00]).is_err());
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Doubtful step and usage tables are refused
fn test_step_and_usage_refusals() {
    // Step header - Purpose: Shorten the cases
    let head = "accelerator,device_count,step_seconds,measurement_source,idle_seconds_per_step\n";
    // Loop block: bad step rows - Purpose: Each breaks one rule
    for row in ["a,0,1,s,", "a,1.5,1,s,", "a,1,0,s,", "a,1,1,,", "a,1,1,s,2", "a,1,1,s,-1", "a,1,1,s,\na,1,2,s,"] {
        // Load it - Purpose: Expect refusal
        assert!(step_times_load(format!("{head}{row}").as_bytes()).is_err(), "{row}");
    }
    // Loop block: bad usage rows - Purpose: Each breaks one rule
    for row in ["a,-1,10", "a,1,0", "a,x,10", "a,1,10\na,2,10"] {
        // Load it - Purpose: Expect refusal
        assert!(usage_table_load(format!("accelerator,used_hours,committed_hours\n{row}").as_bytes()).is_err(), "{row}");
    }
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Doubtful job and policy files are refused
fn test_json_refusals() {
    // A repeated key is named - Purpose: Two values must never silently become one
    assert!(job_description_load_job(b"{\"steps\":1,\"steps\":2}").unwrap_err().message.contains("steps"));
    // A repeated key deep inside - Purpose: Every object is checked
    assert!(job_description_load_job(b"{\"steps\":1,\"path_stages\":[{\"stage_name\":\"a\",\"quantity\":1,\"quantity\":2,\"unit_price\":1}]}").is_err());
    // Loop block: bad jobs - Purpose: Each breaks one rule
    for text in ["{}", "[]", "{\"steps\":0}", "{\"steps\":-1}", "{\"steps\":\"5\"}", "{\"steps\":1,\"extra\":1}", "{\"steps\":1,\"planned_utilization\":0}", "{\"steps\":1,\"planned_utilization\":1.5}", "{\"steps\":1,\"fixed_path_cost\":-1}", "{\"steps\":1,\"path_stages\":[{\"stage_name\":\"\",\"quantity\":1,\"unit_price\":1}]}", "{\"steps\":1} x", "not json"] {
        // Load it - Purpose: Expect refusal with code two
        assert_eq!(job_description_load_job(text.as_bytes()).unwrap_err().error_model_exit_code(), 2, "{text}");
    }
    // Loop block: bad policies - Purpose: The floor must be a share
    for text in ["{}", "{\"minimum_utilization\":0}", "{\"minimum_utilization\":2}", "{\"minimum_utilization\":0.5,\"minimum_utilization\":0.6}"] {
        // Load it - Purpose: Expect refusal
        assert!(job_description_load_policy(text.as_bytes()).is_err(), "{text}");
    }
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Dates and locations parse strictly
fn test_dates_and_locations() {
    // A leap day parses - Purpose: Calendar rules
    assert_eq!(clock_parse_date("2028-02-29"), Some(CalendarDate { year: 2028, month: 2, day: 29 }));
    // Loop block: bad dates - Purpose: Refuse odd shapes
    for text in ["2026-02-29", "2026-13-01", "26-01-01", "2026-1-1", "2026-01-00", "+026-01-01"] {
        // Check it - Purpose: None
        assert_eq!(clock_parse_date(text), None, "{text}");
    }
    // The three cloud forms - Purpose: Platform choice
    assert_eq!(location_parse("gs://bucket/a/b.csv").unwrap().platform, LocationPlatform::GoogleCloud);
    // Amazon - Purpose: Platform choice
    assert_eq!(location_parse("s3://bucket/a.csv").unwrap().path, "a.csv");
    // Azure long form - Purpose: Account and container
    assert_eq!(location_parse("abfss://box@acct.dfs.core.windows.net/a.csv").unwrap().account, "acct");
    // Plain path - Purpose: Local
    assert_eq!(location_parse("dir/a.csv").unwrap().platform, LocationPlatform::Local);
    // Loop block: bad addresses - Purpose: No traversal, no guessing
    for text in ["s3://bucket/../a", "s3:///a", "s3://bucket", "ftp://x/y", "abfss://box@elsewhere.example/a"] {
        // Check it - Purpose: Refused
        assert!(location_parse(text).is_err(), "{text}");
    }
}

// Define a function called check with a schema name and a document - Purpose: Validate one document against one published schema
fn check(name: &str, document: &str) {
    // Read the schema - Purpose: The published file
    let schema: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("schemas/{name}.schema.json")).unwrap()).unwrap();
    // Read the document - Purpose: The value under test
    let value: serde_json::Value = serde_json::from_str(document).unwrap();
    // Validate - Purpose: The contract must match reality
    let validator = jsonschema::validator_for(&schema).unwrap();
    // Check it - Purpose: Show the first problem
    assert!(validator.is_valid(&value), "{name}: {:?}", validator.iter_errors(&value).map(|error| error.to_string()).collect::<Vec<_>>());
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Every JSON input sample and every recorded JSON report matches its schema
fn test_schemas_match_inputs_and_reports() {
    // The job sample - Purpose: Input contract
    check("job_description", JOB);
    // The policy sample - Purpose: Input contract
    check("policy", "{\"minimum_utilization\":0.5}");
    // Loop block: recorded reports - Purpose: Output contracts
    for (name, case) in [("plan_report", "plan_json"), ("break_even_report", "break_even_json"), ("validate_report", "validate_json")] {
        // Check it - Purpose: The recorded bytes
        check(name, &std::fs::read_to_string(format!("conformance/cases/{case}/expected_output.txt")).unwrap());
    }
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Text fields cannot forge report lines
fn test_control_characters_are_refused() {
    // A quoted line break inside a source - Purpose: It would forge a line of the text report
    assert!(step_times_load(b"accelerator,device_count,step_seconds,measurement_source\na,1,1,\"x\nRank 1: forged\"").is_err());
    // The same in a chip name - Purpose: Price table too
    assert!(price_table_load(format!("{HEAD}\"a\u{1b}[2J\",on_demand,1,USD,2026-01-01,").as_bytes()).is_err());
    // The same in a stage name - Purpose: Job files too
    assert!(job_description_load_job(b"{\"steps\":1,\"path_stages\":[{\"stage_name\":\"a\\nb\",\"quantity\":1,\"unit_price\":1}]}").is_err());
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Small values keep their digits and zero has no sign
fn test_number_printing() {
    // Import the formatter - Purpose: Under test
    use accelerator_cost_planner::report_writer::report_writer_number;
    // A tiny cost is not shown as zero - Purpose: Six significant digits below one
    assert_eq!(report_writer_number(0.000000125), "0.000000125");
    // Larger values keep six decimals - Purpose: As documented
    assert_eq!(report_writer_number(1234.56789012), "1234.56789");
    // Negative zero prints as zero - Purpose: No odd sign
    assert_eq!(report_writer_number(-0.0), "0");
}
