//! PROBLEM
//!
//! It is possible to write ten as the sum of primes in exactly five different ways:
//!
//! 7 + 3
//! 5 + 5
//! 5 + 3 + 2
//! 3 + 3 + 2 + 2
//! 2 + 2 + 2 + 2 + 2
//!
//! What is the first value which can be written as the sum of primes in over five thousand
//! different ways?
//!
//! ANSWER: 71

use crate::util::primes_upto;

pub fn solve(target: u64) -> usize {
    let mut limit = (target as usize).max(20);
    loop {
        let primes = primes_upto(limit);
        let mut ways = vec![0u64; limit + 1];
        ways[0] = 1;
        let mut upper = limit;

        for p in primes {
            if p > upper {
                break;
            }
            for j in p..=upper {
                ways[j] += ways[j - p];
                if ways[j] > target {
                    upper = j;
                    break;
                }
            }
        }

        if let Some((idx, _)) = ways
            .iter()
            .enumerate()
            .take(upper + 1)
            .find(|&(_, &v)| v > target)
        {
            return idx;
        }
        limit *= 2;
    }
}

pub fn solve_default() -> String {
    solve(5000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(10, solve(4));
    }

    #[test]
    fn test_solution() {
        assert_eq!("71", solve_default());
    }
}
