use crate::util::timeit;

const BASE_OFFSET: usize = 300;
const SIZE: usize = BASE_OFFSET * 2;

fn dfs(arr: &mut [u8; SIZE], x: usize) {
    if arr[x + 2] != 0 {
        arr[x + 2] -= 1;
        dfs(arr, x + 3);
    } else if arr[x - 2] != 0 {
        arr[x - 2] -= 1;
        dfs(arr, x + 1);
    } else if arr[x - 1] != 0 {
        arr[x - 1] -= 1;
        dfs(arr, x + 1);
        dfs(arr, x - 4);
    } else if arr[x + 1] != 0 {
        arr[x + 1] -= 1;
        dfs(arr, x + 2);
        dfs(arr, x - 3);
    } else if arr[x] != 0 {
        arr[x] -= 1;
        dfs(arr, x + 1);
        dfs(arr, x - 2);
        dfs(arr, x - 7);
    } else {
        arr[x] += 1;
    }
}

pub fn compute_s(limit: usize) -> u64 {
    let mut f = [0u8; SIZE];
    let mut g = [0u8; SIZE];
    let mut ans = 0u64;

    for i in 1..=limit {
        dfs(&mut f, BASE_OFFSET);
        if i != 1 {
            dfs(&mut f, BASE_OFFSET);
        }
        for (t, &ft) in f.iter().enumerate() {
            if ft != 0 {
                dfs(&mut g, t);
            }
        }
        ans += g.iter().filter(|&&gt| gt != 0).count() as u64;
    }

    ans
}

pub fn solve(limit: usize) -> u64 {
    timeit("pe0558", || compute_s(limit))
}

pub fn solve_default() -> String {
    solve(5_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w_and_terms(n: usize) -> (usize, Vec<isize>) {
        let mut arr = [0u8; SIZE];
        for _ in 0..n {
            dfs(&mut arr, BASE_OFFSET);
        }
        let exponents: Vec<isize> = arr
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| (v != 0).then_some(i as isize - BASE_OFFSET as isize))
            .collect();
        (exponents.len(), exponents)
    }

    #[test]
    fn test_samples() {
        let (w_3, terms_3) = w_and_terms(3);
        assert_eq!(4, w_3);
        assert_eq!(vec![-10, -5, -1, 2], terms_3);

        let (w_10, terms_10) = w_and_terms(10);
        assert_eq!(3, w_10);
        assert_eq!(vec![-10, -7, 6], terms_10);

        assert_eq!(61, compute_s(10));
        assert_eq!(19_403, compute_s(1000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("226754889", solve_default());
    }
}
