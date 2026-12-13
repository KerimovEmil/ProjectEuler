//! PROBLEM
//!
//! Find the maximum total from top to bottom of the triangle in `p018_triangle.txt`.
//!
//! ANSWER: 1074

use crate::util::problem_data_path;
use std::fs;

fn reduce_triangle(data: &mut Vec<Vec<u64>>) {
    let last = data.pop().expect("triangle should not be empty");
    let prev = data.last_mut().expect("triangle should have a parent row");
    for (i, cell) in prev.iter_mut().enumerate() {
        *cell += last[i].max(last[i + 1]);
    }
}

pub fn solve(mut data: Vec<Vec<u64>>) -> u64 {
    while data.len() > 1 {
        reduce_triangle(&mut data);
    }
    data[0][0]
}

pub fn solve_default() -> String {
    let content = fs::read_to_string(problem_data_path("p018_triangle.txt"))
        .expect("failed to read p018_triangle.txt");
    let triangle: Vec<Vec<u64>> = content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split_whitespace()
                .map(|x| {
                    x.parse::<u64>()
                        .expect("invalid integer in p018_triangle.txt")
                })
                .collect()
        })
        .collect();
    solve(triangle).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("1074", solve_default());
    }
}
