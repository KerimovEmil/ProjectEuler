use crate::util::{primes_upto, timeit};

fn generate_subsets(primes: &[usize], target_log: f64, mod_val: u128) -> Vec<(f64, u64)> {
    let mut subsets = Vec::with_capacity(1 << primes.len().min(20));
    subsets.push((0.0_f64, 1u64));

    for &p in primes {
        let lp = (p as f64).ln();
        let p_u128 = p as u128;
        let current_len = subsets.len();
        for i in 0..current_len {
            let (l_sum, l_prod) = subsets[i];
            if l_sum + lp <= target_log {
                let new_prod = ((u128::from(l_prod) * p_u128) % mod_val) as u64;
                subsets.push((l_sum + lp, new_prod));
            }
        }
    }

    subsets
}

pub fn solve(prime_max: usize, digits: u32) -> u64 {
    let primes = primes_upto(prime_max);
    let target_log = primes.iter().map(|&p| (p as f64).ln()).sum::<f64>() / 2.0;
    let mod_val = 10u128.pow(digits);
    let mid = primes.len() / 2;

    let mut left_subsets = generate_subsets(&primes[..mid], target_log, mod_val);
    left_subsets.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));

    let mut right_subsets = generate_subsets(&primes[mid..], target_log, mod_val);
    right_subsets.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));

    let mut best_log = 0.0_f64;
    let mut best_prod = 1u64;
    let mut l_idx = 0usize;
    let n_left = left_subsets.len();

    for &(r_sum, r_prod) in &right_subsets {
        while l_idx < n_left && r_sum + left_subsets[l_idx].0 <= target_log {
            l_idx += 1;
        }
        if l_idx > 0 {
            let total_l = r_sum + left_subsets[l_idx - 1].0;
            if total_l > best_log {
                best_log = total_l;
                best_prod =
                    ((u128::from(r_prod) * u128::from(left_subsets[l_idx - 1].1)) % mod_val) as u64;
            }
        }
    }

    best_prod
}

pub fn solve_default() -> String {
    timeit("PE0266", || solve(190, 16)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        assert_eq!(42, solve(12, 16));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1096883702440585", solve_default());
    }
}
