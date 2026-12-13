//! PROBLEM
//!
//! Consider the consecutive primes p_1 = 19 and p_2 = 23. It can be verified that 1219 is the smallest number such
//! that the last digits are formed by p_1 whilst also being divisible by p_2.
//!
//! In fact, with the exception of p_1 = 3 and p_2 = 5, for every pair of consecutive primes, p_2 > p_1, there exist
//! values of n for which the last digits are formed by p_1 and n is divisible by p_2. Let S be the smallest of these
//! values of n.
//!
//! Find sum S for every pair of consecutive primes with 5 <= p_1 <= 1000000.
//!
//! ANSWER: 18613426663617118

use crate::util::{mod_inv, primes_upto};

pub fn smallest_s(p1: u64, p2: u64) -> u64 {
    let mut pow10 = 10u64;
    while pow10 <= p1 {
        pow10 *= 10;
    }
    let k = ((u128::from(p2 - p1) * u128::from(mod_inv(pow10, p2))) % u128::from(p2)) as u64;
    k * pow10 + p1
}

pub fn solve(max_p1: usize) -> u64 {
    let primes: Vec<u64> = primes_upto(max_p1 + 100)
        .into_iter()
        .filter(|&p| p >= 5)
        .map(|p| p as u64)
        .collect();
    let max_p1_u64 = max_p1 as u64;
    let mut total = 0u64;
    let mut pow10 = 10u64;

    for pair in primes.windows(2) {
        let p1 = pair[0];
        if p1 > max_p1_u64 {
            break;
        }
        let p2 = pair[1];
        while pow10 <= p1 {
            pow10 *= 10;
        }
        let k = ((u128::from(p2 - p1) * u128::from(mod_inv(pow10, p2))) % u128::from(p2)) as u64;
        total += k * pow10 + p1;
    }

    total
}

pub fn solve_default() -> String {
    solve(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(1219, smallest_s(19, 23));
    }

    #[test]
    fn test_solution() {
        assert_eq!("18613426663617118", solve_default());
    }
}
