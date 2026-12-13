//! PROBLEM 112: Bouncy Numbers
//!
//! Working from left-to-right if no digit is exceeded by the digit to its left it is called an
//! increasing number. Similarly if no digit is exceeded by the digit to its right it is called a
//! decreasing number. A positive integer that is neither increasing nor decreasing is "bouncy".
//!
//! Find the least number for which the proportion of bouncy numbers is exactly 99%.
//!
//! ANSWER: 1587000

fn is_bouncy(mut n: u64) -> bool {
    let mut last = n % 10;
    n /= 10;
    let mut inc = false;
    let mut dec = false;
    while n > 0 {
        let cur = n % 10;
        if cur < last {
            inc = true;
        } else if cur > last {
            dec = true;
        }
        if inc && dec {
            return true;
        }
        last = cur;
        n /= 10;
    }
    false
}

pub fn solve(target_percent: u64) -> u64 {
    let mut count = 0u64;
    let mut n = 1u64;
    loop {
        if is_bouncy(n) {
            count += 1;
        }
        if count * 100 >= n * target_percent {
            return n;
        }
        n += 1;
    }
}

pub fn solve_default() -> String {
    solve(99).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(538, solve(50));
        assert_eq!(21780, solve(90));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1587000", solve_default());
    }
}
