//! PROBLEM
//!
//! A composite is a number containing at least two prime factors. For example, 15 = 3 × 5; 9 = 3 × 3; 12 = 2 × 2 × 3.
//!
//! There are ten composites below thirty containing precisely two, not necessarily distinct, prime factors:
//! 4, 6, 9, 10, 14, 15, 21, 22, 25, 26.
//!
//! How many composite integers, n < 10^8, have precisely two, not necessarily distinct, prime factors?
//!
//! ANSWER: 17427258

use crate::util::primes_upto;

/// Counts semiprimes strictly less than `n`:
/// sum_{p <= sqrt(n - 1)} (pi((n - 1) / p) - pi(p) + 1).
pub fn solve(n: usize) -> usize {
    if n < 4 {
        return 0;
    }
    let limit = n - 1;
    let primes = primes_upto(limit / 2);

    let mut count = 0usize;
    let mut upper = primes.len();
    for (i, &p) in primes.iter().enumerate() {
        if p > limit / p {
            break;
        }
        let max_q = limit / p;
        upper = primes[..upper].partition_point(|&q| q <= max_q);
        count += upper - i;
    }
    count
}

pub fn solve_default() -> String {
    solve(100_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(10, solve(30));
    }

    #[test]
    fn test_solution() {
        assert_eq!("17427258", solve_default());
    }
}
