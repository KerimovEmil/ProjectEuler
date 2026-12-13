//! PROBLEM
//!
//! Find the minimal path sum, in matrix.txt, a 31K text file containing a 80 by 80 matrix,
//! from the left column to the right column.
//!
//! ANSWER: 260324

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
    let a = load_matrix(file_path);
    let n = a.len();
    let mut b = a.clone();

    // Dynamic programming from right column to left column.
    for col in (0..n - 1).rev() {
        // Move straight right.
        for row in 0..n {
            b[row][col] = a[row][col] + b[row][col + 1];
        }
        // Propagate downward moves within the column.
        for row in 1..n {
            let from_above = b[row - 1][col] + a[row][col];
            if from_above < b[row][col] {
                b[row][col] = from_above;
            }
        }
        // Propagate upward moves within the column.
        for row in (0..n - 1).rev() {
            let from_below = b[row + 1][col] + a[row][col];
            if from_below < b[row][col] {
                b[row][col] = from_below;
            }
        }
    }

    b.iter().map(|row| row[0]).min().unwrap_or(0)
}

pub fn solve_default() -> String {
    let path = problem_data_path("p082_matrix.txt");
    solve(&path).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("260324", solve_default());
    }
}
