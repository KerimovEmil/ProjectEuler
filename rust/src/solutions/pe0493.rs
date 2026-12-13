//! Project Euler Problem 493: Under The Rainbow.

use crate::util::timeit;

pub fn solve() -> String {
    timeit("PE0493", || {
        // 7 * (1 - C(60, 20) / C(70, 20))
        let num: u128 = (41..=50).product();
        let den: u128 = (61..=70).product();
        let probability = 7.0 * (1.0 - (num as f64) / (den as f64));
        format!("{probability:.9}")
    })
}

pub fn solve_default() -> String {
    solve()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("6.818741802", solve_default());
    }
}
