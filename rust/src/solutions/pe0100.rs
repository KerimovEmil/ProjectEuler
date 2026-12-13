use std::ops::Mul;

/// Numbers of the form `x + y * sqrt(d)` for integers `x`, `y`.
#[derive(Clone, Copy)]
struct FieldExtensionD {
    x: u128,
    y: u128,
    d: u128,
}

impl Mul for FieldExtensionD {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        debug_assert_eq!(self.d, rhs.d);
        let x = self.x * rhs.x + self.y * self.d * rhs.y;
        let y = self.y * rhs.x + self.x * rhs.y;
        Self { x, y, d: self.d }
    }
}

pub fn solve(min_num: u128) -> u128 {
    let u = FieldExtensionD { x: 1, y: 1, d: 2 };
    let u_sq = u * u;

    let mut u_current = u;
    let mut total_n = u_current.x.div_ceil(2);

    while total_n < min_num {
        u_current = u_current * u_sq;
        total_n = u_current.x.div_ceil(2);
    }

    u_current.y.div_ceil(2)
}

pub fn solve_default() -> String {
    solve(10u128.pow(12)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("756872327473", solve_default());
    }
}
