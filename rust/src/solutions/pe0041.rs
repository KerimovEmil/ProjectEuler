//! PROBLEM
//!
//! We shall say that an n-digit number is pandigital if it makes use of all the digits 1 to n exactly once.
//! For example, 2143 is a 4-digit pandigital and is also prime.
//!
//! What is the largest n-digit pandigital prime that exists?
//!
//! ANSWER: 7652413

use crate::util::primes_upto;

fn is_pandigital(mut num: usize, n: u32) -> bool {
    let target_mask = (1u16 << (n + 1)) - 2;
    let mut mask = 0u16;
    let mut count = 0u32;
    while num > 0 {
        let d = (num % 10) as u32;
        if d == 0 || d > n {
            return false;
        }
        let bit = 1u16 << d;
        if mask & bit != 0 {
            return false;
        }
        mask |= bit;
        count += 1;
        num /= 10;
    }
    count == n && mask == target_mask
}

pub fn solve(n: u32) -> usize {
    let primes = primes_upto(10usize.pow(n));
    primes
        .into_iter()
        .rev()
        .find(|&p| is_pandigital(p, n))
        .unwrap_or(0)
}

pub fn solve_default() -> String {
    solve(7).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("7652413", solve_default());
    }
}
