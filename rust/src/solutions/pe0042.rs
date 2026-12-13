//! PROBLEM
//!
//! The nth term of the sequence of triangle numbers is given by, tn = n(n+1)/2; so the first
//! ten triangle numbers are:
//!
//! 1, 3, 6, 10, 15, 21, 28, 36, 45, 55,
//!
//! By converting each letter in a word to a number corresponding to its alphabetical position
//! and adding these values we form a word value. For example, the word value for
//! SKY is 19 + 11 + 25 = 55 = t10. If the word value is a triangle number then we shall call
//! the word a triangle word.
//!
//! Using words.txt (right click and 'Save Link/Target As...'), a 16K text file containing
//! nearly two-thousand common English words, how many are triangle words?
//!
//! ANSWER: 162

use std::collections::HashSet;
use std::fs;

use crate::util::problem_data_path;

fn word_value(word: &str) -> u32 {
    word.bytes().map(|b| u32::from(b - b'A' + 1)).sum()
}

pub fn solve(words: &[&str], max_triangle_sum: u32) -> usize {
    let triangle_nums: HashSet<u32> = (0..max_triangle_sum).map(|i| i * (i + 1) / 2).collect();

    words
        .iter()
        .map(|w| w.trim().trim_matches('"'))
        .filter(|w| !w.is_empty() && triangle_nums.contains(&word_value(w)))
        .count()
}

pub fn solve_default() -> String {
    let contents = fs::read_to_string(problem_data_path("p042_words.txt"))
        .expect("failed to read p042_words.txt");
    let words: Vec<&str> = contents.split(',').collect();
    solve(&words, 100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("162", solve_default());
    }
}
