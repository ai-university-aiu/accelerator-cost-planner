// Import the clock seam - Purpose: Cases carry their own date, so the clock is fixed
use accelerator_cost_planner::clock::{CalendarDate, FixedClock};
// Import the program entry - Purpose: Replay through the real command line code
use accelerator_cost_planner::command_line::command_line_execute;
// Import local storage - Purpose: Cases read committed files
use accelerator_cost_planner::storage_adapter::LocalStorage;

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Every case reproduces its bytes and exit code
fn test_conformance_suite_replays_byte_for_byte() {
    // List the cases - Purpose: Each folder is one case
    let mut cases: Vec<std::path::PathBuf> = std::fs::read_dir("conformance/cases").unwrap().map(|entry| entry.unwrap().path()).collect();
    // Sort them - Purpose: Stable order
    cases.sort();
    // Demand a real suite - Purpose: An empty suite proves nothing
    assert!(cases.len() >= 9, "the conformance suite holds at least nine cases");
    // Loop block: replay each case - Purpose: The whole suite
    for case in &cases {
        // Read the arguments - Purpose: One per line
        let arguments: Vec<String> = std::iter::once("accelerator_cost_planner".to_string()).chain(std::fs::read_to_string(case.join("arguments.txt")).unwrap().lines().map(String::from)).collect();
        // Make the buffers - Purpose: Capture both streams
        let (mut output, mut errors) = (Vec::new(), Vec::new());
        // Run - Purpose: The real program code
        let code = command_line_execute(&arguments, &LocalStorage, &FixedClock(CalendarDate { year: 2026, month: 12, day: 24 }), &mut output, &mut errors);
        // Join the streams - Purpose: Failing cases record the error stream
        output.extend(errors);
        // Compare bytes - Purpose: Byte exact
        assert_eq!(String::from_utf8_lossy(&output), std::fs::read_to_string(case.join("expected_output.txt")).unwrap(), "{}", case.display());
        // Compare the code - Purpose: As recorded
        assert_eq!(code.to_string(), std::fs::read_to_string(case.join("expected_exit_code.txt")).unwrap().trim(), "{}", case.display());
    }
}
