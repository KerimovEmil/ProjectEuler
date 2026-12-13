//! PROBLEM
//!
//! Using names.txt, a 46K text file containing over five-thousand first names, begin by sorting it
//! into alphabetical order. Then working out the alphabetical value for each name, multiply this
//! value by its alphabetical position in the list to obtain a name score.
//!
//! For example, when the list is sorted into alphabetical order, COLIN, which is worth
//! 3 + 15 + 12 + 9 + 14 = 53, is the 938th name in the list. So, COLIN would obtain a score of
//! 938 x 53 = 49714.
//!
//! What is the total of all the name scores in the file?
//!
//! ANSWER: 871198282

use std::fs;

use crate::util::problem_data_path;

pub fn solve(names: &[&str]) -> u64 {
    let mut sorted_names = names.to_vec();
    sorted_names.sort_unstable();

    sorted_names
        .iter()
        .enumerate()
        .map(|(idx, name)| {
            let value: u64 = name.bytes().map(|b| u64::from(b - b'A' + 1)).sum();
            (idx as u64 + 1) * value
        })
        .sum()
}

pub fn solve_default() -> String {
    let path = problem_data_path("p022_names.txt");
    let content = fs::read_to_string(path).expect("failed to read p022_names.txt");
    let names: Vec<&str> = content
        .split(',')
        .map(|s| s.trim().trim_matches('"'))
        .filter(|s| !s.is_empty())
        .collect();
    solve(&names).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("871198282", solve_default());
    }
}
