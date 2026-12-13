use crate::util::{gcd, timeit};

fn generate_points(n: usize) -> Vec<(i64, i64)> {
    let mut s = 290_797u64;
    let modulus = 50_515_093u64;
    let mut points = Vec::with_capacity(n);
    for _ in 0..n {
        s = (s * s) % modulus;
        let t1 = (s % 2000) as i64 - 1000;
        s = (s * s) % modulus;
        let t2 = (s % 2000) as i64 - 1000;
        points.push((t1, t2));
    }
    points
}

pub fn compute_ms(n: usize) -> (u64, u64) {
    let points = generate_points(n);
    let mut lines: Vec<(i16, i16, i32)> = Vec::with_capacity(n * (n.saturating_sub(1)) / 2);

    for i in 0..n {
        let (x1, y1) = points[i];
        for &(x2, y2) in &points[(i + 1)..n] {
            let mut dx = x2 - x1;
            let mut dy = y2 - y1;
            if dx == 0 && dy == 0 {
                continue;
            }
            let g = gcd(dx.unsigned_abs(), dy.unsigned_abs()) as i64;
            dx /= g;
            dy /= g;
            if dx < 0 || (dx == 0 && dy < 0) {
                dx = -dx;
                dy = -dy;
            }
            let c = dy * x1 - dx * y1;
            lines.push((dx as i16, dy as i16, c as i32));
        }
    }

    lines.sort_unstable();
    lines.dedup();

    let m = lines.len() as u64;
    let mut s_l = 0u64;
    let mut i = 0;
    while i < lines.len() {
        let slope = (lines[i].0, lines[i].1);
        let mut j = i + 1;
        while j < lines.len() && (lines[j].0, lines[j].1) == slope {
            j += 1;
        }
        let count = (j - i) as u64;
        s_l += count * (m - count);
        i = j;
    }

    (m, s_l)
}

pub fn solve_default() -> String {
    timeit("PE0630", || compute_ms(2500).1).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!((3, 6), compute_ms(3));
        assert_eq!((4948, 24_477_690), compute_ms(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("9669182880384", solve_default());
    }
}
