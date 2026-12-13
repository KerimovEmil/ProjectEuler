//! PROBLEM
//!
//! If a triple of positive integers (a, b, c) satisfies a^2 + b^2 = c^2, it is called a
//! Pythagorean triple. No triple (a, b, c) satisfies a^e + b^e = c^e when e >= 3
//! (Fermat's Last Theorem).
//!
//! However, if the exponents of the left-hand side and right-hand side differ, this is
//! not true. For example, 3^3 + 6^3 = 3^5.
//!
//! Let a, b, c, e, f be all positive integers, 0 < a < b, e >= 2, f >= 3 and c^f <= N.
//! Let F(N) be the number of (a, b, c, e, f) such that a^e + b^e = c^f. You are given
//! F(10^3) = 7, F(10^5) = 53 and F(10^7) = 287.
//!
//! Find F(10^18).
//!
//! ANSWER: 1986065

use std::collections::{BTreeMap, HashMap};

use crate::util::{gcd, lcm, mod_inv, primes_upto};

fn icbrt(n: u64) -> u64 {
    let mut x = (n as f64).cbrt().floor() as u64;
    let n128 = u128::from(n);
    while {
        let y = u128::from(x + 1);
        y * y * y <= n128
    } {
        x += 1;
    }
    while {
        let y = u128::from(x);
        y * y * y > n128
    } {
        x -= 1;
    }
    x
}

fn checked_pow_limit(mut base: u64, mut exp: u32, limit: u64) -> Option<u64> {
    let mut res = 1u64;
    while exp > 0 {
        if exp & 1 == 1 {
            if base > 0 && res > limit / base {
                return None;
            }
            res *= base;
        }
        exp >>= 1;
        if exp > 0 {
            if base > 0 && base > limit / base {
                return None;
            }
            base *= base;
        }
    }
    Some(res)
}

fn inth_root(x: u64, k: u32) -> u64 {
    if x <= 1 || k == 1 {
        return x;
    }
    let mut r = (x as f64).powf(1.0 / f64::from(k)).round() as u64;
    while checked_pow_limit(r + 1, k, x).is_some() {
        r += 1;
    }
    while r > 0 && checked_pow_limit(r, k, x).is_none() {
        r -= 1;
    }
    r
}

fn smallest_prime_factor_sieve(limit: usize) -> Vec<usize> {
    let mut spf: Vec<usize> = (0..=limit).collect();
    let root = limit.isqrt();
    for i in 2..=root {
        if spf[i] == i {
            for j in (i * i..=limit).step_by(i) {
                if spf[j] == j {
                    spf[j] = i;
                }
            }
        }
    }
    spf
}

fn factorize_into(spf: &[usize], mut value: usize, factors: &mut BTreeMap<u64, u32>) {
    while value > 1 {
        let p = spf[value];
        *factors.entry(p as u64).or_insert(0) += 1;
        value /= p;
    }
}

fn factor_power_c(
    a: u64,
    b: u64,
    e: u32,
    c: u64,
    spf: &[usize],
    primes: &[u64],
) -> BTreeMap<u64, u32> {
    let mut factors = BTreeMap::new();
    if e == 3 {
        factorize_into(spf, (a + b) as usize, &mut factors);
        factorize_into(spf, (a * a + b * b - a * b) as usize, &mut factors);
        return factors;
    }
    let mut rem = c;
    for &p in primes {
        if p * p > rem {
            break;
        }
        if rem.is_multiple_of(p) {
            let mut exp = 0;
            while rem.is_multiple_of(p) {
                rem /= p;
                exp += 1;
            }
            factors.insert(p, exp);
        }
    }
    if rem > 1 {
        factors.insert(rem, 1);
    }
    factors
}

fn mobius_subset_sum(remaining: u64, prime_index: usize, mu: i64, primes_of_c: &[u64]) -> i64 {
    let mut total = (remaining as i64) * mu;
    for (j, &p) in primes_of_c.iter().enumerate().skip(prime_index) {
        if p > remaining {
            break;
        }
        total += mobius_subset_sum(remaining / p, j + 1, -mu, primes_of_c);
    }
    total
}

fn sols_from_primitive(cf: u64, n: u64, primes_of_c: &[u64], e: u32, f: u32) -> u64 {
    let k = lcm(u64::from(e), u64::from(f)) as u32;
    let w_max = inth_root(n / cf, k);
    mobius_subset_sum(w_max, 0, 1, primes_of_c) as u64
}

#[allow(clippy::too_many_arguments)]
fn count_scaled(
    c: u64,
    n: u64,
    factor_list: &[(u64, u32)],
    primes_of_c: &[u64],
    exponent_gcd: u32,
    e: u32,
    f_max: u32,
    param_cache: &HashMap<(u32, u32), (u32, u32, u32)>,
) -> u64 {
    let mut total = 0u64;
    let num_factors = factor_list.len();
    let mut step_mult = Vec::with_capacity(num_factors);
    let mut stack = Vec::new();

    for f in 3..=f_max {
        if e == f {
            continue;
        }
        let (g, f_prime, inv_e) = if let Some(&cached) = param_cache.get(&(e, f)) {
            cached
        } else {
            let g = gcd(u64::from(e), u64::from(f)) as u32;
            let f_prime = f / g;
            let inv_e = mod_inv(u64::from(e / g), u64::from(f_prime)) as u32;
            (g, f_prime, inv_e)
        };

        if !exponent_gcd.is_multiple_of(g) {
            continue;
        }

        let mut min_cf = c;
        let mut valid = true;
        for &(pr, exp) in factor_list {
            let neg_exp_div_g = (f_prime - (exp / g) % f_prime) % f_prime;
            let s0 = (neg_exp_div_g * inv_e) % f_prime;
            if s0 > 0 {
                let Some(mult) = checked_pow_limit(pr, s0 * e, n / min_cf) else {
                    valid = false;
                    break;
                };
                min_cf *= mult;
            }
        }
        if !valid {
            continue;
        }

        step_mult.clear();
        for &(pr, _) in factor_list {
            step_mult.push(checked_pow_limit(pr, f_prime * e, n));
        }

        stack.clear();
        stack.push((min_cf, 0usize));
        while let Some((cf, idx)) = stack.pop() {
            if idx == num_factors {
                total += sols_from_primitive(cf, n, primes_of_c, e, f);
                continue;
            }
            let mut cur = cf;
            loop {
                stack.push((cur, idx + 1));
                match step_mult[idx] {
                    Some(sm) if cur <= n / sm => cur *= sm,
                    _ => break,
                }
            }
        }
    }

    total
}

fn solve_case1(n: u64) -> u64 {
    let max_c = icbrt(n) as usize;
    let spf = smallest_prime_factor_sieve(max_c);
    let n_u128 = u128::from(n);
    let mut mod_1_exponents = Vec::new();
    let mut answer = 0u64;

    for c in 3..=max_c {
        mod_1_exponents.clear();
        let mut has_odd_3_mod_4 = false;
        let mut val = c;
        while val > 1 {
            let p = spf[val];
            let mut v = 0u32;
            while val > 1 && spf[val] == p {
                val /= p;
                v += 1;
            }
            if p % 4 == 1 {
                mod_1_exponents.push(v);
            } else if p % 4 == 3 && !v.is_multiple_of(2) {
                has_odd_3_mod_4 = true;
            }
        }
        if mod_1_exponents.is_empty() {
            continue;
        }
        let all_even = mod_1_exponents.iter().all(|&v| v.is_multiple_of(2));
        let c_u128 = c as u128;
        let mut power = c_u128 * c_u128 * c_u128;
        let mut f = 3u32;
        while power <= n_u128 {
            if !(has_odd_3_mod_4 && !f.is_multiple_of(2)) {
                let mut prod = 1u64;
                for &v in &mod_1_exponents {
                    prod *= u64::from(v) * u64::from(f) + 1;
                }
                let mut partitions = prod.div_ceil(2);
                if all_even || f.is_multiple_of(2) {
                    partitions -= 1;
                }
                answer += partitions;
            }
            f += 1;
            power *= c_u128;
        }
    }

    answer
}

fn solve_case2(n: u64) -> u64 {
    let sqrt_n = n.isqrt();
    let sqrt_n_u128 = u128::from(sqrt_n);
    let f_max = 63 - n.leading_zeros();
    let b_max = icbrt(sqrt_n).min(1000);
    let primes: Vec<u64> = primes_upto(40_000).into_iter().map(|p| p as u64).collect();
    let spf = smallest_prime_factor_sieve((sqrt_n as usize).min(1_000_000));

    let mut param_cache = HashMap::new();
    for e in 3..30u32 {
        for f in 3..=f_max {
            if e == f {
                continue;
            }
            let g = gcd(u64::from(e), u64::from(f)) as u32;
            let f_prime = f / g;
            let inv_e = mod_inv(u64::from(e / g), u64::from(f_prime)) as u32;
            param_cache.insert((e, f), (g, f_prime, inv_e));
        }
    }

    let mut answers = 0u64;
    for a in 1..b_max {
        let a_u128 = u128::from(a);
        let a3 = a_u128 * a_u128 * a_u128;
        for b in (a + 1)..=b_max {
            if gcd(a, b) != 1 {
                continue;
            }
            let b_u128 = u128::from(b);
            let mut a_pow = a3;
            let mut b_pow = b_u128 * b_u128 * b_u128;
            let mut e = 3u32;
            while a_pow + b_pow <= sqrt_n_u128 {
                let c = (a_pow + b_pow) as u64;
                let factors_map = factor_power_c(a, b, e, c, &spf, &primes);
                let factor_list: Vec<(u64, u32)> = factors_map.into_iter().collect();
                let primes_of_c: Vec<u64> = factor_list.iter().map(|&(p, _)| p).collect();
                let mut exponent_gcd = 0u32;
                for &(_, exp) in &factor_list {
                    exponent_gcd = gcd(u64::from(exponent_gcd), u64::from(exp)) as u32;
                }
                answers += count_scaled(
                    c,
                    n,
                    &factor_list,
                    &primes_of_c,
                    exponent_gcd,
                    e,
                    f_max,
                    &param_cache,
                );
                e += 1;
                a_pow *= a_u128;
                b_pow *= b_u128;
            }
        }
    }

    answers
}

pub fn solve(n: u64) -> u64 {
    solve_case1(n) + solve_case2(n)
}

pub fn solve_default() -> String {
    solve(1_000_000_000_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_solution_1000() {
        assert_eq!(7, solve(1_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1986065", solve_default());
    }
}
