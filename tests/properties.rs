// Import the plan builder - Purpose: The arithmetic under test
use accelerator_cost_planner::cost_plan::{cost_plan_build, Plan, RankBy};
// Import the job loader - Purpose: Real parts
use accelerator_cost_planner::job_description::job_description_load_job;
// Import the price loader and plan kind - Purpose: Real parts
use accelerator_cost_planner::price_table::{price_table_load, PlanKind};
// Import the step loader - Purpose: Real parts
use accelerator_cost_planner::step_times::step_times_load;
// Import the date type - Purpose: A fixed day
use accelerator_cost_planner::clock::CalendarDate;
// Import the property tools - Purpose: Many random cases
use proptest::prelude::*;

// Define a function called build with numbers - Purpose: One chip with both plans
fn build(on_demand: f64, committed: f64, steps: u32, seconds: f64, share: f64) -> Plan {
    // Write the price table - Purpose: Random prices
    let prices = price_table_load(format!("accelerator,plan,price_per_hour,currency,price_date\nc,on_demand,{on_demand},USD,2026-01-01\nc,committed,{committed},USD,2026-01-01\n").as_bytes()).unwrap();
    // Write the step table - Purpose: Random step time
    let rows = step_times_load(format!("accelerator,device_count,step_seconds,measurement_source\nc,4,{seconds},s\n").as_bytes()).unwrap();
    // Write the job - Purpose: Random size and share
    let job = job_description_load_job(format!("{{\"steps\":{steps},\"planned_utilization\":{share}}}").as_bytes()).unwrap();
    // Build - Purpose: The answer
    cost_plan_build(&prices, &rows, &job, None, CalendarDate { year: 2026, month: 1, day: 2 }, 90, RankBy::Cost).unwrap()
}

// Define a function called cost with a plan and a kind - Purpose: Pick one option
fn cost(plan: &Plan, kind: PlanKind) -> f64 {
    // Return its cost - Purpose: For comparison
    plan.options.iter().find(|option| option.plan == kind).unwrap().training_cost
}

// Declare the properties - Purpose: Rules that hold for every input
proptest! {
    // Mark as a test - Purpose: Run under the harness
    #[test]
    // Define the property - Purpose: More steps never cost less, and options are sorted
    fn test_cost_grows_with_steps(price in 0.01f64..1000.0, steps in 1u32..1_000_000, seconds in 0.001f64..100.0, share in 0.01f64..1.0) {
        // Build both sizes - Purpose: Compare
        let (small, large) = (build(price, price / 2.0, steps, seconds, share), build(price, price / 2.0, steps + 1, seconds, share));
        // Check growth - Purpose: Monotonic
        prop_assert!(cost(&large, PlanKind::OnDemand) > cost(&small, PlanKind::OnDemand));
        // Check order - Purpose: Cheapest first
        prop_assert!(small.options[0].training_cost <= small.options[1].training_cost);
    }

    // Mark as a test - Purpose: Run under the harness
    #[test]
    // Define the property - Purpose: At the break-even share both plans cost the same
    fn test_break_even_share_equalizes_costs(price in 0.01f64..1000.0, discount in 0.05f64..0.95, steps in 1u32..1_000_000, seconds in 0.001f64..100.0) {
        // Plan exactly at the break-even share - Purpose: committed / on demand
        let committed = price * discount;
        // Build - Purpose: The share equals the ratio
        let plan = build(price, committed, steps, seconds, committed / price);
        // Compare with a relative tolerance - Purpose: Floating point rounding
        prop_assert!((cost(&plan, PlanKind::Committed) / cost(&plan, PlanKind::OnDemand) - 1.0).abs() < 1e-9);
    }

    // Mark as a test - Purpose: Run under the harness
    #[test]
    // Define the property - Purpose: No bytes make any loader panic
    fn test_loaders_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..300)) {
        // Try the price loader - Purpose: Result, never a crash
        let _ = price_table_load(&bytes);
        // Try the job loader - Purpose: Result, never a crash
        let _ = job_description_load_job(&bytes);
    }
}
