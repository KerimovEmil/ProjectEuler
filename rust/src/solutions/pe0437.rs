use crate::util::{primes_upto, timeit};

const QNR_CANDIDATES: [u64; 23] = [
    3, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
];

#[inline]
fn mod_pow_u64(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut result = 1u64;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 {
            result = (result * base) % modulus;
        }
        base = (base * base) % modulus;
        exp >>= 1;
    }
    result
}

/// Computes sqrt(5) mod p for an odd prime p == 1 or 4 (mod 5).
fn sqrt5_mod_p(p: u64) -> u64 {
    if (p & 3) == 3 {
        return mod_pow_u64(5, (p + 1) >> 2, p);
    }
    if (p & 7) == 5 {
        let v = mod_pow_u64(10, (p - 5) >> 3, p);
        let i = ((10 * v) % p * v) % p;
        return ((5 * v) % p * ((i + p - 1) % p)) % p;
    }

    // General Tonelli-Shanks for p == 1 (mod 8)
    let pm1 = p - 1;
    let s = pm1.trailing_zeros();
    let q = pm1 >> s;

    let half = pm1 >> 1;
    let mut z = 0u64;
    for &cand in &QNR_CANDIDATES {
        if mod_pow_u64(cand, half, p) == pm1 {
            z = cand;
            break;
        }
    }
    if z == 0 {
        z = 101;
        while mod_pow_u64(z, half, p) != pm1 {
            z += 2;
        }
    }

    let mut c = mod_pow_u64(z, q, p);
    let mut r = mod_pow_u64(5, (q + 1) >> 1, p);
    let mut t = mod_pow_u64(5, q, p);
    let mut m = s;

    while t != 1 {
        let mut temp = (t * t) % p;
        let mut i = 1u32;
        while temp != 1 {
            temp = (temp * temp) % p;
            i += 1;
        }
        let b = mod_pow_u64(c, 1u64 << (m - i - 1), p);
        r = (r * b) % p;
        c = (b * b) % p;
        t = (t * c) % p;
        m = i;
    }

    r
}

pub fn sum_fibonacci_primitive_root_primes(limit: usize) -> (u64, u64) {
    if limit <= 5 {
        return (0, 0);
    }

    let root_limit = limit.isqrt();
    let mut factor = vec![0u16; limit];
    let small_primes = primes_upto(root_limit);
    for q in small_primes.into_iter().rev() {
        let q16 = q as u16;
        let mut j = q * q;
        while j < limit {
            factor[j] = q16;
            j += q;
        }
    }

    let mut count = 1u64; // p = 5 has Fibonacci primitive root g = 3
    let mut total = 5u64;

    for start in [11usize, 19usize] {
        for p in (start..limit).step_by(10) {
            if factor[p] != 0 {
                continue;
            }
            let p64 = p as u64;
            let s5 = sqrt5_mod_p(p64);
            let r1 = ((1 + s5) * ((p64 + 1) >> 1)) % p64;

            let pm1 = p64 - 1;
            if (pm1 & 3) == 0 && mod_pow_u64(r1, pm1 >> 1, p64) == 1 {
                continue;
            }

            let mut n = pm1 >> pm1.trailing_zeros();
            let mut is_valid = true;
            while n > 1 {
                let mut q = u64::from(factor[n as usize]);
                if q == 0 {
                    q = n;
                }
                if mod_pow_u64(r1, pm1 / q, p64) == 1 {
                    is_valid = false;
                    break;
                }
                while n.is_multiple_of(q) {
                    n /= q;
                }
            }

            if is_valid {
                count += 1;
                total += p64;
            }
        }
    }

    (count, total)
}

pub fn solve(limit: usize) -> u64 {
    sum_fibonacci_primitive_root_primes(limit).1
}

pub fn solve_default() -> String {
    timeit("PE0437", || solve(100_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        let (count, total) = sum_fibonacci_primitive_root_primes(10_000);
        assert_eq!(323, count);
        assert_eq!(1480491, total);
    }

    #[test]
    fn test_solution() {
        assert_eq!("74204709657207", solve_default());
    }
}
