//! PROBLEM
//!
//! We shall say that an n-digit number is pandigital if it makes use of all the digits 1 to n
//! exactly once; for example, the 5-digit number, 15234, is 1 through 5 pandigital.
//! The product 7254 is unusual, as the identity, 39 × 186 = 7254, containing multiplicand,
//! multiplier, and product is 1 through 9 pandigital.
//! Find the sum of all products whose multiplicand/multiplier/product identity can be written
//! as a 1 through 9 pandigital.
//!
//! HINT: Some products can be obtained in more than one way so be sure to only include it once
//! in your sum.
//!
//! ANSWER: 45228

use std::collections::HashSet;

fn check_digits(mut n: u64, mut mask: u16) -> Option<u16> {
    while n > 0 {
        let bit = 1u16 << (n % 10);
        if mask & bit != 0 {
            return None;
        }
        mask |= bit;
        n /= 10;
    }
    Some(mask)
}

fn is_pandigital_product(a: u64, b: u64) -> bool {
    // Bit 0 is pre-set to disallow digit 0; all 10 bits (0..=9) set == 0x3FF.
    let Some(mask) = check_digits(a, 1u16) else {
        return false;
    };
    let Some(mask) = check_digits(b, mask) else {
        return false;
    };
    let Some(mask) = check_digits(a * b, mask) else {
        return false;
    };
    mask == 0x3FF
}

pub fn solve(max_x: u64, max_y: u64) -> u64 {
    let mut products = HashSet::new();
    for i in 1..max_x {
        for j in 1..max_y {
            if is_pandigital_product(i, j) {
                products.insert(i * j);
            }
        }
    }
    products.into_iter().sum()
}

pub fn solve_default() -> String {
    solve(100, 10000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("45228", solve_default());
    }
}
