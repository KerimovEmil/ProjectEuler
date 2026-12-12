r"""
PROBLEM

The flipping game is a two player game played on an $N$ by $N$ square board.

Each square contains a disk with one side white and one side black.

The game starts with all disks showing their white side.

A turn consists of flipping all disks in a rectangle with the following properties:

- the upper right corner of the rectangle contains a white disk
- the rectangle width is a perfect square ($1$, $4$, $9$, $16$, ...)
- the rectangle height is a triangular number ($\frac{1}{2} n(n + 1)$ for positive integer $n$: $1$, $3$, $6$, $10$, ...)

Players alternate turns. A player wins by turning the grid all black.

Let $W(N)$ be the number of winning moves for the first player on an $N$ by $N$ board
with all disks white, assuming perfect play.

$W(1) = 1$, $W(2) = 0$, $W(5) = 8$ and $W(10^2) = 31395$.

Find $W(10^6)$.

ANSWER: 3996390106631
Solve time: ~28 seconds

---
MATHEMATICAL DERIVATION:

1. Sprague-Grundy and Tartaglia's Theorem (2D Turning-Turtles Product):
   This 2D coin-flipping game is the Tartaglia product of two independent 1D
   turning-turtles games:
   - Horizontal 1D game: choose a white coin at position x (1 <= x <= N) and a
     square width s = k^2 <= x, and flip all coins in the interval [x - s + 1, x].
   - Vertical 1D game: choose a white coin at position y (1 <= y <= N) and a
     triangular height t = k(k + 1)/2 <= y, and flip all coins in [y - t + 1, y].

   By the Sprague-Grundy theorem and Tartaglia's theorem, the Grundy value
   (nim-value) of a single white coin at (x, y) is the Nim-product of the 1D
   Grundy values of its coordinates:
     G(x, y) = g_W(x) (x) g_H(y)
   where (x) denotes Nim-multiplication in Conway's field On_2 of characteristic 2.

2. Artin-Schreier Tower of Finite Fields (F_{2^(2^k)}):
   Under Nim-addition (^, bitwise XOR) and Nim-multiplication ((x)), the
   integers [0, 2^(2^k) - 1] form the finite field F_{2^(2^k)}, built as an
   Artin-Schreier tower:
   - {0, 1} = F_2
   - {0..3} = F_4, adjoining F_1 = 2 as a root of x^2 ^ x = 1 (2 (x) 2 = 3)
   - {0..15} = F_16, adjoining F_2 = 4 as a root of x^2 ^ x = 2 (4 (x) 4 = 6)
   - In general, every Fermat power F_k = 2^(2^k) satisfies the Artin-Schreier
     equation:
       F_k (x) F_k = F_k ^ (F_k / 2)   <==>   F_k^2 ^ F_k = F_k / 2

   Using this rule on powers of 2 gives the exact 16 x 16 table of
   (2^i) (x) (2^j) for F_{2^16}. Since the multiplicative group F_{65536}^* is
   cyclic of order 65535 = 3 * 5 * 17 * 257, finding a primitive generator g
   yields discrete log / antilog tables so every Nim-product and Nim-inverse
   in F_{2^16} runs in O(1) time.

3. 1D Prefix-XOR Grundy Recurrence:
   Let PW[x] = g_W(1) ^ g_W(2) ^ ... ^ g_W(x) with PW[0] = 0.
   Flipping the contiguous interval [x - s + 1, x] removes the coin at x and
   toggles coins at x - s + 1, ..., x - 1, whose combined Grundy value is:
     g_W(x - 1) ^ g_W(x - 2) ^ ... ^ g_W(x - s + 1) = PW[x - 1] ^ PW[x - s]
   Therefore:
     g_W(x) = mex { PW[x - 1] ^ PW[x - s] : s = k^2 <= x }
     PW[x]  = PW[x - 1] ^ g_W(x)
   Equivalently, g_W(x) is the smallest m >= 0 such that (PW[x - 1] ^ m) does
   not appear in the set S_W(x) = { PW[x - s] : s = k^2 <= x }.
   The exact same recurrence holds for PH[y] with triangular heights t <= y.

4. Collapsing the N x N Board and Counting Winning First Moves:
   By distributivity of Nim-multiplication over XOR in F_{2^16}, the initial
   board's total Grundy value collapses from an N^2 = 10^12 double sum into
   two O(N) prefix XORs:
     G_total = XOR_{x=1..N} XOR_{y=1..N} (g_W(x) (x) g_H(y))
             = PW[N] (x) PH[N]

   Flipping rectangle [x - s + 1, x] x [y - t + 1, y] changes the board's
   Grundy value by:
     delta_W (x) delta_H
   where delta_W = PW[x] ^ PW[x - s] and delta_H = PH[y] ^ PH[y - t].
   Since all coins start white, every rectangle is a legal first move, and a
   move is winning iff delta_W (x) delta_H == G_total.
   - If G_total == 0, there are 0 winning moves.
   - If G_total != 0, then delta_W != 0 uniquely determines:
       delta_H = G_total (x) (delta_W)^(-1)  in F_{2^16}
   Counting frequencies freq_W[dw] and freq_H[dh] via vectorized NumPy
   bincounts gives:
     W(N) = sum_{dw = 1..65535} freq_W[dw] * freq_H[G_total (x) dw^(-1)]

5. Two-Level Block-Vectorized Bitset Acceleration:
   Computing PW[1..N] and PH[1..N] directly takes O(N^(3/2)) ~ 1.6 * 10^9
   scalar operations. Processing positions with two-level blocking (inner
   blocks of 256 for fast Python updates, outer blocks of 16384 for coarse
   NumPy uint64 bitwise-OR propagation) and skipping full 64-bit words during
   the mex scan cuts the total runtime in half.
"""

import math
import unittest

import numpy as np

from util.utils import timeit


def build_nim_field_tables() -> tuple[list[int], list[int]]:
    """
    Constructs discrete antilog (exp) and log tables for F_{2^16}^* using the
    Artin-Schreier relation F_k^2 ^ F_k = F_k / 2 for Fermat powers F_k = 2^(2^k).
    """
    pow2_mul = [[0] * 16 for _ in range(16)]

    def mul_pow2(a: int, b: int) -> int:
        if a == 0:
            return 1 << b
        if b == 0:
            return 1 << a
        if pow2_mul[a][b]:
            return pow2_mul[a][b]
        # Largest power of 2 (k = 2^m) with k <= max(a, b)
        k = 1
        while (k << 1) <= max(a, b):
            k <<= 1
        if a >= k and b >= k:
            # Artin-Schreier relation: (2^k)^2 = 2^k ^ 2^(k - 1)
            sub = mul_pow2(a - k, b - k)
            res = nim_mul(1 << k, sub) ^ nim_mul(1 << (k - 1), sub)
        elif a >= k:
            res = mul_pow2(a - k, b) << k
        else:
            res = mul_pow2(a, b - k) << k
        pow2_mul[a][b] = res
        return res

    def nim_mul(x: int, y: int) -> int:
        res = 0
        for i in range(16):
            if (x >> i) & 1:
                for j in range(16):
                    if (y >> j) & 1:
                        res ^= mul_pow2(i, j)
        return res

    def nim_pow(base: int, exp: int) -> int:
        ans = 1
        while exp:
            if exp & 1:
                ans = nim_mul(ans, base)
            base = nim_mul(base, base)
            exp >>= 1
        return ans

    # Order of F_{2^16}^* is 65535 = 3 * 5 * 17 * 257
    factors = (3, 5, 17, 257)
    g = 2
    while any(nim_pow(g, 65535 // f) == 1 for f in factors):
        g += 1

    g_mul_bit = [nim_mul(1 << i, g) for i in range(16)]
    exp_tbl = [0] * 65535
    log_tbl = [0] * 65536
    cur = 1
    for i in range(65535):
        exp_tbl[i] = cur
        log_tbl[cur] = i
        nxt = 0
        tmp = cur
        bit_idx = 0
        while tmp:
            if tmp & 1:
                nxt ^= g_mul_bit[bit_idx]
            tmp >>= 1
            bit_idx += 1
        cur = nxt

    return exp_tbl, log_tbl


def _propagate_block(
    mask: np.ndarray,
    prefix: np.ndarray,
    lo: int,
    hi: int,
    limit_hi: int,
    moves: list[int],
) -> np.ndarray:
    """Propagates bitmasks for prefix[lo:hi] to future positions in [hi, limit_hi)."""
    p_arr = prefix[lo:hi]
    words = p_arr >> 6
    max_w = int(words.max())
    if max_w >= mask.shape[0]:
        extra = np.zeros((max_w + 1 - mask.shape[0], mask.shape[1]), dtype=np.uint64)
        mask = np.vstack((mask, extra))

    bits = np.uint64(1) << (p_arr & 63).astype(np.uint64)
    block_word_bits = np.zeros((max_w + 1, hi - lo), dtype=np.uint64)
    active_words = []
    for w in range(max_w + 1):
        wb = np.where(words == w, bits, np.uint64(0))
        if wb.any():
            block_word_bits[w] = wb
            active_words.append(w)

    for mv in moves:
        dst_lo = lo + mv
        if dst_lo >= limit_hi:
            break
        dst_hi = hi + mv
        if dst_hi <= hi:
            continue
        src_start = max(0, hi - dst_lo)
        actual_dst_lo = dst_lo + src_start
        actual_dst_hi = min(limit_hi, dst_hi)
        src_end = src_start + (actual_dst_hi - actual_dst_lo)
        for w in active_words:
            mask[w, actual_dst_lo:actual_dst_hi] |= block_word_bits[w, src_start:src_end]

    return mask


def compute_prefix_grundy(
    n: int,
    moves: list[int],
    outer_block: int = 16384,
    inner_block: int = 256,
) -> np.ndarray:
    """
    Computes prefix XORs P[0..n] of the 1D turning-turtles Grundy values for
    contiguous flip lengths in `moves`, using two-level block-vectorized bitsets.
    """
    full64 = (1 << 64) - 1
    mask = np.zeros((8, n + 1), dtype=np.uint64)
    prefix = np.zeros(n + 1, dtype=np.int32)

    # Propagate P[0] = 0 to all initial move offsets
    for mv in moves:
        if mv <= n:
            mask[0, mv] |= np.uint64(1)

    tiny_moves = [mv for mv in moves if mv < inner_block]
    mid_moves = [mv for mv in moves if mv < outer_block]

    for olo in range(1, n + 1, outer_block):
        ohi = min(n + 1, olo + outer_block)
        for ilo in range(olo, ohi, inner_block):
            ihi = min(ohi, ilo + inner_block)
            blen = ihi - ilo

            # Unpack pre-propagated bitmasks for [ilo, ihi) into Python ints
            block_masks = [0] * blen
            for w in range(mask.shape[0]):
                row = mask[w, ilo:ihi]
                if row.any():
                    shift = 64 * w
                    for idx, val in enumerate(row.tolist()):
                        if val:
                            block_masks[idx] |= val << shift

            p_prev = int(prefix[ilo - 1])
            p_block = [0] * blen
            for i in range(blen):
                bm = block_masks[i]
                m = 0
                while ((bm >> ((p_prev ^ m) & ~63)) & full64) == full64:
                    m += 64
                while (bm >> (p_prev ^ m)) & 1:
                    m += 1
                px = p_prev ^ m
                p_block[i] = px
                p_prev = px
                bit = 1 << px
                for mv in tiny_moves:
                    j = i + mv
                    if j >= blen:
                        break
                    block_masks[j] |= bit

            prefix[ilo:ihi] = p_block
            if ihi < ohi:
                mask = _propagate_block(mask, prefix, ilo, ihi, ohi, mid_moves)

        if ohi <= n:
            mask = _propagate_block(mask, prefix, olo, ohi, n + 1, moves)

    return prefix


class Problem459:
    def __init__(self, n: int = 10**6):
        self.n = n
        self.exp_tbl, self.log_tbl = build_nim_field_tables()

    def nim_mul(self, a: int, b: int) -> int:
        if a == 0 or b == 0:
            return 0
        return self.exp_tbl[(self.log_tbl[a] + self.log_tbl[b]) % 65535]

    def nim_inv(self, a: int) -> int:
        return self.exp_tbl[(65535 - self.log_tbl[a]) % 65535]

    def winning_moves(self, n: int) -> int:
        squares = [i * i for i in range(1, math.isqrt(n) + 1)]
        triangles = []
        k = 1
        while k * (k + 1) // 2 <= n:
            triangles.append(k * (k + 1) // 2)
            k += 1

        pw = compute_prefix_grundy(n, squares)
        ph = compute_prefix_grundy(n, triangles)

        g_total = self.nim_mul(int(pw[n]), int(ph[n]))
        if g_total == 0:
            return 0

        max_dw = 1 << int(pw.max()).bit_length()
        max_dh = 1 << int(ph.max()).bit_length()
        field_size = max(max_dw, max_dh, g_total + 1)

        freq_w = np.zeros(field_size, dtype=np.int64)
        for s in squares:
            freq_w += np.bincount(pw[s:] ^ pw[:-s], minlength=field_size)

        freq_h = np.zeros(field_size, dtype=np.int64)
        for t in triangles:
            freq_h += np.bincount(ph[t:] ^ ph[:-t], minlength=field_size)

        total = 0
        for dw in range(1, field_size):
            cw = int(freq_w[dw])
            if cw:
                dh = self.nim_mul(g_total, self.nim_inv(dw))
                if dh < field_size:
                    total += cw * int(freq_h[dh])

        return total

    @timeit
    def solve(self) -> int:
        return self.winning_moves(self.n)


class Solution459(unittest.TestCase):
    def setUp(self):
        self.problem = Problem459()

    def test_samples(self):
        self.assertEqual(1, self.problem.winning_moves(1))
        self.assertEqual(0, self.problem.winning_moves(2))
        self.assertEqual(8, self.problem.winning_moves(5))
        self.assertEqual(31395, self.problem.winning_moves(100))

    def test_solution(self):
        self.assertEqual(3996390106631, self.problem.solve())


if __name__ == "__main__":
    unittest.main()
