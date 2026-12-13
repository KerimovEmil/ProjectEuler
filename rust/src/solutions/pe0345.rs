//! PROBLEM
//!
//! We define the Matrix Sum of a matrix as the maximum possible sum of matrix elements
//! such that none of the selected elements share the same row or column.
//!
//! For example, the Matrix Sum of the 5x5 example matrix equals 3315.
//!
//! Find the Matrix Sum of the given 15x15 matrix.
//!
//! ANSWER: 13938

const DEFAULT_MATRIX: [[i64; 15]; 15] = [
    [
        7, 53, 183, 439, 863, 497, 383, 563, 79, 973, 287, 63, 343, 169, 583,
    ],
    [
        627, 343, 773, 959, 943, 767, 473, 103, 699, 303, 957, 703, 583, 639, 913,
    ],
    [
        447, 283, 463, 29, 23, 487, 463, 993, 119, 883, 327, 493, 423, 159, 743,
    ],
    [
        217, 623, 3, 399, 853, 407, 103, 983, 89, 463, 290, 516, 212, 462, 350,
    ],
    [
        960, 376, 682, 962, 300, 780, 486, 502, 912, 800, 250, 346, 172, 812, 350,
    ],
    [
        870, 456, 192, 162, 593, 473, 915, 45, 989, 873, 823, 965, 425, 329, 803,
    ],
    [
        973, 965, 905, 919, 133, 673, 665, 235, 509, 613, 673, 815, 165, 992, 326,
    ],
    [
        322, 148, 972, 962, 286, 255, 941, 541, 265, 323, 925, 281, 601, 95, 973,
    ],
    [
        445, 721, 11, 525, 473, 65, 511, 164, 138, 672, 18, 428, 154, 448, 848,
    ],
    [
        414, 456, 310, 312, 798, 104, 566, 520, 302, 248, 694, 976, 430, 392, 198,
    ],
    [
        184, 829, 373, 181, 631, 101, 969, 613, 840, 740, 778, 458, 284, 760, 390,
    ],
    [
        821, 461, 843, 513, 17, 901, 711, 993, 293, 157, 274, 94, 192, 156, 574,
    ],
    [
        34, 124, 4, 878, 450, 476, 712, 914, 838, 669, 875, 299, 823, 329, 699,
    ],
    [
        815, 559, 813, 459, 522, 788, 168, 586, 966, 232, 308, 833, 251, 631, 107,
    ],
    [
        813, 883, 451, 509, 615, 77, 281, 613, 459, 205, 380, 274, 302, 35, 805,
    ],
];

/// Solves the maximum-weight linear assignment problem using the O(n^3) Hungarian algorithm.
pub fn solve<const N: usize>(matrix: &[[i64; N]; N]) -> i64 {
    let max_val = matrix
        .iter()
        .flat_map(|row| row.iter())
        .copied()
        .max()
        .unwrap_or(0);

    let mut u = vec![0i64; N + 1];
    let mut v = vec![0i64; N + 1];
    let mut p = vec![0usize; N + 1];
    let mut way = vec![0usize; N + 1];

    for i in 1..=N {
        p[0] = i;
        let mut j0 = 0usize;
        let mut minv = vec![i64::MAX; N + 1];
        let mut used = vec![false; N + 1];

        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = i64::MAX;
            let mut j1 = 0usize;

            for j in 1..=N {
                if !used[j] {
                    let cost = max_val - matrix[i0 - 1][j - 1];
                    let cur = cost - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }

            for j in 0..=N {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }

            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }

        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }

    (1..=N).map(|j| matrix[p[j] - 1][j - 1]).sum()
}

pub fn solve_default() -> String {
    solve(&DEFAULT_MATRIX).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        let sample = [
            [7, 53, 183, 439, 863],
            [497, 383, 563, 79, 973],
            [287, 63, 343, 169, 583],
            [627, 343, 773, 959, 943],
            [767, 473, 103, 699, 303],
        ];
        assert_eq!(3315, solve(&sample));
    }

    #[test]
    fn test_solution() {
        assert_eq!("13938", solve_default());
    }
}
