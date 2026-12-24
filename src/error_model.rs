// Derive the usual traits - Purpose: Compare and print kinds
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the kinds of error - Purpose: Each maps to one exit code
pub enum ErrorKind {
    // Bad command line use - Purpose: The user can fix the call
    Configuration,
    // A document that breaks a rule - Purpose: The user can fix the file
    Schema,
    // Something that cannot be opened, read or written - Purpose: The user can fix the location
    Location,
    // A fault of the tool - Purpose: Keep tool bugs apart from user faults
    Internal,
}

// Derive cloning and debugging - Purpose: Let errors be copied and printed
#[derive(Clone, Debug)]
// Define the error - Purpose: Carry a kind and one plain sentence
pub struct PlannerError {
    // Hold the kind - Purpose: Decide the exit code
    pub kind: ErrorKind,
    // Hold the message - Purpose: Tell the user what is wrong
    pub message: String,
}

// Define the result alias - Purpose: Shorten fallible signatures
pub type Outcome<T> = Result<T, PlannerError>;

// Attach behaviour to the error - Purpose: Keep the mapping beside the type
impl PlannerError {
    // Define a function called error_model_exit_code - Purpose: Map the kind to the documented status
    pub fn error_model_exit_code(&self) -> i32 {
        // Choose by kind - Purpose: The documented exit codes
        match self.kind {
            // Configuration and schema errors - Purpose: Status two
            ErrorKind::Configuration | ErrorKind::Schema => 2,
            // Unreadable locations - Purpose: Status three
            ErrorKind::Location => 3,
            // Tool faults - Purpose: Status four
            ErrorKind::Internal => 4,
        }
    }

    // Define a function called error_model_kind_name - Purpose: Name the kind in the error response
    pub fn error_model_kind_name(&self) -> &'static str {
        // Choose by kind - Purpose: Whole-word names
        match self.kind {
            // Configuration - Purpose: Name it
            ErrorKind::Configuration => "configuration_error",
            // Schema - Purpose: Name it
            ErrorKind::Schema => "schema_error",
            // Location - Purpose: Name it
            ErrorKind::Location => "location_error",
            // Internal - Purpose: Name it
            ErrorKind::Internal => "internal_error",
        }
    }
}

// Define a function called error_model_configuration - Purpose: Build a configuration error
pub fn error_model_configuration(message: &str) -> PlannerError {
    // Return the error - Purpose: Hand it to the caller
    PlannerError { kind: ErrorKind::Configuration, message: message.to_string() }
}

// Define a function called error_model_schema - Purpose: Build a schema error
pub fn error_model_schema(message: &str) -> PlannerError {
    // Return the error - Purpose: Hand it to the caller
    PlannerError { kind: ErrorKind::Schema, message: message.to_string() }
}

// Define a function called error_model_location - Purpose: Build a location error
pub fn error_model_location(message: &str) -> PlannerError {
    // Return the error - Purpose: Hand it to the caller
    PlannerError { kind: ErrorKind::Location, message: message.to_string() }
}
