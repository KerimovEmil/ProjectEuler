//! PROBLEM
//!
//! 2520 is the smallest number that can be divided by each of the numbers from 1 to 10 without any
//! remainder.
//!
//! What is the smallest positive number that is evenly divisible by all of the numbers from 1 to
//! 20?
//!
//! ANSWER: 232792560

use std::collections::BTreeMap;

use crate::util::primes_of_n;

pub fn lcm_factors(nums: &[u64]) -> BTreeMap<u64, u32> {
    let mut min_factors: BTreeMap<u64, u32> = BTreeMap::new();
    for &n in nums {
        for (p, exp) in primes_of_n(n) {
            let entry = min_factors.entry(p).or_insert(0);
            *entry = (*entry).max(exp);
        }
    }
    min_factors
}

pub fn solve(upper: u64) -> u64 {
    let nums: Vec<u64> = (2..=upper).collect();
    lcm_factors(&nums)
        .into_iter()
        .fold(1u64, |acc, (p, exp)| acc * p.pow(exp))
}

pub fn solve_default() -> String {
    solve(20).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timeit;

    #[test]
    fn test_sample() {
        assert_eq!(2520, solve(10));
    }

    #[test]
    fn test_solution() {
        let answer = timeit("PE0005", || solve(20));
        assert_eq!(232792560, answer);
    }
}
