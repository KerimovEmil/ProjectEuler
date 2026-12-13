//! PROBLEM
//!
//! By listing the first six prime numbers: 2, 3, 5, 7, 11, and 13, we can see that the 6th prime
//! is 13.
//!
//! What is the 10 001st prime number?
//!
//! ANSWER: 104743

use crate::util::{count_primes_upto, prime_sieve};

pub fn solve(n: usize) -> usize {
    // The nth prime is less than n * (log n + log log n) for n >= 6, so sieve up to that bound.
    let mut bound = if n < 10 {
        (n as f64 * 10.0_f64.sqrt()) as usize
    } else {
        let bit_len = (usize::BITS - n.leading_zeros()) as f64;
        (n as f64 * (bit_len * std::f64::consts::LN_2 + 4.0)) as usize
    };

    while count_primes_upto(bound) < n {
        bound *= 2;
    }

    let sieved = prime_sieve(bound);
    let mut count = 0;
    for (i, &is_prime) in sieved.iter().enumerate().skip(2) {
        if is_prime {
            count += 1;
            if count == n {
                return i;
            }
        }
    }

    unreachable!("bound is guaranteed to contain at least n primes")
}

pub fn solve_default() -> String {
    solve(10_001).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timeit;

    #[test]
    fn test_sample() {
        assert_eq!(13, solve(6));
    }

    #[test]
    fn test_solution() {
        let answer = timeit("PE0007", || solve(10_001));
        assert_eq!(104743, answer);
    }
}
