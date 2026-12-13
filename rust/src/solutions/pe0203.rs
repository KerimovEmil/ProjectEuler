//! PROBLEM
//!
//! The binomial coefficients comb(n, k) can be arranged in triangular form, Pascal's triangle.
//!
//! It can be seen that the first eight rows of Pascal's triangle contain twelve distinct numbers:
//! 1, 2, 3, 4, 5, 6, 7, 10, 15, 20, 21 and 35.
//!
//! A positive integer n is called squarefree if no square of a prime divides n.
//! Of the twelve distinct numbers in the first eight rows of Pascal's triangle, all except 4 and 20
//! are squarefree. The sum of the distinct squarefree numbers in the first eight rows is 105.
//!
//! Find the sum of the distinct squarefree numbers in the first 51 rows of Pascal's triangle.
//!
//! ANSWER: 34029210557338

use std::collections::HashSet;

use crate::util::{combin, primes_upto};

fn isqrt_usize(n: usize) -> usize {
    let mut x = (n as f64).sqrt() as usize;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

pub fn sum_squarefree_pascal(rows: usize) -> u128 {
    let mut distinct_coeffs = HashSet::new();
    for n in 0..rows {
        for k in 0..=(n / 2) {
            distinct_coeffs.insert(combin(n as u64, k as u64));
        }
    }

    let max_p = isqrt_usize(rows.saturating_sub(1));
    let prime_squares: Vec<u128> = primes_upto(max_p)
        .into_iter()
        .map(|p| {
            let p = p as u128;
            p * p
        })
        .collect();

    distinct_coeffs
        .into_iter()
        .filter(|val| prime_squares.iter().all(|&ps| !val.is_multiple_of(ps)))
        .sum()
}

pub fn solve_default() -> String {
    sum_squarefree_pascal(51).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(105, sum_squarefree_pascal(8));
    }

    #[test]
    fn test_solution() {
        assert_eq!("34029210557338", solve_default());
    }
}
