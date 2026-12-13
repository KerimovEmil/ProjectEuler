//! PROBLEM
//!
//! The cube, 41063625 (345^3), can be permuted to produce two other cubes: 56623104 (384^3) and
//! 66430125 (405^3). In fact, 41063625 is the smallest cube which has exactly three permutations
//! of its digits which are also cube.
//!
//! Find the smallest cube for which exactly five permutations of its digits are cube.
//!
//! ANSWER: 127035954683

use std::collections::HashMap;

fn digit_signature(mut n: u64) -> [u8; 10] {
    let mut counts = [0u8; 10];
    if n == 0 {
        counts[0] = 1;
        return counts;
    }
    while n > 0 {
        counts[(n % 10) as usize] += 1;
        n /= 10;
    }
    counts
}

pub fn solve(max_num: u64, num_permutations: usize) -> u64 {
    let mut seen: HashMap<[u8; 10], Vec<u64>> = HashMap::new();
    for i in 1..max_num {
        let cube = i * i * i;
        let key = digit_signature(cube);
        let entry = seen.entry(key).or_default();
        entry.push(cube);
        if entry.len() == num_permutations {
            return entry[0];
        }
    }
    unreachable!("no cube with {num_permutations} permutations found below {max_num}");
}

pub fn solve_default() -> String {
    solve(10_000, 5).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("127035954683", solve_default());
    }
}
