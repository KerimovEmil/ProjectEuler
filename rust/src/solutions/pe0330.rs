use crate::util::{mod_inv, timeit};

fn crt(residues: &[u64], moduli: &[u64]) -> u64 {
    let m: u64 = moduli.iter().product();
    let m128 = u128::from(m);
    let mut total = 0u128;
    for (&r, &p) in residues.iter().zip(moduli.iter()) {
        let m_i = m / p;
        let inv = mod_inv(m_i % p, p);
        total = (total + u128::from(r) * u128::from(m_i) * u128::from(inv)) % m128;
    }
    total as u64
}

pub fn solve(prime_list: &[u64], n: u64) -> u64 {
    let mut a_mod_list = Vec::with_capacity(prime_list.len());
    let mut b_mod_list = Vec::with_capacity(prime_list.len());

    for &p in prime_list {
        let n_mod = if n >= p {
            ((n - p) % (p * (p - 1)) + p) as usize
        } else {
            n as usize
        };
        let pu = p as usize;
        let pi = p as i64;

        let mut binom = vec![vec![0i64; pu]; pu];
        for i in 0..pu {
            binom[i][0] = 1;
            for j in 1..=i {
                binom[i][j] = (binom[i - 1][j - 1] + binom[i - 1][j]) % pi;
            }
        }

        let mut fact = vec![1i64; pu];
        for i in 1..pu {
            fact[i] = (fact[i - 1] * i as i64) % pi;
        }

        let mut a = vec![0i64; n_mod + 1];
        let mut b = vec![0i64; n_mod + 1];
        a[0] = 1 % pi;
        b[0] = (pi - 1) % pi;

        let max_n1 = n_mod / pu;
        let mut s_a = vec![vec![0i64; pu]; max_n1 + 1];
        let mut s_b = vec![vec![0i64; pu]; max_n1 + 1];

        for cur_n in 1..=n_mod {
            let n1 = cur_n / pu;
            let n0 = cur_n % pu;

            let mut a_sum = if cur_n < pu { fact[cur_n] } else { 0 };
            let mut b_sum = -1i64;

            for (k1, &c1) in binom[n1].iter().enumerate().take(n1) {
                if c1 != 0 {
                    a_sum += c1 * s_a[k1][n0];
                    b_sum += c1 * s_b[k1][n0];
                }
            }

            let n1_p = n1 * pu;
            for (k0, &c0) in binom[n0].iter().enumerate().take(n0) {
                let k = n1_p + k0;
                a_sum += c0 * a[k];
                b_sum += c0 * (b[k] - fact[n0 - k0]);
            }

            a[cur_n] = a_sum.rem_euclid(pi);
            b[cur_n] = b_sum.rem_euclid(pi);

            if n0 == pu - 1 || cur_n == n_mod {
                for (row_n0, b_row) in binom.iter().enumerate() {
                    let mut sa = 0i64;
                    let mut sb = 0i64;
                    for (k0, &b_val) in b_row.iter().enumerate().take(row_n0 + 1) {
                        let k = n1_p + k0;
                        if k <= n_mod {
                            sa += b_val * a[k];
                            sb += b_val * b[k];
                        }
                    }
                    s_a[n1][row_n0] = sa.rem_euclid(pi);
                    s_b[n1][row_n0] = sb.rem_euclid(pi);
                }
            }
        }

        a_mod_list.push(a[n_mod] as u64);
        b_mod_list.push(b[n_mod] as u64);
    }

    let a_total = crt(&a_mod_list, prime_list);
    let b_total = crt(&b_mod_list, prime_list);
    let mod_m: u64 = prime_list.iter().product();

    (a_total + b_total) % mod_m
}

pub fn solve_default() -> String {
    const PRIMES: [u64; 5] = [7, 11, 73, 101, 137];
    timeit("PE0330", || solve(&PRIMES, 1_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        const PRIMES: [u64; 5] = [7, 11, 73, 101, 137];
        assert_eq!(64_356_042, solve(&PRIMES, 10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("15955822", solve_default());
    }
}
