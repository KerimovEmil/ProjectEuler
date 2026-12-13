//! PROBLEM
//!
//! Let f(N) be the number of points with integer coordinates that are on a circle passing
//! through (0,0), (N,0), (0,N), and (N,N).
//!
//! It can be shown that f(10000) = 36.
//!
//! What is the sum of all positive integers N <= 10^11 such that f(N) = 420?
//!
//! ANSWER: 271204031455541309

use crate::util::primes_upto;

fn compute_min_product(vals: &[u64], pows: &[u32]) -> Option<u64> {
    let mut base = 1u64;
    for (&b, &e) in vals.iter().zip(pows.iter()) {
        let p = b.checked_pow(e)?;
        base = base.checked_mul(p)?;
    }
    Some(base)
}

fn calc(
    opt: &[u32],
    test_num: u64,
    used_primes: &mut Vec<u64>,
    n: u64,
    ls_1mod4_primes: &[u64],
    prefix_sum: &[u64],
    ans_sum: &mut u128,
) {
    if let Some((&exp, rest)) = opt.split_first() {
        for &prime in ls_1mod4_primes {
            if used_primes.contains(&prime) {
                continue;
            }
            let Some(p_pow) = prime.checked_pow(exp) else {
                break;
            };
            let Some(new_test_num) = test_num.checked_mul(p_pow) else {
                break;
            };
            if new_test_num > n {
                break;
            }
            used_primes.push(prime);
            calc(
                rest,
                new_test_num,
                used_primes,
                n,
                ls_1mod4_primes,
                prefix_sum,
                ans_sum,
            );
            used_primes.pop();
        }
    } else {
        let limit = (n / test_num) as usize;
        *ans_sum += u128::from(test_num) * u128::from(prefix_sum[limit]);
    }
}

pub fn solve(n: u64) -> u128 {
    let opts: &[&[u32]] = &[&[3, 2, 1], &[7, 3], &[10, 2], &[52], &[17, 1]];
    let mins = [5u64, 13, 17];

    let true_opts: Vec<&[u32]> = opts
        .iter()
        .copied()
        .filter(|opt| compute_min_product(&mins, opt).is_some_and(|v| v <= n))
        .collect();

    if true_opts.is_empty() {
        return 0;
    }

    let min_factor_option = true_opts
        .iter()
        .filter_map(|opt| compute_min_product(&mins, opt))
        .min()
        .unwrap();
    let max_mult = (n / min_factor_option) as usize;

    let min_prefix_option = true_opts
        .iter()
        .filter_map(|opt| compute_min_product(&mins, &opt[..opt.len() - 1]))
        .min()
        .unwrap();
    let largest_1mod4_prime = (n / min_prefix_option) + 1;

    let max_prime = largest_1mod4_prime.max((max_mult + 1) as u64) as usize;
    let available_primes = primes_upto(max_prime);
    let ls_1mod4_primes: Vec<u64> = available_primes
        .into_iter()
        .map(|p| p as u64)
        .filter(|&p| p % 4 == 1 && p <= largest_1mod4_prime)
        .collect();

    let mut is_valid = vec![true; max_mult + 1];
    is_valid[0] = false;
    for &p in &ls_1mod4_primes {
        let p_usize = p as usize;
        if p_usize > max_mult {
            break;
        }
        let mut num = p_usize;
        while num <= max_mult {
            is_valid[num] = false;
            num += p_usize;
        }
    }

    let mut prefix_sum = vec![0u64; max_mult + 1];
    let mut running = 0u64;
    for i in 1..=max_mult {
        if is_valid[i] {
            running += i as u64;
        }
        prefix_sum[i] = running;
    }

    let mut ans_sum = 0u128;
    let mut used_primes = Vec::with_capacity(4);
    for opt in &true_opts {
        calc(
            opt,
            1,
            &mut used_primes,
            n,
            &ls_1mod4_primes,
            &prefix_sum,
            &mut ans_sum,
        );
    }

    ans_sum
}

pub fn solve_default() -> String {
    solve(100_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_solution() {
        assert_eq!(30_875_234_922, solve(38_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("271204031455541309", solve_default());
    }
}
