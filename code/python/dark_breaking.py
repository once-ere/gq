#!/usr/bin/env python3
"""
dark_breaking.py -- PROJECT gq, items [1]-[3]: the first symmetry breaking of
the dark spinor, computed independently of the Rust program dark_breaking.

MODEL.  V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gammaCh tau_iota Psi)^2.
With the order parameter upsilon (the vacuum value of the auxiliary isovector
field) and a Euclidean momentum cutoff k_max = 1 (the unit of mass),

    V(upsilon) = upsilon^2/(2 G_P) - (1/(2 pi^2)) Int_0^1 k^3 ln[1 + upsilon^2/(k^2+m_ds^2)] dk .

METHOD (different from the Rust program on purpose): the integral is done by
Gauss-Legendre quadrature with 64 nodes computed here by Newton iteration; the
minimum of V is found by golden-section search on V itself (the gap equation
is NOT used to find it); the gap equation
    1/G_P = (1/(2 pi^2)) [1 - M^2 ln(1 + 1/M^2)],  M^2 = m_ds^2 + upsilon^2,
is then evaluated at the minimum as a check, and the critical coupling
G_crit = 2 pi^2 / [1 - m_ds^2 ln(1 + 1/m_ds^2)] is found as the coupling at
which the curvature of V at upsilon = 0 changes sign.

USE:    python3 code/python/dark_breaking.py      (standard library only)
OUTPUT: reports/dark/first_breaking_python.tsv  (quantity, value)
NAMES:  m_ds, G_P, upsilon, m_star, G_crit as in the MASTER provenance of gq.
"""
import math
import sys
from pathlib import Path


def gauss_legendre(n: int) -> tuple[list[float], list[float]]:
    """Nodes and weights of the n-point Gauss-Legendre rule on [-1, 1]."""
    xs, ws = [], []
    for i in range(1, n + 1):
        x = math.cos(math.pi * (i - 0.25) / (n + 0.5))      # first guess
        dp = 1.0
        for _ in range(100):
            p0, p1 = 1.0, x
            for k in range(2, n + 1):                       # Legendre recurrence
                p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
            dp = n * (x * p1 - p0) / (x * x - 1.0)
            dx = p1 / dp
            x -= dx
            if abs(dx) < 1e-15:
                break
        xs.append(x)
        ws.append(2.0 / ((1.0 - x * x) * dp * dp))
    return xs, ws


XS, WS = gauss_legendre(64)


def integral(f, a: float, b: float) -> float:
    half, mid = 0.5 * (b - a), 0.5 * (a + b)
    return half * sum(w * f(mid + half * x) for x, w in zip(XS, WS))


def v_eff(u: float, m: float, g_p: float) -> float:
    loop = integral(lambda k: k ** 3 * math.log(1.0 + u * u / (k * k + m * m)), 0.0, 1.0)
    return u * u / (2.0 * g_p) - loop / (2.0 * math.pi ** 2)


def golden_min(f, a: float, b: float) -> float:
    r = (math.sqrt(5.0) - 1.0) / 2.0
    c, d = b - r * (b - a), a + r * (b - a)
    for _ in range(200):
        if f(c) < f(d):
            b, d = d, c
            c = b - r * (b - a)
        else:
            a, c = c, d
            d = a + r * (b - a)
    return 0.5 * (a + b)


def main() -> int:
    m_ds, g_p = 0.05, 30.0
    ups = golden_min(lambda u: v_eff(u, m_ds, g_p), 0.05, 1.0)
    m_star = math.hypot(m_ds, ups)
    gap_residual = 1.0 / g_p - (1.0 - m_star ** 2 * math.log(1.0 + 1.0 / m_star ** 2)) / (2.0 * math.pi ** 2)
    # critical coupling: V''(0) = 1/G - (1/pi^2) Int k^3/(k^2+m^2) dk changes sign at G_crit
    curv_int = integral(lambda k: k ** 3 / (k * k + m_ds * m_ds), 0.0, 1.0) / math.pi ** 2
    g_crit = 1.0 / curv_int
    g_crit_formula = 2.0 * math.pi ** 2 / (1.0 - m_ds ** 2 * math.log(1.0 + 1.0 / m_ds ** 2))
    depth = v_eff(ups, m_ds, g_p) - v_eff(0.0, m_ds, g_p)
    f = math.sqrt(m_star ** 2 / (4 * math.pi ** 2) * (math.log(1 + 1 / m_star ** 2) - 1 / (1 + m_star ** 2)))
    rows = [("m_ds", m_ds), ("G_crit(m_ds) from the curvature of V", g_crit), ("G_crit(m_ds) from the formula", g_crit_formula),
            ("G_P (broken benchmark)", g_p), ("upsilon_star (minimum of V)", ups), ("m_star", m_star),
            ("V(upsilon_star) - V(0)", depth), ("f(m_star)", f), ("m_Y / g_I", ups / m_star * f),
            ("check: residual of the gap equation at the minimum", gap_residual)]
    ok = abs(gap_residual) < 1e-7 and abs(g_crit - g_crit_formula) < 1e-9 and depth < 0
    out = Path(__file__).resolve().parents[2] / "reports" / "dark" / "first_breaking_python.tsv"
    with open(out, "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:55s} {v:.12f}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"all checks pass (1 = yes)\t{1 if ok else 0}\n")
    print("ALL CHECKS PASS:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
