//! PROBLEM
//!
//! The first known prime found to exceed one million digits was discovered in 1999,
//! and is a Mersenne prime of the form 2^6972593 - 1; it contains exactly 2,098,960 digits.
//! Subsequently other Mersenne primes, of the form 2^p - 1, have been found which contain more digits.
//!
//! However, in 2004 there was found a massive non-Mersenne prime which contains 2,357,207 digits:
//! 28433 * 2^7830457 + 1.
//!
//! Find the last ten digits of this prime number.
//!
//! ANSWER: 8739992577

use crate::util::mod_pow;

/// Find the last `last_num_digits` digits of `k * 2^exp + 1`.
pub fn solve(last_num_digits: u32, k: u64, exp: u64) -> u64 {
    let mod_n = 10u64.pow(last_num_digits);
    let p = mod_pow(2, exp, mod_n);
    ((u128::from(k) * u128::from(p) + 1) % u128::from(mod_n)) as u64
}

pub fn solve_default() -> String {
    solve(10, 28433, 7_830_457).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("8739992577", solve_default());
    }
}
