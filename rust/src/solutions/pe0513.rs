//! Project Euler Problem 513: Integral median.

use crate::util::timeit;

fn count_triangles(n: usize) -> u64 {
    let half_k = n / 2;
    let two_k = (2 * half_k) as i64;
    let mut total = 0u64;

    let mut odd_pf: Vec<Vec<usize>> = vec![Vec::new(); half_k + 1];
    for p in (3..=half_k).step_by(2) {
        if odd_pf[p].is_empty() {
            for m in (p..=half_k).step_by(p) {
                odd_pf[m].push(p);
            }
        }
    }

    let mut mask: Vec<bool> = Vec::new();
    let mut ys: Vec<i64> = Vec::new();

    // Case 1: s and y both odd, 1 <= y < s <= half_k, gcd(s, y) = 1.
    for s in (3..=half_k).step_by(2) {
        let s_u64 = s as u64;
        let sqrt_3s2 = (3 * s_u64 * s_u64).isqrt() as usize;
        let mut y_min = (2 * s).saturating_sub(sqrt_3s2).max(1);
        if y_min & 1 == 0 {
            y_min += 1;
        }
        let y_max = (s - 2).min((2 * half_k - s) / 3);
        if y_min > y_max {
            continue;
        }

        let length = (y_max - y_min) / 2 + 1;
        mask.clear();
        mask.resize(length, true);
        for &p in &odd_pf[s] {
            let rem = y_min % p;
            let mut first = if rem == 0 { y_min } else { y_min + (p - rem) };
            if first & 1 == 0 {
                first += p;
            }
            if first <= y_max {
                let mut idx = (first - y_min) / 2;
                while idx < length {
                    mask[idx] = false;
                    idx += p;
                }
            }
        }

        ys.clear();
        for (i, &keep) in mask.iter().enumerate() {
            if keep {
                ys.push((y_min + 2 * i) as i64);
            }
        }
        if ys.is_empty() {
            continue;
        }

        let s_i64 = s as i64;
        let y0 = ys[0];
        let r_max = (half_k as i64 / s_i64).min((two_k - 2 * y0) / (s_i64 + y0));

        for r in 1..=r_max {
            let rs = r * s_i64;
            let rem_num = two_k - rs;
            let r_parity = r & 1;
            for &y in &ys {
                let mut x_lo = (rs + y - 1) / y;
                let x_hi = (rem_num / y).min((r * (3 * s_i64 - y)) / (s_i64 - y));
                x_lo += (x_lo & 1) ^ r_parity;
                if x_hi >= x_lo {
                    total += ((x_hi - x_lo) / 2 + 1) as u64;
                }
            }
        }
    }

    // Case 2: s and y have opposite parity, r = 2 * r1, x = 2 * x1.
    let quarter_k = half_k / 2;
    let half_k_i64 = half_k as i64;
    for (s, pf_s) in odd_pf.iter().enumerate().take(quarter_k + 1).skip(2) {
        let s_u64 = s as u64;
        let sqrt_3s2 = (3 * s_u64 * s_u64).isqrt() as usize;
        let mut y_min = (2 * s).saturating_sub(sqrt_3s2).max(1);
        if (y_min & 1) == (s & 1) {
            y_min += 1;
        }
        let y_max = (s - 1).min((half_k - s) / 2);
        if y_min > y_max {
            continue;
        }

        let length = (y_max - y_min) / 2 + 1;
        mask.clear();
        mask.resize(length, true);
        let y_min_parity = y_min & 1;
        for &p in pf_s {
            let rem = y_min % p;
            let mut first = if rem == 0 { y_min } else { y_min + (p - rem) };
            if (first & 1) != y_min_parity {
                first += p;
            }
            if first <= y_max {
                let mut idx = (first - y_min) / 2;
                while idx < length {
                    mask[idx] = false;
                    idx += p;
                }
            }
        }

        ys.clear();
        for (i, &keep) in mask.iter().enumerate() {
            if keep {
                ys.push((y_min + 2 * i) as i64);
            }
        }
        if ys.is_empty() {
            continue;
        }

        let s_i64 = s as i64;
        let y0 = ys[0];
        let r1_max = (quarter_k as i64 / s_i64).min((half_k_i64 - y0) / (s_i64 + y0));

        for r1 in 1..=r1_max {
            let rs = r1 * s_i64;
            let rem_num = half_k_i64 - rs;
            for &y in &ys {
                let x1_lo = (rs + y - 1) / y;
                let x1_hi = (rem_num / y).min((r1 * (3 * s_i64 - y)) / (s_i64 - y));
                if x1_hi >= x1_lo {
                    total += (x1_hi - x1_lo + 1) as u64;
                }
            }
        }
    }

    total
}

pub fn solve(n: usize) -> u64 {
    timeit("PE0513", || count_triangles(n))
}

pub fn solve_default() -> String {
    solve(100_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(3, count_triangles(10));
        assert_eq!(165, count_triangles(50));
    }

    #[test]
    fn test_solution() {
        assert_eq!("2925619196", solve_default());
    }
}
