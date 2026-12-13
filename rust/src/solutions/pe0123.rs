use crate::util::{primes_upto, timeit};

pub fn solve(limit: u64) -> usize {
    let ls_primes = primes_upto(1_000_000);
    for n in (1..=ls_primes.len()).step_by(2) {
        let r = 2 * (n as u64) * (ls_primes[n - 1] as u64);
        if r >= limit {
            return n;
        }
    }
    0
}

pub fn solve_default() -> String {
    timeit("PE0123", || solve(10_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(7037, solve(1_000_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("21035", solve_default());
    }
}
