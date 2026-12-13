use crate::util::timeit;

fn mat_mul_2x2(a: [[u64; 2]; 2], b: [[u64; 2]; 2], modulus: u64) -> [[u64; 2]; 2] {
    let m = modulus as u128;
    let mut res = [[0u64; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            let val = (a[i][0] as u128 * b[0][j] as u128 + a[i][1] as u128 * b[1][j] as u128) % m;
            res[i][j] = val as u64;
        }
    }
    res
}

pub fn fib_last_digits(n: u64, modulus: u64) -> u64 {
    let mut res = [[1u64, 0], [0, 1]];
    let mut base = [[1u64, 1], [1, 0]];
    let mut power = n;
    while power > 0 {
        if power & 1 == 1 {
            res = mat_mul_2x2(res, base, modulus);
        }
        base = mat_mul_2x2(base, base, modulus);
        power >>= 1;
    }
    res[0][1]
}

pub fn fib_scientific_notation(n: u64) -> String {
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let val = (n as f64) * phi.log10() - 0.5 * 5.0_f64.log10();
    let exp = val.floor();
    let mantissa = 10.0_f64.powf(val - exp);
    format!("{mantissa:.1}e{}", exp as i64)
}

pub fn format_fib_result(n: u64, digits: usize) -> String {
    let modulus = 10_u64.pow(digits as u32);
    let last_d = format!("{:0width$}", fib_last_digits(n, modulus), width = digits);
    let sci = fib_scientific_notation(n);
    format!("{last_d},{sci}")
}

pub fn solve_default() -> String {
    // The 100,000,000th squarefree Fibonacci number has index n = 130775524
    timeit("PE0399", || format_fib_result(130_775_524, 16))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        // 200th squarefree Fibonacci number has index n = 260
        assert_eq!("1608739584170445,9.7e53", format_fib_result(260, 16));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1508395636674243,6.5e27330467", solve_default());
    }
}
