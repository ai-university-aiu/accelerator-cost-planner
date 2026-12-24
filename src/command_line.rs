// Import the comparison - Purpose: One command
use crate::break_even::break_even_build;
// Import the clock - Purpose: Today's date when none is given
use crate::clock::{clock_parse_date, CalendarDate, Clock};
// Import the planner - Purpose: One command
use crate::cost_plan::{cost_plan_build, RankBy};
// Import errors - Purpose: Map to exit codes
use crate::error_model::{error_model_configuration, Outcome};
// Import job loading - Purpose: Inputs
use crate::job_description::{job_description_load_job, job_description_load_policy};
// Import price loading - Purpose: Inputs
use crate::price_table::{price_table_freshness, price_table_load};
// Import writing - Purpose: Outputs
use crate::report_writer::{report_writer_break_even_text, report_writer_json, report_writer_plan_text};
// Import step loading - Purpose: Inputs
use crate::step_times::step_times_load;
// Import the storage seam - Purpose: Read and write
use crate::storage_adapter::StorageAdapter;
// Import usage loading - Purpose: Inputs
use crate::usage_table::usage_table_load;
// Import argument parsing - Purpose: Declarative command line
use clap::{Args, Parser, Subcommand, ValueEnum};
// Import writing to streams - Purpose: Output and errors
use std::io::Write;

// Derive the parser - Purpose: Top level
#[derive(Parser)]
// Name the program - Purpose: Help and version text
#[command(name = "accelerator_cost_planner", version, about = "Plan accelerator time and money from your own prices and measured step times.", rename_all = "snake_case")]
// Define the arguments - Purpose: One subcommand
struct Arguments {
    // Mark the subcommand - Purpose: Required
    #[command(subcommand)]
    // Hold the command - Purpose: What to do
    command: Command,
}

// Derive argument groups - Purpose: Shared options
#[derive(Args)]
// Define the options every command takes - Purpose: No repetition
struct Common {
    // Name the flag - Purpose: Whole words
    #[arg(long = "price_table")]
    // Hold the price location - Purpose: User-owned prices
    price_table: String,
    // Name the flag - Purpose: Whole words
    #[arg(long = "report_date")]
    // Hold the date - Purpose: Reproducible ages
    report_date: Option<String>,
    // Name the flag with its default - Purpose: Ninety days
    #[arg(long = "maximum_price_age_days", default_value_t = 90, value_parser = clap::value_parser!(i64).range(0..))]
    // Hold the age limit - Purpose: Stale flag
    maximum_price_age_days: i64,
    // Name the flag with its default - Purpose: JSON first
    #[arg(long = "output_format", value_enum, default_value_t = OutputFormat::Json)]
    // Hold the format - Purpose: Machines or people
    output_format: OutputFormat,
    // Name the flag - Purpose: Optional destination
    #[arg(long)]
    // Hold the destination - Purpose: Write there instead of the screen
    out: Option<String>,
}

// Derive the choices - Purpose: Two formats
#[derive(Clone, Copy, ValueEnum)]
// Define the formats - Purpose: JSON or text
enum OutputFormat {
    // Machine form - Purpose: Default
    Json,
    // Human form - Purpose: Reading
    Text,
}

// Derive the choices - Purpose: Three rankings
#[derive(Clone, Copy, ValueEnum)]
// Define the rankings - Purpose: Money, time, waiting
enum Ranking {
    // Money - Purpose: Default
    Cost,
    // Time - Purpose: Deadlines
    Time,
    // Waiting - Purpose: Waste
    Idle,
}

// Derive the subcommands - Purpose: Three commands
#[derive(Subcommand)]
// Name them in snake case - Purpose: break_even
#[command(rename_all = "snake_case")]
// Define the commands - Purpose: The contract
enum Command {
    // Rank the choices - Purpose: Main command
    Plan {
        // Include shared options - Purpose: Prices and output
        #[command(flatten)]
        // Hold them - Purpose: Shared
        common: Common,
        // Name the flag - Purpose: Whole words
        #[arg(long = "step_times")]
        // Hold the measurements location - Purpose: Required
        step_times: String,
        // Name the flag - Purpose: Job file
        #[arg(long)]
        // Hold the job location - Purpose: Required
        job: String,
        // Name the flag - Purpose: Optional gate
        #[arg(long)]
        // Hold the policy location - Purpose: Optional
        policy: Option<String>,
        // Name the flag with its default - Purpose: Cost first
        #[arg(long = "rank_by", value_enum, default_value_t = Ranking::Cost)]
        // Hold the ranking - Purpose: Order
        rank_by: Ranking,
    },
    // Compare payment plans - Purpose: Budget question
    BreakEven {
        // Include shared options - Purpose: Prices and output
        #[command(flatten)]
        // Hold them - Purpose: Shared
        common: Common,
        // Name the flag - Purpose: Usage file
        #[arg(long)]
        // Hold the usage location - Purpose: Required
        usage: String,
    },
    // Check a price table - Purpose: Before trusting it
    Validate {
        // Include shared options - Purpose: Prices and output
        #[command(flatten)]
        // Hold them - Purpose: Shared
        common: Common,
    },
}

// Define a function called command_line_date - Purpose: Use the given date or ask the clock once
fn command_line_date(common: &Common, clock: &dyn Clock) -> Outcome<CalendarDate> {
    // Choose the source - Purpose: A given date wins
    match &common.report_date {
        // Parse the given date - Purpose: Refuse bad text
        Some(text) => clock_parse_date(text).ok_or_else(|| error_model_configuration("--report_date must be a real date written YYYY-MM-DD")),
        // Ask the clock - Purpose: Today
        None => Ok(clock.clock_today()),
    }
}

// Define a function called command_line_deliver - Purpose: Write the report to its destination
fn command_line_deliver(common: &Common, text: &str, storage: &dyn StorageAdapter, output: &mut dyn Write) -> Outcome<()> {
    // Choose the destination - Purpose: Location or screen
    match &common.out {
        // Store it - Purpose: Through the adapter
        Some(location) => storage.storage_adapter_write_bytes(location, text.as_bytes()),
        // Print it - Purpose: A closed pipe is a location error
        None => output.write_all(text.as_bytes()).map_err(|_| crate::error_model::error_model_location("cannot write to standard output")),
    }
}

// Define a function called command_line_run - Purpose: Run one parsed command and return the success status
fn command_line_run(command: Command, storage: &dyn StorageAdapter, clock: &dyn Clock, output: &mut dyn Write) -> Outcome<i32> {
    // Name the reader - Purpose: Shorter lines
    let read = |location: &str| storage.storage_adapter_read_bytes(location);
    // Choose the command - Purpose: Three arms
    match command {
        // Plan - Purpose: Rank the choices
        Command::Plan { common, step_times, job, policy, rank_by } => {
            // Load prices - Purpose: First input
            let prices = price_table_load(&read(&common.price_table)?)?;
            // Load measurements - Purpose: Second input
            let steps = step_times_load(&read(&step_times)?)?;
            // Load the job - Purpose: Third input
            let job = job_description_load_job(&read(&job)?)?;
            // Load the policy - Purpose: When given
            let policy = policy.map(|location| job_description_load_policy(&read(&location)?)).transpose()?;
            // Translate the ranking - Purpose: Core type
            let rank = match rank_by { Ranking::Cost => RankBy::Cost, Ranking::Time => RankBy::Time, Ranking::Idle => RankBy::Idle };
            // Build the plan - Purpose: The arithmetic
            let plan = cost_plan_build(&prices, &steps, &job, policy.as_ref(), command_line_date(&common, clock)?, common.maximum_price_age_days, rank)?;
            // Render it - Purpose: Chosen format
            let text = match common.output_format { OutputFormat::Json => report_writer_json(&plan), OutputFormat::Text => report_writer_plan_text(&plan) };
            // Deliver it - Purpose: Screen or location
            command_line_deliver(&common, &text, storage, output)?;
            // Report the verdict - Purpose: One for a violation
            Ok(i32::from(plan.violation))
        }
        // Break even - Purpose: Compare payment plans
        Command::BreakEven { common, usage } => {
            // Load prices - Purpose: First input
            let prices = price_table_load(&read(&common.price_table)?)?;
            // Load usage - Purpose: Second input
            let usage = usage_table_load(&read(&usage)?)?;
            // Build the comparison - Purpose: The arithmetic
            let report = break_even_build(&prices, &usage, command_line_date(&common, clock)?, common.maximum_price_age_days)?;
            // Render it - Purpose: Chosen format
            let text = match common.output_format { OutputFormat::Json => report_writer_json(&report), OutputFormat::Text => report_writer_break_even_text(&report) };
            // Deliver it - Purpose: Screen or location
            command_line_deliver(&common, &text, storage, output)?;
            // Succeed - Purpose: A comparison is not a gate
            Ok(0)
        }
        // Validate - Purpose: Check prices only
        Command::Validate { common } => {
            // Load prices - Purpose: Every rule applies
            let prices = price_table_load(&read(&common.price_table)?)?;
            // Measure their age - Purpose: Flag stale tables
            let ages = price_table_freshness(&prices, command_line_date(&common, clock)?, common.maximum_price_age_days);
            // Describe the table - Purpose: Machine form
            let report = serde_json::json!({ "report": "validate", "valid": true, "row_count": prices.rows.len(), "currency": prices.currency, "prices": ages });
            // Render it - Purpose: Chosen format
            let text = match common.output_format {
                // JSON - Purpose: Default
                OutputFormat::Json => report_writer_json(&report),
                // Text - Purpose: One line
                OutputFormat::Text => format!("VALID: {} rows in {}, oldest price {} days old, stale: {}\n", prices.rows.len(), prices.currency, ages.oldest_age_days, ages.stale),
            };
            // Deliver it - Purpose: Screen or location
            command_line_deliver(&common, &text, storage, output)?;
            // Succeed - Purpose: Valid
            Ok(0)
        }
    }
}

// Define a function called command_line_execute - Purpose: The whole program behind one testable door
pub fn command_line_execute(arguments: &[String], storage: &dyn StorageAdapter, clock: &dyn Clock, output: &mut dyn Write, errors: &mut dyn Write) -> i32 {
    // Parse the arguments - Purpose: Bad use is status two, help is status zero
    let parsed = match Arguments::try_parse_from(arguments) {
        // Use the parsed form - Purpose: Continue
        Ok(parsed) => parsed,
        // Explain the problem or print help - Purpose: The parser knows the difference
        Err(problem) => {
            // Choose the stream and print - Purpose: Help goes to output, and failure to print changes nothing
            let _ = if problem.use_stderr() { write!(errors, "{problem}") } else { write!(output, "{problem}") };
            // Return the parser's status - Purpose: Zero or two
            return problem.exit_code();
        }
    };
    // Run the command - Purpose: Success or a described error
    command_line_run(parsed.command, storage, clock, output).unwrap_or_else(|problem| {
        // Describe the error as JSON - Purpose: Machine readable
        let response = serde_json::json!({ "error_kind": problem.error_model_kind_name(), "message": problem.message });
        // Print it - Purpose: On the error stream
        let _ = writeln!(errors, "{response}");
        // Return the status - Purpose: Documented code
        problem.error_model_exit_code()
    })
}
