#!/usr/bin/env python3
"""
gravity.py -- PROJECT gq, item [7](v): independent check of the Rust program
"gravity" (the superfluid of pairs of dark spinors in the flat FLRW universe and
in a static ball in hydrostatic equilibrium).

THE MATTER (units c = hbar = 1, k_max = 1; the same formulas as the Rust program).
    eps(k) = sqrt(k^2 + m_star^2), xi-+ = eps -+ mu, E-+ = sqrt(xi-+^2 + Delta^2),
    I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk,
    gap equation   1/G_pair = I[1/E- + 1/E+]                     -> Delta_0(mu)
    pressure       P = 4 I[theta(k_F - k)(mu - eps)] - V_HS(Delta_0),
                   V_HS = Delta^2/G_pair - 2 I[(E- - |xi-|) + (E+ - xi+)]
    density        n = 2 I[(1 - xi-/E-) - (1 - xi+/E+)]
    energy density rho = mu n - P;   w = P/rho
(A) FLRW: H^2 = (kappa/3) rho and n a^3 = constant, so a = (n_ref/n)^(1/3) and the
    time between two values of mu is  t = Int (dn/dmu)/(3 n) / sqrt(rho/3) dmu
    (unit 1/(sqrt(kappa) k_max^2)).
(B) the static ball: dm/dr = 4 pi r^2 rho, dmu/dr = -mu (m + 4 pi r^3 P)/(r (r - 2 m))
    (units r: 1/(sqrt(G) k_max^2), m: 1/(G^(3/2) k_max^2)); with mu as independent
    variable, mu(s) = m_star + (mu_c - m_star)(1 - s^2)^2, and x = r^2, y = m/r^3:
    dx/dmu = -2 (1 - 2xy)/(mu (y + 4 pi P)),
    dy/dmu = -(4 pi rho - 3y)(1 - 2xy)/(mu x (y + 4 pi P)),
    centre: x = 0, y = (4 pi/3) rho_c, dy/dmu = (4 pi/5) mu_c dn/dmu.

METHODS, CHOSEN TO DIFFER FROM THE RUST PROGRAM
    quadrature     Gauss-Legendre, 96 nodes on each side of the Fermi momentum, in
                   the variable tau with k = k_F -+ (Delta/v_F) sinh(tau), which
                   resolves the Fermi surface for any gap (Rust: Simpson's rule in
                   the same variable, 4000 intervals)
    table          uniform in u = sqrt(mu - m_star) with 240 intervals, cubic
                   Hermite interpolation; the derivative of P is exact,
                   dP/du = 2 u n (Rust: 600 intervals, four-point polynomial)
    time (A)       Gauss-Legendre in mu, with dn/dmu from differences of direct
                   evaluations (Rust: Simpson's rule on its table)
    ball (B)       the trapezoidal rule (the implicit second-order Adams-Moulton
                   method), each step solved by Newton's method, with N and 2N
                   steps and extrapolation (Rust: BDF2).  No Runge-Kutta method.
USE:    python3 code/python/gravity.py          (standard library only)
        Run the Rust program first: this program reads reports/gravity/results_rust.tsv
        and compares its own numbers with it.
OUTPUT: reports/gravity/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

M_STAR, G_PAIR, MU_MAX, MU_REF = 0.428345287865, 12.0, 0.9, 0.6
NT = 240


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
XT, WT = gauss_legendre(24)


def integral3(f, mu, d=0.0):
    """(1/(2 pi^2)) Int_0^1 k^2 f(k) dk, split at the Fermi momentum k_F.

    For a gap d > 0 the integrand varies within |k - k_F| ~ d/v_F (v_F = k_F/mu); the rule is then applied in the
    variable tau with k = k_F -+ width sinh(tau), width = d/v_F, in which the integrand is smooth for any d.
    The integrand f receives k and xi- = eps(k) - mu; xi- is computed without loss of digits near k_F from
    eps(k) - mu = (k - k_F)(k + k_F)/(eps(k) + mu), with k - k_F taken directly from the integration variable.
    """
    kf = math.sqrt(max(mu * mu - M_STAR ** 2, 0.0))
    width = d * mu / kf if d > 0.0 and kf > 0.0 else math.inf
    total = 0.0
    for length, sign in ((kf, -1.0), (1.0 - kf, 1.0)):
        if length <= 0.0:
            continue
        if math.isinf(width) or length / width < 1e-3:          # equal steps in k
            half = 0.5 * length
            for x, w in zip(XS, WS):
                dk = sign * half * (1 + x)
                k = kf + dk
                total += half * w * k * k * f(k, dk * (k + kf) / (eps(k) + mu) if kf > 0.0 else eps(k) - mu)
        else:
            half = 0.5 * math.asinh(length / width)
            for x, w in zip(XS, WS):
                tau = half * (1 + x)
                dk = sign * width * math.sinh(tau)
                k = kf + dk
                total += half * w * k * k * f(k, dk * (k + kf) / (eps(k) + mu)) * width * math.cosh(tau)
    return total / (2.0 * math.pi ** 2)


def eps(k):
    return math.hypot(k, M_STAR)


def gap(mu):
    """Root of the gap equation by bisection (0 if there is none above 1e-12)."""
    def rhs(d):
        return integral3(lambda k, xm: 1.0 / math.hypot(xm, d) + 1.0 / math.hypot(eps(k) + mu, d), mu, d)
    lo, hi = 1e-14, 2.0
    if rhs(lo) < 1.0 / G_PAIR:
        return 0.0
    for _ in range(100):
        mid = 0.5 * (lo + hi)
        if rhs(mid) > 1.0 / G_PAIR:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def micro(mu):
    """(gap, pressure, density) of the superfluid at the chemical potential mu."""
    if mu <= M_STAR:
        return 0.0, 0.0, 0.0
    d = gap(mu)
    kf = math.sqrt(mu * mu - M_STAR ** 2)
    p = 4.0 * integral3(lambda k, xm: -xm if xm < 0.0 else 0.0, mu)
    if d > 0.0:
        p -= d * d / G_PAIR - 2.0 * integral3(
            lambda k, xm: (math.hypot(xm, d) - abs(xm)) + (math.hypot(eps(k) + mu, d) - (eps(k) + mu)), mu, d)
        n = 2.0 * integral3(
            lambda k, xm: (1 - xm / math.hypot(xm, d)) - (1 - (eps(k) + mu) / math.hypot(eps(k) + mu, d)), mu, d)
    else:
        n = 2.0 * kf ** 3 / (3.0 * math.pi ** 2)
    return d, p, n


class Table:
    """The equation of state on a uniform grid of u = sqrt(mu - m_star), with cubic Hermite interpolation."""

    def __init__(self):
        self.du = math.sqrt(MU_MAX - M_STAR) / NT
        self.p, self.n = [], []
        for i in range(NT + 1):
            u = i * self.du
            _, p, n = micro(M_STAR + u * u)
            self.p.append(p)
            self.n.append(n)
        self.dp = [2.0 * i * self.du * self.n[i] for i in range(NT + 1)]            # dP/du = 2 u n, exact
        f, h = self.n, self.du
        self.dn = []                                                                # dn/du, five-point differences
        for i in range(NT + 1):
            j = min(max(i, 2), NT - 2)
            c = {0: (1, -8, 0, 8, -1), -1: (-3, -10, 18, -6, 1), -2: (-25, 48, -36, 16, -3),
                 1: (-1, 6, -18, 10, 3), 2: (3, -16, 36, -48, 25)}[i - j]
            self.dn.append(sum(ck * f[j - 2 + k] for k, ck in enumerate(c)) / (12.0 * h))

    def _hermite(self, v, dv, u):
        x = min(max(u / self.du, 0.0), float(NT))
        i = min(int(x), NT - 1)
        t = x - i
        h00, h10, h01, h11 = (1 + 2 * t) * (1 - t) ** 2, t * (1 - t) ** 2, t * t * (3 - 2 * t), t * t * (t - 1)
        val = h00 * v[i] + h10 * self.du * dv[i] + h01 * v[i + 1] + h11 * self.du * dv[i + 1]
        # derivative of the interpolant with respect to u
        d00, d10, d01, d11 = 6 * t * (t - 1), (1 - t) * (1 - 3 * t), 6 * t * (1 - t), t * (3 * t - 2)
        der = (d00 * v[i] + d01 * v[i + 1]) / self.du + d10 * dv[i] + d11 * dv[i + 1]
        return val, der

    def at(self, mu):
        """(P, n, dn/dmu) at mu."""
        u = math.sqrt(max(mu - M_STAR, 0.0))
        p, _ = self._hermite(self.p, self.dp, u)
        n, dndu = self._hermite(self.n, self.dn, u)
        return p, n, (dndu / (2.0 * u) if u > 1e-9 else 0.0)


def rhs(tab, mu_c, s, x, y):
    """Derivative of (x, y) = (r^2, m/r^3) with respect to s."""
    q = 1.0 - s * s
    mu = M_STAR + (mu_c - M_STAR) * q * q
    dmuds = -4.0 * (mu_c - M_STAR) * s * q
    if dmuds == 0.0:
        return 0.0, 0.0
    p, n, dndmu = tab.at(mu)
    rho = mu * n - p
    den = mu * (y + 4.0 * math.pi * p)
    dxdmu = -2.0 * (1.0 - 2.0 * x * y) / den
    dydmu = -(4.0 * math.pi * rho - 3.0 * y) * (1.0 - 2.0 * x * y) / (den * x) if x > 1e-14 else 0.8 * math.pi * mu * dndmu
    return dxdmu * dmuds, dydmu * dmuds


def ball(tab, mu_c, nsteps):
    """Radius and mass of the ball with central chemical potential mu_c: trapezoidal rule with Newton's method."""
    h = 1.0 / nsteps
    pc, nc, dndmu_c = tab.at(mu_c)
    x, y = 0.0, 4.0 * math.pi * (mu_c * nc - pc) / 3.0
    fx, fy = 0.0, 0.0                                   # derivative at s = 0
    for i in range(1, nsteps + 1):
        s = i * h
        if i == 1:                                      # first guess from the series at the centre
            dmu = (mu_c - M_STAR) * ((1.0 - s * s) ** 2 - 1.0)
            xn, yn = -2.0 / (mu_c * (y + 4.0 * math.pi * pc)) * dmu, y + 0.8 * math.pi * mu_c * dndmu_c * dmu
        else:
            xn, yn = x + h * fx, y + h * fy
        for _ in range(60):                             # Newton: z = z_old + (h/2)(F_old + F(z))
            gx, gy = rhs(tab, mu_c, s, xn, yn)
            r0, r1 = xn - x - 0.5 * h * (fx + gx), yn - y - 0.5 * h * (fy + gy)
            hx, hy = 1e-7 * (abs(xn) + 1e-6), 1e-7 * (abs(yn) + 1e-6)
            ax, ay = rhs(tab, mu_c, s, xn + hx, yn)
            bx, by = rhs(tab, mu_c, s, xn, yn + hy)
            j00, j10 = 1.0 - 0.5 * h * (ax - gx) / hx, -0.5 * h * (ay - gy) / hx
            j01, j11 = -0.5 * h * (bx - gx) / hy, 1.0 - 0.5 * h * (by - gy) / hy
            det = j00 * j11 - j01 * j10
            dx, dy = (r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det
            xn, yn = xn - dx, yn - dy
            if abs(dx) <= 1e-15 * (abs(xn) + 1e-12) and abs(dy) <= 1e-15 * (abs(yn) + 1e-12):
                break
        x, y = xn, yn
        fx, fy = rhs(tab, mu_c, s, x, y)
    r = math.sqrt(x)
    return r, y * r ** 3


def ball_extrapolated(tab, mu_c, n0=400):
    r1, m1 = ball(tab, mu_c, n0)
    r2, m2 = ball(tab, mu_c, 2 * n0)
    return (4.0 * r2 - r1) / 3.0, (4.0 * m2 - m1) / 3.0


def flrw_time(mu_a, mu_b):
    """Time from mu_a down to mu_b < mu_a, by Gauss-Legendre in mu with direct evaluations of the equation of state."""
    half, mid = 0.5 * (mu_a - mu_b), 0.5 * (mu_a + mu_b)
    h = 2e-4
    total = 0.0
    for x, w in zip(XT, WT):
        mu = mid + half * x
        _, p, n = micro(mu)
        dndmu = (micro(mu + h)[2] - micro(mu - h)[2]) / (2.0 * h)
        total += w * (dndmu / (3.0 * n)) / math.sqrt((mu * n - p) / 3.0)
    return half * total


def main():
    root = Path(__file__).resolve().parents[2] / "reports" / "gravity"
    rust = {}
    with open(root / "results_rust.tsv", encoding="utf-8") as fh:
        for line in fh.read().splitlines()[1:]:
            k, v = line.split("\t")
            rust[k] = float(v)
    rows, worst = [], 0.0

    def compare(name, value, rust_name, tol):
        nonlocal worst
        rel = abs(value / rust[rust_name] - 1.0)
        worst = max(worst, rel / tol)
        rows.append((name, value))
        rows.append((name + ": relative difference from the Rust program", rel))

    # (A) FLRW
    _, p_ref, n_ref = micro(MU_REF)
    for mu in (0.9, 0.8, 0.7, 0.5, 0.45, 0.435):
        _, p, n = micro(mu)
        compare(f"FLRW: scale factor a at mu_N = {mu}", (n_ref / n) ** (1.0 / 3.0), f"FLRW: scale factor a at mu_N = {mu}", 1e-7)
        compare(f"FLRW: w_E at mu_N = {mu}", p / (mu * n - p), f"FLRW: w_E at mu_N = {mu}", 1e-6)
    compare("FLRW: time from mu_N = 0.8 to 0.6", flrw_time(0.8, 0.6), "FLRW: time from mu_N = 0.8 to 0.6 (unit 1/(sqrt(kappa) k_max^2))", 1e-5)
    compare("FLRW: time from mu_N = 0.6 to 0.5", flrw_time(0.6, 0.5), "FLRW: time from mu_N = 0.6 to 0.5", 1e-5)
    compare("FLRW: time from mu_N = 0.5 to 0.45", flrw_time(0.5, 0.45), "FLRW: time from mu_N = 0.5 to 0.45", 1e-5)
    # (B) the static ball
    tab = Table()
    for mu_c in (0.5, 0.6, 0.7):
        r, m = ball_extrapolated(tab, mu_c)
        compare(f"ball, mu_c = {mu_c}: radius R", r, f"ball, paired, mu_c = {mu_c}: radius R (unit 1/(sqrt(G) k_max^2))", 1e-6)
        compare(f"ball, mu_c = {mu_c}: mass M", m, f"ball, paired, mu_c = {mu_c}: mass M (unit 1/(G^(3/2) k_max^2))", 1e-6)
    # the maximum mass: golden-section search for the largest M(mu_c) in [0.45, 0.9]
    lo, hi, gr = 0.45, 0.9, (math.sqrt(5.0) - 1.0) / 2.0
    c, d = hi - gr * (hi - lo), lo + gr * (hi - lo)
    fc, fd = ball_extrapolated(tab, c, 200)[1], ball_extrapolated(tab, d, 200)[1]
    for _ in range(40):
        if fc > fd:
            hi, d, fd = d, c, fc
            c = hi - gr * (hi - lo)
            fc = ball_extrapolated(tab, c, 200)[1]
        else:
            lo, c, fc = c, d, fd
            d = lo + gr * (hi - lo)
            fd = ball_extrapolated(tab, d, 200)[1]
    mu_top = 0.5 * (lo + hi)
    r_top, m_top = ball_extrapolated(tab, mu_top, 400)
    compare("maximum mass, paired: M_max", m_top, "maximum mass, paired: M_max", 1e-7)
    compare("maximum mass, paired: radius", r_top, "maximum mass, paired: radius", 1e-5)
    rows.append(("maximum mass, paired: central mu_c", mu_top))
    rows.append(("maximum mass, paired: central mu_c, difference from the Rust program", abs(mu_top - rust["maximum mass, paired: central mu_c"])))

    # the units of the tables in ordinary units, for the example k_max = 1 GeV (everything scales as 1/k_max^2).
    # Constants (standard values): hbar c = 1.973269804e-16 GeV m; hbar = 6.582119569e-25 GeV s; 1 GeV/c^2 =
    # 1.78266192e-27 kg; Planck mass M_Pl = G_Newton^(-1/2) = 1.220890e19 GeV; solar mass 1.98841e30 kg.
    hbar_c_m, hbar_s, gev_kg, m_pl, m_sun = 1.973269804e-16, 6.582119569e-25, 1.78266192e-27, 1.220890e19, 1.98841e30
    unit_mass = m_pl ** 3 * gev_kg / m_sun                    # M_Pl^3/k_max^2 in solar masses, k_max = 1 GeV
    unit_len = m_pl * hbar_c_m / 1000.0                       # M_Pl/k_max^2 in km
    unit_time = m_pl / math.sqrt(8.0 * math.pi) * hbar_s      # 1/(sqrt(kappa_E) k_max^2) in seconds
    rows.append(("units for k_max = 1 GeV: unit of mass M_Pl^3/k_max^2 in solar masses", unit_mass))
    rows.append(("units for k_max = 1 GeV: unit of length M_Pl/k_max^2 in km", unit_len))
    rows.append(("units for k_max = 1 GeV: unit of time 1/(sqrt(kappa_E) k_max^2) in seconds", unit_time))
    rows.append(("for k_max = 1 GeV: maximum mass of the superfluid ball in solar masses", m_top * unit_mass))
    rows.append(("for k_max = 1 GeV: its radius in km", r_top * unit_len))

    ok = worst <= 1.0
    with open(root / "results_python.tsv", "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:86s} {v:.10f}" if abs(v) >= 1e-3 else f"{k:86s} {v:.4e}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"agrees with the Rust values within the stated tolerances (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
