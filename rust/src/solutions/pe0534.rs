use std::collections::HashMap;

use crate::util::timeit;

fn build_states(
    len: usize,
    d: usize,
    cur: u64,
    mask_all: u32,
    attack: &[Vec<u32>],
    states: &mut Vec<u64>,
) {
    if len == d {
        states.push(cur);
        return;
    }
    let mut forb = 0u32;
    let mut tmp = cur;
    for row in attack.iter().take(len + 1).skip(1) {
        let prev_c = (tmp & 0xF) as usize;
        forb |= row[prev_c];
        tmp >>= 4;
    }
    let mut avail = mask_all & !forb;
    while avail != 0 {
        let c = avail.trailing_zeros() as usize;
        avail &= avail - 1;
        build_states(
            len + 1,
            d,
            (cur << 4) | (c as u64),
            mask_all,
            attack,
            states,
        );
    }
}

/// Compute Q(n, w) where d = n - 1 - w using precomputed state graph DP with prefix slices.
fn solve_dp_graph(n: usize, d: usize) -> u64 {
    if d == 0 {
        return (n as u64).pow(n as u32);
    }
    if d == 1 {
        let mut dp = vec![1u64; n];
        for _ in 0..(n - 1) {
            let mut new_dp = vec![0u64; n];
            for (c_prev, &val) in dp.iter().enumerate() {
                if val == 0 {
                    continue;
                }
                for (c, slot) in new_dp.iter_mut().enumerate() {
                    if c != c_prev && c.abs_diff(c_prev) != 1 {
                        *slot += val;
                    }
                }
            }
            dp = new_dp;
        }
        return dp.into_iter().sum();
    }

    let mut attack = vec![vec![0u32; n]; d + 1];
    for (k, row) in attack.iter_mut().enumerate().skip(1) {
        for (c, cell) in row.iter_mut().enumerate() {
            let mut mask = 1u32 << c;
            if c + k < n {
                mask |= 1u32 << (c + k);
            }
            if c >= k {
                mask |= 1u32 << (c - k);
            }
            *cell = mask;
        }
    }

    let mask_all = (1u32 << n) - 1;
    let mut states = Vec::new();
    build_states(0, d, 0, mask_all, &attack, &mut states);
    let num_states = states.len();

    // Prefix slices: map each (d - 1)-prefix to (start_idx, end_idx)
    let mut prefix_slices: HashMap<u64, (usize, usize)> = HashMap::new();
    let mut curr_prefix: Option<u64> = None;
    let mut start_idx = 0usize;
    for (idx, &st) in states.iter().enumerate() {
        let pref = st >> 4;
        if curr_prefix != Some(pref) {
            if let Some(prev) = curr_prefix {
                prefix_slices.insert(prev, (start_idx, idx));
            }
            curr_prefix = Some(pref);
            start_idx = idx;
        }
    }
    if let Some(prev) = curr_prefix {
        prefix_slices.insert(prev, (start_idx, num_states));
    }

    let last_cols: Vec<u8> = states.iter().map(|&st| (st & 0xF) as u8).collect();
    let top_shift = 4 * (d - 1);
    let tail_mask = (1u64 << top_shift) - 1;

    // For each state u, store (slice_start, slice_end, forb_d_mask)
    let trans: Vec<(usize, usize, u32)> = states
        .iter()
        .map(|&st| {
            let c0 = (st >> top_shift) as usize;
            let tail = st & tail_mask;
            let forb_d = attack[d][c0];
            if let Some(&(s_idx, e_idx)) = prefix_slices.get(&tail) {
                (s_idx, e_idx, forb_d)
            } else {
                (0, 0, forb_d)
            }
        })
        .collect();

    let run_dp = |mut counts: Vec<u64>| -> u64 {
        let mut new_counts = vec![0u64; num_states];
        for _ in d..n {
            new_counts.fill(0);
            for (u, &cnt) in counts.iter().enumerate() {
                if cnt != 0 {
                    let (s_idx, e_idx, forb_d) = trans[u];
                    for v in s_idx..e_idx {
                        if ((1u32 << last_cols[v]) & forb_d) == 0 {
                            new_counts[v] += cnt;
                        }
                    }
                }
            }
            std::mem::swap(&mut counts, &mut new_counts);
        }
        counts.into_iter().sum()
    };

    let half = n / 2;
    let mut counts = vec![0u64; num_states];
    for (i, &st) in states.iter().enumerate() {
        if ((st >> top_shift) as usize) < half {
            counts[i] = 1;
        }
    }
    let mut total = run_dp(counts) * 2;

    if !n.is_multiple_of(2) {
        let mut mid_counts = vec![0u64; num_states];
        for (i, &st) in states.iter().enumerate() {
            if ((st >> top_shift) as usize) == half {
                mid_counts[i] = 1;
            }
        }
        total += run_dp(mid_counts);
    }

    total
}

fn dfs_full(r: usize, n: usize, mask_all: u32, cols: u32, d1: u32, d2: u32, count: &mut u64) {
    if r == n {
        *count += 1;
        return;
    }
    let mut avail = mask_all & !(cols | d1 | d2);
    while avail != 0 {
        let bit = avail.isolate_lowest_one();
        avail &= avail - 1;
        dfs_full(
            r + 1,
            n,
            mask_all,
            cols | bit,
            ((d1 | bit) << 1) & mask_all,
            (d2 | bit) >> 1,
            count,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn dfs_window(
    r: usize,
    n: usize,
    d: usize,
    shift: u32,
    mask_all: u32,
    cols: u32,
    d1: u32,
    d2: u32,
    bit_hist: &mut [u32],
    count: &mut u64,
) {
    if r == n {
        *count += 1;
        return;
    }
    let mut avail = mask_all & !(cols | d1 | d2);
    if r < d {
        while avail != 0 {
            let bit = avail.isolate_lowest_one();
            avail &= avail - 1;
            bit_hist[r] = bit;
            dfs_window(
                r + 1,
                n,
                d,
                shift,
                mask_all,
                cols | bit,
                ((d1 | bit) << 1) & mask_all,
                (d2 | bit) >> 1,
                bit_hist,
                count,
            );
        }
    } else {
        while avail != 0 {
            let bit = avail.isolate_lowest_one();
            avail &= avail - 1;
            bit_hist[r] = bit;

            let old_bit = bit_hist[r - d];
            let nxt_cols = (cols | bit) ^ old_bit;
            let nxt_d1 = (((d1 | bit) << 1) & mask_all) ^ ((old_bit << shift) & mask_all);
            let nxt_d2 = ((d2 | bit) >> 1) ^ (old_bit >> shift);

            dfs_window(
                r + 1,
                n,
                d,
                shift,
                mask_all,
                nxt_cols,
                nxt_d1,
                nxt_d2,
                bit_hist,
                count,
            );
        }
    }
}

/// Compute Q(n, w) where d = n - 1 - w using fast bitmask DFS with sliding-window expirations.
fn compute_q_dfs_fast(n: usize, d: usize) -> u64 {
    let mask_all = (1u32 << n) - 1;
    let shift = (d + 1) as u32;
    let mut count = 0u64;

    if d >= n - 1 {
        for c0 in 0..(n / 2) {
            let bit0 = 1u32 << c0;
            dfs_full(
                1,
                n,
                mask_all,
                bit0,
                (bit0 << 1) & mask_all,
                bit0 >> 1,
                &mut count,
            );
        }
        let mut total = count * 2;
        if !n.is_multiple_of(2) {
            let bit0 = 1u32 << (n / 2);
            count = 0;
            dfs_full(
                1,
                n,
                mask_all,
                bit0,
                (bit0 << 1) & mask_all,
                bit0 >> 1,
                &mut count,
            );
            total += count;
        }
        return total;
    }

    let mut bit_hist = vec![0u32; n];
    for c0 in 0..(n / 2) {
        let bit0 = 1u32 << c0;
        bit_hist[0] = bit0;
        dfs_window(
            1,
            n,
            d,
            shift,
            mask_all,
            bit0,
            (bit0 << 1) & mask_all,
            bit0 >> 1,
            &mut bit_hist,
            &mut count,
        );
    }
    let mut total = count * 2;
    if !n.is_multiple_of(2) {
        let bit0 = 1u32 << (n / 2);
        bit_hist[0] = bit0;
        count = 0;
        dfs_window(
            1,
            n,
            d,
            shift,
            mask_all,
            bit0,
            (bit0 << 1) & mask_all,
            bit0 >> 1,
            &mut bit_hist,
            &mut count,
        );
        total += count;
    }
    total
}

pub fn q(n: usize, w: usize) -> u64 {
    let d = n - 1 - w;
    if d <= 9 {
        solve_dp_graph(n, d)
    } else {
        compute_q_dfs_fast(n, d)
    }
}

pub fn solve(n: usize) -> u64 {
    timeit("pe0534", || (0..n).map(|w| q(n, w)).sum())
}

pub fn solve_default() -> String {
    solve(14).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_q() {
        assert_eq!(2, q(4, 0));
        assert_eq!(16, q(4, 2));
        assert_eq!(256, q(4, 3));
    }

    #[test]
    fn test_sample_s() {
        assert_eq!(276, solve(4));
        assert_eq!(3347, solve(5));
    }

    #[test]
    fn test_solution() {
        assert_eq!("11726115562784664", solve_default());
    }
}
