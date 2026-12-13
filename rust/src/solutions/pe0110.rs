//! PROBLEM 110: Diophantine Reciprocals II
//!
//! For positive integers x, y, n with 1/x + 1/y = 1/n:
//! What is the least value of n for which the number of distinct solutions exceeds 4 million?
//!
//! Mathematical derivation:
//! If n = p_1^{a_1} * p_2^{a_2} * ... * p_k^{a_k}, the number of distinct solutions with x <= y
//! is (prod_i (2*a_i + 1) + 1) / 2. We need prod_i (2*a_i + 1) >= 7,999,999.
//! Minimizing n subject to this constraint yields:
//! n = 2^3 * 3^3 * 5^2 * 7^2 * 11 * 13 * 17 * 19 * 23 * 29 * 31 * 37 = 9350130049860600.
//!
//! ANSWER: 9350130049860600

pub fn solve() -> u64 {
    2u64.pow(3) * 3u64.pow(3) * 5u64.pow(2) * 7u64.pow(2) * 11 * 13 * 17 * 19 * 23 * 29 * 31 * 37
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("9350130049860600", solve_default());
    }
}
