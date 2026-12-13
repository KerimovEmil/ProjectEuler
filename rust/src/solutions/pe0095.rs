//! PROBLEM
//!
//! The proper divisors of a number are all the divisors excluding the number itself.
//! For example, the proper divisors of 28 are 1, 2, 4, 7, and 14.
//! As the sum of these divisors is equal to 28, we call it a perfect number.
//!
//! Find the smallest member of the longest amicable chain with no element exceeding one million.
//!
//! ANSWER: 14316

pub fn solve(limit: usize) -> usize {
    let mut sum_div = vec![1usize; limit + 1];
    sum_div[0] = 0;
    if limit >= 1 {
        sum_div[1] = 0;
    }

    for i in 2..=limit / 2 {
        let mut j = 2 * i;
        while j <= limit {
            sum_div[j] += i;
            j += i;
        }
    }

    let mut visited_step = vec![0usize; limit + 1];
    let mut step_idx = vec![0usize; limit + 1];
    let mut max_len = 0usize;
    let mut min_elem = 0usize;
    let mut path = Vec::new();

    for start in 1..=limit {
        if visited_step[start] != 0 {
            continue;
        }

        let mut curr = start;
        let curr_step = start;
        path.clear();
        let mut idx = 0usize;

        while curr > 0 && curr <= limit && visited_step[curr] == 0 {
            visited_step[curr] = curr_step;
            step_idx[curr] = idx;
            path.push(curr);
            idx += 1;
            curr = sum_div[curr];
        }

        if curr > 0 && curr <= limit && visited_step[curr] == curr_step {
            let start_idx = step_idx[curr];
            let cycle_len = idx - start_idx;
            if cycle_len > max_len {
                max_len = cycle_len;
                min_elem = *path[start_idx..].iter().min().unwrap();
            }
        }
    }

    min_elem
}

pub fn solve_default() -> String {
    solve(1_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("14316", solve_default());
    }
}
