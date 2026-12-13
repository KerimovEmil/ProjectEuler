//! PROBLEM
//!
//! A number consisting entirely of ones is called a repunit. We shall define R(k) to be a repunit of length k.
//!
//! For example, R(10) = 1111111111 = 11×41×271×9091, and the sum of these prime factors is 9414.
//!
//! Find the sum of the first forty prime factors of R(10^9).
//!
//! ANSWER: 843296

use crate::util::{mod_pow, primes_upto};

pub fn solve(n: u64, max_count: usize, max_prime: usize) -> u64 {
    let mut ans = 0u64;
    let mut count = 0usize;
    for p in primes_upto(max_prime) {
        let p = p as u64;
        if mod_pow(10, n, 9 * p) == 1 {
            count += 1;
            ans += p;
            if count == max_count {
                break;
            }
        }
    }
    ans
}

pub fn solve_default() -> String {
    solve(1_000_000_000, 40, 200_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("843296", solve_default());
    }
}
