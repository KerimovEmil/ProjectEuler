//! PROBLEM
//!
//! For a non-negative integer k, define
//! E_{k}(q) = sum_{n=1}^{inf} sigma_{k}(n) q^n
//! where sigma_{k}(n) is the sum of the k-th powers of the positive divisors of n.
//!
//! It can be shown that, for every k, the series E_{k}(q) converges for any 0<q<1.
//!
//! For example,
//! E_{1}(1 - 2^-4) = 3.872155809243e2
//! E_{3}(1 - 2^-8) = 2.767385314772e10
//! E_{7}(1 - 2^-15) = 6.725803486744e39
//!
//! All the above values are given in scientific notation rounded to twelve digits after the decimal point.
//!
//! Find the value of E_{15}(1 - 2^-25).
//!
//! Give the answer in scientific notation rounded to twelve digits after the decimal point.
//!
//! ANSWER: 3.376792776502e132

use std::f64::consts::PI;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::ToPrimitive;

fn bernoulli(n: usize) -> BigRational {
    if n == 0 {
        return BigRational::from_integer(BigInt::from(1));
    }
    if n == 1 {
        return BigRational::new(BigInt::from(1), BigInt::from(2));
    }
    if !n.is_multiple_of(2) {
        return BigRational::from_integer(BigInt::from(0));
    }

    let mut ls = vec![BigRational::from_integer(BigInt::from(0)); n + 1];
    for m in 0..=n {
        ls[m] = BigRational::new(BigInt::from(1), BigInt::from(m + 1));
        for j in (1..=m).rev() {
            let diff = &ls[j - 1] - &ls[j];
            ls[j - 1] = diff * BigRational::from_integer(BigInt::from(j));
        }
    }
    ls[0].clone()
}

fn factorial_f64(n: usize) -> f64 {
    let mut res = 1.0;
    for i in 2..=n {
        res *= i as f64;
    }
    res
}

fn zeta(n: usize) -> f64 {
    assert!(n.is_multiple_of(2) && n > 0);
    let sign = if (n / 2 + 1).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let two_pi = 2.0 * PI;
    let b = bernoulli(n).to_f64().expect("Bernoulli number fits in f64");
    sign * b * two_pi.powi(n as i32) / (2.0 * factorial_f64(n))
}

fn format_py_sci_12(value: f64) -> String {
    let s = format!("{value:.12e}");
    let (mantissa, exp_str) = s.split_once('e').expect("scientific format contains 'e'");
    let exp: i32 = exp_str.parse().expect("valid exponent");
    if exp >= 0 {
        format!("{mantissa}e+{exp:02}")
    } else {
        format!("{mantissa}e-{:02}", -exp)
    }
}

pub fn solve(k: usize, q: f64) -> String {
    let value = zeta(k + 1) * factorial_f64(k) / q.ln().powi((k + 1) as i32);
    format_py_sci_12(value)
}

pub fn solve_default() -> String {
    solve(15, 1.0 - 2.0_f64.powi(-25))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("3.376792776502e+132", solve_default());
    }
}
