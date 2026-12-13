//! PROBLEM
//!
//! We shall define a square lamina to be a square outline with a square "hole" so that the shape
//! possesses vertical and horizontal symmetry.
//!
//! With one-hundred tiles, and not necessarily using all of the tiles at one time, it is possible
//! to form forty-one different square laminae.
//!
//! Using up to one million tiles how many different square laminae can be formed?
//!
//! ANSWER: 1572729

pub fn count_laminae(max_tiles: u64) -> u64 {
    let u = max_tiles / 4;
    let mut total = 0u64;
    let mut k = 1u64;
    while k * (k + 1) <= u {
        total += u / k - k;
        k += 1;
    }
    total
}

pub fn solve_default() -> String {
    count_laminae(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(41, count_laminae(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1572729", solve_default());
    }
}
