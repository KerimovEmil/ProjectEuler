//! PROBLEM
//!
//! The arithmetic sequence, 1487, 4817, 8147, in which each of the terms increases by 3330, is unusual in two ways:
//! (i) each of the three terms are prime, and,
//! (ii) each of the 4-digit numbers are permutations of one another.
//!
//! There are no arithmetic sequences made up of three 1-, 2-, or 3-digit primes, exhibiting this property,
//! but there is one other 4-digit increasing sequence.
//!
//! What 12-digit number do you form by concatenating the three terms in this sequence?
//!
//! ANSWER: 296962999629

use crate::util::prime_sieve;

fn digit_counts(mut n: usize) -> [u8; 10] {
    let mut counts = [0u8; 10];
    while n > 0 {
        counts[n % 10] += 1;
        n /= 10;
    }
    counts
}

pub fn solve(exclude: &[usize], n: u32) -> Option<String> {
    let max_prime = 10usize.pow(n);
    let min_prime = 10usize.pow(n - 1);

    let is_prime = prime_sieve(max_prime);
    let primes: Vec<usize> = (min_prime..max_prime).filter(|&p| is_prime[p]).collect();

    for &x in &primes {
        if exclude.contains(&x) {
            continue;
        }
        let cx = digit_counts(x);
        for diff in 2..(max_prime / 2) {
            let x2 = x + diff;
            let x3 = x + 2 * diff;
            if x3 >= max_prime {
                break;
            }
            if is_prime[x2] && is_prime[x3] && cx == digit_counts(x2) && cx == digit_counts(x3) {
                return Some(format!("{x}{x2}{x3}"));
            }
        }
    }
    None
}

pub fn solve_default() -> String {
    solve(&[1487, 4817, 8147], 4).expect("no arithmetic prime permutation sequence found")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("296962999629", solve_default());
    }
}
