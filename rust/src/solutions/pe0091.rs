//! PROBLEM
//!
//! The points P(x1,y1) and Q(x2,y2) are plotted at integer co-ordinates and are joined to the origin, O to form OPQ.
//!
//! There are exactly fourteen triangles containing a right angle that can be formed when each co-ordinate lies between
//! 0 and 2 inclusive; that is, 0 <= x1,x2,y1,y2 <= 2.
//!
//! Given that 0 <= x1,x2,y1,y2 <= 50, how many right triangles can be formed?
//!
//! ANSWER: 14234

pub fn solve(n: u64) -> u64 {
    let mut ans = 3 * n * n;

    for x1 in 1..n {
        for x2 in x1..=n {
            for y1 in 1..=n {
                for y2 in 0..y1 {
                    if x1 * (x2 - x1) == y1 * (y1 - y2) {
                        ans += 2;
                    }
                }
            }
        }
    }

    ans
}

pub fn solve_default() -> String {
    solve(50).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_solution() {
        assert_eq!(14, solve(2));
    }

    #[test]
    fn test_solution() {
        assert_eq!("14234", solve_default());
    }
}
