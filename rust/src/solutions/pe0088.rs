use std::collections::HashSet;

use crate::util::timeit;

pub fn solve(n: usize) -> usize {
    let mut best = vec![0usize; n + 1];
    let mut sum_decomp: Vec<HashSet<(usize, usize)>> = vec![HashSet::new(); 2 * n + 1];

    for i in 2..=2 * n {
        let mut decomp = HashSet::new();
        decomp.insert((1, i));

        let limit = (i as f64).sqrt() as usize;
        for k in 2..=limit {
            if i.is_multiple_of(k) {
                for &(a, b) in &sum_decomp[i / k] {
                    let new_a = a + 1;
                    let new_b = b + k;
                    decomp.insert((new_a, new_b));
                    let dex = i + new_a - new_b;
                    if dex <= n && best[dex] == 0 {
                        best[dex] = i;
                    }
                }
            }
        }

        sum_decomp[i] = decomp;
    }

    let unique: HashSet<usize> = best[2..].iter().copied().collect();
    unique.into_iter().sum()
}

pub fn solve_default() -> String {
    timeit("PE0088", || solve(12_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(30, solve(6));
        assert_eq!(61, solve(12));
        assert_eq!(2061, solve(100));
        assert_eq!(125_128, solve(1200));
    }

    #[test]
    fn test_solution() {
        assert_eq!("7587457", solve_default());
    }
}
