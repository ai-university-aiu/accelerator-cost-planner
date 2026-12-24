// Import the size limit - Purpose: Refuse large objects before downloading
use crate::comma_separated_values::MAXIMUM_INPUT_BYTES;
// Import the error helper - Purpose: Failures are location errors
use crate::error_model::{error_model_location, Outcome};
// Import address parsing - Purpose: Split cloud addresses
use crate::location::{location_parse, LocationPlatform, ParsedLocation};
// Import the seam and local storage - Purpose: Local paths behave as before
use crate::storage_adapter::{LocalStorage, StorageAdapter};
// Import the three builders - Purpose: The only vendor-aware code in the crate
use object_store::{aws::AmazonS3Builder, azure::MicrosoftAzureBuilder, gcp::GoogleCloudStorageBuilder};
// Import the common store interface - Purpose: One shape for all three
use object_store::{path::Path as ObjectPath, ObjectStore, ObjectStoreExt};
// Import shared ownership - Purpose: Stores are shared
use std::sync::Arc;

// Define the store seam - Purpose: Tests replace the real platforms
pub trait CloudStoreFactory {
    // Declare opening - Purpose: One store per container
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>>;
}

// Define the real factory - Purpose: Standard credential search of each platform
pub struct EnvironmentStoreFactory;

// Define a function called cloud_storage_google_builder - Purpose: Honor the standard emulator variable
fn cloud_storage_google_builder() -> GoogleCloudStorageBuilder {
    // Start from the environment - Purpose: Standard credentials
    let builder = GoogleCloudStorageBuilder::from_env();
    // Read the emulator variable - Purpose: For local look-alikes only
    let host = std::env::var("STORAGE_EMULATOR_HOST").unwrap_or_default();
    // Use the real service when unset - Purpose: Normal operation
    if host.trim().is_empty() {
        // Return unchanged - Purpose: Real credentials
        return builder;
    }
    // Add a scheme when missing - Purpose: A bare host and port is allowed
    let base = if host.contains("://") { host.trim().to_string() } else { format!("http://{}", host.trim()) };
    // Make a placeholder credential - Purpose: Not a secret, and stops any search for a real one
    let placeholder = Arc::new(object_store::StaticCredentialProvider::new(object_store::gcp::GcpCredential { bearer: "local-emulator-placeholder".to_string() }));
    // Point at the emulator - Purpose: Unsigned requests
    builder.with_base_url(&base).with_skip_signature(true).with_credentials(placeholder)
}

// Implement the real factory - Purpose: Choose by scheme
impl CloudStoreFactory for EnvironmentStoreFactory {
    // Define opening - Purpose: One arm per platform
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> {
        // Name the container - Purpose: Used by every arm
        let container = location.container.as_str();
        // Build the store - Purpose: Error text is not copied because it could name a credential file
        let built: object_store::Result<Arc<dyn ObjectStore>> = match location.platform {
            // Google - Purpose: gs addresses
            LocationPlatform::GoogleCloud => cloud_storage_google_builder().with_bucket_name(container).build().map(|store| Arc::new(store) as _),
            // Amazon - Purpose: s3 addresses
            LocationPlatform::AmazonWebServices => AmazonS3Builder::from_env().with_bucket_name(container).build().map(|store| Arc::new(store) as _),
            // Azure - Purpose: abfss addresses, with the account when named
            LocationPlatform::MicrosoftAzure => {
                // Add the container - Purpose: Always named
                let builder = MicrosoftAzureBuilder::from_env().with_container_name(container);
                // Add the account when the address names it - Purpose: It wins over the variable
                let builder = if location.account.is_empty() { builder } else { builder.with_account(&location.account) };
                // Build - Purpose: Same handling
                builder.build().map(|store| Arc::new(store) as _)
            }
            // Local paths never reach here - Purpose: Defensive answer
            LocationPlatform::Local => return Err(error_model_location("a local path was given to a cloud store factory")),
        };
        // Report setup failures safely - Purpose: Name only the container
        built.map_err(|_| error_model_location(&format!("the store for {container} could not be set up; check the standard credentials and settings")))
    }
}

// Define the combined adapter - Purpose: Local paths and all three clouds
pub struct CloudStorage<F: CloudStoreFactory> {
    // Hold the factory - Purpose: Where stores come from
    pub factory: F,
}

// Define a function called cloud_storage_reason - Purpose: Explain failures without copying text that might carry secrets
fn cloud_storage_reason(error: &object_store::Error) -> &'static str {
    // Choose by kind - Purpose: Three plain reasons
    match error {
        // Missing object - Purpose: Common case
        object_store::Error::NotFound { .. } => "the object was not found",
        // Refused access - Purpose: Check credentials
        object_store::Error::PermissionDenied { .. } | object_store::Error::Unauthenticated { .. } => "access was denied or credentials are missing",
        // Anything else - Purpose: Unreachable or refused
        _ => "the store could not be reached or refused the request",
    }
}

// Attach helpers - Purpose: Share the preparation
impl<F: CloudStoreFactory> CloudStorage<F> {
    // Define a function called cloud_storage_prepare - Purpose: Runtime, store and object path for one address
    fn cloud_storage_prepare(&self, parsed: &ParsedLocation) -> Outcome<(tokio::runtime::Runtime, Arc<dyn ObjectStore>, ObjectPath)> {
        // Start a small runtime - Purpose: Turn asynchronous calls into ordinary ones
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|_| error_model_location("the runtime for cloud storage could not be started"))?;
        // Open the store - Purpose: Ask the factory
        let store = self.factory.cloud_storage_open_store(parsed)?;
        // Parse the object path - Purpose: The store rejects odd characters
        let path = ObjectPath::parse(&parsed.path).map_err(|_| error_model_location("the object path cannot be accepted by the store"))?;
        // Return all three - Purpose: Ready to call
        Ok((runtime, store, path))
    }
}

// Implement the seam - Purpose: Serve every address form
impl<F: CloudStoreFactory> StorageAdapter for CloudStorage<F> {
    // Define reading - Purpose: One bounded object
    fn storage_adapter_read_bytes(&self, location: &str) -> Outcome<Vec<u8>> {
        // Parse the address - Purpose: Learn the platform
        let parsed = location_parse(location)?;
        // Handle local paths as before - Purpose: Unchanged behaviour
        if parsed.platform == LocationPlatform::Local {
            // Delegate - Purpose: Ordinary files
            return LocalStorage.storage_adapter_read_bytes(location);
        }
        // Prepare the call - Purpose: Runtime, store, path
        let (runtime, store, path) = self.cloud_storage_prepare(&parsed)?;
        // Explain failures - Purpose: Name the address
        let fail = |error: object_store::Error| error_model_location(&format!("cannot read {location}: {}", cloud_storage_reason(&error)));
        // Fetch with a size check before the body - Purpose: Large objects are never downloaded
        runtime.block_on(async {
            // Ask for the object - Purpose: The answer carries the size
            let answer = store.get(&path).await.map_err(fail)?;
            // Refuse large objects - Purpose: Size limit
            if answer.meta.size > MAXIMUM_INPUT_BYTES as u64 {
                // Report it - Purpose: Unreadable under the limit
                return Err(error_model_location(&format!("{location} is larger than {MAXIMUM_INPUT_BYTES} bytes")));
            }
            // Read the body - Purpose: Whole object
            answer.bytes().await.map(|bytes| bytes.to_vec()).map_err(fail)
        })
    }
    // Define writing - Purpose: One object
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Parse the address - Purpose: Learn the platform
        let parsed = location_parse(location)?;
        // Handle local paths as before - Purpose: Unchanged behaviour
        if parsed.platform == LocationPlatform::Local {
            // Delegate - Purpose: Ordinary files
            return LocalStorage.storage_adapter_write_bytes(location, bytes);
        }
        // Prepare the call - Purpose: Runtime, store, path
        let (runtime, store, path) = self.cloud_storage_prepare(&parsed)?;
        // Put the bytes - Purpose: Name the address on failure
        runtime.block_on(store.put(&path, bytes.to_vec().into())).map(|_| ()).map_err(|error| error_model_location(&format!("cannot write {location}: {}", cloud_storage_reason(&error))))
    }
}
