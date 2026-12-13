//! PROBLEM
//!
//! Peter has nine four-sided (pyramidal) dice, each with faces numbered 1, 2, 3, 4.
//! Colin has six six-sided (cubic) dice, each with faces numbered 1, 2, 3, 4, 5, 6.
//!
//! Peter and Colin roll their dice and compare totals: the highest total wins.
//! The result is a draw if the totals are equal.
//!
//! What is the probability that Pyramidal Peter beats Cubic Colin?
//! Give your answer rounded to seven decimal places in the form 0.abcdefg.
//!
//! ANSWER: 0.5731441

use crate::util::combin;

fn sum_frequencies(num_dice: usize, num_sides: usize) -> Vec<u64> {
    let max_sum = num_dice * num_sides;
    let mut counts = vec![0u64; max_sum + 1];
    for (k, slot) in counts.iter_mut().enumerate().skip(num_dice) {
        let mut total = 0i128;
        let max_j = (k - num_dice) / num_sides;
        for j in 0..=max_j {
            let term = combin(num_dice as u64, j as u64)
                * combin((k - j * num_sides - 1) as u64, (num_dice - 1) as u64);
            if j & 1 == 1 {
                total -= term as i128;
            } else {
                total += term as i128;
            }
        }
        *slot = total as u64;
    }
    counts
}

pub fn win_probability(p_dice: usize, p_sides: usize, c_dice: usize, c_sides: usize) -> f64 {
    let p_counts = sum_frequencies(p_dice, p_sides);
    let c_counts = sum_frequencies(c_dice, c_sides);

    let max_sum = p_counts.len().max(c_counts.len()) - 1;
    let mut win_ways = 0u128;
    let mut c_prefix_sum = 0u128;

    for s in 1..=max_sum {
        if s < p_counts.len() {
            win_ways += u128::from(p_counts[s]) * c_prefix_sum;
        }
        if s < c_counts.len() {
            c_prefix_sum += u128::from(c_counts[s]);
        }
    }

    let total_ways = (p_sides as u128).pow(p_dice as u32) * (c_sides as u128).pow(c_dice as u32);
    win_ways as f64 / total_ways as f64
}

pub fn solve() -> String {
    let prob = win_probability(9, 4, 6, 6);
    format!("{prob:.7}")
}

pub fn solve_default() -> String {
    solve()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert!((win_probability(1, 4, 1, 4) - 6.0 / 16.0).abs() < 1e-10);
        assert!((win_probability(1, 6, 1, 6) - 15.0 / 36.0).abs() < 1e-10);
    }

    #[test]
    fn test_solution() {
        assert_eq!("0.5731441", solve_default());
    }
}
