use num_bigint::BigUint;
use num_traits::{One, ToPrimitive, Zero};

use crate::util::timeit;

fn eq_error(f: f64, n: usize, ln_x: f64) -> f64 {
    ((1.0 + 2.0 * f) * (1.0 + 2.0 * f).ln() + 2.0 * (1.0 - f) * (1.0 - f).ln()
        - 3.0 * ln_x / (n as f64))
        .abs()
}

fn find_optimal_f(n: usize, ln_x: f64) -> f64 {
    let mut f_temp = (ln_x / (2.0 * (n as f64))).sqrt();
    let step = 0.01;
    let mut min_error = eq_error(f_temp, n, ln_x);

    loop {
        let error = eq_error(f_temp, n, ln_x);
        if error > min_error {
            return f_temp - step;
        }
        f_temp += step;
        if error < min_error {
            min_error = error;
        }
    }
}

fn get_h(f: f64, n: usize, ln_x: f64) -> usize {
    let h = (ln_x - (n as f64) * (1.0 - f).ln()) / ((1.0 + 2.0 * f) / (1.0 - f)).ln();
    (h as usize) + 1
}

fn get_final_probability(n: usize, min_h: usize, decimals: usize) -> String {
    let mut c = BigUint::one();
    let mut total = BigUint::zero();

    for h in 0..=n {
        if h >= min_h {
            total += &c;
        }
        if h < n {
            c = (&c * (n - h) as u64) / (h + 1) as u64;
        }
    }

    let denom = 2.0_f64.powi(n as i32);
    let p = total.to_f64().expect("total fits in f64") / denom;
    format!("{p:.decimals$}")
}

pub fn solve(n: usize, x: u64, decimals: usize) -> String {
    let ln_x = (x as f64).ln();
    let opt_f = find_optimal_f(n, ln_x);
    let min_h = get_h(opt_f, n, ln_x);
    get_final_probability(n, min_h, decimals)
}

pub fn solve_default() -> String {
    timeit("PE0267", || solve(1000, 1_000_000_000, 12))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("0.999992836187", solve_default());
    }
}
