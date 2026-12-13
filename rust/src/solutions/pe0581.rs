use crate::util::timeit;

const PRIMES: [u64; 15] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47];
const MAX_N: u64 = 1_109_496_723_127;

pub fn solve() -> u64 {
    let mut results: Vec<u64> = vec![1];
    for &p in &PRIMES {
        let n_prev = results.len();
        for i in 0..n_prev {
            let mut val = match results[i].checked_mul(p) {
                Some(v) => v,
                None => continue,
            };
            while val <= MAX_N {
                results.push(val);
                match val.checked_mul(p) {
                    Some(next) => val = next,
                    None => break,
                }
            }
        }
    }

    results.sort_unstable();
    results
        .windows(2)
        .filter_map(|w| (w[1] - w[0] == 1).then_some(w[0]))
        .sum()
}

pub fn solve_default() -> String {
    timeit("PE0581", solve).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("2227616372734", solve_default());
    }
}
