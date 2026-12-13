use crate::util::timeit;

pub fn solve(n: usize) -> usize {
    const LIMIT: usize = 150;
    const PRE_PERIOD_END: usize = 86;
    const PERIOD: usize = 34;

    let mut g = [0usize; LIMIT + 1];
    for len in 2..=LIMIT {
        let mut seen = [false; 64];
        for i in 0..=(len - 1) / 2 {
            let val = g[i] ^ g[len - 2 - i];
            if val < 64 {
                seen[val] = true;
            }
        }
        let mut mex = 0;
        while seen[mex] {
            mex += 1;
        }
        g[len] = mex;
    }

    let zeros = if n <= PRE_PERIOD_END {
        g[1..=n].iter().filter(|&&v| v == 0).count()
    } else {
        let pre_zeros = g[1..=PRE_PERIOD_END].iter().filter(|&&v| v == 0).count();
        let period_zeros: [usize; PERIOD] =
            std::array::from_fn(|i| usize::from(g[PRE_PERIOD_END + 1 + i] == 0));
        let period_zeros_sum: usize = period_zeros.iter().sum();

        let remaining = n - PRE_PERIOD_END;
        let q = remaining / PERIOD;
        let r = remaining % PERIOD;
        pre_zeros + q * period_zeros_sum + period_zeros[..r].iter().sum::<usize>()
    };

    n - zeros
}

pub fn solve_default() -> String {
    timeit("PE0306", || solve(1_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_5() {
        assert_eq!(3, solve(5));
    }

    #[test]
    fn test_sample_50() {
        assert_eq!(40, solve(50));
    }

    #[test]
    fn test_solution() {
        assert_eq!("852938", solve_default());
    }
}
