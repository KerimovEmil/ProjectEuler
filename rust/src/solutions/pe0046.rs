//! PROBLEM
//!
//! What is the smallest odd composite that cannot be written as the sum of a prime and twice a square?
//!
//! ANSWER: 5777

use std::collections::HashSet;

use crate::util::primes_upto;

pub fn solve(max_potential: usize) -> usize {
    let primes = primes_upto(max_potential);
    let max_root = (max_potential as f64).sqrt() as usize;
    let squares: Vec<usize> = (0..max_root).map(|x| x * x).collect();

    let mut num_set: HashSet<usize> = (3..max_potential).step_by(2).collect();
    for &p in &primes {
        for &sq in &squares {
            num_set.remove(&(p + 2 * sq));
        }
    }

    *num_set.iter().min().expect("no counterexample found")
}

pub fn solve_default() -> String {
    solve(10_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("5777", solve_default());
    }
}
