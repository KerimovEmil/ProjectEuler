//! PROBLEM
//!
//! For a positive integer n, let sigma_2(n) be the sum of the squares of its divisors.
//! For example, sigma_2(10) = 1 + 4 + 25 + 100 = 130.
//!
//! Find the sum of all n, 0 < n < 64,000,000 such that sigma_2(n) is a perfect square.
//!
//! ANSWER: 1922364685

use crate::util::primes_upto;

pub fn solve(limit: usize) -> u64 {
    let limit_sqrt = limit.isqrt();
    let small_primes = primes_upto(limit_sqrt);

    let mut sigma2 = vec![1u64; limit];
    let mut rem: Vec<u32> = (0..limit as u32).collect();

    for p in small_primes {
        let p_u64 = p as u64;
        let p_u32 = p as u32;
        let p2 = p_u64 * p_u64;

        let mut factor_table = vec![1u64];
        let mut p_pow = p_u64;
        let mut cur_term = 1u64;
        let mut cur_p2 = 1u64;
        while p_pow < limit as u64 {
            cur_p2 *= p2;
            cur_term += cur_p2;
            factor_table.push(cur_term);
            p_pow = p_pow.saturating_mul(p_u64);
        }

        let mut m = p;
        while m < limit {
            let mut r = rem[m];
            let mut e = 0usize;
            while r.is_multiple_of(p_u32) {
                r /= p_u32;
                e += 1;
            }
            rem[m] = r;
            sigma2[m] *= factor_table[e];
            m += p;
        }
    }

    let mut total = 0u64;
    for n in 1..limit {
        let mut s = sigma2[n];
        let r = u64::from(rem[n]);
        if r > 1 {
            s *= 1 + r * r;
        }
        let root = s.isqrt();
        if root * root == s {
            total += n as u64;
        }
    }

    total
}

pub fn solve_default() -> String {
    solve(64_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() {
        assert_eq!(43, solve(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1922364685", solve_default());
    }
}
