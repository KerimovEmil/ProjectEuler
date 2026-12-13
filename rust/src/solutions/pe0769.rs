use crate::util::timeit;

const INV_MOD13: [i64; 13] = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12];

#[inline]
fn isqrt_i64(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let mut x = (n as f64).sqrt() as i64;
    while (x + 1) * (x + 1) <= n {
        x += 1;
    }
    while x * x > n {
        x -= 1;
    }
    x
}

#[inline]
fn count_congruence(left: i64, right: i64, modulus: i64, mut rem: i64) -> i64 {
    if rem < left {
        rem += ((left - rem + modulus - 1) / modulus) * modulus;
    }
    if rem > right {
        return 0;
    }
    1 + (right - rem) / modulus
}

fn max_abs_p_for_negative_branch(n: i64) -> i64 {
    let mut lo = 0i64;
    let mut hi = isqrt_i64(n) + 2;
    while lo + 1 < hi {
        let a = (lo + hi) / 2;
        if a == 0 {
            lo = a;
            continue;
        }
        let mut qmin = (3.0_f64.sqrt() * a as f64) as i64 + 1;
        let thr = 3 * a * a;
        while qmin * qmin <= thr {
            qmin += 1;
        }
        let qmax = (5 * a - 1) / 2;
        let ok = if qmin <= qmax {
            let z = -(qmin * qmin - 5 * a * qmin + 3 * a * a);
            z <= n
        } else {
            false
        };
        if ok {
            lo = a;
        } else {
            hi = a;
        }
    }
    lo
}

fn compute_c(n: i64) -> i64 {
    let four_n = 4 * n;
    let pmax = isqrt_i64(n / 3);
    let amax = max_abs_p_for_negative_branch(n);
    let maxp = pmax.max(amax) as usize;

    let mut spf = vec![0i32; maxp + 1];
    let mut primes = Vec::with_capacity(maxp / 10 + 1000);

    for i in 2..=maxp {
        if spf[i] == 0 {
            spf[i] = i as i32;
            primes.push(i as i32);
        }
        let si = spf[i];
        for &p in &primes {
            let v = i * p as usize;
            if v > maxp {
                break;
            }
            spf[v] = p;
            if p == si {
                break;
            }
        }
    }

    let mut total = 0i64;
    let mut p_factors = [0i64; 16];
    let mut ds = [0i64; 256];
    let mut mus = [0i64; 256];

    let sqrt3 = 3.0_f64.sqrt();

    // Branch 1: p > 0, q > sqrt(3)*p, z = q^2 + 5pq + 3p^2 <= N
    for p in 1..=pmax {
        let mut qmin = (sqrt3 * p as f64) as i64 + 1;
        let pp3 = 3 * p * p;
        while qmin * qmin <= pp3 {
            qmin += 1;
        }

        let disc = 13 * p * p + four_n;
        let mut qmax = (isqrt_i64(disc) - 5 * p) / 2;
        if qmax < qmin {
            continue;
        }

        while qmax >= qmin && (qmax * qmax + 5 * p * qmax + pp3) > n {
            qmax -= 1;
        }
        if qmax < qmin {
            continue;
        }

        let mut num_primes = 0usize;
        let mut temp = p as usize;
        while temp > 1 {
            let pr = spf[temp] as usize;
            p_factors[num_primes] = pr as i64;
            num_primes += 1;
            while temp.is_multiple_of(pr) {
                temp /= pr;
            }
        }

        let mut num_divs = 1usize;
        ds[0] = 1;
        mus[0] = 1;
        for &pr in &p_factors[..num_primes] {
            let cur_len = num_divs;
            for j in 0..cur_len {
                ds[num_divs] = ds[j] * pr;
                mus[num_divs] = -mus[j];
                num_divs += 1;
            }
        }

        let lm = qmin - 1;
        let mut cnt = 0i64;
        for (&d, &mu) in ds[..num_divs].iter().zip(&mus[..num_divs]) {
            cnt += mu * (qmax / d - lm / d);
        }

        if p % 13 != 0 {
            let rem13 = (4 * p) % 13;
            let mut bad = 0i64;
            for (&d, &mu) in ds[..num_divs].iter().zip(&mus[..num_divs]) {
                let inv = INV_MOD13[(d % 13) as usize];
                let m0 = (rem13 * inv) % 13;
                let rem = d * m0;
                let modulus = 13 * d;
                bad += mu * count_congruence(qmin, qmax, modulus, rem);
            }
            cnt -= bad;
        }
        total += cnt;
    }

    // Branch 2: p = -a < 0, sqrt(3)*a < q < 2.5a, z = -(q^2 - 5aq + 3a^2) <= N
    let threshold = isqrt_i64(four_n / 13);
    for a in 1..=amax {
        let mut qmin = (sqrt3 * a as f64) as i64 + 1;
        let aa3 = 3 * a * a;
        while qmin * qmin <= aa3 {
            qmin += 1;
        }

        let mut qmax = (5 * a - 1) / 2;
        if qmax < qmin {
            continue;
        }

        if a > threshold {
            let disc = 13 * a * a - four_n;
            let s = isqrt_i64(disc);
            let lim = (5 * a - s) / 2;
            if lim < qmax {
                qmax = lim;
            }
        }

        while qmax >= qmin && (-(qmax * qmax - 5 * a * qmax + aa3)) > n {
            qmax -= 1;
        }
        if qmax < qmin {
            continue;
        }

        let mut num_primes = 0usize;
        let mut temp = a as usize;
        while temp > 1 {
            let pr = spf[temp] as usize;
            p_factors[num_primes] = pr as i64;
            num_primes += 1;
            while temp.is_multiple_of(pr) {
                temp /= pr;
            }
        }

        let mut num_divs = 1usize;
        ds[0] = 1;
        mus[0] = 1;
        for &pr in &p_factors[..num_primes] {
            let cur_len = num_divs;
            for j in 0..cur_len {
                ds[num_divs] = ds[j] * pr;
                mus[num_divs] = -mus[j];
                num_divs += 1;
            }
        }

        let lm = qmin - 1;
        let mut cnt = 0i64;
        for (&d, &mu) in ds[..num_divs].iter().zip(&mus[..num_divs]) {
            cnt += mu * (qmax / d - lm / d);
        }

        if a % 13 != 0 {
            let rem13 = (-4 * a).rem_euclid(13);
            let mut bad = 0i64;
            for (&d, &mu) in ds[..num_divs].iter().zip(&mus[..num_divs]) {
                let inv = INV_MOD13[(d % 13) as usize];
                let m0 = (rem13 * inv) % 13;
                let rem = d * m0;
                let modulus = 13 * d;
                bad += mu * count_congruence(qmin, qmax, modulus, rem);
            }
            cnt -= bad;
        }
        total += cnt;
    }

    total
}

pub fn solve(limit: i64) -> i64 {
    timeit("PE0769", || compute_c(limit))
}

pub fn solve_default() -> String {
    solve(100_000_000_000_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(142, compute_c(1_000));
        assert_eq!(142_463, compute_c(1_000_000));
    }

    #[test]
    fn test_solution() {
        assert_eq!("14246712611506", solve_default());
    }
}
