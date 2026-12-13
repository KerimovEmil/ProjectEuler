//! PROBLEM
//!
//! Euler's Totient function, φ(n), is used to determine the number of positive numbers
//! less than or equal to n which are relatively prime to n.
//!
//! Interestingly, φ(87109)=79180, and it can be seen that 87109 is a permutation of 79180.
//!
//! Find the value of n, 1 < n < 10^7, for which φ(n) is a permutation of n and the ratio n/φ(n) produces a minimum.
//!
//! ANSWER: 8319823

use crate::util::primes_upto;

fn is_permutation(mut a: u64, mut b: u64) -> bool {
    let mut counts = [0i32; 10];
    while a > 0 {
        counts[(a % 10) as usize] += 1;
        a /= 10;
    }
    while b > 0 {
        counts[(b % 10) as usize] -= 1;
        b /= 10;
    }
    counts.iter().all(|&c| c == 0)
}

pub fn solve(max_n: u64) -> u64 {
    let prime_limit = (2.0 * (max_n as f64).sqrt()) as usize;
    let ls_p = primes_upto(prime_limit);

    let mut best_n = 0u64;
    let mut best_phi = 0u64;

    for (i, &p1) in ls_p.iter().enumerate() {
        let p1 = p1 as u64;
        for &p2 in &ls_p[i + 1..] {
            let p2 = p2 as u64;
            let n = p1 * p2;
            if n > max_n {
                break;
            }
            let phi = (p1 - 1) * (p2 - 1);
            let is_better = best_n == 0
                || u128::from(n) * u128::from(best_phi) < u128::from(best_n) * u128::from(phi);
            if is_better && is_permutation(n, phi) {
                best_n = n;
                best_phi = phi;
            }
        }
    }

    best_n
}

pub fn solve_default() -> String {
    solve(10_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("8319823", solve_default());
    }
}
