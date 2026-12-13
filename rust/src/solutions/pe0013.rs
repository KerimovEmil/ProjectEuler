//! PROBLEM
//!
//! Work out the first ten digits of the sum of the one-hundred 50-digit numbers
//! in `p013_numbers.txt`.
//!
//! ANSWER: 5537376230

use crate::util::problem_data_path;
use num_bigint::BigUint;
use std::fs;

pub fn solve(numbers: &[BigUint]) -> String {
    let total = numbers.iter().fold(BigUint::from(0u32), |acc, x| acc + x);
    total.to_string()[..10].to_string()
}

pub fn solve_default() -> String {
    let content = fs::read_to_string(problem_data_path("p013_numbers.txt"))
        .expect("failed to read p013_numbers.txt");
    let numbers: Vec<BigUint> = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.parse::<BigUint>()
                .expect("invalid integer in p013_numbers.txt")
        })
        .collect();
    solve(&numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("5537376230", solve_default());
    }
}
