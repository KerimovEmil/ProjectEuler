use crate::util::{gcd, timeit};

pub fn expected_area(n: usize) -> f64 {
    let p = 1.0 / (n + 1) as f64;
    let q = 1.0 - p;
    let max_pow = (n + 1) * (n + 1);
    let q_pow: Vec<f64> = (0..=max_pow).map(|e| q.powi(e as i32)).collect();

    let cx = n as f64 / 2.0;
    let cy = n as f64 / 2.0;
    let mut total_expected_twice_area = 0.0;

    // Horizontal edges: dy == 0, dx > 0
    for y in 0..=n {
        let y_minus_cy = y as f64 - cy;
        for dx in 1..=n {
            let count_x = (n + 1 - dx) as f64;
            let excluded = y * (n + 1) + (n - dx);
            let prob = p * p * q_pow[excluded];
            let cross = -(dx as f64) * y_minus_cy;
            total_expected_twice_area += count_x * prob * cross;
        }
    }

    // Weight table for line segments with M lattice points
    let mut w_table = vec![0.0; n + 2];
    for (m, w_entry) in w_table.iter_mut().enumerate().skip(2) {
        let mut s = 0.0;
        for k in 1..m {
            s += ((m - k) * k) as f64 * q_pow[m - 1 - k];
        }
        *w_entry = p * p * s;
    }

    let mut counts: Vec<usize> = Vec::new();
    for ux in 1..=n {
        for uy in 1..=n {
            if gcd(ux as u64, uy as u64) != 1 {
                continue;
            }
            let offset = n * ux;
            let size = n * (ux + uy) + 1;
            counts.clear();
            counts.resize(size, 0);

            // Starting points with x0 < ux and 0 <= y0 <= n
            for x0 in 0..ux {
                let step_x = (n - x0) / ux;
                let x0_uy = x0 * uy;
                for y0 in 0..=n {
                    let idx = x0_uy + (n - y0) * ux;
                    let m = step_x.min((n - y0) / uy) + 1;
                    counts[idx] = m;
                }
            }

            // Starting points with y0 < uy and ux <= x0 <= n
            for x0 in ux..=n {
                let step_x = (n - x0) / ux;
                let x0_uy = x0 * uy;
                for y0 in 0..uy {
                    let idx = x0_uy + (n - y0) * ux;
                    let m = step_x.min((n - y0) / uy) + 1;
                    counts[idx] = m;
                }
            }

            // Suffix sum of counts: points strictly to the right of the line
            let center_shift = offset as f64 + (cx * uy as f64 - cy * ux as f64);
            let mut below = 0usize;
            for idx in (0..size).rev() {
                let m = counts[idx];
                if m >= 2 {
                    let c_val = idx as f64 - center_shift;
                    total_expected_twice_area += w_table[m] * q_pow[below] * c_val;
                }
                below += m;
            }
        }
    }

    2.0 * total_expected_twice_area
}

pub fn solve(n: usize) -> String {
    let ans = timeit("pe0514", || expected_area(n));
    format!("{ans:.5}")
}

pub fn solve_default() -> String {
    solve(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!("0.18750", format!("{:.5}", expected_area(1)));
        assert_eq!("0.94335", format!("{:.5}", expected_area(2)));
        assert_eq!("55.03013", format!("{:.5}", expected_area(10)));
    }

    #[test]
    fn test_solution() {
        assert_eq!("8986.86698", solve_default());
    }
}
