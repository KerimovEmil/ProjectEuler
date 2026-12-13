//! PROBLEM
//!
//! Starting in the top left corner of a 2 x 2 grid, and only being able to move to the right and down,
//! there are exactly 6 routes to the bottom right corner.
//!
//! How many such routes are there through a 20 x 20 grid?
//!
//! ANSWER: 137846528820

use crate::util::combin;

pub fn solve(n: u64) -> u128 {
    // number of routes = choose(2n, n)
    combin(2 * n, n)
}

pub fn solve_default() -> String {
    solve(20).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("137846528820", solve_default());
    }
}
