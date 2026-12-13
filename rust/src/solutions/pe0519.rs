use crate::util::timeit;

pub fn count_colored_fountains(n_max: usize, modulo: u64) -> u64 {
    if n_max == 0 {
        return 0;
    }
    if n_max == 1 {
        return 3 % modulo;
    }

    let max_h = (2 * n_max).isqrt() + 2;
    let stride = max_h + 2;
    let mut suf = vec![0u64; (n_max + 1) * stride];
    suf[stride + 1] = 3 % modulo;

    for n in 2..=n_max {
        let h_lim = ((8 * n + 1).isqrt() - 1) / 2;
        let row_offset = n * stride;
        let mut acc = 0u64;
        for h in (3..=h_lim).rev() {
            acc += suf[(n - h) * stride + (h - 1)];
            if acc >= modulo {
                acc -= modulo;
            }
            suf[row_offset + h] = acc;
        }
        if h_lim >= 2 {
            let m2 = (n - 2) * stride;
            let dp2 = (2 * suf[m2 + 1] + modulo - suf[m2 + 2]) % modulo;
            acc = (acc + dp2) % modulo;
            suf[row_offset + 2] = acc;
        }
        let dp1 = (2 * suf[(n - 1) * stride + 1]) % modulo;
        suf[row_offset + 1] = (acc + dp1) % modulo;
    }

    suf[n_max * stride + 1]
}

pub fn solve(n: usize, modulo: u64) -> u64 {
    timeit("pe0519", || count_colored_fountains(n, modulo))
}

pub fn solve_default() -> String {
    solve(20_000, 1_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(48, count_colored_fountains(4, 1_000_000_000));
        assert_eq!(17_760, count_colored_fountains(10, 1_000_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("804739330", solve_default());
    }
}
