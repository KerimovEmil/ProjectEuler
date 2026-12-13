//! PROBLEM
//!
//! Which starting number, under one million, produces the longest Collatz chain?
//!
//! ANSWER: 837799

fn chain_len(start: usize, cache: &mut [u32]) -> u32 {
    let mut n = start as u64;
    let mut count = 1u32;
    while n != 1 {
        if n < cache.len() as u64 {
            let cached = cache[n as usize];
            if cached != 0 {
                count += cached - 1;
                break;
            }
        }
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        count += 1;
    }
    if start < cache.len() {
        cache[start] = count;
    }
    count
}

pub fn solve(limit: usize) -> usize {
    let mut cache = vec![0u32; limit + 1];
    let mut max_len = 0u32;
    let mut max_start = 1usize;

    for i in 1..limit {
        let length = chain_len(i, &mut cache);
        if length > max_len {
            max_len = length;
            max_start = i;
        }
    }

    max_start
}

pub fn solve_default() -> String {
    solve(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("837799", solve_default());
    }
}
