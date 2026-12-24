// Bring in the shared samples - Purpose: One set of invented inputs
mod common;
// Import the break-even builder - Purpose: Exercise the real arithmetic
use accelerator_cost_planner::break_even::break_even_build;
// Import the plan builder and ranking choice - Purpose: Exercise the real arithmetic
use accelerator_cost_planner::cost_plan::{cost_plan_build, RankBy};
// Import the job and policy loaders - Purpose: Real parts, no stand-ins
use accelerator_cost_planner::job_description::{job_description_load_job, job_description_load_policy};
// Import the price table loader - Purpose: Real parts
use accelerator_cost_planner::price_table::{price_table_freshness, price_table_load, PlanKind};
// Import the step table loader - Purpose: Real parts
use accelerator_cost_planner::step_times::step_times_load;
// Import the usage loader - Purpose: Real parts
use accelerator_cost_planner::usage_table::usage_table_load;
// Import the samples - Purpose: Shorten the calls
use common::*;

// Define a function called build with a job, a policy and a ranking - Purpose: Run the real pipeline on the samples
fn build(job: &str, policy: Option<&str>, rank: RankBy) -> accelerator_cost_planner::cost_plan::Plan {
    // Load the prices - Purpose: Real loader
    let prices = price_table_load(PRICES.as_bytes()).unwrap();
    // Load the steps - Purpose: Real loader
    let steps = step_times_load(STEPS.as_bytes()).unwrap();
    // Load the job - Purpose: Real loader
    let job = job_description_load_job(job.as_bytes()).unwrap();
    // Load the policy - Purpose: Only when given
    let policy = policy.map(|text| job_description_load_policy(text.as_bytes()).unwrap());
    // Build the plan - Purpose: The answer under test
    cost_plan_build(&prices, &steps, &job, policy.as_ref(), common_report_date(), 90, rank).unwrap()
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: The hand-computed example, cheapest first
fn test_plan_matches_hand_computation() {
    // Build the plan - Purpose: Default ranking
    let plan = build(JOB, None, RankBy::Cost);
    // Small: 7200 x 0.5 / 3600 = 1 h x 2 = 2 - Purpose: Check the slower cheaper chip wins
    assert_eq!((plan.options[0].accelerator.as_str(), plan.options[0].training_cost), ("example_small", 2.0));
    // Large committed: 0.6 h x 3 / 0.75 = 2.4 - Purpose: Check the committed formula
    assert!(plan.options[1].plan == PlanKind::Committed && (plan.options[1].training_cost - 2.4).abs() < 1e-9);
    // Large on demand: 0.6 h x 6 = 3.6 - Purpose: Check the on-demand formula
    assert!((plan.options[2].training_cost - 3.6).abs() < 1e-9);
    // Idle fraction 0.1 / 0.5 and idle cost - Purpose: Check the measured waiting share
    assert!((plan.options[0].idle_fraction.unwrap() - 0.2).abs() < 1e-9 && (plan.options[0].idle_cost.unwrap() - 0.4).abs() < 1e-9);
    // Unmeasured idle stays absent - Purpose: Never invent a number
    assert!(plan.options[2].idle_fraction.is_none() && !plan.violation);
    // Formulas are shown - Purpose: Every number has its working
    assert!(plan.options[0].formulas.iter().any(|line| line.contains("7200 steps x 0.5 s / 3600 = 1 h")));
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Ranking by time and by idle fraction
fn test_plan_ranks_by_time_and_idle() {
    // Fastest first - Purpose: The large chip is faster
    assert_eq!(build(JOB, None, RankBy::Time).options[0].accelerator, "example_large");
    // Measured idle before unmeasured - Purpose: Unknown is never treated as zero
    assert_eq!(build(JOB, None, RankBy::Idle).options[0].accelerator, "example_small");
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: The policy fails only when the cheapest option is a committed one below the floor
fn test_policy_applies_to_a_cheapest_committed_option() {
    // A floor above the plan but cheapest is on demand - Purpose: No finding
    assert!(!build(JOB, Some("{\"minimum_utilization\":0.9}"), RankBy::Cost).violation);
    // Full use makes committed cost 1.8, the cheapest - Purpose: Below a floor of 1 is impossible, at the floor passes
    assert!(!build("{\"steps\":7200,\"planned_utilization\":1.0}", Some("{\"minimum_utilization\":1.0}"), RankBy::Cost).violation);
    // Use 0.95 gives 1.894 cheapest and below 0.99 - Purpose: A finding
    assert!(build("{\"steps\":7200,\"planned_utilization\":0.95}", Some("{\"minimum_utilization\":0.99}"), RankBy::Time).violation);
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: The folded-in linear path model adds stages to the training cost
fn test_whole_path_cost_is_linear() {
    // A job with a fixed cost and one stage - Purpose: 10 + 4 x 0.5 + 2 = 14
    let plan = build("{\"steps\":7200,\"planned_utilization\":0.75,\"fixed_path_cost\":10,\"path_stages\":[{\"stage_name\":\"storage\",\"quantity\":4,\"unit_price\":0.5}]}", None, RankBy::Cost);
    // Check the total - Purpose: Hand computed
    assert_eq!(plan.options[0].whole_path_cost, 14.0);
    // Check the printed formula - Purpose: Shown working
    assert!(plan.path_formula.contains("10 + 4 x 0.5 = 12"));
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Missing data names the missing row
fn test_missing_data_is_named() {
    // Prices without the large chip on demand - Purpose: The baseline is missing
    let prices = price_table_load(b"accelerator,plan,price_per_hour,currency,price_date\nexample_small,on_demand,2,USD,2026-12-01\n").unwrap();
    // Steps naming both chips - Purpose: One has no price
    let steps = step_times_load(STEPS.as_bytes()).unwrap();
    // Load the job - Purpose: Valid job
    let job = job_description_load_job(JOB.as_bytes()).unwrap();
    // Build - Purpose: Must fail
    let error = cost_plan_build(&prices, &steps, &job, None, common_report_date(), 90, RankBy::Cost).unwrap_err();
    // Check the message and code - Purpose: Exit two naming the row
    assert!(error.message.contains("example_large") && error.message.contains("on_demand") && error.error_model_exit_code() == 2);
    // A committed row without a planned share - Purpose: Also a refusal
    let job = job_description_load_job(b"{\"steps\":7200}").unwrap();
    // Build again - Purpose: Must name the missing field
    assert!(cost_plan_build(&price_table_load(PRICES.as_bytes()).unwrap(), &steps, &job, None, common_report_date(), 90, RankBy::Cost).unwrap_err().message.contains("planned_utilization"));
    // A job currency that differs - Purpose: No mixing
    let job = job_description_load_job(b"{\"steps\":7200,\"planned_utilization\":0.5,\"currency\":\"EUR\"}").unwrap();
    // Build again - Purpose: Must refuse
    assert!(cost_plan_build(&price_table_load(PRICES.as_bytes()).unwrap(), &steps, &job, None, common_report_date(), 90, RankBy::Cost).is_err());
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Break-even ratio and the cheaper plan
fn test_break_even_matches_hand_computation() {
    // Build the comparison - Purpose: 25 of 100 hours used
    let report = break_even_build(&price_table_load(PRICES.as_bytes()).unwrap(), &usage_table_load(USAGE.as_bytes()).unwrap(), common_report_date(), 90).unwrap();
    // Ratio 3 / 6 - Purpose: Half
    assert_eq!(report.offers[0].break_even_utilization, 0.5);
    // On demand 150 against committed 300 - Purpose: Pay as you go wins
    assert_eq!((report.usage[0].on_demand_cost, report.usage[0].committed_cost, report.usage[0].cheaper), (150.0, 300.0, PlanKind::OnDemand));
    // Use beyond the commitment is paid on demand - Purpose: 100 x 3 + 20 x 6 = 420
    let over = usage_table_load(b"accelerator,used_hours,committed_hours,term_name\nexample_large,120,100,one_year\n").unwrap();
    // Check it - Purpose: Committed wins
    assert_eq!(break_even_build(&price_table_load(PRICES.as_bytes()).unwrap(), &over, common_report_date(), 90).unwrap().usage[0].committed_cost, 420.0);
    // An unknown term is named - Purpose: Missing row
    let unknown = usage_table_load(b"accelerator,used_hours,committed_hours\nexample_small,1,2\n").unwrap();
    // Check it - Purpose: Refused
    assert!(break_even_build(&price_table_load(PRICES.as_bytes()).unwrap(), &unknown, common_report_date(), 90).unwrap_err().message.contains("example_small"));
}

// Mark as a test - Purpose: Run under the harness
#[test]
// Define the test - Purpose: Old price tables are flagged
fn test_freshness_flags_old_prices() {
    // Load the prices - Purpose: Oldest date 2026-11-01 is 53 days before
    let prices = price_table_load(PRICES.as_bytes()).unwrap();
    // Within the limit - Purpose: Not flagged
    assert!(!price_table_freshness(&prices, common_report_date(), 53).stale);
    // Past the limit - Purpose: Flagged
    let dates = price_table_freshness(&prices, common_report_date(), 52);
    // Check the facts - Purpose: Age and dates
    assert!(dates.stale && dates.oldest_age_days == 53 && dates.oldest_price_date == "2026-11-01" && dates.newest_price_date == "2026-12-01" && !dates.dated_after_report);
}
