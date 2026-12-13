use crate::util::timeit;

struct NimMulBuilder {
    pow2_mul: [[u16; 16]; 16],
}

impl NimMulBuilder {
    fn new() -> Self {
        Self {
            pow2_mul: [[0u16; 16]; 16],
        }
    }

    fn mul_pow2(&mut self, a: usize, b: usize) -> u16 {
        if a == 0 {
            return 1u16 << b;
        }
        if b == 0 {
            return 1u16 << a;
        }
        if self.pow2_mul[a][b] != 0 {
            return self.pow2_mul[a][b];
        }
        let mut k = 1usize;
        let mx = a.max(b);
        while (k << 1) <= mx {
            k <<= 1;
        }
        let res = if a >= k && b >= k {
            let sub = self.mul_pow2(a - k, b - k);
            self.nim_mul(1u16 << k, sub) ^ self.nim_mul(1u16 << (k - 1), sub)
        } else if a >= k {
            self.mul_pow2(a - k, b) << k
        } else {
            self.mul_pow2(a, b - k) << k
        };
        self.pow2_mul[a][b] = res;
        res
    }

    fn nim_mul(&mut self, x: u16, y: u16) -> u16 {
        let mut res = 0u16;
        for i in 0..16 {
            if (x >> i) & 1 != 0 {
                for j in 0..16 {
                    if (y >> j) & 1 != 0 {
                        res ^= self.mul_pow2(i, j);
                    }
                }
            }
        }
        res
    }

    fn nim_pow(&mut self, mut base: u16, mut exp: u32) -> u16 {
        let mut ans = 1u16;
        while exp > 0 {
            if exp & 1 != 0 {
                ans = self.nim_mul(ans, base);
            }
            base = self.nim_mul(base, base);
            exp >>= 1;
        }
        ans
    }
}

struct NimField {
    exp_tbl: Vec<u16>,
    log_tbl: Vec<u16>,
}

impl NimField {
    fn new() -> Self {
        let mut builder = NimMulBuilder::new();
        let factors = [3u32, 5, 17, 257];
        let mut g = 2u16;
        while factors.iter().any(|&f| builder.nim_pow(g, 65535 / f) == 1) {
            g += 1;
        }

        let mut g_mul_bit = [0u16; 16];
        for (i, slot) in g_mul_bit.iter_mut().enumerate() {
            *slot = builder.nim_mul(1u16 << i, g);
        }

        let mut exp_tbl = vec![0u16; 65535];
        let mut log_tbl = vec![0u16; 65536];
        let mut cur = 1u16;
        for (i, exp_slot) in exp_tbl.iter_mut().enumerate() {
            *exp_slot = cur;
            log_tbl[usize::from(cur)] = i as u16;
            let mut nxt = 0u16;
            let mut tmp = cur;
            let mut bit_idx = 0usize;
            while tmp > 0 {
                if tmp & 1 != 0 {
                    nxt ^= g_mul_bit[bit_idx];
                }
                tmp >>= 1;
                bit_idx += 1;
            }
            cur = nxt;
        }

        Self { exp_tbl, log_tbl }
    }

    #[inline]
    fn mul(&self, a: u16, b: u16) -> u16 {
        if a == 0 || b == 0 {
            return 0;
        }
        let idx = (usize::from(self.log_tbl[usize::from(a)])
            + usize::from(self.log_tbl[usize::from(b)]))
            % 65535;
        self.exp_tbl[idx]
    }

    #[inline]
    fn inv(&self, a: u16) -> u16 {
        let idx = (65535 - usize::from(self.log_tbl[usize::from(a)])) % 65535;
        self.exp_tbl[idx]
    }
}

fn compute_prefix_grundy(n: usize, moves: &[usize]) -> Vec<u16> {
    let max_val = (moves.len() + 1).next_power_of_two();
    let num_words = (max_val >> 6).max(1);
    let mut seen = vec![0u64; num_words];
    let mut prefix = vec![0u16; n + 1];

    let mut active = 0usize;
    let mut p_prev = 0usize;
    for x in 1..=n {
        while active < moves.len() && moves[active] <= x {
            active += 1;
        }
        seen.fill(0);
        for &mv in &moves[..active] {
            let v = usize::from(prefix[x - mv]);
            seen[v >> 6] |= 1u64 << (v & 63);
        }

        let mut m = 0usize;
        while seen[(p_prev ^ m) >> 6] == u64::MAX {
            m += 64;
        }
        let word = seen[(p_prev ^ m) >> 6];
        let p_low = p_prev & 63;
        let mut k = 0usize;
        while (word >> (p_low ^ k)) & 1 != 0 {
            k += 1;
        }
        let px = p_prev ^ (m + k);
        prefix[x] = px as u16;
        p_prev = px;
    }

    prefix
}

pub fn winning_moves(n: usize) -> u64 {
    let field = NimField::new();

    let squares: Vec<usize> = (1..=n.isqrt()).map(|i| i * i).collect();
    let mut triangles = Vec::new();
    let mut k = 1usize;
    while k * (k + 1) / 2 <= n {
        triangles.push(k * (k + 1) / 2);
        k += 1;
    }

    let pw = compute_prefix_grundy(n, &squares);
    let ph = compute_prefix_grundy(n, &triangles);

    let g_total = field.mul(pw[n], ph[n]);
    if g_total == 0 {
        return 0;
    }

    let max_pw = usize::from(*pw.iter().max().unwrap_or(&0));
    let max_ph = usize::from(*ph.iter().max().unwrap_or(&0));
    let max_dw = (max_pw + 1).next_power_of_two();
    let max_dh = (max_ph + 1).next_power_of_two();
    let field_size = max_dw.max(max_dh).max(usize::from(g_total) + 1);

    let mut freq_w = vec![0u64; field_size];
    for &s in &squares {
        for x in s..=n {
            freq_w[usize::from(pw[x] ^ pw[x - s])] += 1;
        }
    }

    let mut freq_h = vec![0u64; field_size];
    for &t in &triangles {
        for y in t..=n {
            freq_h[usize::from(ph[y] ^ ph[y - t])] += 1;
        }
    }

    let mut total = 0u64;
    for (dw, &cw) in freq_w.iter().enumerate().skip(1) {
        if cw > 0 {
            let dh = usize::from(field.mul(g_total, field.inv(dw as u16)));
            if dh < field_size {
                total += cw * freq_h[dh];
            }
        }
    }

    total
}

pub fn solve_default() -> String {
    timeit("PE0459", || winning_moves(1_000_000)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!(1, winning_moves(1));
        assert_eq!(0, winning_moves(2));
        assert_eq!(8, winning_moves(5));
        assert_eq!(31395, winning_moves(100));
    }

    #[test]
    fn test_solution() {
        assert_eq!("3996390106631", solve_default());
    }
}
