use crate::util::{combin, mod_pow, timeit};

const DEFAULT_T: u64 = 100_000_000_000_031;
const DEFAULT_R: u64 = 62;
const DEFAULT_MOD: u64 = 1_000_062_031;

fn compute_h_mod(t: u64, r: u64, modulus: u64) -> u64 {
    let m = u128::from(modulus);
    let mut ans = 1u128;
    let mut c_p = 1u64; // c_0 = 1; updated via c_p = (5 * c_p + 3) % modulus on each 1-bit

    for k in (0..=r).rev() {
        let val = combin(r, k);
        let bit_len = u64::from(128 - val.leading_zeros());
        assert!(bit_len <= t || k == r, "binomial blocks overlap");

        if k < r {
            let pad = t - bit_len;
            if pad > 0 {
                ans = (ans * u128::from(mod_pow(c_p, pad, modulus))) % m;
            }
        }

        for bit_idx in (0..bit_len).rev() {
            if (val >> bit_idx) & 1 == 1 {
                c_p = ((5 * u128::from(c_p) + 3) % m) as u64;
            } else {
                ans = (ans * u128::from(c_p)) % m;
            }
        }
    }

    ans as u64
}

pub fn solve(t: u64, r: u64, modulus: u64) -> u64 {
    timeit("PE0811", || compute_h_mod(t, r, modulus))
}

pub fn solve_default() -> String {
    solve(DEFAULT_T, DEFAULT_R, DEFAULT_MOD).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(636_056, compute_h_mod(3, 2, DEFAULT_MOD));
        assert_eq!(
            497_254_221_583_204_352 % DEFAULT_MOD,
            compute_h_mod(4, 3, DEFAULT_MOD)
        );
    }

    #[test]
    fn test_solution() {
        assert_eq!("327287526", solve_default());
    }
}
