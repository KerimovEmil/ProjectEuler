//! PROBLEM 114: Counting Block Combinations I
//!
//! A row measuring seven units in length has red blocks with a minimum length of three units
//! placed on it, such that any two red blocks are separated by at least one grey square.
//! There are 17 ways of doing this.
//!
//! How many ways can a row measuring fifty units in length be filled?
//!
//! Recurrence:
//!   F(m, n) = 1                                         for 0 <= n < m
//!   F(m, m) = 2
//!   F(m, n) = 2 * F(m, n - 1) - F(m, n - 2) + F(m, n - m - 1)  for n > m
//!
//! ANSWER: 16475640049

pub fn fill_count(m: usize, n: usize) -> u64 {
    if n < m {
        return 1;
    }
    let mut dp = vec![1u64; n + 1];
    dp[m] = 2;
    for i in (m + 1)..=n {
        dp[i] = 2 * dp[i - 1] - dp[i - 2] + dp[i - m - 1];
    }
    dp[n]
}

pub fn solve() -> u64 {
    fill_count(3, 50)
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(17, fill_count(3, 7));
    }

    #[test]
    fn test_solution() {
        assert_eq!("16475640049", solve_default());
    }
}
