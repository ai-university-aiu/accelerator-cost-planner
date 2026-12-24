// Import the table reader - Purpose: Strict reading
use crate::comma_separated_values::{comma_separated_values_number, comma_separated_values_read, comma_separated_values_text};
// Import the error helper - Purpose: Refusals are schema errors
use crate::error_model::{error_model_schema, Outcome};
// Import the ordered set - Purpose: Find repeated rows
use std::collections::BTreeSet;

// Derive cloning and printing - Purpose: Rows are copied into results
#[derive(Clone, Debug)]
// Define one usage row - Purpose: How much of a commitment was used
pub struct UsageRow {
    // Hold the chip name - Purpose: Joins to the prices
    pub accelerator: String,
    // Hold the term name - Purpose: Picks the committed offer
    pub term_name: String,
    // Hold the used chip-hours - Purpose: Measured use
    pub used_hours: f64,
    // Hold the committed chip-hours - Purpose: Promised use
    pub committed_hours: f64,
}

// Define a function called usage_table_load - Purpose: Check every usage row
pub fn usage_table_load(bytes: &[u8]) -> Outcome<Vec<UsageRow>> {
    // Name the table - Purpose: Error messages
    let what = "usage table";
    // Read the rows - Purpose: Strict header
    let records = comma_separated_values_read(bytes, what, &["accelerator", "used_hours", "committed_hours"], &["term_name"])?;
    // Start the collections - Purpose: Rows and repeats
    let (mut rows, mut keys) = (Vec::new(), BTreeSet::new());
    // Check each row - Purpose: Values
    for record in &records {
        // Build the row - Purpose: Typed values
        let row = UsageRow {
            // Read the chip name - Purpose: Required
            accelerator: comma_separated_values_text(record, "accelerator", what)?,
            // Read the term - Purpose: Empty when absent
            term_name: record.get("term_name").cloned().unwrap_or_default(),
            // Read the used hours - Purpose: Zero is possible
            used_hours: comma_separated_values_number(record, "used_hours", what, true)?,
            // Read the committed hours - Purpose: Above zero
            committed_hours: comma_separated_values_number(record, "committed_hours", what, false)?,
        };
        // Refuse a repeated row - Purpose: One per offer
        if !keys.insert((row.accelerator.clone(), row.term_name.clone())) {
            // Report it - Purpose: Name the chip
            return Err(error_model_schema(&format!("the usage table repeats a row for \"{}\"", row.accelerator)));
        }
        // Keep the row - Purpose: Store it
        rows.push(row);
    }
    // Sort the rows - Purpose: Input order must not change the report
    rows.sort_by(|left, right| (&left.accelerator, &left.term_name).cmp(&(&right.accelerator, &right.term_name)));
    // Return the rows - Purpose: Hand them to the comparison
    Ok(rows)
}
