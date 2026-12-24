// Import the limits - Purpose: Same bounds as the tables
use crate::comma_separated_values::{MAXIMUM_FIELD_BYTES, MAXIMUM_INPUT_BYTES, MAXIMUM_NUMBER, MAXIMUM_ROWS};
// Import the error helper - Purpose: Refusals are schema errors
use crate::error_model::{error_model_schema, Outcome};
// Import the strict reader - Purpose: Refuse repeated keys
use crate::strict_json::strict_json_parse;
// Import deserialization - Purpose: Typed reading of the checked value
use serde::{de::DeserializeOwned, Deserialize};

// Derive reading and printing - Purpose: Loaded from JSON
#[derive(Debug, Deserialize)]
// Refuse unknown fields - Purpose: A misspelled field must not be ignored
#[serde(deny_unknown_fields)]
// Define one path stage - Purpose: One linear term of the whole path
pub struct PathStage {
    // Hold the name - Purpose: Shown in the formula
    pub stage_name: String,
    // Hold the quantity - Purpose: How many units
    pub quantity: f64,
    // Hold the unit price - Purpose: Money per unit
    pub unit_price: f64,
}

// Derive reading and printing - Purpose: Loaded from JSON
#[derive(Debug, Deserialize)]
// Refuse unknown fields - Purpose: A misspelled field must not be ignored
#[serde(deny_unknown_fields)]
// Define the job - Purpose: How big the training run is
pub struct Job {
    // Hold the step count - Purpose: The size of the job
    pub steps: f64,
    // Hold the optional currency - Purpose: Checked against the prices
    pub currency: Option<String>,
    // Hold the planned share of committed hours used - Purpose: Needed for committed offers
    pub planned_utilization: Option<f64>,
    // Allow absence - Purpose: Default zero
    #[serde(default)]
    // Hold the fixed path cost - Purpose: The constant term
    pub fixed_path_cost: f64,
    // Allow absence - Purpose: Default no stages
    #[serde(default)]
    // Hold the stages - Purpose: The linear terms
    pub path_stages: Vec<PathStage>,
}

// Derive reading and printing - Purpose: Loaded from JSON
#[derive(Debug, Deserialize)]
// Refuse unknown fields - Purpose: A misspelled floor must not pass
#[serde(deny_unknown_fields)]
// Define the policy - Purpose: The declared floor
pub struct Policy {
    // Hold the floor - Purpose: Smallest acceptable share of use
    pub minimum_utilization: f64,
}

// Define a function called job_description_read - Purpose: Size check, strict parse, typed read
fn job_description_read<T: DeserializeOwned>(bytes: &[u8], what: &str) -> Outcome<T> {
    // Refuse large input - Purpose: Size limit
    if bytes.len() > MAXIMUM_INPUT_BYTES {
        // Report it - Purpose: Name the limit
        return Err(error_model_schema(&format!("the {what} is larger than {MAXIMUM_INPUT_BYTES} bytes")));
    }
    // Parse strictly - Purpose: No repeated keys
    let value = strict_json_parse(bytes, what)?;
    // Demand an object - Purpose: A list must not be read as fields in order
    if !value.is_object() {
        // Report it - Purpose: Name the shape
        return Err(error_model_schema(&format!("the {what} must be a JSON object")));
    }
    // Read the typed value - Purpose: Missing or unknown fields are named
    serde_json::from_value(value).map_err(|error| error_model_schema(&format!("the {what} is not valid: {error}")))
}

// Define a function called job_description_share - Purpose: A share lies above zero and at most one
fn job_description_share(value: f64, name: &str) -> Outcome<()> {
    // Accept only the range - Purpose: A tiny floor avoids overflow
    if (1e-6..=1.0).contains(&value) {
        // Accept - Purpose: Valid
        return Ok(());
    }
    // Refuse - Purpose: Name the field
    Err(error_model_schema(&format!("{name} must be at least 0.000001 and at most 1")))
}

// Define a function called job_description_load_job - Purpose: Check the job
pub fn job_description_load_job(bytes: &[u8]) -> Outcome<Job> {
    // Read it - Purpose: Typed value
    let job: Job = job_description_read(bytes, "job file")?;
    // Define the amount rule - Purpose: Zero or more and bounded
    let amount = |value: f64| (0.0..=MAXIMUM_NUMBER).contains(&value);
    // Check the step count - Purpose: Above zero
    if !(job.steps > 0.0 && job.steps <= MAXIMUM_NUMBER) {
        // Report it - Purpose: Name the field
        return Err(error_model_schema("steps must be above 0 and at most 1000000000000"));
    }
    // Check the share when given - Purpose: Range
    if let Some(share) = job.planned_utilization {
        // Apply the rule - Purpose: Refuse bad shares
        job_description_share(share, "planned_utilization")?;
    }
    // Check the path amounts - Purpose: Nothing negative, names present, bounded count
    if !amount(job.fixed_path_cost) || job.path_stages.len() > MAXIMUM_ROWS || job.path_stages.iter().any(|stage| stage.stage_name.is_empty() || stage.stage_name.len() > MAXIMUM_FIELD_BYTES || stage.stage_name.chars().any(char::is_control) || !amount(stage.quantity) || !amount(stage.unit_price)) {
        // Report it - Purpose: Name the rule
        return Err(error_model_schema("path stages need a plain one-line stage_name and amounts of 0 or more, as does fixed_path_cost"));
    }
    // Return the job - Purpose: Hand it to the planner
    Ok(job)
}

// Define a function called job_description_load_policy - Purpose: Check the policy
pub fn job_description_load_policy(bytes: &[u8]) -> Outcome<Policy> {
    // Read it - Purpose: Typed value
    let policy: Policy = job_description_read(bytes, "policy file")?;
    // Check the floor - Purpose: Range
    job_description_share(policy.minimum_utilization, "minimum_utilization")?;
    // Return the policy - Purpose: Hand it to the planner
    Ok(policy)
}
