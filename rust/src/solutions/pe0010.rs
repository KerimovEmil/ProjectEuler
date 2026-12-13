//! PROBLEM
//!
//! The sum of the primes below 10 is 2 + 3 + 5 + 7 = 17.
//! Find the sum of all the primes below two million.
//!
//! ANSWER: 142913828922

use std::collections::HashMap;

use crate::util::primes_upto;

pub fn solve(n: usize) -> u64 {
    if n < 2 {
        return 0;
    }
    primes_upto(n - 1).into_iter().map(|p| p as u64).sum()
}

pub fn solve_default() -> String {
    solve(2_000_000).to_string()
}

/// Lucy_Hedgehog's sublinear prime-summation algorithm (mirrors `Problem10.lucy_algo`).
pub fn lucy_algo(n: u64) -> u64 {
    let r = (n as f64).sqrt() as u64;
    let mut values: Vec<u64> = (1..=r).map(|i| n / i).collect();
    if let Some(&last) = values.last() {
        for v in (1..last).rev() {
            values.push(v);
        }
    }

    let mut sums: HashMap<u64, u64> = values.iter().map(|&v| (v, v * (v + 1) / 2 - 1)).collect();

    for p in 2..=r {
        if sums[&p] > sums[&(p - 1)] {
            let sp = sums[&(p - 1)];
            let p2 = p * p;
            for &v in &values {
                if v < p2 {
                    break;
                }
                let sub = p * (sums[&(v / p)] - sp);
                *sums.get_mut(&v).unwrap() -= sub;
            }
        }
    }

    sums[&n]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timeit;

    #[test]
    fn test_sample() {
        assert_eq!(17, solve(10));
        assert_eq!(17, lucy_algo(10));
    }

    #[test]
    fn test_solution() {
        let answer = timeit("PE0010", || solve(2_000_000));
        assert_eq!(142913828922, answer);
    }

    #[test]
    fn test_lucy_algo() {
        let answer = timeit("PE0010 (lucy)", || lucy_algo(2_000_000));
        assert_eq!(142913828922, answer);
    }
}
