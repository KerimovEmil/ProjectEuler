//! PROBLEM
//!
//! A particular school offers cash rewards to children with good attendance and punctuality.
//! If they are absent for three consecutive days or late on more than one occasion then they
//! forfeit their prize.
//!
//! During an n-day period a trinary string is formed for each child consisting of L's (late),
//! O's (on time), and A's (absent).
//!
//! Although there are eighty-one trinary strings for a 4-day period that can be formed,
//! exactly forty-three strings would lead to a prize.
//!
//! How many "prize" strings exist over a 30-day period?
//!
//! ANSWER: 1918080160

pub fn count_prize_strings(n: usize) -> u64 {
    if n == 0 {
        return 1;
    }
    let mut t = vec![1u64, 2, 4];
    while t.len() <= n {
        let len = t.len();
        t.push(t[len - 1] + t[len - 2] + t[len - 3]);
    }
    let with_one_late: u64 = (0..n).map(|i| t[i] * t[n - 1 - i]).sum();
    t[n] + with_one_late
}

pub fn solve_default() -> String {
    count_prize_strings(30).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(43, count_prize_strings(4));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1918080160", solve_default());
    }
}
