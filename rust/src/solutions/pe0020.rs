//! PROBLEM
//!
//! n! means n x (n - 1) x ... x 3 x 2 x 1
//!
//! For example, 10! = 10 x 9 x ... x 3 x 2 x 1 = 3628800,
//! and the sum of the digits in the number 10! is 3 + 6 + 2 + 8 + 8 + 0 + 0 = 27.
//!
//! Find the sum of the digits in the number 100!
//!
//! ANSWER: 648

use num_bigint::BigUint;

pub fn solve(n: u32) -> u64 {
    let mut factorial = BigUint::from(1u32);
    for i in 2..=n {
        factorial *= i;
    }
    factorial
        .to_string()
        .bytes()
        .map(|b| u64::from(b - b'0'))
        .sum()
}

pub fn solve_default() -> String {
    solve(100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("648", solve_default());
    }
}
