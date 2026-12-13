//! Project Euler Problem 509: Divisor Nim.

use crate::util::timeit;

fn grundy_counts(n: u64) -> Vec<u64> {
    let mut counts = Vec::new();
    let mut cur = n;
    while cur > 0 {
        let next = cur >> 1;
        counts.push(cur - next);
        cur = next;
    }
    counts
}

#[cfg(test)]
fn compute_s_exact(n: u64) -> u128 {
    let counts = grundy_counts(n);
    let num_states = counts.len();
    let mut losing = 0u128;

    for (e1, &c1) in counts.iter().enumerate() {
        let c1 = u128::from(c1);
        for (e2, &c2) in counts.iter().enumerate() {
            let e3 = e1 ^ e2;
            if e3 < num_states {
                losing += c1 * u128::from(c2) * u128::from(counts[e3]);
            }
        }
    }

    let n128 = u128::from(n);
    n128 * n128 * n128 - losing
}

fn compute_s_mod(n: u64, modulus: u64) -> u64 {
    let m = u128::from(modulus);
    let counts: Vec<u128> = grundy_counts(n)
        .into_iter()
        .map(|c| u128::from(c) % m)
        .collect();
    let num_states = counts.len();
    let mut losing = 0u128;

    for (e1, &c1) in counts.iter().enumerate() {
        for (e2, &c2) in counts.iter().enumerate() {
            let e3 = e1 ^ e2;
            if e3 < num_states {
                losing = (losing + (c1 * c2 % m) * counts[e3]) % m;
            }
        }
    }

    let n_mod = u128::from(n) % m;
    let total = (n_mod * n_mod % m) * n_mod % m;
    ((total + m - losing) % m) as u64
}

pub fn solve() -> u64 {
    timeit("PE0509", || {
        compute_s_mod(123_456_787_654_321, 1_234_567_890)
    })
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(692, compute_s_exact(10));
        assert_eq!(735_494, compute_s_exact(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("151725678", solve_default());
    }
}
