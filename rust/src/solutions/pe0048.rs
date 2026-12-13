//! PROBLEM
//!
//! The series, 1^1 + 2^2 + 3^3 + ... + 10^10 = 10405071317.
//!
//! Find the last ten digits of the series, 1^1 + 2^2 + 3^3 + ... + 1000^1000.
//!
//! ANSWER: 9110846700

use crate::util::mod_pow;

pub fn solve(n: u64, last_n_digits: u32) -> u64 {
    let mod_div = 10u64.pow(last_n_digits);
    let mut ans = 0u64;
    for i in 1..=n {
        ans = (ans + mod_pow(i, i, mod_div)) % mod_div;
    }
    ans
}

pub fn solve_default() -> String {
    solve(1000, 10).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("9110846700", solve_default());
    }
}
