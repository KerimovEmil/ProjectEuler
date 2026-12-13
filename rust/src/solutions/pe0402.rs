use num_rational::Ratio;

use crate::util::{gcd, timeit};

const DENOM: u128 = 24 * 24 * 24;
const MOD: u128 = 1_000_000_000;
const MOD_BIG: u128 = MOD * DENOM;

pub fn is_module(a: u64, b: u64, c: u64, m: u64) -> bool {
    for n in 1..=m {
        let p = n * (n * (n * (n + a) + b) + c);
        if !p.is_multiple_of(m) {
            return false;
        }
    }
    true
}

pub fn max_int(a: u64, b: u64, c: u64) -> u64 {
    let mut g = 24;
    for n in 1..=24 {
        let val = n * (n * (n * (n + a) + b) + c);
        g = gcd(g, val);
    }
    g
}

fn mat_mul<const N: usize>(
    a: &[[u128; N]; N],
    b: &[[u128; N]; N],
    modulus: u128,
) -> [[u128; N]; N] {
    let mut res = [[0u128; N]; N];
    for i in 0..N {
        for k in 0..N {
            let aik = a[i][k];
            if aik == 0 {
                continue;
            }
            for j in 0..N {
                res[i][j] = (res[i][j] + aik * b[k][j]) % modulus;
            }
        }
    }
    res
}

fn mat_pow<const N: usize>(
    mut base: [[u128; N]; N],
    mut exp: u64,
    modulus: u128,
) -> [[u128; N]; N] {
    let mut res = [[0u128; N]; N];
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

fn build_transition_matrix() -> [[u128; 10]; 10] {
    [
        [1, 3, 3, 1, 0, 0, 0, 0, 0, 0],
        [1, 2, 1, 0, 0, 0, 0, 0, 0, 0],
        [1, 1, 0, 0, 0, 0, 0, 0, 0, 0],
        [1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 1, 2, 1, 0, 0, 0],
        [0, 0, 0, 0, 1, 1, 0, 0, 0, 0],
        [0, 0, 0, 0, 1, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 1, 1, 0],
        [0, 0, 0, 0, 0, 0, 0, 1, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    ]
}

fn build_m_table() -> [[[u64; 24]; 24]; 24] {
    let mut m_table = [[[0u64; 24]; 24]; 24];
    for (a, plane) in m_table.iter_mut().enumerate() {
        for (b, row) in plane.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = max_int(a as u64, b as u64, c as u64);
            }
        }
    }
    m_table
}

fn compute_s(max_coeff: u64, m_table: &[[[u64; 24]; 24]; 24]) -> u128 {
    let q = (max_coeff / 24) as u128;
    let r = (max_coeff % 24) as usize;
    let mut cnt = [0u128; 24];
    for (i, c) in cnt.iter_mut().enumerate() {
        let idx = if i == 0 { 24 } else { i };
        *c = q + u128::from(idx <= r);
    }

    let mut total = 0u128;
    for a in 0..24 {
        let ca = cnt[a];
        if ca == 0 {
            continue;
        }
        for b in 0..24 {
            let cab = ca * cnt[b];
            if cab == 0 {
                continue;
            }
            for c in 0..24 {
                total += m_table[a][b][c] as u128 * cab * cnt[c];
            }
        }
    }
    total
}

fn build_polynomials(m_table: &[[[u64; 24]; 24]; 24]) -> [[i128; 4]; 24] {
    let mut int_polys = [[0i128; 4]; 24];
    let denom_ratio = Ratio::from_integer(DENOM as i128);

    for (r, poly) in int_polys.iter_mut().enumerate() {
        let pts: [u64; 4] = [r as u64, r as u64 + 24, r as u64 + 48, r as u64 + 72];
        let vals: [u128; 4] = [
            compute_s(pts[0], m_table),
            compute_s(pts[1], m_table),
            compute_s(pts[2], m_table),
            compute_s(pts[3], m_table),
        ];

        let mut mat = [[Ratio::from_integer(0i128); 5]; 4];
        for i in 0..4 {
            let mut pow_x = 1i128;
            let x = pts[i] as i128;
            for cell in mat[i].iter_mut().take(4) {
                *cell = Ratio::from_integer(pow_x);
                pow_x *= x;
            }
            mat[i][4] = Ratio::from_integer(vals[i] as i128);
        }

        for i in 0..4 {
            let piv = mat[i][i];
            for cell in &mut mat[i] {
                *cell /= piv;
            }
            for k in 0..4 {
                if k != i {
                    let factor = mat[k][i];
                    for j in 0..5 {
                        let sub = factor * mat[i][j];
                        mat[k][j] -= sub;
                    }
                }
            }
        }

        for i in 0..4 {
            poly[i] = (mat[i][4] * denom_ratio).to_integer();
        }
    }

    int_polys
}

fn build_block_matrix(t24: &[[u128; 10]; 10]) -> [[u128; 20]; 20] {
    let mut block = [[0u128; 20]; 20];
    for i in 0..10 {
        block[i][..10].copy_from_slice(&t24[i]);
        block[i + 10][i] = 1;
        block[i + 10][i + 10] = 1;
    }
    block
}

fn get_start_vectors() -> (Vec<u64>, [[u128; 10]; 24]) {
    let mut fib = vec![0u64, 1u64];
    for _ in 0..30 {
        let len = fib.len();
        fib.push(fib[len - 1] + fib[len - 2]);
    }

    let mut v_list = [[0u128; 10]; 24];
    for (j, vec) in v_list.iter_mut().enumerate() {
        let f1 = fib[j + 1] as u128;
        let f0 = fib[j] as u128;
        *vec = [
            (f1 * f1 * f1) % MOD_BIG,
            (f1 * f1 * f0) % MOD_BIG,
            (f1 * f0 * f0) % MOD_BIG,
            (f0 * f0 * f0) % MOD_BIG,
            (f1 * f1) % MOD_BIG,
            (f1 * f0) % MOD_BIG,
            (f0 * f0) % MOD_BIG,
            f1 % MOD_BIG,
            f0 % MOD_BIG,
            1,
        ];
    }
    (fib, v_list)
}

pub fn solve(k_max: u64) -> u64 {
    let m_table = build_m_table();
    let int_polys = build_polynomials(&m_table);
    let t10 = build_transition_matrix();
    let t24 = mat_pow(t10, 24, MOD_BIG);
    let block_matrix = build_block_matrix(&t24);
    let (fib, v_list) = get_start_vectors();

    let mut total_scaled_sum = 0u128;
    for j in 0..24 {
        let m_min: u64 = if j >= 2 { 0 } else { 1 };
        if k_max < j as u64 {
            continue;
        }
        let m_max = (k_max - j as u64) / 24;
        if m_max < m_min {
            continue;
        }
        let num_terms = m_max - m_min + 1;

        let v_start = if m_min == 0 {
            v_list[j]
        } else {
            let t_shift = mat_pow(t24, m_min, MOD_BIG);
            let mut shifted = [0u128; 10];
            for a in 0..10 {
                let mut acc = 0u128;
                for b in 0..10 {
                    acc = (acc + t_shift[a][b] * v_list[j][b]) % MOD_BIG;
                }
                shifted[a] = acc;
            }
            shifted
        };

        let block_p = mat_pow(block_matrix, num_terms, MOD_BIG);
        let mut sum_vec = [0u128; 10];
        for i in 0..10 {
            let mut acc = 0u128;
            for (k, &vs) in v_start.iter().enumerate() {
                acc = (acc + block_p[10 + i][k] * vs) % MOD_BIG;
            }
            sum_vec[i] = acc;
        }

        let r = (fib[j] % 24) as usize;
        let [i0, i1, i2, i3] = int_polys[r];
        let term = (i3 * sum_vec[3] as i128
            + i2 * sum_vec[6] as i128
            + i1 * sum_vec[8] as i128
            + i0 * sum_vec[9] as i128)
            .rem_euclid(MOD_BIG as i128) as u128;

        total_scaled_sum = (total_scaled_sum + term) % MOD_BIG;
    }

    ((total_scaled_sum / DENOM) % MOD) as u64
}

pub fn solve_default() -> String {
    timeit("PE0402", || solve(1_234_567_890_123)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_modular() {
        assert!(is_module(4, 2, 5, 6));
    }

    #[test]
    fn test_max_multiple() {
        assert_eq!(6, max_int(4, 2, 5));
    }

    #[test]
    fn test_solution_small_and_medium() {
        let m_table = build_m_table();
        assert_eq!(1972, compute_s(10, &m_table));
        assert_eq!(2_024_258_331_114, compute_s(10_000, &m_table));
    }

    #[test]
    fn test_solution() {
        assert_eq!("356019862", solve_default());
    }
}
