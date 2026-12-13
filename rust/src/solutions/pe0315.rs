use crate::util::{prime_sieve, timeit};

// Bitmask representations of 7-segment digits:
// Bits: 0: top, 1: top-left, 2: top-right, 3: middle, 4: bottom-left, 5: bottom-right, 6: bottom
const DIGITS: [u8; 10] = [
    0b1110111, // 0
    0b0100100, // 1
    0b1011101, // 2
    0b1101101, // 3
    0b0101110, // 4
    0b1101011, // 5
    0b1111011, // 6
    0b0100111, // 7
    0b1111111, // 8
    0b1101111, // 9
];

fn sum_digits(mut n: usize) -> usize {
    let mut s = 0;
    while n > 0 {
        s += n % 10;
        n /= 10;
    }
    s
}

fn common_segments(mut x: usize, mut y: usize, common_digit: &[[u64; 10]; 10]) -> u64 {
    let mut tot = 0;
    while x > 0 && y > 0 {
        tot += common_digit[x % 10][y % 10];
        x /= 10;
        y /= 10;
    }
    tot
}

fn build_common_digit() -> [[u64; 10]; 10] {
    let mut common = [[0u64; 10]; 10];
    for (i, row) in common.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = u64::from((DIGITS[i] & DIGITS[j]).count_ones());
        }
    }
    common
}

pub fn solve(a: usize, b: usize) -> u64 {
    let common_digit = build_common_digit();

    let mut sub_saving = [0u64; 71];
    for (s, slot) in sub_saving.iter_mut().enumerate().skip(1) {
        let mut cur = s;
        let mut tot = 0u64;
        while cur >= 10 {
            let nxt = sum_digits(cur);
            tot += 2 * common_segments(cur, nxt, &common_digit);
            cur = nxt;
        }
        *slot = tot;
    }

    let mut table = [[0u64; 71]; 100];
    for (last2, row) in table.iter_mut().enumerate() {
        let d0_p = last2 % 10;
        let d1_p = last2 / 10;
        for (s1, cell) in row.iter_mut().enumerate().skip(1) {
            let d0_s = s1 % 10;
            let d1_s = s1 / 10;
            let c = common_digit[d0_p][d0_s]
                + if d1_s > 0 {
                    common_digit[d1_p][d1_s]
                } else {
                    0
                };
            *cell = 2 * c + sub_saving[s1];
        }
    }

    let dsum_arr: Vec<usize> = (0..10_000).map(sum_digits).collect();

    let sieve = prime_sieve(b);
    let mut total = 0u64;
    for (p, &is_p) in sieve.iter().enumerate().take(b).skip(a) {
        if is_p {
            let s1 = dsum_arr[p / 10_000] + dsum_arr[p % 10_000];
            total += table[p % 100][s1];
        }
    }

    total
}

pub fn solve_default() -> String {
    timeit("PE0315", || solve(10_000_000, 20_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_137() {
        let common = build_common_digit();
        let diff_137 = 2 * (common_segments(137, 11, &common) + common_segments(11, 2, &common));
        assert_eq!(10, diff_137);
    }

    #[test]
    fn test_solution() {
        assert_eq!("13625242", solve_default());
    }
}
