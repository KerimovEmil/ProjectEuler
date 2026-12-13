//! PROBLEM 111: Primes with Runs
//!
//! Let M(n, d) represent the maximum number of repeated digits for an n-digit prime where d is
//! the repeated digit, N(n, d) the number of such primes, and S(n, d) the sum of these primes.
//!
//! Find the sum of all S(10, d) for d = 0..=9.
//!
//! ANSWER: 612407567715

use crate::util::is_prime;

fn digits_to_u64(digits: &[u8]) -> u64 {
    digits.iter().fold(0u64, |acc, &d| acc * 10 + u64::from(d))
}

fn sum_for_digit(n: usize, d: u8) -> u64 {
    let mut base = vec![d; n];

    // First try replacing 1 digit (M(n, d) = n - 1).
    let mut total_sum = 0u64;
    for j in 0u8..10 {
        if j == d {
            continue;
        }
        for i in 0..n {
            base[i] = j;
            if base[0] != 0 {
                let num = digits_to_u64(&base);
                if is_prime(num) {
                    total_sum += num;
                }
            }
            base[i] = d;
        }
    }

    if total_sum > 0 {
        return total_sum;
    }

    // Fallback: replace 2 digits (M(n, d) = n - 2).
    for a in 0u8..10 {
        if a == d {
            continue;
        }
        for b in 0u8..10 {
            if b == d {
                continue;
            }
            for i in 0..(n - 1) {
                base[i] = a;
                for j in (i + 1)..n {
                    base[j] = b;
                    if base[0] != 0 {
                        let num = digits_to_u64(&base);
                        if is_prime(num) {
                            total_sum += num;
                        }
                    }
                    base[j] = d;
                }
                base[i] = d;
            }
        }
    }

    total_sum
}

pub fn solve(n: usize) -> u64 {
    (0u8..10).map(|d| sum_for_digit(n, d)).sum()
}

pub fn solve_default() -> String {
    solve(10).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(273700, solve(4));
    }

    #[test]
    fn test_solution() {
        assert_eq!("612407567715", solve_default());
    }
}
