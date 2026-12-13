//! PROBLEM
//!
//! We shall call a positive integer "A" an "Alexandrian integer", if there exist integers a, b, c such that:
//! A = a * b * c and 1/A = 1/a + 1/b + 1/c.
//!
//! For example, 630 is an Alexandrian integer (a=5, b=-7, c=-18). In fact, 630 is the
//! 6th Alexandrian integer, the first 6 Alexandrian integers being: 6, 42, 120, 156, 420, and 630.
//!
//! Find the 150000th Alexandrian integer.
//!
//! ANSWER: 1884161251122450

use crate::util::{mod_pow, primes_upto};

fn tonelli_shanks(n: u64, p: u64) -> Option<u64> {
    let n = n % p;
    if n == 0 {
        return Some(0);
    }
    if p == 2 {
        return Some(n);
    }
    if mod_pow(n, (p - 1) / 2, p) != 1 {
        return None;
    }

    let mut q = p - 1;
    let mut s = 0u32;
    while q.is_multiple_of(2) {
        q /= 2;
        s += 1;
    }

    let mut z = 2u64;
    while mod_pow(z, (p - 1) / 2, p) != p - 1 {
        z += 1;
    }

    let mut m = s;
    let mut c = mod_pow(z, q, p);
    let mut t = mod_pow(n, q, p);
    let mut r = mod_pow(n, q.div_ceil(2), p);

    let p128 = u128::from(p);
    while t != 1 {
        let mut i = 1u32;
        let mut t2i = (u128::from(t) * u128::from(t) % p128) as u64;
        while t2i != 1 {
            t2i = (u128::from(t2i) * u128::from(t2i) % p128) as u64;
            i += 1;
        }
        let b = mod_pow(c, 1u64 << (m - i - 1), p);
        m = i;
        c = (u128::from(b) * u128::from(b) % p128) as u64;
        t = (u128::from(t) * u128::from(c) % p128) as u64;
        r = (u128::from(r) * u128::from(b) % p128) as u64;
    }

    Some(r)
}

pub fn solve(n: usize) -> u128 {
    let max_k = if n <= 10 {
        50
    } else if n <= 1000 {
        2000
    } else {
        ((1.5 * (n as f64).sqrt() * 200.0) as usize).max(120_000)
    };

    let primes: Vec<u64> = primes_upto(max_k)
        .into_iter()
        .map(|p| p as u64)
        .filter(|&p| p == 2 || p % 4 == 1)
        .collect();

    let mut rem: Vec<u64> = (0..=max_k as u64).map(|k| k * k + 1).collect();
    let mut prime_factors: Vec<Vec<(u64, u32)>> = vec![Vec::new(); max_k + 1];

    for k in (1..=max_k).step_by(2) {
        let mut cnt = 0u32;
        while rem[k].is_multiple_of(2) {
            rem[k] /= 2;
            cnt += 1;
        }
        prime_factors[k].push((2, cnt));
    }

    for &p in &primes {
        if p == 2 {
            continue;
        }
        let Some(r) = tonelli_shanks(p - 1, p) else {
            continue;
        };
        let p_usize = p as usize;
        for root in [r as usize, (p - r) as usize] {
            let mut k = root;
            while k <= max_k {
                if rem[k].is_multiple_of(p) {
                    let mut cnt = 0u32;
                    while rem[k].is_multiple_of(p) {
                        rem[k] /= p;
                        cnt += 1;
                    }
                    prime_factors[k].push((p, cnt));
                }
                k += p_usize;
            }
        }
    }

    for k in 1..=max_k {
        if rem[k] > 1 {
            prime_factors[k].push((rem[k], 1));
        }
    }

    let mut alexandrian: Vec<u128> = Vec::new();
    let mut divs: Vec<u64> = Vec::new();
    for (k, factors) in prime_factors.iter().enumerate().skip(1) {
        divs.clear();
        divs.push(1);
        for &(p, count) in factors {
            let existing_len = divs.len();
            let mut p_pow = 1u64;
            for _ in 0..count {
                p_pow *= p;
                for idx in 0..existing_len {
                    let d = divs[idx];
                    divs.push(d * p_pow);
                }
            }
        }

        let k_u64 = k as u64;
        let k_u128 = k as u128;
        let n_val = k_u64 * k_u64 + 1;
        for &p in &divs {
            if p <= k_u64 {
                let a = k_u128 * (k_u128 + u128::from(p)) * (k_u128 + u128::from(n_val / p));
                alexandrian.push(a);
            }
        }
    }

    alexandrian.sort_unstable();
    alexandrian[n - 1]
}

pub fn solve_default() -> String {
    solve(150_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_solution() {
        assert_eq!(630, solve(6));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1884161251122450", solve_default());
    }
}
