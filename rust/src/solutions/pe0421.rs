use crate::util::{prime_sieve, timeit};

#[inline]
fn mod_pow_u64(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut result = 1u64;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 {
            result = (result * base) % modulus;
        }
        base = (base * base) % modulus;
        exp >>= 1;
    }
    result
}

pub fn compute(n_limit: u64, prime_limit: usize) -> u128 {
    let sieve = prime_sieve(prime_limit);
    let mut total = 0u128;

    for (p_usize, &is_p) in sieve.iter().enumerate() {
        if !is_p {
            continue;
        }
        let p = p_usize as u64;
        let q = n_limit / p;
        let rem = n_limit % p;

        match (p - 1) % 15 {
            1 | 2 | 4 | 7 | 13 => {
                let cnt = u64::from(rem == p - 1);
                total += u128::from(p) * u128::from(q + cnt);
            }
            3 | 6 | 12 => {
                let exp = (p - 1) / 3;
                let mut w = mod_pow_u64(2, exp, p);
                if w == 1 {
                    w = mod_pow_u64(3, exp, p);
                    if w == 1 {
                        let mut g = 5u64;
                        loop {
                            w = mod_pow_u64(g, exp, p);
                            if w != 1 {
                                break;
                            }
                            g += 1;
                        }
                    }
                }
                let cnt = u64::from(rem == p - 1) + u64::from(p - w <= rem) + u64::from(w < rem);
                total += u128::from(p) * u128::from(3 * q + cnt);
            }
            10 => {
                let exp = (p - 1) / 5;
                let mut w = mod_pow_u64(2, exp, p);
                if w == 1 {
                    w = mod_pow_u64(3, exp, p);
                    if w == 1 {
                        let mut g = 5u64;
                        loop {
                            w = mod_pow_u64(g, exp, p);
                            if w != 1 {
                                break;
                            }
                            g += 1;
                        }
                    }
                }
                let w2 = (w * w) % p;
                let cnt = u64::from(rem == p - 1)
                    + u64::from(p - w <= rem)
                    + u64::from(p - w2 <= rem)
                    + u64::from(p - (w * w2) % p <= rem)
                    + u64::from(p - (w2 * w2) % p <= rem);
                total += u128::from(p) * u128::from(5 * q + cnt);
            }
            0 => {
                let exp = (p - 1) / 15;
                let mut g = 2u64;
                let w = loop {
                    let cand = mod_pow_u64(g, exp, p);
                    let w2 = (cand * cand) % p;
                    let w3 = (w2 * cand) % p;
                    let w5 = (w3 * w2) % p;
                    if w3 != 1 && w5 != 1 {
                        break cand;
                    }
                    g += 1;
                };
                let mut cnt = u64::from(rem == p - 1);
                let mut cur_w = w;
                for _ in 0..14 {
                    if p - cur_w <= rem {
                        cnt += 1;
                    }
                    cur_w = (cur_w * w) % p;
                }
                total += u128::from(p) * u128::from(15 * q + cnt);
            }
            _ => {}
        }
    }

    total
}

pub fn solve_default() -> String {
    timeit("PE0421", || compute(100_000_000_000, 100_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(559, compute(10, 100));
        assert_eq!(3645, compute(50, 100));
        assert_eq!(27591, compute(100, 500));
    }

    #[test]
    fn test_solution() {
        assert_eq!("2304215802083466198", solve_default());
    }
}
