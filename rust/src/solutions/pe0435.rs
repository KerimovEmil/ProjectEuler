use crate::util::timeit;

type Mat3 = [[u64; 3]; 3];

fn mat_mul(a: &Mat3, b: &Mat3, modulus: u64) -> Mat3 {
    let m = u128::from(modulus);
    let mut c = [[0u64; 3]; 3];
    for (c_row, a_row) in c.iter_mut().zip(a.iter()) {
        for (j, c_cell) in c_row.iter_mut().enumerate() {
            let mut sum = 0u128;
            for (a_val, b_row) in a_row.iter().zip(b.iter()) {
                sum += u128::from(*a_val) * u128::from(b_row[j]);
            }
            *c_cell = (sum % m) as u64;
        }
    }
    c
}

fn mat_pow(mut base: Mat3, mut exp: u64, modulus: u64) -> Mat3 {
    let mut result = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    while exp > 0 {
        if exp & 1 == 1 {
            result = mat_mul(&result, &base, modulus);
        }
        base = mat_mul(&base, &base, modulus);
        exp >>= 1;
    }
    result
}

fn f_n_at(x: u64, n: u64, modulus: u64) -> u64 {
    if x == 0 {
        return 0;
    }
    let m = u128::from(modulus);
    let xm = x % modulus;
    let x_sq = ((u128::from(xm) * u128::from(xm)) % m) as u64;
    let transition = [[0, 1, 0], [x_sq, xm, 0], [x_sq, xm, 1]];
    let power = mat_pow(transition, n - 1, modulus);
    (((u128::from(power[2][1]) + u128::from(power[2][2])) * u128::from(xm)) % m) as u64
}

pub fn solve(n: u64, modulus: u64) -> u64 {
    let mut total = 0u128;
    for x in 0..=100 {
        total += u128::from(f_n_at(x, n, modulus));
    }
    (total % u128::from(modulus)) as u64
}

pub fn solve_default() -> String {
    timeit("PE0435", || solve(1_000_000_000_000_000, 1_307_674_368_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("252541322550", solve_default());
    }
}
