#!/usr/bin/env python3
"""
darkenergy.py -- PROJECT gq, items [3] and [6]: independent check of the Rust
program "darkenergy", and the numbers of the dark matter and dark energy
analysis in ordinary units.

PART I (units k_max = 1).  The second version of the potential of the dark spinor,
    V2 = m_ds Psibar Psi - (G_P/2) Sum_iota [(Psibar tau_iota Psi)^2 + (Psibar i gammaCh tau_iota Psi)^2],
in the mean field with parallel order parameters of length upsilon at the angle alpha:
    V(upsilon, alpha) = upsilon^2/(2 G_P) - (1/(4 pi^2)) Sum_{+-} Int_0^1 k^3 ln((k^2 + M+-^2)/(k^2 + m_ds^2)) dk,
    M+-^2 = m_ds^2 + upsilon^2 +- 2 m_ds upsilon |cos alpha|.
Checked here with Gauss-Legendre quadrature (the Rust program uses Simpson's rule): the barrier
V(alpha = 0) - V(alpha = pi/2) minimized over upsilon, the decay constant f_A = upsilon_star sqrt(I2)
of the angle theta = 2 alpha, and the ratio m_A/(2 m_ds) of the mass of the axial mode,
m_A = sqrt(d^2V/dalpha^2)/(2 f_A), to its exact value 2 m_ds.
(CORRECTION, 5 December 2026: the first version of this program used f_A = 2 upsilon_star sqrt(I2),
twice the true value, and so found half the true mass of the mode and half the true cutoff.)

PART II.  The axial mode in the expanding universe (see the Rust program for the equations):
    h^2 = (Omega_mat exp(-3 l) + v)/(1 - y^2/6),  v = (v0/2)(1 + cos theta),
    dtheta/dl = y/F,  dy/dl = -(3 + dlnh/dl) y + (3 v0/(2F)) sin(theta)/h^2,
    dlnh/dl = -(1/2)(3 Omega_mat exp(-3 l)/h^2 + y^2).
For the displacement delta and the height v0 that the Rust program found for a present equation of
state w_0 = -0.82, this program integrates the same equations with a different method (the
trapezoidal rule, an implicit Adams-Moulton method, solved by Newton's method, with N and 2N steps
and extrapolation; the Rust program uses BDF2) and compares w_0 and h today.  No Runge-Kutta method.

PART III.  Numbers in ordinary units.  Constants (standard values, typed here; the cosmological
ones are those of the Planck 2018 analysis: H_0 = 67.4 km/s/Mpc, Omega_mat = 0.315, cold dark
matter Omega_c h^2 = 0.120): see the code.  Printed: the Hubble rate in eV; the critical and the
dark energy density; the cutoff k_max = F Mbar/(f_A/k_max), the mass of the mode m_A, the mass
parameter m_ds = m_A/2 and the height of the potential that belong to each F; the chance that a
random starting angle lies as close to the top as required; the gauge coupling for which
exp(-8 pi^2/g^2) equals m_ds/k_max (an order-of-magnitude estimate, see the code); the axial mode
as cold matter (the abundance of an oscillating field, and what it requires); the largest coupling
g_N of dark fermion number for which gravity still wins over the repulsion of two dark spinors;
the smallest mass of a dark spinor whose degenerate gas fits into a dwarf
galaxy; the temperature of a zeugon gas allowed by the bound on extra radiation; the Fermi
momentum of the dark matter today for several masses; the masses and radii of the largest dark balls.

USE:    python3 code/python/darkenergy.py       (standard library only)
        Run the Rust program "darkenergy" first: this program reads
        reports/darkenergy/quintessence_rust.tsv and results_rust.tsv.
OUTPUT: reports/darkenergy/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

G_P, OMEGA_MAT, Z_START = 30.0, 0.315, 99.0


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


XS, WS = gauss_legendre(200)


def int4(f):
    """(1/(8 pi^2)) Int_0^1 k^3 f(k) dk."""
    return sum(w * (0.5 * (1 + x)) ** 3 * f(0.5 * (1 + x)) for x, w in zip(XS, WS)) * 0.5 / (8.0 * math.pi ** 2)


def veff(u, alpha, m):
    b = 2.0 * m * u * abs(math.cos(alpha))
    mp, mm = m * m + u * u + b, max(m * m + u * u - b, 0.0)
    return u * u / (2.0 * G_P) - 2.0 * int4(lambda k: math.log((k * k + mp) / (k * k + m * m)) + math.log((k * k + mm) / (k * k + m * m)))


def golden_min(f, a, b):
    r = (math.sqrt(5.0) - 1.0) / 2.0
    c, d = b - r * (b - a), a + r * (b - a)
    fc, fd = f(c), f(d)
    for _ in range(90):
        if fc < fd:
            b, d, fd = d, c, fc
            c = b - r * (b - a)
            fc = f(c)
        else:
            a, c, fc = c, d, fd
            d = a + r * (b - a)
            fd = f(d)
    return 0.5 * (a + b)


def v_alpha(alpha, m):
    u = golden_min(lambda uu: veff(uu, alpha, m), 0.2, 0.7)
    return veff(u, alpha, m), u


def i2(m):
    return (math.log(1.0 + 1.0 / (m * m)) - 1.0 / (1.0 + m * m)) / (16.0 * math.pi ** 2)


# ---------------- Part II ----------------
def hubble2(f, v0, l, th, y):
    return (OMEGA_MAT * math.exp(-3.0 * l) + 0.5 * v0 * (1.0 + math.cos(th))) / (1.0 - y * y / 6.0)


def rhs(f, v0, l, th, y):
    h2 = hubble2(f, v0, l, th, y)
    dlnh = -0.5 * (3.0 * OMEGA_MAT * math.exp(-3.0 * l) / h2 + y * y)
    return y / f, -(3.0 + dlnh) * y + 1.5 * v0 / f * math.sin(th) / h2


def w_de(f, v0, l, th, y):
    h2 = hubble2(f, v0, l, th, y)
    kin, pot = h2 * y * y / 6.0, 0.5 * v0 * (1.0 + math.cos(th))
    return (kin - pot) / (kin + pot)


def evolve(f, v0, delta, n):
    """Trapezoidal rule with Newton's method from redshift Z_START to today; returns (theta, y) today."""
    l = -math.log(1.0 + Z_START)
    h = -l / n
    th, y = delta, v0 / (3.0 * f) * math.sin(delta) / (OMEGA_MAT * math.exp(-3.0 * l))
    fx, fy = rhs(f, v0, l, th, y)
    for _ in range(n):
        ln = l + h
        tn, yn = th + h * fx, y + h * fy
        for _ in range(60):
            gx, gy = rhs(f, v0, ln, tn, yn)
            r0, r1 = tn - th - 0.5 * h * (fx + gx), yn - y - 0.5 * h * (fy + gy)
            e0, e1 = 1e-7 * (abs(tn) + 1e-9), 1e-7 * (abs(yn) + 1e-9)
            ax, ay = rhs(f, v0, ln, tn + e0, yn)
            bx, by = rhs(f, v0, ln, tn, yn + e1)
            j00, j10 = 1.0 - 0.5 * h * (ax - gx) / e0, -0.5 * h * (ay - gy) / e0
            j01, j11 = -0.5 * h * (bx - gx) / e1, 1.0 - 0.5 * h * (by - gy) / e1
            det = j00 * j11 - j01 * j10
            d0, d1 = (r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det
            tn, yn = tn - d0, yn - d1
            if abs(d0) <= 1e-14 * (abs(tn) + 1e-14) and abs(d1) <= 1e-14 * (abs(yn) + 1e-14):
                break
        l, th, y = ln, tn, yn
        fx, fy = rhs(f, v0, l, th, y)
    return th, y


def today(f, v0, delta, n=3000):
    a, b = evolve(f, v0, delta, n), evolve(f, v0, delta, 2 * n)
    wa, wb = w_de(f, v0, 0.0, *a), w_de(f, v0, 0.0, *b)
    ha, hb = hubble2(f, v0, 0.0, *a), hubble2(f, v0, 0.0, *b)
    return (4.0 * wb - wa) / 3.0, (4.0 * hb - ha) / 3.0


def lane_emden_three_halves(n=40000):
    """First zero xi_1 of the Lane-Emden function of index 3/2 and xi_1^2 |theta'(xi_1)|.

    theta'' + (2/xi) theta' + theta^(3/2) = 0, theta(0) = 1, theta'(0) = 0, as a system for theta and
    phi = -xi^2 theta': theta' = -phi/xi^2, phi' = xi^2 theta^(3/2); start with the series at xi = 0.01;
    trapezoidal rule solved by iteration, with n and 2n steps and extrapolation.
    """
    def run(steps):
        x = 0.01
        h = (4.0 - x) / steps
        th, ph = 1.0 - x * x / 6.0 + x ** 4 / 80.0, x ** 3 / 3.0 - x ** 5 / 20.0
        while True:
            f0, g0 = -ph / (x * x), x * x * max(th, 0.0) ** 1.5
            tn, pn = th + h * f0, ph + h * g0
            for _ in range(50):
                f1, g1 = -pn / ((x + h) ** 2), (x + h) ** 2 * max(tn, 0.0) ** 1.5
                tn, pn = th + 0.5 * h * (f0 + f1), ph + 0.5 * h * (g0 + g1)
            if tn <= 0.0:
                frac = th / (th - tn)
                return x + frac * h, ph + frac * (pn - ph)
            x, th, ph = x + h, tn, pn
    a, b = run(n // 2), run(n)
    return (4.0 * b[0] - a[0]) / 3.0, (4.0 * b[1] - a[1]) / 3.0


def main():
    root = Path(__file__).resolve().parents[2] / "reports"
    rows, worst = [], 0.0

    def add(name, value):
        rows.append((name, value))

    def compare(name, value, reference, tol):
        nonlocal worst
        rel = abs(value / reference - 1.0)
        worst = max(worst, rel / tol)
        rows.append((name, value))
        rows.append((name + ": relative difference from the Rust program", rel))

    rust = {}
    for line in (root / "darkenergy" / "results_rust.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        k, v = line.split("\t")
        rust[k] = float(v)

    # ---- Part I ----
    v0min, u_star = v_alpha(0.5 * math.pi, 0.0)
    compare("I. m_ds = 0: upsilon_star", u_star, rust["I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)"], 1e-7)
    f_a = u_star * math.sqrt(i2(u_star))
    compare("I. decay constant f_A", f_a, rust["I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha"], 1e-7)
    m = 0.005
    vb, _ = v_alpha(0.5 * math.pi, m)
    vt, _ = v_alpha(0.0, m)
    compare("I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)", vt - vb, rust["I.3 m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2), exact"], 1e-5)
    def d2(e):
        return (v_alpha(0.5 * math.pi + e, m)[0] - 2.0 * vb + v_alpha(0.5 * math.pi - e, m)[0]) / (e * e)

    curv = (4.0 * d2(0.02) - d2(0.04)) / 3.0      # second differences with two steps, extrapolated
    compare("I. m_ds = 0.005: m_A/(2 m_ds)", math.sqrt(curv / (4.0 * f_a * f_a)) / (2.0 * m),
            rust["I.4 m_ds = 0.005: mass of the axial mode from the curvature, m_A / (2 m_ds)"], 1e-4)

    # ---- Part II ----
    table = [ln.split("\t") for ln in (root / "darkenergy" / "quintessence_rust.tsv").read_text(encoding="utf-8").splitlines()[1:]]
    cases = {}
    for r in table:
        if len(r) >= 9:
            cases[(float(r[0]), float(r[1]))] = dict(delta=float(r[2]), v0=float(r[3]), w0=float(r[4]), w0fit=float(r[5]), wafit=float(r[6]), ma=float(r[8]))
    fs = sorted({key[0] for key in cases})        # the values of F of the Rust table
    for f in fs:
        c = cases[(f, -0.82)]
        w0, h2 = today(f, c["v0"], c["delta"])
        compare(f"II. F = {f}: w_0 for the delta and v0 of the Rust program", w0, c["w0"], 2e-6)
        compare(f"II. F = {f}: h^2 today", h2, 1.0, 2e-6)

    # ---- Part III: ordinary units ----
    hbar_ev_s = 6.582119569e-16          # eV s
    mpc_km = 3.0856775814913673e19       # km in one megaparsec
    h0 = 67.4 / mpc_km * hbar_ev_s       # the Hubble rate today in eV
    m_pl = 1.220890e28                   # Planck mass G^(-1/2) in eV
    m_bar = m_pl / math.sqrt(8.0 * math.pi)   # reduced Planck mass 1/sqrt(kappa_E) in eV
    rho_crit = 3.0 * h0 ** 2 * m_bar ** 2     # critical density in eV^4
    add("III. Hubble rate H_0 in eV", h0)
    add("III. reduced Planck mass in eV", m_bar)
    add("III. critical density 3 H_0^2 Mbar^2 in eV^4", rho_crit)
    add("III. dark energy density (1 - Omega_mat) rho_crit: fourth root in meV", ((1.0 - OMEGA_MAT) * rho_crit) ** 0.25 * 1e3)
    for f in fs:
        c = cases[(f, -0.82)]
        k_max = f * m_bar / f_a                   # the cutoff in eV: f_A = F Mbar and f_A = 0.0344114 k_max
        m_ds = 0.5 * c["ma"] * h0                 # the mass of the mode is twice the mass parameter
        add(f"III. F = {f}: cutoff k_max / M_Pl  (k_max = F Mbar / {f_a:.6f})", k_max / m_pl)
        add(f"III. F = {f}: mass of the axial mode m_A in eV (w_0 = -0.82)", c["ma"] * h0)
        add(f"III. F = {f}: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)", m_ds)
        add(f"III. F = {f}: mass parameter m_ds in units of H_0", m_ds / h0)
        add(f"III. F = {f}: height of the potential V_A0, fourth root in meV", (c["v0"] * rho_crit) ** 0.25 * 1e3)
        # the starting angle must lie within delta of the top; a random angle between 0 and 2 pi does so with the chance delta/pi
        add(f"III. F = {f}: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)", c["delta"] / math.pi)
        add(f"III. F = {f}: ratio m_ds / k_max", m_ds / k_max)
        # An order-of-magnitude estimate, not a result of the project: if the mass parameter were produced by the
        # instantons of dark isospin, it would be of the order k_max exp(-8 pi^2/g^2) (prefactor ignored); the
        # coupling g for which this equals the m_ds found above:
        add(f"III. F = {f}: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)", math.sqrt(8.0 * math.pi ** 2 / math.log(k_max / m_ds)))
    # The axial mode as cold matter.  A field of mass m_A displaced by the angle theta_i from the bottom of its potential
    # starts to oscillate when the Hubble rate falls below its mass; in the radiation era the exact solution (check A9 of
    # check_axial.wls) gives today the density parameter
    #     Omega_A = (4 Gamma(5/4)^2/(3 pi)) Omega_rad^(3/4) (m_A/H_0)^(1/2) (f_A theta_i/Mbar)^2
    # (small angles; the number of radiation species is taken as today's, which is right for m_A below about 1e-17 eV).
    k_boltzmann = 8.617333e-5            # eV per kelvin
    t_cmb = 2.7255 * k_boltzmann         # temperature of the cosmic microwave background in eV
    omega_gamma = (math.pi ** 2 / 15.0) * t_cmb ** 4 / rho_crit
    omega_rad = omega_gamma * (1.0 + (7.0 / 8.0) * (4.0 / 11.0) ** (4.0 / 3.0) * 3.044)
    coeff_mis = 4.0 * math.gamma(1.25) ** 2 / (3.0 * math.pi) * omega_rad ** 0.75
    omega_cdm = 0.120 / 0.674 ** 2
    add("III. radiation today (photons and three kinds of massless neutrinos): Omega_rad", omega_rad)
    add("III. axial mode as cold matter: Omega_A / [(m_A/H_0)^(1/2) (f_A theta_i/Mbar)^2]", coeff_mis)
    add("III. cold dark matter today: Omega_cdm", omega_cdm)
    for label, m_a in (("2e-20 eV", 2.0e-20), ("3e-19 eV", 3.0e-19), ("1e-17 eV", 1.0e-17)):
        f_theta = math.sqrt(omega_cdm / (coeff_mis * math.sqrt(m_a / h0)))     # f_A theta_i / Mbar
        add(f"III. m_A = {label}: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter", f_theta)
        add(f"III. m_A = {label}: the same, f_A theta_i in GeV", f_theta * m_bar * 1e-9)
        add(f"III. m_A = {label}: cutoff k_max / M_Pl for theta_i = 1", f_theta * m_bar / f_a / m_pl)
        add(f"III. m_A = {label}: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)", 0.5 * m_a / (f_theta * m_bar / f_a))
    # The repulsion of two dark spinors by the gauge boson of dark fermion number, g_N^2/(4 pi r), against their
    # gravitational attraction, m_star^2/(M_Pl^2 r): gravity wins if g_N < sqrt(4 pi) m_star/M_Pl, m_star = 0.428345 k_max.
    for label, kmax_ev in (("1 keV", 1.0e3), ("1 GeV", 1.0e9), ("1.4e5 GeV", 1.4e14), ("4.5e8 GeV", 4.5e17), ("M_Pl", m_pl)):
        add(f"III. k_max = {label}: largest g_N for which gravity wins over the number repulsion", math.sqrt(4.0 * math.pi) * 0.428345 * kmax_ev / m_pl)
    # The degenerate gas of dark spinors in a dwarf galaxy.  A cold, non-relativistic Fermi gas of particles of mass m
    # with g = 4 modes has the pressure P = K rho^(5/3), K = (1/5)(6 pi^2/g)^(2/3)/m^(8/3); a ball of it held together
    # by its own (Newtonian) gravity obeys M R^3 = C/(G^3 m^8) with
    # C = 4 pi (5 Khat/(8 pi))^3 xi1^3 (xi1^2 |theta'(xi1)|), Khat = (1/5)(6 pi^2/g)^(2/3),
    # where xi1 and xi1^2 |theta'(xi1)| belong to the Lane-Emden function of index 3/2, computed here.
    xi1, mfac = lane_emden_three_halves()
    add("III. Lane-Emden function of index 3/2: first zero xi_1", xi1)
    add("III. Lane-Emden function of index 3/2: xi_1^2 |theta'(xi_1)|", mfac)
    khat = 0.2 * (6.0 * math.pi ** 2 / 4.0) ** (2.0 / 3.0)
    c_le = 4.0 * math.pi * (5.0 * khat / (8.0 * math.pi)) ** 3 * xi1 ** 3 * mfac
    add("III. constant C of M R^3 = C/(G^3 m^8) for four fermion modes", c_le)
    ev_kg = 1.78266192e-36               # kg per eV
    m_sun_ev = 1.98841e30 / ev_kg        # solar mass in eV
    hbar_c_ev_m = 1.973269804e-7         # eV m
    pc_m = 3.0856775814913673e16
    mass, radius = 1.0e7 * m_sun_ev, 300.0 * pc_m / hbar_c_ev_m    # 10^7 solar masses within 300 parsec, in eV and 1/eV
    m_min = (c_le * m_pl ** 6 / (mass * radius ** 3)) ** 0.125
    add("III. dwarf galaxy (10^7 solar masses within 300 pc): mass of the dark spinor for which the degenerate gas has this size, in eV", m_min)
    # the zeugon as radiation: Delta N_eff = (8/7)(11/4)^(4/3) xi^4 for a massless vector with temperature xi T_photon
    coeff = (8.0 / 7.0) * (11.0 / 4.0) ** (4.0 / 3.0)
    add("III. zeugon gas: Delta N_eff / xi^4", coeff)
    dn_max = 2.99 + 2 * 0.17 - 3.044
    add("III. largest Delta N_eff allowed at two standard deviations (N_eff = 2.99 +- 0.17, standard value 3.044)", dn_max)
    add("III. largest temperature ratio xi of the zeugon gas", (dn_max / coeff) ** 0.25)
    # the Fermi momentum of the dark matter today (four modes: n = 2 k_F^3/(3 pi^2)) for several masses
    h_small = 0.674
    rho_dm = 0.120 / h_small ** 2 * rho_crit
    add("III. cold dark matter density today: fourth root in meV", rho_dm ** 0.25 * 1e3)
    for label, mass_ev in (("0.3 keV", 300.0), ("1 keV", 1.0e3), ("1 GeV", 1.0e9), ("0.43 M_Pl", 0.428345 * m_pl)):
        k_f = (1.5 * math.pi ** 2 * rho_dm / mass_ev) ** (1.0 / 3.0)
        add(f"III. m_star = {label}: Fermi velocity k_F/m_star of the dark matter at its mean density today", k_f / mass_ev)
        add(f"III. m_star = {label}: w_E = k_F^2/(5 m_star^2) today", (k_f / mass_ev) ** 2 / 5.0)
    # the largest dark ball: M_max = 1.240691 M_Pl^3/k_max^2 (a result of the project: the largest mass of a ball of the
    # superfluid in hydrostatic equilibrium, computed by three agreeing programs)
    mmax = 1.240691
    rmax = 13.486398                     # its radius in units M_Pl/k_max^2 (same computation)
    for label, kmax_ev in (("1 GeV", 1.0e9), ("4.5e5 GeV", 4.5e14), ("4.5e8 GeV", 4.5e17), ("M_Pl", m_pl)):
        add(f"III. k_max = {label}: largest mass of a dark ball in solar masses", mmax * m_pl ** 3 / kmax_ev ** 2 / m_sun_ev)
        add(f"III. k_max = {label}: radius of that ball in metres", rmax * m_pl / kmax_ev ** 2 * hbar_c_ev_m)

    ok = worst <= 1.0
    with open(root / "darkenergy" / "results_python.tsv", "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:118s} {v:.8f}" if 1e-3 <= abs(v) < 1e6 else f"{k:118s} {v:.6e}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"agrees with the Rust values within the stated tolerances (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
