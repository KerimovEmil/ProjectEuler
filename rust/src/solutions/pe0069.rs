//! PROBLEM
//!
//! Euler's Totient function, φ(n), is used to determine the number of numbers less
//! than n which are relatively prime to n. For example, as 1, 2, 4, 5, 7, and 8, are all less than nine
//! and relatively prime to nine, φ(9)=6.
//!
//! Find the value of n <= 1,000,000 for which n / φ(n) is a maximum.
//!
//! ANSWER: 510510

use crate::util::primes_upto;

// Since phi(n) = n * prod_{p | n} (1 - 1/p), maximizing n / phi(n) is equivalent to
// minimizing prod_{p | n} (1 - 1/p), which is achieved by taking the product of the
// smallest consecutive primes not exceeding the limit.

pub fn solve(limit: u64, max_prime: usize) -> u64 {
    let primes = primes_upto(max_prime);
    let mut output = 1u64;
    for p in primes {
        let p = p as u64;
        if output * p > limit {
            return output;
        }
        output *= p;
    }
    panic!("Max prime is not large enough");
}

pub fn solve_default() -> String {
    solve(1_000_000, 100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("510510", solve_default());
    }
}
