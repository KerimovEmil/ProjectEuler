//! PROBLEM
//!
//! Each character on a computer is assigned a unique code and the preferred standard is ASCII
//! (American Standard Code for Information Interchange). For example, uppercase A = 65,
//! asterisk (*) = 42, and lowercase k = 107.
//!
//! A modern encryption method is to take a text file, convert the bytes to ASCII, then XOR each
//! byte with a given value, taken from a secret key. The advantage with the XOR function is that
//! using the same encryption key on the cipher text restores the plain text; for example,
//! 65 XOR 42 = 107, then 107 XOR 42 = 65.
//!
//! Your task has been made easy, as the encryption key consists of three lower case characters.
//! Using p059_cipher.txt, a file containing the encrypted ASCII codes, and the knowledge that the
//! plain text must contain common English words, decrypt the message and find the sum of the
//! ASCII values in the original text.
//!
//! ANSWER: 129448

use std::fs;
use std::path::Path;

use crate::util::problem_data_path;

pub fn solve(txt_file: &Path) -> u64 {
    let contents = fs::read_to_string(txt_file).expect("failed to read cipher file");
    let codes: Vec<u8> = contents
        .trim()
        .split(',')
        .map(|s| s.trim().parse::<u8>().expect("invalid ASCII code"))
        .collect();

    let mut max_hit_rate = 0usize;
    let mut best_decoded: Vec<u8> = Vec::new();
    let mut decoded: Vec<u8> = vec![0; codes.len()];

    for k0 in b'a'..=b'z' {
        for k1 in b'a'..=b'z' {
            for k2 in b'a'..=b'z' {
                let key = [k0, k1, k2];
                let mut hit_rate = 0usize;

                for (i, &code) in codes.iter().enumerate() {
                    let ch = code ^ key[i % 3];
                    decoded[i] = ch;
                    if matches!(ch, b'e' | b't' | b'a') {
                        hit_rate += 1;
                    }
                }

                if hit_rate > max_hit_rate {
                    max_hit_rate = hit_rate;
                    best_decoded.clone_from(&decoded);
                }

                if decoded.windows(5).any(|w| w == b"Euler") {
                    return decoded.iter().map(|&b| u64::from(b)).sum();
                }
            }
        }
    }

    best_decoded.iter().map(|&b| u64::from(b)).sum()
}

pub fn solve_default() -> String {
    solve(&problem_data_path("p059_cipher.txt")).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("129448", solve_default());
    }
}
