//! PROBLEM
//!
//! By starting at the top of the triangle below and moving to adjacent numbers on the row below, the maximum total from
//! top to bottom is 23.
//!
//! Find the maximum total from top to bottom of the triangle in p067_triangle.txt
//! (a 15K text file containing a triangle with one-hundred rows.)
//!
//! ANSWER: 7273
//! Related Problems: 18

use crate::util::problem_data_path;
use std::fs;

fn load_triangle(filename: &str) -> Vec<Vec<u64>> {
    let path = problem_data_path(filename);
    let contents = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split_whitespace()
                .map(|n| n.parse::<u64>().expect("invalid integer in triangle"))
                .collect()
        })
        .collect()
}

pub fn solve(mut triangle: Vec<Vec<u64>>) -> u64 {
    while triangle.len() > 1 {
        let last = triangle.pop().expect("triangle has at least two rows");
        let prev = triangle.last_mut().expect("triangle has previous row");
        for (i, cell) in prev.iter_mut().enumerate() {
            *cell += last[i].max(last[i + 1]);
        }
    }
    triangle[0][0]
}

pub fn solve_default() -> String {
    let triangle = load_triangle("p067_triangle.txt");
    solve(triangle).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("7273", solve_default());
    }
}
