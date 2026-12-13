use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::util::{problem_data_path, timeit};

fn load_data(data_path: &Path) -> Vec<Vec<u64>> {
    let contents = fs::read_to_string(data_path).expect("failed to read matrix file");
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

pub fn solve(data_path: &Path) -> u64 {
    let grid = load_data(data_path);
    let rows = grid.len();
    let cols = grid[0].len();

    let mut min_cost = vec![vec![u64::MAX; cols]; rows];
    let mut moves: Vec<(usize, usize, u64)> = vec![(0, 0, 0)];

    while !moves.is_empty() {
        let mut next_moves: HashMap<(usize, usize), u64> = HashMap::new();

        for (r, c, prev_cost) in moves {
            let current_cost = prev_cost + grid[r][c];
            if current_cost >= min_cost[r][c] {
                continue;
            }
            min_cost[r][c] = current_cost;

            let neighbors = [
                r.checked_sub(1).map(|nr| (nr, c)),
                (r + 1 < rows).then_some((r + 1, c)),
                c.checked_sub(1).map(|nc| (r, nc)),
                (c + 1 < cols).then_some((r, c + 1)),
            ];

            for (nr, nc) in neighbors.into_iter().flatten() {
                let candidate = current_cost + grid[nr][nc];
                if candidate < min_cost[nr][nc] {
                    next_moves
                        .entry((nr, nc))
                        .and_modify(|best_prev| {
                            if current_cost < *best_prev {
                                *best_prev = current_cost;
                            }
                        })
                        .or_insert(current_cost);
                }
            }
        }

        moves = next_moves
            .into_iter()
            .map(|((r, c), prev_cost)| (r, c, prev_cost))
            .collect();
    }

    min_cost[rows - 1][cols - 1]
}

pub fn solve_default() -> String {
    let path = problem_data_path("p083_matrix.txt");
    timeit("PE0083", || solve(&path)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("425185", solve_default());
    }
}
