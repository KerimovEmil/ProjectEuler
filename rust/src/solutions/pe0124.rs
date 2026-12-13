use crate::util::timeit;

pub fn solve(max_n: usize, order: usize) -> usize {
    let mut rad = vec![1usize; max_n + 1];
    for p in 2..=max_n {
        if rad[p] == 1 {
            for multiple in (p..=max_n).step_by(p) {
                rad[multiple] *= p;
            }
        }
    }

    let mut pairs: Vec<(usize, usize)> = (1..=max_n).map(|n| (rad[n], n)).collect();
    pairs.sort_unstable();
    pairs[order - 1].1
}

pub fn solve_default() -> String {
    timeit("PE0124", || solve(100_000, 10_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution_small() {
        assert_eq!(8, solve(10, 4));
        assert_eq!(9, solve(10, 6));
        assert_eq!(10, solve(10, 10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("21417", solve_default());
    }
}
