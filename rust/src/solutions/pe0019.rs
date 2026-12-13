//! PROBLEM
//!
//! You are given the following information, but you may prefer to do some research for yourself.
//!
//! 1 Jan 1900 was a Monday.
//! Thirty days hath September,
//! April, June and November.
//! All the rest have thirty-one,
//! Saving February alone,
//! Which has twenty-eight, rain or shine.
//! And on leap years, twenty-nine.
//!
//! A leap year occurs on any year evenly divisible by 4, but not on a century unless it is
//! divisible by 400.
//!
//! How many Sundays fell on the first of the month during the twentieth century
//! (1 Jan 1901 to 31 Dec 2000)?
//!
//! ANSWER: 171

fn is_leap(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

pub fn solve(start_year: u32, end_year: u32) -> u32 {
    // 1 Jan 1900 was a Monday. Represent weekdays as 0 = Monday ... 6 = Sunday.
    // Count the day of the week of the 1st of each month.
    let month_lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

    let mut sunday_count = 0;
    // Day-of-week of 1 Jan 1900
    let mut dow = 0;

    for year in 1900..=end_year {
        for (month, &base_days) in month_lengths.iter().enumerate() {
            if year >= start_year && dow == 6 {
                sunday_count += 1;
            }
            let days = if month == 1 && is_leap(year) {
                base_days + 1
            } else {
                base_days
            };
            dow = (dow + days) % 7;
        }
    }

    sunday_count
}

pub fn solve_default() -> String {
    solve(1901, 2000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("171", solve_default());
    }
}
