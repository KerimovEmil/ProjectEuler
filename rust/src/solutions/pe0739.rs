use crate::util::{mod_pow, timeit};

const DEFAULT_N: u64 = 100_000_000;
const DEFAULT_MOD: u64 = 1_000_000_007;

/// Computes f(n) modulo `modulus` in O(n) time using the 3rd-order P-recursive
/// relation for OEIS A081696 with scaled state and a single modular inversion.
pub fn solve(n: u64, modulus: u64) -> u64 {
    let m = modulus as i64;
    let mut f0: i64 = 1;
    let mut f1: i64 = 1;
    let mut f2: i64 = 3;
    let mut den: i64 = 1;

    for k in 3..n {
        let ki = k as i64;
        let next_f0 = (ki * f1) % m;
        let next_f1 = (ki * f2) % m;
        let next_f2 = (ki * (8 * f2 - 15 * f1 - 4 * f0) - 6 * (f2 - 4 * f1 - f0)).rem_euclid(m);
        f0 = next_f0;
        f1 = next_f1;
        f2 = next_f2;
        den = (den * ki) % m;
    }

    let inv_den = mod_pow(den as u64, modulus - 2, modulus);
    let numer = (2 * f2 + f1).rem_euclid(m) as u64;
    (u128::from(numer) * u128::from(inv_den) % u128::from(modulus)) as u64
}

pub fn solve_default() -> String {
    timeit("PE0739", || solve(DEFAULT_N, DEFAULT_MOD)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(742_296_999, solve(20, DEFAULT_MOD));
        assert_eq!(537_806_289, solve(1_000, DEFAULT_MOD));
        assert_eq!(304_246_173, solve(10_000, DEFAULT_MOD));
        assert_eq!(587_213_414, solve(100_000, DEFAULT_MOD));
    }

    #[test]
    fn test_solution() {
        assert_eq!("711399016", solve_default());
    }
}
