// Import the clock - Purpose: The real date
use accelerator_cost_planner::clock::SystemClock;
// Import the program door - Purpose: All logic lives in the library
use accelerator_cost_planner::command_line::command_line_execute;

// Define the entry point - Purpose: Wire real parts together
fn main() {
    // Collect the arguments - Purpose: Text that is not Unicode is replaced and then fails to open
    let arguments: Vec<String> = std::env::args_os().map(|argument| argument.to_string_lossy().into_owned()).collect();
    // Apply the attribute below to the next item - Purpose: The default build is local only
    #[cfg(not(feature = "cloud_storage"))]
    // Use local files - Purpose: No network
    let storage = accelerator_cost_planner::storage_adapter::LocalStorage;
    // Apply the attribute below to the next item - Purpose: The cloud build adds three address forms
    #[cfg(feature = "cloud_storage")]
    // Use the combined adapter - Purpose: Local plus clouds
    let storage = accelerator_cost_planner::cloud_storage::CloudStorage { factory: accelerator_cost_planner::cloud_storage::EnvironmentStoreFactory };
    // Run and turn a crash into the internal error status - Purpose: Exit code four
    let code = std::panic::catch_unwind(|| command_line_execute(&arguments, &storage, &SystemClock, &mut std::io::stdout(), &mut std::io::stderr())).unwrap_or(4);
    // Leave with the status - Purpose: The documented exit code
    std::process::exit(code);
}
