//! PROBLEM
//!
//! Consider the infinite polynomial series A(x) = x F_1 + x^2 F_2 + x^3 F_3 + ..., where F_k is the kth term in the
//! Fibonacci sequence: 1, 1, 2, 3, 5, 8, ...; that is, F_k = F_{k-1} + F_{k-2}, F_1 = 1 and F_2 = 1.
//!
//! For this problem we shall be interested in values of x for which A_F(x) is a positive integer.
//!
//! Surprisingly A(1/2) = 2.
//!
//! We shall call A(x) a golden nugget if x is rational, because they become increasingly rarer; for example,
//! the 10th golden nugget is 74049690.
//!
//! Find the 15th golden nugget.
//!
//! ANSWER: 1120149658760

fn isqrt_i128(n: i128) -> Option<i128> {
    if n < 0 {
        return None;
    }
    let r = (n as f64).sqrt() as i128;
    ((r.saturating_sub(1))..=(r + 1)).find(|&cand| cand >= 0 && cand * cand == n)
}

fn multiply_by_u(x: (i128, i128), u: (i128, i128), d: i128) -> (i128, i128) {
    let f = u.0 * x.0 + u.1 * d * x.1;
    let s = u.1 * x.0 + u.0 * x.1;
    (f, s)
}

fn generate_fundamental_solution(d: i128) -> (i128, i128) {
    let mut y = 1i128;
    loop {
        let x2 = 1 + d * y * y;
        if let Some(x) = isqrt_i128(x2) {
            return (x, y);
        }
        y += 1;
    }
}

fn generate_primitive_solutions(u_tup: (i128, i128), n: i128, d: i128) -> Vec<(i128, i128)> {
    let sqrt_d = (d as f64).sqrt();
    let u = u_tup.0 as f64 + (u_tup.1 as f64) * sqrt_d;
    let abs_y_threshold = ((n.abs() as f64) * u / (d as f64)).sqrt() as i128;

    let mut solutions = Vec::new();
    for y in 1..=abs_y_threshold {
        let x2 = n + d * y * y;
        if let Some(x) = isqrt_i128(x2) {
            solutions.push((x, y));
            if -(x as f64) + (y as f64) * sqrt_d > 0.0 {
                solutions.push((-x, y));
            } else {
                solutions.push((x, -y));
            }
        }
    }

    let replicates: Vec<(i128, i128)> = solutions
        .iter()
        .map(|&sol| multiply_by_u(sol, u_tup, d))
        .filter(|tup| solutions.contains(tup))
        .collect();

    solutions.retain(|tup| !replicates.contains(tup));
    solutions
}

pub fn solve(n: usize) -> i128 {
    let d = 5i128;
    let equal_n = -4i128;
    let u_tup = generate_fundamental_solution(d);
    let primitives = generate_primitive_solutions(u_tup, equal_n, d);

    let num_iter = 10;
    let mut answers = Vec::new();
    for tup in primitives {
        let mut current = tup;
        for _ in 0..num_iter {
            current = multiply_by_u(current, u_tup, d);
            let x = current.0;
            if (x - 1) % 5 == 0 {
                answers.push((x - 1) / 5);
            }
        }
    }
    answers.sort_unstable();
    answers[n - 1]
}

pub fn solve_default() -> String {
    solve(15).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(74_049_690, solve(10));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1120149658760", solve_default());
    }
}
