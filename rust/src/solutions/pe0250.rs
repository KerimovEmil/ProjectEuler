use crate::util::{mod_pow, timeit};

const MOD: u64 = 10_000_000_000_000_000;

pub fn compute_subsets(n: usize, m: usize) -> u64 {
    let mut dp = vec![0u64; m];
    let mut next_dp = vec![0u64; m];
    dp[0] = 1;

    for k in 1..=n {
        let r = mod_pow(k as u64, k as u64, m as u64) as usize;
        for s in 0..m {
            let prev_s = if s >= r { s - r } else { s + m - r };
            let mut sum = dp[s] + dp[prev_s];
            if sum >= MOD {
                sum -= MOD;
            }
            next_dp[s] = sum;
        }
        std::mem::swap(&mut dp, &mut next_dp);
    }

    (dp[0] + MOD - 1) % MOD
}

pub fn solve_default() -> String {
    timeit("PE0250", || compute_subsets(250_250, 250)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(5, compute_subsets(5, 5));
        assert_eq!(49, compute_subsets(8, 5));
        assert_eq!(103, compute_subsets(10, 10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1425480602091519", solve_default());
    }
}
