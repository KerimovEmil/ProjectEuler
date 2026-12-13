//! PROBLEM
//!
//! Euler discovered the remarkable quadratic formula:
//!
//! n^2 + n + 41
//!
//! It turns out that the formula will produce 40 primes for the consecutive integer values
//! 0 <= n <= 39. However, when n = 40, 40^2 + 40 + 41 = 40(40 + 1) + 41 is divisible by 41,
//! and certainly when n = 41, 41^2 + 41 + 41 is clearly divisible by 41.
//!
//! The incredible formula n^2 - 79n + 1601 was discovered, which produces 80 primes for the
//! consecutive values 0 <= n <= 79. The product of the coefficients, -79 and 1601, is -126479.
//!
//! Considering quadratics of the form:
//!
//! n^2 + an + b, where |a| < 1000 and |b| <= 1000
//!
//! where |n| is the modulus/absolute value of n, e.g. |11| = 11 and |-4| = 4.
//!
//! Find the product of the coefficients, a and b, for the quadratic expression that produces
//! the maximum number of primes for consecutive values of n, starting with n = 0.
//!
//! ANSWER: -59231

use crate::util::prime_sieve;

pub fn solve(a_max: i64, b_max: i64) -> i64 {
    let a_u = a_max as usize;
    let b_u = b_max as usize;
    let bound = a_u * a_u + (a_u + b_u) * a_u + b_u + 1000;
    let is_prime = prime_sieve(bound);

    let mut best_product = 0;
    let mut best_run = 0;
    for a in (-a_max + 1)..a_max {
        for b in -b_max..=b_max {
            let mut n: i64 = 0;
            loop {
                let val = n * n + a * n + b;
                if val < 2 || (val as usize) >= is_prime.len() || !is_prime[val as usize] {
                    break;
                }
                n += 1;
            }
            if n > best_run {
                best_run = n;
                best_product = a * b;
            }
        }
    }
    best_product
}

pub fn solve_default() -> String {
    solve(1000, 1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("-59231", solve_default());
    }
}
