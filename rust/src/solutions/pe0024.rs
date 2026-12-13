//! PROBLEM
//!
//! A permutation is an ordered arrangement of objects. For example, 3124 is one possible
//! permutation of the digits 1, 2, 3 and 4. If all of the permutations are listed numerically or
//! alphabetically, we call it lexicographic order. The lexicographic permutations of 0, 1 and 2
//! are:
//!
//! 012   021   102   120   201   210
//!
//! What is the millionth lexicographic permutation of the digits 0, 1, 2, 3, 4, 5, 6, 7, 8 and 9?
//!
//! ANSWER: 2783915460

fn factorial(n: usize) -> usize {
    (1..=n).product()
}

pub fn solve(digits: &[u8], target_index: usize) -> u64 {
    // Factoradic representation of the 0-indexed permutation
    let n = digits.len();
    let mut available = digits.to_vec();
    let mut target = target_index - 1;
    let mut result = 0u64;

    for i in 0..n {
        let fact = factorial(n - 1 - i);
        let index = target / fact;
        let digit = available.remove(index);
        result = result * 10 + u64::from(digit);
        target %= fact;
    }

    result
}

pub fn solve_default() -> String {
    solve(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("2783915460", solve_default());
    }
}
