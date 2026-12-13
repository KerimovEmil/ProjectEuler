//! PROBLEM
//!
//! The number 3797 has an interesting property. Being prime itself, it is possible to continuously remove digits from left
//! to right, and remain prime at each stage: 3797, 797, 97, and 7. Similarly we can work from right to left:
//! 3797, 379, 37, and 3.
//!
//! Find the sum of the only eleven primes that are both truncatable from left to right and right to left.
//! NOTE: 2, 3, 5, and 7 are not considered to be truncatable primes.
//!
//! ANSWER: 748317

use crate::util::prime_sieve;

fn is_truncatable_prime(prime: usize, sieve: &[bool]) -> bool {
    if prime < 10 {
        return false;
    }

    let mut trunc_l = prime;
    let mut pow10 = 1usize;
    while trunc_l >= 10 {
        trunc_l /= 10;
        pow10 *= 10;
        if !sieve[trunc_l] {
            return false;
        }
    }

    let mut trunc_r = prime;
    while pow10 >= 10 {
        trunc_r %= pow10;
        if !sieve[trunc_r] {
            return false;
        }
        pow10 /= 10;
    }

    true
}

pub fn solve(max_int: usize) -> usize {
    let sieve = prime_sieve(max_int);
    sieve
        .iter()
        .enumerate()
        .filter_map(|(p, &is_p)| (is_p && is_truncatable_prime(p, &sieve)).then_some(p))
        .sum()
}

pub fn solve_default() -> String {
    solve(800_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("748317", solve_default());
    }
}
