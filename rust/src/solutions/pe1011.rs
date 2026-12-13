fn isqrt(n: usize) -> usize {
    let mut r = (n as f64).sqrt() as usize;
    while (r + 1) * (r + 1) <= n {
        r += 1;
    }
    while r * r > n {
        r -= 1;
    }
    r
}

fn compute_f(x: usize, y: usize, limit_sqrt: usize, f_table: &[Vec<u32>]) -> u32 {
    if x == 1 {
        return y as u32;
    }
    if x == 2 {
        return 2;
    }
    if x == y {
        return x as u32;
    }
    let k = y / x;
    if k == 1 {
        return x as u32;
    }
    if k == 2 {
        return 2;
    }
    if k <= x {
        if k <= limit_sqrt && x < f_table[k].len() && f_table[k][x] != 0 {
            return f_table[k][x];
        }
        compute_f(k, x, limit_sqrt, f_table)
    } else {
        if x <= limit_sqrt && k < f_table[x].len() && f_table[x][k] != 0 {
            return f_table[x][k];
        }
        compute_f(x, k, limit_sqrt, f_table)
    }
}

fn sum_linear(m: u128) -> u128 {
    m * (m + 1) / 2
}

fn sum_squares(m: u128) -> u128 {
    m * (m + 1) * (2 * m + 1) / 6
}

pub fn solve(n: usize) -> u64 {
    if n <= 1 {
        return 0;
    }

    let half = n / 2;
    let limit_sqrt = isqrt(n - 1);

    let mut f_table: Vec<Vec<u32>> = vec![Vec::new(); limit_sqrt + 1];
    for (x, tbl) in f_table.iter_mut().enumerate().skip(3) {
        let max_k = (n - 1) / (x * x);
        *tbl = vec![0u32; max_k + 1];
    }

    for x in 3..=limit_sqrt {
        let max_k = f_table[x].len() - 1;
        for k in 2..=max_k {
            let val = if k == 2 {
                2
            } else if k <= x {
                let q = x / k;
                if q == 1 {
                    k as u32
                } else if q == 2 {
                    2
                } else if q <= k {
                    compute_f(q, k, limit_sqrt, &f_table)
                } else {
                    compute_f(k, q, limit_sqrt, &f_table)
                }
            } else {
                let q = k / x;
                if q == 1 {
                    x as u32
                } else if q == 2 {
                    2
                } else if q < f_table[x].len() && f_table[x][q] != 0 {
                    f_table[x][q]
                } else if q <= x {
                    compute_f(q, x, limit_sqrt, &f_table)
                } else {
                    compute_f(x, q, limit_sqrt, &f_table)
                }
            };
            f_table[x][k] = val;
        }
    }

    let n128 = n as u128;
    let half128 = half as u128;

    // 1. Closed form for q = 1 cases: sum_{a=1}^{n-1} a * count(a, 1)
    let sum_part1 = (half128 - 1) * half128 * (half128 + 1) / 3;
    let sum_a = sum_linear(n128 - 1) - sum_linear(half128);
    let sum_a2 = sum_squares(n128 - 1) - sum_squares(half128);
    let sum_part2 = (n128 - 1) * sum_a - sum_a2;
    let sum_q1 = sum_part1 + sum_part2;

    // 2. a = 1, q in [2, n - 1]: f(1, q) = q
    let sum_a1 = (n128 - 1) * n128 / 2 - 1;

    // 3. Exact O(1) closed forms for d = 2 leveraging f(2, b) = 2 for all b >= 2
    let sum_a2_ge_4 = 2 * n128.saturating_sub(4);

    let third = (n / 3) as u128;
    let sum_count_a = if third >= 3 {
        sum_linear(third) - sum_linear(2)
    } else {
        0
    };

    let sum_count_b = if half128 > third {
        let cnt_terms = half128 - third;
        let sum_a_tail = sum_linear(half128) - sum_linear(third);
        n128 * cnt_terms - 2 * sum_a_tail
    } else {
        0
    };

    let sum_q2_a_ge_3 = 2 * (sum_count_a + sum_count_b);
    let mut sum_pairs = sum_a2_ge_4 + sum_q2_a_ge_3;

    // 4. Hyperbolic intervals for d >= 3
    for (d, tbl) in f_table.iter().enumerate().take(limit_sqrt + 1).skip(3) {
        let d128 = d as u128;
        let c_diag = if (d128 + 1) * d128 <= n128 {
            d128
        } else {
            n128 - d128 * d128
        };
        sum_pairs += c_diag * d128;

        let max_other = (n - 1) / d;
        if max_other <= d {
            continue;
        }

        let max_other128 = max_other as u128;
        let max_k = (n - 1) / (d * d);
        let m_cutoff = (n / (d + 1)) as u128;

        // k = 1 interval: d + 1 <= other <= min(max_other, 2d - 1)
        let other_end_k1 = max_other.min(2 * d - 1) as u128;
        if d128 < other_end_k1 {
            let c_sum_less = if other_end_k1 < max_other128 {
                (other_end_k1 - d128) * d128
            } else {
                (max_other128 - d128 - 1) * d128 + (n128 - max_other128 * d128)
            };

            let low = d128 + 1;
            let high = other_end_k1;
            let c_sum_greater = if high <= m_cutoff {
                (low + high) * (high - low + 1) / 2
            } else if low > m_cutoff {
                let cnt = high - low + 1;
                n128 * cnt - d128 * ((low + high) * cnt / 2)
            } else {
                let cnt1 = m_cutoff - low + 1;
                let cnt2 = high - m_cutoff;
                (low + m_cutoff) * cnt1 / 2 + n128 * cnt2
                    - d128 * ((m_cutoff + 1 + high) * cnt2 / 2)
            };

            sum_pairs += (c_sum_less + c_sum_greater) * d128;
        }

        // Intervals for k in [2, max_k]
        for (k, &f_val) in tbl.iter().enumerate().take(max_k + 1).skip(2) {
            let start = (k * d) as u128;
            let end = max_other.min((k + 1) * d - 1) as u128;
            if start > end {
                continue;
            }

            let c_sum_less = if end < max_other128 {
                (end - start + 1) * d128
            } else {
                (max_other128 - start) * d128 + (n128 - max_other128 * d128)
            };

            let c_sum_greater = if end <= m_cutoff {
                (start + end) * (end - start + 1) / 2
            } else if start > m_cutoff {
                let cnt = end - start + 1;
                n128 * cnt - d128 * ((start + end) * cnt / 2)
            } else {
                let cnt1 = m_cutoff - start + 1;
                let cnt2 = end - m_cutoff;
                (start + m_cutoff) * cnt1 / 2 + n128 * cnt2
                    - d128 * ((m_cutoff + 1 + end) * cnt2 / 2)
            };

            sum_pairs += (c_sum_less + c_sum_greater) * u128::from(f_val);
        }
    }

    let total_off_diag = sum_q1 + sum_a1 + sum_pairs;
    let diag = (n128 - 1) * n128 / 2;
    (diag + 2 * total_off_diag) as u64
}

pub fn solve_default() -> String {
    solve(3_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(343, solve(10));
        assert_eq!(269288, solve(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("6750031298491815420", solve_default());
    }
}
