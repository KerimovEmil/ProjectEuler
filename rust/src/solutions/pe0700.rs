//! PROBLEM
//!
//! Leonhard Euler was born on 15 April 1707.
//! Consider the sequence 1504170715041707n mod 4503599627370517.
//! An element of this sequence is defined to be an Eulercoin if it is strictly smaller than all previously found Eulercoins.
//!
//! For example, the first term is 1504170715041707 which is the first Eulercoin. The second term is 3008341430083414 which
//! is greater than 1504170715041707 so is not an Eulercoin. However, the third term is 8912517754604 which is small enough
//! to be a new Eulercoin.
//!
//! The sum of the first 2 Eulercoins is therefore 1513083232796311.
//! Find the sum of all Eulercoins.
//!
//! ANSWER: 1517926517777556

pub fn solve(mut a: u64, mut m: u64) -> u64 {
    let mut res = 0u64;
    while a > 0 {
        res += a;
        let rem = m % a;
        let next_a = if rem == 0 { 0 } else { a - rem };
        m = a;
        a = next_a;
    }
    res
}

pub fn solve_default() -> String {
    solve(1_504_170_715_041_707, 4_503_599_627_370_517).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("1517926517777556", solve_default());
    }
}
