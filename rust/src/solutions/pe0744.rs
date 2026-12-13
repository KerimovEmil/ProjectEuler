use crate::util::timeit;

const DEFAULT_N: u64 = 100_000_000_000;
const DEFAULT_P_NUM: u64 = 4_999;
const DEFAULT_P_DEN: u64 = 10_000;

fn format_rational_10(num: u128, den: u128) -> String {
    const SCALE: u128 = 10_000_000_000;
    let scaled = num * SCALE;
    let mut q = scaled / den;
    let r = scaled % den;
    if r * 2 >= den {
        q += 1;
    }
    let int_part = q / SCALE;
    let frac_part = q % SCALE;
    format!("{int_part}.{frac_part:010}")
}

/// Computes f(n, p_num / p_den) rounded to 10 decimal places.
pub fn compute_f(n: u64, p_num: u64, p_den: u64) -> String {
    let p = p_num as f64 / p_den as f64;
    let q = 1.0 - p;
    let mu = 2.0 * (n as f64) * p;
    let sigma_sq = 2.0 * (n as f64) * p * q;
    let z = if sigma_sq > 0.0 {
        (n as f64 - mu) / sigma_sq.sqrt()
    } else {
        0.0
    };

    if n > 20_000 && z > 40.0 {
        // Viewers win with probability 1 to machine precision:
        // f(n, p) = 1 - n / (q * (2n + 1))
        let n128 = u128::from(n);
        let q_num = u128::from(p_den - p_num);
        let p_den128 = u128::from(p_den);
        let den = q_num * (2 * n128 + 1);
        let num = den - n128 * p_den128;
        return format_rational_10(num, den);
    }

    if n > 20_000 && z < -40.0 {
        // Experts win with probability 1 to machine precision:
        // f(n, p) = 1 - n / (p * (2n + 1))
        let n128 = u128::from(n);
        let p_num128 = u128::from(p_num);
        let p_den128 = u128::from(p_den);
        let den = p_num128 * (2 * n128 + 1);
        let num = den - n128 * p_den128;
        return format_rational_10(num, den);
    }

    // Exact summation in log-space to prevent underflow for moderate n
    let ln_p = p.ln();
    let ln_q = q.ln();
    let mut ln_t1 = (n as f64) * ln_p;
    let mut ln_t2 = (n as f64) * ln_q;
    let mut total_k = 0.0_f64;

    for m in 0..n {
        let k = (n + m) as f64;
        total_k += (ln_t1.exp() + ln_t2.exp()) * k;
        if m + 1 < n {
            let ln_ratio = ((n + m) as f64 / (m + 1) as f64).ln();
            ln_t1 += ln_ratio + ln_q;
            ln_t2 += ln_ratio + ln_p;
        }
    }

    let res = 1.0 - total_k / (2 * n + 1) as f64;
    format!("{res:.10}")
}

pub fn solve_default() -> String {
    timeit("PE0744", || {
        compute_f(DEFAULT_N, DEFAULT_P_NUM, DEFAULT_P_DEN)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!("0.2851562500", compute_f(6, 1, 2));
        assert_eq!("0.2330040743", compute_f(10, 3, 7));
        assert_eq!("0.2857499982", compute_f(10_000, 3, 10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("0.0001999600", solve_default());
    }
}
