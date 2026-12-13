//! PROBLEM
//!
//! The first two consecutive numbers to have two distinct prime factors are:
//!
//! 14 = 2 * 7
//! 15 = 3 * 5
//!
//! The first three consecutive numbers to have three distinct prime factors are:
//!
//! 644 = 2*2 * 7 * 23
//! 645 = 3 * 5 * 43
//! 646 = 2 * 17 * 19.
//!
//! Find the first four consecutive integers to have four distinct prime factors. What is the first of these numbers?
//!
//! ANSWER: 134043

use std::collections::HashMap;

pub fn solve(consecutive_n: usize) -> u64 {
    // Maps a future multiple x >= i of prime p to (p, known distinct prime factor count).
    let mut sieve: HashMap<u64, (u64, usize)> = HashMap::new();
    let mut want = consecutive_n;
    let mut i = 2u64;

    loop {
        let p = if let Some((p, factors)) = sieve.remove(&i) {
            if factors < consecutive_n {
                want = consecutive_n;
            } else {
                want -= 1;
                if want == 0 {
                    return i - consecutive_n as u64 + 1;
                }
            }
            p
        } else {
            want = consecutive_n;
            i
        };

        let mut next = i + p;
        while let Some(entry) = sieve.get_mut(&next) {
            entry.1 += 1;
            next += p;
        }
        sieve.insert(next, (p, 1));
        i += 1;
    }
}

pub fn solve_default() -> String {
    solve(4).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("134043", solve_default());
    }
}
