use crate::util::timeit;

const DEFAULT_LIMIT: u64 = 10_000_000_000_000_000;

#[inline]
fn isqrt_u64(n: u64) -> u64 {
    let mut x = (n as f64).sqrt() as u64;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

fn compute_t(n: u64) -> u64 {
    let four_n = 4 * n;
    let max_y = isqrt_u64(four_n / 163);

    let mut ans_pos_y = 0u64;
    for y in 1..=max_y {
        let u = isqrt_u64(four_n - 163 * y * y);
        ans_pos_y += if (u & 1) == (y & 1) { u + 1 } else { u };
    }

    2 * ans_pos_y + 2 * (isqrt_u64(four_n) / 2)
}

pub fn solve(limit: u64) -> u64 {
    timeit("PE0804", || compute_t(limit))
}

pub fn solve_default() -> String {
    solve(DEFAULT_LIMIT).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(474, compute_t(1_000));
        assert_eq!(492_128, compute_t(1_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("4921370551019052", solve_default());
    }
}
