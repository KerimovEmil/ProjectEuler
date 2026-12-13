//! PROBLEM 113: Non-bouncy Numbers
//!
//! How many numbers below a googol (10^100) are not bouncy?
//!
//! For n-digit numbers:
//! - Increasing: C(8 + n, 8)
//! - Decreasing: C(9 + n, n) - 1
//! - Constant (counted twice): 9
//!
//! Total n-digit non-bouncy numbers:
//!   C(8 + n, 8) + C(9 + n, n) - 10
//!   = (18 + n) * (n + 8) * (n + 7) * (n + 6) * (n + 5) * (n + 4) * (n + 3) * (n + 2) * (n + 1) / 362880 - 10
//!
//! ANSWER: 51161058134250

fn n_digit_non_bouncy(n: u128) -> u128 {
    (18 + n) * (n + 8) * (n + 7) * (n + 6) * (n + 5) * (n + 4) * (n + 3) * (n + 2) * (n + 1)
        / 362_880
        - 10
}

pub fn solve(num_digits: u128) -> u128 {
    (1..=num_digits).map(n_digit_non_bouncy).sum()
}

pub fn solve_default() -> String {
    solve(100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(12951, solve(6));
        assert_eq!(277032, solve(10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("51161058134250", solve_default());
    }
}
