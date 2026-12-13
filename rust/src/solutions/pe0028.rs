//! PROBLEM
//!
//! Starting with the number 1 and moving to the right in a clockwise direction a 5 by 5 spiral
//! is formed as follows:
//!
//! 21 22 23 24 25
//! 20  7  8  9 10
//! 19  6  1  2 11
//! 18  5  4  3 12
//! 17 16 15 14 13
//!
//! It can be verified that the sum of the numbers on the diagonals is 101.
//!
//! What is the sum of the numbers on the diagonals in a 1001 by 1001 spiral formed in the
//! same way?
//!
//! ANSWER: 669171001

pub fn solve(size: u64) -> u64 {
    // The four corners of each successive ring are k^2, k^2-(k-1), k^2-2(k-1), k^2-3(k-1)
    let mut total: u64 = 1;
    for k in (3..=size).step_by(2) {
        let corner_sum = 4 * k * k - 6 * (k - 1);
        total += corner_sum;
    }
    total
}

pub fn solve_default() -> String {
    solve(1001).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("669171001", solve_default());
    }
}
