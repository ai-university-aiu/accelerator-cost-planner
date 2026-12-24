// Import the table reader - Purpose: Strict reading
use crate::comma_separated_values::{comma_separated_values_number, comma_separated_values_read, comma_separated_values_text};
// Import the error helper - Purpose: Refusals are schema errors
use crate::error_model::{error_model_schema, Outcome};
// Import the ordered set - Purpose: Find repeated rows
use std::collections::BTreeSet;

// Derive cloning and printing - Purpose: Rows are copied into options
#[derive(Clone, Debug)]
// Define one measurement - Purpose: How long a step took on a number of chips
pub struct StepRow {
    // Hold the chip name - Purpose: Joins to the prices
    pub accelerator: String,
    // Hold the chip count - Purpose: The count used in the measurement
    pub device_count: u64,
    // Hold the step time - Purpose: Seconds per step
    pub step_seconds: f64,
    // Hold the waiting time - Purpose: Absent when not measured
    pub idle_seconds_per_step: Option<f64>,
    // Hold the source - Purpose: Restated in the report
    pub measurement_source: String,
}

// Define a function called step_times_load - Purpose: Check every measurement
pub fn step_times_load(bytes: &[u8]) -> Outcome<Vec<StepRow>> {
    // Name the table - Purpose: Error messages
    let what = "step time table";
    // Read the rows - Purpose: Strict header
    let records = comma_separated_values_read(bytes, what, &["accelerator", "device_count", "step_seconds", "measurement_source"], &["idle_seconds_per_step"])?;
    // Start the collections - Purpose: Rows and repeats
    let (mut rows, mut keys) = (Vec::new(), BTreeSet::new());
    // Check each row - Purpose: Values
    for record in &records {
        // Read the chip count - Purpose: A whole number from one to a million
        let device_count = comma_separated_values_text(record, "device_count", what)?.parse::<u64>().ok().filter(|count| (1..=1_000_000).contains(count)).ok_or_else(|| error_model_schema("the step time table needs a whole device_count from 1 to 1000000"))?;
        // Read the step time - Purpose: Above zero
        let step_seconds = comma_separated_values_number(record, "step_seconds", what, false)?;
        // Check whether waiting was measured - Purpose: The column is optional
        let measured = record.get("idle_seconds_per_step").is_some_and(|value| !value.is_empty());
        // Read the waiting time - Purpose: Zero or more when given
        let idle_seconds_per_step = if measured { Some(comma_separated_values_number(record, "idle_seconds_per_step", what, true)?) } else { None };
        // Refuse waiting longer than the step - Purpose: A share cannot exceed one
        if idle_seconds_per_step.is_some_and(|idle| idle > step_seconds) {
            // Report it - Purpose: Name the rule
            return Err(error_model_schema("idle_seconds_per_step must not exceed step_seconds"));
        }
        // Build the row - Purpose: Typed values
        let row = StepRow { accelerator: comma_separated_values_text(record, "accelerator", what)?, device_count, step_seconds, idle_seconds_per_step, measurement_source: comma_separated_values_text(record, "measurement_source", what)? };
        // Refuse a repeated measurement - Purpose: One per chip and count
        if !keys.insert((row.accelerator.clone(), row.device_count)) {
            // Report it - Purpose: Name the chip
            return Err(error_model_schema(&format!("the step time table repeats a row for \"{}\"", row.accelerator)));
        }
        // Keep the row - Purpose: Store it
        rows.push(row);
    }
    // Sort the rows - Purpose: Input order must not change the report
    rows.sort_by(|left, right| (&left.accelerator, left.device_count).cmp(&(&right.accelerator, right.device_count)));
    // Return the rows - Purpose: Hand them to the planner
    Ok(rows)
}
