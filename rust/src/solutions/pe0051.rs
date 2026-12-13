//! PROBLEM
//!
//! By replacing the 1st digit of the 2-digit number *3, it turns out that six of the nine possible values:
//! 13, 23, 43, 53, 73, and 83, are all prime.
//!
//! By replacing the 3rd and 4th digits of 56**3 with the same digit, this 5-digit number is the first example having
//! seven primes among the ten generated numbers, yielding the family: 56003, 56113, 56333, 56443, 56663, 56773,
//! and 56993. Consequently 56003, being the first member of this family, is the smallest prime with this property.
//!
//! Find the smallest prime which, by replacing part of the number (not necessarily adjacent digits) with the same digit,
//! is part of an eight prime value family.
//!
//! ANSWER: 121313

use std::collections::HashMap;

use crate::util::prime_sieve;

fn remove_from_substring(s: &str, indices: &[usize]) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(bytes.len() - indices.len());
    let mut start = 0;
    for &idx in indices {
        out.push_str(&s[start..idx]);
        start = idx + 1;
    }
    out.push_str(&s[start..]);
    out
}

fn get_common_prime_substring(str_primes: &[String], digit_loc: &[usize]) -> (String, usize) {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for p in str_primes {
        let bytes = p.as_bytes();
        let first = bytes[digit_loc[0]];
        if digit_loc[1..].iter().all(|&idx| bytes[idx] == first) {
            let sub = remove_from_substring(p, digit_loc);
            *counts.entry(sub).or_insert(0) += 1;
        }
    }

    counts
        .into_iter()
        .max_by(|(sub_a, count_a), (sub_b, count_b)| {
            count_a.cmp(count_b).then_with(|| sub_b.cmp(sub_a))
        })
        .unwrap_or_default()
}

fn get_prime(
    max_dig: usize,
    location: &[usize],
    sub_string: &str,
    lower: usize,
    is_prime: &[bool],
) -> usize {
    let sub_bytes = sub_string.as_bytes();
    for fill_value in 0u8..10 {
        let mut num = 0usize;
        let mut sub_idx = 0usize;
        for pos in 0..max_dig {
            let digit = if location.contains(&pos) {
                fill_value as usize
            } else {
                let d = (sub_bytes[sub_idx] - b'0') as usize;
                sub_idx += 1;
                d
            };
            num = num * 10 + digit;
        }
        if num >= lower && is_prime[num] {
            return num;
        }
    }
    unreachable!("expected at least one prime in the family")
}

pub fn solve(max_dig: usize) -> usize {
    let upper = 10usize.pow(max_dig as u32);
    let lower = 10usize.pow((max_dig - 1) as u32);
    let sieve = prime_sieve(upper);
    let str_primes: Vec<String> = (lower..upper)
        .filter(|&n| sieve[n])
        .map(|n| n.to_string())
        .collect();

    let mut max_rep_dig = 0usize;
    let mut best_location: Vec<usize> = Vec::new();
    let mut best_sub_string = String::new();

    for i in 0..(max_dig - 1) {
        let (sub, count) = get_common_prime_substring(&str_primes, &[i]);
        if count > max_rep_dig {
            max_rep_dig = count;
            best_location = vec![i];
            best_sub_string = sub;
        }

        for j in (i + 1)..(max_dig - 1) {
            // No need to check replacing two digits: if you form 8 different numbers with them,
            // at least one has a digit sum divisible by 3.
            for k in (j + 1)..(max_dig - 1) {
                let (sub, count) = get_common_prime_substring(&str_primes, &[i, j, k]);
                if count > max_rep_dig {
                    max_rep_dig = count;
                    best_location = vec![i, j, k];
                    best_sub_string = sub;
                }
            }
        }
    }

    get_prime(max_dig, &best_location, &best_sub_string, lower, &sieve)
}

pub fn solve_default() -> String {
    solve(6).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("121313", solve_default());
    }
}
