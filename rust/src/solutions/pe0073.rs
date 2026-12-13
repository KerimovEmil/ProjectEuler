//! PROBLEM
//!
//! Consider the fraction, n/d, where n and d are positive integers. If n<d and HCF(n,d)=1, it is called a reduced proper
//! fraction.
//!
//! It can be seen that there are 3 fractions between 1/3 and 1/2 for d <= 8.
//! How many fractions lie between 1/3 and 1/2 in the sorted set of reduced proper fractions for d <= 12,000?
//!
//! ANSWER: 7295372

/// Number of fractions (not necessarily reduced) strictly between 1/3 and 1/2 with denominator <= d.
fn f(d: i64) -> i64 {
    let q = d / 6;
    let r = d % 6;
    q * (3 * q - 2 + r) + i64::from(r == 5)
}

/// Sublinear Möbius-inversion summation for R(d): reduced fractions between 1/3 and 1/2 with denominator <= d.
pub fn solve(d: i64) -> i64 {
    let k_lim = ((d as f64) / 2.0).sqrt() as usize;
    let m_lim = (d as usize) / (2 * k_lim + 1);
    let mut ls_r_small = vec![0i64; m_lim + 1];
    let mut ls_r_large = vec![0i64; k_lim];

    let compute_r = |n: i64, ls_r_small: &mut [i64], ls_r_large: &mut [i64]| {
        let switch = ((n as f64) / 2.0).sqrt() as i64;
        let mut count = f(n) - f(n / 2);
        let mut m = 5i64; // the first 5 values are 0
        let mut k = (n - 5).div_euclid(10);
        while k >= switch {
            let k2 = ((n / (m + 1)) - 1).div_euclid(2);
            count -= (k - k2) * ls_r_small[m as usize];
            k = k2;
            m += 1;
        }
        while k > 0 {
            let m = n / (2 * k + 1);
            if m <= m_lim as i64 {
                count -= ls_r_small[m as usize];
            } else {
                let idx = ((d / m) - 1) / 2;
                count -= ls_r_large[idx as usize];
            }
            k -= 1;
        }
        if n <= m_lim as i64 {
            ls_r_small[n as usize] = count;
        } else {
            let idx = ((d / n) - 1) / 2;
            ls_r_large[idx as usize] = count;
        }
    };

    for i in 5..=m_lim {
        compute_r(i as i64, &mut ls_r_small, &mut ls_r_large);
    }

    for j in (0..k_lim).rev() {
        compute_r(d / (2 * j as i64 + 1), &mut ls_r_small, &mut ls_r_large);
    }

    ls_r_large[0]
}

pub fn solve_default() -> String {
    solve(12_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution_small() {
        assert_eq!(3, solve(8));
    }

    #[test]
    fn test_solution() {
        assert_eq!("7295372", solve_default());
    }
}
