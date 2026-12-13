//! PROBLEM
//!
//! The sequence 1, 1, 1, 3, 5, 9, 17, 31, 57, 105, 193, 355, 653, 1201 ... is defined by
//! T1 = T2 = T3 = 1 and Tn = T(n-1) + T(n-2) + T(n-3).
//!
//! It can be shown that 27 does not divide any terms of this sequence. In fact, 27 is the first odd
//! number with this property.
//!
//! Find the 124th odd number that does not divide any terms of the above sequence.
//!
//! ANSWER: 2009

fn is_non_divisor(m: u64) -> bool {
    let (mut a, mut b, mut c) = (1u64, 1u64, 1u64);
    loop {
        let next = (a + b + c) % m;
        a = b;
        b = c;
        c = next;
        if a == 0 {
            return false;
        }
        if a == 1 && b == 1 && c == 1 {
            return true;
        }
    }
}

pub fn solve(target_index: usize) -> u64 {
    let mut found = 0usize;
    let mut candidate = 1u64;
    loop {
        candidate += 2;
        if is_non_divisor(candidate) {
            found += 1;
            if found == target_index {
                return candidate;
            }
        }
    }
}

pub fn solve_default() -> String {
    solve(124).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("2009", solve_default());
    }
}
