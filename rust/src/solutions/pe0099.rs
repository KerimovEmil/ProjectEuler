use crate::util::problem_data_path;
use std::fs;

pub fn solve(data: &str) -> usize {
    let mut max_val = f64::NEG_INFINITY;
    let mut max_line = 0;

    for (i, line) in data.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (base_str, exp_str) = trimmed.split_once(',').expect("invalid base,exp line");
        let base: f64 = base_str.parse().expect("invalid base");
        let exp: f64 = exp_str.parse().expect("invalid exponent");
        let val = exp * base.ln();
        if val > max_val {
            max_val = val;
            max_line = i + 1;
        }
    }

    max_line
}

pub fn solve_default() -> String {
    let path = problem_data_path("p099_base_exp.txt");
    let data = fs::read_to_string(path).expect("failed to read p099_base_exp.txt");
    solve(&data).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("709", solve_default());
    }
}
