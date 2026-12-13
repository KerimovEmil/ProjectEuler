//! PROBLEM
//!
//! The four adjacent digits in the 1000-digit number that have the greatest product are
//! 9 x 9 x 8 x 9 = 5832.
//!
//! Find the thirteen adjacent digits in the 1000-digit number that have the greatest product.
//! What is the value of this product?
//!
//! ANSWER: 23514624000

use std::fs;

use crate::util::problem_data_path;

pub fn load_series() -> String {
    let raw = fs::read_to_string(problem_data_path("p008_series.txt"))
        .expect("failed to read problem_data/p008_series.txt");
    raw.split_whitespace().collect()
}

pub fn solve(series: &str, window_len: usize) -> u64 {
    let digits: Vec<u64> = series.bytes().map(|b| u64::from(b - b'0')).collect();

    digits
        .windows(window_len)
        .map(|w| w.iter().product())
        .max()
        .unwrap_or(0)
}

pub fn solve_default() -> String {
    let series = load_series();
    solve(&series, 13).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timeit;

    #[test]
    fn test_sample() {
        assert_eq!(5832, solve("731671765313306249192251199890", 4));
    }

    #[test]
    fn test_solution() {
        let series = load_series();
        let answer = timeit("PE0008", || solve(&series, 13));
        assert_eq!(23514624000, answer);
    }
}
