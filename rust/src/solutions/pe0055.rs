//! PROBLEM
//!
//! If we take 47, reverse and add, 47 + 74 = 121, which is palindromic.
//!
//! A number that never forms a palindrome through the reverse and add process is called a Lychrel number.
//! For every number below ten-thousand, we assume it is Lychrel if it does not produce a palindrome
//! in fewer than fifty iterations.
//!
//! How many Lychrel numbers are there below ten-thousand?
//!
//! ANSWER: 249

fn to_digits_le(mut n: u64) -> Vec<u8> {
    let mut digits = Vec::new();
    while n > 0 {
        digits.push((n % 10) as u8);
        n /= 10;
    }
    digits
}

fn is_palindrome_digits(digits: &[u8]) -> bool {
    digits.iter().eq(digits.iter().rev())
}

fn add_reverse(digits: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(digits.len() + 1);
    let mut carry = 0u8;
    for (&a, &b) in digits.iter().zip(digits.iter().rev()) {
        let sum = a + b + carry;
        result.push(sum % 10);
        carry = sum / 10;
    }
    if carry > 0 {
        result.push(carry);
    }
    result
}

fn is_lychrel(n: u64, max_iter: usize) -> bool {
    let mut current = add_reverse(&to_digits_le(n));
    for _ in 0..max_iter {
        if is_palindrome_digits(&current) {
            return false;
        }
        current = add_reverse(&current);
    }
    true
}

pub fn solve(max_iter: usize, max_value: u64) -> usize {
    (1..max_value).filter(|&i| is_lychrel(i, max_iter)).count()
}

pub fn solve_default() -> String {
    solve(50, 10_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("249", solve_default());
    }
}
