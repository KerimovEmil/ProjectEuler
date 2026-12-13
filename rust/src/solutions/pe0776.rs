use std::cmp::Ordering;

use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Zero};

use crate::util::timeit;

const DEFAULT_N: u64 = 1_234_567_890_123_456_789;

fn compute_f_rational(n: u64) -> BigRational {
    let digits: Vec<usize> = n.to_string().bytes().map(|b| (b - b'0') as usize).collect();
    let max_s = 9 * digits.len();

    // dp_eq[s] = (count, sum_val) for prefixes equal to prefix of n with digit sum s
    // dp_less[s] = (count, sum_val) for prefixes strictly less than prefix of n with digit sum s
    let mut dp_eq = vec![(0u128, 0u128); max_s + 1];
    let mut dp_less = vec![(0u128, 0u128); max_s + 1];
    dp_eq[0] = (1, 0);

    let mut cur_max_s = 0usize;
    for limit_digit in digits {
        let next_max_s = cur_max_s + 9;
        let mut new_eq = vec![(0u128, 0u128); max_s + 1];
        let mut new_less = vec![(0u128, 0u128); max_s + 1];

        for s in 0..=cur_max_s {
            let (cnt_eq, val_eq) = dp_eq[s];
            if cnt_eq > 0 {
                for d in 0..=limit_digit {
                    let nxt_s = s + d;
                    let nxt_val = 10 * val_eq + (d as u128) * cnt_eq;
                    if d < limit_digit {
                        new_less[nxt_s].0 += cnt_eq;
                        new_less[nxt_s].1 += nxt_val;
                    } else {
                        new_eq[nxt_s].0 += cnt_eq;
                        new_eq[nxt_s].1 += nxt_val;
                    }
                }
            }

            let (cnt_less, val_less) = dp_less[s];
            if cnt_less > 0 {
                for d in 0..=9 {
                    let nxt_s = s + d;
                    let nxt_val = 10 * val_less + (d as u128) * cnt_less;
                    new_less[nxt_s].0 += cnt_less;
                    new_less[nxt_s].1 += nxt_val;
                }
            }
        }

        dp_eq = new_eq;
        dp_less = new_less;
        cur_max_s = next_max_s.min(max_s);
    }

    let mut total = BigRational::zero();
    for s in 1..=max_s {
        let sum_val = dp_eq[s].1 + dp_less[s].1;
        if sum_val > 0 {
            total += BigRational::new(BigInt::from(sum_val), BigInt::from(s));
        }
    }
    total
}

fn format_sci(val: &BigRational) -> String {
    let num = val.numer().to_biguint().expect("positive numerator");
    let den = val.denom().to_biguint().expect("positive denominator");

    let mut exp = 0usize;
    let mut ten_exp = BigUint::one();
    while &ten_exp * 10u32 * &den <= num {
        ten_exp *= 10u32;
        exp += 1;
    }

    let scale = BigUint::from(1_000_000_000_000u64); // 10^12
    let scaled_num = &num * &scale;
    let scaled_den = &den * &ten_exp;
    let (mut q, r) = scaled_num.div_rem(&scaled_den);

    let two_r = &r * 2u32;
    match two_r.cmp(&scaled_den) {
        Ordering::Greater => q += 1u32,
        Ordering::Equal => {
            if q.is_odd() {
                q += 1u32;
            }
        }
        Ordering::Less => {}
    }

    let overflow_limit = &scale * 10u32;
    if q == overflow_limit {
        q /= 10u32;
        exp += 1;
    }

    let digits = q.to_string();
    format!("{}.{}e{}", &digits[0..1], &digits[1..], exp)
}

fn compute_f_sci(n: u64) -> String {
    let val = compute_f_rational(n);
    format_sci(&val)
}

pub fn solve(n: u64) -> String {
    timeit("PE0776", || compute_f_sci(n))
}

pub fn solve_default() -> String {
    solve(DEFAULT_N)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(
            BigRational::from_integer(BigInt::from(19)),
            compute_f_rational(10)
        );
        assert_eq!("1.187764610390e3", compute_f_sci(123));
        assert_eq!("4.855801996238e6", compute_f_sci(12345));
    }

    #[test]
    fn test_solution() {
        assert_eq!("9.627509725002e33", solve_default());
    }
}
