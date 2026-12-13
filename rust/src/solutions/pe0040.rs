//! PROBLEM
//!
//! An irrational decimal fraction is created by concatenating the positive integers:
//! 0.123456789101112131415161718192021...
//!
//! It can be seen that the 12th digit of the fractional part is 1.
//! If dn represents the nth digit of the fractional part, find the value of the following expression.
//! d1 * d10 * d100 * d1000 * d10000 * d100000 * d1000000
//!
//! ANSWER: 210

use std::fmt::Write;

pub fn solve(indices: &[usize], max_int: usize) -> u64 {
    let max_needed = indices.iter().copied().max().unwrap_or(0) + 1;
    let mut s = String::with_capacity(max_needed + 16);
    for i in 1..max_int {
        let _ = write!(s, "{i}");
        if s.len() >= max_needed {
            break;
        }
    }

    let bytes = s.as_bytes();
    indices
        .iter()
        .map(|&idx| u64::from(bytes[idx] - b'0'))
        .product()
}

pub fn solve_default() -> String {
    let indices = [0, 9, 99, 999, 9_999, 99_999, 999_999];
    solve(&indices, 500_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("210", solve_default());
    }
}
