use crate::util::timeit;

fn fibonacci(m: u32) -> u64 {
    let mut a = 0u64;
    let mut b = 1u64;
    for _ in 0..m {
        (a, b) = (b, a + b);
    }
    a
}

pub fn solve(max_exp: u32) -> u64 {
    fibonacci(max_exp + 2)
}

pub fn solve_default() -> String {
    timeit("PE0301", || solve(30)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples_brute_force() {
        for exp in 1..14u32 {
            let limit = 1u64 << exp;
            let expected = (1..=limit)
                .filter(|&n| (n ^ (2 * n) ^ (3 * n)) == 0)
                .count() as u64;
            assert_eq!(expected, solve(exp));
        }
    }

    #[test]
    fn test_samples() {
        assert_eq!(2, solve(1));
        assert_eq!(3, solve(2));
        assert_eq!(5, solve(3));
    }

    #[test]
    fn test_solution() {
        assert_eq!("2178309", solve_default());
    }
}
