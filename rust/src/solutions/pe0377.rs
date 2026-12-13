//! PROBLEM
//!
//! There are 16 positive integers that do not contain the digit zero and have a digit sum of 5.
//! Their sum is 17,891.
//!
//! Let f(n) be the sum of all positive integers that do not contain the digit zero and have a digit sum of n.
//!
//! Find sum_{i=1}^{17} f(13^i).
//! Give the last 9 digits as your answer.
//!
//! ANSWER: 732385277

type Mat18 = [[u64; 18]; 18];

fn build_transition_matrix() -> Mat18 {
    let mut m = [[0u64; 18]; 18];

    // Row 0: c(n+1) = sum_{j=0..8} c(n-j)
    m[0][..9].fill(1);

    // Rows 1..8: shift c history
    for i in 1..9 {
        m[i][i - 1] = 1;
    }

    // Row 9: f(n+1) = sum_{j=0..8} (j+1)*c(n-j) + 10*sum_{j=0..8} f(n-j)
    for j in 0..9 {
        m[9][j] = (j + 1) as u64;
        m[9][9 + j] = 10;
    }

    // Rows 10..17: shift f history
    for i in 1..9 {
        m[9 + i][9 + i - 1] = 1;
    }

    m
}

fn mat_mul(a: &Mat18, b: &Mat18, modulus: u64) -> Mat18 {
    let mut c = [[0u64; 18]; 18];
    let m = u128::from(modulus);
    for i in 0..18 {
        for k in 0..18 {
            let aik = u128::from(a[i][k]);
            if aik == 0 {
                continue;
            }
            for j in 0..18 {
                c[i][j] = ((u128::from(c[i][j]) + aik * u128::from(b[k][j])) % m) as u64;
            }
        }
    }
    c
}

fn mat_pow(mut base: Mat18, mut exp: u128, modulus: u64) -> Mat18 {
    let mut res = [[0u64; 18]; 18];
    for (i, row) in res.iter_mut().enumerate() {
        row[i] = 1;
    }
    while exp > 0 {
        if exp & 1 == 1 {
            res = mat_mul(&res, &base, modulus);
        }
        base = mat_mul(&base, &base, modulus);
        exp >>= 1;
    }
    res
}

/// Compute f(n) mod `modulus`.
pub fn compute_f(n: u128, modulus: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let m = build_transition_matrix();
    let m_pow = mat_pow(m, n, modulus);
    m_pow[9][0] % modulus
}

pub fn solve(max_power: u32, base: u64, modulus: u64) -> u64 {
    let m = build_transition_matrix();
    let mut total = 0u64;
    let mut power_val = u128::from(base);
    for _ in 1..=max_power {
        let m_pow = mat_pow(m, power_val, modulus);
        total = (total + m_pow[9][0]) % modulus;
        power_val *= u128::from(base);
    }
    total
}

pub fn solve_default() -> String {
    solve(17, 13, 1_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_values() {
        let m = 1_000_000_000;
        assert_eq!(1, compute_f(1, m));
        assert_eq!(13, compute_f(2, m));
        assert_eq!(147, compute_f(3, m));
        assert_eq!(1625, compute_f(4, m));
        assert_eq!(17891, compute_f(5, m));
    }

    #[test]
    fn test_solution() {
        assert_eq!("732385277", solve_default());
    }
}
