//! PROBLEM
//!
//! It is possible to show that the square root of two can be expressed as an infinite continued fraction.
//!
//! sqrt(2) = 1 + 1/(2 + 1/(2 + 1/(2 + ... ))) = 1.414213...
//!
//! In the first one-thousand expansions, how many fractions contain a numerator with more digits than denominator?
//!
//! ANSWER: 153

use num_bigint::BigUint;

pub fn solve(digit: u32, max_iter: usize) -> usize {
    let mut dividend = BigUint::from(digit);
    let mut divisor = BigUint::from(1u32);

    let mut count = 0usize;
    for _ in 0..max_iter {
        let next_dividend = &dividend * digit + &divisor;
        divisor = dividend;
        dividend = next_dividend;
        if (&dividend + &divisor).to_str_radix(10).len() > dividend.to_str_radix(10).len() {
            count += 1;
        }
    }
    count
}

pub fn solve_default() -> String {
    solve(2, 1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("153", solve_default());
    }
}
