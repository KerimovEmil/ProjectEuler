//! PROBLEM
//!
//! A positive integer n is called square-free, if no square of a prime divides n, thus
//! 1, 2, 3, 5, 6, 7, 10, 11 are square-free, but not 4, 8, 9, 12.
//!
//! How many square-free numbers are there below 2^50?
//!
//! ANSWER: 684465067343069

use crate::util::primes_upto;

fn isqrt_u64(n: u64) -> u64 {
    let mut x = (n as f64).sqrt() as u64;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

struct InclusionExclusion {
    limit: u64,
    p_list: Vec<u64>,
    p_sq_list: Vec<u64>,
}

impl InclusionExclusion {
    fn dfs(&self, idx: usize, prod: u64, sign: i64, total: &mut i64) {
        if idx >= self.p_sq_list.len() {
            return;
        }
        let max_p2 = self.limit / prod;
        if max_p2 < self.p_sq_list[idx] {
            return;
        }
        let max_p = isqrt_u64(max_p2);
        let max_idx = idx + self.p_list[idx..].partition_point(|&p| p <= max_p);

        let max_p2_for_2 = self.limit / (2 * prod);
        let idx_for_2 = if max_p2_for_2 >= self.p_sq_list[idx] {
            let max_p_for_2 = isqrt_u64(max_p2_for_2);
            idx + self.p_list[idx..max_idx].partition_point(|&p| p <= max_p_for_2)
        } else {
            idx
        };

        // Loop for terms where floor(limit / (prod * p^2)) >= 2 (may branch further)
        for i in idx..idx_for_2 {
            let p2 = self.p_sq_list[i];
            let new_prod = prod * p2;
            let val = self.limit / new_prod;
            *total += (val as i64) * sign;
            if i + 1 < self.p_sq_list.len() && self.p_sq_list[i + 1] <= val {
                self.dfs(i + 1, new_prod, -sign, total);
            }
        }

        // O(1) bulk count for leaf terms where floor(limit / (prod * p^2)) == 1
        let count_1 = max_idx - idx_for_2;
        if count_1 > 0 {
            *total += (count_1 as i64) * sign;
        }
    }
}

pub fn solve(n: u64) -> u64 {
    if n <= 1 {
        return 0;
    }
    let limit = n - 1;
    let sqrt_limit = isqrt_u64(limit);
    let p_list: Vec<u64> = primes_upto((sqrt_limit + 1) as usize)
        .into_iter()
        .map(|p| p as u64)
        .collect();
    let p_sq_list: Vec<u64> = p_list.iter().map(|&p| p * p).collect();

    // 1-prime terms
    let mut total: i64 =
        limit as i64 - p_sq_list.iter().map(|&p2| (limit / p2) as i64).sum::<i64>();

    let solver = InclusionExclusion {
        limit,
        p_list,
        p_sq_list,
    };

    for (i, &p1_sq) in solver.p_sq_list.iter().enumerate() {
        if i + 1 < solver.p_sq_list.len() && p1_sq > limit / solver.p_sq_list[i + 1] {
            break;
        }
        solver.dfs(i + 1, p1_sq, 1, &mut total);
    }

    total as u64
}

pub fn solve_default() -> String {
    solve(1u64 << 50).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("684465067343069", solve_default());
    }
}
