//! PROBLEM
//!
//! It is well known that if the square root of a natural number is not an integer, then it is
//! irrational. The decimal expansion of such square roots is infinite without any repeating
//! pattern at all.
//!
//! The square root of two is 1.41421356237309504880..., and the digital sum of the first one
//! hundred decimal digits is 475.
//!
//! For the first one hundred natural numbers, find the total of the digital sums of the first one
//! hundred decimal digits for all the irrational square roots.
//!
//! ANSWER: 40886

use num_bigint::BigUint;
use num_integer::Roots;

/// Frazer Jarvis's "Square roots by subtraction" algorithm.
fn fast_sq_root(n: u64, decimal_limit: &BigUint) -> BigUint {
    let mut a = BigUint::from(5 * n);
    let mut b = BigUint::from(5u32);

    while &b <= decimal_limit {
        if a >= b {
            a -= &b;
            b += 10u32;
        } else {
            a *= 100u32;
            b = &b * 10u32 - 45u32;
        }
    }
    b
}

fn sqrt_digit_sum(n: u64, decimals: usize, decimal_limit: &BigUint) -> u64 {
    let sqrt_n = fast_sq_root(n, decimal_limit);
    sqrt_n
        .to_string()
        .bytes()
        .take(decimals)
        .map(|b| u64::from(b - b'0'))
        .sum()
}

pub fn solve_one_value(n: u64, decimals: usize) -> u64 {
    let decimal_limit = BigUint::from(10u32).pow((decimals + 1) as u32);
    sqrt_digit_sum(n, decimals, &decimal_limit)
}

pub fn solve(decimals: usize, limit: u64) -> u64 {
    let decimal_limit = BigUint::from(10u32).pow((decimals + 1) as u32);
    let mut ans = 0u64;

    for n in 1..=limit {
        let r = n.sqrt();
        if r * r == n {
            continue;
        }
        ans += sqrt_digit_sum(n, decimals, &decimal_limit);
    }

    ans
}

pub fn solve_default() -> String {
    solve(100, 100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2() {
        assert_eq!(475, solve_one_value(2, 100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("40886", solve_default());
    }
}
