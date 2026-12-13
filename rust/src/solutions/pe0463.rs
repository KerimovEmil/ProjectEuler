//! Project Euler Problem 463: A weird recurrence relation.

use std::collections::HashMap;

use crate::util::timeit;

fn compute_s(n: u64, memo: &mut HashMap<u64, i128>) -> i128 {
    match n {
        0 => return 0,
        1 => return 1,
        2 => return 2,
        3 => return 5,
        _ => {}
    }

    if let Some(&cached) = memo.get(&n) {
        return cached;
    }

    let m = n / 4;
    let r = n % 4;
    let res = match r {
        0 => 6 * compute_s(2 * m - 1, memo) + compute_s(m, memo) - 9 * compute_s(m - 1, memo) - 1,
        1 => {
            2 * compute_s(2 * m + 1, memo) + 4 * compute_s(2 * m - 1, memo)
                - 2 * compute_s(m, memo)
                - 6 * compute_s(m - 1, memo)
                - 1
        }
        2 => {
            3 * compute_s(2 * m + 1, memo) + 3 * compute_s(2 * m - 1, memo)
                - 3 * compute_s(m, memo)
                - 5 * compute_s(m - 1, memo)
                - 1
        }
        _ => 6 * compute_s(2 * m + 1, memo) - 8 * compute_s(m, memo) - 1,
    };

    memo.insert(n, res);
    res
}

pub fn solve() -> u64 {
    timeit("PE0463", || {
        let mut memo = HashMap::new();
        compute_s(3u64.pow(37), &mut memo).rem_euclid(1_000_000_000) as u64
    })
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        let mut memo = HashMap::new();
        assert_eq!(22, compute_s(8, &mut memo));
        assert_eq!(3604, compute_s(100, &mut memo));
    }

    #[test]
    fn test_solution() {
        assert_eq!("808981553", solve_default());
    }
}
