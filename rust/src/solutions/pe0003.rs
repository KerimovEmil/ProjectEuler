//! PROBLEM
//!
//! The prime factors of 13195 are 5, 7, 13 and 29.
//!
//! What is the largest prime factor of the number 600851475143 ?
//!
//! ANSWER: 6857

use crate::util::primes_of_n;

pub fn solve(num: u64) -> u64 {
    primes_of_n(num).keys().copied().max().unwrap_or(0)
}

pub fn solve_default() -> String {
    solve(600_851_475_143).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timeit;

    #[test]
    fn test_sample() {
        assert_eq!(29, solve(13_195));
    }

    #[test]
    fn test_solution() {
        let answer = timeit("PE0003", || solve(600_851_475_143));
        assert_eq!(6857, answer);
    }
}
