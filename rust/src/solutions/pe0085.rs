use crate::util::timeit;

fn num_of_rect(m: u64, n: u64) -> u64 {
    (m + 1) * m * (n + 1) * n / 4
}

pub fn solve(target: u64) -> u64 {
    let sample_n = ((target * 4) as f64).powf(0.25) as u64;
    let max_n = 2 * sample_n;

    let mut min_distance = num_of_rect(sample_n, sample_n);
    let mut area = sample_n * sample_n;

    for m in 1..sample_n {
        for n in sample_n..max_n {
            let distance = num_of_rect(m, n).abs_diff(target);
            if distance < min_distance {
                min_distance = distance;
                area = m * n;
            }
        }
    }

    area
}

pub fn solve_default() -> String {
    timeit("PE0085", || solve(2_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("2772", solve_default());
    }
}
