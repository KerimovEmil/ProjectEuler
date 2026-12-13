//! Project Euler Problem 486: Palindrome-containing strings.

use crate::util::{gcd, lcm, mod_pow, timeit};

/// Extended Euclidean algorithm returning `(x, y)` such that `a * x + b * y = gcd(a, b)`.
fn bezout(mut a: i128, mut b: i128) -> (i128, i128) {
    let (mut x, mut y) = (0i128, 1i128);
    let (mut last_x, mut last_y) = (1i128, 0i128);
    while b != 0 {
        let q = a / b;
        let r = a % b;
        a = b;
        b = r;
        let next_x = last_x - q * x;
        last_x = x;
        x = next_x;
        let next_y = last_y - q * y;
        last_y = y;
        y = next_y;
    }
    (last_x, last_y)
}

fn get_mod_equations(x: u64, v: u64, inv_100: u64, inv_v: u64) -> [Vec<u64>; 6] {
    const P: [i64; 6] = [1, 1, 1, 1, 0, -2];
    let mut sols: [Vec<u64>; 6] = std::array::from_fn(|_| Vec::with_capacity(v as usize));

    for a in 0..6u64 {
        let bucket = &mut sols[a as usize];
        for b in 0..v {
            let pow2 = mod_pow(2, 6 * b + a, x) as i64;
            let rhs = (pow2 - 100 * b as i64 - 16 * a as i64 + 56 + P[a as usize])
                .rem_euclid(x as i64) as u64;
            let r = (rhs * inv_100 % x * inv_v) % x;
            bucket.push(6 * v * r + 6 * b + a);
        }
    }
    sols
}

pub fn solve(d: u64) -> u64 {
    timeit("PE0486", || {
        // 87654321 = 9 * 1997 * 4877
        let dc_9 = get_mod_equations(9, 1, 1, 1);
        let dc_1997 = get_mod_equations(1997, 998, 1338, 1995);
        let dc_4877 = get_mod_equations(4877, 2438, 4243, 4875);

        let m1: u64 = 6 * 9;
        let m2: u64 = 6 * 998 * 1997;
        let m3: u64 = 6 * 2438 * 4877;

        let g12 = gcd(m1, m2);
        let m12 = lcm(m1, m2);
        let (x12, y12) = bezout(i128::from(m1), i128::from(m2));
        let scale1 = i128::from(m2 / g12) * y12;
        let scale2 = i128::from(m1 / g12) * x12;
        let m12_i128 = i128::from(m12);

        let g123 = gcd(m12, m3);
        let period = lcm(m12, m3);
        let (x123, y123) = bezout(i128::from(m12), i128::from(m3));
        let scale12 = i128::from(m3 / g123) * y123;
        let scale3 = i128::from(m12 / g123) * x123;
        let period_i128 = i128::from(period);

        let full_periods = d / period;
        let rem = d % period;

        let mut count_per_period = 0u64;
        let mut count_in_rem = 0u64;

        for a in 0..6 {
            // Combine s1 (mod m1) and s2 (mod m2); all elements in dc_9[a] and dc_1997[a]
            // already agree mod 6 = g12.
            let mut s12 = Vec::with_capacity(dc_9[a].len() * dc_1997[a].len());
            for &v1 in &dc_9[a] {
                for &v2 in &dc_1997[a] {
                    if v1 % g12 == v2 % g12 {
                        let root = (scale1 * i128::from(v1) + scale2 * i128::from(v2))
                            .rem_euclid(m12_i128) as u64;
                        s12.push(root);
                    }
                }
            }

            // Partition s12 and s3 by residue mod g123 (which is 12) and precompute modular terms.
            let g = g123 as usize;
            let mut buckets_12: Vec<Vec<u64>> = vec![Vec::new(); g];
            for &v in &s12 {
                let term = (scale12 * i128::from(v)).rem_euclid(period_i128) as u64;
                buckets_12[(v % g123) as usize].push(term);
            }

            let mut buckets_3: Vec<Vec<u64>> = vec![Vec::new(); g];
            for &v in &dc_4877[a] {
                let term = (scale3 * i128::from(v)).rem_euclid(period_i128) as u64;
                buckets_3[(v % g123) as usize].push(term);
            }

            for (b12, b3) in buckets_12.iter().zip(&buckets_3) {
                if b12.is_empty() || b3.is_empty() {
                    continue;
                }
                count_per_period += (b12.len() * b3.len()) as u64;
                for &t12 in b12 {
                    for &t3 in b3 {
                        let mut root = t12 + t3;
                        if root >= period {
                            root -= period;
                        }
                        if root <= rem {
                            count_in_rem += 1;
                        }
                    }
                }
            }
        }

        full_periods * count_per_period + count_in_rem
    })
}

pub fn solve_default() -> String {
    solve(1_000_000_000_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(1, solve(95_440_424));
        assert_eq!(11_365, solve(1_000_000_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("11408450515", solve_default());
    }
}
