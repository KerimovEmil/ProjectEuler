use crate::util::{mod_inv, timeit};

fn dfs(
    idx: usize,
    roots_per_p: &[Vec<u128>],
    weights: &[u128],
    n_val: u128,
    cur_sum: u128,
    total_sum: &mut u128,
) {
    if idx == roots_per_p.len() {
        if cur_sum > 1 && cur_sum < n_val {
            *total_sum += cur_sum;
        }
        return;
    }
    let w = weights[idx];
    for &a in &roots_per_p[idx] {
        let next_sum = (cur_sum + a * w) % n_val;
        dfs(idx + 1, roots_per_p, weights, n_val, next_sum, total_sum);
    }
}

pub fn solve(primes: &[u64]) -> u128 {
    let n_val: u128 = primes.iter().map(|&p| u128::from(p)).product();

    let roots_per_p: Vec<Vec<u128>> = primes
        .iter()
        .map(|&p| {
            let p128 = u128::from(p);
            (1..p128)
                .filter(|&x| (x * x * x) % p128 == 1)
                .collect::<Vec<_>>()
        })
        .collect();

    let weights: Vec<u128> = primes
        .iter()
        .map(|&p| {
            let p128 = u128::from(p);
            let m_i = n_val / p128;
            let inv_i = u128::from(mod_inv((m_i % p128) as u64, p));
            (m_i * inv_i) % n_val
        })
        .collect();

    let mut total_sum = 0u128;
    dfs(0, &roots_per_p, &weights, n_val, 0, &mut total_sum);
    total_sum
}

pub fn solve_default() -> String {
    const PRIMES: [u64; 14] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43];
    timeit("PE0271", || solve(&PRIMES)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        assert_eq!(363, solve(&[7, 13]));
    }

    #[test]
    fn test_solution() {
        assert_eq!("4617456485273129588", solve_default());
    }
}
