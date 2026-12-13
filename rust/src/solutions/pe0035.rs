//! PROBLEM
//!
//! The number, 197, is called a circular prime because all rotations of the digits: 197, 971, and 719,
//! are themselves prime.
//! There are thirteen such primes below 100: 2, 3, 5, 7, 11, 13, 17, 31, 37, 71, 73, 79, and 97.
//! How many circular primes are there below one million?
//!
//! ANSWER: 55

use crate::util::prime_sieve;

fn is_circular_prime(prime: usize, sieve: &[bool]) -> bool {
    let mut digits = 1u32;
    let mut pow10 = 1usize;
    let mut tmp = prime;
    while tmp >= 10 {
        tmp /= 10;
        pow10 *= 10;
        digits += 1;
    }

    let mut rotated = prime;
    for _ in 0..digits - 1 {
        rotated = (rotated % pow10) * 10 + rotated / pow10;
        if rotated >= sieve.len() || !sieve[rotated] {
            return false;
        }
    }
    true
}

pub fn solve(n: usize) -> usize {
    let sieve = prime_sieve(n);
    sieve
        .iter()
        .enumerate()
        .filter(|&(p, &is_p)| is_p && is_circular_prime(p, &sieve))
        .count()
}

pub fn solve_default() -> String {
    solve(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("55", solve_default());
    }
}
