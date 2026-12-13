//! PROBLEM
//!
//! A triangular pyramid is constructed using spherical balls such that one ball rests on top of
//! three balls of the next lower level. Then we calculate the number of paths leading from the
//! apex to each position: a path starts at the apex and progresses down to any of the three
//! spheres directly below the current position.
//!
//! Consequently, the number of paths to reach a position (i, j, k) at level n (where i + j + k = n)
//! is given by the trinomial coefficient:
//! n! / (i! * j! * k!)
//!
//! How many coefficients in the expansion of (x + y + z)^200000 are multiples of 10^12?
//!
//! ANSWER: 479742450

fn get_factorial_valuations(p: usize, n: usize) -> Vec<i32> {
    let mut res = vec![0i32; n + 1];
    for m in p..=n {
        res[m] = (m / p) as i32 + res[m / p];
    }
    res
}

pub fn solve(n: usize, exponent: i32) -> u64 {
    let f2 = get_factorial_valuations(2, n);
    let f5 = get_factorial_valuations(5, n);

    let t2 = f2[n] - exponent;
    let t5 = f5[n] - exponent;

    // By Kummer's theorem, v_5((n-i)! / (j! k!)) <= floor(log_5(n))
    let mut max_carries_5 = 0i32;
    let mut tmp = n;
    while tmp >= 5 {
        tmp /= 5;
        max_carries_5 += 1;
    }

    let mut total_count: u64 = 0;
    let max_i = n / 3;

    for i in 0..=max_i {
        let rem_5 = t5 - f5[i];
        if f5[n - i] - max_carries_5 > rem_5 {
            continue;
        }
        let rem_2 = t2 - f2[i];
        let j_end = (n - i) / 2;
        if i > j_end {
            continue;
        }

        let mut row_count: u64 = 0;
        for j in i..=j_end {
            let k = n - i - j;
            if f5[j] + f5[k] <= rem_5 && f2[j] + f2[k] <= rem_2 {
                row_count += 1;
            }
        }

        if row_count == 0 {
            continue;
        }

        let mut c = row_count * 6;
        // Adjust for j == i
        let k0 = n - 2 * i;
        if f5[i] + f5[k0] <= rem_5 && f2[i] + f2[k0] <= rem_2 {
            c -= 3;
        }
        // Adjust for j == k (and i == j == k)
        if (n - i).is_multiple_of(2) && 2 * f5[j_end] <= rem_5 && 2 * f2[j_end] <= rem_2 {
            c -= 3;
            if j_end == i {
                c += 1;
            }
        }

        total_count += c;
    }

    total_count
}

pub fn solve_default() -> String {
    solve(200_000, 12).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("479742450", solve_default());
    }
}
