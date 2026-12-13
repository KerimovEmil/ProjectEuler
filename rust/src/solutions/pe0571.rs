use crate::util::timeit;

pub fn is_super_pandigital(n: u64, base: u32) -> bool {
    for b in (2..base).rev() {
        let mut mask = 0u32;
        let target = (1u32 << b) - 1;
        let mut m = n;
        let b64 = u64::from(b);
        while m > 0 {
            mask |= 1u32 << (m % b64);
            m /= b64;
        }
        if mask != target {
            return false;
        }
    }
    true
}

fn next_perm(arr: &mut [u64]) -> bool {
    let n = arr.len();
    if n < 2 {
        return false;
    }
    let mut i = n - 2;
    while arr[i] >= arr[i + 1] {
        if i == 0 {
            return false;
        }
        i -= 1;
    }
    let mut j = n - 1;
    while arr[j] <= arr[i] {
        j -= 1;
    }
    arr.swap(i, j);
    arr[i + 1..].reverse();
    true
}

pub fn solve_super_pandigital(base: usize, count: usize) -> u64 {
    let mut digits = vec![0u64; base];
    digits[0] = 1;
    digits[1] = 0;
    for (i, d) in digits.iter_mut().enumerate().skip(2) {
        *d = i as u64;
    }

    let base_u64 = base as u64;
    let base_u32 = base as u32;
    let mut found = 0usize;
    let mut sum = 0u64;

    loop {
        let mut val = 0u64;
        for &d in &digits {
            val = val * base_u64 + d;
        }
        if is_super_pandigital(val, base_u32) {
            found += 1;
            sum += val;
            if found == count {
                break;
            }
        }
        if !next_perm(&mut digits) {
            break;
        }
    }

    sum
}

pub fn solve(base: usize, count: usize) -> u64 {
    timeit("pe0571", || solve_super_pandigital(base, count))
}

pub fn solve_default() -> String {
    solve(12, 10).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert!(is_super_pandigital(978, 5));
        assert!(is_super_pandigital(1_093_265_784, 10));
        assert_eq!(20_319_792_309, solve_super_pandigital(10, 10));
        assert!(is_super_pandigital(1_587_937_206_284, 12));
    }

    #[test]
    fn test_solution() {
        assert_eq!("30510390701978", solve_default());
    }
}
