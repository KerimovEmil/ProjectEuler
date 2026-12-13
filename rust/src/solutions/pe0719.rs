//! PROBLEM
//!
//! We define an S-number to be a natural number, n, that is a perfect square and its square root can be
//! obtained by splitting the decimal representation of n into 2 or more numbers then adding the numbers.
//!
//! For example, 81 is an S-number because sqrt(81) = 8 + 1.
//! 6724 is an S-number: sqrt(6724) = 6 + 72 + 4.
//! 8281 is an S-number: sqrt(8281) = 8 + 2 + 81 = 82 + 8 + 1.
//! 9801 is an S-number: sqrt(9801) = 98 + 0 + 1.
//!
//! Further we define T(N) to be the sum of all S numbers n <= N. You are given T(10^4) = 41333.
//!
//! Find T(10^12).
//!
//! ANSWER: 128088830547982

fn can_split(num: u64, target: u64) -> bool {
    if num < target {
        return false;
    }
    if num == target {
        return true;
    }

    let r = num % 10;
    if r >= target {
        return false;
    }
    if can_split(num / 10, target - r) {
        return true;
    }

    let r2 = num % 100;
    if r2 >= target {
        return false;
    }
    if r2 != r && can_split(num / 100, target - r2) {
        return true;
    }

    let r3 = num % 1_000;
    if r3 >= target {
        return false;
    }
    if r3 != r2 && can_split(num / 1_000, target - r3) {
        return true;
    }

    let r4 = num % 10_000;
    if r4 >= target {
        return false;
    }
    if r4 != r3 && can_split(num / 10_000, target - r4) {
        return true;
    }

    let r5 = num % 100_000;
    if r5 >= target {
        return false;
    }
    if r5 != r4 && can_split(num / 100_000, target - r5) {
        return true;
    }

    let r6 = num % 1_000_000;
    if r6 >= target {
        return false;
    }
    r6 != r5 && can_split(num / 1_000_000, target - r6)
}

pub fn is_s_number(s: u64) -> bool {
    if s < 2 {
        return false;
    }
    let rem = s % 9;
    if rem != 0 && rem != 1 {
        return false;
    }
    can_split(s * s, s)
}

pub fn solve(limit: u64) -> u64 {
    let limit_s = limit.isqrt();
    let mut total = 0u64;
    let max_k = limit_s / 9;
    for k in 1..=max_k {
        let s = 9 * k;
        if can_split(s * s, s) {
            total += s * s;
        }
        let s = 9 * k + 1;
        if s <= limit_s && can_split(s * s, s) {
            total += s * s;
        }
    }
    total
}

pub fn solve_default() -> String {
    solve(1_000_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert!(is_s_number(9));
        assert!(is_s_number(82));
        assert!(is_s_number(91));
        assert!(is_s_number(99));
        assert_eq!(41_333, solve(10_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("128088830547982", solve_default());
    }
}
