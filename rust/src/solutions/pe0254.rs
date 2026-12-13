use crate::util::timeit;

const FACT: [u128; 10] = [1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880];

const HARDCODED_G_51_TO_62: [&str; 12] = [
    "34446666888899",                            // 51
    "134446666888899",                           // 52
    "12245578899999999",                         // 53
    "123345578899999999",                        // 54
    "1333666799999999999",                       // 55
    "12245556666799999999999",                   // 56
    "123345556666799999999999",                  // 57
    "1333579999999999999999999",                 // 58
    "122456679999999999999999999999",            // 59
    "1233456679999999999999999999999",           // 60
    "13444667779999999999999999999999",          // 61
    "12245555588888999999999999999999999999999", // 62
];

fn digit_sum_u64(mut n: u64) -> usize {
    let mut sum = 0usize;
    while n > 0 {
        sum += (n % 10) as usize;
        n /= 10;
    }
    sum
}

fn search_combos(
    d: usize,
    rem: usize,
    fact_sum: u64,
    dig_sum: u64,
    max_num: usize,
    found: &mut [Option<u64>],
    needed: &mut usize,
) {
    if *needed == 0 {
        return;
    }
    if rem == 0 {
        let v = digit_sum_u64(fact_sum);
        if v <= max_num && found[v].is_none() {
            found[v] = Some(dig_sum);
            *needed -= 1;
        }
        return;
    }
    if d == 9 {
        let total_fact = fact_sum + (rem as u64) * (FACT[9] as u64);
        let total_dig = dig_sum + (rem as u64) * 9;
        let v = digit_sum_u64(total_fact);
        if v <= max_num && found[v].is_none() {
            found[v] = Some(total_dig);
            *needed -= 1;
        }
        return;
    }

    let max_j = d.min(rem);
    for j in (0..=max_j).rev() {
        search_combos(
            d + 1,
            rem - j,
            fact_sum + (j as u64) * (FACT[d] as u64),
            dig_sum + (j as u64) * (d as u64),
            max_num,
            found,
            needed,
        );
        if *needed == 0 {
            return;
        }
    }
}

fn solve_under_63(max_num: usize) -> u128 {
    assert!(max_num < 63);
    let mut found: Vec<Option<u64>> = vec![None; max_num + 1];
    let mut needed = max_num;
    let mut digits = 1usize;

    while needed > 0 {
        search_combos(1, digits, 0, 0, max_num, &mut found, &mut needed);
        digits += 1;
    }

    found[1..=max_num]
        .iter()
        .map(|x| u128::from(x.unwrap()))
        .sum()
}

fn solve_above_50_under_63(max_num: usize) -> u128 {
    assert!((51..63).contains(&max_num));
    (51..=max_num)
        .map(|i| {
            HARDCODED_G_51_TO_62[i - 51]
                .bytes()
                .map(|b| u128::from(b - b'0'))
                .sum::<u128>()
        })
        .sum()
}

fn g_large_digit_sum(n: usize) -> u128 {
    assert!(n >= 63);
    let nine = (n / 9) as u32;
    let other = (n % 9) as u128;
    let target = (other + 1) * 10u128.pow(nine) - 1;

    let mut explained = 0u128;
    let mut digit_sum = 0u128;
    for i in 1..9 {
        let new_explained = target % FACT[i + 1];
        let count = (new_explained - explained) / FACT[i];
        digit_sum += count * (i as u128);
        explained = new_explained;
    }
    let count9 = (target - explained) / FACT[9];
    digit_sum += count9 * 9;
    digit_sum
}

pub fn solve(max_num: usize) -> u128 {
    if max_num <= 50 {
        return solve_under_63(max_num);
    }
    if max_num < 63 {
        return solve_under_63(50) + solve_above_50_under_63(max_num);
    }
    let mut ans = solve_under_63(50) + solve_above_50_under_63(62);
    for i in 63..=max_num {
        ans += g_large_digit_sum(i);
    }
    ans
}

pub fn solve_default() -> String {
    timeit("PE0254", || solve(150)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_values() {
        assert_eq!(156, solve(20));
        assert_eq!(468, solve(40));
        assert_eq!(997, solve(50));
        assert_eq!(19_846_950, solve(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("8184523820510", solve_default());
    }
}
