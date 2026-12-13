//! PROBLEM
//!
//! The game Number Mind is a variant of the well known game Master Mind.
//! Instead of coloured pegs, you have to guess a secret sequence of digits.
//! After each guess you're only told in how many places you've guessed the correct digit.
//!
//! Find the unique 16-digit secret sequence from the 22 given guesses.
//!
//! ANSWER: 4640261571849533

#[derive(Clone)]
struct State {
    domain: Vec<u16>,
    assigned: Vec<Option<u8>>,
    rem: Vec<u8>,
    clue_done: Vec<bool>,
}

fn binom(n: usize, k: usize) -> u64 {
    let k = k.min(n - k);
    let mut res = 1u64;
    for i in 0..k {
        res = res * (n - i) as u64 / (i + 1) as u64;
    }
    res
}

impl State {
    fn new(num_digits: usize, counts: &[u8]) -> Self {
        Self {
            domain: vec![0x3FF; num_digits],
            assigned: vec![None; num_digits],
            rem: counts.to_vec(),
            clue_done: vec![false; counts.len()],
        }
    }

    fn propagate(&mut self, clues: &[Vec<u8>]) -> bool {
        let n = self.domain.len();
        let m = clues.len();
        let mut changed = true;

        while changed {
            changed = false;

            // 1. Assign any position whose domain has collapsed to a single digit
            for j in 0..n {
                if self.assigned[j].is_some() {
                    continue;
                }
                if self.domain[j] == 0 {
                    return false;
                }
                if self.domain[j].count_ones() == 1 {
                    let d = self.domain[j].trailing_zeros() as u8;
                    self.assigned[j] = Some(d);
                    changed = true;

                    for (i, clue) in clues.iter().enumerate() {
                        if clue[j] == d {
                            if self.rem[i] == 0 {
                                return false;
                            }
                            self.rem[i] -= 1;
                        }
                    }
                }
            }

            // 2. Enforce clue constraints
            for i in 0..m {
                if self.rem[i] == 0 {
                    if !self.clue_done[i] {
                        self.clue_done[i] = true;
                        changed = true;
                        for j in 0..n {
                            if self.assigned[j].is_none() {
                                let bit = 1u16 << clues[i][j];
                                if self.domain[j] & bit != 0 {
                                    self.domain[j] &= !bit;
                                    if self.domain[j] == 0 {
                                        return false;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    let mut possible = 0usize;
                    for j in 0..n {
                        if self.assigned[j].is_none()
                            && (self.domain[j] & (1u16 << clues[i][j])) != 0
                        {
                            possible += 1;
                        }
                    }
                    let needed = self.rem[i] as usize;
                    if possible < needed {
                        return false;
                    }
                    if possible == needed {
                        for j in 0..n {
                            if self.assigned[j].is_none() {
                                let bit = 1u16 << clues[i][j];
                                if self.domain[j] & bit != 0 && self.domain[j] != bit {
                                    self.domain[j] = bit;
                                    changed = true;
                                }
                            }
                        }
                    }
                }
            }
        }

        true
    }
}

fn search(mut state: State, clues: &[Vec<u8>]) -> Option<String> {
    if !state.propagate(clues) {
        return None;
    }

    if state.assigned.iter().all(|a| a.is_some()) {
        if state.rem.iter().all(|&r| r == 0) {
            let secret: String = state
                .assigned
                .iter()
                .map(|a| (b'0' + a.unwrap()) as char)
                .collect();
            return Some(secret);
        }
        return None;
    }

    let n = state.domain.len();

    // Pick the active clue with the smallest combinatorial branching factor C(possible, rem)
    let mut best_clue: Option<(u64, usize)> = None;
    for (i, clue) in clues.iter().enumerate() {
        let needed = state.rem[i] as usize;
        if needed == 0 {
            continue;
        }
        let possible = (0..n)
            .filter(|&j| state.assigned[j].is_none() && (state.domain[j] & (1u16 << clue[j])) != 0)
            .count();
        let score = binom(possible, needed);
        if best_clue.is_none_or(|(best_score, _)| score < best_score) {
            best_clue = Some((score, i));
        }
    }

    if let Some((_, clue_idx)) = best_clue {
        // Choose an active position in this clue appearing in the most active clues
        let mut best_pos = 0usize;
        let mut best_freq = 0usize;
        for j in 0..n {
            let d = clues[clue_idx][j];
            if state.assigned[j].is_none() && (state.domain[j] & (1u16 << d)) != 0 {
                let freq = clues
                    .iter()
                    .enumerate()
                    .filter(|&(i, c)| state.rem[i] > 0 && c[j] == d)
                    .count();
                if freq > best_freq {
                    best_freq = freq;
                    best_pos = j;
                }
            }
        }

        let d = clues[clue_idx][best_pos];
        let bit = 1u16 << d;

        // Branch 1: position equals d
        let mut branch_eq = state.clone();
        branch_eq.domain[best_pos] = bit;
        if let Some(sol) = search(branch_eq, clues) {
            return Some(sol);
        }

        // Branch 2: position does not equal d
        state.domain[best_pos] &= !bit;
        return search(state, clues);
    }

    // Fallback when all clues are already satisfied: branch on smallest remaining domain
    let pos = (0..n)
        .filter(|&j| state.assigned[j].is_none())
        .min_by_key(|&j| state.domain[j].count_ones())
        .unwrap();
    let mask = state.domain[pos];
    for d in 0..10u8 {
        let bit = 1u16 << d;
        if mask & bit != 0 {
            let mut next = state.clone();
            next.domain[pos] = bit;
            if let Some(sol) = search(next, clues) {
                return Some(sol);
            }
        }
    }

    None
}

pub fn solve(attempts: &[(&str, u8)]) -> String {
    let num_digits = attempts[0].0.len();
    let clues: Vec<Vec<u8>> = attempts
        .iter()
        .map(|(g, _)| g.bytes().map(|b| b - b'0').collect())
        .collect();
    let counts: Vec<u8> = attempts.iter().map(|&(_, k)| k).collect();

    let state = State::new(num_digits, &counts);
    search(state, &clues).expect("No consistent sequence found for the given clues")
}

pub fn solve_default() -> String {
    let attempts = [
        ("5616185650518293", 2),
        ("3847439647293047", 1),
        ("5855462940810587", 3),
        ("9742855507068353", 3),
        ("4296849643607543", 3),
        ("3174248439465858", 1),
        ("4513559094146117", 2),
        ("7890971548908067", 3),
        ("8157356344118483", 1),
        ("2615250744386899", 2),
        ("8690095851526254", 3),
        ("6375711915077050", 1),
        ("6913859173121360", 1),
        ("6442889055042768", 2),
        ("2321386104303845", 0),
        ("2326509471271448", 2),
        ("5251583379644322", 2),
        ("1748270476758276", 3),
        ("4895722652190306", 1),
        ("3041631117224635", 3),
        ("1841236454324589", 3),
        ("2659862637316867", 2),
    ];
    solve(&attempts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        let attempts = [
            ("90342", 2),
            ("70794", 0),
            ("39458", 2),
            ("34109", 1),
            ("51545", 2),
            ("12531", 1),
        ];
        assert_eq!("39542", solve(&attempts));
    }

    #[test]
    fn test_solution() {
        assert_eq!("4640261571849533", solve_default());
    }
}
