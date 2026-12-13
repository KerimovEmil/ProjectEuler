use crate::util::{mod_pow, timeit};

const MOD: u64 = 1_000_000_009;

pub fn solve(limit: usize) -> u64 {
    if limit < 2 {
        return 0;
    }
    if limit == 2 {
        return 8;
    }

    let mut is_comp = vec![0u8; (limit >> 4) + 2];
    let mut i = 3usize;
    while i * i <= limit {
        if (is_comp[i >> 4] & (1 << ((i >> 1) & 7))) == 0 {
            let mut j = i * i;
            while j <= limit {
                is_comp[j >> 4] |= 1 << ((j >> 1) & 7);
                j += 2 * i;
            }
        }
        i += 2;
    }

    let mut odd_p_indices = vec![0u32; (limit >> 1) + 1];
    let mut num_odd_primes = 0u32;
    let mut p = 3usize;
    while p <= limit {
        if (is_comp[p >> 4] & (1 << ((p >> 1) & 7))) == 0 {
            num_odd_primes += 1;
            odd_p_indices[p >> 1] = num_odd_primes;
        }
        p += 2;
    }
    drop(is_comp);

    let count = num_odd_primes as usize;
    let mut fact_p = vec![0u32; count + 1];
    let mut fact_2p = vec![0u32; count + 1];
    let mut fact_3p = vec![0u32; count + 1];

    let mut f = 1u64;
    let max_i = 3 * limit;
    for k in 1..=max_i {
        f = (f * (k as u64)) % MOD;
        if k <= limit && (k & 1) == 1 {
            let idx = odd_p_indices[k >> 1] as usize;
            if idx != 0 {
                fact_p[idx] = f as u32;
            }
        }
        if k.is_multiple_of(2) {
            let h = k / 2;
            if h <= limit && (h & 1) == 1 {
                let idx = odd_p_indices[h >> 1] as usize;
                if idx != 0 {
                    fact_2p[idx] = f as u32;
                }
            }
        }
        if k.is_multiple_of(3) {
            let t = k / 3;
            if t <= limit && (t & 1) == 1 {
                let idx = odd_p_indices[t >> 1] as usize;
                if idx != 0 {
                    fact_3p[idx] = f as u32;
                }
            }
        }
    }

    let mut total_sum = 8u64;
    let mut p = 3usize;
    while p <= limit {
        let idx = odd_p_indices[p >> 1] as usize;
        if idx != 0 {
            let fp = u64::from(fact_p[idx]);
            let f2p = u64::from(fact_2p[idx]);
            let f3p = u64::from(fact_3p[idx]);
            let p_mod = (p as u64) % MOD;

            // Compute inv(fp), inv(f2p), inv(p) with a single modular exponentiation.
            let ab = (fp * f2p) % MOD;
            let abc = (ab * p_mod) % MOD;
            let inv_abc = mod_pow(abc, MOD - 2, MOD);
            let inv_p = (inv_abc * ab) % MOD;
            let inv_ab = (inv_abc * p_mod) % MOD;
            let inv_f2p = (inv_ab * fp) % MOD;
            let inv_fp = (inv_ab * f2p) % MOD;

            let inv_fp2 = (inv_fp * inv_fp) % MOD;
            let c2p = (f2p * inv_fp2) % MOD;
            let c3p = (((f3p * inv_fp) % MOD) * inv_f2p) % MOD;

            let sum_c = (c2p + c3p + MOD - 5) % MOD;
            let term = ((sum_c * inv_p) % MOD + 5) % MOD;
            total_sum = (total_sum + term) % MOD;
        }
        p += 2;
    }

    total_sum
}

pub fn solve_default() -> String {
    timeit("PE0635", || solve(100_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        // S_2(100) + S_3(100) mod (10^9 + 9) = (100433628 + 855618282) mod 1000000009
        assert_eq!(956_051_910, solve(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("689294705", solve_default());
    }
}
