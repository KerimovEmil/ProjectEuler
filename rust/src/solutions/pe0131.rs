use crate::util::{prime_sieve, timeit};

pub fn solve(max_p: usize) -> usize {
    let sieve = prime_sieve(max_p);
    let mut count = 0;
    let mut q = 1usize;
    loop {
        let p = 1 + 3 * q + 3 * q * q;
        if p > max_p {
            break;
        }
        if sieve[p] {
            count += 1;
        }
        q += 1;
    }
    count
}

pub fn solve_default() -> String {
    timeit("PE0131", || solve(1_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(4, solve(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("173", solve_default());
    }
}
