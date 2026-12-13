//! PROBLEM
//!
//! If p is the perimeter of a right angle triangle with integral length sides,
//! {a,b,c}, there are exactly three solutions for p = 120.
//!
//! (20,48,52), (24,45,51), (30,40,50)
//!
//! For which value of p <= 1000, is the number of solutions maximised?
//!
//! ANSWER: 840

use std::collections::HashSet;

fn generate_pythagorean_triples(max_perimeter: usize) -> HashSet<(usize, usize, usize)> {
    let mut triples = HashSet::new();
    let mut n = 1usize;
    while 2 * (n + 1) * (2 * n + 1) <= max_perimeter {
        let mut m = n + 1;
        while 2 * m * (m + n) <= max_perimeter {
            let max_k = max_perimeter / (2 * m * (m + n));
            for k in 1..=max_k {
                let a = k * (m * m - n * n);
                let b = k * 2 * n * m;
                let c = k * (m * m + n * n);
                let triple = if a < b { (a, b, c) } else { (b, a, c) };
                triples.insert(triple);
            }
            m += 1;
        }
        n += 1;
    }
    triples
}

pub fn solve(max_perimeter: usize) -> usize {
    let triples = generate_pythagorean_triples(max_perimeter);
    let mut counts = vec![0usize; max_perimeter + 1];
    for (a, b, c) in triples {
        counts[a + b + c] += 1;
    }

    let mut ans = 0;
    let mut max_solutions = 0;
    for (p, &count) in counts.iter().enumerate().skip(10).step_by(2) {
        if count > max_solutions {
            max_solutions = count;
            ans = p;
        }
    }
    ans
}

pub fn solve_default() -> String {
    solve(1000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("840", solve_default());
    }
}
