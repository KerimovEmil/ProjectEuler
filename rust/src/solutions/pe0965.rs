use crate::util::mobius_sieve;

fn fsum(values: &[f64]) -> f64 {
    let mut partials: Vec<f64> = Vec::new();
    for &x_init in values {
        let mut x = x_init;
        let mut i = 0;
        for j in 0..partials.len() {
            let mut y = partials[j];
            if x.abs() < y.abs() {
                std::mem::swap(&mut x, &mut y);
            }
            let hi = x + y;
            let lo = y - (hi - x);
            if lo != 0.0 {
                partials[i] = lo;
                i += 1;
            }
            x = hi;
        }
        partials.truncate(i);
        partials.push(x);
    }
    partials.into_iter().sum()
}

pub fn compute_f_mobius(n: usize) -> f64 {
    if n == 1 {
        return 0.5;
    }

    let mu = mobius_sieve(n);

    let mut inv = vec![0.0f64; n + 1];
    let mut inv2 = vec![0.0f64; n + 1];
    for x in 1..=n {
        let xf = x as f64;
        inv[x] = inv[x - 1] + 1.0 / xf;
        inv2[x] = inv2[x - 1] + 1.0 / (xf * xf);
    }

    let mut terms = Vec::new();
    for (d, &mu_d) in mu.iter().enumerate().take(n + 1).skip(1) {
        if mu_d == 0 {
            continue;
        }
        let df = d as f64;
        let d_factor = f64::from(mu_d) / (2.0 * df * df * df);
        let lim = n / d;

        for y in 2..=lim {
            let x_min = (lim + 1).saturating_sub(y).max(1);
            let x_max = y - 1;
            if x_min > x_max {
                continue;
            }

            let sum_inv2 = inv2[x_max] - inv2[x_min - 1];
            let sum_inv1 = inv[x_max] - inv[x_min - 1];
            let yf = y as f64;
            let val = sum_inv2 / yf + sum_inv1 / (yf * yf);
            terms.push(d_factor * val);
        }
    }

    fsum(&terms)
}

pub fn solve(n: usize) -> String {
    format!("{:.13}", compute_f_mobius(n))
}

pub fn solve_default() -> String {
    solve(10_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert!((compute_f_mobius(1) - 0.5).abs() < 1e-10);
        assert!((compute_f_mobius(4) - 0.25).abs() < 1e-10);
        assert!((compute_f_mobius(10) - 19.0 / 144.0).abs() < 1e-10);
    }

    #[test]
    fn test_solution() {
        assert_eq!("0.0003452201133", solve_default());
    }
}
