// Import the date type - Purpose: Tests fix the report date
use accelerator_cost_planner::clock::CalendarDate;

// Allow this sample to be unused in some test programs - Purpose: Each test file compiles its own copy
#[allow(dead_code)]
// Define the sample price table text - Purpose: Invented prices for invented chips, shared by the tests
pub const PRICES: &str = "accelerator,plan,price_per_hour,currency,price_date,term_name\nexample_small,on_demand,2,USD,2026-12-01,\nexample_large,on_demand,6,USD,2026-12-01,\nexample_large,committed,3,USD,2026-11-01,one_year\n";
// Allow this sample to be unused in some test programs - Purpose: Each test file compiles its own copy
#[allow(dead_code)]
// Define the sample step table text - Purpose: One measured row per invented chip
pub const STEPS: &str = "accelerator,device_count,step_seconds,measurement_source,idle_seconds_per_step\nexample_small,1,0.5,bench run a,0.1\nexample_large,1,0.3,bench run b,\n";
// Allow this sample to be unused in some test programs - Purpose: Each test file compiles its own copy
#[allow(dead_code)]
// Define the sample job text - Purpose: A job of 7200 steps planned at three quarters use
pub const JOB: &str = "{\"steps\":7200,\"planned_utilization\":0.75}";
// Allow this sample to be unused in some test programs - Purpose: Each test file compiles its own copy
#[allow(dead_code)]
// Define the sample usage text - Purpose: One commitment used a quarter of the time
pub const USAGE: &str = "accelerator,used_hours,committed_hours,term_name\nexample_large,25,100,one_year\n";

// Allow this helper to be unused in some test programs - Purpose: Each test file compiles its own copy
#[allow(dead_code)]
// Define a function called common_report_date - Purpose: One fixed day for every test
pub fn common_report_date() -> CalendarDate {
    // Return the day - Purpose: Freshness results stay the same forever
    CalendarDate { year: 2026, month: 12, day: 24 }
}
