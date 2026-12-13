//! PROBLEM
//!
//! Starting with 1 and spiralling anticlockwise in the following way, a square spiral with side length 7 is formed.
//!
//! What is the side length of the square spiral for which the ratio of primes along both diagonals first
//! falls below 10%?
//!
//! ANSWER: 26241

use crate::util::is_prime;

pub fn solve(ratio: f64) -> u64 {
    let mut prime_count = 0u64;
    let mut layer = 0u64;
    loop {
        layer += 1;
        let side = 2 * layer + 1;
        let squared = side * side;
        let corners = [
            squared,
            squared - 2 * layer,
            squared - 4 * layer,
            squared - 6 * layer,
        ];
        for corner in corners {
            if is_prime(corner) {
                prime_count += 1;
            }
        }

        let total = 4 * layer + 1;
        if (prime_count as f64) / (total as f64) < ratio {
            return side;
        }
    }
}

pub fn solve_default() -> String {
    solve(0.1).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("26241", solve_default());
    }
}
