//! Project Euler Problem 512: Sums of totients of powers.

use std::collections::HashMap;

use crate::util::timeit;

struct TotientSummer {
    sieve_limit: usize,
    phi_pref: Vec<u64>,
    memo: HashMap<u64, u64>,
}

impl TotientSummer {
    fn new(sieve_limit: usize) -> Self {
        let mut phi: Vec<u64> = (0..=sieve_limit as u64).collect();
        for i in 2..=sieve_limit {
            if phi[i] == i as u64 {
                let p = i as u64;
                for m in (i..=sieve_limit).step_by(i) {
                    phi[m] -= phi[m] / p;
                }
            }
        }
        let mut sum = 0u64;
        for v in &mut phi {
            sum += *v;
            *v = sum;
        }
        Self {
            sieve_limit,
            phi_pref: phi,
            memo: HashMap::new(),
        }
    }

    fn get_phi(&mut self, x: u64) -> u64 {
        if x <= self.sieve_limit as u64 {
            return self.phi_pref[x as usize];
        }
        if let Some(&cached) = self.memo.get(&x) {
            return cached;
        }

        let total = x * (x + 1) / 2;
        let sx = x.isqrt();
        let max_d = x / (sx + 1);

        let mut s2 = 0u64;
        for q in 1..=sx {
            let count = x / q - x / (q + 1);
            s2 += count * self.phi_pref[q as usize];
        }

        let d_thresh = x / self.sieve_limit as u64;
        let mut s1 = 0u64;
        let rec_end = max_d.min(d_thresh);
        for d in 2..=rec_end {
            s1 += self.get_phi(x / d);
        }
        if max_d > d_thresh {
            let start = (d_thresh + 1).max(2);
            for d in start..=max_d {
                s1 += self.phi_pref[(x / d) as usize];
            }
        }

        let res = total - s1 - s2;
        self.memo.insert(x, res);
        res
    }

    fn compute_g(&mut self, n: u64) -> u64 {
        let mut ans = 0i64;
        let mut curr = n;
        while curr > 0 {
            let p1 = self.get_phi(curr) as i64;
            let p2 = self.get_phi(curr / 2) as i64;
            ans += p1 - 2 * p2;
            curr /= 2;
        }
        ans as u64
    }
}

pub fn solve(n: u64, sieve_limit: usize) -> u64 {
    timeit("PE0512", || {
        let limit = (n as usize).min(sieve_limit);
        let mut summer = TotientSummer::new(limit);
        summer.compute_g(n)
    })
}

pub fn solve_default() -> String {
    solve(500_000_000, 3_500_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(2007, solve(100, 100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("50660591862310323", solve_default());
    }
}
