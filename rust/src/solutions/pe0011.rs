//! PROBLEM
//!
//! In the 20x20 grid in `p011_grid.txt`, what is the greatest product of four adjacent numbers
//! in the same direction (up, down, left, right, or diagonally)?
//!
//! ANSWER: 70600674

use crate::util::problem_data_path;
use std::fs;

pub fn solve(grid: &[Vec<u64>]) -> u64 {
    let n = grid.len() as isize;
    let mut best = 0u64;
    // directions: right, down, down-right, down-left
    let directions = [(0isize, 1isize), (1, 0), (1, 1), (1, -1)];

    for i in 0..n {
        for j in 0..n {
            for &(di, dj) in &directions {
                let mut product = 1u64;
                for k in 0..4isize {
                    let ni = i + di * k;
                    let nj = j + dj * k;
                    if (0..n).contains(&ni) && (0..n).contains(&nj) {
                        product *= grid[ni as usize][nj as usize];
                    } else {
                        product = 0;
                        break;
                    }
                }
                best = best.max(product);
            }
        }
    }

    best
}

pub fn solve_default() -> String {
    let content = fs::read_to_string(problem_data_path("p011_grid.txt"))
        .expect("failed to read p011_grid.txt");
    let grid: Vec<Vec<u64>> = content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split_whitespace()
                .map(|x| x.parse::<u64>().expect("invalid integer in p011_grid.txt"))
                .collect()
        })
        .collect();
    solve(&grid).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("70600674", solve_default());
    }
}
