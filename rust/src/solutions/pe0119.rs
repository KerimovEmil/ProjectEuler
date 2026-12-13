use std::collections::BTreeSet;

use crate::util::timeit;

fn digits_sum(mut n: u128) -> u128 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn get_sequence(limit_exp10: u32) -> Vec<u128> {
    let upper_bound = 10u128.pow(limit_exp10);
    let max_base = 9 * u128::from(limit_exp10);
    let mut terms = BTreeSet::new();

    for b in 2..=max_base {
        let mut val = b * b;
        while val < upper_bound {
            if val >= 10 && digits_sum(val) == b {
                terms.insert(val);
            }
            match val.checked_mul(b) {
                Some(next) => val = next,
                None => break,
            }
        }
    }

    terms.into_iter().collect()
}

pub fn get_term(n: usize) -> u128 {
    get_sequence(20)[n - 1]
}

pub fn solve(target_index: usize) -> u128 {
    get_term(target_index)
}

pub fn solve_default() -> String {
    timeit("PE0119", || solve(30)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(512, get_term(2));
        assert_eq!(614_656, get_term(10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("248155780267521", solve_default());
    }
}
