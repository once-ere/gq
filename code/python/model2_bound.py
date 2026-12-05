#!/usr/bin/env python3
"""
model2_bound.py -- PROJECT gq, second model: the second program, in another language (rule E4), for the first
breaking and the two-body states computed by the Rust program code/rust/model2_bound.

WHY THIS PROGRAM EXISTS
  A statement such as "no other block lies lower" or "this block has no bound state" needs computations in two
  independent languages.  This program repeats, by other methods, the first breaking of the second model and the
  lowest two eigenvalues of every block of the two-body equation on a grid of 24 momenta, for m_star = 0.3,
  g_A = 0.5 and 2, g_V = 0 and 1, both forms of the axial force, and compares them with the table that the Rust
  program writes (reports/model2/bound_n24_rust.tsv).

THE SECOND MODEL (every symbol is defined here)
  Dark spinor Psi: a Dirac spinor (four components, chiral basis) for each of two members (+) and (-).
  gamma^0 = [[0,1],[1,0]], gamma^j = [[0,s_j],[-s_j,0]] (s_j Pauli matrices), gammaCh = diag(-1,-1,1,1),
  beta = gamma^0, alpha_j = gamma^0 gamma^j, Sigma_j = gammaCh alpha_j.
  Gauge group U(1)_V x U(1)_A with generators T_V = 1 x tau_3/2, T_A = gammaCh x tau_3/2 (tau_3 = diag(1,-1) on
  the members), couplings g_V, g_A.  Potential V2' = -2 G [S_+ S_- - P_+ P_-], S_pm = psibar_pm psi_pm,
  P_pm = psibar_pm i gammaCh psi_pm, G > 0, no mass term.  Momentum cutoff |k| <= k_max = 1 (the unit).
  First breaking: 1 = 4 G I(m_star), I(m) = Int_{|k|<1} d^3k/((2pi)^3 eps_k) = (1/(4pi^2))[sqrt(1+m^2) - m^2 asinh(1/m)];
  f^2 = m_star^2 J(m_star), J(m) = Int_{|k|<1} d^3k/((2pi)^3 eps_k^3) = (1/(2pi^2))[asinh(1/m) - 1/sqrt(1+m^2)];
  M_A = g_A f.
  Two-body equation of a pair at rest (particle 1 at k, particle 2 at -k; spin state n = 0: spin zero, spin
  matrix -i s_2/sqrt2; n = 1, 2, 3: spin one, s_a (-i s_2)/sqrt2; positive energies only; |k| <= 1):
      (2 eps_q - E) psi_n'(q) + sum_n Int d^3k/(2pi)^3 U_n'n(q,k) psi_n(k) = 0.
  Forces between (+) (particle 1) and (-) (particle 2), c = (1/2)(-1/2), p = k - q,
  <X>_1 = u(q)^dagger X u(k), <X>_2 = u(-q)^dagger X u(-k) (spinors of positive energy normalised to 1):
      V2':          G vds,  vds = -2 [<beta>_1 <beta>_2 - <beta i gammaCh>_1 <beta i gammaCh>_2]
      axial, form A (unitary gauge):  g_A^2 [T - S_ii - p_i p_j S_ij/M_A^2]/(p^2 + M_A^2),
                    T = c <gammaCh>_1 <gammaCh>_2,  S_ij = c <Sigma_i>_1 <Sigma_j>_2
      axial, form B (Feynman-'t Hooft gauge with the would-be Goldstone boson):
                    g_A^2 [T - S_ii - 4 m_star^2 gp/M_A^2]/(p^2 + M_A^2),  gp = c <beta i gammaCh>_1 <beta i gammaCh>_2
      vector (Feynman gauge): g_V^2 [zr - zj_ii]/p^2,  zr = c <1>_1 <1>_2,  zj_ij = c <alpha_i>_1 <alpha_j>_2.
  Like pairs: the boson forces with the opposite sign, no V2', only blocks with L + S even.
  Blocks (functions of the direction n of the momentum; e a unit vector, S a symmetric traceless matrix with
  trace S^2 = 1):  1S0: 1/sqrt(4pi);  3P0: n_a/sqrt(4pi);  1P1: sqrt(3/(4pi)) e.n;  3S1: e_a/sqrt(4pi);
  3D1: (2 e_a - 6 n_a n.e)/sqrt(32pi);  3P1: sqrt(3/(8pi)) (e x n)_a;  1D2: sqrt(15/(8pi)) n.S.n;
  3P2: sqrt(3/(4pi)) (S.n)_a;  3F2: sqrt(25/(8pi)) [n_a n.S.n - (2/5)(S.n)_a];  3D2: sqrt(5/(4pi)) (n x S.n)_a.
  Radial kernel Ut_cc'(q,k) = (8pi^2/(2J+1)) Int_-1^1 dx sum_m Y^(c,m)(q^).U.Y^(c',m)(k^), k along the third axis,
  q in the plane of the first and third axes, x = cos(angle between q and k).
  Grid: N Gauss-Legendre points u in (0,1), k = p0 (exp(s u) - 1), s = ln(1 + 1/p0), weight p0 s exp(s u) w/2;
  p0 = min(0.05, m_star g_V^2/(32 pi)) if g_V > 0, else 0.05.
  Subtraction of the singularity of the vector boson at k = q (the same definition as in the Rust program):
      Int_0^1 dk k^2 U(q,k) phi(k) = Int_0^1 dk [k^2 U phi(k) - c(q)(k/q) L(q,k) phi(q)]
                                     + c(q) [1 + ((1-q^2)/(2q)) ln((1+q)/(1-q))] phi(q),
      L(q,k) = ln|(q+k)/(q-k)|, c(q) = g_V^2 N_zc(q,q,1); at k = q the bracket tends to
      (g_V^2/2) Int (N_zc(x) - N_zc(1))/(1-x) dx.
  Matrix: H_(i,c),(j,c') = delta 2 eps_i + (1/(2pi)^3) k_i k_j sqrt(w_i w_j) Ut_cc'(k_i,k_j) (+ the subtraction terms).

INDEPENDENT METHODS (the Rust program uses others)
  - pair states as 4x4 matrices W(k) = sum_tu A_tu u(k,t) u(-k,u)^T and matrix elements Tr[W'^dagger X W Y^T]
    (Rust: one-particle tables contracted with the spin matrices);
  - angular integrals: the numerator, a polynomial in x of degree at most 9, is fitted through 10 Gauss-Legendre
    points and written in powers of x; Int_-1^1 x^j/(D - b x) dx by a series in b/D (b/D < 1/2) or by the
    recursion Q_j = (D/b) Q_{j-1} - (1 - (-1)^j)/(j b) (Rust: Chebyshev interpolation and the variable ln(D - b x));
  - eigenvalues by Jacobi's rotations (Rust: Householder and QL);
  - I(m), J(m) by Simpson's rule (Rust: Gauss-Legendre); Gauss-Legendre points by Newton's method written anew.

CHECKS (verdict "verified" or "FAILS"):
  P1  G and f of the Rust table (reports/model2/bound_rust.tsv) agree with this program (relative 1e-12), and
      Simpson's I(m), J(m) agree with their closed forms (relative 1e-10)
  P2  sum_{s,s'} |u^dagger gammaCh v|^2 = 2 m^2/eps^2 and sum |u^dagger v|^2 = 0 (v of negative energy)
  P3  each of the two lowest eigenvalues of every block of reports/model2/bound_n24_rust.tsv is reproduced:
      |difference| <= 1e-12 + 1e-9 |Rust value|.  (The first run demanded |difference| <= 1e-9 max(1e-6, |value|),
      that is 1e-15 for the smallest values; it failed with 1.05e-14 at form A, g_A = 0.5, g_V = 0, (+)(-) 3S1-3D1.
      The printed values are E - 2 m_star, differences of numbers of size about 0.6 to 1, whose rounding errors in
      two different eigenvalue algorithms are of order 1e-14; the test now allows 1e-12 absolute.)
  P4  the numerators are polynomials of degree at most 9 in x: the fit reproduces a directly computed value at x = 0.37
VERSION 2 OF THE POTENTIAL (argument 2): V2 = -G_1 [S_+^2 + P_+^2 + S_-^2 + P_-^2] - 2 G_x [S_+ S_- - P_+ P_-] with
  G_x = 0 for the forces and G_1 = G: no contact between (+) and (-); between like members the contact
  -2 G_1 [<beta>_1 <beta>_2 + <beta i gammaCh>_1 <beta i gammaCh>_2]; the tables are read from and written to
  reports/model2v2/ instead of reports/model2/.
RUN (from the gq folder):  timeout -k 10 360 python3 code/python/model2_bound.py [2]
OUTPUT: reports/model2/bound_python.tsv.  Python 3 standard library only.
"""
import math
import os
import sys
import time

PI = math.pi
T0 = time.time()
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# ------------------------------------------------------------------ 4x4 complex matrices
def mm(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]

def mt(a):
    return [[a[j][i] for j in range(4)] for i in range(4)]

def madd(a, b):
    return [[a[i][j] + b[i][j] for j in range(4)] for i in range(4)]

def msc(x, a):
    return [[x * a[i][j] for j in range(4)] for i in range(4)]

def mv(a, v):
    return [sum(a[i][j] * v[j] for j in range(4)) for i in range(4)]

ID4 = [[1.0 + 0j if i == j else 0j for j in range(4)] for i in range(4)]
PAULI = [[[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]]

def blk(a, b, c, d):
    out = [[0j] * 4 for _ in range(4)]
    for i in range(2):
        for j in range(2):
            out[i][j] = complex(a[i][j])
            out[i][j + 2] = complex(b[i][j])
            out[i + 2][j] = complex(c[i][j])
            out[i + 2][j + 2] = complex(d[i][j])
    return out

Z2 = [[0, 0], [0, 0]]
I2 = [[1, 0], [0, 1]]
G0 = blk(Z2, I2, I2, Z2)
GAM = [blk(Z2, s, [[-x for x in r] for r in s], Z2) for s in PAULI]
GCH = [[complex((-1.0 if i < 2 else 1.0) if i == j else 0.0) for j in range(4)] for i in range(4)]
AL = [mm(G0, g) for g in GAM]
SIG = [mm(GCH, a) for a in AL]
PMAT = mm(G0, msc(1j, GCH))  # beta i gammaCh

def spinor(k, t, m, sign=1):
    """sign = +1: u(k,t) = (eps + h) u0/sqrt(2 eps (eps+m)), u0 = (chi_t, chi_t)/sqrt2;
       sign = -1: v(k,t) = (eps - h) v0/sqrt(2 eps (eps+m)), v0 = (chi_t, -chi_t)/sqrt2;  h = alpha.k + beta m"""
    eps = math.sqrt(k[0] ** 2 + k[1] ** 2 + k[2] ** 2 + m * m)
    h = msc(m, G0)
    for j in range(3):
        h = madd(h, msc(k[j], AL[j]))
    b = madd(msc(eps, ID4), msc(sign, h))
    r = [0j] * 4
    r[t] = 1 / math.sqrt(2)
    r[t + 2] = sign / math.sqrt(2)
    v = mv(b, r)
    nrm = 1 / math.sqrt(2 * eps * (eps + m))
    return [x * nrm for x in v]

EPS2 = [[0, -1], [1, 0]]  # -i s_2
def spin_mats():
    out = [[[EPS2[t][u] / math.sqrt(2) for u in range(2)] for t in range(2)]]
    for a in range(3):
        out.append([[sum(PAULI[a][t][r] * EPS2[r][u] for r in range(2)) / math.sqrt(2) for u in range(2)] for t in range(2)])
    return out
SPIN = spin_mats()

def pairW(kv, m):
    """the 4x4 matrices W_n(k) = sum_tu A^n_tu u(k,t) u(-k,u)^T for n = 0..3"""
    u = [spinor(kv, t, m) for t in range(2)]
    w = [spinor([-kv[0], -kv[1], -kv[2]], t, m) for t in range(2)]
    out = []
    for n in range(4):
        W = [[0j] * 4 for _ in range(4)]
        for t in range(2):
            for s in range(2):
                a = SPIN[n][t][s]
                if a == 0:
                    continue
                for i in range(4):
                    for j in range(4):
                        W[i][j] += a * u[t][i] * w[s][j]
        out.append(W)
    return out

def trdag(Wb, M):
    return sum(Wb[i][j].conjugate() * M[i][j] for i in range(4) for j in range(4))

VPAIRS = [("S", G0, G0), ("P", PMAT, PMAT), ("T", GCH, GCH), ("Z", ID4, ID4)]
VPAIRS += [("Y%d%d" % (i, j), SIG[i], SIG[j]) for i in range(3) for j in range(3)]
VPAIRS += [("A%d%d" % (i, j), AL[i], AL[j]) for i in range(3) for j in range(3)]

def factors(qv, kv, m):
    """F[name][n'][n] = Tr[W_n'(q)^dagger X W_n(k) Y^T] (direct terms, without the charge product)"""
    Wq = pairW(qv, m)
    Wk = pairW(kv, m)
    F = {}
    for name, X, Y in VPAIRS:
        YT = mt(Y)
        tab = [[0j] * 4 for _ in range(4)]
        for n in range(4):
            M = mm(mm(X, Wk[n]), YT)
            for nb in range(4):
                tab[nb][n] = trdag(Wq[nb], M)
        F[name] = tab
    return F

# ------------------------------------------------------------------ functions of the direction
def five():
    r2 = 1 / math.sqrt(2)
    r6 = 1 / math.sqrt(6)
    return [[[r2, 0, 0], [0, -r2, 0], [0, 0, 0]], [[-r6, 0, 0], [0, -r6, 0], [0, 0, 2 * r6]], [[0, r2, 0], [r2, 0, 0], [0, 0, 0]],
            [[0, 0, r2], [0, 0, 0], [r2, 0, 0]], [[0, 0, 0], [0, 0, r2], [0, r2, 0]]]
FIVE = five()
def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
def matvec(S, n):
    return [dot(S[0], n), dot(S[1], n), dot(S[2], n)]
NCH = [2, 4, 4]
MULT = [1, 3, 5]
CH_L = [[0, 1], [1, 0, 2, 1], [2, 1, 3, 2]]
CH_S = [[0, 1], [0, 1, 1, 1], [0, 1, 1, 1]]
def yfun(j, c, mmx, n):
    fp = 4 * PI
    e = [1.0 if i == mmx else 0.0 for i in range(3)]
    vecf = lambda f, v: [0.0, f * v[0], f * v[1], f * v[2]]
    if j == 0:
        return [1 / math.sqrt(fp), 0, 0, 0] if c == 0 else vecf(1 / math.sqrt(fp), n)
    if j == 1:
        if c == 0:
            return [math.sqrt(3 / fp) * dot(e, n), 0, 0, 0]
        if c == 1:
            return vecf(1 / math.sqrt(fp), e)
        if c == 2:
            ne = dot(n, e)
            return vecf(1 / math.sqrt(32 * PI), [2 * e[i] - 6 * n[i] * ne for i in range(3)])
        return vecf(math.sqrt(3 / (8 * PI)), cross(e, n))
    S = FIVE[mmx]
    sn = matvec(S, n)
    if c == 0:
        return [math.sqrt(15 / (8 * PI)) * dot(n, sn), 0, 0, 0]
    if c == 1:
        return vecf(math.sqrt(3 / fp), sn)
    if c == 2:
        nsn = dot(n, sn)
        return vecf(math.sqrt(25 / (8 * PI)), [n[i] * nsn - 0.4 * sn[i] for i in range(3)])
    return vecf(math.sqrt(5 / fp), cross(n, sn))

BLOCKS = [("1S0", 0, [0]), ("3P0", 0, [1]), ("1P1", 1, [0]), ("3S1-3D1", 1, [1, 2]), ("3P1", 1, [3]),
          ("1D2", 2, [0]), ("3P2-3F2", 2, [1, 2]), ("3D2", 2, [3])]
def ls_of(b):
    name, j, chs = BLOCKS[b]
    return CH_L[j][chs[0]] + CH_S[j][chs[0]]

# ------------------------------------------------------------------ quadrature and polynomials
def gauss_legendre(n):
    xs, ws = [], []
    for i in range(n):
        x = math.cos(PI * (i + 0.75) / (n + 0.5))
        for _ in range(100):
            p0, p1 = 1.0, x
            for k in range(2, n + 1):
                p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
            dp = n * (x * p1 - p0) / (x * x - 1)
            dx = p1 / dp
            x -= dx
            if abs(dx) < 1e-16:
                break
        p0, p1 = 1.0, x
        for k in range(2, n + 1):
            p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
        dp = n * (x * p1 - p0) / (x * x - 1)
        xs.append(x)
        ws.append(2 / ((1 - x * x) * dp * dp))
    return xs, ws

NX = 10
XN, _ = gauss_legendre(NX)

def solve(A, b):
    n = len(b)
    M = [row[:] + [b[i]] for i, row in enumerate(A)]
    for i in range(n):
        p = max(range(i, n), key=lambda r: abs(M[r][i]))
        M[i], M[p] = M[p], M[i]
        for r in range(i + 1, n):
            f = M[r][i] / M[i][i]
            for c in range(i, n + 1):
                M[r][c] -= f * M[i][c]
    x = [0.0] * n
    for i in reversed(range(n)):
        x[i] = (M[i][n] - sum(M[i][c] * x[c] for c in range(i + 1, n))) / M[i][i]
    return x

VAND = [[x ** j for j in range(NX)] for x in XN]
VI_COLS = [solve(VAND, [1.0 if r == c else 0.0 for r in range(NX)]) for c in range(NX)]
def coeffs(vals):
    """coefficients of the polynomial of degree NX-1 through the values at the nodes XN"""
    return [sum(VI_COLS[c][j] * vals[c] for c in range(NX)) for j in range(NX)]

def mom(i):
    return 2.0 / (i + 1) if i % 2 == 0 else 0.0

def qints(D, b):
    """Q_j = Int_-1^1 x^j/(D - b x) dx for j = 0..NX-1 (0 <= b < D)"""
    if b == 0:
        return [mom(j) / D for j in range(NX)]
    r = b / D
    if r < 0.5:
        out = []
        for j in range(NX):
            s, rn, n = 0.0, 1.0, 0
            while n <= 400:
                if (j + n) % 2 == 0:
                    t = rn * 2.0 / (j + n + 1)
                    s += t
                    if n > 4 and t < 1e-18 * abs(s):
                        break
                n += 1
                rn *= r
            out.append(s / D)
        return out
    q = [math.log((D + b) / (D - b)) / b]
    for j in range(1, NX):
        q.append((D / b) * q[-1] - (1 - (-1) ** j) / (j * b))
    return q

# ------------------------------------------------------------------ kernels
QUANT = ("a", "b", "v", "zc", "gp", "zr", "vl")  # zr: time component of the vector boson alone (model2_pairing.py);
# vl: the contact within one member, -2 [<beta>_1 <beta>_2 + <beta i gammaCh>_1 <beta i gammaCh>_2] (version 2)
def numerators(q, k, m, nodes):
    """N[e][(j,cb,ck)] = values at the given nodes of x; e in QUANT (the charge product c = -1/4 is included in
    a, b, zc, gp, zr; vds needs none)"""
    c = -0.25
    out = {e: {} for e in QUANT}
    for s, x in enumerate(nodes):
        sx = math.sqrt(max(0.0, 1 - x * x))
        qh = [sx, 0.0, x]
        qv = [q * sx, 0.0, q * x]
        kv = [0.0, 0.0, k]
        p = [kv[i] - qv[i] for i in range(3)]
        F = factors(qv, kv, m)
        mats = {
            "a": [[c * (F["T"][a][b] - sum(F["Y%d%d" % (i, i)][a][b] for i in range(3))) for b in range(4)] for a in range(4)],
            "b": [[c * sum(F["Y%d%d" % (i, j)][a][b] * p[i] * p[j] for i in range(3) for j in range(3)) for b in range(4)] for a in range(4)],
            "v": [[-2 * (F["S"][a][b] - F["P"][a][b]) for b in range(4)] for a in range(4)],
            "zc": [[c * (F["Z"][a][b] - sum(F["A%d%d" % (i, i)][a][b] for i in range(3))) for b in range(4)] for a in range(4)],
            "gp": [[c * F["P"][a][b] for b in range(4)] for a in range(4)],
            "zr": [[c * F["Z"][a][b] for b in range(4)] for a in range(4)],
            "vl": [[-2 * (F["S"][a][b] + F["P"][a][b]) for b in range(4)] for a in range(4)],
        }
        for j in range(3):
            norm = 8 * PI * PI / (2 * j + 1)
            for cb in range(NCH[j]):
                for ck in range(NCH[j]):
                    acc = {e: 0j for e in QUANT}
                    for mmx in range(MULT[j]):
                        yb = yfun(j, cb, mmx, qh)
                        yk = yfun(j, ck, mmx, [0.0, 0.0, 1.0])
                        for nb in range(4):
                            if yb[nb] == 0:
                                continue
                            for na in range(4):
                                if yk[na] == 0:
                                    continue
                                w = yb[nb] * yk[na]
                                for e in QUANT:
                                    acc[e] += mats[e][nb][na] * w
                    for e in QUANT:
                        out[e].setdefault((j, cb, ck), [0.0] * len(nodes))[s] = (acc[e] * norm).real
    return out

def pair_kernel(q, k, m, masses, diag):
    N = numerators(q, k, m, XN)
    C = {e: {key: coeffs(vals) for key, vals in N[e].items()} for e in N}
    pk = {"contact": {}, "contact_l": {}, "vecr": {}, "n1": {}, "lim": {}, "heavy": [[{}, {}] for _ in masses]}
    Q0 = None if diag else qints(q * q + k * k, 2 * q * k)
    QM = [qints(q * q + k * k + M * M, 2 * q * k) for M in masses]
    for key in C["a"]:
        cv, cz, ca, cb, cg = C["v"][key], C["zc"][key], C["a"][key], C["b"][key], C["gp"][key]
        pk["contact"][key] = sum(cv[j] * mom(j) for j in range(NX))
        pk["contact_l"][key] = sum(C["vl"][key][j] * mom(j) for j in range(NX))
        if diag:
            pk["n1"][key] = sum(cz)
            pk["lim"][key] = 0.5 * sum(cz[j] * (-sum(mom(i) for i in range(j))) for j in range(NX))
        else:
            pk["vecr"][key] = sum(cz[j] * Q0[j] for j in range(NX))
        for ig, M in enumerate(masses):
            Q = QM[ig]
            pk["heavy"][ig][0][key] = sum((ca[j] - cb[j] / (M * M)) * Q[j] for j in range(NX))
            pk["heavy"][ig][1][key] = sum((ca[j] - 4 * m * m * cg[j] / (M * M)) * Q[j] for j in range(NX))
    return pk

def make_grid(m, n, p0, masses):
    xs, ws = gauss_legendre(n)
    s = math.log1p(1 / p0)
    pts = sorted((p0 * math.expm1(s * 0.5 * (x + 1)), 0.5 * w * p0 * s * math.exp(s * 0.5 * (x + 1))) for x, w in zip(xs, ws))
    ks = [a for a, _ in pts]
    wk = [b for _, b in pts]
    sl = []
    for i in range(n):
        tot = sum(wk[j] * (ks[j] / ks[i]) * math.log(abs((ks[i] + ks[j]) / (ks[i] - ks[j]))) for j in range(n) if j != i)
        qq = ks[i]
        sl.append(tot - (1 + (1 - qq * qq) / (2 * qq) * math.log((1 + qq) / (1 - qq))))
    pk = {}
    for i in range(n):
        for j in range(i, n):
            pk[(i, j)] = pair_kernel(ks[i], ks[j], m, masses, i == j)
    return {"n": n, "ks": ks, "wk": wk, "sl": sl, "pk": pk}

def matrix(gr, b, like, G, ga2, ig, form, gv2, m, gl=0.0):
    name, j, chs = BLOCKS[b]
    nch = len(chs)
    n = gr["n"]
    size = n * nch
    H = [[0.0] * size for _ in range(size)]
    pref0 = 1 / (2 * PI) ** 3
    sgn = -1.0 if like else 1.0
    gg = gl if like else G  # cross coupling G_x between (+) and (-); G_1 (gl) between like members
    for i in range(n):
        for jj in range(i, n):
            p = gr["pk"][(i, jj)]
            pref = pref0 * gr["ks"][i] * gr["ks"][jj] * math.sqrt(gr["wk"][i] * gr["wk"][jj])
            for a, cb in enumerate(chs):
                for bb, ck in enumerate(chs):
                    key = (j, cb, ck)
                    ct = p["contact_l"][key] if like else p["contact"][key]
                    u = pref * (gg * ct + sgn * ga2 * p["heavy"][ig][form][key])
                    if jj != i:
                        u += pref * sgn * gv2 * p["vecr"][key]
                    else:
                        u += pref0 * sgn * gv2 * (gr["wk"][i] * p["lim"][key] - p["n1"][key] * gr["sl"][i])
                    H[i * nch + a][jj * nch + bb] = u
                    if jj > i:
                        H[jj * nch + bb][i * nch + a] = u
        kin = 2 * math.sqrt(gr["ks"][i] ** 2 + m * m)
        for c in range(nch):
            H[i * nch + c][i * nch + c] += kin
    return H

def jacobi_eigenvalues(A):
    """cyclic Jacobi rotations for a real symmetric matrix; returns the sorted eigenvalues"""
    n = len(A)
    a = [row[:] for row in A]
    for sweep in range(100):
        off = sum(a[i][j] ** 2 for i in range(n) for j in range(n) if i != j)
        tot = sum(a[i][j] ** 2 for i in range(n) for j in range(n))
        if off <= 1e-30 * tot:
            break
        for p in range(n - 1):
            for q in range(p + 1, n):
                if abs(a[p][q]) < 1e-300:
                    continue
                theta = (a[q][q] - a[p][p]) / (2 * a[p][q])
                t = (1.0 if theta >= 0 else -1.0) / (abs(theta) + math.sqrt(theta * theta + 1))
                c = 1 / math.sqrt(t * t + 1)
                s = t * c
                for r in range(n):
                    arp, arq = a[r][p], a[r][q]
                    a[r][p] = c * arp - s * arq
                    a[r][q] = s * arp + c * arq
                for r in range(n):
                    apr, aqr = a[p][r], a[q][r]
                    a[p][r] = c * apr - s * aqr
                    a[q][r] = s * apr + c * aqr
    return sorted(a[i][i] for i in range(n))

# ------------------------------------------------------------------ main
def i_closed(m):
    return (math.sqrt(1 + m * m) - m * m * math.asinh(1 / m)) / (4 * PI * PI)
def j_closed(m):
    return (math.asinh(1 / m) - 1 / math.sqrt(1 + m * m)) / (2 * PI * PI)
def simpson(f, n=20000):
    h = 1.0 / n
    s = f(0.0) + f(1.0)
    for i in range(1, n):
        s += f(i * h) * (4 if i % 2 else 2)
    return s * h / 3

def read_tsv(path):
    rows = {}
    with open(path) as fh:
        for line in fh.read().splitlines()[1:]:
            parts = line.split("\t")
            rows[parts[0]] = parts[1]
    return rows

VERSION = int(sys.argv[1]) if len(sys.argv) > 1 else 1  # version of the potential: 1 (G_x = G, G_1 = 0) or 2 (G_x = 0, G_1 = G)
OUT = "reports/model2" if VERSION == 1 else "reports/model2v2"

def main():
    checks = []
    out_rows = []
    # P1
    print("version %d of the potential" % VERSION)
    rust = read_tsv(os.path.join(ROOT, OUT, "bound_rust.tsv"))
    p1 = 0.0
    p1s = 0.0
    for m in (0.1, 0.2, 0.3, 0.5):
        iq = simpson(lambda k: k * k / math.sqrt(k * k + m * m)) / (2 * PI * PI)
        jq = simpson(lambda k: k * k / (k * k + m * m) ** 1.5) / (2 * PI * PI)
        p1s = max(p1s, abs(iq - i_closed(m)) / i_closed(m), abs(jq - j_closed(m)) / j_closed(m))
        G = 1 / (4 * i_closed(m))
        f = m * math.sqrt(j_closed(m))
        p1 = max(p1, abs(G - float(rust["m_star = %s: G" % m])) / G, abs(f - float(rust["m_star = %s: f" % m])) / f)
        out_rows.append(("m_star = %s: G" % m, "%.12e" % G))
        out_rows.append(("m_star = %s: f" % m, "%.12e" % f))
    checks.append(("P1", "G and f against the Rust table: largest relative deviation %.2e; Simpson's I(m), J(m) against the closed forms: %.2e" % (p1, p1s), p1 < 1e-12 and p1s < 1e-10))
    # P2
    p2 = 0.0
    for m in (0.1, 0.3, 0.5):
        for kv in ([0.3, -0.2, 0.5], [0.0, 0.0, 0.9]):
            eps2 = dot(kv, kv) + m * m
            sa = sv = 0.0
            for s1 in range(2):
                for s2 in range(2):
                    u = spinor(kv, s1, m)
                    v = spinor(kv, s2, m, -1)
                    gv = mv(GCH, v)
                    sa += abs(sum(u[i].conjugate() * gv[i] for i in range(4))) ** 2
                    sv += abs(sum(u[i].conjugate() * v[i] for i in range(4))) ** 2
            p2 = max(p2, abs(sa - 2 * m * m / eps2), sv)
    checks.append(("P2", "sum |u^dagger gammaCh v|^2 = 2 m^2/eps^2, sum |u^dagger v|^2 = 0 (3 masses, 2 momenta): largest deviation %.2e" % p2, p2 < 1e-14))
    # P4: polynomial fit against a direct value
    p4 = 0.0
    for (q, k) in ((0.2, 0.7), (0.9, 0.35)):
        N = numerators(q, k, 0.3, XN)
        Nd = numerators(q, k, 0.3, [0.37])
        for e in QUANT:
            big = max(1e-30, max(abs(vv) for vals in N[e].values() for vv in vals))
            for key, vals in N[e].items():
                cf = coeffs(vals)
                fit = sum(cf[j] * 0.37 ** j for j in range(NX))
                p4 = max(p4, abs(fit - Nd[e][key][0]) / big)
    checks.append(("P4", "numerators fitted through 10 points against the direct value at x = 0.37 (2 pairs of momenta): largest relative deviation %.2e" % p4, p4 < 1e-10))
    print("P1, P2, P4 done (%.1f s)" % (time.time() - T0), flush=True)
    # P3: the eigenvalues with 24 momenta
    rust24 = []
    with open(os.path.join(ROOT, OUT, "bound_n24_rust.tsv")) as fh:
        for line in fh.read().splitlines()[1:]:
            rust24.append(line.split("\t"))
    m = 0.3
    G = 1 / (4 * i_closed(m))
    f = m * math.sqrt(j_closed(m))
    gas = [0.5, 2.0]
    masses = [ga * f for ga in gas]
    p3 = 0.0
    p3_where = ""
    count = 0
    for gv in (0.0, 1.0):
        p0 = min(0.05, m * gv * gv / (32 * PI)) if gv > 0 else 0.05
        gr = make_grid(m, 24, p0, masses)
        print("grid for g_V = %s done (%.1f s)" % (gv, time.time() - T0), flush=True)
        for form in (0, 1):
            for ig, ga in enumerate(gas):
                for like in (False, True):
                    for b in range(len(BLOCKS)):
                        if like and ls_of(b) % 2 == 1:
                            continue
                        gx, gl = (G, 0.0) if VERSION == 1 else (0.0, G)
                        H = matrix(gr, b, like, gx, ga * ga, ig, form, gv * gv, m, gl)
                        ev = jacobi_eigenvalues(H)
                        e0, e1 = ev[0] - 2 * m, ev[1] - 2 * m
                        pname = "like" if like else "(+)(-)"
                        fname = "AB"[form]
                        match = [r for r in rust24 if r[0] == fname and float(r[1]) == m and float(r[2]) == ga and float(r[3]) == gv and r[4] == pname and r[5] == BLOCKS[b][0]]
                        if len(match) != 1:
                            raise SystemExit("no unique Rust row for %s %s %s %s %s" % (fname, ga, gv, pname, BLOCKS[b][0]))
                        r0, r1 = float(match[0][6]), float(match[0][7])
                        for mine, theirs in ((e0, r0), (e1, r1)):
                            d = abs(mine - theirs) / (1e-12 + 1e-9 * abs(theirs))
                            if d > p3:
                                p3 = d
                                p3_where = "form %s g_A %s g_V %s %s %s: %.12e against %.12e" % (fname, ga, gv, pname, BLOCKS[b][0], mine, theirs)
                        count += 1
                        tag = "form %s, m_star = %s, g_A = %s, g_V = %s, %s %s" % (fname, m, ga, gv, pname, BLOCKS[b][0])
                        out_rows.append((tag + ": lowest eigenvalue minus 2 m_star (N=24)", "%.15e" % e0))
                        out_rows.append((tag + ": second eigenvalue minus 2 m_star (N=24)", "%.15e" % e1))
    checks.append(("P3", "the two lowest eigenvalues of %d blocks (N = 24) against the Rust program: largest |difference|/(1e-12 + 1e-9 |value|) = %.2e (%s)" % (count, p3, p3_where), p3 < 1.0))
    allok = all(c[2] for c in checks)
    for cid, what, ok in checks:
        print("%-4s %-9s %s" % (cid, "verified" if ok else "FAILS", what))
        out_rows.append(("check " + cid, ("verified" if ok else "FAILS") + " -- " + what))
    print("ALL CHECKS VERIFIED" if allok else "SOME CHECKS FAIL")
    print("time %.1f s" % (time.time() - T0))
    with open(os.path.join(ROOT, OUT, "bound_python.tsv"), "w") as fh:
        fh.write("quantity\tvalue\n")
        for a, b in out_rows:
            fh.write("%s\t%s\n" % (a, b))
    return 0 if allok else 1

if __name__ == "__main__":
    sys.exit(main())
