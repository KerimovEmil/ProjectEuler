//! PROBLEM
//!
//! In laser physics, a "white cell" is a mirror system that acts as a delay line for the laser beam. The beam enters
//! the cell, bounces around on the mirrors, and eventually works its way back out.
//! The specific white cell we will be considering is an ellipse with the equation 4x^2 + y^2 = 100.
//!
//! The section corresponding to -0.01 <= x <= +0.01 at the top is missing, allowing the light to enter and exit
//! through the hole.
//!
//! The light beam in this problem starts at the point (0.0, 10.1) just outside the white cell, and the beam first
//! impacts the mirror at (1.4, -9.6).
//!
//! How many times does the beam hit the internal surface of the white cell before exiting?
//!
//! ANSWER: 354

fn normal_slope(x: f64, y: f64) -> f64 {
    y / (4.0 * x)
}

fn reflect_slope(initial_slope: f64, normal: f64) -> f64 {
    let (n, m) = (normal, initial_slope);
    (2.0 * n - m + m * n * n) / (2.0 * m * n - n * n + 1.0)
}

fn next_point(m: f64, c: f64, x_old: f64) -> (f64, f64) {
    let x_new = (c * c - 100.0) / (m * m + 4.0) / x_old;
    (x_new, m * x_new + c)
}

pub fn solve(initial_point: (f64, f64), initial_slope: f64) -> u64 {
    let mut count = 0u64;
    let mut m = initial_slope;
    let (mut x, mut y) = initial_point;

    while !(x.abs() <= 0.01 && y > 0.0) {
        let n = normal_slope(x, y);
        m = reflect_slope(m, n);
        (x, y) = next_point(m, y - m * x, x);
        count += 1;
    }

    count
}

pub fn solve_default() -> String {
    solve((1.4, -9.6), -197.0 / 14.0).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("354", solve_default());
    }
}
