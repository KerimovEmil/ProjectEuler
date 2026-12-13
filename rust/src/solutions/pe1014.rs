const DEFAULT_BLOCKS_24: [&str; 11] = [
    "ABCDKMPR", "ABJKLMNW", "ACIOQTUW", "ADFMPQTU", "AEFNPTVX", "AEFQRSTW", "AEGIMQSU", "BDEKORUX",
    "BEFGHIKU", "DEFHKOSW", "FHIJKRST",
];

fn to_mask(s: &str) -> u32 {
    let mut mask = 0u32;
    for b in s.bytes() {
        mask |= 1u32 << (b - b'A');
    }
    mask
}

fn from_mask(mask: u32, v: usize) -> String {
    let mut s = String::new();
    for i in 0..v {
        if (mask >> i) & 1 == 1 {
            s.push((b'A' + i as u8) as char);
        }
    }
    s
}

fn span_gf2(vectors: &[u32]) -> Vec<u32> {
    let mut basis: Vec<u32> = Vec::new();
    for &v in vectors {
        let mut vec = v;
        for &b in &basis {
            vec = vec.min(vec ^ b);
        }
        if vec != 0 {
            basis.push(vec);
            basis.sort_unstable_by(|a, b| b.cmp(a));
        }
    }
    let mut codewords = vec![0u32];
    for &b in &basis {
        let len = codewords.len();
        for i in 0..len {
            codewords.push(codewords[i] ^ b);
        }
    }
    codewords
}

fn solve_fano(k: u32, v: usize, given_blocks: &[&str], target_mask: u32, all_ones: u32) -> String {
    let comp_vecs: Vec<u32> = given_blocks.iter().map(|b| to_mask(b) ^ all_ones).collect();
    for c in span_gf2(&comp_vecs) {
        let block = c ^ all_ones;
        if block.count_ones() == k && (block & target_mask) == target_mask {
            return from_mask(block, v);
        }
    }

    if given_blocks.len() >= 2 {
        let b1 = to_mask(given_blocks[0]);
        let b2 = to_mask(given_blocks[1]);
        let b3 = (b1 & b2) | (all_ones ^ (b1 | b2));
        if b3.count_ones() == k && (b3 & target_mask) == target_mask {
            return from_mask(b3, v);
        }
    }

    panic!("No block found");
}

pub fn solve(t: usize, k: u32, v: usize, given_blocks: &[&str], query: &str) -> String {
    let all_ones = (1u32 << v) - 1;
    let target_mask = to_mask(query);

    if (t, k, v) == (2, 3, 7) {
        return solve_fano(k, v, given_blocks, target_mask, all_ones);
    }

    let mut vecs: Vec<u32> = given_blocks.iter().map(|b| to_mask(b)).collect();
    vecs.push(all_ones);
    for c in span_gf2(&vecs) {
        if c.count_ones() == k && (c & target_mask) == target_mask {
            return from_mask(c, v);
        }
    }

    panic!("No block found containing {query}");
}

pub fn solve_default() -> String {
    solve(5, 8, 24, &DEFAULT_BLOCKS_24, "CGJLV")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!("BEG", solve(2, 3, 7, &["ABC", "BDF"], "EG"));
    }

    #[test]
    fn test_solution() {
        assert_eq!("CFGJLMVW", solve_default());
    }
}
