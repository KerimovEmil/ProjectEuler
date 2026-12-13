//! PROBLEM
//!
//! The prime 41, can be written as the sum of six consecutive primes:
//! 41 = 2 + 3 + 5 + 7 + 11 + 13
//! This is the longest sum of consecutive primes that adds to a prime
//! below one-hundred.
//!
//! The longest sum of consecutive primes below one-thousand that
//! adds to a prime, contains 21 terms, and is equal to 953.
//!
//! Which prime, below one-million, can be written as the sum
//! of the most consecutive primes?
//!
//! ANSWER: 997651

use crate::util::prime_sieve;

pub fn solve(max_int: usize) -> usize {
    let is_prime = prime_sieve(max_int);
    let primes: Vec<usize> = (2..max_int).filter(|&i| is_prime[i]).collect();
    let num_primes = primes.len();

    let mut prefix = Vec::with_capacity(num_primes + 1);
    prefix.push(0u64);
    for &p in &primes {
        prefix.push(prefix[prefix.len() - 1] + p as u64);
    }

    let max_u64 = max_int as u64;
    let mut ans = 2usize;
    let mut max_len = 1usize;

    for i in 0..num_primes {
        if i + max_len >= num_primes {
            break;
        }
        if prefix[i + max_len + 1] - prefix[i] >= max_u64 {
            break;
        }
        for len in (max_len + 1)..=(num_primes - i) {
            let prime_sum = prefix[i + len] - prefix[i];
            if prime_sum >= max_u64 {
                break;
            }
            if is_prime[prime_sum as usize] {
                max_len = len;
                ans = prime_sum as usize;
            }
        }
    }

    ans
}

pub fn solve_default() -> String {
    solve(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("997651", solve_default());
    }
}
