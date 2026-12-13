use crate::util::timeit;

pub fn count_tilings(n: usize) -> u64 {
    let init = [1u64, 1, 2, 4];
    if n < 4 {
        return init[n];
    }
    let [mut t0, mut t1, mut t2, mut t3] = init;
    for _ in 4..=n {
        let next = t0 + t1 + t2 + t3;
        t0 = t1;
        t1 = t2;
        t2 = t3;
        t3 = next;
    }
    t3
}

pub fn solve(n: usize) -> u64 {
    count_tilings(n)
}

pub fn solve_default() -> String {
    timeit("PE0117", || solve(50)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(15, count_tilings(5));
    }

    #[test]
    fn test_solution() {
        assert_eq!("100808458960497", solve_default());
    }
}
