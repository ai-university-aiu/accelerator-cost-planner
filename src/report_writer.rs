// Import the comparison report - Purpose: Text layout
use crate::break_even::BreakEvenReport;
// Import the plan - Purpose: Text layout
use crate::cost_plan::Plan;
// Import the price facts - Purpose: Shared header
use crate::price_table::{PlanKind, PriceFreshness};
// Import serialization - Purpose: Write JSON
use serde::Serialize;
// Import the value type - Purpose: Round numbers before writing
use serde_json::Value;

// Define a function called report_writer_round - Purpose: Six decimal places, or six significant digits below one
pub fn report_writer_round(number: f64) -> f64 {
    // Give zero no sign - Purpose: Negative zero reads oddly
    if number == 0.0 {
        // Return plain zero - Purpose: Done
        return 0.0;
    }
    // Keep digits of small values - Purpose: A tiny cost must not print as zero
    if number.abs() < 1.0 {
        // Round to six significant digits - Purpose: Printing and reading back is exact
        return format!("{number:.5e}").parse().unwrap_or(number);
    }
    // Round to six decimals, keeping huge values as they are - Purpose: Multiplying them would lose precision
    if number.abs() < 1e9 { (number * 1e6).round() / 1e6 } else { number }
}

// Define a function called report_writer_number - Purpose: One way to print a number
pub fn report_writer_number(number: f64) -> String {
    // Print the rounded value in its shortest form - Purpose: Deterministic text
    format!("{}", report_writer_round(number))
}

// Define a function called report_writer_round_value - Purpose: Round every decimal in a document
fn report_writer_round_value(value: &mut Value) {
    // Choose by kind - Purpose: Recurse into containers
    match value {
        // Decimals are rounded - Purpose: Whole numbers are left alone
        Value::Number(number) if number.is_f64() => {
            // Replace the number - Purpose: Finite input stays finite
            *value = number.as_f64().map(|found| report_writer_round(found).into()).unwrap_or(Value::Null);
        }
        // Lists - Purpose: Each item
        Value::Array(items) => items.iter_mut().for_each(report_writer_round_value),
        // Objects - Purpose: Each member
        Value::Object(members) => members.values_mut().for_each(report_writer_round_value),
        // Everything else - Purpose: Unchanged
        _ => {}
    }
}

// Define a function called report_writer_json - Purpose: Deterministic JSON with sorted keys
pub fn report_writer_json<T: Serialize>(report: &T) -> String {
    // Turn the report into a value - Purpose: Plain data always converts
    let mut value = serde_json::to_value(report).unwrap_or(Value::Null);
    // Round it - Purpose: Stable digits
    report_writer_round_value(&mut value);
    // Write it with a final newline - Purpose: Friendly to files
    format!("{value:#}\n")
}

// Define a function called report_writer_plan_name - Purpose: Name an offer in text
fn report_writer_plan_name(plan: PlanKind, term_name: &str) -> String {
    // Choose by plan - Purpose: Terms only for commitments
    match (plan, term_name) {
        // Pay-as-you-go - Purpose: Name it
        (PlanKind::OnDemand, _) => "on_demand".to_string(),
        // Commitment without a term - Purpose: Name it
        (PlanKind::Committed, "") => "committed".to_string(),
        // Commitment with a term - Purpose: Name both
        (PlanKind::Committed, term) => format!("committed ({term})"),
    }
}

// Define a function called report_writer_prices - Purpose: The price age header and warnings
fn report_writer_prices(currency: &str, prices: &PriceFreshness) -> String {
    // State the currency and dates - Purpose: Context for every amount
    let mut text = format!("Currency: {currency}\nReport date: {}\nPrice dates: {} to {}, oldest is {} days old\n", prices.report_date, prices.oldest_price_date, prices.newest_price_date, prices.oldest_age_days);
    // Warn about old prices - Purpose: Stale prices mislead
    if prices.stale {
        // Add the warning - Purpose: Name the limit
        text.push_str(&format!("WARNING: stale prices, older than {} days\n", prices.maximum_price_age_days));
    }
    // Warn about future dates - Purpose: Probably a typing mistake
    if prices.dated_after_report {
        // Add the warning - Purpose: Plain words
        text.push_str("WARNING: a price is dated after the report date\n");
    }
    // Return the header - Purpose: Shared by both reports
    text
}

// Define a function called report_writer_plan_text - Purpose: The plan for people
pub fn report_writer_plan_text(plan: &Plan) -> String {
    // Start with the header - Purpose: Dates first
    let mut text = format!("PLAN\n{}", report_writer_prices(&plan.currency, &plan.prices));
    // Restate each source - Purpose: Times belong to a workload
    for row in &plan.measurements {
        // Add the line - Purpose: Chip, count, time and source
        text.push_str(&format!("Measured: {} x {}, {} s per step, source: {}\n", row.device_count, row.accelerator, report_writer_number(row.step_seconds), row.measurement_source));
    }
    // Name priced chips without measurements - Purpose: Nothing silently dropped
    if !plan.priced_but_not_measured.is_empty() {
        // Add the line - Purpose: List them
        text.push_str(&format!("Priced but not measured: {}\n", plan.priced_but_not_measured.join(", ")));
    }
    // Show the path formula - Purpose: Linear model
    text.push_str(&format!("{}\n", plan.path_formula));
    // Show each option - Purpose: Ranked
    for (index, option) in plan.options.iter().enumerate() {
        // Write the waiting share - Purpose: Never invent one
        let idle = option.idle_fraction.map(report_writer_number).unwrap_or_else(|| "not measured".to_string());
        // Add the summary line - Purpose: Time, money, waiting
        text.push_str(&format!("\nRank {}: {} x {}, {}\n{} h, training cost {} {}, idle fraction {idle}, whole path cost {}\n", index + 1, option.device_count, option.accelerator, report_writer_plan_name(option.plan, &option.term_name), report_writer_number(option.run_hours), report_writer_number(option.training_cost), plan.currency, report_writer_number(option.whole_path_cost)));
        // Add the working - Purpose: Every formula
        option.formulas.iter().for_each(|line| text.push_str(&format!("  {line}\n")));
    }
    // State the policy verdict - Purpose: Only with a policy
    if let Some(floor) = plan.minimum_utilization {
        // Choose the words - Purpose: Pass or fail
        let verdict = if plan.violation { "FAIL: the cheapest option is committed and planned use is below the floor" } else { "PASS" };
        // Add the line - Purpose: Name the floor
        text.push_str(&format!("\nPolicy minimum_utilization {}: {verdict}\n", report_writer_number(floor)));
    }
    // Return the text - Purpose: Ready to write
    text
}

// Define a function called report_writer_break_even_text - Purpose: The comparison for people
pub fn report_writer_break_even_text(report: &BreakEvenReport) -> String {
    // Start with the header - Purpose: Dates first
    let mut text = format!("BREAK EVEN\n{}", report_writer_prices(&report.currency, &report.prices));
    // Show each offer - Purpose: Ratios
    for offer in &report.offers {
        // Add the heading - Purpose: Identify
        text.push_str(&format!("\n{}, {}\n", offer.accelerator, report_writer_plan_name(PlanKind::Committed, &offer.term_name)));
        // Add the working - Purpose: Formulas
        offer.formulas.iter().for_each(|line| text.push_str(&format!("  {line}\n")));
    }
    // Show each usage result - Purpose: Judgements
    for row in &report.usage {
        // Add the heading - Purpose: Identify and answer
        text.push_str(&format!("\nUsage of {}, {}: cheaper is {}\n", row.accelerator, report_writer_plan_name(PlanKind::Committed, &row.term_name), report_writer_plan_name(row.cheaper, "")));
        // Add the working - Purpose: Formulas
        row.formulas.iter().for_each(|line| text.push_str(&format!("  {line}\n")));
    }
    // Return the text - Purpose: Ready to write
    text
}
