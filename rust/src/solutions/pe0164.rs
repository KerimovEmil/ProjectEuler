//! PROBLEM
//!
//! How many 20 digit numbers n (without any leading zero) exist such that no three consecutive
//! digits of n have a sum greater than 9?
//!
//! ANSWER: 378158756814587

pub fn count_valid_numbers(num_digits: usize, max_sum: usize) -> u64 {
    if num_digits == 0 {
        return 0;
    }
    if num_digits == 1 {
        return max_sum.min(9) as u64;
    }

    let mut dp = [[0u64; 10]; 10];
    let d1_max = max_sum.min(9);
    for (d1, row) in dp.iter_mut().enumerate().take(d1_max + 1).skip(1) {
        let d2_max = (max_sum - d1).min(9);
        for cell in row.iter_mut().take(d2_max + 1) {
            *cell = 1;
        }
    }

    for _ in 3..=num_digits {
        let mut next_dp = [[0u64; 10]; 10];
        for (d1, row) in dp.iter().enumerate().take(d1_max + 1) {
            let d2_max = (max_sum - d1).min(9);
            for (d2, &ways) in row.iter().enumerate().take(d2_max + 1) {
                if ways > 0 {
                    let d3_max = (max_sum - d1 - d2).min(9);
                    for cell in next_dp[d2].iter_mut().take(d3_max + 1) {
                        *cell += ways;
                    }
                }
            }
        }
        dp = next_dp;
    }

    dp.iter().flat_map(|row| row.iter()).sum()
}

pub fn solve_default() -> String {
    count_valid_numbers(20, 9).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(45, count_valid_numbers(2, 9));
        assert_eq!(165, count_valid_numbers(3, 9));
    }

    #[test]
    fn test_solution() {
        assert_eq!("378158756814587", solve_default());
    }
}
