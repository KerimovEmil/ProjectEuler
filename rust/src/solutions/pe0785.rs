use crate::util::{mobius_sieve, timeit};

const DEFAULT_N: i64 = 1_000_000_000;

#[inline]
fn isqrt_i64(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let mut x = (n as f64).sqrt() as i64;
    while (x + 1) * (x + 1) <= n {
        x += 1;
    }
    while x * x > n {
        x -= 1;
    }
    x
}

#[inline]
fn sum_poly_sq(n: i128) -> i128 {
    if n <= 0 {
        return 0;
    }
    n * (n + 1) * (2 * n + 1) / 6
}

#[inline]
fn sum_range(b1: i128, b2: i128) -> (i128, i128, i128) {
    if b1 > b2 {
        return (0, 0, 0);
    }
    let cnt = b2 - b1 + 1;
    let sum_b = (b1 + b2) * cnt / 2;
    let sum_b2 = if b1 >= 0 {
        sum_poly_sq(b2) - sum_poly_sq(b1 - 1)
    } else if b2 <= 0 {
        sum_poly_sq(-b1) - sum_poly_sq(-b2 - 1)
    } else {
        sum_poly_sq(b2) + sum_poly_sq(-b1)
    };
    (cnt, sum_b, sum_b2)
}

#[inline]
fn sum_ap(b1: i128, b2: i128, rem: i128, modulus: i128) -> (i128, i128, i128) {
    if b1 > b2 {
        return (0, 0, 0);
    }
    let j_min = (b1 - rem + modulus - 1).div_euclid(modulus);
    let j_max = (b2 - rem).div_euclid(modulus);
    if j_min > j_max {
        return (0, 0, 0);
    }
    let (cnt, sum_j, sum_j2) = sum_range(j_min, j_max);
    let sum_b = rem * cnt + modulus * sum_j;
    let sum_b2 = rem * rem * cnt + 2 * rem * modulus * sum_j + modulus * modulus * sum_j2;
    (cnt, sum_b, sum_b2)
}

fn compute_s(n: i64) -> i128 {
    let max_d = isqrt_i64(9 * n / 95);
    if max_d < 1 {
        return 0;
    }

    let mu = mobius_sieve(max_d as usize);
    let mut total_sum = 0i128;

    for d in 1..=max_d {
        let mu_d = mu[d as usize];
        if mu_d == 0 || d % 19 == 0 {
            continue;
        }

        let m = n / (d * d);
        let max_a = isqrt_i64(9 * m / 95);

        let mut d_sum = 0i128;
        for a in 1..=max_a {
            let min_b = (2 * a) / 3 + 1;
            let disc = a * a + 5 * m;
            let max_b = (isqrt_i64(disc) - 4 * a) / 5;
            if max_b < min_b {
                continue;
            }

            let min_b_128 = i128::from(min_b);
            let max_b_128 = i128::from(max_b);
            let a_128 = i128::from(a);

            let (cnt_all, sum_b_all, sum_b2_all) = sum_range(min_b_128, max_b_128);
            let rem = (7 * a_128) % 19;
            let (cnt_sub, sum_b_sub, sum_b2_sub) = sum_ap(min_b_128, max_b_128, rem, 19);

            let cnt = cnt_all - cnt_sub;
            let sum_b = sum_b_all - sum_b_sub;
            let sum_b2 = sum_b2_all - sum_b2_sub;

            let term = 8 * (a_128 * a_128 * cnt + a_128 * sum_b + sum_b2);
            d_sum += term;
        }

        let d_128 = i128::from(d);
        total_sum += i128::from(mu_d) * d_128 * d_128 * d_sum;
    }

    total_sum
}

pub fn solve(n: i64) -> i128 {
    timeit("PE0785", || compute_s(n))
}

pub fn solve_default() -> String {
    solve(DEFAULT_N).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(184, compute_s(100));
        assert_eq!(28_176, compute_s(1_000));
        assert_eq!(731_352, compute_s(5_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("29526986315080920", solve_default());
    }
}
