//! PROBLEM
//!
//! The binomial coefficient comb(10, 3) = 120.
//! 120 = 2^3 * 3 * 5 = 2 * 2 * 2 * 3 * 5, and 2 + 2 + 2 + 3 + 5 = 14.
//! So the sum of the terms in the prime factorisation of comb(10, 3) is 14.
//!
//! Find the sum of the terms in the prime factorisation of comb(20,000,000, 15,000,000).
//!
//! ANSWER: 7526965179680

use crate::util::primes_upto;

pub fn sum_prime_factors_binomial(n: u64, k: u64) -> u64 {
    let m = n - k;
    let primes = primes_upto(n as usize);
    let limit_sqrt = n.isqrt();

    let mut total = 0u64;
    for p_usize in primes {
        let p = p_usize as u64;
        if p <= limit_sqrt {
            let mut pk = p;
            let mut exp = 0u64;
            while pk <= n {
                exp += (n / pk) - (k / pk) - (m / pk);
                match pk.checked_mul(p) {
                    Some(next) => pk = next,
                    None => break,
                }
            }
            total += p * exp;
        } else {
            let exp = (n / p) - (k / p) - (m / p);
            total += p * exp;
        }
    }

    total
}

pub fn solve_default() -> String {
    sum_prime_factors_binomial(20_000_000, 15_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(14, sum_prime_factors_binomial(10, 3));
    }

    #[test]
    fn test_solution() {
        assert_eq!("7526965179680", solve_default());
    }
}
