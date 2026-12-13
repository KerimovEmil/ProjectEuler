//! PROBLEM
//!
//! It is possible to write five as a sum in exactly six different ways:
//!
//! 4 + 1
//! 3 + 2
//! 3 + 1 + 1
//! 2 + 2 + 1
//! 2 + 1 + 1 + 1
//! 1 + 1 + 1 + 1 + 1
//!
//! How many different ways can one hundred be written as a sum of at least two positive integers?
//!
//! ANSWER: 190569291

fn partition_number(n: usize) -> u128 {
    let mut p = vec![0i128; n + 1];
    p[0] = 1;
    for i in 1..=n {
        let mut total = 0i128;
        let mut k = 1usize;
        loop {
            let p1 = k * (3 * k - 1) / 2;
            if p1 > i {
                break;
            }
            let sign = if k.is_multiple_of(2) { -1 } else { 1 };
            total += sign * p[i - p1];
            let p2 = k * (3 * k + 1) / 2;
            if p2 <= i {
                total += sign * p[i - p2];
            }
            k += 1;
        }
        p[i] = total;
    }
    p[n] as u128
}

pub fn solve(n: usize) -> u128 {
    // Minus one removes the n + 0 case.
    partition_number(n) - 1
}

pub fn solve_default() -> String {
    solve(100).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(6, solve(5));
    }

    #[test]
    fn test_solution() {
        assert_eq!("190569291", solve_default());
    }
}
