// Import the system time pieces - Purpose: Read the computer's clock
use std::time::{SystemTime, UNIX_EPOCH};

// Derive the usual traits - Purpose: Copy, compare and print dates
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define a calendar date - Purpose: Prices and reports are dated by day
pub struct CalendarDate {
    // Hold the year - Purpose: Part of the date
    pub year: i64,
    // Hold the month - Purpose: Part of the date
    pub month: i64,
    // Hold the day - Purpose: Part of the date
    pub day: i64,
}

// Define the clock seam - Purpose: Tests replace the real clock
pub trait Clock {
    // Declare asking for today - Purpose: The one question the tool asks
    fn clock_today(&self) -> CalendarDate;
}

// Define a clock that never moves - Purpose: Reproducible runs
pub struct FixedClock(pub CalendarDate);

// Implement the seam for the fixed clock - Purpose: Return the held date
impl Clock for FixedClock {
    // Define asking for today - Purpose: The held date
    fn clock_today(&self) -> CalendarDate {
        // Return the date - Purpose: Never changes
        self.0
    }
}

// Define the real clock - Purpose: Used by the program
pub struct SystemClock;

// Implement the seam for the real clock - Purpose: Use coordinated universal time
impl Clock for SystemClock {
    // Define asking for today - Purpose: Read the computer
    fn clock_today(&self) -> CalendarDate {
        // Count whole days since 1970 - Purpose: A clock before 1970 counts as day zero
        let days = SystemTime::now().duration_since(UNIX_EPOCH).map(|span| span.as_secs() / 86_400).unwrap_or(0);
        // Turn the count into a date - Purpose: Calendar arithmetic
        clock_date_from_day_number(days as i64)
    }
}

// Define a function called clock_day_number - Purpose: Count days since 1970-01-01 so dates can be subtracted
pub fn clock_day_number(date: CalendarDate) -> i64 {
    // Treat January and February as the end of the previous year - Purpose: The leap day falls last
    let year = if date.month <= 2 { date.year - 1 } else { date.year };
    // Find the four-hundred-year era - Purpose: The calendar repeats every era
    let era = year.div_euclid(400);
    // Find the year inside the era - Purpose: Between 0 and 399
    let year_of_era = year - era * 400;
    // Find the month counted from March - Purpose: Month lengths become regular
    let shifted = if date.month > 2 { date.month - 3 } else { date.month + 9 };
    // Find the day inside the year - Purpose: Regular month formula
    let day_of_year = (153 * shifted + 2) / 5 + date.day - 1;
    // Find the day inside the era - Purpose: Add the leap days
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    // Return the count since 1970 - Purpose: Shift the origin
    era * 146_097 + day_of_era - 719_468
}

// Define a function called clock_date_from_day_number - Purpose: Reverse the day count
pub fn clock_date_from_day_number(days: i64) -> CalendarDate {
    // Start from a year that is never too late - Purpose: A year has at most 366 days
    let mut year = 1970 + days.div_euclid(366);
    // Advance while the next year has begun - Purpose: Find the year
    while clock_day_number(CalendarDate { year: year + 1, month: 1, day: 1 }) <= days {
        // Move forward - Purpose: One year at a time
        year += 1;
    }
    // Start at January - Purpose: Find the month
    let mut month = 1;
    // Advance while the next month has begun - Purpose: Stop at December
    while month < 12 && clock_day_number(CalendarDate { year, month: month + 1, day: 1 }) <= days {
        // Move forward - Purpose: One month at a time
        month += 1;
    }
    // Return the date with the remaining days - Purpose: Days count from one
    CalendarDate { year, month, day: days - clock_day_number(CalendarDate { year, month, day: 1 }) + 1 }
}

// Define a function called clock_parse_date - Purpose: Accept exactly the form YYYY-MM-DD
pub fn clock_parse_date(text: &str) -> Option<CalendarDate> {
    // Check the shape - Purpose: Four digits, two digits, two digits
    let shaped = text.len() == 10 && text.bytes().enumerate().all(|(index, byte)| if index == 4 || index == 7 { byte == b'-' } else { byte.is_ascii_digit() });
    // Refuse other shapes - Purpose: No guessing
    if !shaped {
        // Report no date - Purpose: The caller explains
        return None;
    }
    // Read the three numbers - Purpose: The shape guarantees they are digits
    let date = CalendarDate { year: text[0..4].parse().ok()?, month: text[5..7].parse().ok()?, day: text[8..10].parse().ok()? };
    // Refuse days that do not exist - Purpose: A round trip changes an impossible date
    ((1..=12).contains(&date.month) && date.day >= 1 && clock_date_from_day_number(clock_day_number(date)) == date).then_some(date)
}

// Define a function called clock_format_date - Purpose: Write a date back in the same form
pub fn clock_format_date(date: CalendarDate) -> String {
    // Return the padded text - Purpose: YYYY-MM-DD
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}
