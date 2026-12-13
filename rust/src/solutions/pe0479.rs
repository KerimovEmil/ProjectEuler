//! Project Euler Problem 479: Roots on the Rise.

use crate::util::{mod_pow, timeit};

pub fn solve(n: usize, m: u64) -> u64 {
    timeit("PE0479", || {
        let mut inv = vec![1u64; n + 1];
        for i in 2..=n {
            let i_u64 = i as u64;
            inv[i] = ((m - m / i_u64) * inv[(m % i_u64) as usize]) % m;
        }

        let r = (m - (n as u64 % m)) % m;
        let exp = n as u64 + 1;
        let mut sum_terms = 0u64;

        for (k, &inv_k) in inv.iter().enumerate().skip(1) {
            let k_u64 = k as u64;
            let inv_k2 = (inv_k * inv_k) % m;
            let k2 = (k_u64 * k_u64) % m;
            let base = (m + 1 - k2) % m;
            let p = mod_pow(base, exp, m);
            let diff = (m + 1 - p) % m;
            let term = (diff * inv_k2) % m;
            sum_terms = (sum_terms + term) % m;
        }

        (r + sum_terms) % m
    })
}

pub fn solve_default() -> String {
    solve(1_000_000, 1_000_000_007).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(51_160, solve(4, 1_000_000_007));
    }

    #[test]
    fn test_solution() {
        assert_eq!("191541795", solve_default());
    }
}
