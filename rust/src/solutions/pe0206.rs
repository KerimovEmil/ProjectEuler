//! PROBLEM
//!
//! Find the unique positive integer whose square has the form 1_2_3_4_5_6_7_8_9_0,
//! where each "_" is a single digit.
//!
//! ANSWER: 1389019170

fn matches_pattern(mut sq: u64) -> bool {
    for expected in (2..=9).rev() {
        if sq % 10 != expected {
            return false;
        }
        sq /= 100;
    }
    sq == 1
}

pub fn solve() -> u64 {
    let lower = 10_203_040_506_070_809u64.isqrt();
    let mut i = 138_902_657u64;
    while i > lower {
        if matches_pattern(i * i) {
            break;
        }
        i -= 4;
        if matches_pattern(i * i) {
            break;
        }
        i -= 6;
    }
    i * 10
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("1389019170", solve_default());
    }
}
