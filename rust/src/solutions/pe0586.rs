use std::collections::{BTreeMap, HashMap};

use crate::util::{prime_sieve, timeit};

fn isqrt(n: u64) -> u64 {
    let mut x = (n as f64).sqrt() as u64;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

fn get_divisors(n: u64) -> Vec<u64> {
    (2..=n).filter(|&d| n.is_multiple_of(d)).collect()
}

fn get_partitions(rem_d: u64, min_d: u64) -> Vec<Vec<u64>> {
    if rem_d == 1 {
        return vec![Vec::new()];
    }
    let mut parts = Vec::new();
    for d in get_divisors(rem_d) {
        if d >= min_d {
            for sub in get_partitions(rem_d / d, d) {
                let mut part = Vec::with_capacity(sub.len() + 1);
                part.push(d);
                part.extend(sub);
                parts.push(part);
            }
        }
    }
    parts
}

fn get_target_patterns(r: u64) -> Vec<Vec<u64>> {
    let mut target_cases = Vec::new();

    let d_even = 2 * r;
    for p in get_partitions(d_even, 2) {
        let exps: Vec<u64> = p.into_iter().map(|d| d - 1).collect();
        if exps.iter().any(|&e| !e.is_multiple_of(2)) {
            target_cases.push(exps);
        }
    }

    let d_odd = 2 * r + 1;
    for p in get_partitions(d_odd, 2) {
        let exps: Vec<u64> = p.into_iter().map(|d| d - 1).collect();
        if exps.iter().all(|&e| e.is_multiple_of(2)) {
            target_cases.push(exps);
        }
    }

    target_cases
}

fn direct_form(n: u64, r: u64) -> u64 {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    let max_a = (((5.0 + 4.0 * n as f64).sqrt() - 3.0) / 2.0) as u64;

    for a in 1..=max_a {
        let max_b_real = (((5.0 * (a as f64) * (a as f64) + 4.0 * n as f64).sqrt()
            - 3.0 * a as f64)
            / 2.0) as u64;
        let max_b = max_b_real.min(a - 1);
        for b in 1..=max_b {
            let t = a * a + 3 * a * b + b * b;
            *counts.entry(t).or_insert(0) += 1;
        }
    }

    counts.values().filter(|&&v| v == r).count() as u64
}

fn setup_sieve(max_n: u64) -> (Vec<u64>, Vec<u64>) {
    let w_limit = isqrt(max_n) as usize + 1;
    let prime_limit = (w_limit as u64)
        .max(max_n / 209 + 1)
        .clamp(1000, 32_000_000) as usize;

    let is_prime = prime_sieve(prime_limit - 1);
    let split_primes: Vec<u64> = is_prime
        .iter()
        .enumerate()
        .filter_map(|(i, &p)| (p && (i % 5 == 1 || i % 5 == 4)).then_some(i as u64))
        .collect();

    let mut valid = vec![1u8; w_limit];
    valid[0] = 0;
    for &p in &split_primes {
        let p_usize = p as usize;
        if p_usize >= w_limit {
            break;
        }
        let mut j = p_usize;
        while j < w_limit {
            valid[j] = 0;
            j += p_usize;
        }
    }

    let mut pref = Vec::with_capacity(w_limit);
    let mut acc = 0u64;
    for &v in &valid {
        acc += u64::from(v);
        pref.push(acc);
    }

    (split_primes, pref)
}

fn count_y(x: u64, pref: &[u64]) -> u64 {
    if x == 0 {
        return 0;
    }
    let w = isqrt(x) as usize;
    let w5 = isqrt(x / 5) as usize;
    pref[w] + pref[w5]
}

fn sum_last_prime_intervals(
    base_prod: u64,
    p_min: u64,
    max_n: u64,
    used: &[u64],
    split_primes: &[u64],
    pref: &[u64],
) -> u64 {
    let max_last_p = max_n / base_prod;
    if max_last_p < p_min {
        return 0;
    }

    let mut cur_high = max_last_p;
    let mut x_val = 1u64;
    let mut subtotal = 0u64;

    while cur_high >= p_min {
        let next_high = max_last_p / (x_val + 1);
        let low = (p_min - 1).max(next_high);
        let high = cur_high;
        if high > low {
            let hi_idx = split_primes.partition_point(|&p| p <= high);
            let lo_idx = split_primes.partition_point(|&p| p <= low);
            let mut c = (hi_idx - lo_idx) as u64;
            for &u in used {
                if u > low && u <= high {
                    c -= 1;
                }
            }
            if c > 0 {
                subtotal += c * count_y(x_val, pref);
            }
        }
        cur_high = low;
        x_val += 1;
    }

    subtotal
}

fn mul_pow_le(mut acc: u64, p: u64, exp: u32, max_n: u64) -> Option<u64> {
    for _ in 0..exp {
        if acc > max_n / p {
            return None;
        }
        acc *= p;
    }
    Some(acc)
}

struct SearchContext<'a> {
    groups: &'a [(u64, usize)],
    max_n: u64,
    split_primes: &'a [u64],
    pref: &'a [u64],
}

impl<'a> SearchContext<'a> {
    fn search_pattern(&self, exp_idx: usize, used: &mut Vec<u64>, cur_m: u64) -> u64 {
        if exp_idx == self.groups.len() {
            return count_y(self.max_n / cur_m, self.pref);
        }
        let (e, k) = self.groups[exp_idx];
        self.choose_primes(exp_idx, e, k, 0, cur_m, used)
    }

    fn choose_primes(
        &self,
        exp_idx: usize,
        e: u64,
        rem_k: usize,
        min_p_idx: usize,
        cur_prod: u64,
        used: &mut Vec<u64>,
    ) -> u64 {
        if rem_k == 0 {
            return self.search_pattern(exp_idx + 1, used, cur_prod);
        }

        if rem_k == 1 && exp_idx == self.groups.len() - 1 && e == 1 {
            if min_p_idx < self.split_primes.len() {
                let p_min = self.split_primes[min_p_idx];
                return sum_last_prime_intervals(
                    cur_prod,
                    p_min,
                    self.max_n,
                    used,
                    self.split_primes,
                    self.pref,
                );
            }
            return 0;
        }

        let mut total = 0u64;
        let total_exp = (e as u32) * (rem_k as u32);
        let single_exp = e as u32;

        for idx in min_p_idx..self.split_primes.len() {
            let p = self.split_primes[idx];
            if used.contains(&p) {
                continue;
            }
            if mul_pow_le(cur_prod, p, total_exp, self.max_n).is_none() {
                break;
            }
            let next_prod =
                mul_pow_le(cur_prod, p, single_exp, self.max_n).expect("product fits within max_n");
            used.push(p);
            total += self.choose_primes(exp_idx, e, rem_k - 1, idx + 1, next_prod, used);
            used.pop();
        }

        total
    }
}

fn fast_form(max_n: u64, r: u64) -> u64 {
    let (split_primes, pref) = setup_sieve(max_n);
    let target_cases = get_target_patterns(r);
    let mut total = 0u64;

    for pattern in target_cases {
        let mut counts: BTreeMap<u64, usize> = BTreeMap::new();
        for e in pattern {
            *counts.entry(e).or_insert(0) += 1;
        }
        let groups: Vec<(u64, usize)> = counts.into_iter().rev().collect();
        let ctx = SearchContext {
            groups: &groups,
            max_n,
            split_primes: &split_primes,
            pref: &pref,
        };
        let mut used = Vec::new();
        total += ctx.search_pattern(0, &mut used, 1);
    }

    total
}

pub fn solve(n: u64, r: u64) -> u64 {
    if n <= 1000 {
        direct_form(n, r)
    } else {
        fast_form(n, r)
    }
}

pub fn solve_default() -> String {
    timeit("PE0586", || solve(1_000_000_000_000_000, 40)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_cases() {
        assert_eq!(0, solve(208, 2));
        assert_eq!(1, solve(209, 2));
        assert_eq!(237, solve(100_000, 4));
        assert_eq!(6, solve(1_000_000, 5));
        assert_eq!(50, solve(5_000_000, 5));
    }

    #[test]
    fn test_solution() {
        assert_eq!("82490213", solve_default());
    }
}
