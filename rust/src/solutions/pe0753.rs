use crate::util::{primes_upto, timeit};

const DEFAULT_MAX_P: usize = 6_000_000;

/// Builds a lookup table mapping each prime `p == 1 (mod 3)` up to `max_p`
/// to the unique integer `a == 1 (mod 3)` satisfying `4p = a^2 + 27b^2`.
fn build_a_table(max_p: usize) -> Vec<i32> {
    let limit4 = 4 * max_p as i64;
    let max_a = (limit4 as f64).sqrt() as i64 + 1;

    let mut a_start = -max_a;
    while a_start.rem_euclid(3) != 1 {
        a_start -= 1;
    }

    let mut table = vec![0i32; max_p + 1];
    let mut a = a_start;
    while a <= max_a {
        let a2 = a * a;
        let rem = limit4 - a2;
        if rem > 0 {
            let mut b = if a & 1 == 0 { 2 } else { 1 };
            while 27 * b * b <= rem {
                let p = ((a2 + 27 * b * b) / 4) as usize;
                table[p] = a as i32;
                b += 2;
            }
        }
        a += 3;
    }
    table
}

pub fn solve(max_p: usize) -> i64 {
    let a_table = build_a_table(max_p);
    let mut ans: i64 = 0;

    for p in primes_upto(max_p) {
        let pi = p as i64;
        if p % 3 != 1 {
            ans += (pi - 1) * (pi - 2);
        } else {
            ans += (pi - 1) * (i64::from(a_table[p]) + pi - 8);
        }
    }

    ans
}

pub fn solve_default() -> String {
    timeit("PE0753", || solve(DEFAULT_MAX_P)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() {
        assert_eq!(59_762, solve(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("4714126766770661630", solve_default());
    }
}
