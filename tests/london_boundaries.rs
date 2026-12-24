// Bring in the shared samples - Purpose: One set of invented inputs
mod common;
// Import the clock seam - Purpose: Replaced by a stand-in
use accelerator_cost_planner::clock::{CalendarDate, Clock};
// Import the program entry - Purpose: The unit under test
use accelerator_cost_planner::command_line::command_line_execute;
// Import the error helper and result - Purpose: The stand-in fails like a real store
use accelerator_cost_planner::error_model::{error_model_location, Outcome};
// Import the storage seam - Purpose: Replaced by a stand-in
use accelerator_cost_planner::storage_adapter::StorageAdapter;
// Import the samples - Purpose: Serve them from memory
use common::*;
// Import interior mutability - Purpose: Record the calls
use std::cell::RefCell;

// Define the stand-in store - Purpose: Records every call and serves text from memory
#[derive(Default)]
// Define the structure - Purpose: Calls and written bytes
struct RecordingStorage {
    // Field holding the calls - Purpose: Check the conversation
    calls: RefCell<Vec<String>>,
}

// Implement the seam - Purpose: Behave like a store
impl StorageAdapter for RecordingStorage {
    // Define reading - Purpose: Serve the samples by name
    fn storage_adapter_read_bytes(&self, location: &str) -> Outcome<Vec<u8>> {
        // Record the call - Purpose: Interaction check
        self.calls.borrow_mut().push(format!("read {location}"));
        // Choose the text - Purpose: One per name
        let text = match location { "prices" => PRICES, "steps" => STEPS, "job" => JOB, "usage" => USAGE, _ => return Err(error_model_location("cannot read it")) };
        // Return the bytes - Purpose: Hand them over
        Ok(text.as_bytes().to_vec())
    }
    // Define writing - Purpose: Record the write
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Record the call with its size - Purpose: Interaction check
        self.calls.borrow_mut().push(format!("write {location} {}", bytes.len() > 100));
        // Succeed - Purpose: Nothing is stored
        Ok(())
    }
}

// Define the stand-in clock - Purpose: Count how often the date is asked
struct CountingClock(RefCell<u32>);

// Implement the seam - Purpose: Behave like a clock
impl Clock for CountingClock {
    // Define today - Purpose: A fixed far date
    fn clock_today(&self) -> CalendarDate {
        // Count the call - Purpose: Interaction check
        *self.0.borrow_mut() += 1;
        // Return the date - Purpose: Old enough to make prices stale
        CalendarDate { year: 2027, month: 6, day: 1 }
    }
}

// Define a function called run with arguments and stand-ins - Purpose: Call the program and capture both streams
fn run(arguments: &str, storage: &RecordingStorage, clock: &CountingClock) -> (i32, String, String) {
    // Split the arguments - Purpose: No sample argument holds a blank
    let list: Vec<String> = format!("accelerator_cost_planner {arguments}").split(' ').map(String::from).collect();
    // Make the buffers - Purpose: Stand-in streams
    let (mut output, mut errors) = (Vec::new(), Vec::new());
    // Run - Purpose: The unit under test
    let code = command_line_execute(&list, storage, clock, &mut output, &mut errors);
    // Return everything - Purpose: For the checks
    (code, String::from_utf8(output).unwrap(), String::from_utf8(errors).unwrap())
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: The plan command reads each input once, asks the clock once and writes to the named place
fn test_plan_talks_to_storage_and_clock() {
    // Make the stand-ins - Purpose: Fresh records
    let (storage, clock) = (RecordingStorage::default(), CountingClock(RefCell::new(0)));
    // Run with an output location - Purpose: Exercise the write
    let (code, output, _) = run("plan --price_table prices --step_times steps --job job --out report", &storage, &clock);
    // Check the conversation - Purpose: Order and count
    assert_eq!(*storage.calls.borrow(), ["read prices", "read steps", "read job", "write report true"]);
    // Check the rest - Purpose: One clock call, nothing printed
    assert_eq!((code, output.as_str(), *clock.0.borrow()), (0, "", 1));
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: A given report date means the clock is never asked
fn test_report_date_replaces_the_clock() {
    // Make the stand-ins - Purpose: Fresh records
    let (storage, clock) = (RecordingStorage::default(), CountingClock(RefCell::new(0)));
    // Run with a date - Purpose: No clock needed
    let (code, output, _) = run("break_even --price_table prices --usage usage --report_date 2026-12-24", &storage, &clock);
    // Check - Purpose: Fresh prices and no clock call
    assert!(code == 0 && *clock.0.borrow() == 0 && output.contains("\"stale\": false"));
    // Without a date the clock decides - Purpose: The stand-in date makes prices stale
    assert!(run("break_even --price_table prices --usage usage", &storage, &clock).1.contains("\"stale\": true"));
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Exit codes for unreadable input, bad usage, bad date and help
fn test_exit_codes_at_the_boundary() {
    // Make the stand-ins - Purpose: Fresh records
    let (storage, clock) = (RecordingStorage::default(), CountingClock(RefCell::new(0)));
    // Unreadable input - Purpose: Three, with a JSON error on the error stream
    let (code, _, errors) = run("validate --price_table absent", &storage, &clock);
    // Check - Purpose: Code and message
    assert!(code == 3 && errors.contains("location_error"));
    // Missing argument - Purpose: Two
    assert_eq!(run("plan --price_table prices", &storage, &clock).0, 2);
    // Bad date - Purpose: Two
    assert_eq!(run("validate --price_table prices --report_date yesterday", &storage, &clock).0, 2);
    // Help - Purpose: Zero
    assert_eq!(run("--help", &storage, &clock).0, 0);
}
