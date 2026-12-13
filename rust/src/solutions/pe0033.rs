//! PROBLEM
//!
//! The fraction 49/98 is a curious fraction, as an inexperienced mathematician in attempting to
//! simplify it may incorrectly believe that 49/98 = 4/8, which is correct, is obtained by
//! cancelling the 9s.
//!
//! We shall consider fractions like, 30/50 = 3/5, to be trivial examples.
//!
//! There are exactly four non-trivial examples of this type of fraction, less than one in
//! value, and containing two digits in the numerator and denominator.
//!
//! If the product of these four fractions is given in its lowest common terms, find the value
//! of the denominator.
//!
//! ANSWER: 100

use crate::util::gcd;

pub fn solve(limit: u64) -> u64 {
    let mut prod_numerator: u64 = 1;
    let mut prod_denominator: u64 = 1;

    for numerator in 10..limit {
        let num_str = numerator.to_string();
        for denominator in (numerator + 1)..limit {
            if numerator.is_multiple_of(10) && denominator.is_multiple_of(10) {
                continue;
            }

            let den_str = denominator.to_string();
            let mut shared_digit = None;
            let mut multiple_shared = false;
            for ch in num_str.chars() {
                if den_str.contains(ch) {
                    match shared_digit {
                        None => shared_digit = Some(ch),
                        Some(prev) if prev == ch => {}
                        Some(_) => {
                            multiple_shared = true;
                            break;
                        }
                    }
                }
            }

            let Some(digit) = shared_digit else {
                continue;
            };
            if multiple_shared {
                continue;
            }

            if num_str.matches(digit).count() > 1 || den_str.matches(digit).count() > 1 {
                continue;
            }

            let new_num: u64 = num_str.replacen(digit, "", 1).parse().unwrap();
            let new_den: u64 = den_str.replacen(digit, "", 1).parse().unwrap();
            if new_den == 0 {
                continue;
            }

            if numerator * new_den == denominator * new_num {
                prod_numerator *= numerator;
                prod_denominator *= denominator;
            }
        }
    }

    let common = gcd(prod_numerator, prod_denominator);
    prod_denominator / common
}

pub fn solve_default() -> String {
    solve(100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("100", solve_default());
    }
}
