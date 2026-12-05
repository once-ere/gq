#!/usr/bin/env python3
"""
superfluid.py -- PROJECT gq, items [4],[5]: independent check of the Rust
program "superfluid" (the spin-zero superfluid of pairs of dark spinors).

MODEL (as in the Rust program; units k_max = 1).  Two members (+), (-) of mass
m_star, chemical potential mu_N, eps(k) = sqrt(k^2 + m_star^2),
xi_-+ = eps -+ mu_N, E_-+ = sqrt(xi_-+^2 + Delta^2), pairing coupling G_pair:
    gap equation   1/G_pair = I[1/E_- + 1/E_+],   I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk
    V_HS(Delta)  = Delta^2/G_pair - 2 I[(E_- - |xi_-|) + (E_+ - xi_+)]
    n_N          = 2 I[(1 - xi_-/E_-) - (1 - xi_+/E_+)]
    c_s^2        = n_N / (mu_N dn/dmu)
METHOD (different from the Rust program on purpose): Gauss-Legendre quadrature
(96 nodes on each side of the Fermi momentum); the gap is found by minimizing
V_HS with a golden-section search (the Rust program solves the gap equation by
bisection); the gap equation is then evaluated as a check.
USE:    python3 code/python/superfluid.py        (standard library only)
OUTPUT: reports/superfluid/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

M_STAR, MU, G = 0.428345287865, 0.6, 12.0


def gauss_legendre(n):
    """Nodes and weights of the n-point Gauss-Legendre rule on [-1, 1] (Newton iteration)."""
    xs, ws = [], []
    for i in range(1, n + 1):
        x = math.cos(math.pi * (i - 0.25) / (n + 0.5))
        dp = 1.0
        for _ in range(100):
            p0, p1 = 1.0, x
            for k in range(2, n + 1):
                p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
            dp = n * (x * p1 - p0) / (x * x - 1.0)
            dx = p1 / dp
            x -= dx
            if abs(dx) < 1e-15:
                break
        xs.append(x)
        ws.append(2.0 / ((1.0 - x * x) * dp * dp))
    return xs, ws


XS, WS = gauss_legendre(96)


def integral3(f, mu):
    """(1/(2 pi^2)) Int_0^1 k^2 f(k) dk, split at the Fermi momentum."""
    kf = math.sqrt(max(mu * mu - M_STAR ** 2, 0.0))
    total = 0.0
    for a, b in ((0.0, kf), (kf, 1.0)):
        if b > a:
            half, mid = 0.5 * (b - a), 0.5 * (a + b)
            total += half * sum(w * (mid + half * x) ** 2 * f(mid + half * x) for x, w in zip(XS, WS))
    return total / (2.0 * math.pi ** 2)


def eps(k):
    return math.hypot(k, M_STAR)


def v_hs(d, mu):
    return d * d / G - 2.0 * integral3(
        lambda k: (math.hypot(eps(k) - mu, d) - abs(eps(k) - mu)) + (math.hypot(eps(k) + mu, d) - (eps(k) + mu)), mu)


def gap_rhs(d, mu):
    return integral3(lambda k: 1.0 / math.hypot(eps(k) - mu, d) + 1.0 / math.hypot(eps(k) + mu, d), mu)


def density(d, mu):
    return 2.0 * integral3(
        lambda k: (1 - (eps(k) - mu) / math.hypot(eps(k) - mu, d)) - (1 - (eps(k) + mu) / math.hypot(eps(k) + mu, d)), mu)


def golden_min(f, a, b):
    r = (math.sqrt(5.0) - 1.0) / 2.0
    c, d = b - r * (b - a), a + r * (b - a)
    for _ in range(120):
        if f(c) < f(d):
            b, d = d, c
            c = b - r * (b - a)
        else:
            a, c = c, d
            d = a + r * (b - a)
    return 0.5 * (a + b)


def gap(mu):
    return golden_min(lambda d: v_hs(d, mu), 1e-3, 0.5)


def main():
    d0 = gap(MU)
    n = density(d0, MU)
    h = 1e-3
    dn = (density(gap(MU + h), MU + h) - density(gap(MU - h), MU - h)) / (2 * h)
    cs2 = n / (MU * dn)
    res = 1.0 / G - gap_rhs(d0, MU)
    rows = [("Delta_0 (minimum of V_HS)", d0), ("V_HS(Delta_0)", v_hs(d0, MU)), ("first excited state 2 Delta_0", 2 * d0),
            ("density n_N", n), ("dn/dmu", dn), ("c_s^2", cs2), ("c_s", math.sqrt(cs2)),
            ("check: residual of the gap equation at the minimum", res)]
    # comparison with the values printed by the Rust program
    ok = (abs(res) < 1e-6 and abs(d0 - 0.0943713398) < 1e-6 and abs(v_hs(d0, MU) + 1.153706e-4) < 1e-9
          and abs(cs2 - 0.16593682) < 1e-4)
    out = Path(__file__).resolve().parents[2] / "reports" / "superfluid" / "results_python.tsv"
    with open(out, "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:55s} {v:.10f}")
            fh.write(f"{k}\t{v:.10e}\n")
        fh.write(f"agrees with the Rust values (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
