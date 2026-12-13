//! PROBLEM
//!
//! Consider the fraction, n/d, where n and d are positive integers. If n<d and HCF(n,d)=1, it is called a
//! reduced proper fraction.
//!
//! By listing the set of reduced proper fractions for d <= 1,000,000 in ascending order of size, find the
//! numerator of the fraction immediately to the left of 3/7.
//!
//! ANSWER: 428570

pub fn solve(limit: u64) -> u64 {
    let mut best_numerator = 0u64;
    let mut best_denominator = 1u64;

    for denominator in 2..=limit {
        let numerator = (3 * denominator - 1) / 7;
        if numerator * 7 < 3 * denominator
            && numerator * best_denominator > best_numerator * denominator
        {
            best_numerator = numerator;
            best_denominator = denominator;
        }
    }

    best_numerator
}

pub fn solve_default() -> String {
    solve(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("428570", solve_default());
    }
}
