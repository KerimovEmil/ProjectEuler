use crate::util::timeit;

#[allow(clippy::approx_constant)]
const GAMMA: f64 = 0.577_215_664_901_532_9;

fn harmonic(n: u64) -> f64 {
    if n <= 1000 {
        return (1..=n).map(|k| 1.0 / k as f64).sum();
    }
    let nf = n as f64;
    let n2 = nf * nf;
    let n4 = n2 * n2;
    let n6 = n4 * n2;
    nf.ln() + GAMMA + 1.0 / (2.0 * nf) - 1.0 / (12.0 * n2) + 1.0 / (120.0 * n4) - 1.0 / (252.0 * n6)
}

pub fn compute_s(m: u64) -> f64 {
    if m <= 20 {
        let mut val = 0.0;
        let m_i32 = m as i32;
        for k in 1..=m {
            let k_i32 = k as i32;
            let num = 4.0 - 2.0_f64.powi(-(k_i32 - 1)) - 2.0_f64.powi(k_i32 - m_i32 + 1)
                + 2.0_f64.powi(-m_i32);
            val += num / k as f64;
        }
        return val;
    }

    let term1 = 4.0 * harmonic(m);
    let term2 = 2.0 * std::f64::consts::LN_2;
    let mut term3 = 0.0;
    for j in 0..m.min(80) {
        term3 += 2.0_f64.powi(1 - j as i32) / (m - j) as f64;
    }
    term1 - term2 - term3
}

pub fn solve(m: u64) -> String {
    let val = timeit("pe0567", || compute_s(m));
    format!("{val:.8}")
}

pub fn solve_default() -> String {
    solve(123_456_789)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compute_ja(n: u32) -> f64 {
        let sum: f64 = (1..=n)
            .map(|j| (2.0_f64.powi(j as i32) - 1.0) / f64::from(j))
            .sum();
        2.0_f64.powi(-(n as i32)) * sum
    }

    fn compute_jb(n: u32) -> f64 {
        let sum: f64 = (1..=n).map(|k| 2.0_f64.powi(k as i32) / f64::from(k)).sum();
        2.0_f64.powi(-(n as i32)) * sum
    }

    #[test]
    fn test_sample() {
        assert_eq!("0.39505208", format!("{:.8}", compute_ja(6)));
        assert_eq!("0.43333333", format!("{:.8}", compute_jb(6)));
        assert_eq!("7.58932292", format!("{:.8}", compute_s(6)));
    }

    #[test]
    fn test_solution() {
        assert_eq!("75.44817535", solve_default());
    }
}
