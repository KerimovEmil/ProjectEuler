use crate::util::{prime_sieve, timeit};

struct Solver<'a> {
    limit: u64,
    s1: &'a [u64],
    prefix_s1_sum: &'a [u128],
    sum_b: &'a [u128],
    total_ans: u128,
}

impl<'a> Solver<'a> {
    fn add_kernel(&mut self, m: u64, mult_by_3: bool) {
        if m <= self.limit {
            self.total_ans += u128::from(m) * self.sum_b[(self.limit / m) as usize];
        }
        if mult_by_3 && m <= self.limit / 3 {
            let m3 = m * 3;
            self.total_ans += u128::from(m3) * self.sum_b[(self.limit / m3) as usize];
        }
    }

    fn add_hyperbolic_range(&mut self, base_prod: u64, limit_p: u64, p_min: u64) {
        let max_k = limit_p / p_min;
        if max_k == 0 {
            return;
        }
        for k in 1..=max_k {
            let sb = self.sum_b[k as usize];
            if sb == 0 {
                continue;
            }
            let high_p = limit_p / k;
            let low_p = p_min.max((limit_p / (k + 1)) + 1);
            if low_p <= high_p {
                let idx_low = self.s1.partition_point(|&x| x < low_p);
                let idx_high = self.s1.partition_point(|&x| x <= high_p);
                if idx_low < idx_high {
                    let s_primes = self.prefix_s1_sum[idx_high] - self.prefix_s1_sum[idx_low];
                    self.total_ans += u128::from(base_prod) * sb * s_primes;
                }
            }
        }
    }

    fn process_last_prime_a(&mut self, prod: u64, start_idx: usize) {
        let limit_p5 = self.limit / prod;
        if start_idx >= self.s1.len() || self.s1[start_idx] > limit_p5 {
            return;
        }

        let split_p5 = limit_p5.isqrt();
        let mut i = start_idx;
        while i < self.s1.len() && self.s1[i] <= split_p5 {
            let p = self.s1[i];
            let mut p_pow = u128::from(p);
            while u128::from(prod) * p_pow <= u128::from(self.limit) {
                self.add_kernel((u128::from(prod) * p_pow) as u64, true);
                p_pow *= u128::from(p);
            }
            i += 1;
        }

        if i >= self.s1.len() {
            return;
        }
        let p5_min = self.s1[i];
        self.add_hyperbolic_range(prod, limit_p5, p5_min);

        let limit_p5_3 = self.limit / (3 * prod);
        if limit_p5_3 >= p5_min {
            self.add_hyperbolic_range(3 * prod, limit_p5_3, p5_min);
        }
    }

    fn process_last_prime_b(&mut self, prod: u64, start_idx: usize) {
        let limit_p4 = self.limit / prod;
        if start_idx >= self.s1.len() || self.s1[start_idx] > limit_p4 {
            return;
        }

        let split_p4 = limit_p4.isqrt();
        let mut i = start_idx;
        while i < self.s1.len() && self.s1[i] <= split_p4 {
            let p = self.s1[i];
            let mut p_pow = u128::from(p);
            while u128::from(prod) * p_pow <= u128::from(self.limit) {
                self.add_kernel((u128::from(prod) * p_pow) as u64, false);
                p_pow *= u128::from(p);
            }
            i += 1;
        }

        if i >= self.s1.len() {
            return;
        }
        let p4_min = self.s1[i];
        self.add_hyperbolic_range(prod, limit_p4, p4_min);
    }

    fn search_a(&mut self, idx: usize, count: usize, prod: u64) {
        if count == 4 {
            self.process_last_prime_a(prod, idx);
            return;
        }
        let rem = 5 - count;
        let limit128 = u128::from(self.limit);
        for i in idx..self.s1.len() {
            let p = self.s1[i];
            let mut bound = u128::from(prod);
            for _ in 0..rem {
                bound = bound.saturating_mul(u128::from(p));
            }
            if bound > limit128 {
                break;
            }
            let mut p_pow = u128::from(p);
            while u128::from(prod) * p_pow <= limit128 {
                self.search_a(i + 1, count + 1, (u128::from(prod) * p_pow) as u64);
                p_pow *= u128::from(p);
            }
        }
    }

    fn search_b(&mut self, idx: usize, count: usize, prod: u64) {
        if count == 3 {
            self.process_last_prime_b(prod, idx);
            return;
        }
        let rem = 4 - count;
        let limit128 = u128::from(self.limit);
        for i in idx..self.s1.len() {
            let p = self.s1[i];
            let mut bound = u128::from(prod);
            for _ in 0..rem {
                bound = bound.saturating_mul(u128::from(p));
            }
            if bound > limit128 {
                break;
            }
            let mut p_pow = u128::from(p);
            while u128::from(prod) * p_pow <= limit128 {
                self.search_b(i + 1, count + 1, (u128::from(prod) * p_pow) as u64);
                p_pow *= u128::from(p);
            }
        }
    }
}

pub fn solve(limit: u64) -> u128 {
    let min_prod = 9 * 7 * 13 * 19;
    let max_p = if limit >= min_prod {
        (limit / min_prod + 100) as usize
    } else {
        100
    };

    let is_prime = prime_sieve(max_p);

    let s1: Vec<u64> = (7..=max_p)
        .filter(|&p| p % 3 == 1 && is_prime[p])
        .map(|p| p as u64)
        .collect();

    let mut prefix_s1_sum = vec![0u128; s1.len() + 1];
    for (i, &p) in s1.iter().enumerate() {
        prefix_s1_sum[i + 1] = prefix_s1_sum[i] + u128::from(p);
    }

    let min_kernel = 9 * 7 * 13 * 19 * 31;
    let max_b = if limit >= min_kernel {
        (limit / min_kernel + 100) as usize
    } else {
        100
    };

    let mut valid_b = vec![true; max_b + 1];
    valid_b[0] = false;
    for i in (3..=max_b).step_by(3) {
        valid_b[i] = false;
    }
    for &p in &s1 {
        let p_usize = p as usize;
        if p_usize > max_b {
            break;
        }
        for j in (p_usize..=max_b).step_by(p_usize) {
            valid_b[j] = false;
        }
    }

    let mut sum_b = vec![0u128; max_b + 1];
    for i in 1..=max_b {
        sum_b[i] = sum_b[i - 1] + if valid_b[i] { i as u128 } else { 0 };
    }

    let mut solver = Solver {
        limit,
        s1: &s1,
        prefix_s1_sum: &prefix_s1_sum,
        sum_b: &sum_b,
        total_ans: 0,
    };

    solver.search_a(0, 0, 1);

    let mut p3 = 9u128;
    while p3 <= u128::from(limit) {
        solver.search_b(0, 0, p3 as u64);
        p3 *= 3;
    }

    solver.total_ans
}

pub fn solve_default() -> String {
    timeit("PE0272", || solve(100_000_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_limits() {
        assert_eq!(482_391, solve(482_391));
    }

    #[test]
    fn test_solution() {
        assert_eq!("8495585919506151122", solve_default());
    }
}
