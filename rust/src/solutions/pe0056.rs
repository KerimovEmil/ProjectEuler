//! PROBLEM
//!
//! A googol (10^100) is a massive number: one followed by one-hundred zeros;
//! 100^100 is almost unimaginably large: one followed by two-hundred zeros.
//! Despite their size, the sum of the digits in each number is only 1.
//!
//! Considering natural numbers of the form, a^b, where a, b < 100, what is the maximum digital sum?
//!
//! ANSWER: 972

use num_bigint::BigUint;

fn sum_digits(n: &BigUint) -> u32 {
    n.to_radix_le(10).into_iter().map(u32::from).sum()
}

pub fn solve(max_value: u32) -> u32 {
    let mut max_dig_sum = 0u32;
    for a in 1..max_value {
        let mut num = BigUint::from(1u32);
        for _ in 1..max_value {
            num *= a;
            let dig_sum = sum_digits(&num);
            if dig_sum > max_dig_sum {
                max_dig_sum = dig_sum;
            }
        }
    }
    max_dig_sum
}

pub fn solve_default() -> String {
    solve(100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("972", solve_default());
    }
}
