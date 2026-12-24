// Declare the break-even module - Purpose: Compare the two payment plans
pub mod break_even;
// Declare the clock module - Purpose: Hide where today's date comes from
pub mod clock;
// Apply the attribute below to the next item - Purpose: Cloud code exists only in the cloud build
#[cfg(feature = "cloud_storage")]
// Declare the cloud storage module - Purpose: Serve the three cloud address forms
pub mod cloud_storage;
// Declare the command line module - Purpose: Parse arguments and run commands
pub mod command_line;
// Declare the table reader module - Purpose: Read strict comma-separated values
pub mod comma_separated_values;
// Declare the cost plan module - Purpose: Price and rank each choice
pub mod cost_plan;
// Declare the error module - Purpose: One vocabulary of failures
pub mod error_model;
// Declare the job module - Purpose: Load job and policy files
pub mod job_description;
// Declare the location module - Purpose: Tell local paths from cloud addresses
pub mod location;
// Declare the price table module - Purpose: Load the user's prices
pub mod price_table;
// Declare the report writer module - Purpose: Turn results into bytes
pub mod report_writer;
// Declare the step time module - Purpose: Load the measurements
pub mod step_times;
// Declare the storage module - Purpose: The seam for reading and writing
pub mod storage_adapter;
// Declare the strict reader module - Purpose: Refuse repeated JSON keys
pub mod strict_json;
// Declare the usage module - Purpose: Load measured use of commitments
pub mod usage_table;
