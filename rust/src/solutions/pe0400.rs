use crate::util::timeit;

const MOD: u64 = 1_000_000_000_000_000_000;
const INITIAL_BUF_LEN: usize = 160_000;

pub fn compute_f(target_k: usize) -> u64 {
    let mut g_vals = vec![0usize; target_k + 1];
    if target_k >= 2 {
        g_vals[2] = 1;
    }
    for k in 3..=target_k {
        g_vals[k] = (g_vals[k - 1] + 1) ^ (g_vals[k - 2] + 1);
    }

    let mut keys_prev2: Vec<usize> = Vec::new();
    let mut vals_prev2: Vec<u64> = Vec::new();

    let mut keys_prev1: Vec<usize> = vec![0];
    let mut vals_prev1: Vec<u64> = vec![1];

    let mut buf = vec![0u64; INITIAL_BUF_LEN];
    let mut touched: Vec<usize> = Vec::with_capacity(INITIAL_BUF_LEN);

    for k in 3..=target_k {
        let r_val = g_vals[k - 2] + 1;
        let l_val = g_vals[k - 1] + 1;

        for (&key, &val) in keys_prev1.iter().zip(vals_prev1.iter()) {
            let idx = (key + 1) ^ r_val;
            if idx >= buf.len() {
                buf.resize(idx + 1, 0);
            }
            if buf[idx] == 0 {
                touched.push(idx);
            }
            buf[idx] += val;
        }

        if r_val >= buf.len() {
            buf.resize(r_val + 1, 0);
        }
        if buf[r_val] == 0 {
            touched.push(r_val);
        }
        buf[r_val] += 1;

        if l_val >= buf.len() {
            buf.resize(l_val + 1, 0);
        }
        if buf[l_val] == 0 {
            touched.push(l_val);
        }
        buf[l_val] += 1;

        for (&key, &val) in keys_prev2.iter().zip(vals_prev2.iter()) {
            let idx = (key + 1) ^ l_val;
            if idx >= buf.len() {
                buf.resize(idx + 1, 0);
            }
            if buf[idx] == 0 {
                touched.push(idx);
            }
            buf[idx] += val;
        }

        let mut next_keys = Vec::with_capacity(touched.len());
        let mut next_vals = Vec::with_capacity(touched.len());
        for &idx in &touched {
            let v = buf[idx] % MOD;
            buf[idx] = 0;
            if v != 0 {
                next_keys.push(idx);
                next_vals.push(v);
            }
        }
        touched.clear();

        keys_prev2 = keys_prev1;
        vals_prev2 = vals_prev1;
        keys_prev1 = next_keys;
        vals_prev1 = next_vals;
    }

    for (&key, &val) in keys_prev1.iter().zip(vals_prev1.iter()) {
        if key == 0 {
            return val;
        }
    }
    0
}

pub fn solve_default() -> String {
    timeit("PE0400", || compute_f(10_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(1, compute_f(5));
        assert_eq!(17, compute_f(10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("438505383468410633", solve_default());
    }
}
