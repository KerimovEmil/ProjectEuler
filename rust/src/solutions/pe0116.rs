//! PROBLEM 116: Red, Green or Blue Tiles
//!
//! A row of grey square tiles is to have a number of its tiles replaced with coloured oblong tiles
//! chosen from red (length two), green (length three), or blue (length four).
//!
//! How many different ways can the grey tiles in a row measuring fifty units in length be replaced
//! if colours cannot be mixed and at least one coloured tile must be used?
//!
//! ANSWER: 20492570929

use crate::util::combin;

pub fn solve(n: u64) -> u128 {
    let red: u128 = (1..=n / 2).map(|i| combin(n - i, n - 2 * i)).sum();
    let green: u128 = (1..=n / 3).map(|i| combin(n - 2 * i, n - 3 * i)).sum();
    let blue: u128 = (1..=n / 4).map(|i| combin(n - 3 * i, n - 4 * i)).sum();
    red + green + blue
}

pub fn solve_default() -> String {
    solve(50).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_solution() {
        assert_eq!(12, solve(5));
    }

    #[test]
    fn test_solution() {
        assert_eq!("20492570929", solve_default());
    }
}
