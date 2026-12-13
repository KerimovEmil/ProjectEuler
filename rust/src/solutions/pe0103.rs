/// Fixed-size 512-bit bitset for O(1) subset-sum collision detection.
#[derive(Clone, Copy)]
struct BitSet([u64; 8]);

impl BitSet {
    fn one() -> Self {
        let mut bits = [0u64; 8];
        bits[0] = 1;
        Self(bits)
    }

    /// Returns `Some(self | (self << shift))` if `self & (self << shift) == 0`, else `None`.
    fn try_add_shift(self, shift: usize) -> Option<Self> {
        let word_shift = shift / 64;
        let bit_shift = shift % 64;
        let mut shifted = [0u64; 8];
        for (i, &v) in self.0.iter().enumerate() {
            if v == 0 {
                continue;
            }
            let dst = i + word_shift;
            if dst < 8 {
                shifted[dst] |= v << bit_shift;
            }
            if bit_shift > 0 && dst + 1 < 8 {
                shifted[dst + 1] |= v >> (64 - bit_shift);
            }
        }
        let mut combined = [0u64; 8];
        for ((&a, &b), out) in self.0.iter().zip(shifted.iter()).zip(combined.iter_mut()) {
            if (a & b) != 0 {
                return None;
            }
            *out = a | b;
        }
        Some(Self(combined))
    }
}

struct SearchState {
    n: usize,
    best_sum: i64,
    best_set: Vec<i64>,
}

fn dfs(state: &mut SearchState, cur_set: &mut Vec<i64>, cur_sum: i64, mask: BitSet) {
    let idx = cur_set.len();
    let n = state.n;

    if idx == n {
        for k in 1..n.div_ceil(2) {
            let left: i64 = cur_set[..=k].iter().sum();
            let right: i64 = cur_set[n - k..].iter().sum();
            if left <= right {
                return;
            }
        }
        if cur_sum < state.best_sum {
            state.best_sum = cur_sum;
            state.best_set = cur_set.clone();
        }
        return;
    }

    let rem_count = (n - idx) as i64;
    let min_rem = if idx > 0 {
        rem_count * (cur_set[idx - 1] + 1) + rem_count * (rem_count - 1) / 2
    } else {
        rem_count * (rem_count + 1) / 2
    };
    if cur_sum + min_rem >= state.best_sum {
        return;
    }

    let start_val = if idx > 0 { cur_set[idx - 1] + 1 } else { 1 };
    let mut max_val = (state.best_sum - 1 - cur_sum - rem_count * (rem_count - 1) / 2) / rem_count;

    if idx >= 2 {
        max_val = max_val.min(cur_set[0] + cur_set[1] - rem_count);
    }

    if idx == n - 1 {
        for k in 1..n.div_ceil(2) {
            let left: i64 = cur_set[..=k].iter().sum();
            let right: i64 = cur_set[n - k..].iter().sum();
            let bound = left - 1 - right;
            max_val = max_val.min(bound);
        }
    }

    for val in start_val..=max_val {
        if let Some(next_mask) = mask.try_add_shift(val as usize) {
            cur_set.push(val);
            dfs(state, cur_set, cur_sum + val, next_mask);
            cur_set.pop();
        }
    }
}

fn find_optimum(n: usize, prev_opt: Option<&[i64]>) -> Vec<i64> {
    if n == 1 {
        return vec![1];
    }

    let (best_sum, best_set) = match prev_opt {
        Some(prev) => {
            let mid = prev[prev.len() / 2];
            let mut near = Vec::with_capacity(n);
            near.push(mid);
            near.extend(prev.iter().map(|&x| x + mid));
            near.sort_unstable();
            let sum: i64 = near.iter().sum();
            (sum, near)
        }
        None => (i64::MAX / 2, Vec::new()),
    };

    let mut state = SearchState {
        n,
        best_sum,
        best_set,
    };
    let mut cur_set = Vec::with_capacity(n);
    dfs(&mut state, &mut cur_set, 0, BitSet::one());
    state.best_set
}

pub fn solve(n: usize) -> String {
    let mut opt: Option<Vec<i64>> = None;
    for k in 1..=n {
        opt = Some(find_optimum(k, opt.as_deref()));
    }
    opt.unwrap_or_default()
        .into_iter()
        .map(|v| v.to_string())
        .collect::<String>()
}

pub fn solve_default() -> String {
    solve(7)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        assert_eq!("1", solve(1));
        assert_eq!("12", solve(2));
        assert_eq!("234", solve(3));
        assert_eq!("3567", solve(4));
        assert_eq!("69111213", solve(5));
        assert_eq!("111819202225", solve(6));
    }

    #[test]
    fn test_solution() {
        assert_eq!("20313839404245", solve_default());
    }
}
