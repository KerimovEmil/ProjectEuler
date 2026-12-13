//! PROBLEM
//!
//! By using each of the digits from the set, {1, 2, 3, 4}, exactly once, and making use of the four arithmetic
//! operations (+, -, *, /) and brackets/parentheses, it is possible to form different positive integer targets.
//!
//! Using the set, {1, 2, 3, 4}, it is possible to obtain thirty-one different target numbers of which 36 is the
//! maximum, and each of the numbers 1 to 28 can be obtained before encountering the first non-expressible number.
//!
//! Find the set of four distinct digits, a < b < c < d, for which the longest set of consecutive positive integers,
//! 1 to n, can be obtained, giving your answer as a string: abcd.
//!
//! ANSWER: 1258

use std::collections::HashSet;

use num_rational::Ratio;

fn get_targets(digits: [i64; 4]) -> HashSet<i64> {
    let mut dp: Vec<HashSet<Ratio<i64>>> = vec![HashSet::new(); 16];
    for (i, &d) in digits.iter().enumerate() {
        dp[1 << i].insert(Ratio::from_integer(d));
    }

    for mask in 1usize..16 {
        if mask.count_ones() == 1 {
            continue;
        }
        let mut res = HashSet::new();
        let mut submask = (mask - 1) & mask;
        while submask > (mask ^ submask) {
            let s1 = submask;
            let s2 = mask ^ submask;
            for &a in &dp[s1] {
                for &b in &dp[s2] {
                    res.insert(a + b);
                    res.insert(a - b);
                    res.insert(b - a);
                    res.insert(a * b);
                    if *b.numer() != 0 {
                        res.insert(a / b);
                    }
                    if *a.numer() != 0 {
                        res.insert(b / a);
                    }
                }
            }
            submask = (submask - 1) & mask;
        }
        dp[mask] = res;
    }

    dp[15]
        .iter()
        .filter(|r| r.is_integer() && *r.numer() > 0)
        .map(|r| *r.numer())
        .collect()
}

fn consecutive_length(pos_ints: &HashSet<i64>) -> usize {
    let mut n = 1i64;
    while pos_ints.contains(&n) {
        n += 1;
    }
    (n - 1) as usize
}

pub fn solve() -> String {
    let mut best_len = 0usize;
    let mut best_digits = [0i64; 4];

    for a in 1..=9 {
        for b in (a + 1)..=9 {
            for c in (b + 1)..=9 {
                for d in (c + 1)..=9 {
                    let digits = [a, b, c, d];
                    let targets = get_targets(digits);
                    let length = consecutive_length(&targets);
                    if length > best_len {
                        best_len = length;
                        best_digits = digits;
                    }
                }
            }
        }
    }

    format!(
        "{}{}{}{}",
        best_digits[0], best_digits[1], best_digits[2], best_digits[3]
    )
}

pub fn solve_default() -> String {
    solve()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        let targets = get_targets([1, 2, 3, 4]);
        assert_eq!(28, consecutive_length(&targets));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1258", solve_default());
    }
}
