//! PROBLEM
//!
//! Let a_n be the largest real root of a polynomial g(x) = x^3 - 2^n * x^2 + n.
//! For example, a_2 = 3.86619826...
//!
//! Find the last eight digits of sum_{i=1}^{30} floor(a_i^987654321).
//!
//! ANSWER: 28010159

type Mat3 = [[u64; 3]; 3];

fn mat_mul(a: &Mat3, b: &Mat3, modulus: u64) -> Mat3 {
    let mut c = [[0u64; 3]; 3];
    let m = u128::from(modulus);
    for i in 0..3 {
        for k in 0..3 {
            let aik = u128::from(a[i][k]);
            if aik == 0 {
                continue;
            }
            for j in 0..3 {
                c[i][j] = ((u128::from(c[i][j]) + aik * u128::from(b[k][j])) % m) as u64;
            }
        }
    }
    c
}

fn mat_pow(mut base: Mat3, mut exp: u64, modulus: u64) -> Mat3 {
    let mut res = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    while exp > 0 {
        if exp & 1 == 1 {
            res = mat_mul(&res, &base, modulus);
        }
        base = mat_mul(&base, &base, modulus);
        exp >>= 1;
    }
    res
}

fn get_term(n: u32, power: u64, modulus: u64) -> u64 {
    let pow2 = (1u64 << n) % modulus;
    let pow4 = ((u128::from(pow2) * u128::from(pow2)) % u128::from(modulus)) as u64;
    let neg_n = (modulus - (u64::from(n) % modulus)) % modulus;

    let init = [pow4, pow2, 3 % modulus];

    let val = if power < 3 {
        init[2 - power as usize]
    } else {
        let companion: Mat3 = [[pow2, 0, neg_n], [1, 0, 0], [0, 1, 0]];
        let mp = mat_pow(companion, power - 2, modulus);
        let m = u128::from(modulus);
        let mut acc = 0u128;
        for j in 0..3 {
            acc = (acc + u128::from(mp[0][j]) * u128::from(init[j])) % m;
        }
        acc as u64
    };

    (val + modulus - 1) % modulus
}

pub fn solve(terms: u32, exp: u64, modulus: u64) -> u64 {
    let mut result = 0u64;
    for i in 1..=terms {
        result = (result + get_term(i, exp, modulus)) % modulus;
    }
    result
}

pub fn solve_default() -> String {
    solve(30, 987_654_321, 100_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("28010159", solve_default());
    }
}
