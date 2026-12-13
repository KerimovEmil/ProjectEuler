use crate::util::timeit;

pub fn max_prize_fund(turns: usize) -> u128 {
    let mut poly = vec![1u128];
    for k in 1..=turns {
        let mut next_poly = vec![0u128; poly.len() + 1];
        for (b, &coeff) in poly.iter().enumerate() {
            next_poly[b + 1] += coeff;
            next_poly[b] += coeff * (k as u128);
        }
        poly = next_poly;
    }

    let winning_numer: u128 = poly[(turns / 2 + 1)..].iter().sum();
    let total_denom: u128 = (1..=(turns as u128 + 1)).product();
    total_denom / winning_numer
}

pub fn solve(turns: usize) -> u128 {
    max_prize_fund(turns)
}

pub fn solve_default() -> String {
    timeit("PE0121", || solve(15)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(10, max_prize_fund(4));
    }

    #[test]
    fn test_solution() {
        assert_eq!("2269", solve_default());
    }
}
