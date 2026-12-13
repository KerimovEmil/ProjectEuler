//! PROBLEM
//!
//! Let d(n) be defined as the sum of proper divisors of n (numbers less than n which divide
//! evenly into n).
//! If d(a) = b and d(b) = a, where a != b, then a and b are an amicable pair and each of a and b
//! are called amicable numbers.
//!
//! For example, the proper divisors of 220 are 1, 2, 4, 5, 10, 11, 20, 22, 44, 55 and 110
//! therefore d(220) = 284.
//! The proper divisors of 284 are 1, 2, 4, 71 and 142 so d(284) = 220.
//!
//! Evaluate the sum of all the amicable numbers under 10000.
//!
//! ANSWER: 31626

pub fn solve(limit: usize) -> usize {
    let mut sum_proper = vec![0usize; limit];
    for i in 1..limit {
        for j in (2 * i..limit).step_by(i) {
            sum_proper[j] += i;
        }
    }

    let mut amicable = 0;
    for (a, &b) in sum_proper.iter().enumerate().skip(1) {
        if b < limit && b != a && sum_proper[b] == a {
            amicable += a;
        }
    }
    amicable
}

pub fn solve_default() -> String {
    solve(10_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("31626", solve_default());
    }
}
