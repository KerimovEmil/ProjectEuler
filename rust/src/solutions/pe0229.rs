//! PROBLEM
//!
//! Consider the number 3600. It is very special, because
//!   3600 = 48^2 +   36^2
//!   3600 = 20^2 + 2*40^2
//!   3600 = 30^2 + 3*30^2
//!   3600 = 45^2 + 7*15^2
//!
//! We are interested in the numbers n which admit representations of all four types:
//!   n = a_1^2 +   b_1^2
//!   n = a_2^2 + 2*b_2^2
//!   n = a_3^2 + 3*b_3^2
//!   n = a_7^2 + 7*b_7^2,
//! where the a_k and b_k are positive integers.
//!
//! There are 75373 such numbers that do not exceed 10^7.
//! How many such numbers are there that do not exceed 2*10^9?
//!
//! ANSWER: 11325263

use crate::util::primes_upto;

fn get_good_primes(max_n: u64) -> Vec<u64> {
    if max_n < 193 {
        return Vec::new();
    }

    let limit_sqrt = max_n.isqrt() as usize;
    let odd_base_primes: Vec<u64> = primes_upto(limit_sqrt)
        .into_iter()
        .skip(1) // skip 2
        .map(|p| p as u64)
        .collect();

    let seg_odds: usize = 1 << 19;
    let mut is_prime = vec![true; seg_odds];
    let mut good_primes = Vec::new();

    let mut low = 3u64;
    while low <= max_n {
        let high = (low + 2 * seg_odds as u64 - 2).min(max_n);
        let len = ((high - low) / 2 + 1) as usize;
        is_prime[..len].fill(true);

        for &p in &odd_base_primes {
            let p2 = p * p;
            if p2 > high {
                break;
            }
            let mut start = if p2 >= low { p2 } else { low.div_ceil(p) * p };
            if start.is_multiple_of(2) {
                start += p;
            }
            let mut idx = ((start - low) / 2) as usize;
            let step = p as usize;
            while idx < len {
                is_prime[idx] = false;
                idx += step;
            }
        }

        for (i, &prime) in is_prime[..len].iter().enumerate() {
            if prime {
                let val = low + 2 * i as u64;
                if matches!(val % 168, 1 | 25 | 121) {
                    good_primes.push(val);
                }
            }
        }

        low += 2 * seg_odds as u64;
    }

    good_primes
}

pub fn solve(max_n: u64) -> u64 {
    let good_primes = get_good_primes(max_n);
    let mut count = 0u64;

    // 1) k^2 * p1
    for &p1 in &good_primes {
        count += (max_n / p1).isqrt();
    }

    // 2) k^2 * p1 * p2
    let sq_n = max_n.isqrt();
    for (i, &p1) in good_primes.iter().enumerate() {
        if p1 > sq_n {
            break;
        }
        let max_p2 = max_n / p1;
        for &p2 in &good_primes[i + 1..] {
            if p2 > max_p2 {
                break;
            }
            count += (max_n / (p1 * p2)).isqrt();
        }
    }

    // 3) k^2 * p1 * p2 * p3
    for (i, &p1) in good_primes.iter().enumerate() {
        if p1 > max_n / (p1 * p1) {
            break;
        }
        for (j, &p2) in good_primes[i + 1..].iter().enumerate() {
            let c2 = p1 * p2;
            if p2 > max_n / c2 {
                break;
            }
            let max_p3 = max_n / c2;
            for &p3 in &good_primes[i + j + 2..] {
                if p3 > max_p3 {
                    break;
                }
                count += (max_n / (c2 * p3)).isqrt();
            }
        }
    }

    // 4) Square numbers m^2 <= max_n
    let sq_usize = sq_n as usize;
    let mut spf: Vec<usize> = (0..=sq_usize).collect();
    let sq_sq = sq_usize.isqrt();
    for i in 2..=sq_sq {
        if spf[i] == i {
            let mut j = i * i;
            while j <= sq_usize {
                if spf[j] == j {
                    spf[j] = i;
                }
                j += i;
            }
        }
    }

    for i in 60..=sq_usize {
        let mut temp = i;
        let mut has_d1 = false;
        let mut has_d2 = false;
        let mut has_d3 = false;
        let mut d7_good_count = 0u32;
        let mut exp2 = 0u32;

        while temp > 1 {
            let pr = spf[temp];
            let mut e = 0u32;
            while temp.is_multiple_of(pr) {
                temp /= pr;
                e += 1;
            }
            if pr == 2 {
                exp2 = e;
                has_d3 = true;
                d7_good_count += 1;
            } else {
                if pr % 4 == 1 {
                    has_d1 = true;
                }
                if pr % 8 == 1 || pr % 8 == 3 {
                    has_d2 = true;
                }
                if pr % 3 == 1 {
                    has_d3 = true;
                }
                if matches!(pr % 7, 1 | 2 | 4) {
                    d7_good_count += 1;
                }
            }
        }

        if has_d1 && has_d2 && has_d3 && (d7_good_count >= 2 || (d7_good_count == 1 && exp2 != 1)) {
            count += 1;
        }
    }

    count
}

pub fn solve_default() -> String {
    solve(2_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() {
        assert_eq!(75_373, solve(10_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("11325263", solve_default());
    }
}
