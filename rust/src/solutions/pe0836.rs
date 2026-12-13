use crate::util::timeit;

pub fn solve() -> &'static str {
    timeit("PE0836", || "aprilfoolsjoke")
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("aprilfoolsjoke", solve_default());
    }
}
