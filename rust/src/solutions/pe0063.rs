//! PROBLEM
//!
//! The 5-digit number, 16807 = 7^5, is also a fifth power. Similarly, the 9-digit number,
//! 134217728 = 8^9, is a ninth power.
//!
//! How many n-digit positive integers exist which are also an nth power?
//!
//! ANSWER: 49

pub fn solve() -> u64 {
    let mut count = 0;
    for x in 1u32..10 {
        let log_x = f64::from(x).log10();
        for n in 1u32..22 {
            if f64::from(n - 1) / f64::from(n) <= log_x {
                count += 1;
            }
        }
    }
    count
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("49", solve_default());
    }
}
