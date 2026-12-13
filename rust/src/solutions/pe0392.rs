use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

use crate::util::timeit;

pub fn compute_min_area(n: usize) -> f64 {
    let k = n / 2;
    let half = k / 2;
    let is_k_odd = k % 2 == 1;
    let mid_idx = k.div_ceil(2);
    let target_steps = if is_k_odd { mid_idx } else { half };

    let mut low = 0.0_f64;
    let mut high = FRAC_PI_2;

    for _ in 0..120 {
        let mid = (low + high) / 2.0;
        let mut thetas = Vec::with_capacity(target_steps + 2);
        thetas.push(0.0);
        thetas.push(mid);
        let mut valid = true;

        for i in 1..=target_steps {
            let num = thetas[i].cos() * thetas[i - 1].cos() - (2.0 * thetas[i]).cos();
            let den = thetas[i].sin();
            if den == 0.0 {
                valid = false;
                break;
            }
            let s_next = num / den;
            if !(-1.0..=1.0).contains(&s_next) {
                valid = false;
                break;
            }
            thetas.push(s_next.asin());
        }

        if !valid {
            high = mid;
            continue;
        }

        if is_k_odd {
            if thetas[mid_idx] > FRAC_PI_4 {
                high = mid;
            } else {
                low = mid;
            }
        } else if thetas[half] + thetas[half + 1] > FRAC_PI_2 {
            high = mid;
        } else {
            low = mid;
        }
    }

    // Reconstruct full sequence
    let mut thetas = Vec::with_capacity(target_steps + 2);
    thetas.push(0.0);
    thetas.push(low);
    for i in 1..=target_steps {
        let num = thetas[i].cos() * thetas[i - 1].cos() - (2.0 * thetas[i]).cos();
        let den = thetas[i].sin();
        thetas.push((num / den).asin());
    }

    let mut full_thetas = vec![0.0_f64; k + 2];
    for i in 0..=target_steps {
        full_thetas[i] = thetas[i];
        full_thetas[k + 1 - i] = FRAC_PI_2 - thetas[i];
    }

    let mut area_q1 = 0.0_f64;
    for i in 0..=k {
        area_q1 += (full_thetas[i + 1].sin() - full_thetas[i].sin()) * full_thetas[i].cos();
    }

    4.0 * area_q1
}

pub fn solve(n: usize) -> String {
    format!("{:.10}", compute_min_area(n))
}

pub fn solve_default() -> String {
    timeit("PE0392", || solve(400))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!("3.3469640797", solve(10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("3.1486734435", solve_default());
    }
}
