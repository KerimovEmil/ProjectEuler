use crate::util::timeit;

const DEFAULT_LIMIT: usize = 100_000_000;
const DEFAULT_MOD: u64 = 1_000_000_007;

fn isqrt_usize(n: usize) -> usize {
    let mut x = (n as f64).sqrt() as usize;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

fn compute_f(k: usize, modulus: u64) -> u64 {
    if k < 2 {
        return if k == 1 { 2 % modulus } else { 0 };
    }

    let max_i = (k - 1) / 2;
    let mut sieve = vec![true; max_i + 1];
    sieve[0] = false;
    let sqrt_k = isqrt_usize(k);
    for i in 1..=(sqrt_k / 2) {
        if sieve[i] {
            let p = 2 * i + 1;
            let mut j = (p * p - 1) / 2;
            while j <= max_i {
                sieve[j] = false;
                j += p;
            }
        }
    }

    let k_u64 = k as u64;
    let sqrt_k_u64 = sqrt_k as u64;

    let mut ans = 2 % modulus;
    let mut p2 = 1u64;
    while p2 * 2 <= k_u64 {
        p2 *= 2;
    }
    ans = (ans * (p2 % modulus)) % modulus;

    for (i, &is_p) in sieve.iter().enumerate().skip(1) {
        if !is_p {
            continue;
        }
        let p = (2 * i + 1) as u64;
        if p <= sqrt_k_u64 {
            let mut pw = p;
            while pw * p <= k_u64 {
                pw *= p;
            }
            ans = (ans * (pw % modulus)) % modulus;
        } else {
            ans = (ans * (p % modulus)) % modulus;
        }
    }

    ans
}

pub fn solve(limit: usize, modulus: u64) -> u64 {
    timeit("PE0772", || compute_f(limit, modulus))
}

pub fn solve_default() -> String {
    solve(DEFAULT_LIMIT, DEFAULT_MOD).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(12, compute_f(3, DEFAULT_MOD));
        assert_eq!(120, compute_f(6, DEFAULT_MOD));
    }

    #[test]
    fn test_solution() {
        assert_eq!("83985379", solve_default());
    }
}
