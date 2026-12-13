use crate::util::timeit;

fn s(r: f64) -> f64 {
    // (4700 * r^5000 + 300) / (r - 1) + (1 - r^5000) / (r - 1)^2 = 200,000,000,000
    let r_5000 = r.powi(5000);
    let r_1 = r - 1.0;
    (4700.0 * r_5000 + 300.0) / r_1 + (1.0 - r_5000) / (r_1 * r_1)
}

pub fn solve(limit: i64, num_iter: usize, low: f64, high: f64, precision: usize) -> String {
    let target = -(limit as f64) / 3.0;
    let mut lo = low;
    let mut hi = high;
    let mut r = (lo + hi) / 2.0;

    for _ in 0..num_iter {
        r = (lo + hi) / 2.0;
        if s(r) > target {
            hi = r;
        } else {
            lo = r;
        }
    }

    format!("{r:.precision$}")
}

pub fn solve_default() -> String {
    timeit("PE0235", || solve(-600_000_000_000, 40, 1.0, 1.1, 12))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("1.002322108633", solve_default());
    }
}
