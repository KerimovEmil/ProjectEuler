use num_bigint::BigUint;
use num_integer::Integer;
use num_traits::{One, Zero};

use crate::util::timeit;

const DEFAULT_ROUNDS: usize = 1_000;
const DEFAULT_TARGET: u64 = 1_000_000_000_000;
const DEFAULT_P_NUM: u32 = 3;
const DEFAULT_P_DEN: u32 = 5;
const DEFAULT_DIGITS: u32 = 10;

pub fn compute_max_prob(rounds: usize, target: u64, p_num: u32, p_den: u32, digits: u32) -> String {
    let q_num = p_den - p_num;
    let total_paths = BigUint::one() << rounds;
    let budget = total_paths / BigUint::from(target);

    let mut comb_n = Vec::with_capacity(rounds + 1);
    comb_n.push(BigUint::one());
    for k in 1..=rounds {
        let next = (&comb_n[k - 1] * BigUint::from(rounds - k + 1)) / BigUint::from(k);
        comb_n.push(next);
    }

    let mut suffix = vec![BigUint::zero(); rounds + 2];
    for k in (0..=rounds).rev() {
        suffix[k] = &suffix[k + 1] + &comb_n[k];
    }

    let mut k0 = 0usize;
    for k in (0..=rounds).rev() {
        if suffix[k] > budget && budget >= suffix[k + 1] {
            k0 = k;
            break;
        }
    }

    let rem = &budget - &suffix[k0 + 1];

    let mut pow_q = Vec::with_capacity(rounds + 1);
    let mut pow_p = Vec::with_capacity(rounds + 1);
    pow_q.push(BigUint::one());
    pow_p.push(BigUint::one());
    for i in 1..=rounds {
        pow_q.push(&pow_q[i - 1] * BigUint::from(q_num));
        pow_p.push(&pow_p[i - 1] * BigUint::from(p_num));
    }

    let mut num = BigUint::zero();
    for k in (k0 + 1)..=rounds {
        num += &comb_n[k] * &pow_p[k] * &pow_q[rounds - k];
    }
    if !rem.is_zero() {
        num += &rem * &pow_p[k0] * &pow_q[rounds - k0];
    }

    let den = BigUint::from(p_den).pow(rounds as u32);
    let scale = BigUint::from(10u32).pow(digits);
    let (mut q_val, r_val) = (num * &scale).div_rem(&den);
    if (&r_val << 1) >= den {
        q_val += 1u32;
    }

    let (int_part, frac_part) = q_val.div_rem(&scale);
    let width = digits as usize;
    let frac_str = frac_part.to_string();
    format!("{int_part}.{frac_str:0>width$}")
}

pub fn solve_default() -> String {
    timeit("PE0765", || {
        compute_max_prob(
            DEFAULT_ROUNDS,
            DEFAULT_TARGET,
            DEFAULT_P_NUM,
            DEFAULT_P_DEN,
            DEFAULT_DIGITS,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("0.2429251641", solve_default());
    }
}
