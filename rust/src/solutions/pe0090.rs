use crate::util::timeit;

const SQUARES: [(u8, u8); 8] = [
    (0, 1),
    (0, 4),
    (0, 6),
    (1, 6),
    (2, 5),
    (3, 6),
    (4, 6),
    (8, 1),
];

fn valid_dice(c1: &[u8; 6], c2: &[u8; 6]) -> bool {
    SQUARES
        .iter()
        .all(|&(x, y)| (c1.contains(&x) && c2.contains(&y)) || (c2.contains(&x) && c1.contains(&y)))
}

pub fn solve() -> usize {
    let digits: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 6];
    let mut cubes: Vec<[u8; 6]> = Vec::with_capacity(210);

    for a in 0..10 {
        for b in (a + 1)..10 {
            for c in (b + 1)..10 {
                for d in (c + 1)..10 {
                    for e in (d + 1)..10 {
                        for f in (e + 1)..10 {
                            cubes.push([
                                digits[a], digits[b], digits[c], digits[d], digits[e], digits[f],
                            ]);
                        }
                    }
                }
            }
        }
    }

    let mut ans = 0;
    for (i, c1) in cubes.iter().enumerate() {
        for c2 in &cubes[..i] {
            if valid_dice(c1, c2) {
                ans += 1;
            }
        }
    }
    ans
}

pub fn solve_default() -> String {
    timeit("PE0090", solve).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_dice() {
        let c1 = [0, 5, 6, 7, 8, 6];
        let c2 = [1, 2, 3, 4, 8, 6];
        assert!(valid_dice(&c1, &c2));
    }

    #[test]
    fn test_solution() {
        assert_eq!("1217", solve_default());
    }
}
