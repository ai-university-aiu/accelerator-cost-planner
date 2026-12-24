// Import the date type - Purpose: Freshness needs it
use crate::clock::CalendarDate;
// Import the error helper - Purpose: Refusals are schema errors
use crate::error_model::{error_model_schema, Outcome};
// Import the job and policy - Purpose: Inputs
use crate::job_description::{Job, Policy};
// Import the price table - Purpose: Inputs
use crate::price_table::{price_table_freshness, PlanKind, PriceFreshness, PriceTable};
// Import the number formatter - Purpose: Formulas show numbers like the reports
use crate::report_writer::report_writer_number as number;
// Import the measurements - Purpose: Inputs
use crate::step_times::StepRow;
// Import serialization - Purpose: The plan is written as JSON
use serde::Serialize;

// Derive the usual traits - Purpose: Passed from the command line
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the ranking choice - Purpose: Money, time or waiting
pub enum RankBy {
    // Cheapest first - Purpose: Default
    Cost,
    // Fastest first - Purpose: Deadlines
    Time,
    // Least waiting first - Purpose: Waste
    Idle,
}

// Derive printing and serialization - Purpose: Options are written out
#[derive(Clone, Debug, Serialize)]
// Define one priced choice - Purpose: One measurement with one offer
pub struct PlanOption {
    // Hold the chip name - Purpose: Identify
    pub accelerator: String,
    // Hold the chip count - Purpose: Identify
    pub device_count: u64,
    // Hold the plan - Purpose: Identify
    pub plan: PlanKind,
    // Hold the term - Purpose: Identify
    pub term_name: String,
    // Hold the run length - Purpose: Time
    pub run_hours: f64,
    // Hold the chip-hours - Purpose: Billing base
    pub device_hours: f64,
    // Hold the price - Purpose: As supplied
    pub price_per_hour: f64,
    // Hold the training cost - Purpose: Money
    pub training_cost: f64,
    // Hold the waiting share - Purpose: Absent when not measured
    pub idle_fraction: Option<f64>,
    // Hold the money spent waiting - Purpose: Absent when not measured
    pub idle_cost: Option<f64>,
    // Hold the unused share of the commitment - Purpose: Absent for pay-as-you-go
    pub unused_committed_share: Option<f64>,
    // Hold the whole path cost - Purpose: Linear model
    pub whole_path_cost: f64,
    // Hold the working - Purpose: Every formula with its numbers
    pub formulas: Vec<String>,
}

// Derive printing and serialization - Purpose: Sources are written out
#[derive(Clone, Debug, Serialize)]
// Define a restated source - Purpose: Say where each step time came from
pub struct Measurement {
    // Hold the chip name - Purpose: Identify
    pub accelerator: String,
    // Hold the chip count - Purpose: Identify
    pub device_count: u64,
    // Hold the step time - Purpose: As measured
    pub step_seconds: f64,
    // Hold the source - Purpose: As supplied
    pub measurement_source: String,
}

// Derive printing and serialization - Purpose: The report
#[derive(Debug, Serialize)]
// Define the finished plan - Purpose: Everything the report shows
pub struct Plan {
    // Hold the report name - Purpose: Readers tell reports apart
    pub report: &'static str,
    // Hold the currency - Purpose: Unit of every amount
    pub currency: String,
    // Hold the price ages - Purpose: Staleness
    pub prices: PriceFreshness,
    // Hold the sources - Purpose: Restated
    pub measurements: Vec<Measurement>,
    // Hold the ranked options - Purpose: The answer
    pub options: Vec<PlanOption>,
    // Hold the chips with prices but no measurement - Purpose: Nothing is silently dropped
    pub priced_but_not_measured: Vec<String>,
    // Hold the linear path formula - Purpose: Shown once
    pub path_formula: String,
    // Hold the floor - Purpose: Absent without a policy
    pub minimum_utilization: Option<f64>,
    // Hold the verdict - Purpose: Exit code one when true
    pub violation: bool,
}

// Define a function called cost_plan_order - Purpose: A total order so output never depends on input order
fn cost_plan_order(left: &PlanOption, right: &PlanOption, rank: RankBy) -> std::cmp::Ordering {
    // Choose the first measure - Purpose: Unmeasured waiting sorts last, never as zero
    let first = match rank {
        // By money - Purpose: Default
        RankBy::Cost => left.training_cost.total_cmp(&right.training_cost),
        // By time - Purpose: Speed
        RankBy::Time => left.run_hours.total_cmp(&right.run_hours),
        // By waiting - Purpose: Waste
        RankBy::Idle => left.idle_fraction.unwrap_or(f64::INFINITY).total_cmp(&right.idle_fraction.unwrap_or(f64::INFINITY)),
    };
    // Break ties - Purpose: Money, time, then names
    first.then_with(|| left.training_cost.total_cmp(&right.training_cost)).then_with(|| left.run_hours.total_cmp(&right.run_hours)).then_with(|| (&left.accelerator, left.device_count, left.plan, &left.term_name).cmp(&(&right.accelerator, right.device_count, right.plan, &right.term_name)))
}

// Define a function called cost_plan_build - Purpose: Price every measurement under every offer
pub fn cost_plan_build(prices: &PriceTable, steps: &[StepRow], job: &Job, policy: Option<&Policy>, report_date: CalendarDate, maximum_price_age_days: i64, rank: RankBy) -> Outcome<Plan> {
    // Refuse a different currency - Purpose: No mixing
    if job.currency.as_ref().is_some_and(|currency| *currency != prices.currency) {
        // Report it - Purpose: Name both
        return Err(error_model_schema(&format!("the job currency differs from the price table currency {}", prices.currency)));
    }
    // Sum the stage costs - Purpose: The part of the path outside training
    let outside = job.path_stages.iter().fold(job.fixed_path_cost, |total, stage| total + stage.quantity * stage.unit_price);
    // Write the stage terms - Purpose: Shown working
    let terms: String = job.path_stages.iter().map(|stage| format!(" + {} x {}", number(stage.quantity), number(stage.unit_price))).collect();
    // Write the path formula - Purpose: Fixed cost plus one term per stage
    let path_formula = format!("path_cost_outside_training = fixed_path_cost + sum(quantity x unit_price) = {}{terms} = {}", number(job.fixed_path_cost), number(outside));
    // Start the list - Purpose: Collect options
    let mut options = Vec::new();
    // Visit each measurement - Purpose: Every one is a candidate
    for row in steps {
        // Compute the run length - Purpose: Steps times step time
        let run_hours = job.steps * row.step_seconds / 3600.0;
        // Compute chip-hours - Purpose: Prices are per chip-hour
        let device_hours = run_hours * row.device_count as f64;
        // Find the baseline price - Purpose: Required for every measurement
        let on_demand = prices.price_table_on_demand(&row.accelerator)?;
        // Compute the waiting share - Purpose: Only when measured
        let idle_fraction = row.idle_seconds_per_step.map(|idle| idle / row.step_seconds);
        // List pay-as-you-go and every commitment - Purpose: One option per offer
        let offers = std::iter::once((PlanKind::OnDemand, "", on_demand)).chain(prices.price_table_committed(Some(&row.accelerator)).map(|offer| (PlanKind::Committed, offer.term_name.as_str(), offer.price_per_hour)));
        // Price each offer - Purpose: Fill one option
        for (plan, term_name, price) in offers {
            // Start the working - Purpose: Time formulas
            let mut formulas = vec![
                // Show the run length - Purpose: Numbers filled in
                format!("run_hours = {} steps x {} s / 3600 = {} h", number(job.steps), number(row.step_seconds), number(run_hours)),
                // Show the chip-hours - Purpose: Numbers filled in
                format!("device_hours = {} h x {} devices = {}", number(run_hours), row.device_count, number(device_hours)),
            ];
            // Choose the share for this offer - Purpose: Only commitments have one
            let share = match plan {
                // Pay-as-you-go - Purpose: No share
                PlanKind::OnDemand => None,
                // Commitment - Purpose: The job must declare it
                PlanKind::Committed => Some(job.planned_utilization.ok_or_else(|| error_model_schema("the job file lacks planned_utilization, which committed price rows need"))?),
            };
            // Compute the money - Purpose: Unused commitment is still paid
            let training_cost = device_hours * price / share.unwrap_or(1.0);
            // Show the money formula - Purpose: Numbers filled in
            formulas.push(match share {
                // Pay-as-you-go formula - Purpose: Hours times price
                None => format!("training_cost = {} x {} = {}", number(device_hours), number(price), number(training_cost)),
                // Committed formula - Purpose: Divided by the share used
                Some(used) => format!("training_cost = {} x {} / planned_utilization {} = {}", number(device_hours), number(price), number(used), number(training_cost)),
            });
            // Show the break-even for commitments - Purpose: The deciding share
            if share.is_some() {
                // Add the line - Purpose: Committed over on-demand
                formulas.push(format!("break_even_utilization = {} / {} = {}", number(price), number(on_demand), number(price / on_demand)));
            }
            // Show waiting when measured - Purpose: Share and money
            if let (Some(fraction), Some(idle)) = (idle_fraction, row.idle_seconds_per_step) {
                // Add the share line - Purpose: Numbers filled in
                formulas.push(format!("idle_fraction = {} s / {} s = {}", number(idle), number(row.step_seconds), number(fraction)));
                // Add the money line - Purpose: Numbers filled in
                formulas.push(format!("idle_cost = {} x {} = {}", number(training_cost), number(fraction), number(training_cost * fraction)));
            }
            // Show the whole path - Purpose: Linear model total
            formulas.push(format!("whole_path_cost = {} + {} = {}", number(outside), number(training_cost), number(outside + training_cost)));
            // Keep the option - Purpose: Store every figure
            options.push(PlanOption { accelerator: row.accelerator.clone(), device_count: row.device_count, plan, term_name: term_name.to_string(), run_hours, device_hours, price_per_hour: price, training_cost, idle_fraction, idle_cost: idle_fraction.map(|fraction| training_cost * fraction), unused_committed_share: share.map(|used| 1.0 - used), whole_path_cost: outside + training_cost, formulas });
        }
    }
    // Find whether the cheapest option is committed - Purpose: The policy judges the plan one would choose
    let committed_is_cheapest = options.iter().min_by(|left, right| cost_plan_order(left, right, RankBy::Cost)).is_some_and(|option| option.plan == PlanKind::Committed);
    // Order the options - Purpose: Best first
    options.sort_by(|left, right| cost_plan_order(left, right, rank));
    // Take the floor - Purpose: Absent without a policy
    let minimum_utilization = policy.map(|found| found.minimum_utilization);
    // Judge the policy - Purpose: Committing to unused hours fails
    let violation = committed_is_cheapest && minimum_utilization.zip(job.planned_utilization).is_some_and(|(floor, used)| used < floor);
    // List priced chips that were never measured - Purpose: Tell the reader
    let mut unmeasured: Vec<String> = prices.rows.iter().filter(|row| steps.iter().all(|step| step.accelerator != row.accelerator)).map(|row| row.accelerator.clone()).collect();
    // Drop repeats - Purpose: The rows are already sorted by name
    unmeasured.dedup();
    // Restate the sources - Purpose: A different workload gives different times
    let measurements = steps.iter().map(|row| Measurement { accelerator: row.accelerator.clone(), device_count: row.device_count, step_seconds: row.step_seconds, measurement_source: row.measurement_source.clone() }).collect();
    // Return the plan - Purpose: Hand it to the writer
    Ok(Plan { report: "plan", currency: prices.currency.clone(), prices: price_table_freshness(prices, report_date, maximum_price_age_days), measurements, options, priced_but_not_measured: unmeasured, path_formula, minimum_utilization, violation })
}
