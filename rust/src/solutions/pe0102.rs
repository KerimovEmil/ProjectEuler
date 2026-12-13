use crate::util::problem_data_path;
use std::fs;

fn is_in_triangle(p: (i64, i64), v1: (i64, i64), v2: (i64, i64), v3: (i64, i64)) -> bool {
    let (px, py) = (p.0 as f64, p.1 as f64);
    let (x1, y1) = (v1.0 as f64, v1.1 as f64);
    let (x2, y2) = (v2.0 as f64, v2.1 as f64);
    let (x3, y3) = (v3.0 as f64, v3.1 as f64);

    let two_area = -y2 * x3 + y1 * (-x2 + x3) + x1 * (y2 - y3) + x2 * y3;
    let s = (y1 * x3 - x1 * y3 + (y3 - y1) * px + (x1 - x3) * py) / two_area;
    let t = (x1 * y2 - y1 * x2 + (y1 - y2) * px + (x2 - x1) * py) / two_area;

    s >= 0.0 && t >= 0.0 && (1.0 - s - t) >= 0.0
}

pub fn solve(data: &str) -> usize {
    let mut num_in = 0;
    for line in data.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let coords: Vec<i64> = trimmed
            .split(',')
            .map(|s| s.parse::<i64>().expect("invalid coordinate"))
            .collect();
        if is_in_triangle(
            (0, 0),
            (coords[0], coords[1]),
            (coords[2], coords[3]),
            (coords[4], coords[5]),
        ) {
            num_in += 1;
        }
    }
    num_in
}

pub fn solve_default() -> String {
    let path = problem_data_path("p102_triangles.txt");
    let data = fs::read_to_string(path).expect("failed to read p102_triangles.txt");
    solve(&data).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_triangle() {
        assert!(is_in_triangle(
            (0, 0),
            (-340, 495),
            (-153, -910),
            (835, -947)
        ));
    }

    #[test]
    fn test_not_in_triangle() {
        assert!(!is_in_triangle(
            (0, 0),
            (-175, 41),
            (-421, -714),
            (574, -645)
        ));
    }

    #[test]
    fn test_solution() {
        assert_eq!("228", solve_default());
    }
}
