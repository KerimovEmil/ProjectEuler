use std::collections::HashMap;

use crate::util::timeit;

fn isqrt(n: u64) -> u64 {
    let mut x = (n as f64).sqrt() as u64;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

fn build_phi_prefix(limit: usize) -> Vec<u64> {
    let mut phi: Vec<u64> = (0..=limit as u64).collect();
    for i in 2..=limit {
        if phi[i] == i as u64 {
            let p = i as u64;
            for j in (i..=limit).step_by(i) {
                phi[j] -= phi[j] / p;
            }
        }
    }
    for i in 1..=limit {
        phi[i] += phi[i - 1];
    }
    phi
}

struct Solver {
    modulus: u64,
    sieve_limit: usize,
    phi_pref: Vec<u64>,
    memo: HashMap<u64, u128>,
}

impl Solver {
    fn new(n: u64, modulus: u64, max_sieve: usize) -> Self {
        let sieve_limit = (n / 2).min(max_sieve as u64) as usize;
        let phi_pref = build_phi_prefix(sieve_limit);
        Self {
            modulus,
            sieve_limit,
            phi_pref,
            memo: HashMap::new(),
        }
    }

    fn get_phi(&mut self, x: u64) -> u128 {
        if x <= self.sieve_limit as u64 {
            return u128::from(self.phi_pref[x as usize]);
        }
        if let Some(&val) = self.memo.get(&x) {
            return val;
        }

        let x128 = u128::from(x);
        let total = x128 * (x128 + 1) / 2;
        let sx = isqrt(x);
        let max_d = x / (sx + 1);

        let mut s2 = 0u128;
        for q in 1..=sx {
            let count = u128::from(x / q - x / (q + 1));
            s2 += count * u128::from(self.phi_pref[q as usize]);
        }

        let d_thresh = x / (self.sieve_limit as u64);
        let mut s1 = 0u128;
        let split = max_d.min(d_thresh);
        for d in 2..=split {
            s1 += self.get_phi(x / d);
        }

        if max_d > d_thresh {
            let start = (d_thresh + 1).max(2);
            for d in start..=max_d {
                s1 += u128::from(self.phi_pref[(x / d) as usize]);
            }
        }

        let res = total - s1 - s2;
        self.memo.insert(x, res);
        res
    }

    fn compute_f(&mut self, n: u64) -> u64 {
        let mut ans = 0u128;
        let mut curr = n / 2;
        let m = u128::from(self.modulus);
        while curr > 0 {
            ans = (ans + self.get_phi(curr) - 1) % m;
            curr /= 2;
        }
        ans as u64
    }
}

pub fn solve(n: u64, modulus: u64, sieve_limit: usize) -> u64 {
    let mut solver = Solver::new(n, modulus, sieve_limit);
    solver.compute_f(n)
}

pub fn solve_default() -> String {
    timeit("PE0643", || {
        solve(100_000_000_000, 1_000_000_007, 5_000_000)
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(1031, solve(100, 1_000_000_007, 5_000_000));
        assert_eq!(321_418_433, solve(1_000_000, 1_000_000_007, 5_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("968274154", solve_default());
    }
}
