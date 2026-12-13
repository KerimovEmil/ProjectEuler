use std::collections::HashSet;

use crate::util::{gcd, is_prime, timeit};

const SMALL_PRIMES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

fn pollard_rho(n: u64) -> u64 {
    if n.is_multiple_of(2) {
        return 2;
    }
    if is_prime(n) {
        return n;
    }
    let n128 = u128::from(n);
    for c in 1u64..100 {
        let c128 = u128::from(c);
        let mut y = 2u64;
        let m = 128u64;
        let mut g = 1u64;
        let mut r = 1u64;
        let mut q = 1u64;
        let mut ys = 2u64;
        let mut x = 2u64;
        while g == 1 {
            x = y;
            for _ in 0..r {
                y = ((u128::from(y) * u128::from(y) + c128) % n128) as u64;
            }
            let mut k = 0u64;
            while k < r && g == 1 {
                ys = y;
                let steps = m.min(r - k);
                for _ in 0..steps {
                    y = ((u128::from(y) * u128::from(y) + c128) % n128) as u64;
                    q = ((u128::from(q) * u128::from(x.abs_diff(y))) % n128) as u64;
                }
                g = gcd(q, n);
                k += m;
            }
            r <<= 1;
        }
        if g == n {
            g = 1;
            while g == 1 {
                ys = ((u128::from(ys) * u128::from(ys) + c128) % n128) as u64;
                g = gcd(x.abs_diff(ys), n);
            }
        }
        if g < n {
            return g;
        }
    }
    n
}

fn prime_factors(mut n: u64) -> Vec<u64> {
    let mut factors = HashSet::new();
    for &p in &SMALL_PRIMES {
        if n.is_multiple_of(p) {
            factors.insert(p);
            while n.is_multiple_of(p) {
                n /= p;
            }
        }
    }
    let mut stack = if n > 1 { vec![n] } else { Vec::new() };
    while let Some(curr) = stack.pop() {
        if curr <= 1 {
            continue;
        }
        if is_prime(curr) {
            factors.insert(curr);
        } else {
            let d = pollard_rho(curr);
            stack.push(d);
            stack.push(curr / d);
        }
    }
    factors.into_iter().collect()
}

pub fn compute_g(target_n: u64) -> u64 {
    let mut n = 4u64;
    let mut g = 13u64;
    while n < target_n {
        let delta = g - n - 1;
        if delta <= 1 {
            n += 1;
            g += gcd(n, g);
            continue;
        }
        let p_factors = prime_factors(delta);
        let next_n = p_factors
            .into_iter()
            .map(|p| (n / p + 1) * p)
            .min()
            .unwrap();
        if next_n > target_n {
            g += target_n - n;
            break;
        }
        g += (next_n - 1) - n;
        n = next_n;
        g += gcd(n, g);
    }
    g
}

pub fn solve_default() -> String {
    timeit("PE0443", || compute_g(1_000_000_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(13, compute_g(4));
        assert_eq!(27, compute_g(9));
        assert_eq!(51, compute_g(17));
        assert_eq!(60, compute_g(20));
        assert_eq!(2524, compute_g(1_000));
        assert_eq!(2624152, compute_g(1_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("2744233049300770", solve_default());
    }
}
