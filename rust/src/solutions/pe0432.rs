use std::collections::HashMap;

use crate::util::{primes_upto, timeit};

fn fast_phi_prefix_sieve(limit: usize) -> Vec<u64> {
    let mut phi: Vec<u64> = (0..=limit as u64).collect();
    for p in primes_upto(limit) {
        let p64 = p as u64;
        for j in (p..=limit).step_by(p) {
            phi[j] -= phi[j] / p64;
        }
    }
    let mut acc = 0u64;
    for val in &mut phi {
        acc += *val;
        *val = acc;
    }
    phi
}

struct Solver432 {
    ls_p: Vec<u64>,
    modulus: u64,
    sieve_limit: usize,
    phi_pref: Vec<u64>,
    memo_phi: HashMap<u64, u128>,
    memo_s: HashMap<(usize, u64), u64>,
}

impl Solver432 {
    fn new(ls_p: Vec<u64>, modulus: u64, sieve_limit: usize) -> Self {
        Self {
            ls_p,
            modulus,
            sieve_limit,
            phi_pref: fast_phi_prefix_sieve(sieve_limit),
            memo_phi: HashMap::new(),
            memo_s: HashMap::new(),
        }
    }

    fn get_phi(&mut self, x: u64) -> u128 {
        let limit = self.sieve_limit as u64;
        if x <= limit {
            return u128::from(self.phi_pref[x as usize]);
        }
        if let Some(&res) = self.memo_phi.get(&x) {
            return res;
        }

        let x128 = u128::from(x);
        let total = x128 * (x128 + 1) / 2;
        let sx = x.isqrt();
        let max_d = x / (sx + 1);

        let mut s2 = 0u128;
        for q in 1..=sx {
            let count = x / q - x / (q + 1);
            s2 += u128::from(count) * u128::from(self.phi_pref[q as usize]);
        }

        let d_thresh = x / limit;
        let mut s1 = 0u128;
        let rec_end = max_d.min(d_thresh);
        for d in 2..=rec_end {
            s1 += self.get_phi(x / d);
        }

        if max_d > d_thresh {
            let direct_start = (d_thresh + 1).max(2);
            for d in direct_start..=max_d {
                s1 += u128::from(self.phi_pref[(x / d) as usize]);
            }
        }

        let res = total - s1 - s2;
        self.memo_phi.insert(x, res);
        res
    }

    fn s_rec(&mut self, p_idx: usize, x: u64) -> u64 {
        if p_idx == self.ls_p.len() {
            return (self.get_phi(x) % u128::from(self.modulus)) as u64;
        }
        if x == 0 {
            return 0;
        }
        if let Some(&res) = self.memo_s.get(&(p_idx, x)) {
            return res;
        }

        let p = self.ls_p[p_idx];
        let t1 = self.s_rec(p_idx + 1, x);
        let t2 = self.s_rec(p_idx, x / p);
        let res = ((p - 1) * t1 + t2) % self.modulus;
        self.memo_s.insert((p_idx, x), res);
        res
    }

    fn solve(&mut self, m: u64) -> u64 {
        self.memo_phi.clear();
        self.memo_s.clear();
        self.s_rec(0, m)
    }
}

pub fn solve(m: u64) -> u64 {
    let mut solver = Solver432::new(vec![2, 3, 5, 7, 11, 13, 17], 1_000_000_000, 5_000_000);
    solver.solve(m)
}

pub fn solve_default() -> String {
    timeit("PE0432", || solve(100_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() {
        let mut solver = Solver432::new(vec![2, 3, 5, 7, 11, 13, 17], 1_000_000_000, 100_000);
        assert_eq!(570531840, solver.solve(10_000));
        assert_eq!(821125120, solver.solve(1_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("754862080", solve_default());
    }
}
