//! PROBLEM
//!
//! Surprisingly there are only three numbers that can be written as the sum of fourth powers
//! of their digits:
//!
//! 1634 = 1^4 + 6^4 + 3^4 + 4^4
//! 8208 = 8^4 + 2^4 + 0^4 + 8^4
//! 9474 = 9^4 + 4^4 + 7^4 + 4^4
//! As 1 = 1^4 is not a sum it is not included.
//!
//! The sum of these numbers is 1634 + 8208 + 9474 = 19316.
//!
//! Find the sum of all the numbers that can be written as the sum of fifth powers of their
//! digits.
//!
//! ANSWER: 443839

pub fn solve(power: u32, max_num: u64) -> u64 {
    let digit_powers: [u64; 10] = std::array::from_fn(|d| (d as u64).pow(power));

    let mut total = 0;
    for n in 10..max_num {
        let mut m = n;
        let mut sum = 0;
        while m > 0 {
            sum += digit_powers[(m % 10) as usize];
            m /= 10;
        }
        if sum == n {
            total += n;
        }
    }
    total
}

pub fn solve_default() -> String {
    solve(5, 6 * 9u64.pow(5)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("443839", solve_default());
    }
}
