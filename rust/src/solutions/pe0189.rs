//! PROBLEM
//!
//! Consider a triangular grid of 64 unit equilateral triangles (side length 8).
//! We wish to colour the interior of each triangle with one of three colours: red, green or blue,
//! so that no two neighbouring triangles (sharing an edge) have the same colour.
//!
//! A colouring C' obtained from a colouring C by rotation or reflection is considered distinct
//! from C unless the two are identical.
//!
//! How many distinct valid colourings are there for the configuration of 64 triangles?
//!
//! ANSWER: 10834893628237824

pub fn solve(n: usize) -> u64 {
    if n == 0 {
        return 0;
    }
    if n == 1 {
        return 3;
    }

    // Precompute down-triangle valid coloring count: 3 - |{a, b, c}|
    let mut w = [[[0u64; 3]; 3]; 3];
    for (a, plane) in w.iter_mut().enumerate() {
        for (b, row) in plane.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                let distinct = if a == b && b == c {
                    1
                } else if a == b || b == c || a == c {
                    2
                } else {
                    3
                };
                *cell = 3 - distinct;
            }
        }
    }

    // dp[state] = number of valid colorings for the frontier of up-triangles.
    // Top triangle is fixed to color 0 (multiplied by 3 at the end by symmetry).
    let mut dp = vec![1u64, 0, 0];

    for r in 2..=n {
        let pow3_r_minus_1 = 3usize.pow((r - 1) as u32);
        let sz = pow3_r_minus_1 * 3;
        let mut cur_dp = vec![0u64; sz];

        // Step 0: expand state from length r-1 to length r by choosing v_0
        for (st, &count) in dp.iter().enumerate() {
            if count > 0 {
                cur_dp[st * 3] += count;
                cur_dp[st * 3 + 1] += count;
                cur_dp[st * 3 + 2] += count;
            }
        }

        // Steps 1 to r-1: choose v_j and resolve down-triangle D_{r, j-1}
        for _ in 1..r {
            let mut next_dp = vec![0u64; sz];
            for (st, &count) in cur_dp.iter().enumerate() {
                if count == 0 {
                    continue;
                }
                let v_prev = st % 3;
                let st1 = st / 3;
                let u_prev = st1 % 3;
                let rest = st1 / 3;
                let w_row = w[v_prev][u_prev];
                let base_nst = rest * 3 + v_prev * pow3_r_minus_1;
                for (vj, &ways) in w_row.iter().enumerate() {
                    if ways > 0 {
                        next_dp[base_nst + vj] += count * ways;
                    }
                }
            }
            cur_dp = next_dp;
        }

        // Rotate cyclic frontier to align canonical coordinate order (v_0, ..., v_{r-1})
        dp = vec![0u64; sz];
        for (st, &count) in cur_dp.iter().enumerate() {
            if count > 0 {
                let rot = (st / 3) + (st % 3) * pow3_r_minus_1;
                dp[rot] += count;
            }
        }
    }

    3 * dp.iter().sum::<u64>()
}

pub fn solve_default() -> String {
    solve(8).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(3, solve(1));
        assert_eq!(24, solve(2));
        assert_eq!(528, solve(3));
        assert_eq!(31_968, solve(4));
    }

    #[test]
    fn test_solution() {
        assert_eq!("10834893628237824", solve_default());
    }
}
