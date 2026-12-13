use crate::util::{mod_pow, timeit};

const DEFAULT_N: u64 = 10_000_000_000_000_000;
const DEFAULT_MOD: u64 = 1_000_000_007;
const BINOM: [[u64; 3]; 3] = [[1, 0, 0], [1, 1, 0], [1, 2, 1]];

/// Computes E_k(a, b) = sum_{y=0}^{2^k - 1} y^a * popcount(y)^b (mod `modulus`)
/// for 0 <= k <= max_k and 0 <= a, b <= 2.
fn compute_block_moments(max_k: usize, modulus: u64) -> Vec<[[u64; 3]; 3]> {
    let mut e_table = vec![[[0u64; 3]; 3]; max_k + 1];
    e_table[0][0][0] = 1;

    for k in 1..=max_k {
        let b = mod_pow(2, (k - 1) as u64, modulus);
        for a in 0..3 {
            for b_idx in 0..3 {
                let mut val = e_table[k - 1][a][b_idx];
                for i in 0..=a {
                    let b_pow = mod_pow(b, (a - i) as u64, modulus);
                    for j in 0..=b_idx {
                        let coeff = BINOM[a][i] * BINOM[b_idx][j] % modulus * b_pow % modulus;
                        val = (val + coeff * e_table[k - 1][i][j]) % modulus;
                    }
                }
                e_table[k][a][b_idx] = val;
            }
        }
    }

    e_table
}

pub fn solve(n: u64, modulus: u64) -> u64 {
    let e_table = compute_block_moments(65, modulus);
    let m = n + 1;
    let bit_len = 64 - m.leading_zeros();

    let mut total = 0u64;
    let mut cur_p = 0u64;
    let mut cur_w = 0u64;

    for idx in 0..bit_len {
        let k = (bit_len - 1 - idx) as usize;
        if (m >> k) & 1 == 1 {
            let p_val = (cur_p * mod_pow(2, (k + 1) as u64, modulus)) % modulus;
            let w_val = cur_w;

            for i in 0..3 {
                let coeff_p = BINOM[2][i] * mod_pow(p_val, (2 - i) as u64, modulus) % modulus;
                for j in 0..3 {
                    let coeff_w = BINOM[2][j] * mod_pow(w_val, (2 - j) as u64, modulus) % modulus;
                    let coeff = (coeff_p * coeff_w) % modulus;
                    total = (total + coeff * e_table[k][i][j]) % modulus;
                }
            }

            cur_p = (cur_p * 2 + 1) % modulus;
            cur_w += 1;
        } else {
            cur_p = (cur_p * 2) % modulus;
        }
    }

    total % modulus
}

pub fn solve_default() -> String {
    timeit("PE0759", || solve(DEFAULT_N, DEFAULT_MOD)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(1_530, solve(10, DEFAULT_MOD));
        assert_eq!(4_798_445, solve(100, DEFAULT_MOD));
        assert_eq!(405_942_229, solve(100_000, DEFAULT_MOD));
    }

    #[test]
    fn test_solution() {
        assert_eq!("282771304", solve_default());
    }
}
