// Import the date type - Purpose: Freshness needs it
use crate::clock::CalendarDate;
// Import the error helper - Purpose: Refusals are schema errors
use crate::error_model::{error_model_schema, Outcome};
// Import the price table - Purpose: Inputs
use crate::price_table::{price_table_freshness, PlanKind, PriceFreshness, PriceTable};
// Import the number formatter - Purpose: Formulas show numbers like the reports
use crate::report_writer::report_writer_number as number;
// Import the usage rows - Purpose: Inputs
use crate::usage_table::UsageRow;
// Import serialization - Purpose: The comparison is written as JSON
use serde::Serialize;

// Derive printing and serialization - Purpose: Written out
#[derive(Debug, Serialize)]
// Define one committed offer's break-even - Purpose: The deciding share
pub struct Offer {
    // Hold the chip name - Purpose: Identify
    pub accelerator: String,
    // Hold the term - Purpose: Identify
    pub term_name: String,
    // Hold the pay-as-you-go price - Purpose: As supplied
    pub on_demand_price: f64,
    // Hold the committed price - Purpose: As supplied
    pub committed_price: f64,
    // Hold the ratio - Purpose: Below it pay-as-you-go is cheaper
    pub break_even_utilization: f64,
    // Hold the working - Purpose: Shown formula
    pub formulas: Vec<String>,
}

// Derive printing and serialization - Purpose: Written out
#[derive(Debug, Serialize)]
// Define one judged usage row - Purpose: Which plan was cheaper
pub struct UsageResult {
    // Hold the chip name - Purpose: Identify
    pub accelerator: String,
    // Hold the term - Purpose: Identify
    pub term_name: String,
    // Hold the share used - Purpose: May exceed one
    pub utilization: f64,
    // Hold the pay-as-you-go money - Purpose: Compare
    pub on_demand_cost: f64,
    // Hold the committed money - Purpose: Compare
    pub committed_cost: f64,
    // Hold the cheaper plan - Purpose: A tie goes to pay-as-you-go, which promises nothing
    pub cheaper: PlanKind,
    // Hold the working - Purpose: Shown formulas
    pub formulas: Vec<String>,
}

// Derive printing and serialization - Purpose: The report
#[derive(Debug, Serialize)]
// Define the comparison report - Purpose: Everything shown
pub struct BreakEvenReport {
    // Hold the report name - Purpose: Readers tell reports apart
    pub report: &'static str,
    // Hold the currency - Purpose: Unit of every amount
    pub currency: String,
    // Hold the price ages - Purpose: Staleness
    pub prices: PriceFreshness,
    // Hold the offers - Purpose: Ratios
    pub offers: Vec<Offer>,
    // Hold the usage results - Purpose: Judgements
    pub usage: Vec<UsageResult>,
}

// Define a function called break_even_build - Purpose: Compare commitment with pay-as-you-go
pub fn break_even_build(prices: &PriceTable, usage: &[UsageRow], report_date: CalendarDate, maximum_price_age_days: i64) -> Outcome<BreakEvenReport> {
    // Start the offer list - Purpose: One entry per commitment
    let mut offers = Vec::new();
    // Visit each committed offer - Purpose: Each has a ratio
    for row in prices.price_table_committed(None) {
        // Find the baseline - Purpose: Required
        let on_demand = prices.price_table_on_demand(&row.accelerator)?;
        // Compute the ratio - Purpose: Committed over on-demand
        let ratio = row.price_per_hour / on_demand;
        // Show the working - Purpose: Numbers filled in
        let mut formulas = vec![format!("break_even_utilization = {} / {} = {}", number(row.price_per_hour), number(on_demand), number(ratio))];
        // Explain a commitment that never pays - Purpose: A ratio of one or more
        if ratio >= 1.0 {
            // Add the note - Purpose: Plain words
            formulas.push("the committed price is not lower than on demand, so committing never costs less".to_string());
        }
        // Keep the offer - Purpose: Store it
        offers.push(Offer { accelerator: row.accelerator.clone(), term_name: row.term_name.clone(), on_demand_price: on_demand, committed_price: row.price_per_hour, break_even_utilization: ratio, formulas });
    }
    // Refuse a table without commitments - Purpose: There is nothing to compare
    if offers.is_empty() {
        // Report it - Purpose: Name the missing rows
        return Err(error_model_schema("the price table has no committed row, so there is no break-even"));
    }
    // Start the result list - Purpose: One entry per usage row
    let mut results = Vec::new();
    // Visit each usage row - Purpose: Judge real use
    for row in usage {
        // Find the matching offer - Purpose: Usage must name one
        let offer = offers.iter().find(|offer| offer.accelerator == row.accelerator && offer.term_name == row.term_name).ok_or_else(|| error_model_schema(&format!("the price table lacks the row: accelerator \"{}\", plan committed, term_name \"{}\"", row.accelerator, row.term_name)))?;
        // Cost pay-as-you-go - Purpose: Only used hours
        let on_demand_cost = row.used_hours * offer.on_demand_price;
        // Find use beyond the promise - Purpose: Billed at the on-demand price
        let extra = (row.used_hours - row.committed_hours).max(0.0);
        // Cost the commitment - Purpose: Every promised hour plus any extra
        let committed_cost = row.committed_hours * offer.committed_price + extra * offer.on_demand_price;
        // Name the cheaper plan - Purpose: The budget owner's question
        let cheaper = if committed_cost < on_demand_cost { PlanKind::Committed } else { PlanKind::OnDemand };
        // Compute the share used - Purpose: Comparable with the break-even
        let utilization = row.used_hours / row.committed_hours;
        // Show the working - Purpose: Numbers filled in
        let formulas = vec![
            // Show the share - Purpose: Used over committed
            format!("utilization = {} / {} = {}", number(row.used_hours), number(row.committed_hours), number(utilization)),
            // Show pay-as-you-go - Purpose: Used times price
            format!("on_demand_cost = {} x {} = {}", number(row.used_hours), number(offer.on_demand_price), number(on_demand_cost)),
            // Show the commitment - Purpose: Promise plus extra
            format!("committed_cost = {} x {} + {} x {} = {}", number(row.committed_hours), number(offer.committed_price), number(extra), number(offer.on_demand_price), number(committed_cost)),
        ];
        // Keep the result - Purpose: Store it
        results.push(UsageResult { accelerator: row.accelerator.clone(), term_name: row.term_name.clone(), utilization, on_demand_cost, committed_cost, cheaper, formulas });
    }
    // Return the report - Purpose: Hand it to the writer
    Ok(BreakEvenReport { report: "break_even", currency: prices.currency.clone(), prices: price_table_freshness(prices, report_date, maximum_price_age_days), offers, usage: results })
}
