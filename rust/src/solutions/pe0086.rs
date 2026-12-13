use crate::util::timeit;

fn count_for_m(m: u64) -> u64 {
    let mut count = 0;
    let m2 = m * m;
    for s in 2..=2 * m {
        let hyp2 = s * s + m2;
        let r = (hyp2 as f64).sqrt() as u64;
        if r * r == hyp2 {
            let lo = s.saturating_sub(m).max(1);
            let hi = s / 2;
            if lo <= hi {
                count += hi - lo + 1;
            }
        }
    }
    count
}

#[cfg(test)]
fn count_upto(max_m: u64) -> u64 {
    (1..=max_m).map(count_for_m).sum()
}

pub fn solve(limit: u64) -> u64 {
    let mut total = 0;
    let mut m = 0;
    while total <= limit {
        m += 1;
        total += count_for_m(m);
    }
    m
}

pub fn solve_default() -> String {
    timeit("PE0086", || solve(1_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(1975, count_upto(99));
        assert_eq!(2060, count_upto(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1818", solve_default());
    }
}
