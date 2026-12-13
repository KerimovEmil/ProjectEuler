//! PROBLEM
//!
//! It can be seen that the number, 125874, and its double, 251748, contain exactly the same digits, but in a
//! different order.
//!
//! Find the smallest positive integer, x, such that 2x, 3x, 4x, 5x, and 6x, contain the same digits.
//!
//! ANSWER: 142857

fn digit_mask(mut n: u64) -> u16 {
    let mut mask = 0u16;
    while n > 0 {
        mask |= 1 << (n % 10);
        n /= 10;
    }
    mask
}

fn is_permuted(n: u64) -> bool {
    let digits = digit_mask(n);
    (2..7).all(|multiplier| digit_mask(multiplier * n) == digits)
}

pub fn solve() -> u64 {
    (1u64..).find(|&x| is_permuted(x)).unwrap()
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("142857", solve_default());
    }
}
