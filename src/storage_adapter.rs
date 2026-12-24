// Import the size limit - Purpose: Never read more than allowed
use crate::comma_separated_values::MAXIMUM_INPUT_BYTES;
// Import the error helper - Purpose: Failures are location errors
use crate::error_model::{error_model_location, Outcome};
// Import the address parser - Purpose: Cloud addresses are refused here
use crate::location::{location_parse, LocationPlatform};
// Import reading - Purpose: Bounded reads
use std::io::Read;

// Define the storage seam - Purpose: Tests and clouds plug in here
pub trait StorageAdapter {
    // Declare reading - Purpose: At most one byte past the limit is returned
    fn storage_adapter_read_bytes(&self, location: &str) -> Outcome<Vec<u8>>;
    // Declare writing - Purpose: Store a report
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()>;
}

// Define local storage - Purpose: The open source path
pub struct LocalStorage;

// Define a function called storage_adapter_require_local - Purpose: Say plainly that cloud support is not built
fn storage_adapter_require_local(location: &str) -> Outcome<()> {
    // Parse the address - Purpose: Learn the platform
    if location_parse(location)?.platform == LocationPlatform::Local {
        // Accept - Purpose: A plain path
        return Ok(());
    }
    // Refuse - Purpose: Name the feature
    Err(error_model_location(&format!("the location {location} needs a build with the feature cloud_storage")))
}

// Implement the seam locally - Purpose: Ordinary files
impl StorageAdapter for LocalStorage {
    // Define reading - Purpose: Bounded
    fn storage_adapter_read_bytes(&self, location: &str) -> Outcome<Vec<u8>> {
        // Refuse cloud addresses - Purpose: Local only
        storage_adapter_require_local(location)?;
        // Build the failure message - Purpose: Name the file and reason
        let fail = |error: std::io::Error| error_model_location(&format!("cannot read {location}: {}", error.kind()));
        // Prepare the buffer - Purpose: Collect the bytes
        let mut bytes = Vec::new();
        // Read up to one byte past the limit - Purpose: The loader then refuses it, and endless files cannot fill memory
        std::fs::File::open(location).map_err(fail)?.take(MAXIMUM_INPUT_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(fail)?;
        // Return the bytes - Purpose: Hand them over
        Ok(bytes)
    }
    // Define writing - Purpose: Whole file
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Refuse cloud addresses - Purpose: Local only
        storage_adapter_require_local(location)?;
        // Write the file - Purpose: Report failures with the reason
        std::fs::write(location, bytes).map_err(|error| error_model_location(&format!("cannot write {location}: {}", error.kind())))
    }
}
