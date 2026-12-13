use crate::util::problem_data_path;
use std::fs;

fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

pub fn max_saving(matrix: &[Vec<Option<u64>>]) -> u64 {
    let n = matrix.len();
    let mut edges: Vec<(u64, usize, usize)> = Vec::new();
    let mut total_weight: u64 = 0;

    for (i, row) in matrix.iter().enumerate() {
        for (j, cell) in row.iter().enumerate().skip(i + 1) {
            if let Some(weight) = *cell {
                edges.push((weight, i, j));
                total_weight += weight;
            }
        }
    }

    edges.sort_unstable();
    let mut parent: Vec<usize> = (0..n).collect();
    let mut mst_weight: u64 = 0;
    let mut edges_added = 0;

    for (weight, u, v) in edges {
        let root_u = find(&mut parent, u);
        let root_v = find(&mut parent, v);
        if root_u != root_v {
            parent[root_u] = root_v;
            mst_weight += weight;
            edges_added += 1;
            if edges_added == n - 1 {
                break;
            }
        }
    }

    total_weight - mst_weight
}

fn parse_matrix(data: &str) -> Vec<Vec<Option<u64>>> {
    data.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim()
                .split(',')
                .map(|token| {
                    if token == "-" {
                        None
                    } else {
                        Some(token.parse::<u64>().expect("invalid weight"))
                    }
                })
                .collect()
        })
        .collect()
}

pub fn solve(data: &str) -> u64 {
    let matrix = parse_matrix(data);
    max_saving(&matrix)
}

pub fn solve_default() -> String {
    let path = problem_data_path("p107_network.txt");
    let data = fs::read_to_string(path).expect("failed to read p107_network.txt");
    solve(&data).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        let sample = vec![
            vec![None, Some(16), Some(12), Some(21), None, None, None],
            vec![Some(16), None, None, Some(17), Some(20), None, None],
            vec![Some(12), None, None, Some(28), None, Some(31), None],
            vec![
                Some(21),
                Some(17),
                Some(28),
                None,
                Some(18),
                Some(19),
                Some(23),
            ],
            vec![None, Some(20), None, Some(18), None, None, Some(11)],
            vec![None, None, Some(31), Some(19), None, None, Some(27)],
            vec![None, None, None, Some(23), Some(11), Some(27), None],
        ];
        assert_eq!(150, max_saving(&sample));
    }

    #[test]
    fn test_solution() {
        assert_eq!("259679", solve_default());
    }
}
