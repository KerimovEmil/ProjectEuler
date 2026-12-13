use crate::util::{mobius_sieve, timeit};

/// Computes G(limit) in O(limit^(2/3)) using the 3D Dirichlet hyperbola method.
fn innertriple(limit: u64) -> u64 {
    if limit < 6 {
        return 0;
    }

    let mut cbrt = (limit as f64).cbrt() as u64;
    while (cbrt + 1).saturating_pow(3) <= limit {
        cbrt += 1;
    }
    while cbrt.saturating_pow(3) > limit {
        cbrt -= 1;
    }

    let mut total = 0u64;
    for w in 1..=cbrt {
        let limit_w = limit / w;

        // Loop 1: sum floor(limit_w / v) for v in [w + 1, 2w - 1]
        if w > 1 {
            for v in (w + 1)..(2 * w) {
                total += limit_w / v;
            }
        }

        // Loop 2: k in [cbrt + 1, rt]
        let rt = limit_w.isqrt();
        let k_split = (limit_w / 2).isqrt();

        // Range A: k in [cbrt + 1, min(rt, k_split)] where mini2 = 2k - 1
        let k_a_start = cbrt + 1;
        let k_a_end = rt.min(k_split);
        if k_a_start <= k_a_end {
            let n_k = k_a_end - k_a_start + 1;
            total += (k_a_start + k_a_end - 2) * n_k / 2;
        }

        // Range B: k in [max(cbrt + 1, k_split + 1), rt] where mini2 = limit_w / k
        let k_b_start = (cbrt + 1).max(k_split + 1);
        let k_b_end = rt;
        if k_b_start <= k_b_end {
            for k in k_b_start..=k_b_end {
                let mini2 = limit_w / k;
                if mini2 >= k {
                    total += mini2 - k;
                }
            }
        }
    }

    total
}

pub fn solve(limit: u64) -> i64 {
    if limit < 6 {
        return 0;
    }

    let d_max = (limit / 6).isqrt() as usize;
    if d_max == 0 {
        return 0;
    }

    let mu = mobius_sieve(d_max);
    let k_thresh = 500usize;

    if d_max <= k_thresh {
        let mut ans = 0i64;
        for (d, &mu_d) in mu.iter().enumerate().take(d_max + 1).skip(1) {
            if mu_d != 0 {
                let d64 = d as u64;
                ans += i64::from(mu_d) * innertriple(limit / (d64 * d64)) as i64;
            }
        }
        return ans;
    }

    let mut m_prefix = Vec::with_capacity(d_max + 1);
    let mut acc = 0i64;
    for &m in &mu {
        acc += i64::from(m);
        m_prefix.push(acc);
    }

    let d_cutoff = (limit / (k_thresh as u64 + 1)).isqrt() as usize;
    let mut ans = 0i64;

    for (d, &mu_d) in mu.iter().enumerate().take(d_cutoff + 1).skip(1) {
        if mu_d != 0 {
            let d64 = d as u64;
            ans += i64::from(mu_d) * innertriple(limit / (d64 * d64)) as i64;
        }
    }

    for v in 6..=(k_thresh as u64) {
        let val_g = innertriple(v) as i64;
        if val_g == 0 {
            continue;
        }
        let d_hi = (limit / v).isqrt() as usize;
        let d_lo = (limit / (v + 1)).isqrt() as usize;
        let sum_mu = m_prefix[d_hi] - m_prefix[d_lo];
        ans += val_g * sum_mu;
    }

    ans
}

pub fn solve_default() -> String {
    timeit("PE0454", || solve(1_000_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples() {
        assert_eq!(4, solve(15));
        assert_eq!(1069, solve(1_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("5435004633092", solve_default());
    }
}
