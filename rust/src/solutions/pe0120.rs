use crate::util::timeit;

pub fn solve(min_a: u64, max_a: u64) -> u64 {
    (min_a..=max_a)
        .map(|a| {
            let k = if a.is_multiple_of(2) { 2 } else { 1 };
            a * a - k * a
        })
        .sum()
}

pub fn solve_default() -> String {
    timeit("PE0120", || solve(3, 1000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_solution() {
        assert_eq!(42, solve(7, 7));
    }

    #[test]
    fn test_solution() {
        assert_eq!("333082500", solve_default());
    }
}
