use num_rational::Ratio;

use crate::util::timeit;

pub fn expected_value(n: u32) -> Ratio<i128> {
    let mut total = Ratio::from_integer(0i128);
    for m in 2..=n {
        let numer = (1i128 << (m - 1)) - 1;
        total += Ratio::new(numer, i128::from(m));
    }
    total
}

pub fn expected_value_f64(n: u32) -> f64 {
    let r = expected_value(n);
    (*r.numer() as f64) / (*r.denom() as f64)
}

pub fn solve(n: u32) -> String {
    let val = timeit("pe0523", || expected_value_f64(n));
    format!("{val:.2}")
}

pub fn solve_default() -> String {
    solve(30)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(Ratio::new(13, 4), expected_value(4));
        assert_eq!(Ratio::new(4629, 40), expected_value(10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("37125450.44", solve_default());
    }
}
