//! PROBLEM
//!
//! Find the difference between the sum of the squares of the first one hundred natural numbers and
//! the square of the sum.
//!
//! ANSWER: 25164150
//!
//! square sum = (1 + 2 + 3 + ... + n)^2 = (n * (n + 1) / 2)^2
//! sum squares = 1^2 + 2^2 + 3^2 + ... + n^2 = n * (n + 1) * (2n + 1) / 6

pub fn square_sum(n: u64) -> u64 {
    let s = n * (n + 1) / 2;
    s * s
}

pub fn sum_squares(n: u64) -> u64 {
    n * (n + 1) * (2 * n + 1) / 6
}

pub fn solve(n: u64) -> u64 {
    square_sum(n) - sum_squares(n)
}

pub fn solve_default() -> String {
    solve(100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timeit;

    #[test]
    fn test_sample() {
        assert_eq!(2640, solve(10));
    }

    #[test]
    fn test_solution() {
        let answer = timeit("PE0006", || solve(100));
        assert_eq!(25164150, answer);
    }
}
