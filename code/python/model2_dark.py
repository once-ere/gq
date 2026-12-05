#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
model2_dark.py -- PROJECT gq, second model, version 2 of the potential of the dark spinor.
An independent check of the Rust program model2_dark by other numerical methods, and the numbers of the
dark-matter and dark-energy analysis of this model in ordinary units, compared with published observations.

THE MODEL (every symbol used here is defined here).  The dark spinor Psi has eight anticommuting components: two
members (+) and (-), each a four-component Dirac field psi_+, psi_-.  Gauge group U(1)_V x U(1)_A with generators
T_V = 1_4 (x) tau_3/2 and T_A = gammaCh (x) tau_3/2 (gammaCh = diag(-1,-1,1,1), tau_3 = diag(1,-1) on the member
index) and couplings g_V, g_A.  Bilinears S_pm = psibar_pm psi_pm, P_pm = psibar_pm i gammaCh psi_pm.  Potential
    V2 = -G_1 [S_+^2 + P_+^2 + S_-^2 + P_-^2] - 2 G_x [S_+ S_- - P_+ P_-],   0 < G_x << G_1.
Units: the momentum cutoff k_max = 1.  The vacuum gives both members the mass m_star (gap equation
1 = 4 G_1 I(m), I(m) = (sqrt(1+m^2) - m^2 asinh(1/m))/(4 pi^2)); J(m) = (asinh(1/m) - 1/sqrt(1+m^2))/(2 pi^2),
f = m_star sqrt(J(m_star)).  The zeugon (gauge boson of U(1)_A) has the mass M_A = g_A f; the gauge boson of U(1)_V
is massless.  The light axial mode Phi (the sum of the chiral phases of the two members) has the Lagrangian
(1/2) F_Phi^2 (dPhi/dt)^2 - V_0 (1 - cos Phi) with F_Phi = f/2 and V_0 = G_x m_star^2/(2 G_1^2), hence the mass
m_5^2 = 2 G_x m_star^2/(G_1^2 f^2).

WHAT THIS PROGRAM DOES
 Q1  chi_5 (the coefficient of the kinetic term of a chiral phase: Lagrangian (1/2) chi_5 mu_5^2, mu_5 = half the
     rate of change of the phase) by NUMERICAL DIAGONALIZATION (Jacobi's method) of the 4 x 4 one-particle
     Hamiltonian h = alpha_1 k + beta m - mu_5 gammaCh (momentum along the FIRST axis, a real symmetric matrix),
     summing the two negative eigenvalues, Simpson's rule in k on [0, 1], second differences in mu_5 with the steps
     2e-3 and 4e-3 and Richardson's extrapolation; compared with 2 m^2 J(m) for m_star = 0.1, 0.2, 0.3, 0.5
     (relative 1e-7).  (The Rust program used the closed-form energies sqrt(m^2 + (k +- mu_5)^2).)
 Q2  V(Phi) for m_star = 0.3 and G_x/G_1 = 1e-3: the quadratic form (1/2) Y.K^-1.Y with the 4 x 4 matrix K of the
     potential inverted numerically (Gauss-Jordan), the Dirac sea Sea(m) = (2/pi^2) Int_0^1 k^2 (sqrt(k^2+m^2) - k) dk
     by Simpson's rule, the minimum over m by golden-section search (the Rust program: closed forms and bisection on
     the gap equation).  Tested: the energy depends only on Phi = phi_+ + phi_- (two splittings of the same Phi agree
     to 1e-13), and V(Phi) - V_0 (1 - cos Phi) - eps^2 sin^2(Phi)/(8 G_1^2 J(m_star)) (eps = G_x/G_1, the
     second-order term) is below 1e-4 of 2 V_0 at 13 angles.
 Q3  the axial mode in the expanding universe by the IMPLICIT TRAPEZOIDAL RULE (the Rust program: BDF2), for each
     of the 20 solutions of the Rust table (its delta and v0 read from reports/model2v2/dark_rust.tsv): h = 1 today and
     w today = its target within 1e-6, and the fitted w_0, w_a equal to the Rust values within 1e-6.  Both programs fit by the trapezoidal rule in a
     (the end point a = 0.4 interpolated) and extrapolate from n and 2n steps.  (The first runs found a difference of
     1.4e-5 and, after extrapolating the fits of this program only, of 3.7e-4: both programs then weighted each point
     with the step in a to the previous point, a rule of the first order that does not extrapolate as 1/n^2; both
     were corrected; the largest difference is printed.)  Equations (l =
     ln a, theta = Phi - pi, F = F_Phi/Mbar, y = F dtheta/dl, h = H/H_0, v = (v0/2)(1 + cos theta), Omega_mat = 0.315):
         h^2 = (Omega_mat e^{-3l} + v)/(1 - y^2/6),  dtheta/dl = y/F,
         dy/dl = -(3 + dlnh/dl) y + (3 v0/(2F)) sin(theta)/h^2,  dlnh/dl = -(1/2)(3 Omega_mat e^{-3l}/h^2 + y^2),
         w = (h^2 y^2/6 - v)/(h^2 y^2/6 + v); start at z = 99 with theta = delta, y = (v0/(3F)) sin(delta)/h^2.
     (The key of the Rust table carries F with six decimals.  For the row of the Planck cutoff this program uses its
     own value F = (f/2) sqrt(8 pi) = 0.1659296..., which the Rust program used; the first run of this program took
     the six-decimal key 0.165930, and the change of F by 2.4e-6 moved h^2 and w today by up to 7e-6 in exactly the
     four rows of that F, so that Q3 failed; the other sixteen rows agreed within 1.1e-7.)
 Q4  dark balls (a degenerate gas of dark spinors held together by its own gravity): the Tolman-Oppenheimer-Volkoff
     equations for a free Fermi gas with g modes, in the units M_Pl/m^2 (lengths) and M_Pl^3/m^2 (masses), m the
     mass of the fermion, M_Pl the Planck mass (G_Newton = 1/M_Pl^2):
         dh/dr = -(M + 4 pi r^3 P)/(r (r - 2 M)),   dM/dr = 4 pi r^2 eps,   h = ln(mu/m) (the enthalpy variable),
         eps = (g/(16 pi^2)) [x (2x^2+1) sqrt(1+x^2) - asinh x],  P = (g/(48 pi^2)) [x (2x^2-3) sqrt(1+x^2) + 3 asinh x],
         x = k_F/m = sqrt(e^{2h} - 1),
     solved by the implicit trapezoidal rule (two step sizes, Richardson; the step is a fixed fraction of the radius
     r_s at which the central expansion h = h_c - (2 pi/3)(eps_c + 3 P_c) r^2 reaches zero); the largest mass found by
     a scan of the central enthalpy (60 values, h_c from 0.01 to 3) and golden-section search between the neighbours
     of the best scanned value.  Tested: (a) M_max(g=2)/M_max(g=4) = sqrt(2) (an exact scaling of the equations)
     within 1e-5; (b) the dilute limit: M R^3 at h_c = 1e-4 equals the constant C_LE of the Lane-Emden polytrope of
     index 3/2 (from Q5) within 1e-3; (c) the refined maximum is not below any scanned mass.  The dark spinor has
     g = 4 modes (two members, two spin states).  (THE FIRST RUN, 5 December 2026, not committed, used the step
     1/sqrt(eps_c), far too coarse for dilute stars, whose radius is about (k_F/m)/sqrt(eps_c), and a golden-section
     search on h_c in [0.3, 2.5], which found a secondary maximum, 0.2388 M_Pl^3/m^2 for g = 2, while the mass at
     h_c = 0.5 was already 0.338; check (a) passed, because both faults scale with g in the same way.  Checks (b)
     and (c) were added to catch faults of this kind.)
 Q5  the Lane-Emden equation theta'' + (2/xi) theta' + theta^n = 0 (implicit trapezoidal rule): tested on n = 1,
     whose solution sin(xi)/xi has the first zero pi and theta'(pi) = -1/pi (1e-8); then n = 3/2 for the
     phase-space estimate of a gas of fermions in a small galaxy.
 Q6  numbers in ordinary units (no check; the inputs are the cited values below).
 Q8  the symmetry CX (charge conjugation C times the exchange X of the members), with complex 8 x 8 matrices in
     floating point (the Wolfram program checks the same exactly): with C = i gamma^2 gamma^0 (chiral basis,
     gamma^0 = [[0,1],[1,0]], gamma^j = [[0,sigma_j],[-sigma_j,0]]): C^T = -C, gamma^0 C^dagger gamma^0 = -C^-1,
     C gamma^mu^T C^-1 = -gamma^mu; a bilinear Psibar M Psi turns under C into Psibar C M^T C^-1 Psi and under X into
     Psibar (1 (x) tau_1) M (1 (x) tau_1) Psi.  Tested (largest deviation below 1e-14): the vector currents
     gamma^mu (x) tau_3/2 are even, the axial currents gamma^mu gammaCh (x) tau_3/2 odd; S_+ <-> S_-, P_+ <-> P_-;
     S_+ + S_- even; P_+ + P_- even; P_+ - P_- odd; the kinetic matrices gamma^mu (x) 1 odd (even after the
     integration by parts); V2 unchanged by S_+ <-> S_-, P_+ <-> P_- at 1000 random points.
 Q9  every one of the 20 histories of Q3 is of the thawing kind: w at redshift 3 is below -0.95, w today is above w
     at redshift 3, and the fitted w_0 > -1, w_a < 0 (criteria fixed before the first run).
 Q10 the algebra of the potential and of the phases in floating point (the Wolfram program checks it exactly):
     (a) the rotation R_A of U(1)_A (the planes (S+,P+) and (S-,P-) turned by +a and -a) commutes with the matrix K
     of the potential, the rotation R_5 of U(1)_5 (both turned by the same angle 2b) does not for G_x > 0 and does for
     G_x = 0 (eight angles); (b) at 1000 random points the term S+^2 + P+^2 + S-^2 + P-^2 is unchanged by R_5, the term
     S+ S- - P+ P- turns into cos(4b)(S+ S- - P+ P-) + sin(4b)(S+ P- + P+ S-) and is unchanged by R_A; (c) the quadratic
     form (f^2/4)[(dphi+ + g A)^2 + (dphi- - g A)^2] with phi+- = (Phi +- Phi')/2 has the coefficient g^2 f^2/2 of A^2,
     f^2/8 of dPhi^2 and of dPhi'^2, and zero coefficient of A dPhi (polarization of the quadratic form at unit
     vectors).  Largest deviation below 1e-12.
 Q7  along all 20 histories of Q3 (every point of the trajectories with 2n steps, from z = 99 to today) the
     equation of state w is never below -1 (within 1e-12): w = (K - V)/(K + V) with the kinetic energy
     K = h^2 y^2/6 >= 0 and the potential V >= 0, so w >= -1 must hold; the smallest w found is printed.

CITED VALUES (read from the abstracts on 5 December 2026; each is typed into this program once)
  Planck Collaboration, Astron. Astrophys. 641, A6 (2020), arXiv:1807.06209, abstract: H_0 = (67.4 +- 0.5) km/s/Mpc,
     Omega_m = 0.315 +- 0.007, Omega_c h^2 = 0.120 +- 0.001, N_eff = 2.99 +- 0.17 (combined with BAO).
  J. J. Bennett et al., JCAP 04 (2021) 073, arXiv:2012.02726, abstract: N_eff in the Standard Model 3.0440 +- 0.0002.
  D. J. Fixsen, Astrophys. J. 707, 916 (2009), arXiv:0911.1955, abstract: T_CMB = 2.72548 +- 0.00057 K.
  DES Collaboration, arXiv:2605.27221 (2026, submitted to PRL), abstract: w0 = -0.84 (+0.06/-0.07),
     wa = -0.53 (+0.33/-0.28) (DES with DESI DR2 BAO; 2.3 sigma from a cosmological constant); with the primary CMB
     w0 = -0.82 +- 0.05, wa = -0.63 (+0.21/-0.18) (3.0 sigma).
  J. Alvey et al., Mon. Not. R. Astron. Soc. 501, 1188 (2021), arXiv:2010.03572, abstract: fermionic dark matter
     m >= 0.18 keV (68% CL), 0.13 keV (95% CL), model independent.
  K. K. Rogers and H. V. Peiris, Phys. Rev. Lett. 126, 071302 (2021), arXiv:2007.12705, abstract: ultra-light axion
     dark matter m > 2e-20 eV (95%).
  N. Dalal and A. Kravtsov, arXiv:2203.05750 (2022), abstract: fuzzy dark matter m > 3e-19 eV (99% confidence).
  S. W. Randall et al., Astrophys. J. 679, 1173 (2008), arXiv:0704.0261, abstract: sigma/m < 1.25 cm^2/g (68%).
  D. Harvey et al., Science 347, 1462 (2015), arXiv:1503.07675, abstract: sigma/m < 0.47 cm^2/g (95% CL).
  Exact SI values (2019 redefinition): hbar = 1.054571817e-34 J s, e = 1.602176634e-19 C, c = 299792458 m/s,
     k_B = 8.617333262e-5 eV/K; CODATA 2018: G = 6.67430e-11 m^3 kg^-1 s^-2; IAU 2015 Resolution B3: nominal
     solar GM = 1.3271244e20 m^3 s^-2; IAU 2012 Resolution B2: au = 149597870700 m, so pc = 648000 au/pi.

RUN:  python3 code/python/model2_dark.py     (from the folder of the repository; standard library only; about 2 min)
OUTPUT: printed lines; reports/model2v2/dark_python.tsv (every number and the verdicts);
reports/model2v2/dark_ball_curve_python.tsv (the mass-radius curve of the dark balls, g = 4: h_c, k_F/m at the centre,
M in M_Pl^3/m^2, R in M_Pl/m^2).
PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence model) for Patrick Lee Nash, Ph.D.,
5 December 2026.
"""
import math
import os
import sys

OUT = []          # rows (quantity, value) for the table
ALL_OK = True


def put(name, value):
    """print a quantity and keep it for the table"""
    if isinstance(value, float):
        print(f"{name:<104s} {value: .10e}")
        OUT.append((name, f"{value:.12e}"))
    else:
        print(f"{name:<104s} {value}")
        OUT.append((name, str(value)))


def verdict(cid, ok, what):
    global ALL_OK
    ALL_OK = ALL_OK and ok
    v = "verified" if ok else "FAILS"
    print(f"check {cid} {v} -- {what}")
    OUT.append((f"check {cid}", f"{v} -- {what}"))


def i_closed(m):
    return (math.sqrt(1 + m * m) - m * m * math.asinh(1 / m)) / (4 * math.pi ** 2)


def j_closed(m):
    return (math.asinh(1 / m) - 1 / math.sqrt(1 + m * m)) / (2 * math.pi ** 2)


def simpson(fun, a, b, n):
    """Simpson's rule with n (even) intervals"""
    h = (b - a) / n
    s = fun(a) + fun(b)
    for i in range(1, n):
        s += fun(a + i * h) * (4 if i % 2 else 2)
    return s * h / 3


# ------------------------------------------------------------------ Q1
def jacobi_eigenvalues(a):
    """eigenvalues of a real symmetric matrix (list of lists) by the cyclic Jacobi method"""
    n = len(a)
    a = [row[:] for row in a]
    for _ in range(60):
        off = sum(a[i][j] ** 2 for i in range(n) for j in range(n) if i != j)
        if off < 1e-30:
            break
        for p in range(n - 1):
            for q in range(p + 1, n):
                if abs(a[p][q]) < 1e-300:
                    continue
                theta = (a[q][q] - a[p][p]) / (2 * a[p][q])
                t = (1 if theta >= 0 else -1) / (abs(theta) + math.sqrt(theta * theta + 1))
                c = 1 / math.sqrt(t * t + 1)
                s = t * c
                for k in range(n):
                    akp, akq = a[k][p], a[k][q]
                    a[k][p] = c * akp - s * akq
                    a[k][q] = s * akp + c * akq
                for k in range(n):
                    apk, aqk = a[p][k], a[q][k]
                    a[p][k] = c * apk - s * aqk
                    a[q][k] = s * apk + c * aqk
    return [a[i][i] for i in range(n)]


def hamiltonian(k, m, mu):
    """h = alpha_1 k + beta m - mu gammaCh in the chiral basis (alpha_1 = diag(-sigma_1, sigma_1), beta = [[0,1],[1,0]])"""
    return [[mu, -k, m, 0.0],
            [-k, mu, 0.0, m],
            [m, 0.0, -mu, k],
            [0.0, m, k, -mu]]


def omega5(m, mu, n=2000):
    """energy density of the filled Dirac sea of one member: (1/(2 pi^2)) Int_0^1 k^2 (sum of negative eigenvalues)"""
    def f(k):
        ev = jacobi_eigenvalues(hamiltonian(k, m, mu))
        return k * k * sum(e for e in ev if e < 0)
    return simpson(f, 0.0, 1.0, n) / (2 * math.pi ** 2)


def chi5(m):
    o0 = omega5(m, 0.0)
    d = lambda h: 2 * (o0 - omega5(m, h)) / (h * h)
    return (4 * d(2e-3) - d(4e-3)) / 3


# ------------------------------------------------------------------ Q8 (matrices with complex entries)
def mmul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(len(b))) for j in range(len(b[0]))] for i in range(len(a))]


def mtr(a):
    return [list(r) for r in zip(*a)]


def mdag(a):
    return [[x.conjugate() for x in r] for r in zip(*a)]


def kron(a, b):
    return [[a[i // len(b)][j // len(b[0])] * b[i % len(b)][j % len(b[0])] for j in range(len(a[0]) * len(b[0]))]
            for i in range(len(a) * len(b))]


def madd(a, b, sa=1, sb=1):
    return [[sa * x + sb * y for x, y in zip(ra, rb)] for ra, rb in zip(a, b)]


def mdev(a, b):
    return max(abs(x - y) for ra, rb in zip(a, b) for x, y in zip(ra, rb))


def minv(a):
    n = len(a)
    m = [list(row) + [complex(1 if i == j else 0) for j in range(n)] for i, row in enumerate(a)]
    for col in range(n):
        piv = max(range(col, n), key=lambda r: abs(m[r][col]))
        m[col], m[piv] = m[piv], m[col]
        p = m[col][col]
        m[col] = [x / p for x in m[col]]
        for r in range(n):
            if r != col:
                fac = m[r][col]
                m[r] = [x - fac * y for x, y in zip(m[r], m[col])]
    return [row[n:] for row in m]


def check_cx():
    """largest deviation of the CX properties listed in Q8"""
    import random
    z2 = [[0j, 0j], [0j, 0j]]
    i2 = [[1 + 0j, 0j], [0j, 1 + 0j]]
    sig = [[[0j, 1 + 0j], [1 + 0j, 0j]], [[0j, -1j], [1j, 0j]], [[1 + 0j, 0j], [0j, -1 + 0j]]]
    blk = lambda a, b, c, d: [ra + rb for ra, rb in zip(a, b)] + [rc + rd for rc, rd in zip(c, d)]
    neg = lambda a: [[-x for x in r] for r in a]
    g0 = blk(z2, i2, i2, z2)
    gs = [blk(z2, sg, neg(sg), z2) for sg in sig]
    gam = [g0] + gs
    gch = mmul(mmul(mmul(g0, gs[0]), gs[1]), gs[2])
    gch = [[1j * x for x in r] for r in gch]
    i4 = [[complex(1 if i == j else 0) for j in range(4)] for i in range(4)]
    cc = [[1j * x for x in r] for r in mmul(gs[1], g0)]
    ci = minv(cc)
    dev = 0.0
    dev = max(dev, mdev(mtr(cc), neg(cc)))
    dev = max(dev, mdev(mmul(mmul(g0, mdag(cc)), g0), neg(ci)))
    for g in gam:
        dev = max(dev, mdev(mmul(mmul(cc, mtr(g)), ci), neg(g)))
    t1 = [[0j, 1 + 0j], [1 + 0j, 0j]]
    t3h = [[0.5 + 0j, 0j], [0j, -0.5 + 0j]]
    cbig, cibig, xbig = kron(cc, i2), kron(ci, i2), kron(i4, t1)
    cx = lambda m8: mmul(mmul(xbig, mmul(mmul(cbig, mtr(m8)), cibig)), xbig)
    for g in gam:
        jv = kron(g, t3h)
        ja = kron(mmul(g, gch), t3h)
        dev = max(dev, mdev(cx(jv), jv), mdev(cx(ja), neg(ja)))
        kin = kron(g, i2)
        dev = max(dev, mdev(cx(kin), neg(kin)))
    pp = [[1 + 0j, 0j], [0j, 0j]]
    pm = [[0j, 0j], [0j, 1 + 0j]]
    sp, sm = kron(i4, pp), kron(i4, pm)
    igch = [[1j * x for x in r] for r in gch]
    pP, pM = kron(igch, pp), kron(igch, pm)
    dev = max(dev, mdev(cx(sp), sm), mdev(cx(sm), sp), mdev(cx(pP), pM), mdev(cx(pM), pP))
    dev = max(dev, mdev(cx(madd(sp, sm)), madd(sp, sm)), mdev(cx(madd(pP, pM)), madd(pP, pM)),
              mdev(cx(madd(pP, pM, 1, -1)), madd(pP, pM, -1, 1)))
    rnd = random.Random(20261205)
    g1, gx = 1.3, 0.01
    v2 = lambda a, b, c, d: -g1 * (a * a + b * b + c * c + d * d) - 2 * gx * (a * c - b * d)   # (S+, P+, S-, P-)
    for _ in range(1000):
        a, b, c, d = (rnd.uniform(-1, 1) for _ in range(4))
        dev = max(dev, abs(v2(a, b, c, d) - v2(c, d, a, b)))
    return dev


# ------------------------------------------------------------------ Q10
def check_algebra():
    """largest deviation of the properties (a), (b), (c) of Q10"""
    import random
    def rot2(a):
        return [[math.cos(a), math.sin(a)], [-math.sin(a), math.cos(a)]]
    def blockdiag(r1, r2):
        z = [[0.0, 0.0], [0.0, 0.0]]
        return [ra + rz for ra, rz in zip(r1, z)] + [rz + rb for rz, rb in zip(z, r2)]
    def mm(a, b):
        return [[sum(a[i][k] * b[k][j] for k in range(len(b))) for j in range(len(b[0]))] for i in range(len(a))]
    def kmat(g1, gx):
        return [[2 * g1, 0, 2 * gx, 0], [0, 2 * g1, 0, -2 * gx], [2 * gx, 0, 2 * g1, 0], [0, -2 * gx, 0, 2 * g1]]
    dev = 0.0
    for i in range(8):
        a = 0.37 * (i + 1)
        ra = blockdiag(rot2(a), rot2(-a))
        r5 = blockdiag(rot2(a), rot2(a))
        for gx, must_commute5 in ((0.013, False), (0.0, True)):
            k = kmat(1.3, gx)
            ca = max(abs(x - y) for r1, r2 in zip(mm(ra, k), mm(k, ra)) for x, y in zip(r1, r2))
            c5 = max(abs(x - y) for r1, r2 in zip(mm(r5, k), mm(k, r5)) for x, y in zip(r1, r2))
            dev = max(dev, ca)
            if must_commute5:
                dev = max(dev, c5)
            elif c5 < 1e-3:
                dev = max(dev, 1.0)          # R_5 must NOT commute when G_x > 0
    rnd = random.Random(5122026)
    for _ in range(1000):
        sp, pp, sm, pm = (rnd.uniform(-1, 1) for _ in range(4))
        b = rnd.uniform(0, math.pi)
        a = rnd.uniform(0, math.pi)
        c2, s2 = math.cos(2 * b), math.sin(2 * b)
        sp5, pp5 = c2 * sp + s2 * pp, -s2 * sp + c2 * pp          # U(1)_5: both planes by 2b
        sm5, pm5 = c2 * sm + s2 * pm, -s2 * sm + c2 * pm
        t1 = lambda u1, u2, u3, u4: u1 * u1 + u2 * u2 + u3 * u3 + u4 * u4
        tx = lambda u1, u2, u3, u4: u1 * u3 - u2 * u4                 # (S+, P+, S-, P-)
        dev = max(dev, abs(t1(sp5, pp5, sm5, pm5) - t1(sp, pp, sm, pm)))
        dev = max(dev, abs(tx(sp5, pp5, sm5, pm5) - (math.cos(4 * b) * tx(sp, pp, sm, pm) + math.sin(4 * b) * (sp * pm + pp * sm))))
        ca, sa = math.cos(a), math.sin(a)
        spa, ppa = ca * sp + sa * pp, -sa * sp + ca * pp               # U(1)_A: (S+,P+) by +a, (S-,P-) by -a
        sma, pma = ca * sm - sa * pm, sa * sm + ca * pm
        dev = max(dev, abs(tx(spa, ppa, sma, pma) - tx(sp, pp, sm, pm)))
    f, g = 0.0662, 0.77
    def lag(dphi, dphip, aa):
        dp, dm = (dphi + dphip) / 2, (dphi - dphip) / 2
        return (f * f / 4) * ((dp + g * aa) ** 2 + (dm - g * aa) ** 2)
    # polarization: coefficient of x_i x_j in a quadratic form q is (q(e_i + e_j) - q(e_i) - q(e_j))/2 for i != j
    q = lambda v: lag(*v)
    e = [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)]
    add = lambda u, v: tuple(x + y for x, y in zip(u, v))
    dev = max(dev, abs(q(e[2]) - g * g * f * f / 2), abs(q(e[0]) - f * f / 8), abs(q(e[1]) - f * f / 8),
              abs(q(add(e[0], e[2])) - q(e[0]) - q(e[2])))
    return dev


# ------------------------------------------------------------------ Q2
def gauss_jordan_inverse(a):
    n = len(a)
    m = [row[:] + [1.0 if i == j else 0.0 for j in range(n)] for i, row in enumerate(a)]
    for col in range(n):
        piv = max(range(col, n), key=lambda r: abs(m[r][col]))
        m[col], m[piv] = m[piv], m[col]
        p = m[col][col]
        m[col] = [x / p for x in m[col]]
        for r in range(n):
            if r != col:
                fac = m[r][col]
                m[r] = [x - fac * y for x, y in zip(m[r], m[col])]
    return [row[n:] for row in m]


def sea_numeric(m, n=2000):
    return (2 / math.pi ** 2) * simpson(lambda k: k * k * (math.sqrt(k * k + m * m) - k), 0.0, 1.0, n)


def energy_q2(m, phip, phim, kinv):
    y = [-m * math.cos(phip), -m * math.sin(phip), -m * math.cos(phim), -m * math.sin(phim)]
    quad = 0.5 * sum(y[i] * kinv[i][j] * y[j] for i in range(4) for j in range(4))
    return quad - sea_numeric(m)


def golden_min(fun, a, b, iters=120):
    r = (math.sqrt(5) - 1) / 2
    c, d = b - r * (b - a), a + r * (b - a)
    fc, fd = fun(c), fun(d)
    for _ in range(iters):
        if fc < fd:
            b, d, fd = d, c, fc
            c = b - r * (b - a)
            fc = fun(c)
        else:
            a, c, fc = c, d, fd
            d = a + r * (b - a)
            fd = fun(d)
    x = 0.5 * (a + b)
    return x, fun(x)


# ------------------------------------------------------------------ Q3
OMEGA_MAT = 0.315


def hub2(f, v0, l, th, y):
    return (OMEGA_MAT * math.exp(-3 * l) + 0.5 * v0 * (1 + math.cos(th))) / (1 - y * y / 6)


def rhs(f, v0, l, th, y):
    h2 = hub2(f, v0, l, th, y)
    dlnh = -0.5 * (3 * OMEGA_MAT * math.exp(-3 * l) / h2 + y * y)
    return y / f, -(3 + dlnh) * y + 1.5 * v0 / f * math.sin(th) / h2


def evolve_trap(f, v0, delta, n):
    """implicit trapezoidal rule from z = 99 to today with n steps; returns the list of (l, theta, y)"""
    l0 = -math.log(100.0)
    h = -l0 / n
    th, y = delta, v0 / (3 * f) * math.sin(delta) / (OMEGA_MAT * math.exp(-3 * l0))
    out = [(l0, th, y)]
    fx, fy = rhs(f, v0, l0, th, y)
    for i in range(1, n + 1):
        l1 = l0 + i * h
        bx, by = th + 0.5 * h * fx, y + 0.5 * h * fy
        x1, y1 = th + h * fx, y + h * fy            # explicit guess
        for _ in range(50):
            gx, gy = rhs(f, v0, l1, x1, y1)
            r0, r1 = x1 - bx - 0.5 * h * gx, y1 - by - 0.5 * h * gy
            ex, ey = 1e-7 * (abs(x1) + 1e-9), 1e-7 * (abs(y1) + 1e-9)
            ax_, ay_ = rhs(f, v0, l1, x1 + ex, y1)
            bx_, by_ = rhs(f, v0, l1, x1, y1 + ey)
            j00 = 1 - 0.5 * h * (ax_ - gx) / ex
            j10 = -0.5 * h * (ay_ - gy) / ex
            j01 = -0.5 * h * (bx_ - gx) / ey
            j11 = 1 - 0.5 * h * (by_ - gy) / ey
            det = j00 * j11 - j01 * j10
            dx, dy = (r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det
            x1, y1 = x1 - dx, y1 - dy
            if abs(dx) <= 1e-14 * (abs(x1) + 1e-14) and abs(dy) <= 1e-14 * (abs(y1) + 1e-14):
                break
        th, y = x1, y1
        fx, fy = rhs(f, v0, l1, th, y)
        out.append((l1, th, y))
    return out


def w_of(f, v0, l, th, y):
    h2 = hub2(f, v0, l, th, y)
    kin, pot = h2 * y * y / 6, 0.5 * v0 * (1 + math.cos(th))
    return (kin - pot) / (kin + pot)


def fit_w(f, v0, tr):
    """least squares w = c0 + c1 (1 - a) on 0.4 <= a <= 1: trapezoidal rule in a (end point a = 0.4 interpolated),
    the moments Int da = 0.6, Int (1-a) da = 0.18, Int (1-a)^2 da = 0.072 exact"""
    pts = [(math.exp(l), w_of(f, v0, l, th, y)) for (l, th, y) in tr]
    sw = sxw = 0.0
    for k in range(1, len(pts)):
        a0, w0 = pts[k - 1]
        a1, w1 = pts[k]
        if a1 <= 0.4:
            continue
        if a0 < 0.4:
            a0, w0 = 0.4, w0 + (0.4 - a0) / (a1 - a0) * (w1 - w0)
        da = a1 - a0
        sw += 0.5 * da * (w0 + w1)
        sxw += 0.5 * da * ((1 - a0) * w0 + (1 - a1) * w1)
    s1, sx, sxx = 0.6, 0.18, 0.072
    det = s1 * sxx - sx * sx
    c1 = (s1 * sxw - sx * sw) / det
    return (sw - c1 * sx) / s1, c1


# ------------------------------------------------------------------ Q4
def eos(hh, g):
    """(eps, P) of a free Fermi gas with g modes at the enthalpy hh = ln(mu/m); units m = 1"""
    if hh <= 0:
        return 0.0, 0.0
    x = math.sqrt(math.expm1(2 * hh))
    if x < 1e-3:
        eps = g / (6 * math.pi ** 2) * x ** 3 * (1 + 0.3 * x * x)
        p = g / (30 * math.pi ** 2) * x ** 5 * (1 - 5 / 14 * x * x)
        return eps, p
    s = math.sqrt(1 + x * x)
    eps = g / (16 * math.pi ** 2) * (x * (2 * x * x + 1) * s - math.asinh(x))
    p = g / (48 * math.pi ** 2) * (x * (2 * x * x - 3) * s + 3 * math.asinh(x))
    return eps, p


def tov_rhs(r, hh, mm, g):
    eps, p = eos(hh, g)
    return -(mm + 4 * math.pi * r ** 3 * p) / (r * (r - 2 * mm)), 4 * math.pi * r * r * eps


def tov_star(hc, g, nper):
    """mass and radius (units M_Pl^3/m^2, M_Pl/m^2) of the star with central enthalpy hc; implicit trapezoidal rule"""
    epsc, pc = eos(hc, g)
    scale = math.sqrt(hc / ((2 * math.pi / 3) * (epsc + 3 * pc)))   # r_s: the central expansion of h reaches 0 there
    dr = scale / nper
    r = 1e-3 * dr
    hh = hc - (2 * math.pi / 3) * (epsc + 3 * pc) * r * r
    mm = (4 * math.pi / 3) * epsc * r ** 3
    fh, fm = tov_rhs(r, hh, mm, g)
    for _ in range(200 * nper):
        r1 = r + dr
        bh, bm = hh + 0.5 * dr * fh, mm + 0.5 * dr * fm
        h1, m1 = hh + dr * fh, mm + dr * fm
        for _ in range(50):
            gh, gm = tov_rhs(r1, h1, m1, g)
            q0, q1 = h1 - bh - 0.5 * dr * gh, m1 - bm - 0.5 * dr * gm
            eh, em = 1e-7 * (abs(h1) + 1e-12), 1e-7 * (abs(m1) + 1e-12)
            ah, am = tov_rhs(r1, h1 + eh, m1, g)
            bh_, bm_ = tov_rhs(r1, h1, m1 + em, g)
            j00 = 1 - 0.5 * dr * (ah - gh) / eh
            j10 = -0.5 * dr * (am - gm) / eh
            j01 = -0.5 * dr * (bh_ - gh) / em
            j11 = 1 - 0.5 * dr * (bm_ - gm) / em
            det = j00 * j11 - j01 * j10
            dh, dm_ = (q0 * j11 - q1 * j01) / det, (j00 * q1 - j10 * q0) / det
            h1, m1 = h1 - dh, m1 - dm_
            if abs(dh) <= 1e-13 * (abs(h1) + 1e-13) and abs(dm_) <= 1e-13 * (abs(m1) + 1e-13):
                break
        if h1 <= 0:
            t = hh / (hh - h1)                          # linear interpolation to the surface h = 0
            return mm + t * (m1 - mm), r + t * dr
        r, hh, mm = r1, h1, m1
        fh, fm = tov_rhs(r, hh, mm, g)
    raise RuntimeError("no surface found")


def tov_star_extrap(hc, g, nper=400):
    a = tov_star(hc, g, nper)
    b = tov_star(hc, g, 2 * nper)
    return (4 * b[0] - a[0]) / 3, (4 * b[1] - a[1]) / 3


def tov_max(g):
    """scan h_c, then golden-section search between the neighbours of the best scanned value; returns
    (h_c, M_max, R, largest scanned mass)"""
    grid = [0.01 * (300.0 ** (i / 59)) for i in range(60)]          # 0.01 ... 3, geometric
    stars = [tov_star_extrap(hc, g) for hc in grid]
    masses = [st[0] for st in stars]
    ib = max(range(60), key=lambda i: masses[i])
    lo, hi = grid[max(ib - 1, 0)], grid[min(ib + 1, 59)]
    best = golden_min(lambda hc: -tov_star_extrap(hc, g)[0], lo, hi, iters=40)
    hc = best[0]
    mass, radius = tov_star_extrap(hc, g)
    tov_max.curve = [(hcg, math.sqrt(math.expm1(2 * hcg)), st[0], st[1]) for hcg, st in zip(grid, stars)]
    return hc, mass, radius, max(masses)


# ------------------------------------------------------------------ Q5
def lane_emden(nidx, nstep=20000, xi_end=12.0):
    """first zero xi_1 and theta'(xi_1) by the implicit trapezoidal rule (series start at xi = 1e-4)"""
    def frhs(xi, th, ps):
        return ps, -max(th, 0.0) ** nidx - 2 * ps / xi
    h = xi_end / nstep
    xi = 1e-4
    th = 1 - xi * xi / 6 + nidx * xi ** 4 / 120
    ps = -xi / 3 + nidx * xi ** 3 / 30
    fa, fb = frhs(xi, th, ps)
    while xi < xi_end:
        x1 = xi + h
        ba, bb = th + 0.5 * h * fa, ps + 0.5 * h * fb
        t1, p1 = th + h * fa, ps + h * fb
        for _ in range(50):
            ga, gb = frhs(x1, t1, p1)
            q0, q1 = t1 - ba - 0.5 * h * ga, p1 - bb - 0.5 * h * gb
            # Jacobian: d(ga)/dt = 0, d(ga)/dp = 1; d(gb)/dt = -n th^(n-1), d(gb)/dp = -2/xi
            dgbt = -nidx * max(t1, 1e-300) ** (nidx - 1) if t1 > 0 else 0.0
            j00, j01 = 1.0, -0.5 * h
            j10, j11 = -0.5 * h * dgbt, 1 + h / x1
            det = j00 * j11 - j01 * j10
            dt, dp = (q0 * j11 - q1 * j01) / det, (j00 * q1 - j10 * q0) / det
            t1, p1 = t1 - dt, p1 - dp
            if abs(dt) < 1e-15 and abs(dp) < 1e-15:
                break
        if t1 <= 0:
            s = th / (th - t1)
            return xi + s * h, ps + s * (p1 - ps)
        xi, th, ps = x1, t1, p1
        fa, fb = frhs(xi, th, ps)
    raise RuntimeError("no zero")


def lane_emden_extrap(nidx):
    a = lane_emden(nidx, 20000)
    b = lane_emden(nidx, 40000)
    return (4 * b[0] - a[0]) / 3, (4 * b[1] - a[1]) / 3


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.normpath(os.path.join(here, "..", ".."))
    rep = os.path.join(root, "reports", "model2v2")

    # ---------------- Q1
    dev1 = 0.0
    for ms in (0.1, 0.2, 0.3, 0.5):
        c = chi5(ms)
        form = 2 * ms * ms * j_closed(ms)
        dev1 = max(dev1, abs(c / form - 1))
        put(f"Q1 m_star = {ms}: chi_5 by Jacobi diagonalization (momentum along axis 1)", c)
        put(f"Q1 m_star = {ms}: 2 m^2 J(m)", form)
    verdict("Q1", dev1 < 1e-7, f"chi_5 from the numerically diagonalized Hamiltonian against 2 m^2 J(m): largest relative deviation {dev1:.3e}")

    # ---------------- Q8
    dev8 = check_cx()
    put("Q8 largest deviation of the CX properties (complex 8 x 8 matrices, floating point)", dev8)
    verdict("Q8", dev8 < 1e-14, f"CX: C^T = -C, g0 C^dagger g0 = -C^-1, C gamma^T C^-1 = -gamma; vector currents even, axial currents odd; S+ <-> S-, P+ <-> P-; S+ + S- even; P+ + P- even; P+ - P- odd; kinetic matrices odd; V2 invariant at 1000 random points: largest deviation {dev8:.1e}")

    # ---------------- Q10
    dev10 = check_algebra()
    put("Q10 largest deviation of the algebra of the potential and of the phases", dev10)
    verdict("Q10", dev10 < 1e-12, f"R_A commutes with K, R_5 only for G_x = 0; G_1 term invariant under U(1)_5, G_x term turns by 4b, invariant under U(1)_A; phases: A^2 coefficient g^2 f^2/2, dPhi^2 and dPhi'^2 coefficients f^2/8, A dPhi coefficient 0: largest deviation {dev10:.1e}")

    # ---------------- Q2
    ms = 0.3
    g1 = 1 / (4 * i_closed(ms))
    eps_ = 1e-3
    gx = eps_ * g1
    kmat = [[2 * g1, 0, 2 * gx, 0], [0, 2 * g1, 0, -2 * gx], [2 * gx, 0, 2 * g1, 0], [0, -2 * gx, 0, 2 * g1]]
    kinv = gauss_jordan_inverse([[float(x) for x in row] for row in kmat])
    v0 = gx * ms * ms / (2 * g1 * g1)
    jj = j_closed(ms)
    # the dependence on Phi only: two splittings of the same Phi at fixed m
    split = max(abs(energy_q2(0.29, ph / 2, ph / 2, kinv) - energy_q2(0.29, ph, 0.0, kinv)) for ph in (0.4, 1.3, 2.9))
    put("Q2 largest difference of E at fixed m for (phi_+, phi_-) = (Phi/2, Phi/2) and (Phi, 0)", split)
    e0 = golden_min(lambda m: energy_q2(m, 0.0, 0.0, kinv), 0.05, 0.6)[1]
    dev2 = 0.0
    dev_first = 0.0
    for i in range(13):
        ph = i * math.pi / 12
        e = golden_min(lambda m: energy_q2(m, ph / 2, ph / 2, kinv), 0.05, 0.6)[1]
        v = e - e0
        second = eps_ ** 2 * math.sin(ph) ** 2 / (8 * g1 * g1 * jj)
        dev2 = max(dev2, abs(v - v0 * (1 - math.cos(ph)) - second) / (2 * v0))
        if i == 6:
            dev_first = (v - v0 * (1 - math.cos(ph))) / second
    put("Q2 m_star = 0.3, G_x/G_1 = 1e-3: largest |V - V_0 (1 - cos Phi) - second-order term| / (2 V_0)", dev2)
    put("Q2 at Phi = pi/2: (V - V_0 (1 - cos Phi)) / second-order term", dev_first)
    verdict("Q2", split < 1e-13 and dev2 < 1e-4 and abs(dev_first - 1) < 0.02,
            f"V(Phi) by numerical inversion of K, Simpson's rule and golden-section search: depends on Phi only ({split:.1e}); equals V_0 (1 - cos Phi) plus the second-order term within {dev2:.2e} of 2 V_0; first-order deviation / second-order term at pi/2 = {dev_first:.5f}")

    # ---------------- Q3
    rows = {}
    f_pl_q3 = 0.5 * 0.3 * math.sqrt(j_closed(0.3)) * math.sqrt(8 * math.pi)   # F of the Planck cutoff, m_star = 0.3
    with open(os.path.join(rep, "dark_rust.tsv")) as fh:
        for line in fh:
            if not line.startswith("B F = ") or ", w today " not in line:
                continue
            key, val = line.rstrip("\n").split("\t")
            head, what = key.split(": ", 1)
            fpart, wpart = head[len("B F = "):].split(", w today ")
            fkey = float(fpart)
            if abs(fkey - f_pl_q3) < 1e-6:
                fkey = f_pl_q3
            rows.setdefault((fkey, float(wpart)), {})[what] = float(val)
    dev3 = 0.0
    dev3fit = 0.0
    wmin = 1.0
    thaw_ok = True
    thaw_worst = -2.0
    fits_ok = True
    for (fval, target), d in sorted(rows.items()):
        delta, v0r = d["delta"], d["v0"]
        n = 16000 if fval < 0.1 else 4000
        ta = evolve_trap(fval, v0r, delta, n)
        tb = evolve_trap(fval, v0r, delta, 2 * n)
        wa_, wb_ = w_of(fval, v0r, *ta[-1]), w_of(fval, v0r, *tb[-1])
        ha_, hb_ = hub2(fval, v0r, *ta[-1]), hub2(fval, v0r, *tb[-1])
        w_today = (4 * wb_ - wa_) / 3
        h2_today = (4 * hb_ - ha_) / 3
        wmin = min(wmin, min(w_of(fval, v0r, l, th, y) for (l, th, y) in tb))
        l3 = -math.log(4.0)                      # redshift 3
        k3 = max(i for i in range(len(tb)) if tb[i][0] <= l3)
        (la, tha, ya), (lb, thb, yb) = tb[k3], tb[k3 + 1]
        wa3, wb3 = w_of(fval, v0r, la, tha, ya), w_of(fval, v0r, lb, thb, yb)
        w_z3 = wa3 + (wb3 - wa3) * (l3 - la) / (lb - la)
        thaw_ok = thaw_ok and w_z3 < -0.95 and w_today > w_z3
        thaw_worst = max(thaw_worst, w_z3)
        a0, a1 = fit_w(fval, v0r, ta)
        b0, b1 = fit_w(fval, v0r, tb)
        c0, c1 = (4 * b0 - a0) / 3, (4 * b1 - a1) / 3
        fits_ok = fits_ok and c0 > -1 and c1 < 0
        dev3 = max(dev3, abs(h2_today - 1), abs(w_today - target))
        dev3fit = max(dev3fit, abs(c0 - d["w0_fit"]), abs(c1 - d["wa_fit"]))
        put(f"Q3 F = {fval:.6f}, w today {target}: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this", f"{h2_today:.10f}  {w_today:.10f}  {c0:.7f}  {c1:.7f}  {d['w0_fit'] - c0:+.2e}  {d['wa_fit'] - c1:+.2e}")
    verdict("Q3", dev3 < 1e-6 and dev3fit < 1e-6,
            f"the 20 solutions of the Rust program integrated again with the implicit trapezoidal rule: h^2 and w today within {dev3:.2e}; fitted w0, wa within {dev3fit:.2e}")

    # ---------------- Q4
    put("Q9 largest w at redshift 3 over the 20 histories", thaw_worst)
    verdict("Q9", thaw_ok and fits_ok, f"all 20 histories thaw: w at redshift 3 below -0.95 (largest {thaw_worst:.6f}) and below w today; all fits have w0 > -1 and wa < 0: {fits_ok}")
    put("Q7 smallest w over all points of the 20 histories", wmin)
    verdict("Q7", wmin >= -1 - 1e-12, f"w >= -1 at every point of the 20 histories: smallest w = {wmin:.15f}")

    # ---------------- Q5 (first, because Q4 uses its constant)
    xi1, dth1 = lane_emden_extrap(1.0)
    ok5 = abs(xi1 - math.pi) < 1e-8 and abs(dth1 + 1 / math.pi) < 1e-8
    put("Q5 n = 1: first zero (exact pi)", xi1)
    put("Q5 n = 1: theta' there (exact -1/pi)", dth1)
    xi32, dth32 = lane_emden_extrap(1.5)
    put("Q5 n = 3/2: first zero xi_1", xi32)
    put("Q5 n = 3/2: theta'(xi_1)", dth32)
    verdict("Q5", ok5, f"Lane-Emden integrator on n = 1: zero {xi1:.12f} (pi = {math.pi:.12f}), slope {dth1:.12f} (-1/pi = {-1/math.pi:.12f})")
    # the polytrope constant for g = 4: M R^3 = C_LE/(G^3 m^8), P = kappa rho^(5/3)/m^(8/3), kappa = (1/5)(6 pi^2/g)^(2/3)
    kappa = 0.2 * (6 * math.pi ** 2 / 4) ** (2 / 3)
    c_le = (2.5 ** 3) * kappa ** 3 * xi32 ** 5 * abs(dth32) / (16 * math.pi ** 2)

    # ---------------- Q4
    hc4, m4, r4, scan4 = tov_max(4)
    with open(os.path.join(rep, "dark_ball_curve_python.tsv"), "w") as fh:
        fh.write("h_c\tk_F/m at the centre\tM (M_Pl^3/m^2)\tR (M_Pl/m^2)\n")
        for row in tov_max.curve:
            fh.write("\t".join(f"{v:.10e}" for v in row) + "\n")
    hc2, m2, r2, scan2 = tov_max(2)
    x4 = math.sqrt(math.expm1(2 * hc4))
    put("Q4 g = 4: central k_F/m at the largest mass", x4)
    put("Q4 g = 4: largest mass of a dark ball, units M_Pl^3/m^2", m4)
    put("Q4 g = 4: its radius, units M_Pl/m^2", r4)
    put("Q4 g = 2: central k_F/m at the largest mass", math.sqrt(math.expm1(2 * hc2)))
    put("Q4 g = 2: largest mass, units M_Pl^3/m^2", m2)
    put("Q4 g = 2: its radius, units M_Pl/m^2", r2)
    ratio = m2 / m4
    md_, rd_ = tov_star_extrap(1e-4, 4)
    dil = md_ * rd_ ** 3 / c_le - 1
    put("Q4 g = 4, h_c = 1e-4: M R^3 / C_LE - 1 (dilute limit)", dil)
    ok4 = abs(ratio / math.sqrt(2) - 1) < 1e-5 and abs(dil) < 1e-3 and m4 >= scan4 * (1 - 1e-12) and m2 >= scan2 * (1 - 1e-12)
    verdict("Q4", ok4, f"M_max(g=2)/M_max(g=4) = {ratio:.8f} against sqrt(2) = {math.sqrt(2):.8f}; dilute limit M R^3/C_LE - 1 = {dil:.2e}; refined maxima not below the scans: {m4 >= scan4 * (1 - 1e-12) and m2 >= scan2 * (1 - 1e-12)}")

    # ---------------- Q6: ordinary units
    hbar_si, e_si, c_si, kb = 1.054571817e-34, 1.602176634e-19, 299792458.0, 8.617333262e-5
    g_si, gm_sun = 6.67430e-11, 1.3271244e20
    au = 149597870700.0
    pc = 648000 * au / math.pi
    mpl_ev = math.sqrt(hbar_si * c_si / g_si) * c_si ** 2 / e_si       # Planck mass in eV
    mbar_ev = mpl_ev / math.sqrt(8 * math.pi)
    ev_kg = e_si / c_si ** 2
    m_sun_ev = gm_sun / g_si / ev_kg
    hbarc_ev_m = hbar_si * c_si / e_si                                   # eV m
    h0_ev = 67.4e3 / (1e6 * pc) * hbar_si / e_si
    rho_crit = 3 * h0_ev ** 2 * mbar_ev ** 2
    om_cdm = 0.120 / 0.674 ** 2
    t_cmb = 2.72548 * kb
    om_gamma = (math.pi ** 2 / 15) * t_cmb ** 4 / rho_crit
    om_rad = om_gamma * (1 + (7 / 8) * (4 / 11) ** (4 / 3) * 3.044)
    put("Q6 Planck mass M_Pl (GeV)", mpl_ev / 1e9)
    put("Q6 reduced Planck mass Mbar (GeV)", mbar_ev / 1e9)
    put("Q6 H_0 (eV)", h0_ev)
    put("Q6 H_0/Mbar", h0_ev / mbar_ev)
    put("Q6 critical density rho_crit (eV^4)", rho_crit)
    put("Q6 dark-energy density (1 - 0.315) rho_crit, fourth root (meV)", 1e3 * ((1 - 0.315) * rho_crit) ** 0.25)
    put("Q6 cold dark matter fraction Omega_cdm = 0.120/0.674^2", om_cdm)
    put("Q6 radiation fraction Omega_rad (photons of 2.72548 K and 3.044 neutrino kinds)", om_rad)
    put("Q6 solar mass (eV)", m_sun_ev)

    # benchmark of the model
    ms = 0.3
    g1 = 1 / (4 * i_closed(ms))
    f = ms * math.sqrt(j_closed(ms))
    f_pl = 0.5 * f * math.sqrt(8 * math.pi)
    put("Q6 benchmark m_star = 0.3: f = m sqrt(J) (cutoff units)", f)
    put("Q6 benchmark: F at which the cutoff is the Planck mass, (f/2) sqrt(8 pi)", f_pl)
    put("Q6 benchmark: largest g_A with M_A = g_A f below 2 m_star", 2 * ms / f)

    # dark energy (Picture P): the rows of the Rust table
    print("\nPicture P (axial mode as dark energy), benchmark m_star = 0.3:")
    for (fval, target), d in sorted(rows.items()):
        kmax = fval / f_pl * mpl_ev
        v0r = d["v0"]
        m5 = d["m_5/H0"] * h0_ev
        gxc = d["G_x/(H0/Mbar)^2 for m_star = 0.3"] * (h0_ev / mbar_ev) ** 2
        tag = f"Q6 P: F = {fval:.6f}, w today {target}"
        put(f"{tag}: cutoff k_max (GeV)", kmax / 1e9)
        put(f"{tag}: dark spinor mass m_star k_max (GeV)", ms * kmax / 1e9)
        put(f"{tag}: zeugon mass for g_A = 1, f k_max (GeV)", f * kmax / 1e9)
        put(f"{tag}: height V_0 = (v0/2) rho_crit, fourth root (meV)", 1e3 * (0.5 * v0r * rho_crit) ** 0.25)
        put(f"{tag}: mass of the axial mode m_5 (eV)", m5)
        put(f"{tag}: G_x in units of 1/k_max^2", gxc)
        put(f"{tag}: chance that a random angle lies within delta of the top, delta/pi", d["delta"] / math.pi)

    # dark radiation
    dn_coef_v = (8 / 7) * (11 / 4) ** (4 / 3)
    dn_coef_5 = (4 / 7) * (11 / 4) ** (4 / 3)
    dn_max = 2.99 + 2 * 0.17 - 3.044
    put("Q6 DeltaNeff allowed at two standard deviations, 2.99 + 2(0.17) - 3.044", dn_max)
    put("Q6 DeltaNeff per xi^4: massless vector boson of U(1)_V (two states)", dn_coef_v)
    put("Q6 largest xi = T_dark/T_photon, vector boson alone", (dn_max / dn_coef_v) ** 0.25)
    put("Q6 largest xi, vector boson and a thermal population of the axial mode (one state)", (dn_max / (dn_coef_v + dn_coef_5)) ** 0.25)

    # fuzzy dark matter (Picture F): the axial mode swinging about its minimum
    gam54 = math.gamma(1.25)
    coef = 4 * gam54 ** 2 / (3 * math.pi) * om_rad ** 0.75
    put("Q6 coefficient (4 Gamma(5/4)^2/(3 pi)) Omega_rad^(3/4)", coef)
    for m5 in (2e-20, 3e-19, 1e-17):
        phi_over = math.sqrt(om_cdm / (coef * math.sqrt(m5 / h0_ev)))
        phi_ev = phi_over * mbar_ev
        kmax = phi_ev / (0.5 * f)                       # starting angle 1
        gx_c = (m5 / kmax) ** 2 * g1 ** 2 * f ** 2 / (2 * ms ** 2)
        tag = f"Q6 F: m_5 = {m5:.0e} eV"
        put(f"{tag}: F_Phi theta_i / Mbar for Omega = Omega_cdm", phi_over)
        put(f"{tag}: F_Phi theta_i (GeV)", phi_ev / 1e9)
        put(f"{tag}: cutoff for theta_i = 1, k_max / M_Pl", kmax / mpl_ev)
        put(f"{tag}: G_x in units of 1/k_max^2 (theta_i = 1)", gx_c)

    # dark spinors as cold dark matter: phase-space estimate, Fermi velocity today
    put("Q6 Lane-Emden constant C_LE (g = 4): M R^3 = C_LE / (G^3 m^8)", c_le)
    m_gal, r_gal = 1e7 * m_sun_ev, 300 * pc / hbarc_ev_m        # illustrative small galaxy, natural units
    gn = 1 / mpl_ev ** 2
    m_bound = (c_le / (gn ** 3 * m_gal * r_gal ** 3)) ** 0.125
    put("Q6 smallest dark spinor mass for which a degenerate ball of 1e7 solar masses fits within 300 pc (keV)", m_bound / 1e3)
    for mds in (0.3e3, 1e3, 1e9, ms * mpl_ev):
        n_dm = om_cdm * rho_crit / mds
        kf = (1.5 * math.pi ** 2 * n_dm) ** (1 / 3)
        put(f"Q6 dark spinor of {mds:.3e} eV at the mean dark-matter density today: Fermi velocity k_F/m", kf / mds)
        put(f"Q6 dark spinor of {mds:.3e} eV: w ~ (k_F/m)^2/5", (kf / mds) ** 2 / 5)
    # a superfluid of bound pairs (dimers) in the illustrative small galaxy: degenerate if n lambda^3 >= 1
    rho_gal = m_gal / (4 * math.pi / 3 * r_gal ** 3)
    v_gal = math.sqrt(gn * m_gal / r_gal)
    m_deg = (rho_gal * (2 * math.pi / v_gal) ** 3) ** 0.25
    put("Q6 illustrative small galaxy: mean density (GeV/cm^3)", rho_gal / 1e9 / (hbarc_ev_m * 100) ** 3)
    put("Q6 illustrative small galaxy: velocity sqrt(G M/R) (units of c)", v_gal)
    put("Q6 largest dimer mass for which a gas of dimers there is degenerate, (rho (2 pi/v)^3)^(1/4) (eV)", m_deg)

    # dimers of the benchmark: binding energies of the spin-zero pair (+)(-) from the two-body table of the Rust program
    with open(os.path.join(rep, "bound_table_rust.tsv")) as fh:
        next(fh)
        for line in fh:
            p = line.rstrip("\n").split("\t")
            if p[1] == "0.3" and p[4] == "(+)(-)" and p[5] == "1S0" and int(p[8]) > 0:
                put(f"Q6 dimer, form {p[0]}, g_A = {p[2]}, g_V = {p[3]}: binding energy / m_star (N = 128)", -float(p[7]) / 0.3)

    # dark balls in ordinary units (the dark spinor of mass m_star k_max)
    for kmax_gev in (1.0, 4.5e5, 4.5e8):
        mds = ms * kmax_gev * 1e9
        mmax = m4 * mpl_ev ** 3 / mds ** 2
        rmax = r4 * mpl_ev / mds ** 2 * hbarc_ev_m
        put(f"Q6 dark ball, k_max = {kmax_gev:.1e} GeV: largest mass (solar masses)", mmax / m_sun_ev)
        put(f"Q6 dark ball, k_max = {kmax_gev:.1e} GeV: its radius (m)", rmax)

    print("ALL CHECKS VERIFIED" if ALL_OK else "SOME CHECKS FAIL")
    OUT.append(("all checks verified (1 = yes)", "1" if ALL_OK else "0"))
    with open(os.path.join(rep, "dark_python.tsv"), "w") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in OUT:
            fh.write(f"{k}\t{v}\n")
    return 0 if ALL_OK else 1


if __name__ == "__main__":
    sys.exit(main())
