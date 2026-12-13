//! PROBLEM
//!
//! Some positive integers n have the property that the sum [ n + reverse(n) ] consists entirely of odd (decimal) digits.
//! For instance, 36 + 63 = 99 and 409 + 904 = 1313. We will call such numbers reversible; so 36, 63, 409, and 904 are
//! reversible. Leading zeroes are not allowed in either n or reverse(n).
//!
//! There are 120 reversible numbers below one-thousand.
//!
//! How many reversible numbers are there below one-billion (10^9)?
//!
//! ANSWER: 608720

pub fn solve(n: u64) -> u64 {
    let mut max_dig = 0u32;
    let mut p = 10u64;
    while p <= n {
        max_dig += 1;
        p *= 10;
    }

    let mut count = 0u64;
    for d in 1..=max_dig {
        if d.is_multiple_of(2) {
            count += 20 * 30u64.pow(d / 2 - 1);
        } else if d % 4 == 3 {
            count += 100 * 500u64.pow((d + 1) / 4 - 1);
        }
    }
    count
}

pub fn solve_default() -> String {
    solve(1_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(120, solve(1_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("608720", solve_default());
    }
}
