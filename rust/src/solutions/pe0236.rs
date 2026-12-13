use num_rational::Ratio;

use crate::util::timeit;

fn farey_descending(n: i128) -> Vec<(i128, i128)> {
    let mut result = Vec::new();
    let (mut a, mut b, mut c, mut d) = (1i128, 1i128, n - 1, n);
    result.push((a, b));
    while a > 0 {
        let k = (n + b) / d;
        (a, b, c, d) = (c, d, k * c - a, k * d - b);
        result.push((a, b));
    }
    result
}

fn test_m(m: Ratio<i128>, a_total: &[i128; 5], b_total: &[i128; 5]) -> bool {
    let one = Ratio::from_integer(1);
    if m <= one {
        return false;
    }

    let scalar = m * m * Ratio::new(59 * 59 * 5, 41 * 41 * 6);
    let den = one - scalar;
    if den == Ratio::from_integer(0) {
        return false;
    }

    let multiples: [i128; 5] =
        std::array::from_fn(|i| *(Ratio::new(b_total[i], a_total[i]) * m).denom());
    debug_assert_eq!(multiples[1], multiples[2]);
    debug_assert_eq!(multiples[4], multiples[2]);

    let c1 = (scalar * Ratio::new(5, 59) - one) / den;
    let c4 = (scalar * Ratio::new(41, 90) - one) / den;

    let max_k1 = (Ratio::from_integer(a_total[0]) / (m * Ratio::from_integer(multiples[0])))
        .ceil()
        .to_integer();
    let max_k4 = (Ratio::from_integer(a_total[3]) / (m * Ratio::from_integer(multiples[3])))
        .ceil()
        .to_integer();
    let a235_upper = m * Ratio::from_integer(a_total[1] + a_total[2] + a_total[4]);

    for k1 in 1..=max_k1 {
        let a1 = k1 * multiples[0];
        if a1 <= 0 || a1 >= a_total[0] {
            continue;
        }
        let term1 = c1 * Ratio::from_integer(a1);
        for k4 in 1..=max_k4 {
            let a4 = k4 * multiples[3];
            if a4 <= 0 || a4 >= a_total[3] {
                continue;
            }
            let a235_rat = term1 + c4 * Ratio::from_integer(a4);
            if a235_rat.is_integer() {
                let a235 = a235_rat.to_integer();
                if a235 >= 1 && a235_rat < a235_upper && a235 % multiples[1] == 0 {
                    return true;
                }
            }
        }
    }

    false
}

pub fn solve(a_total: [i128; 5], b_total: [i128; 5], max_den: i128) -> String {
    let one = Ratio::from_integer(1);
    let mut best: Option<Ratio<i128>> = None;

    for (p, q) in farey_descending(max_den) {
        if p == 0 {
            continue;
        }
        let m = Ratio::new(41 * q, 59 * p);
        if m > one && best.is_none_or(|b| m > b) && test_m(m, &a_total, &b_total) {
            best = Some(m);
        }
    }

    let ans = best.expect("at least one valid m exists");
    format!("{}/{}", ans.numer(), ans.denom())
}

pub fn solve_default() -> String {
    let a_total = [5248, 1312, 2624, 5760, 3936];
    let b_total = [640, 1888, 3776, 3776, 5664];
    timeit("PE0236", || solve(a_total, b_total, 60))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("123/59", solve_default());
    }
}
