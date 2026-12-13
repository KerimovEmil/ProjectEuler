//! PROBLEM
//!
//! The first ten continued fraction representations of (irrational) square roots are:
//! sqrt(2) = [1;(2)], period=1
//! sqrt(3) = [1;(1,2)], period=2
//! sqrt(5) = [1;(4)], period=1
//! sqrt(6) = [1;(2,4)], period=2
//! sqrt(7) = [2;(1,1,1,4)], period=4
//! sqrt(8) = [2;(1,4)], period=2
//! sqrt(10) = [3;(6)], period=1
//! sqrt(11) = [3;(3,6)], period=2
//! sqrt(12) = [3;(2,6)], period=2
//! sqrt(13) = [3;(1,1,1,1,6)], period=5
//!
//! Exactly four continued fractions, for N <= 13, have an odd period.
//!
//! How many continued fractions for N <= 10,000 have an odd period?
//!
//! ANSWER: 1322

pub fn solve(limit: u64) -> u64 {
    let mut count = 0;
    for n in 2..=limit {
        let r0 = (n as f64).sqrt() as u64;
        if r0 * r0 == n || n.is_multiple_of(4) {
            continue;
        }

        let mut r = r0 as i64;
        let r0_i = r0 as i64;
        let n_i = n as i64;
        let mut k = 1i64;
        let mut period = 0u64;
        while k != 1 || period == 0 {
            k = (n_i - r * r) / k;
            r = (r0_i + r) / k * k - r;
            period += 1;
        }
        if period % 2 == 1 {
            count += 1;
        }
    }
    count
}

pub fn solve_default() -> String {
    solve(10_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smaller_solution() {
        assert_eq!(4, solve(13));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1322", solve_default());
    }
}
