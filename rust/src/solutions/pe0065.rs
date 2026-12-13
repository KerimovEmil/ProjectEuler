//! PROBLEM
//!
//! What is most surprising is that the important mathematical constant,
//! e = [2; 1, 2, 1, 1, 4, 1, 1, 6, 1, ..., 1, 2k, 1, ...].
//!
//! The first ten terms in the sequence of convergents for e are:
//! 2, 3, 8/3, 11/4, 19/7, 87/32, 106/39, 193/71, 1264/465, 1457/536, ...
//! The sum of digits in the numerator of the 10th convergent is 1 + 4 + 5 + 7 = 17.
//!
//! Find the sum of digits in the numerator of the 100th convergent of the continued fraction
//! for e.
//!
//! ANSWER: 272

use num_bigint::BigUint;

fn get_numerator(initial_term: u64, nth_convergent: usize) -> BigUint {
    let mut old_p = BigUint::from(1u64);
    let mut p = BigUint::from(initial_term);

    for i in 0..(nth_convergent - 1) {
        let a: u64 = match i % 3 {
            1 => 2 * ((i / 3) as u64 + 1),
            _ => 1,
        };
        let next_p = a * &p + &old_p;
        old_p = p;
        p = next_p;
    }

    p
}

pub fn solve(nth_convergent: usize) -> u64 {
    let numerator = get_numerator(2, nth_convergent);
    numerator
        .to_string()
        .bytes()
        .map(|b| u64::from(b - b'0'))
        .sum()
}

pub fn solve_default() -> String {
    solve(100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        assert_eq!(17, solve(10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("272", solve_default());
    }
}
