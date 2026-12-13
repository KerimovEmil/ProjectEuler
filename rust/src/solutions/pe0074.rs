//! PROBLEM
//!
//! The number 145 is well known for the property that the sum of the factorial of its digits is equal to 145:
//! 1! + 4! + 5! = 1 + 24 + 120 = 145
//!
//! Starting with 69 produces a chain of five non-repeating terms, but the longest non-repeating chain with a starting
//! number below one million is sixty terms.
//!
//! How many chains, with a starting number below one million, contain exactly sixty non-repeating terms?
//!
//! ANSWER: 402

const FACTORIALS: [usize; 10] = [1, 1, 2, 6, 24, 120, 720, 5_040, 40_320, 362_880];

fn next_term(mut n: usize) -> usize {
    if n == 0 {
        return 1;
    }
    let mut sum = 0;
    while n > 0 {
        sum += FACTORIALS[n % 10];
        n /= 10;
    }
    sum
}

pub fn solve(target: u16, max_n: usize) -> usize {
    // Max possible digit-factorial sum for numbers <= 1,000,000 is 6 * 9! = 2,177,280.
    let cache_len = max_n.max(2_200_000) + 1;
    let mut cache = vec![0u16; cache_len];
    let mut path = Vec::with_capacity(64);
    let mut ans = 0usize;

    for i in 1..=max_n {
        if cache[i] == 0 {
            path.clear();
            let mut curr = i;
            let chain_len = loop {
                if curr < cache.len() && cache[curr] != 0 {
                    let base = cache[curr];
                    let path_len = path.len();
                    for (idx, &val) in path.iter().enumerate() {
                        if val < cache.len() {
                            cache[val] = base + (path_len - idx) as u16;
                        }
                    }
                    break base + path_len as u16;
                }
                if let Some(cycle_start) = path.iter().position(|&x| x == curr) {
                    let total = path.len();
                    let cycle_len = (total - cycle_start) as u16;
                    for (idx, &val) in path.iter().enumerate() {
                        if val < cache.len() {
                            cache[val] = if idx < cycle_start {
                                (total - idx) as u16
                            } else {
                                cycle_len
                            };
                        }
                    }
                    break total as u16;
                }
                path.push(curr);
                curr = next_term(curr);
            };

            if chain_len == target {
                ans += 1;
            }
        } else if cache[i] == target {
            ans += 1;
        }
    }

    ans
}

pub fn solve_default() -> String {
    solve(60, 1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("402", solve_default());
    }
}
