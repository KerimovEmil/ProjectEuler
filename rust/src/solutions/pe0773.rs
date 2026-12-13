use crate::util::{is_prime, mod_inv, timeit};

const DEFAULT_K: usize = 97;
const DEFAULT_MOD: u64 = 1_000_000_007;

fn first_k_primes_ending_in_7(k: usize) -> Vec<u64> {
    let mut primes = Vec::with_capacity(k);
    let mut x = 7u64;
    while primes.len() < k {
        if is_prime(x) {
            primes.push(x);
        }
        x += 10;
    }
    primes
}

fn compute_f(k: usize, modulus: u64) -> u64 {
    let primes = first_k_primes_ending_in_7(k);

    let mut p_prod = 1u64;
    let mut phi_prod = 1u64;
    for p in primes {
        p_prod = (p_prod * (p % modulus)) % modulus;
        phi_prod = (phi_prod * ((p - 1) % modulus)) % modulus;
    }

    let term1 = (5 * p_prod % modulus) * phi_prod % modulus;

    // c(m) = (-1)^m (q(m) - 5) mod 4 pattern: [2, 4, -2, -4]
    let c: [i64; 4] = [2, 4, -2, -4];
    let mod_i64 = modulus as i64;
    let mut binom = 1u64;
    let mut term2_inner = 0i64;
    for m in 0..=k {
        let delta = (binom as i64 * c[m % 4]).rem_euclid(mod_i64);
        term2_inner = (term2_inner + delta) % mod_i64;
        if m < k {
            binom = binom * ((k - m) as u64) % modulus * mod_inv((m + 1) as u64, modulus) % modulus;
        }
    }

    let term2 = (p_prod * term2_inner as u64) % modulus;
    (term1 + term2) % modulus
}

pub fn solve(k: usize, modulus: u64) -> u64 {
    timeit("PE0773", || compute_f(k, modulus))
}

pub fn solve_default() -> String {
    solve(DEFAULT_K, DEFAULT_MOD).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(76_101_452, compute_f(3, DEFAULT_MOD));
    }

    #[test]
    fn test_solution() {
        assert_eq!("556206950", solve_default());
    }
}
