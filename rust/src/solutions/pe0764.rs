use crate::util::{mobius_sieve, timeit};

const DEFAULT_LIMIT: u128 = 10_000_000_000_000_000;
const DEFAULT_MOD: u64 = 1_000_000_000;

fn isqrt(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let mut x = (n as f64).sqrt() as u128;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

fn pow_sum(j: u64, modulus: u64) -> (u64, u64, u64, u64, u64) {
    if j == 0 {
        return (0, 0, 0, 0, 0);
    }
    let j = u128::from(j);
    let m = u128::from(modulus);
    let s0 = j;
    let s1 = j * (j + 1) / 2;
    let s2 = j * (j + 1) * (2 * j + 1) / 6;
    let s3 = s1 * s1;
    let s4 = j * (j + 1) * (2 * j + 1) * (3 * j * j + 3 * j - 1) / 30;
    (
        (s0 % m) as u64,
        (s1 % m) as u64,
        (s2 % m) as u64,
        (s3 % m) as u64,
        (s4 % m) as u64,
    )
}

fn precompute_divisors(max_val: usize) -> Vec<Vec<(u64, i64)>> {
    let mu = mobius_sieve(max_val);
    let mut divs = vec![Vec::new(); max_val + 1];
    for (d, &m_val) in mu.iter().enumerate().skip(1) {
        if m_val != 0 {
            for m in (d..=max_val).step_by(d) {
                divs[m].push((d as u64, i64::from(m_val)));
            }
        }
    }
    divs
}

fn sum_poly_coprime(
    m_bound: u64,
    coeffs: [u64; 5],
    a: usize,
    divs: &[Vec<(u64, i64)>],
    modulus: u64,
) -> u64 {
    let m = u128::from(modulus);
    let mut total: i128 = 0;

    for &(d, mu_val) in &divs[a] {
        let j = m_bound / d;
        if j == 0 {
            continue;
        }
        let (s0, s1, s2, s3, s4) = pow_sum(j, modulus);
        let d128 = u128::from(d);
        let d2 = (d128 * d128) % m;
        let d3 = (d2 * d128) % m;
        let d4 = (d3 * d128) % m;

        let term = (u128::from(coeffs[0]) * u128::from(s0)
            + u128::from(coeffs[1]) * d128 % m * u128::from(s1)
            + u128::from(coeffs[2]) * d2 % m * u128::from(s2)
            + u128::from(coeffs[3]) * d3 % m * u128::from(s3)
            + u128::from(coeffs[4]) * d4 % m * u128::from(s4))
            % m;
        total += i128::from(mu_val) * term as i128;
    }

    total.rem_euclid(i128::from(modulus)) as u64
}

pub fn compute_s(n: u128, modulus: u64) -> u64 {
    let max_a_global = isqrt(isqrt(n)) as usize + 1;
    let divs = precompute_divisors(max_a_global);
    let m = u128::from(modulus);
    let mut total = 0u64;

    // Family 1: y odd
    let max_a = isqrt(isqrt(n));
    for a in 2..=max_a {
        let a2 = a * a;
        let a4 = a2 * a2;
        let s = isqrt(8 * a4 + n);
        if s <= 3 * a2 {
            continue;
        }
        let rad = s - 3 * a2;
        let max_b = (a - 1).min(isqrt(rad)) as u64;
        if max_b == 0 {
            continue;
        }

        let c0 = ((a4 + a2) % m) as u64;
        let c1 = ((a * a2) % m) as u64;
        let c2 = ((6 * a2 - 1) % m) as u64;
        let c3 = (a % m) as u64;
        let c4 = 1u64;

        if a.is_multiple_of(2) {
            let term = sum_poly_coprime(max_b, [c0, c1, c2, c3, c4], a as usize, &divs, modulus);
            total = (total + term) % modulus;
        } else {
            let half = max_b / 2;
            if half > 0 {
                let coeffs = [
                    c0,
                    (2 * c1) % modulus,
                    (4 * c2) % modulus,
                    (8 * c3) % modulus,
                    (16 * c4) % modulus,
                ];
                let term = sum_poly_coprime(half, coeffs, a as usize, &divs, modulus);
                total = (total + term) % modulus;
            }
        }
    }

    // Family 2A: y even, u even
    let max_a = isqrt(isqrt(n / 16));
    for a in 1..=max_a {
        let a2 = a * a;
        let a4 = a2 * a2;
        if n <= 16 * a4 {
            continue;
        }
        let rem = (n - 16 * a4) / 4;
        if rem == 0 {
            continue;
        }
        let max_b = isqrt(2 * a2 - 1).min(isqrt(isqrt(rem))) as u64;
        if max_b == 0 {
            continue;
        }

        let c0 = ((20 * a4) % m) as u64;
        let c1 = ((4 * a) % m) as u64;
        let c4 = 3u64;

        if a.is_multiple_of(2) {
            let term = sum_poly_coprime(max_b, [c0, c1, 0, 0, c4], a as usize, &divs, modulus);
            total = (total + term) % modulus;
        } else {
            let term_all = sum_poly_coprime(max_b, [c0, c1, 0, 0, c4], a as usize, &divs, modulus);
            let half = max_b / 2;
            let term_even = if half > 0 {
                let coeffs = [c0, (2 * c1) % modulus, 0, 0, (16 * c4) % modulus];
                sum_poly_coprime(half, coeffs, a as usize, &divs, modulus)
            } else {
                0
            };
            total = (total + term_all + modulus - term_even) % modulus;
        }
    }

    // Family 2B: y even, v even
    let max_a = isqrt(isqrt(n / 4));
    for a in (1..=max_a).step_by(2) {
        let a2 = a * a;
        let a4 = a2 * a2;
        if n <= 4 * a4 {
            continue;
        }
        let rem = (n - 4 * a4) / 16;
        if rem == 0 {
            continue;
        }
        let max_b = isqrt((a2 - 1) / 2).min(isqrt(isqrt(rem))) as u64;
        if max_b == 0 {
            continue;
        }

        let c0 = ((5 * a4) % m) as u64;
        let c1 = ((4 * a) % m) as u64;
        let c4 = 12u64;

        let term = sum_poly_coprime(max_b, [c0, c1, 0, 0, c4], a as usize, &divs, modulus);
        total = (total + term) % modulus;
    }

    total % modulus
}

pub fn solve_default() -> String {
    timeit("PE0764", || compute_s(DEFAULT_LIMIT, DEFAULT_MOD)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(81, compute_s(100, DEFAULT_MOD));
        assert_eq!(112_851, compute_s(10_000, DEFAULT_MOD));
        assert_eq!(248_876_211, compute_s(10_000_000, DEFAULT_MOD));
    }

    #[test]
    fn test_solution() {
        assert_eq!("255228881", solve_default());
    }
}
