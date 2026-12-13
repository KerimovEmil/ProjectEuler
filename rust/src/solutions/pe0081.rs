//! PROBLEM
//!
//! Find the minimal path sum, in matrix.txt, a 31K text file containing a 80 by 80 matrix,
//! from the top left to the bottom right by only moving right and down.
//!
//! ANSWER: 427337

use std::fs;
use std::path::Path;

use crate::util::problem_data_path;

fn load_matrix(file_path: &Path) -> Vec<Vec<u64>> {
    let contents = fs::read_to_string(file_path).expect("failed to read matrix data file");
    contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split(',')
                .map(|s| s.trim().parse::<u64>().expect("invalid matrix integer"))
                .collect()
        })
        .collect()
}

pub fn solve(file_path: &Path) -> u64 {
    let mut b = load_matrix(file_path);
    let n = b.len();

    // Calculate the bottom row and right column from bottom-right backwards.
    for i in (0..n - 1).rev() {
        b[n - 1][i] += b[n - 1][i + 1];
        b[i][n - 1] += b[i + 1][n - 1];
    }

    // Fill all remaining cells bottom-up, right-to-left.
    for i in (0..n - 1).rev() {
        for j in (0..n - 1).rev() {
            b[i][j] += b[i + 1][j].min(b[i][j + 1]);
        }
    }

    b[0][0]
}

pub fn solve_default() -> String {
    let path = problem_data_path("p081_matrix.txt");
    solve(&path).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("427337", solve_default());
    }
}
