use crate::util::timeit;

pub fn expected_repetitions(x: f64) -> f64 {
    7.0 / 9.0 + (2.0 / 9.0) * x.powi(-3) + (2.0 / 3.0) * x.ln()
}

pub fn solve(x: f64) -> String {
    format!("{:.10}", expected_repetitions(x))
}

pub fn solve_default() -> String {
    timeit("PE0394", || solve(40.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!("1.0000000000", solve(1.0));
        assert_eq!("1.2676536759", solve(2.0));
        assert_eq!("2.1215732071", solve(7.5));
    }

    #[test]
    fn test_solution() {
        assert_eq!("3.2370342194", solve_default());
    }
}
