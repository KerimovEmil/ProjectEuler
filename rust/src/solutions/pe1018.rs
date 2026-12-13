use crate::util::mod_pow;
use std::collections::HashMap;

fn canonical_state(frontier: &[u8; 16], n: usize) -> [u8; 16] {
    let mut map = [0u8; 32];
    map[1] = 1;
    let mut next_id = 2u8;
    let mut res = [0u8; 16];
    for (slot, &f) in res.iter_mut().zip(frontier.iter()).take(n) {
        let x = f as usize;
        if x != 0 && map[x] == 0 {
            map[x] = next_id;
            next_id += 1;
        }
        *slot = map[x];
    }
    res
}

pub fn solve(n: usize, mod_val: u64) -> u64 {
    assert!(n <= 16);
    let m = n * n;
    let max_deg = m.div_ceil(2) + 1;

    // Precompute binomial coefficients (1 + z)^rem mod mod_val
    let mut binom_poly = vec![vec![0u64; max_deg]; m + 1];
    for rem in 0..=m {
        binom_poly[rem][0] = 1;
        let lim = rem.min(max_deg - 1);
        for k in 1..=lim {
            let prev = binom_poly[rem - 1][k - 1] + binom_poly[rem - 1][k];
            binom_poly[rem][k] = if prev >= mod_val {
                prev - mod_val
            } else {
                prev
            };
        }
    }

    let mut cur_states: Vec<[u8; 16]> = vec![[0u8; 16]];
    let mut dp: Vec<u64> = vec![0u64; max_deg];
    dp[0] = 1;
    let mut a = vec![0u64; max_deg];

    let mut cell_idx = 0usize;
    for r in 0..n {
        for c in 0..n {
            let rem_cells = m - 1 - cell_idx;
            cell_idx += 1;

            let mut next_map: HashMap<[u8; 16], usize> = HashMap::new();
            let mut next_states: Vec<[u8; 16]> = Vec::new();
            let mut next_dp: Vec<u64> = Vec::new();
            let mut win_sum = vec![0u64; max_deg];
            let mut has_win = false;

            for (sid, &frontier) in cur_states.iter().enumerate() {
                let row = &dp[sid * max_deg..(sid + 1) * max_deg];
                let old_val = frontier[c];

                // Option 0: cell (r, c) is empty (not in W)
                let mut new_f0 = frontier;
                new_f0[c] = 0;
                if old_val != 1 || new_f0[..n].contains(&1) {
                    let st0 = canonical_state(&new_f0, n);
                    let nid0 = match next_map.get(&st0) {
                        Some(&id) => id,
                        None => {
                            let id = next_states.len();
                            next_map.insert(st0, id);
                            next_states.push(st0);
                            next_dp.resize(next_dp.len() + max_deg, 0);
                            id
                        }
                    };
                    let dst = &mut next_dp[nid0 * max_deg..(nid0 + 1) * max_deg];
                    for (d, &r_val) in dst.iter_mut().zip(row) {
                        let v = *d + r_val;
                        *d = if v >= mod_val { v - mod_val } else { v };
                    }
                }

                // Option 1: cell (r, c) is White (in W)
                let mut nbrs = [0u8; 4];
                let mut nbr_cnt = 0usize;
                if c > 0 && frontier[c - 1] != 0 {
                    nbrs[nbr_cnt] = frontier[c - 1];
                    nbr_cnt += 1;
                }
                if r > 0 && old_val != 0 {
                    nbrs[nbr_cnt] = old_val;
                    nbr_cnt += 1;
                }
                if r > 0 && c + 1 < n && frontier[c + 1] != 0 {
                    nbrs[nbr_cnt] = frontier[c + 1];
                    nbr_cnt += 1;
                }
                if r == 0 {
                    nbrs[nbr_cnt] = 1;
                    nbr_cnt += 1;
                }

                let mut new_f1 = frontier;
                if nbr_cnt == 0 {
                    new_f1[c] = (n + 2) as u8;
                } else {
                    let target = *nbrs[..nbr_cnt].iter().min().unwrap();
                    new_f1[c] = target;
                    for (i, slot) in new_f1.iter_mut().enumerate().take(n) {
                        if i != c && nbrs[..nbr_cnt].contains(slot) {
                            *slot = target;
                        }
                    }
                }

                if r == n - 1 && new_f1[c] == 1 {
                    has_win = true;
                    for (w, &r_val) in win_sum.iter_mut().zip(row) {
                        let v = *w + r_val;
                        *w = if v >= mod_val { v - mod_val } else { v };
                    }
                } else {
                    let st1 = canonical_state(&new_f1, n);
                    let nid1 = match next_map.get(&st1) {
                        Some(&id) => id,
                        None => {
                            let id = next_states.len();
                            next_map.insert(st1, id);
                            next_states.push(st1);
                            next_dp.resize(next_dp.len() + max_deg, 0);
                            id
                        }
                    };
                    let dst = &mut next_dp[nid1 * max_deg..(nid1 + 1) * max_deg];
                    for (d, &r_val) in dst[1..].iter_mut().zip(row) {
                        let v = *d + r_val;
                        *d = if v >= mod_val { v - mod_val } else { v };
                    }
                }
            }

            if has_win {
                let binom_row = &binom_poly[rem_cells];
                for i in 1..max_deg {
                    let wi = win_sum[i - 1];
                    if wi == 0 {
                        continue;
                    }
                    let max_j = (max_deg - 1 - i).min(rem_cells);
                    for (j, &bj) in binom_row.iter().enumerate().take(max_j + 1) {
                        a[i + j] = (a[i + j] + wi * bj) % mod_val;
                    }
                }
            }

            cur_states = next_states;
            dp = next_dp;
        }
    }

    // Factorials and inverse factorials for game weights
    let mut fact = vec![1u64; m + 1];
    for i in 1..=m {
        fact[i] = fact[i - 1] * (i as u64) % mod_val;
    }

    let mut inv_fact = vec![1u64; m + 1];
    inv_fact[m] = mod_pow(fact[m], mod_val - 2, mod_val);
    for i in (0..m).rev() {
        inv_fact[i] = inv_fact[i + 1] * ((i + 1) as u64) % mod_val;
    }

    let mut k_coef = vec![0u64; m + 2];
    for s in 1..=m {
        let cw = if s - 1 <= m - s {
            fact[s - 1] * fact[m - s] % mod_val * inv_fact[m - 2 * s + 1] % mod_val
        } else {
            0
        };
        let cb = if s <= m - s {
            fact[s - 1] * fact[m - s] % mod_val * inv_fact[m - 2 * s] % mod_val
        } else {
            0
        };
        k_coef[s] = (cw + cb) % mod_val;
    }

    let mut w_weights = vec![0u64; m + 1];
    for (s, w) in w_weights.iter_mut().enumerate() {
        let pos = (s as u64) * k_coef[s] % mod_val;
        let neg = ((m - s) as u64) * k_coef[s + 1] % mod_val;
        *w = (pos + mod_val - neg) % mod_val;
    }

    let mut total_h = 0u64;
    for (s, &a_s) in a.iter().enumerate() {
        total_h = (total_h + a_s * w_weights[s]) % mod_val;
    }

    total_h
}

pub fn solve_default() -> String {
    solve(11, 1_000_000_007).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        let m = 1_000_000_007;
        assert_eq!(24, solve(2, m));
        assert_eq!(257760, solve(3, m));
        assert_eq!(10_663_950_528_000u64 % m, solve(4, m));
        assert_eq!(
            (5_834_112_837_767_702_970_854_400u128 % u128::from(m)) as u64,
            solve(5, m)
        );
        let m128 = u128::from(m);
        let h6_mod = ((108_665_251_059_877_521_027u128 % m128) * (10u128.pow(21) % m128)
            + 15_661_242_967_432_396_800u128 % m128)
            % m128;
        assert_eq!(h6_mod as u64, solve(6, m));
    }

    #[test]
    fn test_solution() {
        assert_eq!("838306569", solve_default());
    }
}
