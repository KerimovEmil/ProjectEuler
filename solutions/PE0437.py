r"""
PROBLEM

When we calculate $8^n$ modulo $11$ for $n=0$ to $9$ we get: $1, 8, 9, 6, 4, 10, 3, 2, 5, 7$.

As we see all possible values from $1$ to $10$ occur. So $8$ is a primitive root of $11$.

But there is more:

If we take a closer look we see:

$1+8=9$

$8+9=17 \equiv 6 \bmod 11$

$9+6=15 \equiv 4 \bmod 11$

$6+4=10$

$4+10=14 \equiv 3 \bmod 11$

$10+3=13 \equiv 2 \bmod 11$

$3+2=5$

$2+5=7$

$5+7=12 \equiv 1 \bmod 11$.

So the powers of $8 \bmod 11$ are cyclic with period $10$, and $8^n + 8^{n+1} \equiv 8^{n+2} \pmod{11}$.

$8$ is called a Fibonacci primitive root of $11$.

Not every prime has a Fibonacci primitive root.

There are $323$ primes less than $10000$ with one or more Fibonacci primitive roots and the sum of these primes is $1480491$.

Find the sum of the primes less than $100\,000\,000$ with at least one Fibonacci primitive root.

ANSWER: 74204709657207
Solve time: ~31 seconds

---
MATHEMATICAL DERIVATION:

1. Polynomial Characterization over F_p:
   A primitive root g modulo a prime p is a Fibonacci primitive root if:
     g^n + g^(n+1) == g^(n+2) (mod p)
   Since g != 0 (mod p), dividing by g^n gives the quadratic equation:
     x^2 - x - 1 == 0 (mod p)
   Thus g is a Fibonacci primitive root mod p if and only if g is both a root
   of x^2 - x - 1 in F_p and a generator of the cyclic group F_p^*.

2. Splitting Criterion via Quadratic Reciprocity & Frobenius:
   By the quadratic formula, the roots in F_p are (1 +/- sqrt(5)) / 2.
   - For p = 2: x^2 - x - 1 = x^2 + x + 1 is irreducible over F_2 (no roots).
   - For p = 5: x^2 - x - 1 == (x - 3)^2 (mod 5), and 3 is a primitive root mod 5.
   - For odd p != 5: sqrt(5) exists in F_p iff (5 / p) = 1. By Quadratic
     Reciprocity, (5 / p) = (p / 5) = 1 iff p == 1 or 4 (mod 5), i.e.
     p == 1 or 9 (mod 10).
   - When p == 2 or 3 (mod 5), x^2 - x - 1 is irreducible over F_p and its
     roots lie in the quadratic extension F_{p^2}, where the Frobenius map
     sigma(x) = x^p swaps the two roots alpha and 1 - alpha (the odd-prime
     analogue of an Artin-Schreier extension). Such primes have no roots in F_p
     and are immediately eliminated.

3. Vieta's Formulas and the p mod 4 Reduction:
   For p == 1 or 4 (mod 5), let r1 = (1 + sqrt(5)) / 2 and r2 = 1 - r1 be the
   two roots in F_p. By Vieta's formulas:
     r1 + r2 == 1 (mod p)   and   r1 * r2 == -1 (mod p)  =>  r2 == -r1^(-1) (mod p)
   To test whether r in {r1, r2} is a primitive root, we check:
     r^((p - 1) / q) != 1 (mod p)  for every prime factor q | (p - 1).
   Using r2 == -r1^(-1) (mod p):
   - For every ODD prime q | (p - 1), (p - 1) / q is even, so (-1)^((p - 1) / q) = 1.
     Hence r2^((p - 1) / q) == (r1^((p - 1) / q))^(-1) (mod p), meaning r1 and r2
     have the exact same pass/fail result for all odd prime factors q | (p - 1).
   - For q = 2:
     * If p == 1 (mod 4), (p - 1) / 2 is even, so r2^((p - 1) / 2) == r1^((p - 1) / 2).
       Thus r1 is a primitive root iff r2 is a primitive root; checking r1 alone
       (against q = 2 and all odd q | (p - 1)) is both necessary and sufficient.
     * If p == 3 (mod 4), (p - 1) / 2 is odd, so r2^((p - 1) / 2) == -r1^((p - 1) / 2).
       Exactly one of {r1, r2} is a quadratic non-residue (passes q = 2), so at
       least one of {r1, r2} is a primitive root iff r1 passes all ODD prime
       factors q | (p - 1).

4. Fast Factorization and Modular Square Roots:
   - A NumPy uint16 smallest-prime-factor (SPF) table up to N = 10^8 stores
     the smallest prime factor <= 10^4 for every composite integer (0 for
     primes), simultaneously providing all candidate primes p == 1 or 9 (mod 10)
     and O(log p) factorization of p - 1 in ascending prime order (testing small
     factors q = 3, 5, 7 first for early rejection).
   - sqrt(5) mod p is computed via specialized Tonelli-Shanks without a
     redundant Legendre check (since p == 1, 9 mod 10 already guarantees
     (5 / p) = 1), using 1-pow closed forms for p == 3 (mod 4) and
     p == 5 (mod 8), and skipping guaranteed residues z = 2, 5 for p == 1 (mod 8).
"""

import math
import unittest

import numpy as np

from util.utils import primes_upto, timeit


_QNR_CANDIDATES = (3, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97)


def _sqrt5_mod_p(p: int) -> int:
    """Computes sqrt(5) mod p for an odd prime p == 1 or 4 (mod 5)."""
    if (p & 3) == 3:
        return pow(5, (p + 1) >> 2, p)
    if (p & 7) == 5:
        v = pow(10, (p - 5) >> 3, p)
        i = (10 * v * v) % p
        return (5 * v * (i - 1)) % p

    # General Tonelli-Shanks for p == 1 (mod 8)
    pm1 = p - 1
    q = pm1
    s = 0
    while (q & 1) == 0:
        q >>= 1
        s += 1

    half = pm1 >> 1
    z = 0
    for cand in _QNR_CANDIDATES:
        if pow(cand, half, p) == pm1:
            z = cand
            break
    if z == 0:
        z = 101
        while pow(z, half, p) != pm1:
            z += 2

    c = pow(z, q, p)
    r = pow(5, (q + 1) >> 1, p)
    t = pow(5, q, p)
    m = s

    while t != 1:
        temp = (t * t) % p
        i = 1
        while temp != 1:
            temp = (temp * temp) % p
            i += 1
        b = pow(c, 1 << (m - i - 1), p)
        r = (r * b) % p
        c = (b * b) % p
        t = (t * c) % p
        m = i

    return r


class Problem437:
    def __init__(self, limit: int = 10**8):
        self.limit = limit

    def sum_fibonacci_primitive_root_primes(self, limit: int) -> tuple[int, int]:
        """Returns (count, total_sum) of primes p < limit with a Fibonacci primitive root."""
        if limit <= 5:
            return 0, 0

        root_limit = math.isqrt(limit)
        dtype = np.uint16 if root_limit < 65535 else np.uint32
        factor = np.zeros(limit, dtype=dtype)
        small_primes = primes_upto(root_limit)
        # Iterate in reverse so factor[n] stores the SMALLEST prime factor (SPF)
        for q in small_primes[::-1]:
            q_int = int(q)
            factor[q_int * q_int::q_int] = q_int

        # Candidate odd primes with (5 / p) = 1: p == 1 or 9 (mod 10)
        primes_mod10_1 = np.flatnonzero(factor[11:limit:10] == 0) * 10 + 11
        primes_mod10_9 = np.flatnonzero(factor[19:limit:10] == 0) * 10 + 19

        factor_mv = memoryview(factor)
        count = 1  # p = 5 has Fibonacci primitive root g = 3
        total = 5

        for candidates in (primes_mod10_1, primes_mod10_9):
            for p in candidates.tolist():
                s5 = _sqrt5_mod_p(p)
                r1 = ((1 + s5) * ((p + 1) >> 1)) % p

                pm1 = p - 1
                # If p == 1 (mod 4), check q = 2 first (rejects 50% immediately)
                if (pm1 & 3) == 0:
                    if pow(r1, pm1 >> 1, p) == 1:
                        continue

                # Strip factors of 2 from p - 1 and test all distinct odd prime factors
                n = pm1
                while (n & 1) == 0:
                    n >>= 1

                is_valid = True
                while n > 1:
                    q = factor_mv[n]
                    if q == 0:
                        q = n
                    if pow(r1, pm1 // q, p) == 1:
                        is_valid = False
                        break
                    while n % q == 0:
                        n //= q

                if is_valid:
                    count += 1
                    total += p

        return count, total

    @timeit
    def solve(self) -> int:
        _, total = self.sum_fibonacci_primitive_root_primes(self.limit)
        return total


class Solution437(unittest.TestCase):
    def setUp(self):
        self.problem = Problem437()

    def test_sample(self):
        count, total = self.problem.sum_fibonacci_primitive_root_primes(10000)
        self.assertEqual(323, count)
        self.assertEqual(1480491, total)

    def test_solution(self):
        self.assertEqual(74204709657207, self.problem.solve())


if __name__ == "__main__":
    unittest.main()
