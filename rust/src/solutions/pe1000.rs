const MOD: u64 = 1_000_000_007;

pub fn compute_i(n: u64) -> u64 {
    let mut total = 0u64;
    let mut k = 0u32;
    while (1u64 << k) <= n {
        let full_cycles = (n + 1) >> (k + 1);
        let rem = (n + 1) & ((1u64 << (k + 1)) - 1);
        let s_k = full_cycles * (1u64 << k) + rem.saturating_sub(1u64 << k);
        let half = s_k / 2;
        total += (1u64 << k) * half * (s_k - half);
        k += 1;
    }
    total
}

pub fn compute_x(n: usize) -> u64 {
    let sq: Vec<u64> = (0..=n).map(|i| (i as u64) * (i as u64)).collect();
    let mut edges = Vec::with_capacity(n * (n - 1) / 2);
    for u in 1..=n {
        for v in (u + 1)..=n {
            let w = sq[u] ^ sq[v];
            edges.push((w << 20) | ((u as u64) << 10) | (v as u64));
        }
    }
    edges.sort_unstable();

    let mut dp = vec![0u64; n + 1];
    for e in edges {
        let w = e >> 20;
        let u = ((e >> 10) & 0x3FF) as usize;
        let v = (e & 0x3FF) as usize;
        let du = dp[u];
        let dv = dp[v];
        if dv + w > du {
            dp[u] = dv + w;
        }
        if du + w > dv {
            dp[v] = du + w;
        }
    }
    dp.into_iter().max().unwrap_or(0)
}

pub fn compute_c(n: usize) -> u64 {
    let mut total = 0u64;
    let mut k = 0u32;
    while (1usize << k) < n {
        let max_u = n >> (k + 1);
        let rem = n & ((1usize << (k + 1)) - 1);
        let mut w = vec![1u64 << k; max_u];
        w.push(rem.saturating_sub(1usize << k) as u64);
        let m = w.len();
        for (ua, &wa) in w.iter().enumerate() {
            if wa == 0 {
                continue;
            }
            for (ub, &wb) in w.iter().enumerate() {
                if wb == 0 {
                    continue;
                }
                let uc = ua ^ ub;
                if uc < m {
                    total += wa * wb * w[uc];
                }
            }
        }
        k += 1;
    }
    total
}

pub fn compute_m(target_k: usize) -> u64 {
    let mut m = vec![
        compute_i(1000) % MOD,
        compute_x(1000) % MOD,
        compute_c(1000) % MOD,
    ];
    for k in 3..=target_k {
        let val = m[k - 1] * m[k - 2] % MOD * m[k - 3] % MOD;
        m.push(val);
    }
    m[target_k]
}

pub fn solve_default() -> String {
    compute_m(1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(50, compute_i(10));
        assert_eq!(71, compute_x(4));
        assert_eq!(702, compute_x(10));
        assert_eq!(123, compute_c(10));
        assert_eq!(457587170, compute_m(4));
    }

    #[test]
    fn test_solution() {
        assert_eq!("891213201", solve_default());
    }
}
