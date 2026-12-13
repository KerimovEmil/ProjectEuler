use crate::util::{primes_of_n, primes_upto};

fn pisano_period(m: u64) -> u64 {
    if m <= 1 {
        return 1;
    }
    let mut prev = 0u64;
    let mut curr = 1u64;
    let limit = u128::from(m) * u128::from(m);
    for i in 1..=limit {
        let next = (prev + curr) % m;
        prev = curr;
        curr = next;
        if prev == 0 && curr == 1 {
            return i as u64;
        }
    }
    m
}

pub fn solve(limit: u64) -> u64 {
    let mut ls_n = Vec::with_capacity(30);
    for k2 in 0..5u32 {
        for k3 in 0..3u32 {
            for k5 in 0..2u32 {
                ls_n.push(2u64.pow(k2) * 3u64.pow(k3) * 5u64.pow(k5));
            }
        }
    }

    let mut ls_p = Vec::new();
    for p in primes_upto(2600) {
        let p = p as u64;
        let dc = primes_of_n(pisano_period(p));
        let valid_keys = dc.keys().all(|&k| k == 2 || k == 3 || k == 5);
        if valid_keys
            && *dc.get(&2).unwrap_or(&0) <= 3
            && *dc.get(&3).unwrap_or(&0) <= 1
            && *dc.get(&5).unwrap_or(&0) <= 1
            && p != 2
            && p != 3
            && p != 5
        {
            ls_p.push(p);
        }
    }

    let mut ls_mult = vec![1u64];
    for &p in &ls_p {
        let len = ls_mult.len();
        for i in 0..len {
            if let Some(prod) = ls_mult[i].checked_mul(p) {
                ls_mult.push(prod);
            }
        }
    }

    let mut ans = 0u64;
    for &n in &ls_n {
        for &m in &ls_mult {
            let val = u128::from(m) * u128::from(n);
            if val <= u128::from(limit) && pisano_period(val as u64) == 120 {
                ans += val as u64;
            }
        }
    }

    ans
}

pub fn solve_default() -> String {
    solve(1_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("44511058204", solve_default());
    }
}
