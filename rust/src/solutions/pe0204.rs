//! PROBLEM
//!
//! A Hamming number is a positive number which has no prime factor larger than 5.
//! So the first few Hamming numbers are 1, 2, 3, 4, 5, 6, 8, 9, 10, 12, 15.
//! There are 1105 Hamming numbers not exceeding 10^8.
//!
//! We will call a positive number a generalised Hamming number of type n, if it has no prime
//! factor larger than n. Hence, the Hamming numbers are the generalised Hamming numbers of type 5.
//!
//! How many generalised Hamming numbers of type 100 are there which don't exceed 10^9?
//!
//! ANSWER: 2944730

use crate::util::primes_upto;

/// Counts `dec_primes[0]`-smooth numbers in `1..=n`, where `dec_primes` is sorted descending.
fn recursive_count(n: u64, dec_primes: &[u64]) -> u64 {
    if n == 0 {
        return 0;
    }
    let Some((&p, rest)) = dec_primes.split_first() else {
        return 1;
    };
    if p == 2 {
        return u64::from(u64::BITS - n.leading_zeros());
    }
    if n <= p {
        return n;
    }
    recursive_count(n, rest) + recursive_count(n / p, dec_primes)
}

pub fn solve(hamming: usize, limit: u64) -> u64 {
    let mut dec_primes: Vec<u64> = primes_upto(hamming).into_iter().map(|p| p as u64).collect();
    dec_primes.reverse();
    recursive_count(limit, &dec_primes)
}

pub fn solve_default() -> String {
    solve(100, 1_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution_small() {
        assert_eq!(1105, solve(5, 100_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("2944730", solve_default());
    }
}
