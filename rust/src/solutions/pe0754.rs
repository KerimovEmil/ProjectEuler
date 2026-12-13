use std::collections::HashMap;

use crate::util::{mod_pow, timeit};

const DEFAULT_LIMIT: usize = 100_000_000;
const DEFAULT_MOD: u64 = 1_000_000_007;

pub fn compute_g(n: usize, modulus: u64) -> u64 {
    if n <= 1 {
        return 1;
    }

    let exp_mod = modulus - 1;
    let half_n = n / 2;

    // Linear sieve up to half_n to compute mu (1 => +1, 2 => -1, 0 => 0) and block aggregates
    let mut mu = vec![0u8; half_n + 1];
    mu[1] = 1;
    let mut composite = vec![false; half_n + 1];
    let mut primes: Vec<usize> = Vec::new();
    let mut aggregates: Vec<(u64, u64, u64, i64)> = Vec::new();

    let mut lo = 2usize;
    let mut q = n / lo;
    let mut hi = n / q;
    let mut pos_product = 1u64;
    let mut neg_product = 1u64;
    let mut mu_sum = 0i64;

    for x in 2..=half_n {
        let mux = if !composite[x] {
            primes.push(x);
            mu[x] = 2;
            2
        } else {
            mu[x]
        };

        if mux == 1 {
            pos_product = (pos_product * x as u64) % modulus;
            mu_sum += 1;
        } else if mux == 2 {
            neg_product = (neg_product * x as u64) % modulus;
            mu_sum -= 1;
        }

        for &p in &primes {
            let y = x * p;
            if y > half_n {
                break;
            }
            composite[y] = true;
            if x.is_multiple_of(p) {
                break;
            }
            if mux != 0 {
                mu[y] = 3 - mux;
            }
        }

        if x == hi {
            aggregates.push((q as u64, pos_product, neg_product, mu_sum));
            lo = hi + 1;
            if lo > half_n {
                break;
            }
            q = n / lo;
            hi = n / q;
            pos_product = 1;
            neg_product = 1;
            mu_sum = 0;
        }
    }

    // Determine all required superfactorial keys: (q - 1) for all blocks, plus (n - 1)
    let mut keys: Vec<u64> = aggregates.iter().map(|&(q, _, _, _)| q - 1).collect();
    keys.push(n as u64 - 1);
    keys.sort_unstable();
    keys.dedup();

    let mut values: HashMap<u64, u64> = HashMap::with_capacity(keys.len());
    let mut factorial = 1u64;
    let mut superfactorial = 1u64;
    let mut cur_x = 0u64;

    for &target in &keys {
        if target == 0 {
            values.insert(0, 1);
            continue;
        }
        for x in (cur_x + 1)..=target {
            factorial = (factorial * x) % modulus;
            superfactorial = (superfactorial * factorial) % modulus;
        }
        cur_x = target;
        values.insert(target, superfactorial);
    }

    // Accumulate final product: d = 1 contributes sf(n - 1)
    let mut result = values[&(n as u64 - 1)];
    for &(q, pos_prod, neg_prod, m_sum) in &aggregates {
        let exponent = ((u128::from(q) * u128::from(q - 1) / 2) % u128::from(exp_mod)) as u64;
        if exponent != 0 {
            result = (result * mod_pow(pos_prod, exponent, modulus)) % modulus;
            result = (result * mod_pow(neg_prod, exp_mod - exponent, modulus)) % modulus;
        }

        let sf_power = m_sum.rem_euclid(exp_mod as i64) as u64;
        if sf_power != 0 {
            result = (result * mod_pow(values[&(q - 1)], sf_power, modulus)) % modulus;
        }
    }

    result
}

pub fn solve_default() -> String {
    timeit("PE0754", || compute_g(DEFAULT_LIMIT, DEFAULT_MOD)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(331_358_692, compute_g(10, DEFAULT_MOD));
        assert_eq!(557_051_244, compute_g(1_000_000, DEFAULT_MOD));
    }

    #[test]
    fn test_solution() {
        assert_eq!("785845900", solve_default());
    }
}
