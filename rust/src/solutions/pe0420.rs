use crate::util::{gcd, timeit};

fn num_divisors_sieve(limit: usize) -> Vec<u32> {
    let mut d = vec![0u32; limit + 1];
    for i in 1..=limit {
        for j in (i..=limit).step_by(i) {
            d[j] += 1;
        }
    }
    d
}

pub fn solve(n: u64) -> u64 {
    let max_u = ((2 * n) as f64 / 5.0).sqrt() as usize + 2;
    let max_k = (max_u / 2) * (max_u / 2) + 10;
    let d = num_divisors_sieve(max_k);

    let mut pref: Vec<Vec<u64>> = vec![Vec::new(); max_u + 1];
    for u in 2..=max_u {
        let mut p_arr = vec![0u64; u];
        let mut cur = 0u64;
        for p in 1..u {
            cur += u64::from(d[p * (u - p)]);
            p_arr[p] = cur;
        }
        pref[u] = p_arr;
    }

    let two_n = 2 * n;
    let mut ans = 0u64;
    for (u, pref_u) in pref.iter().enumerate().take(max_u + 1).skip(2) {
        let u64_val = u as u64;
        let u2 = u64_val * u64_val;
        let lim_xy = two_n / u2;
        let max_x = lim_xy.isqrt() + 1;

        let is_u_odd = !u.is_multiple_of(2);
        let step_y = if is_u_odd { 2u64 } else { 1u64 };

        for x in 2..max_x {
            let x2 = x * x;
            if u2 * x2 >= two_n {
                break;
            }
            if is_u_odd && x.is_multiple_of(2) {
                continue;
            }

            let y_max = (x - 1).min((lim_xy - x2).isqrt());
            let mut y = 1u64;
            while y <= y_max {
                if u2 * (x2 + y * y) < two_n && gcd(x, y) == 1 {
                    let two_x = 2 * x;
                    let p_min = (u64_val * (x - y) + 2).div_ceil(two_x).max(1) as usize;
                    let p_max = ((u64_val * (x + y) - 2) / two_x).min(u64_val - 1) as usize;
                    if p_min <= p_max {
                        ans += pref_u[p_max] - pref_u[p_min - 1];
                    }
                }
                y += step_y;
            }
        }
    }

    ans
}

pub fn solve_default() -> String {
    timeit("PE0420", || solve(10_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() {
        assert_eq!(7, solve(50));
        assert_eq!(1019, solve(1_000));
        assert_eq!(16021, solve(7_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("145159332", solve_default());
    }
}
