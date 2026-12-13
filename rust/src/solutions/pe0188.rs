//! PROBLEM
//!
//! The hyperexponentiation or tetration of a number a by a positive integer b, denoted by a↑↑b,
//! is recursively defined by:
//!
//! a↑↑1 = a,
//! a↑↑(k+1) = a^(a↑↑k).
//!
//! Thus we have e.g. 3↑↑2 = 3^3 = 27, hence 3↑↑3 = 3^27 = 7625597484987 and 3↑↑4 is roughly
//! 10^(3.6383346400240996*10^12).
//!
//! Find the last 8 digits of 1777↑↑1855.
//!
//! ANSWER: 95962097

use crate::util::mod_pow;

/// Computes `a ↑↑ k mod m` iteratively until convergence or completion.
fn hyper_exponentiation_mod(a: u64, mut k: u64, m: u64) -> u64 {
    let mut previous = 0;
    let mut current = 1;
    while k >= 1 {
        current = mod_pow(a, current, m);
        if current == previous {
            break;
        }
        previous = current;
        k -= 1;
    }
    current
}

pub fn solve(a: u64, k: u64, m: u64) -> u64 {
    hyper_exponentiation_mod(a, k, m)
}

pub fn solve_default() -> String {
    solve(1777, 1855, 100_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("95962097", solve_default());
    }
}
