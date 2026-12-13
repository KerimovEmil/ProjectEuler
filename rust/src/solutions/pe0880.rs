use crate::util::gcd;

fn isqrt(n: u64) -> u64 {
    let mut r = (n as f64).sqrt() as u64;
    while u128::from(r + 1) * u128::from(r + 1) <= u128::from(n) {
        r += 1;
    }
    while u128::from(r) * u128::from(r) > u128::from(n) {
        r -= 1;
    }
    r
}

fn icbrt(n: u64) -> u64 {
    if n <= 1 {
        return n;
    }
    let mut r = (n as f64).cbrt().round() as u64;
    while u128::from(r + 1).pow(3) <= u128::from(n) {
        r += 1;
    }
    while u128::from(r).pow(3) > u128::from(n) {
        r -= 1;
    }
    r
}

fn iroot4(n: u64) -> u64 {
    let mut r = isqrt(isqrt(n));
    while u128::from(r + 1).pow(4) <= u128::from(n) {
        r += 1;
    }
    while u128::from(r).pow(4) > u128::from(n) {
        r -= 1;
    }
    r
}

fn cube_free_table(limit: usize) -> Vec<usize> {
    let mut spf: Vec<usize> = (0..=limit).collect();
    let root = isqrt(limit as u64) as usize;
    for p in 2..=root {
        if spf[p] != p {
            continue;
        }
        let mut m = p * p;
        while m <= limit {
            if spf[m] == m {
                spf[m] = p;
            }
            m += p;
        }
    }

    let mut cf = vec![1usize; limit + 1];
    for n in 2..=limit {
        let p = spf[n];
        let mut m = n / p;
        let mut e = 1usize;
        while m.is_multiple_of(p) {
            m /= p;
            e += 1;
        }
        cf[n] = match e % 3 {
            0 => cf[m],
            1 => cf[m] * p,
            _ => cf[m] * p * p,
        };
    }
    cf
}

fn sumsq(k: u64) -> u128 {
    let k = u128::from(k);
    k * (k + 1) * (2 * k + 1) / 6
}

pub fn solve(n: u64, modulus: u64) -> u64 {
    let b_limit = iroot4(4 * n);

    let max_odd_a = icbrt(n).saturating_sub(1) / 4;
    let max_even_a = icbrt(n / 4).saturating_sub(1) / 2;
    let cf_limit = (4 * max_odd_a).max(max_even_a).max(2 * b_limit) as usize;
    let cf = cube_free_table(cf_limit);
    let mut cf4 = vec![0usize; max_odd_a as usize + 1];
    for (a, slot) in cf4.iter_mut().enumerate().skip(1) {
        *slot = cf[4 * a];
    }

    let m = u128::from(modulus);
    let n128 = u128::from(n);
    let mut total = 0u128;

    // Branch 1: Odd b
    let mut b = 1u64;
    while b <= b_limit {
        let a_limit = icbrt(n / b).saturating_sub(b) / 4;
        let cf_b = cf[b as usize];
        let b128 = u128::from(b);
        let b_i128 = i128::from(b);

        for a in 1..=a_limit {
            if gcd(a, b) != 1 || cf_b == cf4[a as usize] {
                continue;
            }

            let a128 = u128::from(a);
            let x_base = b128 + 4 * a128;
            let x = b128 * x_base * x_base * x_base;
            let y_base = i128::from(a) - 2 * b_i128;
            let y_abs = (4 * i128::from(a) * y_base * y_base * y_base).unsigned_abs();
            let max_coord = x.max(y_abs);
            if max_coord > n128 {
                continue;
            }

            let tmax = isqrt((n128 / max_coord) as u64);
            let term = ((x + y_abs) % m) * (sumsq(tmax) % m) % m;
            total = (total + term) % m;
        }
        b += 2;
    }

    // Branch 2: Even b (a must be odd for gcd(a, b) == 1)
    let mut b = 2u64;
    while b <= b_limit {
        let half_b = b / 2;
        let a_limit = icbrt(n / (2 * b)).saturating_sub(half_b) / 2;
        let cf_2b = cf[(2 * b) as usize];
        let b128 = u128::from(b);
        let half_b128 = u128::from(half_b);
        let b_i128 = i128::from(b);

        let mut a = 1u64;
        while a <= a_limit {
            if gcd(a, b) != 1 || cf_2b == cf[a as usize] {
                a += 2;
                continue;
            }

            let a128 = u128::from(a);
            let x_base = half_b128 + 2 * a128;
            let x = 2 * b128 * x_base * x_base * x_base;
            let y_base = i128::from(a) - 2 * b_i128;
            let y_abs = (i128::from(a) * y_base * y_base * y_base).unsigned_abs();
            let max_coord = x.max(y_abs);
            if max_coord > n128 {
                a += 2;
                continue;
            }

            let tmax = isqrt((n128 / max_coord) as u64);
            let term = ((x + y_abs) % m) * (sumsq(tmax) % m) % m;
            total = (total + term) % m;
            a += 2;
        }
        b += 2;
    }

    total as u64
}

pub fn solve_default() -> String {
    let modulus = 1031u64.pow(3) + 2;
    solve(10u64.pow(15), modulus).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        let modulus = 1031u64.pow(3) + 2;
        assert_eq!(2535, solve(1_000, modulus));
        assert_eq!(192635, solve(10_000, modulus));
        assert_eq!(9899943, solve(100_000, modulus));
    }

    #[test]
    fn test_solution() {
        assert_eq!("522095328", solve_default());
    }
}
