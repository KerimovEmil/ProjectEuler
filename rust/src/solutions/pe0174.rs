//! PROBLEM
//!
//! We shall define a square lamina to be a square outline with a square "hole" so that the shape
//! possesses vertical and horizontal symmetry.
//!
//! If t represents the number of tiles used, we shall say that t = 8 is type L(1) and t = 32 is
//! type L(2). Let N(n) be the number of t <= 1000000 such that t is type L(n); for example,
//! N(15) = 832.
//!
//! What is sum_{n=1}^{10} N(n)?
//!
//! ANSWER: 209566

fn compute_ways(max_tiles: usize) -> Vec<u32> {
    let u_max = max_tiles / 4;
    let mut ways = vec![0u32; u_max + 1];
    let mut k = 1usize;
    while k * (k + 1) <= u_max {
        let mut u = k * (k + 1);
        while u <= u_max {
            ways[u] += 1;
            u += k;
        }
        k += 1;
    }
    ways
}

pub fn sum_types(max_tiles: usize, min_n: u32, max_n: u32) -> usize {
    compute_ways(max_tiles)
        .into_iter()
        .filter(|w| (min_n..=max_n).contains(w))
        .count()
}

pub fn solve_default() -> String {
    sum_types(1_000_000, 1, 10).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(832, sum_types(1_000_000, 15, 15));
    }

    #[test]
    fn test_solution() {
        assert_eq!("209566", solve_default());
    }
}
