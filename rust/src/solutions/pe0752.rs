use crate::util::{lcm, mod_pow, timeit};

const DEFAULT_MAX_N: usize = 1_000_000;

fn mat_mul(a: (u64, u64), b: (u64, u64), modulus: u64) -> (u64, u64) {
    let m = u128::from(modulus);
    let r0 = (u128::from(a.0) * u128::from(b.0) + 7 * u128::from(a.1) * u128::from(b.1)) % m;
    let r1 = (u128::from(a.0) * u128::from(b.1) + u128::from(a.1) * u128::from(b.0)) % m;
    (r0 as u64, r1 as u64)
}

fn mat_pow(mut base: (u64, u64), mut exp: u64, modulus: u64) -> (u64, u64) {
    let mut res = (1, 0);
    while exp > 0 {
        if exp & 1 == 1 {
            res = mat_mul(res, base, modulus);
        }
        base = mat_mul(base, base, modulus);
        exp >>= 1;
    }
    res
}

fn tonelli_shanks(n: u64, p: u64) -> u64 {
    let n = n % p;
    if p % 4 == 3 {
        return mod_pow(n, (p + 1) / 4, p);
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

    while t != 1 {
        let mut i = 1u32;
        let mut tmp = (u128::from(t) * u128::from(t) % u128::from(p)) as u64;
        while tmp != 1 {
            tmp = (u128::from(tmp) * u128::from(tmp) % u128::from(p)) as u64;
            i += 1;
        }
        let b = mod_pow(c, 1u64 << (m - i - 1), p);
        m = i;
        c = (u128::from(b) * u128::from(b) % u128::from(p)) as u64;
        t = (u128::from(t) * u128::from(c) % u128::from(p)) as u64;
        r = (u128::from(r) * u128::from(b) % u128::from(p)) as u64;
    }

    r
}

fn order_scalar(val: u64, p: u64, prime_factors: &[u64]) -> u64 {
    if val == 1 {
        return 1;
    }
    if val == p - 1 {
        return 2;
    }
    let mut ord_v = p - 1;
    for &q in prime_factors {
        while ord_v.is_multiple_of(q) && mod_pow(val, ord_v / q, p) == 1 {
            ord_v /= q;
        }
    }
    ord_v
}

fn get_prime_factors(mut m: usize, spf: &[usize]) -> Vec<u64> {
    let mut res = Vec::new();
    while m > 1 {
        let p = spf[m];
        res.push(p as u64);
        while m.is_multiple_of(p) {
            m /= p;
        }
    }
    res
}

fn get_prime_order(p: u64, spf: &[usize]) -> u64 {
    if p == 2 || p == 3 {
        return 0;
    }
    if p == 7 {
        return 7;
    }

    let leg = mod_pow(7, (p - 1) / 2, p);
    if leg == 1 {
        let s = tonelli_shanks(7, p);
        let f_pm1 = get_prime_factors((p - 1) as usize, spf);
        let o1 = order_scalar((1 + s) % p, p, &f_pm1);
        let o2 = order_scalar((1 + p - s) % p, p, &f_pm1);
        lcm(o1, o2)
    } else {
        let mut d = p + 1;
        for q in get_prime_factors((p + 1) as usize, spf) {
            while d.is_multiple_of(q) && mat_pow((1, 1), d / q, p).1 == 0 {
                d /= q;
            }
        }
        let a_d = mat_pow((1, 1), d, p).0;
        if a_d == 1 {
            return d;
        }
        if a_d == p - 1 {
            return d * 2;
        }
        let f_pm1 = get_prime_factors((p - 1) as usize, spf);
        d * order_scalar(a_d, p, &f_pm1)
    }
}

pub fn solve(n: usize) -> u64 {
    // Sieve for smallest prime factor up to n + 2
    let limit = n + 2;
    let mut spf: Vec<usize> = (0..=limit).collect();
    let mut i = 2;
    while i * i <= limit {
        if spf[i] == i {
            let mut j = i * i;
            while j <= limit {
                if spf[j] == j {
                    spf[j] = i;
                }
                j += i;
            }
        }
        i += 1;
    }

    let mut g = vec![0u64; n + 1];

    // 1. Compute g for primes and prime powers
    for p in 5..=n {
        if spf[p] == p {
            g[p] = get_prime_order(p as u64, &spf);
            let mut prev = g[p];
            let mut pk = (p as u64).saturating_mul(p as u64);
            while pk <= n as u64 {
                let next_g = if mat_pow((1, 1), prev, pk) == (1, 0) {
                    prev
                } else {
                    prev * p as u64
                };
                g[pk as usize] = next_g;
                prev = next_g;
                pk = pk.saturating_mul(p as u64);
            }
        }
    }

    // 2. Compute g for composite numbers via CRT
    for x in 5..=n {
        if x.is_multiple_of(2) || x.is_multiple_of(3) {
            continue;
        }
        let p = spf[x];
        let mut temp = x;
        let mut pk = 1;
        while temp.is_multiple_of(p) {
            pk *= p;
            temp /= p;
        }
        if temp != 1 {
            g[x] = lcm(g[pk], g[temp]);
        }
    }

    g.into_iter().sum()
}

pub fn solve_default() -> String {
    timeit("PE0752", || solve(DEFAULT_MAX_N)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() {
        assert_eq!(28_891, solve(100));
        assert_eq!(13_131_583, solve(1_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("5610899769745488", solve_default());
    }
}
