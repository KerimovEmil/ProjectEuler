use std::fs;
use std::path::Path;

use crate::util::{problem_data_path, timeit};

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

fn parse_roman(s: &str) -> u32 {
    let mut rem = s.trim();
    let mut value = 0;
    while !rem.is_empty() {
        let mut matched = false;
        for &(sym, val) in ROMAN_VALUES {
            if let Some(rest) = rem.strip_prefix(sym) {
                rem = rest;
                value += val;
                matched = true;
                break;
            }
        }
        assert!(matched, "invalid roman numeral fragment: {rem}");
    }
    value
}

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

pub fn solve(data_path: &Path) -> usize {
    let contents = fs::read_to_string(data_path).expect("failed to read roman file");
    let mut tot_diff = 0;
    for line in contents.lines() {
        let s = line.trim();
        if s.is_empty() {
            continue;
        }
        let value = parse_roman(s);
        let minimal = construct_roman(value);
        assert!(
            s.len() >= minimal.len(),
            "minimal form should not be longer"
        );
        tot_diff += s.len() - minimal.len();
    }
    tot_diff
}

pub fn solve_default() -> String {
    let path = problem_data_path("p089_roman.txt");
    timeit("PE0089", || solve(&path)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roman_parse() {
        assert_eq!(19, parse_roman("XIX"));
        assert_eq!(49, parse_roman("XXXXIIIIIIIII"));
        assert_eq!(49, parse_roman("XXXXVIIII"));
        assert_eq!(49, parse_roman("XXXXIX"));
        assert_eq!(49, parse_roman("XLIIIIIIIII"));
        assert_eq!(49, parse_roman("XLVIIII"));
        assert_eq!(49, parse_roman("XLIX"));
        assert_eq!(1606, parse_roman("MDCVI"));
    }

    #[test]
    fn test_roman_construct() {
        assert_eq!("XIX", construct_roman(19));
        assert_eq!("XLIX", construct_roman(49));
        assert_eq!("MDCVI", construct_roman(1606));
    }

    #[test]
    fn test_solution() {
        assert_eq!("743", solve_default());
    }
}
