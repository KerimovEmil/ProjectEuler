//! PROBLEM
//!
//! It turns out that 12 cm is the smallest length of wire that can be bent to form an integer sided
//! right angle triangle in exactly one way, but there are many more examples.
//!
//! 12 cm: (3,4,5)
//! 24 cm: (6,8,10)
//! 30 cm: (5,12,13)
//! 36 cm: (9,12,15)
//! 40 cm: (8,15,17)
//! 48 cm: (12,16,20)
//!
//! In contrast, some lengths of wire, like 20 cm, cannot be bent to form an integer sided right
//! angle triangle, and other lengths allow more than one solution to be found; for example, using
//! 120 cm it is possible to form exactly three different integer sided right angle triangles.
//!
//! 120 cm: (30,40,50), (20,48,52), (24,45,51)
//!
//! Given that L is the length of the wire, for how many values of L <= 1,500,000 can exactly one
//! integer sided right angle triangle be formed?
//!
//! ANSWER: 161667

use crate::util::gcd;

pub fn solve(max_p: usize) -> usize {
    // Primitive Pythagorean triples:
    // a = m^2 - n^2, b = 2mn, c = m^2 + n^2 with m > n >= 1, gcd(m, n) == 1, m + n odd.
    // Perimeter p0 = a + b + c = 2m(m + n).
    let mut counts = vec![0u8; max_p + 1];
    let mut single_count = 0usize;

    let mut m = 2usize;
    while 2 * m * (m + 1) <= max_p {
        for n in 1..m {
            if (m + n).is_multiple_of(2) || gcd(m as u64, n as u64) != 1 {
                continue;
            }
            let p0 = 2 * m * (m + n);
            if p0 > max_p {
                break;
            }
            let mut p = p0;
            while p <= max_p {
                match counts[p] {
                    0 => {
                        counts[p] = 1;
                        single_count += 1;
                    }
                    1 => {
                        counts[p] = 2;
                        single_count -= 1;
                    }
                    _ => {}
                }
                p += p0;
            }
        }
        m += 1;
    }

    single_count
}

pub fn solve_default() -> String {
    solve(1_500_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("161667", solve_default());
    }
}
