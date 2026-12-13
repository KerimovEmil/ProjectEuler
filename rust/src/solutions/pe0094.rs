//! PROBLEM
//!
//! It is easily proved that no equilateral triangle exists with integral length sides and integral area.
//! However, the almost equilateral triangle 5-5-6 has an area of 12 square units.
//!
//! We shall define an almost equilateral triangle to be a triangle for which two sides are equal
//! and the third differs by no more than one unit.
//!
//! Find the sum of the perimeters of all almost equilateral triangles with integral side lengths and area
//! and whose perimeters do not exceed one billion (1,000,000,000).
//!
//! ANSWER: 518408346

pub fn solve(limit: u64) -> u64 {
    // For an almost equilateral triangle with sides (a, a, c) and c = a +/- 1:
    // Case 1: c = a + 1 => (3a - 1)^2 - 3y^2 = 4 with x = 3a - 1 (x = 2 mod 3)
    // Case 2: c = a - 1 => (3a + 1)^2 - 3y^2 = 4 with x = 3a + 1 (x = 1 mod 3)
    //
    // Solutions to x^2 - 3y^2 = 4 are generated from (x_1, y_1) = (4, 2)
    // via (x + y*sqrt(3)) * (2 + sqrt(3)).
    let (mut x, mut y) = (4u64, 2u64);
    let mut total_perimeter = 0u64;

    loop {
        (x, y) = (2 * x + 3 * y, x + 2 * y);

        if x % 3 == 2 {
            let a = (x + 1) / 3;
            let p = 3 * a + 1;
            if p > limit {
                break;
            }
            if a > 1 {
                total_perimeter += p;
            }
        } else if x % 3 == 1 {
            let a = (x - 1) / 3;
            let c = a - 1;
            let p = 3 * a - 1;
            if p > limit {
                break;
            }
            if c > 0 {
                total_perimeter += p;
            }
        }
    }

    total_perimeter
}

pub fn solve_default() -> String {
    solve(1_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("518408346", solve_default());
    }
}
