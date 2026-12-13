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

/// Greatest common divisor (Euclidean algorithm).
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Least common multiple.
pub fn lcm(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 {
        0
    } else {
        a / gcd(a, b) * b
    }
}

/// Modular exponentiation: `(base^exp) % modulus` using `u128` to avoid overflow.
pub fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    if modulus == 1 {
        return 0;
    }
    let m = u128::from(modulus);
    let mut b = u128::from(base) % m;
    let mut result = 1u128;
    while exp > 0 {
        if exp & 1 == 1 {
            result = (result * b) % m;
        }
        b = (b * b) % m;
        exp >>= 1;
    }
    base = result as u64;
    base
}

/// Modular multiplicative inverse of `a` mod `m` (assuming `gcd(a, m) == 1`).
pub fn mod_inv(a: u64, m: u64) -> u64 {
    let (mut t, mut new_t) = (0i128, 1i128);
    let (mut r, mut new_r) = (i128::from(m), i128::from(a % m));
    while new_r != 0 {
        let q = r / new_r;
        (t, new_t) = (new_t, t - q * new_t);
        (r, new_r) = (new_r, r - q * new_r);
    }
    assert_eq!(r, 1, "{a} is not invertible mod {m}");
    if t < 0 {
        t += i128::from(m);
    }
    t as u64
}

/// Deterministic Miller-Rabin primality test for all `u64`.
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for &p in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n == p {
            return true;
        }
        if n.is_multiple_of(p) {
            return false;
        }
    }
    let mut d = n - 1;
    let mut s = 0u32;
    while d.is_multiple_of(2) {
        d /= 2;
        s += 1;
    }
    for &a in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if a >= n {
            continue;
        }
        let mut x = mod_pow(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        let mut composite = true;
        for _ in 1..s {
            x = ((u128::from(x) * u128::from(x)) % u128::from(n)) as u64;
            if x == n - 1 {
                composite = false;
                break;
            }
        }
        if composite {
            return false;
        }
    }
    true
}

/// Mobius function sieve for `0..=n`.
pub fn mobius_sieve(n: usize) -> Vec<i8> {
    let mut mu = vec![1i8; n + 1];
    mu[0] = 0;
    let mut is_prime = vec![true; n + 1];
    if n >= 1 {
        is_prime[0] = false;
        is_prime[1] = false;
    }
    for i in 2..=n {
        if is_prime[i] {
            for j in (i..=n).step_by(i) {
                is_prime[j] = false;
                mu[j] = -mu[j];
            }
            let i2 = i.saturating_mul(i);
            if i2 <= n {
                for j in (i2..=n).step_by(i2) {
                    mu[j] = 0;
                }
            }
        }
    }
    mu
}

/// Binomial coefficient `C(n, k)` for values that fit in `u128`.
pub fn combin(n: u64, k: u64) -> u128 {
    if k > n {
        return 0;
    }
    let k = k.min(n - k);
    let mut res = 1u128;
    for i in 1..=k {
        res = res * u128::from(n - k + i) / u128::from(i);
    }
    res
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

    #[test]
    fn test_number_theory_helpers() {
        assert_eq!(6, gcd(54, 24));
        assert_eq!(216, lcm(54, 24));
        assert_eq!(1, mod_pow(2, 10, 1023));
        assert_eq!(4, mod_inv(3, 11));
        assert!(is_prime(104_743));
        assert!(!is_prime(104_745));
        assert_eq!(252, combin(10, 5));
        assert_eq!(vec![0, 1, -1, -1, 0, -1, 1], mobius_sieve(6));
    }
}
