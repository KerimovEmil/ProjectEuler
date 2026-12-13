//! PROBLEM
//!
//! By solving all fifty puzzles find the sum of the 3-digit numbers found in the top left corner
//! of each solution grid; for example, 483 is the 3-digit number found in the top left corner of
//! the solution grid above.
//!
//! ANSWER: 24702

use std::fs;

use crate::util::problem_data_path;

/// Index-based Dancing Links (Knuth's Algorithm X / DLX) exact cover solver.
struct DancingLinks {
    left: Vec<usize>,
    right: Vec<usize>,
    up: Vec<usize>,
    down: Vec<usize>,
    col: Vec<usize>,
    row: Vec<usize>,
    size: Vec<usize>,
}

impl DancingLinks {
    fn new(ncols: usize) -> Self {
        let total = ncols + 1;
        let mut left = vec![0; total];
        let mut right = vec![0; total];
        let mut up = vec![0; total];
        let mut down = vec![0; total];
        let mut col = vec![0; total];
        let row = vec![0; total];
        let size = vec![0; total];

        for i in 0..total {
            left[i] = if i == 0 { ncols } else { i - 1 };
            right[i] = if i == ncols { 0 } else { i + 1 };
            up[i] = i;
            down[i] = i;
            col[i] = i;
        }

        Self {
            left,
            right,
            up,
            down,
            col,
            row,
            size,
        }
    }

    fn add_row(&mut self, row_idx: usize, cols: &[usize]) {
        if cols.is_empty() {
            return;
        }
        let first_node = self.left.len();
        let n = cols.len();

        for (k, &c) in cols.iter().enumerate() {
            let idx = first_node + k;
            let l = first_node + (k + n - 1) % n;
            let r = first_node + (k + 1) % n;
            let u = self.up[c];

            self.left.push(l);
            self.right.push(r);
            self.up.push(u);
            self.down.push(c);
            self.col.push(c);
            self.row.push(row_idx);

            self.down[u] = idx;
            self.up[c] = idx;
            self.size[c] += 1;
        }
    }

    fn cover(&mut self, c: usize) {
        let l = self.left[c];
        let r = self.right[c];
        self.right[l] = r;
        self.left[r] = l;

        let mut i = self.down[c];
        while i != c {
            let mut j = self.right[i];
            while j != i {
                let u = self.up[j];
                let d = self.down[j];
                self.down[u] = d;
                self.up[d] = u;
                self.size[self.col[j]] -= 1;
                j = self.right[j];
            }
            i = self.down[i];
        }
    }

    fn uncover(&mut self, c: usize) {
        let mut i = self.up[c];
        while i != c {
            let mut j = self.left[i];
            while j != i {
                self.size[self.col[j]] += 1;
                let u = self.up[j];
                let d = self.down[j];
                self.down[u] = j;
                self.up[d] = j;
                j = self.left[j];
            }
            i = self.up[i];
        }
        let l = self.left[c];
        let r = self.right[c];
        self.right[l] = c;
        self.left[r] = c;
    }

    fn search(&mut self, solution: &mut Vec<usize>) -> bool {
        if self.right[0] == 0 {
            return true;
        }

        // Choose column with minimum number of 1s (Knuth's S-heuristic)
        let mut best_col = 0;
        let mut min_size = usize::MAX;
        let mut c = self.right[0];
        while c != 0 {
            if self.size[c] < min_size {
                min_size = self.size[c];
                best_col = c;
                if min_size <= 1 {
                    break;
                }
            }
            c = self.right[c];
        }

        if min_size == 0 {
            return false;
        }

        self.cover(best_col);
        let mut r = self.down[best_col];
        while r != best_col {
            solution.push(self.row[r]);
            let mut j = self.right[r];
            while j != r {
                self.cover(self.col[j]);
                j = self.right[j];
            }

            if self.search(solution) {
                return true;
            }

            solution.pop();
            let mut j = self.left[r];
            while j != r {
                self.uncover(self.col[j]);
                j = self.left[j];
            }
            r = self.down[r];
        }
        self.uncover(best_col);
        false
    }

    fn solve(&mut self) -> Vec<usize> {
        let mut solution = Vec::new();
        self.search(&mut solution);
        solution
    }
}

fn solve_sudoku(grid: &[[u8; 9]; 9]) -> [[u8; 9]; 9] {
    let mut dlx = DancingLinks::new(81 * 4);
    let mut row_meta = Vec::new();

    for (row_id, row) in grid.iter().enumerate() {
        for (col_id, &cell) in row.iter().enumerate() {
            let group_idx = (row_id / 3) * 3 + (col_id / 3);
            let range = if cell != 0 { cell..=cell } else { 1..=9 };
            for value in range {
                let eid = usize::from(value - 1);
                let cols = [
                    1 + row_id * 9 + col_id,
                    1 + 81 + eid * 9 + row_id,
                    1 + 162 + eid * 9 + col_id,
                    1 + 243 + eid * 9 + group_idx,
                ];
                let row_idx = row_meta.len();
                row_meta.push((row_id, col_id, value));
                dlx.add_row(row_idx, &cols);
            }
        }
    }

    let mut solved = [[0u8; 9]; 9];
    for row_idx in dlx.solve() {
        let (r, c, v) = row_meta[row_idx];
        solved[r][c] = v;
    }
    solved
}

pub fn solve() -> u64 {
    let path = problem_data_path("p096_sudoku.txt");
    let content = fs::read_to_string(path).expect("failed to read p096_sudoku.txt");
    let lines: Vec<&str> = content.lines().collect();

    let mut total = 0u64;
    for chunk in lines.chunks(10) {
        if chunk.len() < 10 {
            break;
        }
        let mut grid = [[0u8; 9]; 9];
        for (r, line) in chunk[1..10].iter().enumerate() {
            for (c, b) in line.bytes().take(9).enumerate() {
                grid[r][c] = b - b'0';
            }
        }
        let solved = solve_sudoku(&grid);
        let top_left =
            u64::from(solved[0][0]) * 100 + u64::from(solved[0][1]) * 10 + u64::from(solved[0][2]);
        total += top_left;
    }

    total
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("24702", solve_default());
    }
}
