use crate::util::{primes_upto, timeit};

pub fn solve(n: usize) -> usize {
    let limit = (n as f64).sqrt() as usize;
    let primes: Vec<u64> = primes_upto(limit).into_iter().map(|p| p as u64).collect();
    let n_u64 = n as u64;

    let mut seen = vec![false; n + 1];
    let mut count = 0;

    for &p1 in &primes {
        let t1 = p1 * p1;
        for &p2 in &primes {
            let t2 = t1 + p2 * p2 * p2;
            if t2 > n_u64 {
                break;
            }
            for &p3 in &primes {
                let p3_2 = p3 * p3;
                let t3 = t2 + p3_2 * p3_2;
                if t3 > n_u64 {
                    break;
                }
                let idx = t3 as usize;
                if !seen[idx] {
                    seen[idx] = true;
                    count += 1;
                }
            }
        }
    }

    count
}

pub fn solve_default() -> String {
    timeit("PE0087", || solve(50_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_solution() {
        assert_eq!(4, solve(50));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1097343", solve_default());
    }
}
