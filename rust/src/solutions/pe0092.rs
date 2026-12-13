//! PROBLEM
//!
//! A number chain is created by continuously adding the square of the digits in a number to form a new
//! number until it has been seen before.
//!
//! Therefore any chain that arrives at 1 or 89 will become stuck in an endless loop.
//! What is most amazing is that EVERY starting number will eventually arrive at 1 or 89.
//! How many starting numbers below ten million will arrive at 89?
//!
//! ANSWER: 8581146

fn sum_sq_digits(mut n: usize) -> usize {
    let mut s = 0;
    while n > 0 {
        let d = n % 10;
        s += d * d;
        n /= 10;
    }
    s
}

#[allow(clippy::too_many_arguments)]
fn count_ascending(
    min_digit: usize,
    remaining: usize,
    sum_sq: usize,
    counts: &mut [usize; 10],
    reaches_89: &[bool],
    fact: &[u64],
    n_digits: usize,
    total: &mut u64,
) {
    if remaining == 0 {
        if reaches_89[sum_sq] {
            let mut denom = 1u64;
            for &c in counts.iter() {
                denom *= fact[c];
            }
            *total += fact[n_digits] / denom;
        }
        return;
    }

    for d in min_digit..10 {
        counts[d] += 1;
        count_ascending(
            d,
            remaining - 1,
            sum_sq + d * d,
            counts,
            reaches_89,
            fact,
            n_digits,
            total,
        );
        counts[d] -= 1;
    }
}

pub fn solve(n_digits: usize) -> u64 {
    let max_sum = n_digits * 81;
    let mut reaches_89 = vec![false; max_sum + 1];
    for (i, slot) in reaches_89.iter_mut().enumerate().skip(1) {
        let mut x = i;
        while x != 1 && x != 89 {
            x = sum_sq_digits(x);
        }
        *slot = x == 89;
    }

    let mut fact = vec![1u64; n_digits + 1];
    for i in 1..=n_digits {
        fact[i] = fact[i - 1] * (i as u64);
    }

    let mut counts = [0usize; 10];
    let mut total = 0u64;
    count_ascending(
        0,
        n_digits,
        0,
        &mut counts,
        &reaches_89,
        &fact,
        n_digits,
        &mut total,
    );
    total
}

pub fn solve_default() -> String {
    solve(7).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("8581146", solve_default());
    }
}
