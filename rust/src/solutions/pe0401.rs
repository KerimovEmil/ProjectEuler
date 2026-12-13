use crate::util::timeit;

#[inline]
fn sum_sq_mod(x: u64, modulus: u64) -> u64 {
    let mut a = x;
    let mut b = x + 1;
    let mut c = 2 * x + 1;

    if a.is_multiple_of(2) {
        a /= 2;
    } else {
        b /= 2;
    }

    if a.is_multiple_of(3) {
        a /= 3;
    } else if b.is_multiple_of(3) {
        b /= 3;
    } else {
        c /= 3;
    }

    let m = modulus as u128;
    let a = (a % modulus) as u128;
    let b = (b % modulus) as u128;
    let c = (c % modulus) as u128;
    (((a * b) % m) * c % m) as u64
}

pub fn solve(n: u64, modulus: u64) -> u64 {
    let mut sqr_n = (n as f64).sqrt() as u64;
    while (sqr_n + 1).saturating_mul(sqr_n + 1) <= n {
        sqr_n += 1;
    }
    while sqr_n.saturating_mul(sqr_n) > n {
        sqr_n -= 1;
    }

    let mut ans = 0u64;
    for i in 1..=sqr_n {
        let q = n / i;
        let i_mod = i % modulus;
        let term1 = ((i_mod * i_mod % modulus) * (q % modulus)) % modulus;

        let high = q;
        let low = sqr_n.max(n / (i + 1));
        let term2 = if high > low {
            let sh = sum_sq_mod(high, modulus);
            let sl = sum_sq_mod(low, modulus);
            let diff = (sh + modulus - sl) % modulus;
            (i_mod * diff) % modulus
        } else {
            0
        };

        ans = (ans + term1 + term2) % modulus;
    }

    ans
}

pub fn solve_default() -> String {
    timeit("PE0401", || solve(1_000_000_000_000_000, 1_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(113, solve(6, 1_000_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("281632621", solve_default());
    }
}
