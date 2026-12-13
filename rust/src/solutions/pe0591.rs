use num_bigint::BigInt;
use num_traits::Signed;

use crate::util::timeit;

const PI_DIGITS: &[u8] =
    b"31415926535897932384626433832795028841971693993751058209749445923078164062862089986280348253421170679";
const SCALE_EXP: u32 = 100;

fn isqrt(n: u64) -> u64 {
    let mut x = (n as f64).sqrt() as u64;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

fn egcd(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 {
        (1, 0, a)
    } else {
        let (x, y, g) = egcd(b, a % b);
        (y, x - (a / b) * y, g)
    }
}

fn round_div_i128(a: i128, b: i128) -> i128 {
    if a >= 0 {
        (a + b / 2) / b
    } else {
        (a - b / 2) / b
    }
}

fn round_pi_mul(pi_scaled: &BigInt, half_scale: &BigInt, scale: &BigInt, q: i128) -> i128 {
    let prod = pi_scaled * BigInt::from(q);
    let rounded = (prod + half_scale) / scale;
    rounded.try_into().expect("rounded pi * q fits within i128")
}

fn continued_fraction_sqrt(d: u64, max_terms: usize) -> Vec<i128> {
    let a0 = isqrt(d) as i128;
    let d_i = d as i128;
    let mut m = 0i128;
    let mut d_cur = 1i128;
    let mut a = a0;
    let mut terms = Vec::with_capacity(max_terms + 1);
    terms.push(a0);
    for _ in 0..max_terms {
        m = d_cur * a - m;
        d_cur = (d_i - m * m) / d_cur;
        a = (a0 + m) / d_cur;
        terms.push(a);
    }
    terms
}

pub fn bqa(d: u64, n_max: i128) -> (i128, i128) {
    let scale = BigInt::from(10u32).pow(SCALE_EXP);
    let half_scale = &scale / 2u32;
    let pi_scaled = BigInt::parse_bytes(PI_DIGITS, 10).expect("valid pi digits");
    let sqrt_d_scaled = (BigInt::from(d) * &scale * &scale).sqrt();

    let terms = continued_fraction_sqrt(d, 80);
    let (mut p0, mut p1) = (0i128, 1i128);
    let (mut q0, mut q1) = (1i128, 0i128);
    let (mut best_a, mut best_b) = (3i128, 0i128);
    let mut best_err = (BigInt::from(3) * &scale - &pi_scaled).abs();

    for &a_t in &terms {
        for c in 1..=a_t {
            let p = c * p1 + p0;
            let q = c * q1 + q0;
            if q == 0 {
                continue;
            }

            let n_val = round_pi_mul(&pi_scaled, &half_scale, &scale, q);
            let (x, y, g) = egcd(p, q);
            let (v0, u0, q_mod, p_mod) = if g != 1 {
                let p_g = p / g;
                let q_g = q / g;
                let n_val_g = round_pi_mul(&pi_scaled, &half_scale, &scale, q_g);
                let (x_g, y_g, _) = egcd(p_g, q_g);
                (n_val_g * x_g, -n_val_g * y_g, q_g, p_g)
            } else {
                (n_val * x, -n_val * y, q, p)
            };

            let k = round_div_i128(v0, q_mod);
            for dk in -3i128..=3 {
                let v = v0 - (k + dk) * q_mod;
                let u = u0 - (k + dk) * p_mod;
                let cand_a = -u;
                let cand_b = v;
                if cand_a.abs() <= n_max && cand_b.abs() <= n_max {
                    let err = (BigInt::from(cand_a) * &scale
                        + BigInt::from(cand_b) * &sqrt_d_scaled
                        - &pi_scaled)
                        .abs();
                    if err < best_err {
                        best_err = err;
                        best_a = cand_a;
                        best_b = cand_b;
                    }
                }
            }
        }

        let p = a_t * p1 + p0;
        let q = a_t * q1 + q0;
        p0 = p1;
        p1 = p;
        q0 = q1;
        q1 = q;
        if q > 10 * n_max {
            break;
        }
    }

    (best_a, best_b)
}

pub fn solve(n_max: i128, max_d: u64) -> i128 {
    let mut total = 0i128;
    for d in 2..max_d {
        let r = isqrt(d);
        if r * r == d {
            continue;
        }
        let (a, _) = bqa(d, n_max);
        total += a.abs();
    }
    total
}

pub fn solve_default() -> String {
    timeit("PE0591", || solve(10_000_000_000_000, 100)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!((6, -2), bqa(2, 10));
        assert_eq!((-55, 26), bqa(5, 100));
        assert_eq!((560_323, -211_781), bqa(7, 1_000_000));
        assert_eq!(-6_188_084_046_055, bqa(2, 10_000_000_000_000).0);
    }

    #[test]
    fn test_solution() {
        assert_eq!("526007984625966", solve_default());
    }
}
