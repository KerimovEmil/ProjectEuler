use crate::util::timeit;

fn compute_prob(shots: usize, target_points: usize, q: f64) -> f64 {
    let mut dp = vec![0.0_f64; target_points + 1];
    dp[0] = 1.0;

    for x in 1..=shots {
        let miss_prob = x as f64 / q;
        let score_prob = 1.0 - miss_prob;
        let max_k = x.min(target_points);
        for k in (1..=max_k).rev() {
            dp[k] = dp[k] * miss_prob + dp[k - 1] * score_prob;
        }
        dp[0] *= miss_prob;
    }

    dp[target_points]
}

pub fn solve(shots: usize, target_points: usize, target_prob: f64, precision: usize) -> String {
    let mut low = shots as f64 + 1e-9;
    let mut high = 100.0_f64;
    let mut mid = 0.0_f64;

    for _ in 0..80 {
        mid = (low + high) / 2.0;
        let p = compute_prob(shots, target_points, mid);
        if p > target_prob {
            low = mid;
        } else {
            high = mid;
        }
    }

    format!("{mid:.precision$}")
}

pub fn solve_default() -> String {
    timeit("PE0286", || solve(50, 20, 0.02, 10))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("52.6494571953", solve_default());
    }
}
