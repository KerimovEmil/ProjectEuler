//! PROBLEM
//!
//! There are several ways to write the number 1/2 as a sum of inverse squares using distinct integers.
//!
//! For instance, the numbers {2,3,4,5,7,12,15,20,28,35} can be used.
//!
//! In fact, only using integers between 2 and 45 inclusive, there are exactly three ways to do it,
//! the remaining two being: {2,3,4,6,7,9,10,20,28,35,36,45} and
//! {2,3,4,6,7,9,12,15,28,30,35,36,45}.
//!
//! How many ways are there to write the number 1/2 as a sum of inverse squares
//! using distinct integers between 2 and 80 inclusive?
//!
//! ANSWER: 301

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn lcm_u128(a: u128, b: u128) -> u128 {
    a / gcd_u128(a, b) * b
}

fn search(
    idx: usize,
    current_sum: u128,
    target: u128,
    weights: &[u128],
    tail_sums: &[u128],
    count: &mut u64,
) {
    if current_sum == target {
        *count += 1;
        return;
    }
    if idx >= weights.len() || current_sum > target || current_sum + tail_sums[idx] < target {
        return;
    }
    search(
        idx + 1,
        current_sum + weights[idx],
        target,
        weights,
        tail_sums,
        count,
    );
    search(idx + 1, current_sum, target, weights, tail_sums, count);
}

pub fn solve(numbers: &[u64]) -> u64 {
    let mut common_denom = 2u128;
    for &n in numbers {
        let sq = u128::from(n) * u128::from(n);
        common_denom = lcm_u128(common_denom, sq);
    }

    let target = common_denom / 2;
    let weights: Vec<u128> = numbers
        .iter()
        .map(|&n| common_denom / (u128::from(n) * u128::from(n)))
        .collect();

    let mut tail_sums = vec![0u128; weights.len() + 1];
    for i in (0..weights.len()).rev() {
        tail_sums[i] = tail_sums[i + 1] + weights[i];
    }

    let mut count = 0u64;
    search(0, 0, target, &weights, &tail_sums, &mut count);
    count
}

pub fn solve_default() -> String {
    let candidates = [
        2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 12, 14, 15, 18, 20, 21, 24, 28, 30, 35, 36, 40, 42, 45, 56,
        60, 63, 70, 72,
    ];
    solve(&candidates).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_solution() {
        let candidates = [
            2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 15, 18, 20, 21, 24, 28, 30, 35, 36, 40, 42, 45,
        ];
        assert_eq!(3, solve(&candidates));
    }

    #[test]
    fn test_solution() {
        assert_eq!("301", solve_default());
    }
}
