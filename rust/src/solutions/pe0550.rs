use std::collections::HashSet;

use crate::util::{mod_inv, mod_pow, primes_upto, timeit};

fn compute_grundy_by_omega(max_omega: usize) -> Vec<usize> {
    let mut g = vec![0usize; max_omega + 1];
    let mut v_seen: HashSet<usize> = HashSet::new();
    let mut v_list: Vec<usize> = Vec::new();

    for slot in g.iter_mut().skip(1) {
        let mut moves: HashSet<usize> = HashSet::new();
        for (i, &vi) in v_list.iter().enumerate() {
            for &vj in &v_list[i..] {
                moves.insert(vi ^ vj);
            }
        }
        let mut mex = 0usize;
        while moves.contains(&mex) {
            mex += 1;
        }
        *slot = mex;
        if v_seen.insert(mex) {
            v_list.push(mex);
        }
    }
    g
}

fn fwht_mod(a: &mut [u64], modulo: u64) {
    let sz = a.len();
    let mut h = 1usize;
    while h < sz {
        for i in (0..sz).step_by(h * 2) {
            for j in i..(i + h) {
                let x = a[j];
                let y = a[j + h];
                a[j] = (x + y) % modulo;
                a[j + h] = (x + modulo - y) % modulo;
            }
        }
        h *= 2;
    }
}

fn ifwht_mod(a: &mut [u64], modulo: u64) {
    let inv_sz = mod_inv(a.len() as u64, modulo);
    fwht_mod(a, modulo);
    let m128 = u128::from(modulo);
    let inv128 = u128::from(inv_sz);
    for x in a.iter_mut() {
        *x = ((u128::from(*x) * inv128) % m128) as u64;
    }
}

pub fn compute_f(n: usize, k: u64, modulo: u64) -> u64 {
    let max_omega = ((usize::BITS - n.leading_zeros()) as usize).max(5);
    let g = compute_grundy_by_omega(max_omega);

    let primes = primes_upto(n);
    let mut omega = vec![0u8; n + 1];
    for &p in &primes {
        let mut pk = p;
        while pk <= n {
            for m in (pk..=n).step_by(pk) {
                omega[m] += 1;
            }
            match pk.checked_mul(p) {
                Some(next) => pk = next,
                None => break,
            }
        }
    }

    let mut omega_counts = vec![0u64; max_omega + 1];
    for &om in &omega[2..] {
        omega_counts[usize::from(om)] += 1;
    }

    let max_g = g.iter().copied().max().unwrap_or(0);
    let len = (max_g + 1).next_power_of_two().max(64);
    let mut poly = vec![0u64; len];
    for (om, &count) in omega_counts.iter().enumerate().skip(1) {
        if count > 0 {
            let g_val = g[om];
            poly[g_val] = (poly[g_val] + count) % modulo;
        }
    }

    fwht_mod(&mut poly, modulo);
    for x in &mut poly {
        *x = mod_pow(*x, k, modulo);
    }
    ifwht_mod(&mut poly, modulo);

    let losing = poly[0];
    let total = mod_pow((n - 1) as u64, k, modulo);
    (total + modulo - losing) % modulo
}

pub fn solve(n: usize, k: u64, modulo: u64) -> u64 {
    timeit("pe0550", || compute_f(n, k, modulo))
}

pub fn solve_default() -> String {
    solve(10_000_000, 1_000_000_000_000, 987_654_321).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(40_085, compute_f(10, 5, 987_654_321));
    }

    #[test]
    fn test_solution() {
        assert_eq!("328104836", solve_default());
    }
}
