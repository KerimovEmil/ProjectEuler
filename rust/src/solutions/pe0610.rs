use std::collections::HashMap;

use crate::util::timeit;

const ROMAN_VALUES: &[(&str, u32)] = &[
    ("M", 1000),
    ("CM", 900),
    ("D", 500),
    ("CD", 400),
    ("C", 100),
    ("XC", 90),
    ("L", 50),
    ("XL", 40),
    ("X", 10),
    ("IX", 9),
    ("V", 5),
    ("IV", 4),
    ("I", 1),
];

fn construct_roman(mut value: u32) -> String {
    let mut roman = String::new();
    for &(sym, val) in ROMAN_VALUES {
        while value >= val {
            value -= val;
            roman.push_str(sym);
        }
    }
    roman
}

pub fn solve() -> f64 {
    let options: Vec<String> = (0..1000u32).map(construct_roman).collect();
    let index_by_str: HashMap<&str, usize> = options
        .iter()
        .enumerate()
        .map(|(i, s)| (s.as_str(), i))
        .collect();

    // Every transition appends one Roman letter, so the state graph is a DAG ordered by string length.
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); options.len()];
    for (j, s) in options.iter().enumerate().skip(1) {
        let prefix = &s[..s.len() - 1];
        if let Some(&parent) = index_by_str.get(prefix) {
            children[parent].push(j);
        }
    }

    let mut order: Vec<usize> = (0..options.len()).collect();
    order.sort_by_key(|&i| options[i].len());

    // Compute v = e_0^T * (I - Q)^{-1} via forward propagation along the DAG.
    let mut reach = vec![0.0f64; options.len()];
    reach[0] = 1.0;

    let mut expected_value = 0.0f64;
    for &i in &order {
        let deg = children[i].len() as f64;
        let row_sum = deg * 0.14 + 0.02;
        let step_prob = 0.14 / row_sum;
        let term_prob = 0.02 / row_sum;

        expected_value += (i as f64) * reach[i] * term_prob;
        for &j in &children[i] {
            reach[j] += reach[i] * step_prob;
        }
    }

    expected_value + 1000.0 * 0.14 / (1.0 - 0.14)
}

pub fn solve_default() -> String {
    format!("{:.8}", timeit("PE0610", solve))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("319.30207833", solve_default());
    }
}
