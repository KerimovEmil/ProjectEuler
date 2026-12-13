//! PROBLEM
//!
//! Consider the fraction, n/d, where n and d are positive integers. If n<d and HCF(n,d)=1, it is called a reduced proper
//! fraction.
//! If we list the set of reduced proper fractions for d <= 8 in ascending order of size, there are 21 elements.
//!
//! How many elements would be contained in the set of reduced proper fractions for d <= 1,000,000?
//!
//! ANSWER: 303963552391

use std::collections::HashMap;

/// Calculates the length of the n-th Farey sequence using the recurrence:
/// `|F_n| = n * (n + 3) / 2 - sum_{d=2}^{n} |F_{floor(n / d)}|`
/// grouped by equal quotients `floor(n / d)`.
fn len_farey_seq(n: u64, memo: &mut HashMap<u64, u64>) -> u64 {
    if n == 1 {
        return 2;
    }
    if let Some(&val) = memo.get(&n) {
        return val;
    }

    let mut total = n * (n + 3) / 2;
    let mut d = 2;
    while d <= n {
        let q = n / d;
        let last_d = n / q;
        let count = last_d - d + 1;
        total -= count * len_farey_seq(q, memo);
        d = last_d + 1;
    }

    memo.insert(n, total);
    total
}

pub fn solve(n: u64) -> u64 {
    let mut memo = HashMap::new();
    len_farey_seq(n, &mut memo) - 2 // subtract the 0/1 and 1/1 cases
}

pub fn solve_default() -> String {
    solve(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_solution() {
        assert_eq!(21, solve(8));
    }

    #[test]
    fn test_solution() {
        assert_eq!("303963552391", solve_default());
    }
}
