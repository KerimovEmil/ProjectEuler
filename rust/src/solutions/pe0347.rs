//! PROBLEM
//!
//! The largest integer <= 100 that is only divisible by both the primes 2 and 3 is 96, as 96 = 32 * 3 = 2^5 * 3.
//! For two distinct primes p and q let M(p, q, N) be the largest positive integer <= N only divisible by both
//! p and q and M(p, q, N) = 0 if such a positive integer does not exist.
//!
//! Let S(N) be the sum of all distinct M(p, q, N). S(100) = 2262.
//!
//! Find S(10 000 000).
//!
//! ANSWER: 11109800204052

use crate::util::primes_upto;

/// For primes p, q, find the maximum n = p^x * q^y such that n <= limit.
fn max_multiplier(p: u64, q: u64, limit: u64) -> u64 {
    let mut multiplier = 1u64;
    while multiplier * p <= limit {
        multiplier *= p;
    }
    let mut max_mult = multiplier;

    while multiplier.is_multiple_of(p) {
        multiplier /= p;
        while multiplier * q <= limit {
            multiplier *= q;
        }
        max_mult = max_mult.max(multiplier);
    }

    max_mult
}

pub fn solve(limit: u64) -> u64 {
    let ls_primes = primes_upto((limit / 2) as usize);
    let mut total = 0u64;

    for (i, &p_usize) in ls_primes.iter().enumerate() {
        let p = p_usize as u64;
        if p * p > limit {
            break;
        }
        for &q_usize in &ls_primes[i + 1..] {
            let q = q_usize as u64;
            let n = p * q;
            if n > limit {
                break;
            }
            let mult = max_multiplier(p, q, limit / n);
            total += n * mult;
        }
    }

    total
}

pub fn solve_default() -> String {
    solve(10_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_solution() {
        assert_eq!(2262, solve(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("11109800204052", solve_default());
    }
}
