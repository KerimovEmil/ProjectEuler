//! PROBLEM
//!
//! Consider quadratic Diophantine equations of the form:
//!
//! x^2 - D y^2 = 1
//!
//! For example, when D = 13, the minimal solution in x is 649^2 - 13 * 180^2 = 1.
//!
//! It can be assumed that there are no solutions in positive integers when D is square.
//!
//! By finding minimal solutions in x for D = {2, 3, 5, 6, 7}, we obtain the following:
//! 3^2 - 2 * 2^2 = 1
//! 2^2 - 3 * 1^2 = 1
//! 9^2 - 5 * 4^2 = 1
//! 5^2 - 6 * 2^2 = 1
//! 8^2 - 7 * 3^2 = 1
//!
//! Hence, by considering minimal solutions in x for D <= 7, the largest x is obtained when D = 5.
//!
//! Find the value of D <= 1000 in minimal solutions of x for which the largest value of x is
//! obtained.
//!
//! ANSWER: 661

use num_bigint::BigUint;

fn continued_fraction_sqrt(d: u64) -> (u64, Vec<u64>) {
    let r0 = (d as f64).sqrt() as u64;
    if r0 * r0 == d {
        return (r0, Vec::new());
    }
    let mut m = 0u64;
    let mut den = 1u64;
    let mut a = r0;
    let mut period = Vec::new();
    while a != 2 * r0 {
        m = den * a - m;
        den = (d - m * m) / den;
        a = (r0 + m) / den;
        period.push(a);
    }
    (r0, period)
}

fn pell_fundamental_solution(d: u64) -> Option<(BigUint, BigUint)> {
    let (r0, period) = continued_fraction_sqrt(d);
    if period.is_empty() {
        return None;
    }

    let d_big = BigUint::from(d);
    let one = BigUint::from(1u64);

    let mut p_prev = BigUint::from(1u64);
    let mut p_curr = BigUint::from(r0);
    let mut q_prev = BigUint::from(0u64);
    let mut q_curr = BigUint::from(1u64);

    if &p_curr * &p_curr == &d_big * &q_curr * &q_curr + &one {
        return Some((p_curr, q_curr));
    }

    let repeats = if period.len() % 2 == 1 { 2 } else { 1 };
    for _ in 0..repeats {
        for &a in &period {
            let p_next = a * &p_curr + &p_prev;
            let q_next = a * &q_curr + &q_prev;
            p_prev = p_curr;
            p_curr = p_next;
            q_prev = q_curr;
            q_curr = q_next;
            if &p_curr * &p_curr == &d_big * &q_curr * &q_curr + &one {
                return Some((p_curr, q_curr));
            }
        }
    }

    Some((p_curr, q_curr))
}

pub fn solve(max_d: u64) -> u64 {
    let mut max_min_x = BigUint::from(0u64);
    let mut d_max_min_x = 0u64;

    for d in 2..=max_d {
        let r = (d as f64).sqrt() as u64;
        if r * r == d {
            continue;
        }
        if let Some((x, _)) = pell_fundamental_solution(d) {
            if x > max_min_x {
                max_min_x = x;
                d_max_min_x = d;
            }
        }
    }

    d_max_min_x
}

pub fn solve_default() -> String {
    solve(1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        assert_eq!(5, solve(7));
    }

    #[test]
    fn test_solution() {
        assert_eq!("661", solve_default());
    }
}
