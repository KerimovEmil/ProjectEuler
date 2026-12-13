//! PROBLEM
//!
//! The Fibonacci sequence is defined by the recurrence relation:
//!
//! F(n) = F(n-1) + F(n-2), where F(1) = 1 and F(2) = 1.
//! Hence the first 12 terms will be:
//!
//! F(1) = 1
//! F(2) = 1
//! F(3) = 2
//! F(4) = 3
//! F(5) = 5
//! F(6) = 8
//! F(7) = 13
//! F(8) = 21
//! F(9) = 34
//! F(10) = 55
//! F(11) = 89
//! F(12) = 144
//! The 12th term, F(12), is the first term to contain three digits.
//!
//! What is the index of the first term in the Fibonacci sequence to contain 1000 digits?
//!
//! ANSWER: 4782

use num_bigint::BigUint;

pub fn solve(num_digits: u32) -> usize {
    let threshold = BigUint::from(10u32).pow(num_digits.saturating_sub(1));
    let mut a = BigUint::from(1u32);
    let mut b = BigUint::from(1u32);
    let mut index = 2usize;

    while b < threshold {
        std::mem::swap(&mut a, &mut b);
        b += &a;
        index += 1;
    }

    index
}

pub fn solve_default() -> String {
    solve(1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("4782", solve_default());
    }
}
