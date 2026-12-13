//! PROBLEM
//!
//! A positive integer is called square root smooth if all of its prime factors are strictly less than its square root.
//! Including the number 1, there are 29 square root smooth numbers not exceeding 100.
//!
//! How many square root smooth numbers are there not exceeding 10000000000?
//!
//! ANSWER: 2811077773

pub fn solve(n: u64) -> u64 {
    let sq_rt_n = n.isqrt() as usize;

    let mut lo: Vec<i64> = (0..=sq_rt_n).map(|i| i as i64 - 1).collect();
    let mut hi = vec![0i64; sq_rt_n + 1];
    for (i, slot) in hi.iter_mut().enumerate().skip(1) {
        *slot = (n / i as u64) as i64 - 1;
    }

    let mut tot = n as i64;
    for p in 2..=sq_rt_n {
        if lo[p] == lo[p - 1] {
            continue;
        }

        tot -= p as i64;

        let p_cnt = lo[p - 1];
        let q = (p as u64) * (p as u64);
        let end = sq_rt_n.min((n / q) as usize);
        for i in 1..=end {
            let d = (i as u64) * (p as u64);
            if d <= sq_rt_n as u64 {
                hi[i] -= hi[d as usize] - p_cnt;
            } else {
                hi[i] -= lo[(n / d) as usize] - p_cnt;
            }
        }
        if q <= sq_rt_n as u64 {
            for i in (q as usize..=sq_rt_n).rev() {
                lo[i] -= lo[i / p] - p_cnt;
            }
        }
    }

    for k in 1..sq_rt_n {
        tot -= (k as i64) * (hi[k] - hi[k + 1]);
    }

    tot -= (sq_rt_n as i64) * (hi[sq_rt_n] - lo[sq_rt_n]);
    tot as u64
}

pub fn solve_default() -> String {
    solve(10_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(29, solve(100));
        assert_eq!(26_613, solve(100_000));
        assert_eq!(268_172, solve(1_000_000));
        assert_eq!(2_719_288, solve(10_000_000));
        assert_eq!(27_531_694, solve(100_000_000));
        assert_eq!(278_418_003, solve(1_000_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("2811077773", solve_default());
    }
}
