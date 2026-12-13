//! PROBLEM
//!
//! The primes 3, 7, 109, and 673, are quite remarkable. By taking any two primes and
//! concatenating them in any order the result will always be prime. For example, taking 7 and
//! 109, both 7109 and 1097 are prime. The sum of these four primes, 792, represents the lowest
//! sum for a set of four primes with this property.
//!
//! Find the lowest sum for a set of five primes for which any two primes concatenate to produce
//! another prime.
//!
//! ANSWER: 26033

use crate::util::{is_prime, primes_upto};

fn concat(a: u64, b: u64) -> u64 {
    let mut mul = 10;
    while mul <= b {
        mul *= 10;
    }
    a * mul + b
}

fn is_prime_pair(a: u64, b: u64) -> bool {
    is_prime(concat(a, b)) && is_prime(concat(b, a))
}

pub fn solve(max_prime: usize) -> u64 {
    let primes: Vec<u64> = primes_upto(max_prime)
        .into_iter()
        .map(|p| p as u64)
        .collect();
    let num_p = primes.len();

    for (i1, &p1) in primes.iter().enumerate() {
        for i2 in (i1 + 1)..num_p {
            let p2 = primes[i2];
            if !is_prime_pair(p1, p2) {
                continue;
            }
            for i3 in (i2 + 1)..num_p {
                let p3 = primes[i3];
                if !is_prime_pair(p1, p3) || !is_prime_pair(p2, p3) {
                    continue;
                }
                for i4 in (i3 + 1)..num_p {
                    let p4 = primes[i4];
                    if !is_prime_pair(p1, p4) || !is_prime_pair(p2, p4) || !is_prime_pair(p3, p4) {
                        continue;
                    }
                    for &p5 in &primes[(i4 + 1)..num_p] {
                        if is_prime_pair(p1, p5)
                            && is_prime_pair(p2, p5)
                            && is_prime_pair(p3, p5)
                            && is_prime_pair(p4, p5)
                        {
                            return p1 + p2 + p3 + p4 + p5;
                        }
                    }
                }
            }
        }
    }

    unreachable!("no prime 5-tuple found below {max_prime}");
}

pub fn solve_default() -> String {
    solve(10_000).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution() {
        assert_eq!("26033", solve_default());
    }
}
