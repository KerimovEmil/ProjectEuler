//! PROBLEM
//!
//! Define g(n, m) to be the largest integer k such that 2^k divides C(n, m).
//! For example, C(12, 5) = 792 = 2^3 * 3^2 * 11, hence g(12, 5) = 3.
//! Then define F(n) = max { g(n, m) : 0 <= m <= n }. F(10) = 3 and F(100) = 6.
//!
//! Let S(N) = sum_{n=1}^N F(n). You are given that S(100) = 389 and S(10^7) = 203222840.
//!
//! Find S(10^16).
//!
//! ANSWER: 501985601490518144

pub fn solve(n: u64) -> u64 {
    let m_val = u128::from(n) + 1;

    // Term 1: sum_{m=1}^{M} floor(log2(m))
    let mut sum_log = 0u128;
    let mut k = 0u32;
    while (1u128 << k) <= m_val {
        let low = 1u128 << k;
        let high = m_val.min((1u128 << (k + 1)) - 1);
        let count = high - low + 1;
        sum_log += u128::from(k) * count;
        k += 1;
    }

    // Term 2: sum_{m=1}^{M} v_2(m) = M - popcount(M)
    let sum_v2 = m_val - u128::from(m_val.count_ones());

    (sum_log - sum_v2) as u64
}

pub fn solve_default() -> String {
    solve(10_000_000_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(389, solve(100));
        assert_eq!(203_222_840, solve(10_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("501985601490518144", solve_default());
    }
}
