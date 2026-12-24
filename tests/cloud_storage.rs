// Apply the attribute below to the whole file - Purpose: These tests need the cloud build
#![cfg(feature = "cloud_storage")]
// Import the adapter pieces - Purpose: Under test
use accelerator_cost_planner::cloud_storage::{CloudStorage, CloudStoreFactory};
// Import the error result - Purpose: The stand-in answers like the real factory
use accelerator_cost_planner::error_model::Outcome;
// Import the parsed address - Purpose: Recorded by the stand-in
use accelerator_cost_planner::location::ParsedLocation;
// Import the seam - Purpose: Call it
use accelerator_cost_planner::storage_adapter::StorageAdapter;
// Import the in-memory store - Purpose: Stands in for every platform
use object_store::{memory::InMemory, ObjectStore};
// Import shared ownership and locking - Purpose: Share the store and record calls
use std::sync::{Arc, Mutex};

// Define the stand-in factory - Purpose: One memory store, recording which container was asked for
struct MemoryFactory {
    // Hold the store - Purpose: Shared between calls
    store: Arc<InMemory>,
    // Hold the asked containers - Purpose: Interaction check
    asked: Mutex<Vec<String>>,
}

// Implement the seam - Purpose: Serve the memory store
impl CloudStoreFactory for MemoryFactory {
    // Define opening - Purpose: Record and return
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> {
        // Record the container - Purpose: Check it later
        self.asked.lock().unwrap().push(location.container.clone());
        // Return the store - Purpose: The same one each time
        Ok(self.store.clone())
    }
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: All three address forms round trip, and failures are location errors
fn test_three_address_forms_round_trip() {
    // Build the adapter - Purpose: With the stand-in
    let storage = CloudStorage { factory: MemoryFactory { store: Arc::new(InMemory::new()), asked: Mutex::new(Vec::new()) } };
    // Loop block: each form - Purpose: Write then read
    for address in ["gs://box/a/g.csv", "s3://box/a/s.csv", "abfss://box@acct.dfs.core.windows.net/a/z.csv"] {
        // Write - Purpose: Store bytes
        storage.storage_adapter_write_bytes(address, b"abc").unwrap();
        // Read - Purpose: Same bytes
        assert_eq!(storage.storage_adapter_read_bytes(address).unwrap(), b"abc");
    }
    // The factory saw each container - Purpose: Interaction check
    assert_eq!(storage.factory.asked.lock().unwrap().len(), 6);
    // A missing object - Purpose: Status three
    assert_eq!(storage.storage_adapter_read_bytes("s3://box/absent").unwrap_err().error_model_exit_code(), 3);
    // An oversize object - Purpose: Refused before use
    storage.storage_adapter_write_bytes("s3://box/big", &vec![b'a'; 5 * 1024 * 1024 + 1]).unwrap();
    // Read it - Purpose: Refused
    assert!(storage.storage_adapter_read_bytes("s3://box/big").unwrap_err().message.contains("larger"));
    // A local path still works - Purpose: Unchanged behaviour
    assert!(!storage.storage_adapter_read_bytes("conformance/inputs/prices.csv").unwrap().is_empty());
}
