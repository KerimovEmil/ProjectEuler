//! PROBLEM
//!
//! In the hexadecimal number system numbers are represented using 16 different digits:
//! 0,1,2,3,4,5,6,7,8,9,A,B,C,D,E,F.
//!
//! How many hexadecimal numbers containing at most sixteen hexadecimal digits exist with all of
//! the digits 0, 1, and A present at least once?
//! Give your answer as an uppercase hexadecimal number without leading zeroes.
//!
//! ANSWER: 3D58725572C62302

fn num_with_length_k(k: u32) -> i128 {
    // Inclusion-exclusion principle:
    // 15*16^(k-1) - 43*15^(k-1) + 41*14^(k-1) - 13^k
    15 * 16_i128.pow(k - 1) - 43 * 15_i128.pow(k - 1) + 41 * 14_i128.pow(k - 1) - 13_i128.pow(k)
}

pub fn solve(max_digits: u32) -> String {
    let total: i128 = (3..=max_digits).map(num_with_length_k).sum();
    format!("{total:X}")
}

pub fn solve_default() -> String {
    solve(16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!("4", solve(3));
    }

    #[test]
    fn test_solution() {
        assert_eq!("3D58725572C62302", solve_default());
    }
}
