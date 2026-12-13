//! PROBLEM
//!
//! In the context of formal languages, any finite sequence of letters of a given alphabet Sigma
//! is called a word over Sigma. We call a word incomplete if it does not contain every letter of Sigma.
//!
//! For example, using the alphabet Sigma = {a, b, c}, 'ab', 'abab' and '' (the empty word) are
//! incomplete words over Sigma, while 'abac' is a complete word over Sigma.
//!
//! Given an alphabet Sigma of alpha letters, we define I(alpha, n) to be the number of incomplete words
//! over Sigma with a length not exceeding n.
//! For example, I(3, 0) = 1, I(3, 2) = 13 and I(3, 4) = 79.
//!
//! Find I(10^7, 10^12). Give your answer modulo 1 000 000 007.
//!
//! ANSWER: 219493139

use crate::util::mod_pow;

const MOD: u64 = 1_000_000_007;

pub fn solve(alpha: usize, n: u64, modulus: u64) -> u64 {
    let exp = (n + 1) % (modulus - 1);

    let mut primes = Vec::new();
    let mut min_prime = vec![0usize; alpha + 1];
    let mut pow_e = vec![0u32; alpha + 1];
    if alpha >= 1 {
        pow_e[1] = 1;
    }

    for i in 2..=alpha {
        if min_prime[i] == 0 {
            min_prime[i] = i;
            primes.push(i);
            pow_e[i] = mod_pow(i as u64, exp, modulus) as u32;
        }
        for &p in &primes {
            if p > min_prime[i] || (i as u64) * (p as u64) > alpha as u64 {
                break;
            }
            min_prime[i * p] = p;
            pow_e[i * p] = ((u64::from(pow_e[i]) * u64::from(pow_e[p])) % modulus) as u32;
        }
    }

    let mut fact = vec![0u32; alpha + 1];
    fact[0] = 1;
    for i in 1..=alpha {
        fact[i] = ((u64::from(fact[i - 1]) * i as u64) % modulus) as u32;
    }

    let mut inv_fact = vec![0u32; alpha + 1];
    inv_fact[alpha] = mod_pow(u64::from(fact[alpha]), modulus - 2, modulus) as u32;
    for i in (0..alpha).rev() {
        inv_fact[i] = ((u64::from(inv_fact[i + 1]) * (i + 1) as u64) % modulus) as u32;
    }

    let mut inv_m = vec![0u32; alpha + 1];
    if alpha >= 1 {
        inv_m[1] = 1;
    }
    for i in 2..=alpha {
        let i_u64 = i as u64;
        inv_m[i] = (((modulus - modulus / i_u64) * u64::from(inv_m[(modulus % i_u64) as usize]))
            % modulus) as u32;
    }

    let mut total = 0u64;
    let fact_alpha = u64::from(fact[alpha]);
    for m in 0..alpha {
        let sm = match m {
            0 => 1,
            1 => (n + 1) % modulus,
            _ => {
                let num = (u64::from(pow_e[m]) + modulus - 1) % modulus;
                (num * u64::from(inv_m[m - 1])) % modulus
            }
        };
        let binom = fact_alpha * u64::from(inv_fact[m]) % modulus * u64::from(inv_fact[alpha - m])
            % modulus;
        let term = (binom * sm) % modulus;
        if !(alpha - m - 1).is_multiple_of(2) {
            total = (total + modulus - term) % modulus;
        } else {
            total = (total + term) % modulus;
        }
    }

    total
}

pub fn solve_default() -> String {
    solve(10_000_000, 1_000_000_000_000, MOD).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(1, solve(3, 0, MOD));
        assert_eq!(13, solve(3, 2, MOD));
        assert_eq!(79, solve(3, 4, MOD));
    }

    #[test]
    fn test_solution() {
        assert_eq!("219493139", solve_default());
    }
}
