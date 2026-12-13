//! PROBLEM
//!
//! The binomial coefficient (10^18 choose 10^9) is a number with more than 9 billion digits.
//!
//! Let M(n, k, m) denote the binomial coefficient (n choose k) mod m.
//!
//! Calculate sum of M(10^18, 10^9, p * q * r) for 1000 < p < q < r < 5000 and p, q, r prime.
//!
//! ANSWER: 162619462356610313

use crate::util::{mod_inv, primes_upto};

/// Computes C(n, k) mod p for prime p using Lucas' theorem.
fn combination_mod_p(mut n: u64, mut k: u64, p: u64) -> u64 {
    let mut res = 1u64;
    while n > 0 || k > 0 {
        let ni = n % p;
        let ki = k % p;
        if ki > ni {
            return 0;
        }
        let ki = ki.min(ni - ki);
        let mut num = 1u64;
        let mut den = 1u64;
        for i in 0..ki {
            num = (num * (ni - i)) % p;
            den = (den * (i + 1)) % p;
        }
        let term = (num * mod_inv(den, p)) % p;
        res = (res * term) % p;
        n /= p;
        k /= p;
    }
    res
}

pub fn solve(n: u64, k: u64, min_prime: usize, max_prime: usize) -> u128 {
    let primes: Vec<u64> = primes_upto(max_prime)
        .into_iter()
        .filter(|&p| p > min_prime)
        .map(|p| p as u64)
        .collect();

    let n_primes = primes.len();
    if n_primes < 3 {
        return 0;
    }

    // Step 1: Precompute (n choose k) mod p for all primes
    let v_list: Vec<u64> = primes.iter().map(|&p| combination_mod_p(n, k, p)).collect();

    // Step 2: Precompute inverse table inv_table[i * n_primes + j] = inv(primes[j]) mod primes[i]
    let mut inv_table = vec![0u64; n_primes * n_primes];
    for (i, &pi) in primes.iter().enumerate() {
        for (j, &pj) in primes.iter().enumerate() {
            if i != j {
                inv_table[i * n_primes + j] = mod_inv(pj % pi, pi);
            }
        }
    }

    // Step 3: Precompute Y[i, j] and PQ[i, j] for all i < j
    let mut y_mat = vec![0u64; n_primes * n_primes];
    let mut pq_mat = vec![0u64; n_primes * n_primes];
    for i in 0..n_primes {
        let p = primes[i];
        let vp = v_list[i];
        for j in (i + 1)..n_primes {
            let q = primes[j];
            let vq = v_list[j];
            let diff = (vq + q - vp) % q;
            let x2 = (diff * inv_table[j * n_primes + i]) % q;
            y_mat[i * n_primes + j] = vp + p * x2;
            pq_mat[i * n_primes + j] = p * q;
        }
    }

    // Step 4: Sum over all triplets (i < j < k) using Garner's algorithm
    let mut total_sum = 0u128;
    for k_idx in 2..n_primes {
        let r = primes[k_idx];
        let vr = v_list[k_idx];
        let inv_row = &inv_table[k_idx * n_primes..k_idx * n_primes + k_idx];

        for i in 0..k_idx {
            let inv_p = inv_row[i];
            let row_offset = i * n_primes;
            for j in (i + 1)..k_idx {
                let inv_pq = (inv_p * inv_row[j]) % r;
                let y = y_mat[row_offset + j];
                let pq = pq_mat[row_offset + j];
                let y_mod_r = y % r;
                let diff = if vr >= y_mod_r {
                    vr - y_mod_r
                } else {
                    vr + r - y_mod_r
                };
                let x3 = (diff * inv_pq) % r;
                total_sum += u128::from(y + pq * x3);
            }
        }
    }

    total_sum
}

pub fn solve_default() -> String {
    solve(10u64.pow(18), 10u64.pow(9), 1000, 5000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("162619462356610313", solve_default());
    }
}
