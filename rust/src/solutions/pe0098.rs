//! PROBLEM
//!
//! By replacing each of the letters in the word CARE with 1, 2, 9, and 6 respectively,
//! we form a square number: 1296 = 36^2. What is remarkable is that, by using the same digital substitutions,
//! the anagram, RACE, also forms a square number: 9216 = 96^2. We shall call CARE (and RACE) a square anagram
//! word pair and specify further that leading zeroes are not permitted, neither may a different letter have the same
//! digital value as another letter.
//!
//! Using words.txt, find all the square anagram word pairs (a palindromic word is NOT considered to be an anagram of itself).
//! What is the largest square number formed by any member of such a pair?
//!
//! ANSWER: 18769

use std::collections::HashMap;
use std::fs;

use crate::util::problem_data_path;

pub fn solve(words: &[&str]) -> u64 {
    let mut anagrams: HashMap<Vec<u8>, Vec<&str>> = HashMap::new();
    for &w in words {
        let mut sig = w.as_bytes().to_vec();
        sig.sort_unstable();
        anagrams.entry(sig).or_default().push(w);
    }

    let mut pairs = Vec::new();
    for w_list in anagrams.values() {
        if w_list.len() >= 2 {
            for i in 0..w_list.len() {
                for j in (i + 1)..w_list.len() {
                    pairs.push((w_list[i], w_list[j]));
                }
            }
        }
    }

    if pairs.is_empty() {
        return 0;
    }

    let max_len = pairs.iter().map(|(w1, _)| w1.len()).max().unwrap();
    let limit = 10u64.pow(max_len as u32);

    let mut squares_by_len: Vec<Vec<(u64, Vec<u8>)>> = vec![Vec::new(); max_len + 1];
    for root in 1..=limit.isqrt() {
        let sq = root * root;
        if sq >= limit {
            break;
        }
        let s = sq.to_string().into_bytes();
        squares_by_len[s.len()].push((sq, s));
    }

    let mut max_square = 0u64;

    for (w1, w2) in pairs {
        let w1_bytes = w1.as_bytes();
        let w2_bytes = w2.as_bytes();

        for &(val1, ref s1) in &squares_by_len[w1_bytes.len()] {
            let mut w_to_d = [u8::MAX; 26];
            let mut d_to_w = [u8::MAX; 10];
            let mut valid = true;

            for (&ch, &dig) in w1_bytes.iter().zip(s1.iter()) {
                let ci = usize::from(ch - b'A');
                let di = usize::from(dig - b'0');
                if w_to_d[ci] != u8::MAX && w_to_d[ci] != dig {
                    valid = false;
                    break;
                }
                if d_to_w[di] != u8::MAX && d_to_w[di] != ch {
                    valid = false;
                    break;
                }
                w_to_d[ci] = dig;
                d_to_w[di] = ch;
            }

            if !valid {
                continue;
            }

            if w_to_d[usize::from(w2_bytes[0] - b'A')] == b'0' {
                continue;
            }

            let mut val2 = 0u64;
            for &ch in w2_bytes {
                val2 = val2 * 10 + u64::from(w_to_d[usize::from(ch - b'A')] - b'0');
            }

            let r2 = val2.isqrt();
            if r2 * r2 == val2 {
                max_square = max_square.max(val1).max(val2);
            }
        }
    }

    max_square
}

pub fn solve_default() -> String {
    let path = problem_data_path("p098_words.txt");
    let content = fs::read_to_string(path).expect("failed to read p098_words.txt");
    let words: Vec<&str> = content
        .split(',')
        .map(|w| w.trim_matches(|c: char| c.is_whitespace() || c == '"'))
        .collect();
    solve(&words).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("18769", solve_default());
    }
}
