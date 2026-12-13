//! PROBLEM
//!
//! Take the number 192 and multiply it by each of 1, 2, and 3:
//! 192 * 1 = 192
//! 192 * 2 = 384
//! 192 * 3 = 576
//! By concatenating each product we get the 1 to 9 pandigital, 192384576.
//! We will call 192384576 the concatenated product of 192 and (1,2,3)
//!
//! The same can be achieved by starting with 9 and multiplying by 1, 2, 3, 4, and 5,
//! giving the pandigital, 918273645, which is the concatenated product of 9 and (1,2,3,4,5).
//!
//! What is the largest 1 to 9 pandigital 9-digit number that can be formed as the concatenated product of an integer
//! with (1,2, ... , n) where n > 1?
//!
//! ANSWER: 932718654

fn unique_digits(s: &str) -> bool {
    let mut mask = 0u16;
    for b in s.bytes() {
        if b == b'0' {
            return false;
        }
        let bit = 1u16 << (b - b'0');
        if mask & bit != 0 {
            return false;
        }
        mask |= bit;
    }
    true
}

fn create_sample_pandigital(num: u64, n_digit: usize) -> u64 {
    let mut num_str = num.to_string();
    if !unique_digits(&num_str) {
        return 0;
    }
    for i in 2..n_digit as u64 {
        num_str.push_str(&(num * i).to_string());
        if !unique_digits(&num_str) {
            break;
        }
        if num_str.len() == n_digit {
            return num_str.parse::<u64>().unwrap_or(0);
        }
    }
    0
}

pub fn solve(max_integer: u64, n_digit: usize) -> u64 {
    (1..max_integer)
        .map(|i| create_sample_pandigital(i, n_digit))
        .max()
        .unwrap_or(0)
}

pub fn solve_default() -> String {
    solve(10_000, 9).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("932718654", solve_default());
    }
}
