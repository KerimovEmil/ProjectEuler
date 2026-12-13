//! PROBLEM
//!
//! A palindromic number reads the same both ways. The largest palindrome made from the product of
//! two 2-digit numbers is 9009 = 91 x 99.
//!
//! Find the largest palindrome made from the product of two 3-digit numbers.
//!
//! ANSWER: 906609

use crate::util::is_palindrome;

pub fn solve(num_digits: u32) -> u64 {
    let lower = 10u64.pow(num_digits - 1);
    let upper = 10u64.pow(num_digits);
    let mut best = 0;

    for i in lower..upper {
        for j in lower..upper {
            let prod = i * j;
            if prod > best && is_palindrome(prod) {
                best = prod;
            }
        }
    }

    best
}

pub fn solve_default() -> String {
    solve(3).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timeit;

    #[test]
    fn test_sample() {
        assert_eq!(9009, solve(2));
    }

    #[test]
    fn test_solution() {
        let answer = timeit("PE0004", || solve(3));
        assert_eq!(906609, answer);
    }
}
