//! PROBLEM
//!
//! 2^7 = 128 is the first power of two whose leading digits are "12".
//! The next power of two whose leading digits are "12" is 2^80.
//!
//! Define p(L, n) to be the nth-smallest positive integer j such that the base 10 representation of 2^j begins with the
//! digits of L.
//! So p(12, 1) = 7 and p(12, 2) = 80.
//!
//! You are also given that p(123, 45) = 12710.
//!
//! Find p(123, 678910).
//!
//! ANSWER: 193060223

use num_bigint::BigUint;
use num_traits::Zero;

/// Computes `floor(scale * ln(p / q))` for `p > q > 0` using
/// `ln(p / q) = 2 * sum_{k>=0} ((p - q) / (p + q))^(2k + 1) / (2k + 1)`.
fn ln_ratio_scaled(p: u64, q: u64, scale: &BigUint) -> BigUint {
    let a = p - q;
    let b = p + q;
    let a2 = a * a;
    let b2 = b * b;

    let mut term = (scale * (2 * a)) / b;
    let mut sum = term.clone();
    let mut k = 1u64;
    loop {
        term = (&term * a2) / b2;
        let add = &term / (2 * k + 1);
        if add.is_zero() {
            break;
        }
        sum += add;
        k += 1;
    }
    sum
}

struct HighPrecConstants {
    scale: BigUint,
    log10_2: BigUint,
    lo: BigUint,
    hi: BigUint,
}

impl HighPrecConstants {
    fn new() -> Self {
        let scale = BigUint::from(10u32).pow(80);
        let ln_2 = ln_ratio_scaled(2, 1, &scale);
        let ln_5_4 = ln_ratio_scaled(5, 4, &scale);
        let ln_10 = &ln_2 * 3u32 + ln_5_4;
        let ln_123 = ln_ratio_scaled(123, 100, &scale);
        let ln_124 = ln_ratio_scaled(31, 25, &scale);

        let log10_2 = (&ln_2 * &scale) / &ln_10;
        let lo = (&ln_123 * &scale) / &ln_10;
        let hi = (&ln_124 * &scale) / &ln_10;

        Self {
            scale,
            log10_2,
            lo,
            hi,
        }
    }

    fn candidate_j(&self, m: u64) -> u64 {
        let num = &self.scale * m + &self.lo + &self.log10_2 - 1u32;
        let j = num / &self.log10_2;
        let digits = j.to_u64_digits();
        digits.first().copied().unwrap_or(0)
    }

    fn is_hit(&self, j: u64) -> bool {
        let frac = (&self.log10_2 * j) % &self.scale;
        frac >= self.lo && frac < self.hi
    }
}

pub fn solve(target_index: usize) -> u64 {
    const TOL: f64 = 1e-7;

    let hp = HighPrecConstants::new();
    let a = 2.0_f64.log10();
    let inv_a = 1.0 / a;
    let lo = 1.23_f64.log10();
    let hi = 1.24_f64.log10();
    let w = hi - lo;

    let mut found = 0usize;
    let mut m = 0u64;
    loop {
        let s = m as f64 + lo;
        let u = s * inv_a;
        let j = u.ceil();
        let r = j * a - s;
        let mut hit = r < w;
        if r < TOL || (r - w).abs() < TOL || (u - u.round()).abs() < TOL {
            hit = hp.is_hit(hp.candidate_j(m));
        }
        if hit {
            found += 1;
            if found == target_index {
                return hp.candidate_j(m);
            }
        }
        m += 1;
    }
}

pub fn solve_default() -> String {
    solve(678_910).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(12_710, solve(45));
    }

    #[test]
    fn test_solution() {
        assert_eq!("193060223", solve_default());
    }
}
