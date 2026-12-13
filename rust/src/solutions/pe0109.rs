//! PROBLEM 109: Darts
//!
//! In the game of darts a player throws three darts at a target board split into twenty equal
//! sized sections numbered 1 to 20, plus outer bull (25) and double inner bull (50).
//! A player must finish on a double ("doubles out").
//!
//! How many distinct ways can a player checkout with a score less than 100?
//!
//! ANSWER: 38182

pub fn count_checkouts(max_score_exclusive: Option<u32>, exact_score: Option<u32>) -> u64 {
    let mut singles: Vec<u32> = (1..=20).collect();
    singles.push(25);

    let mut doubles: Vec<u32> = (1..=20).map(|x| 2 * x).collect();
    doubles.push(50);

    let trebles: Vec<u32> = (1..=20).map(|x| 3 * x).collect();

    let mut all_darts = Vec::with_capacity(1 + singles.len() + doubles.len() + trebles.len());
    all_darts.push(0);
    all_darts.extend_from_slice(&singles);
    all_darts.extend_from_slice(&doubles);
    all_darts.extend_from_slice(&trebles);

    let n = all_darts.len();
    let mut count = 0u64;
    for i in 0..n {
        let s1 = all_darts[i];
        for &s2 in &all_darts[i..n] {
            let s12 = s1 + s2;
            for &d in &doubles {
                let total = s12 + d;
                if let Some(exact) = exact_score {
                    if total == exact {
                        count += 1;
                    }
                } else if let Some(limit) = max_score_exclusive {
                    if total < limit {
                        count += 1;
                    }
                } else {
                    count += 1;
                }
            }
        }
    }
    count
}

pub fn solve() -> u64 {
    count_checkouts(Some(100), None)
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(11, count_checkouts(None, Some(6)));
        assert_eq!(42336, count_checkouts(None, None));
    }

    #[test]
    fn test_solution() {
        assert_eq!("38182", solve_default());
    }
}
