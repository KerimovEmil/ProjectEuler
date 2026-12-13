use crate::util::{primes_upto, timeit};

pub fn solve(limit: f64, max_prime: usize) -> u64 {
    let primes = primes_upto(max_prime);
    let mut output = 1.0_f64;
    let mut n = 1u64;

    for p in primes {
        output *= 1.0 - 1.0 / (p as f64);
        n *= p as u64;
        if output < limit {
            break;
        }
    }

    // d/(d-1) * output < limit => d > ratio / (ratio - 1) where ratio = limit / output
    let ratio = limit / output;
    let lower_bound = ratio / (ratio - 1.0);
    let scalar = (lower_bound / (n as f64)) as u64 + 1;
    n * scalar
}

pub fn solve_default() -> String {
    timeit("PE0243", || solve(15499.0 / 94744.0, 100)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_solution() {
        assert_eq!(12, solve(4.0 / 10.0, 100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("892371480", solve_default());
    }
}
