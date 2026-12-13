//! Project Euler Problem 500: Problem 500!!!

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::util::{primes_upto, timeit};

pub fn solve(k: usize, modulus: u64) -> u64 {
    timeit("PE0500", || {
        // The 500,500th prime is 7,370,029.
        let limit = if k >= 500_500 { 7_400_000 } else { 100 };
        let primes = primes_upto(limit);

        let mut heap: BinaryHeap<Reverse<u64>> = primes
            .into_iter()
            .take(k)
            .map(|p| Reverse(p as u64))
            .collect();

        let mut ans = 1u64;
        for _ in 0..k {
            let Reverse(val) = heap.pop().expect("heap must not be empty");
            ans = (ans * (val % modulus)) % modulus;
            heap.push(Reverse(val * val));
        }

        ans
    })
}

pub fn solve_default() -> String {
    solve(500_500, 500_500_507).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() {
        assert_eq!(120, solve(4, 1_000_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("35407281", solve_default());
    }
}
