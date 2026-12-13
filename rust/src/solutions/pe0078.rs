//! PROBLEM
//!
//! Let p(n) represent the number of different ways in which n coins can be separated into piles.
//! For example, five coins can be separated into piles in exactly seven different ways, so p(5)=7.
//!
//! Find the least value of n for which p(n) is divisible by one million.
//!
//! ANSWER: 55374

pub fn solve(div: i64) -> usize {
    // Euler's Pentagonal Number Theorem:
    // p(n) = sum_{k=1}^inf (-1)^{k+1} [ p(n - k(3k-1)/2) + p(n - k(3k+1)/2) ]
    // Compute p(n) modulo `div` iteratively using dynamic programming.
    let mut p = vec![1i64];
    let mut n = 0usize;

    loop {
        n += 1;
        let mut total = 0i64;
        let mut k = 1usize;
        loop {
            let p1 = k * (3 * k - 1) / 2;
            if p1 > n {
                break;
            }
            let sign = if k.is_multiple_of(2) { -1 } else { 1 };
            total += sign * p[n - p1];
            let p2 = k * (3 * k + 1) / 2;
            if p2 <= n {
                total += sign * p[n - p2];
            }
            k += 1;
        }
        total = total.rem_euclid(div);
        p.push(total);
        if total == 0 {
            return n;
        }
    }
}

pub fn solve_default() -> String {
    solve(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("55374", solve_default());
    }
}
