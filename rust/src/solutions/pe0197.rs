//! PROBLEM
//!
//! Given is the function f(x) = floor(2^(30.403243784 - x^2)) * 1e-9,
//! the sequence u(n) is defined by u(0) = -1 and u(n+1) = f(u(n)).
//!
//! Find u(n) + u(n+1) for n = 10^12.
//! Give your answer with 9 digits after the decimal point.
//!
//! ANSWER: 1.710637717

fn f(x: f64) -> f64 {
    2.0_f64.powf(30.403_243_784 - x * x).floor() * 1e-9
}

fn u(n: usize) -> f64 {
    let mut val = -1.0_f64;
    for _ in 0..n {
        val = f(val);
    }
    val
}

pub fn solve() -> String {
    let u518 = u(518);
    let u519 = f(u518);
    format!("{:.9}", u518 + u519)
}

pub fn solve_default() -> String {
    solve()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("1.710637717", solve_default());
    }
}
