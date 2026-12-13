//! PROBLEM
//!
//! Define f(0) = 1 and f(n) to be the number of different ways n can be expressed as a sum of
//! integer powers of 2 using each power no more than twice.
//!
//! For example, f(10) = 5.
//! What is f(10^25)?
//!
//! ANSWER: 178653872807

pub fn solve(n: u128) -> u128 {
    let binary = format!("{n:b}");
    let mut result: u128 = 1;
    let mut rolling_sum: u128 = 1;

    for zeros in binary.split('1').skip(1) {
        let len_zeros = zeros.len() as u128;
        result += len_zeros * rolling_sum;
        rolling_sum += result;
    }

    result
}

pub fn solve_default() -> String {
    solve(10_u128.pow(25)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(5, solve(10));
        assert_eq!(7, solve(18));
        assert_eq!(13, solve(42));
    }

    #[test]
    fn test_solution() {
        assert_eq!("178653872807", solve_default());
    }
}
