use crate::util::combin;

fn generating_poly(n: u64, max_power: u32) -> i128 {
    let num = 1u128 + u128::from(n).pow(max_power + 1);
    let den = 1u128 + u128::from(n);
    (num / den) as i128
}

pub fn solve(max_power: u32) -> i128 {
    let terms: Vec<i128> = (1..=u64::from(max_power))
        .map(|n| generating_poly(n, max_power))
        .collect();

    let mut ans: i128 = 0;
    for k in 1..=u64::from(max_power) {
        // Exact Lagrange interpolation of the degree-(k - 1) optimum polynomial
        // through (1, u_1), ..., (k, u_k) evaluated at x = k + 1:
        // OP(k, k + 1) = sum_{i=1}^{k} (-1)^(k - i) * C(k, i - 1) * u_i.
        let mut fit: i128 = 0;
        for i in 1..=k {
            let sign: i128 = if (k - i).is_multiple_of(2) { 1 } else { -1 };
            let coeff = combin(k, i - 1) as i128;
            fit += sign * coeff * terms[(i - 1) as usize];
        }
        ans += fit;
    }

    ans
}

pub fn solve_default() -> String {
    solve(10).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("37076114526", solve_default());
    }
}
