//! PROBLEM
//!
//! For a prime p let S(p) = (sum_{k=1}^{5} (p - k)!) mod p.
//!
//! For example, if p = 7, S(7) = 4.
//! It can be verified that sum S(p) = 480 for 5 <= p < 100.
//!
//! Find sum S(p) for 5 <= p < 10^8.
//!
//! ANSWER: 139602943319822

use crate::util::{mod_inv, primes_upto};

/// By Wilson's theorem, S(p) = -3/8 (mod p).
fn s(p: u64) -> u64 {
    ((p - 3) * mod_inv(8 % p, p)) % p
}

pub fn solve(n: usize) -> u64 {
    if n <= 5 {
        return 0;
    }
    let primes = primes_upto(n - 1);
    primes
        .into_iter()
        .filter(|&p| p >= 5)
        .map(|p| s(p as u64))
        .sum()
}

pub fn solve_default() -> String {
    solve(100_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_n() {
        assert_eq!(480, solve(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("139602943319822", solve_default());
    }
}
