use crate::util::timeit;

fn compute_s(n: u64, m: u64, step: u64) -> f64 {
    let k_max = (n - m) / step + 1;
    let denom: Vec<f64> = (0..(m - 1)).map(|j| (n - 1 - j) as f64).collect();

    let mut sum = 0.0_f64;
    for k in 1..=k_max {
        let delta = (step * (k - 1)) as f64;
        let mut log_ratio = 0.0_f64;
        let mut valid = true;

        for &d in &denom {
            let ratio = delta / d;
            if ratio >= 1.0 {
                valid = false;
                break;
            }
            log_ratio += (-ratio).ln_1p();
        }

        if !valid || log_ratio <= -60.0 {
            break;
        }
        sum += log_ratio.exp();
    }
    sum
}

pub fn expected_second_shortest(n: u64, m: u64) -> f64 {
    if m == 1 {
        return n as f64;
    }
    let s1 = compute_s(n, m, m - 1);
    let s2 = compute_s(n, m, m);
    (m as f64) * s1 - ((m - 1) as f64) * s2
}

pub fn solve(n: u64, m: u64) -> String {
    format!("{:.5}", expected_second_shortest(n, m))
}

pub fn solve_default() -> String {
    timeit("PE0398", || solve(10_000_000, 100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert!((expected_second_shortest(3, 2) - 2.0).abs() < 1e-5);
        assert!((expected_second_shortest(8, 3) - 16.0 / 7.0).abs() < 1e-5);
    }

    #[test]
    fn test_solution() {
        assert_eq!("2010.59096", solve_default());
    }
}
