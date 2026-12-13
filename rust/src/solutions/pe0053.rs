//! PROBLEM
//!
//! There are exactly ten ways of selecting three from five, 12345:
//! 123, 124, 125, 134, 135, 145, 234, 235, 245, and 345
//!
//! In combinatorics, we use the notation, (5 choose 3) = 10
//! In general, (n choose r) = n!/(r! * (n-r)!), where r <= n
//!
//! It is not until n=23, that a value exceeds one-million: (23 choose 10) = 1144066
//! How many, not necessarily distinct, values of (n choose r) for 1<=n<=100 are greater than one-million?
//!
//! ANSWER: 4075

use crate::util::combin;

pub fn solve(max_int: u128, max_n: u64) -> u64 {
    let mut count = 0u64;
    for n in 0..=max_n {
        for r in 0..=(n / 2) {
            if combin(n, r) > max_int {
                count += n - 2 * r + 1;
                break;
            }
        }
    }
    count
}

pub fn solve_default() -> String {
    solve(1_000_000, 100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("4075", solve_default());
    }
}
