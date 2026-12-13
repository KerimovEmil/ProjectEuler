//! PROBLEM
//!
//! If all the numbers from 1 to 1000 (one thousand) inclusive were written out in words,
//! how many letters would be used?
//!
//! ANSWER: 21124

const ONES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];

const TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

/// Convert an integer in `[0, 1000]` to its English words (no spaces/hyphens).
fn number_to_words(n: usize) -> String {
    if n < 20 {
        return ONES[n].to_string();
    }
    if n < 100 {
        let mut s = TENS[n / 10].to_string();
        if !n.is_multiple_of(10) {
            s.push_str(ONES[n % 10]);
        }
        return s;
    }
    if n < 1000 {
        let mut s = format!("{}hundred", ONES[n / 100]);
        let rest = n % 100;
        if rest != 0 {
            s.push_str("and");
            s.push_str(&number_to_words(rest));
        }
        return s;
    }
    "onethousand".to_string()
}

pub fn solve(max_n: usize) -> usize {
    (1..=max_n).map(|i| number_to_words(i).len()).sum()
}

pub fn solve_default() -> String {
    solve(1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("21124", solve_default());
    }
}
