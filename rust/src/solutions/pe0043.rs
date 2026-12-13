//! PROBLEM
//!
//! The number, 1406357289, is a 0 to 9 pandigital number because it is made up of each of
//! the digits 0 to 9 in some order, but it also has a rather interesting sub-string divisibility property.
//!
//! Let d1 be the 1st digit, d2 be the 2nd digit, and so on. In this way, we note the following:
//!
//! d2d3d4=406 is divisible by 2
//! d3d4d5=063 is divisible by 3
//! d4d5d6=635 is divisible by 5
//! d5d6d7=357 is divisible by 7
//! d6d7d8=572 is divisible by 11
//! d7d8d9=728 is divisible by 13
//! d8d9d10=289 is divisible by 17
//! Find the sum of all 0 to 9 pandigital numbers with this property.
//!
//! ANSWER: 16695334890

pub fn solve(n_criteria: usize) -> u64 {
    let small_primes: [u32; 8] = [1, 2, 3, 5, 7, 11, 13, 17];

    // All possible last two distinct digits.
    let mut possible: Vec<Vec<u8>> = Vec::with_capacity(90);
    for x in 0u8..10 {
        for y in 0u8..10 {
            if y != x {
                possible.push(vec![x, y]);
            }
        }
    }

    // Loop backwards over divisor criteria to prune the search space.
    for &divisor in small_primes[..=n_criteria].iter().rev() {
        let prev = possible;
        possible = Vec::new();
        for tup in &prev {
            for digit in 0u8..10 {
                if !tup.contains(&digit) {
                    let test = u32::from(digit) * 100 + u32::from(tup[0]) * 10 + u32::from(tup[1]);
                    if test.is_multiple_of(divisor) {
                        let mut next = Vec::with_capacity(tup.len() + 1);
                        next.push(digit);
                        next.extend_from_slice(tup);
                        possible.push(next);
                    }
                }
            }
        }
    }

    possible
        .iter()
        .map(|digits| digits.iter().fold(0u64, |acc, &d| acc * 10 + u64::from(d)))
        .sum()
}

pub fn solve_default() -> String {
    solve(7).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("16695334890", solve_default());
    }
}
