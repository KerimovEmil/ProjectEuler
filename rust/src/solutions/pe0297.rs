use crate::util::timeit;

pub fn solve(limit: u64) -> u128 {
    let mut fibs = vec![1u64, 2u64];
    loop {
        let nxt = fibs[fibs.len() - 1] + fibs[fibs.len() - 2];
        if nxt > limit {
            break;
        }
        fibs.push(nxt);
    }

    // f[k] is sum_{x=1}^{F_k - 1} z(x) where F_k = fibs[k - 1] (1-indexed)
    let mut f = vec![0u128; fibs.len() + 1];
    f[1] = 0;
    if fibs.len() >= 2 {
        f[2] = 1;
    }
    for k in 3..=fibs.len() {
        f[k] = f[k - 1] + u128::from(fibs[k - 3]) + f[k - 2];
    }

    let mut total = 0u128;
    let mut n = limit;
    while n > 1 {
        let k = fibs.partition_point(|&x| x <= n);
        let f_k = fibs[k - 1];
        total += f[k];
        if n == f_k {
            break;
        }
        let rem = n - f_k;
        total += u128::from(rem);
        n = rem;
    }
    total
}

pub fn solve_default() -> String {
    timeit("PE0297", || solve(100_000_000_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() {
        assert_eq!(7_894_453, solve(1_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("2252639041804718029", solve_default());
    }
}
