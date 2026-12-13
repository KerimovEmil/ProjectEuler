//! PROBLEM
//!
//! If we list all the natural numbers below 10 that are multiples of 3 or 5, we get 3, 5, 6 and 9.
//! The sum of these multiples is 23.
//!
//! Find the sum of all the multiples of 3 or 5 below 1000.
//!
//! ANSWER: 233168

pub fn solve(limit: u64) -> u64 {
    (1..limit).filter(|&i| i % 3 == 0 || i % 5 == 0).sum()
}

pub fn solve_default() -> String {
    solve(1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timeit;

    #[test]
    fn test_sample() {
        assert_eq!(23, solve(10));
    }

    #[test]
    fn test_solution() {
        let answer = timeit("PE0001", || solve(1000));
        assert_eq!(233168, answer);
    }
}
