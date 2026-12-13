use std::collections::HashSet;

use crate::util::{is_palindrome, timeit};

pub fn solve(max_value: u64) -> u64 {
    let mut seen = HashSet::new();
    let mut start = 1u64;
    loop {
        let mut sum = start * start;
        let next = start + 1;
        if sum + next * next >= max_value {
            break;
        }
        let mut k = next;
        loop {
            sum += k * k;
            if sum >= max_value {
                break;
            }
            if is_palindrome(sum) {
                seen.insert(sum);
            }
            k += 1;
        }
        start += 1;
    }
    seen.into_iter().sum()
}

pub fn solve_default() -> String {
    timeit("PE0125", || solve(100_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(4164, solve(1000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("2906969179", solve_default());
    }
}
