//! PROBLEM 115: Counting Block Combinations II
//!
//! A row measuring n units in length has red blocks with a minimum length of m units placed on it,
//! such that any two red blocks are separated by at least one black square.
//!
//! For m = 50, find the least value of n for which the fill-count function F(m, n) first exceeds
//! one million.
//!
//! ANSWER: 168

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

pub fn first_exceeding(m: usize, threshold: u64) -> usize {
    let mut dp = vec![1u64; m];
    dp.push(2);
    let mut n = m;
    while dp[n] <= threshold {
        n += 1;
        let next = 2 * dp[n - 1] - dp[n - 2] + dp[n - m - 1];
        dp.push(next);
    }
    n
}

pub fn solve() -> usize {
    first_exceeding(50, 1_000_000)
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(673135, fill_count(3, 29));
        assert_eq!(1089155, fill_count(3, 30));
        assert_eq!(30, first_exceeding(3, 1_000_000));
        assert_eq!(880711, fill_count(10, 56));
        assert_eq!(1148904, fill_count(10, 57));
        assert_eq!(57, first_exceeding(10, 1_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("168", solve_default());
    }
}
