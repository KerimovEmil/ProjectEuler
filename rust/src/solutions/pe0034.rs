//! PROBLEM
//!
//! 145 is a curious number, as 1! + 4! + 5! = 1 + 24 + 120 = 145.
//!
//! Find the sum of all numbers which are equal to the sum of the factorial of their digits.
//!
//! Note: as 1! = 1 and 2! = 2 are not sums they are not included.
//!
//! ANSWER: 40730

const FACTORIALS: [u64; 10] = [1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880];

fn sum_of_factorial_of_digits(mut n: u64) -> u64 {
    let mut sum = 0;
    while n > 0 {
        sum += FACTORIALS[(n % 10) as usize];
        n /= 10;
    }
    sum
}

pub fn solve(max_x: u64) -> u64 {
    (3..max_x)
        .filter(|&i| sum_of_factorial_of_digits(i) == i)
        .sum()
}

pub fn solve_default() -> String {
    solve(2_540_160).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("40730", solve_default());
    }
}
