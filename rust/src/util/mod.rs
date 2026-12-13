use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

/// Runs a closure, prints its elapsed time, and returns its result.
/// Mirrors the `@timeit` decorator in `util/utils.py`.
pub fn timeit<F, T>(label: &str, f: F) -> T
where
    F: FnOnce() -> T,
{
    let start = Instant::now();
    let result = f();
    let elapsed = start.elapsed();
    println!("{label} took {:.6}s", elapsed.as_secs_f64());
    result
}

/// Resolves a file inside the repo's shared `problem_data/` directory.
pub fn problem_data_path(filename: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("problem_data")
        .join(filename)
}

/// Sieve of Eratosthenes returning a boolean vec of length `n + 1`
/// where `sieve[i]` is `true` iff `i` is prime.
pub fn prime_sieve(n: usize) -> Vec<bool> {
    let mut sieve = vec![true; n + 1];
    sieve[0] = false;
    if n >= 1 {
        sieve[1] = false;
    }
    let mut i = 2;
    while i * i <= n {
        if sieve[i] {
            let mut j = i * i;
            while j <= n {
                sieve[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    sieve
}

/// Returns all prime numbers `<= n`.
pub fn primes_upto(n: usize) -> Vec<usize> {
    prime_sieve(n)
        .into_iter()
        .enumerate()
        .filter_map(|(i, is_prime)| is_prime.then_some(i))
        .collect()
}

/// Returns the number of primes `<= n`.
pub fn count_primes_upto(n: usize) -> usize {
    prime_sieve(n).into_iter().filter(|&p| p).count()
}

/// Returns `true` if the base-10 representation of `n` is a palindrome.
pub fn is_palindrome(n: u64) -> bool {
    let mut rev = 0;
    let mut x = n;
    while x > 0 {
        rev = rev * 10 + x % 10;
        x /= 10;
    }
    rev == n
}

/// Returns the prime factorization of `n` as `{prime: multiplicity}`.
/// Mirrors `primes_of_n` in `util/utils.py`.
pub fn primes_of_n(mut n: u64) -> BTreeMap<u64, u32> {
    let mut factors = BTreeMap::new();
    let mut p = 2;
    while p * p <= n {
        while n.is_multiple_of(p) {
            *factors.entry(p).or_insert(0) += 1;
            n /= p;
        }
        p += 1;
    }
    if n > 1 {
        *factors.entry(n).or_insert(0) += 1;
    }
    factors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_primes_upto() {
        assert_eq!(vec![2, 3, 5, 7], primes_upto(10));
        assert_eq!(4, count_primes_upto(10));
    }

    #[test]
    fn test_is_palindrome() {
        assert!(is_palindrome(9009));
        assert!(is_palindrome(906609));
        assert!(!is_palindrome(1234));
    }

    #[test]
    fn test_primes_of_n() {
        let factors = primes_of_n(13195);
        assert_eq!(
            vec![5, 7, 13, 29],
            factors.keys().copied().collect::<Vec<_>>()
        );
    }
}
