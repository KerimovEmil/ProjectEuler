//! PROBLEM
//!
//! In the United Kingdom the currency is made up of pound (£) and pence (p). There are eight
//! coins in general circulation:
//!
//! 1p, 2p, 5p, 10p, 20p, 50p, £1 (100p), and £2 (200p).
//!
//! It is possible to make £2 in the following way:
//! 1×£1 + 1×50p + 2×20p + 1×5p + 1×2p + 3×1p
//!
//! How many different ways can £2 be made using any number of coins?
//!
//! ANSWER: 73682
//! Related problems: 76, 77

const COINS: [u64; 8] = [200, 100, 50, 20, 10, 5, 2, 1];

fn count_ways(remainder: u64, coin_idx: usize) -> u64 {
    let coin = COINS[coin_idx];
    let next_coin = COINS[coin_idx + 1];
    if next_coin == 1 {
        return remainder / coin + 1;
    }

    let mut counter = 0;
    for x in 0..=(remainder / coin) {
        counter += count_ways(remainder - x * coin, coin_idx + 1);
    }
    counter
}

pub fn solve(target: u64) -> u64 {
    count_ways(target, 0)
}

pub fn solve_default() -> String {
    solve(200).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("73682", solve_default());
    }
}
