//! PROBLEM
//!
//! Let (a, b, c) represent the three sides of a right angle triangle with integral length sides.
//! It is possible to place four such triangles together to form a square with length c.
//!
//! For example, (3, 4, 5) triangles can be placed together to form a 5 by 5 square with a 1 by 1 hole in the middle and
//! it can be seen that the 5 by 5 square can be tiled with twenty-five 1 by 1 squares.
//!
//! However, if (5, 12, 13) triangles were used then the hole would measure 7 by 7 and these could not be used to tile
//! the 13 by 13 square.
//!
//! Given that the perimeter of the right triangle is less than one-hundred million, how many Pythagorean triangles
//! would allow such a tiling to take place?
//!
//! ANSWER: 10057761

pub fn solve(max_p: u64) -> u64 {
    let mut x = 7u64;
    let mut y = 5u64;
    let mut count = 0u64;
    while x + y < max_p {
        count += (max_p - 1) / (x + y);
        let next_x = 3 * x + 4 * y;
        let next_y = 2 * x + 3 * y;
        x = next_x;
        y = next_y;
    }
    count
}

pub fn solve_default() -> String {
    solve(100_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("10057761", solve_default());
    }
}
