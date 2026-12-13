//! PROBLEM
//!
//! 2^15 = 32768 and the sum of its digits is 3 + 2 + 7 + 6 + 8 = 26.
//!
//! What is the sum of the digits of the number 2^1000?
//!
//! ANSWER: 1366

use num_bigint::BigUint;

pub fn solve(base: u32, expo: u32) -> u64 {
    BigUint::from(base)
        .pow(expo)
        .to_string()
        .bytes()
        .map(|b| u64::from(b - b'0'))
        .sum()
}

pub fn solve_default() -> String {
    solve(2, 1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("1366", solve_default());
    }
}
