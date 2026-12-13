//! PROBLEM
//!
//! Consider the divisors of 30: 1, 2, 3, 5, 6, 10, 15, 30.
//! It can be seen that for every divisor d of 30, d + 30/d is prime.
//!
//! Find the sum of all positive integers n not exceeding 100,000,000
//! such that for every divisor d of n, d + n/d is prime.
//!
//! ANSWER: 1739023853137

use crate::util::prime_sieve;

pub fn solve(max_int: usize) -> u64 {
    if max_int == 0 {
        return 0;
    }

    let is_p = prime_sieve(max_int + 1);
    let sqrt_limit = max_int.isqrt();
    let small_primes: Vec<usize> = (2..=sqrt_limit).filter(|&p| is_p[p]).collect();

    let mut ans = 1u64; // n = 1 (1 + 1/1 = 2 is prime)
    let mut divs: Vec<usize> = Vec::with_capacity(64);

    for p in (3..=max_int + 1).step_by(4) {
        if !is_p[p] {
            continue;
        }
        let n = p - 1;
        if !is_p[2 + n / 2] {
            continue;
        }

        // Quick modular filters on small prime factors
        if n.is_multiple_of(3) && !is_p[3 + n / 3] {
            continue;
        }
        if n.is_multiple_of(5) && !is_p[5 + n / 5] {
            continue;
        }
        if n.is_multiple_of(7) && !is_p[7 + n / 7] {
            continue;
        }
        if n.is_multiple_of(11) && !is_p[11 + n / 11] {
            continue;
        }

        // Factorize square-free n and test divisors on the fly
        let mut temp = n;
        divs.clear();
        divs.push(1);
        let mut valid = true;

        for &pr in &small_primes {
            if pr * pr > temp {
                break;
            }
            if temp.is_multiple_of(pr) {
                temp /= pr;
                if temp.is_multiple_of(pr) {
                    // Not square-free
                    valid = false;
                    break;
                }
                if !is_p[pr + n / pr] {
                    valid = false;
                    break;
                }
                let old_len = divs.len();
                for idx in 0..old_len {
                    let nd = divs[idx] * pr;
                    if nd > 2 && !is_p[nd + n / nd] {
                        valid = false;
                        break;
                    }
                    divs.push(nd);
                }
                if !valid {
                    break;
                }
            }
        }

        if !valid {
            continue;
        }

        if temp > 1 {
            if !is_p[temp + n / temp] {
                continue;
            }
            for &d in &divs {
                let nd = d * temp;
                if nd > 2 && !is_p[nd + n / nd] {
                    valid = false;
                    break;
                }
            }
            if !valid {
                continue;
            }
        }

        ans += n as u64;
    }

    ans
}

pub fn solve_default() -> String {
    solve(100_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("1739023853137", solve_default());
    }
}
