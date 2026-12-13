const PRIMES: [u64; 14] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43];

fn dfs(
    prime_idx: usize,
    max_exp: u32,
    current_n: u64,
    current_divisors: u64,
    target_divisors: u64,
    best: &mut u64,
) {
    if current_divisors > target_divisors {
        if current_n < *best {
            *best = current_n;
        }
        return;
    }
    if prime_idx >= PRIMES.len() {
        return;
    }

    let p = PRIMES[prime_idx];
    let mut val = current_n;
    for exp in 1..=max_exp {
        match val.checked_mul(p) {
            Some(next_val) if next_val < *best => val = next_val,
            _ => break,
        }
        dfs(
            prime_idx + 1,
            exp,
            val,
            current_divisors * (2 * u64::from(exp) + 1),
            target_divisors,
            best,
        );
    }
}

/// Finds the least `n` such that the number of distinct positive integer solutions
/// to `1/x + 1/y = 1/n` exceeds `min_solutions`.
///
/// The number of distinct solutions is `(d(n^2) + 1) / 2`, where
/// `d(n^2) = prod_i (2 * a_i + 1)` for `n = prod_i p_i^{a_i}`.
pub fn solve(min_solutions: u64) -> u64 {
    let target_divisors = 2 * min_solutions - 1;
    let mut best = u64::MAX;
    dfs(0, 60, 1, 1, target_divisors, &mut best);
    best
}

pub fn solve_default() -> String {
    solve(1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("180180", solve_default());
    }
}
