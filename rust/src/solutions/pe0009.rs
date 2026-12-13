//! PROBLEM
//!
//! A Pythagorean triplet is a set of three natural numbers, a < b < c, for which,
//! a^2 + b^2 = c^2
//!
//! For example, 3^2 + 4^2 = 9 + 16 = 25 = 5^2.
//!
//! There exists exactly one Pythagorean triplet for which a + b + c = 1000.
//! Find the product abc.
//!
//! ANSWER: 31875000

pub fn solve(perimeter: u64) -> Option<u64> {
    for a in 1..perimeter {
        for b in (a + 1)..perimeter {
            if a + b >= perimeter {
                break;
            }
            let c = perimeter - a - b;
            if a * a + b * b == c * c {
                return Some(a * b * c);
            }
        }
    }
    None
}

pub fn solve_default() -> String {
    solve(1000).unwrap().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timeit;

    #[test]
    fn test_sample() {
        assert_eq!(Some(60), solve(12));
    }

    #[test]
    fn test_solution() {
        let answer = timeit("PE0009", || solve(1000));
        assert_eq!(Some(31875000), answer);
    }
}
