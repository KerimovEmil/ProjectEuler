//! PROBLEM
//!
//! The decimal number, 585 = 1001001001_2 (binary), is palindromic in both bases.
//! Find the sum of all numbers, less than one million, which are palindromic in base 10 and base 2.
//! (Please note that the palindromic number, in either base, may not include leading zeros.)
//!
//! ANSWER: 872187

use crate::util::is_palindrome;

fn is_binary_palindrome(n: u64) -> bool {
    let mut rev = 0u64;
    let mut x = n;
    while x > 0 {
        rev = (rev << 1) | (x & 1);
        x >>= 1;
    }
    rev == n
}

pub fn solve(max_value: u64) -> u64 {
    (0..max_value)
        .filter(|&i| is_palindrome(i) && is_binary_palindrome(i))
        .sum()
}

pub fn solve_default() -> String {
    solve(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("872187", solve_default());
    }
}
