// Import the date tools - Purpose: Prices are dated
use crate::clock::{clock_day_number, clock_format_date, clock_parse_date, CalendarDate};
// Import the table reader - Purpose: Strict reading
use crate::comma_separated_values::{comma_separated_values_number, comma_separated_values_read, comma_separated_values_text};
// Import the error helper - Purpose: Refusals are schema errors
use crate::error_model::{error_model_schema, Outcome};
// Import serialization - Purpose: Plan kinds and date facts appear in reports
use serde::Serialize;
// Import the ordered set - Purpose: Find repeated rows
use std::collections::BTreeSet;

// Derive the usual traits - Purpose: Copy, compare, order and print
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
// Write the variants in snake case - Purpose: Match the file format
#[serde(rename_all = "snake_case")]
// Define the payment plan - Purpose: The two ways to pay
pub enum PlanKind {
    // Pay as you go - Purpose: The baseline
    OnDemand,
    // Promise to pay for a period - Purpose: The discounted plan
    Committed,
}

// Derive cloning and printing - Purpose: Rows are copied into options
#[derive(Clone, Debug)]
// Define one price row - Purpose: One offer for one chip-hour
pub struct PriceRow {
    // Hold the chip name - Purpose: Joins to the measurements
    pub accelerator: String,
    // Hold the plan - Purpose: How it is paid
    pub plan: PlanKind,
    // Hold the price - Purpose: Money per chip-hour
    pub price_per_hour: f64,
    // Hold the date - Purpose: Old prices are flagged
    pub price_date: CalendarDate,
    // Hold the term name - Purpose: Tell committed offers apart
    pub term_name: String,
}

// Derive printing - Purpose: Tests inspect tables
#[derive(Debug)]
// Define the price table - Purpose: All offers in one currency
pub struct PriceTable {
    // Hold the rows - Purpose: Sorted for determinism
    pub rows: Vec<PriceRow>,
    // Hold the currency - Purpose: Never mixed
    pub currency: String,
}

// Attach lookups - Purpose: Both calculations search the table
impl PriceTable {
    // Define a function called price_table_on_demand - Purpose: Find the baseline price or name the missing row
    pub fn price_table_on_demand(&self, accelerator: &str) -> Outcome<f64> {
        // Search the rows - Purpose: At most one exists
        let found = self.rows.iter().find(|row| row.plan == PlanKind::OnDemand && row.accelerator == accelerator);
        // Return the price or the gap - Purpose: Missing data is named
        found.map(|row| row.price_per_hour).ok_or_else(|| error_model_schema(&format!("the price table lacks the row: accelerator \"{accelerator}\", plan on_demand")))
    }

    // Define a function called price_table_committed - Purpose: List the committed offers, of one chip or of all
    pub fn price_table_committed<'a>(&'a self, accelerator: Option<&'a str>) -> impl Iterator<Item = &'a PriceRow> {
        // Filter the rows - Purpose: Keep table order
        self.rows.iter().filter(move |row| row.plan == PlanKind::Committed && accelerator.is_none_or(|name| row.accelerator == name))
    }
}

// Define a function called price_table_load - Purpose: Check every price before any arithmetic
pub fn price_table_load(bytes: &[u8]) -> Outcome<PriceTable> {
    // Name the table - Purpose: Error messages
    let what = "price table";
    // Read the rows - Purpose: Strict header
    let records = comma_separated_values_read(bytes, what, &["accelerator", "plan", "price_per_hour", "currency", "price_date"], &["term_name"])?;
    // Start the collections - Purpose: Rows, repeats and currencies
    let (mut rows, mut keys, mut currencies) = (Vec::new(), BTreeSet::new(), BTreeSet::new());
    // Check each row - Purpose: Values
    for record in &records {
        // Read the plan - Purpose: Two words only
        let plan = match comma_separated_values_text(record, "plan", what)?.as_str() {
            // Pay as you go - Purpose: Accept
            "on_demand" => PlanKind::OnDemand,
            // Commitment - Purpose: Accept
            "committed" => PlanKind::Committed,
            // Anything else - Purpose: Refuse
            other => return Err(error_model_schema(&format!("the price table has the unknown plan \"{}\"", other.escape_default()))),
        };
        // Read the date text - Purpose: Must be present
        let date_text = comma_separated_values_text(record, "price_date", what)?;
        // Build the row - Purpose: Typed values
        let row = PriceRow {
            // Read the chip name - Purpose: Required
            accelerator: comma_separated_values_text(record, "accelerator", what)?,
            // Keep the plan - Purpose: Already checked
            plan,
            // Read the price - Purpose: Above zero
            price_per_hour: comma_separated_values_number(record, "price_per_hour", what, false)?,
            // Read the date - Purpose: A real calendar day
            price_date: clock_parse_date(&date_text).ok_or_else(|| error_model_schema(&format!("the price table has a bad price_date \"{}\", expected YYYY-MM-DD", date_text.escape_default())))?,
            // Read the term - Purpose: Empty when absent
            term_name: record.get("term_name").cloned().unwrap_or_default(),
        };
        // Refuse a term on pay-as-you-go - Purpose: It has no meaning there
        if row.plan == PlanKind::OnDemand && !row.term_name.is_empty() {
            // Report it - Purpose: Name the chip
            return Err(error_model_schema(&format!("the on_demand row of \"{}\" must not carry a term_name", row.accelerator)));
        }
        // Refuse a repeated offer - Purpose: One price per offer
        if !keys.insert((row.accelerator.clone(), row.plan, row.term_name.clone())) {
            // Report it - Purpose: Name the chip
            return Err(error_model_schema(&format!("the price table repeats a row for \"{}\"", row.accelerator)));
        }
        // Note the currency - Purpose: Detect mixing
        currencies.insert(comma_separated_values_text(record, "currency", what)?);
        // Keep the row - Purpose: Store it
        rows.push(row);
    }
    // Refuse mixed currencies - Purpose: Money of two kinds cannot be compared
    if currencies.len() != 1 {
        // Report it - Purpose: List them
        return Err(error_model_schema(&format!("the price table mixes currencies: {}", currencies.into_iter().collect::<Vec<_>>().join(", "))));
    }
    // Sort the rows - Purpose: Input order must not change the report
    rows.sort_by(|left, right| (&left.accelerator, left.plan, &left.term_name).cmp(&(&right.accelerator, right.plan, &right.term_name)));
    // Return the table - Purpose: Hand it to the calculations
    Ok(PriceTable { rows, currency: currencies.pop_first().unwrap_or_default() })
}

// Derive printing and serialization - Purpose: The facts appear in reports
#[derive(Clone, Debug, Serialize)]
// Define the freshness facts - Purpose: Tell the reader how old the prices are
pub struct PriceFreshness {
    // Hold the report date - Purpose: Ages are measured from it
    pub report_date: String,
    // Hold the oldest date - Purpose: Worst case
    pub oldest_price_date: String,
    // Hold the newest date - Purpose: Best case
    pub newest_price_date: String,
    // Hold the oldest age - Purpose: Compared with the limit
    pub oldest_age_days: i64,
    // Hold the limit - Purpose: Show what was applied
    pub maximum_price_age_days: i64,
    // Hold the stale flag - Purpose: Warn the reader
    pub stale: bool,
    // Hold the future flag - Purpose: A date after the report is suspicious
    pub dated_after_report: bool,
}

// Define a function called price_table_freshness - Purpose: Measure the age of the prices
pub fn price_table_freshness(table: &PriceTable, report_date: CalendarDate, maximum_price_age_days: i64) -> PriceFreshness {
    // Number every price date - Purpose: Subtractable days
    let days: Vec<i64> = table.rows.iter().map(|row| clock_day_number(row.price_date)).collect();
    // Number the report date - Purpose: The reference
    let today = clock_day_number(report_date);
    // Find the oldest and newest - Purpose: A loaded table always has rows
    let (oldest, newest) = (days.iter().copied().min().unwrap_or(today), days.iter().copied().max().unwrap_or(today));
    // Format one day number - Purpose: Reports show dates
    let text = |day: i64| clock_format_date(crate::clock::clock_date_from_day_number(day));
    // Return the facts - Purpose: Hand them to the report
    PriceFreshness { report_date: clock_format_date(report_date), oldest_price_date: text(oldest), newest_price_date: text(newest), oldest_age_days: today - oldest, maximum_price_age_days, stale: today - oldest > maximum_price_age_days, dated_after_report: newest > today }
}
