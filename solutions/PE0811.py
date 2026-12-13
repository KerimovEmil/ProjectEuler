r"""
PROBLEM

Let b(n) be the largest power of 2 that divides n. For example b(24) = 8.

Define the recursive function:
    A(0) = 1
    A(2n) = 3A(n) + 5A(2n - b(n))   for n > 0
    A(2n + 1) = A(n)

and let H(t, r) = A((2^t + 1)^r).

You are given H(3, 2) = A(81) = 636056.

Find H(10^14 + 31, 62). Give your answer modulo 1,000,062,031.

ANSWER: 327287526
Solve time: ~0.0001 seconds

---
MATHEMATICAL DERIVATION:

1. Action of the Recurrence on Binary Representations:
   - A(2n + 1) = A(n) strips trailing 1-bits without changing the value.
   - Suppose n = X 1 0^z in binary (so b(n) = 2^z). Then:
       2n        = X 1 0^(z+1)   (appends a 0-bit at the end)
       2n - b(n) = X 0 1 0^z     (inserts a 0-bit immediately to the left of the last 1-bit)

2. Factorization Over 0-Bits:
   By induction on the number of 1-bits and 0-bits in n, every 0-bit in the binary
   representation of n contributes an independent multiplicative factor c_k, where k is
   the number of 1-bits to the left of that 0-bit:
     A(n) = product over all 0-bits in n of c_(# of 1-bits to its left)

   The constants c_k satisfy:
     c_0 = 1
     c_k = 5 * c_(k-1) + 3   (closed form: c_k = (7 * 5^k - 3) / 4)
   giving c_1 = 8, c_2 = 43, c_3 = 218, c_4 = 1093, ...

   Example: n = 81 = 1010001_2 has one 0-bit after the 1st 1-bit and three 0-bits after
   the 2nd 1-bit, so A(81) = c_1^1 * c_2^3 = 8 * 43^3 = 636056.

3. Binary Expansion of (2^t + 1)^r:
   By the binomial theorem:
     (2^t + 1)^r = sum_{k=0}^r C(r, k) * 2^(k * t).

   Whenever the largest binomial coefficient C(r, r // 2) < 2^t (no carries between terms),
   the binary expansion is simply the concatenation of C(r, r), C(r, r-1), ..., C(r, 0),
   each (after the leading 1) left-padded with zeros to width t.

   For t = 10^14 + 31 and r = 62, the largest coefficient is C(62, 31) ~ 4.65 * 10^17 < 2^59 << 2^t.
   Walking the 63 blocks from k = r down to 0 while maintaining c_p (where p is the running
   popcount of 1-bits seen so far):
     - Each leading padding gap of (t - bit_length(C(r, k))) zeros multiplies the answer
       by c_p^(t - bit_length(C(r, k))) mod M via modular exponentiation.
     - Each bit of C(r, k) either updates c_p <- (5 * c_p + 3) mod M (on a 1-bit) or
       multiplies the answer by c_p mod M (on a 0-bit).

4. Complexity:
   O(r^2 + r * log(t)) arithmetic operations — runs in under a millisecond.
"""

import math
import unittest

from util.utils import timeit


class Problem811:
    def __init__(self, t: int = 10**14 + 31, r: int = 62, mod: int = 1_000_062_031):
        self.t = t
        self.r = r
        self.mod = mod

    def compute_H(self, t: int, r: int, mod: int | None = None) -> int:
        if math.comb(r, r // 2).bit_length() > t:
            raise ValueError(f"Binomial blocks overlap for t={t}, r={r}")

        ans = 1
        c_p = 1  # c_0 = 1; updated via c_p = 5 * c_p + 3 on each 1-bit

        for k in range(r, -1, -1):
            bits = bin(math.comb(r, k))[2:]
            if k < r:
                pad = t - len(bits)
                if pad > 0:
                    if mod is not None:
                        ans = (ans * pow(c_p, pad, mod)) % mod
                    else:
                        ans *= c_p**pad

            for ch in bits:
                if ch == "1":
                    c_p = 5 * c_p + 3
                    if mod is not None:
                        c_p %= mod
                else:
                    ans *= c_p
                    if mod is not None:
                        ans %= mod

        return ans

    @timeit
    def solve(self) -> int:
        return self.compute_H(self.t, self.r, self.mod)


class Solution811(unittest.TestCase):
    def setUp(self):
        self.problem = Problem811()

    def test_samples(self):
        self.assertEqual(636056, self.problem.compute_H(3, 2))
        self.assertEqual(497254221583204352, self.problem.compute_H(4, 3))

    def test_solution(self):
        self.assertEqual(327287526, self.problem.solve())


if __name__ == "__main__":
    unittest.main()
