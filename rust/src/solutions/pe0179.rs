//! PROBLEM
//!
//! Find the number of integers 1 < n < 10^7, for which n and n + 1 have the same number of
//! positive divisors.
//! For example, 14 has the positive divisors 1, 2, 7, 14 while 15 has 1, 3, 5, 15.
//!
//! ANSWER: 986262

use crate::util::primes_upto;

pub fn solve(n: usize) -> usize {
    let limit_sqrt = (n as f64).sqrt() as usize;
    let small_primes = primes_upto(limit_sqrt);

    let mut tau = vec![1u16; n + 1];
    let mut rem: Vec<u32> = (0..=n as u32).collect();

    for &p in &small_primes {
        let p_u32 = p as u32;
        let mut m = p;
        while m <= n {
            let mut r = rem[m] / p_u32;
            let mut e = 1u16;
            while r.is_multiple_of(p_u32) {
                r /= p_u32;
                e += 1;
            }
            rem[m] = r;
            tau[m] *= e + 1;
            m += p;
        }
    }

    for i in 2..=n {
        if rem[i] > 1 {
            tau[i] *= 2;
        }
    }

    (2..n).filter(|&i| tau[i] == tau[i + 1]).count()
}

pub fn solve_default() -> String {
    solve(10_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        assert_eq!(2, solve(15));
    }

    #[test]
    fn test_solution() {
        assert_eq!("986262", solve_default());
    }
}
