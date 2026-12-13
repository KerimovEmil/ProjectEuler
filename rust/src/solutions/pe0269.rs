use std::collections::{BTreeMap, HashMap};

use crate::util::timeit;

const DIVISORS: [&[i32]; 9] = [
    &[1],
    &[1, 2],
    &[1, 3],
    &[1, 2, 4],
    &[1, 5],
    &[1, 2, 3, 6],
    &[1, 7],
    &[1, 2, 4, 8],
    &[1, 3, 9],
];

pub fn solve(max_n: u64) -> u64 {
    let length = (max_n as f64).log10().round() as u32;

    // 1. Integers with root = 0 (ending in 0, up to 10^length)
    let mut total: i64 = 10i64.pow(length - 1);

    // 2. Group subsets T of roots across all d0 in 1..=9 for PIE
    let mut subset_map: BTreeMap<Vec<i32>, Vec<(i32, i64)>> = BTreeMap::new();
    for (idx, &divs) in DIVISORS.iter().enumerate() {
        let d0 = (idx + 1) as i32;
        let num_masks = 1usize << divs.len();
        for mask in 1..num_masks {
            let mut t = Vec::with_capacity(mask.count_ones() as usize);
            for (bit, &k) in divs.iter().enumerate() {
                if (mask & (1 << bit)) != 0 {
                    t.push(k);
                }
            }
            let sign = if mask.count_ones().is_multiple_of(2) {
                -1i64
            } else {
                1i64
            };
            subset_map.entry(t).or_default().push((d0, sign));
        }
    }

    // 3. Run carry DP for each distinct subset T
    for (t, d0_list) in subset_map {
        let mut dp: HashMap<[i32; 4], i64> = HashMap::new();
        for (d0, sign) in d0_list {
            let mut init_carries = [0i32; 4];
            for (i, &k) in t.iter().enumerate() {
                init_carries[i] = d0 / k;
            }
            *dp.entry(init_carries).or_insert(0) += sign;
        }

        for _ in 1..length {
            let mut new_dp: HashMap<[i32; 4], i64> = HashMap::new();
            for (carries, count) in dp {
                if count == 0 {
                    continue;
                }
                for d in 0..10 {
                    let mut valid = true;
                    let mut next_carries = [0i32; 4];
                    for (i, &k) in t.iter().enumerate() {
                        let diff = d - carries[i];
                        if diff % k != 0 {
                            valid = false;
                            break;
                        }
                        next_carries[i] = diff / k;
                    }
                    if valid {
                        *new_dp.entry(next_carries).or_insert(0) += count;
                    }
                }
            }
            dp = new_dp;
        }

        total += dp.get(&[0; 4]).copied().unwrap_or(0);
    }

    total as u64
}

pub fn solve_default() -> String {
    timeit("PE0269", || solve(10_000_000_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution_100() {
        assert_eq!(33, solve(100));
    }

    #[test]
    fn test_solution_100000() {
        assert_eq!(14_696, solve(100_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1311109198529286", solve_default());
    }
}
