use crate::util::{primes_upto, timeit};

fn get_fibonacci(n: usize) -> Vec<usize> {
    let mut fib = Vec::with_capacity(n + 1);
    fib.push(0);
    if n >= 1 {
        fib.push(1);
    }
    for i in 2..=n {
        fib.push(fib[i - 1] + fib[i - 2]);
    }
    fib
}

pub fn compute_s(max_k: usize, modulus: u64) -> Vec<u64> {
    let primes = primes_upto(max_k);
    let mut dp = vec![0u64; max_k + 1];
    dp[0] = 1;

    for p in primes {
        let p64 = p as u64;
        for i in p..=max_k {
            dp[i] = (dp[i] + p64 * dp[i - p]) % modulus;
        }
    }

    dp
}

pub fn solve(max_fib_index: usize, modulus: u64) -> u64 {
    let fib = get_fibonacci(max_fib_index);
    let max_k = fib[max_fib_index];
    let dp = compute_s(max_k, modulus);
    (2..=max_fib_index).fold(0u64, |acc, k| (acc + dp[fib[k]]) % modulus)
}

pub fn solve_default() -> String {
    timeit("PE0618", || solve(24, 1_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        let dp = compute_s(8, 1_000_000_000);
        assert_eq!(0, dp[1]);
        assert_eq!(2, dp[2]);
        assert_eq!(3, dp[3]);
        assert_eq!(11, dp[5]);
        assert_eq!(49, dp[8]);
    }

    #[test]
    fn test_solution() {
        assert_eq!("634212216", solve_default());
    }
}
