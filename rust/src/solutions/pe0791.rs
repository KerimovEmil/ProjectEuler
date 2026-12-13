use crate::util::{mod_inv, timeit};

const DEFAULT_LIMIT: i64 = 100_000_000;
const DEFAULT_MOD: i64 = 433_494_437;

fn compute_s(n0: i64, m: i64) -> i64 {
    let n0_f = n0 as f64;
    let x3 = ((2.0 / 3.0 * n0_f + 0.25).sqrt() - 0.5) as i64;
    let x1 = ((2.0 * n0_f + 0.25).sqrt() - 0.5) as i64;
    let inv6 = mod_inv(6, m as u64) as i64;
    let inv3 = mod_inv(3, m as u64) as i64;

    let mut tot = if x3 >= 1 {
        let p1 = (x3 * (x3 + 1)) % m;
        let p2 = ((2 * x3 + 1) % m) * (((x3 + 2) * (x3 + 2)) % m) % m;
        let full = (p1 * p2) % m;
        ((full * inv6 - 6) % m + m) % m
    } else {
        3 % m
    };

    let mut boundary_tot = 0i128;

    for x in (x3 + 1)..=x1 {
        let x_xp1 = (x * (x + 1)) as f64;
        let y2 = (((4.0 * n0_f - 2.0 * x_xp1 + 1.0).sqrt() - 1.0) / 2.0) as i64;
        let y1 = (((4.0 * (2.0 * n0_f - x_xp1) + 1.0).sqrt() - 1.0) / 2.0) as i64;

        let mut term = (x * (y2 + 1)) % m;
        term = (term * term) % m;
        let mut term2 = ((2 * y2 + 3) % m) * ((y2 * (y2 + 1) / 2) % m) % m;
        term2 = (term2 * ((2 * y2 + 1) % m)) % m;
        term2 = (term2 * inv3) % m;
        let mut local_sum = (term + term2) % m;

        let max_y = x.min(y1);
        for y in (y2 + 1)..=max_y {
            let y_yp1 = (y * (y + 1)) as f64;
            let z1 = (((4.0 * (2.0 * n0_f - x_xp1 - y_yp1) + 1.0).sqrt() - 1.0) / 2.0) as i64;
            let z1_p1 = z1 + 1;
            let t1 = (2 * z1_p1) % m * ((x * x + y * y) % m) % m;
            let mut t2 = (z1 % m) * ((z1 + 1) % m) % m * ((2 * z1 + 1) % m) % m;
            t2 = (t2 * inv3) % m;
            let t3 = (z1_p1 % m) * (z1_p1 % m) % m;
            local_sum = (local_sum + t1 + t2 + t3) % m;
        }

        boundary_tot += i128::from(local_sum);
    }

    tot = (tot + (boundary_tot % i128::from(m)) as i64) % m;
    (2 * tot) % m
}

pub fn solve(limit: i64, modulus: i64) -> i64 {
    timeit("PE0791", || compute_s(limit, modulus))
}

pub fn solve_default() -> String {
    solve(DEFAULT_LIMIT, DEFAULT_MOD).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(48, compute_s(5, DEFAULT_MOD));
        assert_eq!(37_048_340, compute_s(1_000, DEFAULT_MOD));
    }

    #[test]
    fn test_solution() {
        assert_eq!("404890862", solve_default());
    }
}
