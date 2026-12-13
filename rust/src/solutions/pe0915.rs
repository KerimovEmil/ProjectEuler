use std::collections::HashMap;

const MOD: u64 = 123_456_789;

fn isqrt(n: u64) -> u64 {
    let mut r = (n as f64).sqrt() as u64;
    while u128::from(r + 1) * u128::from(r + 1) <= u128::from(n) {
        r += 1;
    }
    while u128::from(r) * u128::from(r) > u128::from(n) {
        r -= 1;
    }
    r
}

struct Solver915 {
    mu1: usize,
    lam1: usize,
    seq1: Vec<u64>,
    mu2: usize,
    lam2: usize,
    seq2: Vec<u64>,
    p_small: [u64; 5],
    cycle_p: Vec<u64>,
    cycle_sum: u64,
    sieve_limit: usize,
    phi_prefix: Vec<u64>,
    memo_phi: HashMap<u64, u64>,
}

impl Solver915 {
    fn new(sieve_limit: usize) -> Self {
        let (mu1, lam1, seq1) = Self::find_cycle(MOD);
        let (mu2, lam2, seq2) = Self::find_cycle(lam1 as u64);

        let mut solver = Self {
            mu1,
            lam1,
            seq1,
            mu2,
            lam2,
            seq2,
            p_small: [0; 5],
            cycle_p: vec![0; lam2 + 1],
            cycle_sum: 0,
            sieve_limit,
            phi_prefix: Vec::new(),
            memo_phi: HashMap::new(),
        };

        let s_exact = [0usize, 1, 2, 3, 10, 731];
        for g in 1..5 {
            let val = solver.s_mod1(s_exact[g]);
            solver.p_small[g] = (solver.p_small[g - 1] + val) % MOD;
        }

        for i in 0..lam2 {
            let val = solver.eval_a_ge5(5 + i);
            solver.cycle_p[i + 1] = (solver.cycle_p[i] + val) % MOD;
        }
        solver.cycle_sum = solver.cycle_p[lam2];

        let mut phi: Vec<u64> = (0..=sieve_limit as u64).collect();
        for i in 2..=sieve_limit {
            if phi[i] == i as u64 {
                let mut j = i;
                while j <= sieve_limit {
                    phi[j] -= phi[j] / i as u64;
                    j += i;
                }
            }
        }
        let mut phi_prefix = vec![0u64; sieve_limit + 1];
        let mut acc = 0u64;
        for (&p, pref) in phi.iter().zip(phi_prefix.iter_mut()) {
            acc = (acc + p) % MOD;
            *pref = acc;
        }
        solver.phi_prefix = phi_prefix;
        solver
    }

    fn find_cycle(modulus: u64) -> (usize, usize, Vec<u64>) {
        let mut seen: HashMap<u64, usize> = HashMap::new();
        let mut x = 1u64;
        let mut n = 1usize;
        let mut seq = vec![0u64];
        let m = u128::from(modulus);
        while !seen.contains_key(&x) {
            seen.insert(x, n);
            seq.push(x);
            let d = (u128::from(x) + m - 1) % m;
            x = ((d * d % m * d % m) + 2) as u64 % modulus;
            n += 1;
        }
        let mu = seen[&x];
        let lam = n - mu;
        (mu, lam, seq)
    }

    fn s_mod1(&self, n: usize) -> u64 {
        if n < self.mu1 {
            self.seq1[n]
        } else {
            self.seq1[self.mu1 + (n - self.mu1) % self.lam1]
        }
    }

    fn eval_a_ge5(&self, g: usize) -> u64 {
        let rem = if g < self.mu2 {
            self.seq2[g]
        } else {
            self.seq2[self.mu2 + (g - self.mu2) % self.lam2]
        };
        let offset = (rem as i64 - self.mu1 as i64).rem_euclid(self.lam1 as i64) as usize;
        self.seq1[self.mu1 + offset]
    }

    fn sum_a(&self, x: u64) -> u64 {
        if x <= 4 {
            return self.p_small[x as usize];
        }
        let lam2 = self.lam2 as u64;
        let q = (x - 4) / lam2;
        let r = ((x - 4) % lam2) as usize;
        (self.p_small[4] + (q % MOD) * self.cycle_sum % MOD + self.cycle_p[r]) % MOD
    }

    fn get_phi_sum(&mut self, m: u64) -> u64 {
        if m <= self.sieve_limit as u64 {
            return self.phi_prefix[m as usize];
        }
        if let Some(&v) = self.memo_phi.get(&m) {
            return v;
        }

        let mod_i = i128::from(MOD);
        let m_i = i128::from(m);
        let mut res = (m_i * (m_i + 1) / 2) % mod_i;
        let s = isqrt(m);
        for d in 2..=s {
            let q = m / d;
            let sub = if q <= self.sieve_limit as u64 {
                self.phi_prefix[q as usize]
            } else {
                self.get_phi_sum(q)
            };
            res -= i128::from(sub);
        }
        let max_q = m / (s + 1);
        for q in 1..=max_q {
            let cnt = i128::from(m / q - m / (q + 1));
            res -= cnt * i128::from(self.phi_prefix[q as usize]);
        }

        let ans = res.rem_euclid(mod_i) as u64;
        self.memo_phi.insert(m, ans);
        ans
    }

    fn compute_t(&mut self, n: u64) -> u64 {
        let mut total = 0u64;
        let mut l = 1u64;
        while l <= n {
            let q = n / l;
            let r = n / q;
            let coprime_pairs = (2 * self.get_phi_sum(q) + MOD - 1) % MOD;
            let sum_a_interval = (self.sum_a(r) + MOD - self.sum_a(l - 1)) % MOD;
            total = (total + sum_a_interval * coprime_pairs) % MOD;
            l = r + 1;
        }
        total
    }
}

pub fn solve(n: u64) -> u64 {
    let mut solver = Solver915::new(250_000);
    solver.compute_t(n)
}

pub fn solve_default() -> String {
    solve(100_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        let mut solver = Solver915::new(250_000);
        assert_eq!(12, solver.compute_t(3));
        assert_eq!(24881925, solver.compute_t(4));
        assert_eq!(14416749, solver.compute_t(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("55601924", solve_default());
    }
}
