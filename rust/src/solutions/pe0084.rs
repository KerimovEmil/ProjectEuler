use std::fmt::Write as _;

use crate::util::timeit;

const TOTAL: usize = 40;
const COMMUNITY_CHEST: [usize; 3] = [2, 17, 33];
const CHANCE: [usize; 3] = [7, 22, 36];
const GO_TO_JAIL: [usize; 1] = [30];
const JAIL: usize = 10;
const UTILITY: [usize; 2] = [12, 28];

fn create_transition_matrix(die_sides: usize) -> [[f64; TOTAL]; TOTAL] {
    let mut matrix = [[0.0_f64; TOTAL]; TOTAL];
    let prob = 1.0 / (die_sides * die_sides) as f64;

    for (s, row) in matrix.iter_mut().enumerate() {
        for r1 in 1..=die_sides {
            for r2 in 1..=die_sides {
                let next_pos = (s + r1 + r2) % TOTAL;
                row[next_pos] += prob;
            }
        }
    }

    for &cc in &COMMUNITY_CHEST {
        for val in &mut matrix[cc] {
            *val *= 14.0 / 16.0;
        }
        matrix[cc][JAIL] += 1.0 / 16.0;
        matrix[cc][0] += 1.0 / 16.0;
    }

    for &ch in &CHANCE {
        for val in &mut matrix[ch] {
            *val *= 6.0 / 16.0;
        }
        matrix[ch][0] += 1.0 / 16.0;
        matrix[ch][JAIL] += 1.0 / 16.0;
        matrix[ch][11] += 1.0 / 16.0;
        matrix[ch][24] += 1.0 / 16.0;
        matrix[ch][39] += 1.0 / 16.0;
        matrix[ch][5] += 1.0 / 16.0;
        matrix[ch][(ch + TOTAL - 3) % TOTAL] += 1.0 / 16.0;
        let next_r = (((ch - 5) / 10) * 10 + 15) % TOTAL;
        matrix[ch][next_r] += 2.0 / 16.0;
        let next_u = if UTILITY[0] < ch && ch < UTILITY[1] {
            UTILITY[1]
        } else {
            UTILITY[0]
        };
        matrix[ch][next_u] += 1.0 / 16.0;
    }

    for &g2j in &GO_TO_JAIL {
        matrix[g2j] = [0.0; TOTAL];
        matrix[g2j][JAIL] = 1.0;
    }

    matrix
}

pub fn solve(die_sides: usize, top: usize) -> String {
    let matrix = create_transition_matrix(die_sides);

    let mut pi = [1.0 / TOTAL as f64; TOTAL];
    for _ in 0..10_000 {
        let mut next = [0.0_f64; TOTAL];
        for (i, row) in matrix.iter().enumerate() {
            let p = pi[i];
            for (j, &t) in row.iter().enumerate() {
                next[j] += p * t;
            }
        }
        let max_diff = pi
            .iter()
            .zip(next.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f64, f64::max);
        pi = next;
        if max_diff < 1e-14 {
            break;
        }
    }

    let mut indices: Vec<usize> = (0..TOTAL).collect();
    indices.sort_by(|&a, &b| pi[b].total_cmp(&pi[a]));

    let mut ans = String::with_capacity(top * 2);
    for idx in indices.into_iter().take(top) {
        let _ = write!(ans, "{idx:02}");
    }
    ans
}

pub fn solve_default() -> String {
    timeit("PE0084", || solve(4, 3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_6_dice_solution() {
        assert_eq!("102400", solve(6, 3));
    }

    #[test]
    fn test_solution() {
        assert_eq!("101524", solve_default());
    }
}
