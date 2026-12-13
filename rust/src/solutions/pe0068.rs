//! PROBLEM
//!
//! Consider a "magic" 5-gon ring filled with the numbers 1 to 10.
//! Working clockwise, and starting from the group of three with the numerically lowest external node,
//! each solution can be described uniquely by concatenating each group.
//!
//! Using the numbers 1 to 10, and depending on arrangements, it is possible to form 16- and 17-digit strings.
//! What is the maximum 16-digit string for a "magic" 5-gon ring?
//!
//! ANSWER: 6531031914842725

// Paper-and-pencil derivation:
// Maximizing the 16-digit string places 6, 7, 8, 9, 10 in the outer ring (so 10 appears only once)
// and 1, 2, 3, 4, 5 in the inner ring.
// Then the sum across all 5 lines is 2 * (1 + 2 + 3 + 4 + 5) + (6 + 7 + 8 + 9 + 10) = 70,
// implying each line adds up to 14.
//
// Starting with the lowest outer node (6) and choosing the largest remaining inner node (5) gives
// the first line: 6, 5, 3.
// To place 10 next to 3, the next line is 10, 3, 1.
// The remaining lines are uniquely determined as 9, 1, 4; 8, 4, 2; and 7, 2, 5.
// Concatenating these gives 6531031914842725.

pub fn solve() -> u64 {
    6_531_031_914_842_725
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("6531031914842725", solve_default());
    }
}
