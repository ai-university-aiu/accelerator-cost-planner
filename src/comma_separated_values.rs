// Import the error helper - Purpose: Refusals are schema errors
use crate::error_model::{error_model_schema, Outcome};
// Import the ordered map - Purpose: Rows are read by column name
use std::collections::{BTreeMap, BTreeSet};

// Define the largest input accepted - Purpose: Protect the machine
pub const MAXIMUM_INPUT_BYTES: usize = 5 * 1024 * 1024;
// Define the largest row count - Purpose: Protect the machine
pub const MAXIMUM_ROWS: usize = 10_000;
// Define the longest text field - Purpose: Keep reports readable
pub const MAXIMUM_FIELD_BYTES: usize = 500;
// Define the largest number accepted - Purpose: Keep every product finite
pub const MAXIMUM_NUMBER: f64 = 1e12;

// Define a function called comma_separated_values_read - Purpose: Read a table with a strict header
pub fn comma_separated_values_read(bytes: &[u8], what: &str, required: &[&str], optional: &[&str]) -> Outcome<Vec<BTreeMap<String, String>>> {
    // Refuse large input - Purpose: Size limit
    if bytes.len() > MAXIMUM_INPUT_BYTES {
        // Report it - Purpose: Name the limit
        return Err(error_model_schema(&format!("the {what} is larger than {MAXIMUM_INPUT_BYTES} bytes")));
    }
    // Make the reader - Purpose: Strict field counts and trimmed blanks
    let mut reader = csv::ReaderBuilder::new().trim(csv::Trim::All).from_reader(bytes);
    // Read the header - Purpose: A byte order mark from spreadsheet exports is dropped
    let header: Vec<String> = reader.headers().map_err(|error| error_model_schema(&format!("the {what} has an unreadable header: {error}")))?.iter().map(|name| name.trim_start_matches('\u{feff}').trim().to_string()).collect();
    // Track seen names - Purpose: Find repeats
    let mut seen = BTreeSet::new();
    // Check each column name - Purpose: A misspelled column must not be ignored
    for name in &header {
        // Refuse unknown or repeated names - Purpose: Strict header
        if !seen.insert(name.as_str()) || !(required.contains(&name.as_str()) || optional.contains(&name.as_str())) {
            // Report it - Purpose: Name the column
            return Err(error_model_schema(&format!("the {what} has an unknown or repeated column \"{}\"", name.escape_default())));
        }
    }
    // Check each required column - Purpose: Name what is missing
    for name in required {
        // Refuse its absence - Purpose: The column is needed
        if !seen.contains(name) {
            // Report it - Purpose: Name the column
            return Err(error_model_schema(&format!("the {what} lacks the column \"{name}\"")));
        }
    }
    // Start the row list - Purpose: Collect the rows
    let mut rows = Vec::new();
    // Read each record - Purpose: Field counts are checked by the reader
    for record in reader.records() {
        // Refuse malformed records - Purpose: The error carries the line
        let record = record.map_err(|error| error_model_schema(&format!("the {what} has a bad row: {error}")))?;
        // Refuse too many rows or long fields - Purpose: Limits
        if rows.len() >= MAXIMUM_ROWS || record.iter().any(|field| field.len() > MAXIMUM_FIELD_BYTES) {
            // Report it - Purpose: Name the limits
            return Err(error_model_schema(&format!("the {what} has more than {MAXIMUM_ROWS} rows or a field longer than {MAXIMUM_FIELD_BYTES} bytes")));
        }
        // Refuse control characters - Purpose: A line break could forge a line of the text report
        if record.iter().any(|field| field.chars().any(char::is_control)) {
            // Report it - Purpose: Name the rule
            return Err(error_model_schema(&format!("the {what} has a field with a control character")));
        }
        // Pair names with fields - Purpose: Read by name
        rows.push(header.iter().cloned().zip(record.iter().map(String::from)).collect());
    }
    // Refuse an empty table - Purpose: There is nothing to plan
    if rows.is_empty() {
        // Report it - Purpose: Name the table
        return Err(error_model_schema(&format!("the {what} has no rows")));
    }
    // Return the rows - Purpose: The loaders check the values
    Ok(rows)
}

// Define a function called comma_separated_values_text - Purpose: Demand a non-empty field
pub fn comma_separated_values_text(row: &BTreeMap<String, String>, column: &str, what: &str) -> Outcome<String> {
    // Return the field or name the gap - Purpose: Missing data is named
    row.get(column).filter(|value| !value.is_empty()).cloned().ok_or_else(|| error_model_schema(&format!("the {what} has a row with an empty \"{column}\"")))
}

// Define a function called comma_separated_values_number - Purpose: Read a finite number inside bounds
pub fn comma_separated_values_number(row: &BTreeMap<String, String>, column: &str, what: &str, zero_allowed: bool) -> Outcome<f64> {
    // Take the text - Purpose: Must be present
    let text = comma_separated_values_text(row, column, what)?;
    // Parse and bound it - Purpose: No infinity, no negative, no surprise
    let number = text.parse::<f64>().ok().filter(|value| value.is_finite() && *value <= MAXIMUM_NUMBER && (*value >= 1e-9 || (zero_allowed && *value == 0.0)));
    // Return it or explain - Purpose: Name the column
    number.ok_or_else(|| error_model_schema(&format!("the {what} has an unacceptable number in \"{column}\": \"{}\"", text.escape_default())))
}
