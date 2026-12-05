#!/usr/bin/env python3
"""
model2_pairing.py -- PROJECT gq, second model: the second program, in another language (rule E4), for the pairing
of dark spinors in a dense gas computed by the Rust program code/rust/model2_pairing.

WHY THIS PROGRAM EXISTS
  The statement "in this parameter set no channel pairs at a higher temperature than the spin-zero channel 1S0 of
  one member (+) and one member (-)" is a statement about all other channels; it needs two independent programs.
  This program repeats, by other methods, the largest eigenvalue of the linearised gap equation of all 13
  channels, their critical temperatures T_c and the gap at zero temperature of 1S0, on a grid of 12 momenta on each
  side of the Fermi momentum, for m_star = 0.3, k_F = 0.1, g_A = 0.5 and 2, g_V = 0 and 1, and both forms of the
  axial force, and compares them with the tables of the Rust program.

THE SECOND MODEL AND THE GAS (every symbol is defined here)
  Dark spinor: a Dirac spinor (chiral basis) for each of two members (+) and (-); gamma^0 = [[0,1],[1,0]],
  gamma^j = [[0,s_j],[-s_j,0]] (s_j Pauli matrices), gammaCh = diag(-1,-1,1,1), beta = gamma^0,
  alpha_j = gamma^0 gamma^j, Sigma_j = gammaCh alpha_j; tau_3 = diag(1,-1) on the members.
  Gauge group U(1)_V x U(1)_A, generators T_V = 1 x tau_3/2, T_A = gammaCh x tau_3/2, couplings g_V, g_A.
  Potential V2' = -2 G [S_+ S_- - P_+ P_-], S_pm = psibar_pm psi_pm, P_pm = psibar_pm i gammaCh psi_pm.
  Momentum cutoff |k| <= 1 (the unit).  First breaking: 1 = 4 G I(m_star), I(m) = (1/(4pi^2))[sqrt(1+m^2) -
  m^2 asinh(1/m)]; f^2 = m_star^2 J(m_star), J(m) = (1/(2pi^2))[asinh(1/m) - 1/sqrt(1+m^2)]; M_A = g_A f.
  The gas: both members with Fermi momentum k_F; eps_k = sqrt(k^2 + m_star^2), xi_k = eps_k - mu, mu = eps_F.
  Forces (static, lowest order; c = (1/2)(-1/2) for (+)(-); p = k - q; <X>_1 = u(q)^dagger X u(k) and
  <X>_2 = u(-q)^dagger X u(-k), u the spinors of positive energy):
      V2': G vds, vds = -2 [<beta>_1 <beta>_2 - <beta i gammaCh>_1 <beta i gammaCh>_2];
      axial boson, form A: g_A^2 [T - S_ii - p_i p_j S_ij/M_A^2]/(p^2 + M_A^2), T = c <gammaCh>_1 <gammaCh>_2,
          S_ij = c <Sigma_i>_1 <Sigma_j>_2;  form B: the same with p_i p_j S_ij replaced by 4 m_star^2 gp,
          gp = c <beta i gammaCh>_1 <beta i gammaCh>_2 (the would-be Goldstone boson);
      vector boson: g_V^2 [zr/(p^2 + m_D^2) - zj_ii/p^2], zr = c <1>_1 <1>_2, zj_ij = c <alpha_i>_1 <alpha_j>_2,
          m_D^2 = g_V^2 k_F eps_F/(2 pi^2) (the screening of its time component in the gas).
  Like pairs: the boson forces with the opposite sign, no V2', only channels with L + S even.
  Channels and radial kernels Ut_cc'(q,k): as in code/python/model2_bound.py (functions of the direction of the
  states 1S0, 3P0, 1P1, 3S1-3D1, 3P1, 1D2, 3P2-3F2, 3D2).
  Grid: on [0, k_F] and [k_F, 1] each 12 Gauss-Legendre points u: k = k_F - k_F g(u), k = k_F + (1 - k_F) g(u),
  g(u) = (exp(9u) - 1)/(exp(9) - 1).  Subtraction of the singular part of the space components of the vector
  boson with the function (k/q) L(q,k), L = ln|(q+k)/(q-k)|, Int_0^1 (k/q) L dk = 1 + ((1-q^2)/(2q)) ln((1+q)/(1-q)).
  H_(i,c),(j,c') = (1/(2pi)^3) k_i k_j sqrt(w_i w_j) Ut_cc'(k_i,k_j) (+ the subtraction terms on the diagonal).
  Linearised gap equation at T: M = -A^(1/2) H A^(1/2), A = diag(tanh(xi/(2T))/(2 xi)); T_c: largest eigenvalue of
  M equal to 1.  Gap at T = 0 (1S0): Delta_i = -sum_j (H_ij D_j/D_i) Delta_j/(2 E_j), D_i = k_i sqrt(w_i),
  E = sqrt(xi^2 + Delta^2), with mu fixed by n = (1/(2pi^2)) sum_j w_j k_j^2 (1 - xi_j/E_j) = k_F^3/(3 pi^2).

INDEPENDENT METHODS (the Rust program uses others)
  - the numerators of the forces from code/python/model2_bound.py (pair matrices Tr[W'^dagger X W Y^T], a
    polynomial fit in x and the integrals Q_j = Int x^j/(D - b x) dx);
  - the largest eigenvalue by bisection with Sylvester's law of inertia (the number of negative pivots of the
    elimination of M - e) instead of Householder's reduction and the QL algorithm;
  - T_c by bisection in ln T on the same test (is the largest eigenvalue of M(T) at least 1?);
  - the gap at T = 0 by Newton's method written anew, started from the eigenvector of M(T_c) (inverse iteration).

CHECKS (verdict "verified" or "FAILS")
  Q1  the largest eigenvalue of M at T = 1e-3 and 1e-5 of all 13 channels in the 8 parameter sets agrees with
      reports/model2/pairing_n12_rust.tsv: |difference| <= 1e-9 (1 + |value|)
  Q2  T_c of all channels agrees with the same table: relative 1e-4, or both zero (no pairing above 1e-9)
  Q3  at T_c of 1S0 of (+)(-) no other channel has a largest eigenvalue of at least 1, in all 8 sets
  Q4  the gap at k_F and mu at T = 0 of 1S0 of (+)(-) agree with reports/model2/pairing_n12_gap_rust.tsv
      (relative 1e-8)
VERSION 2 OF THE POTENTIAL (argument 2): G_x = 0 and G_1 = G as in model2_bound.py; tables in reports/model2v2/.
RUN (from the gq folder):  timeout -k 10 360 python3 code/python/model2_pairing.py [2]
OUTPUT: reports/model2/pairing_python.tsv.  Python 3 standard library only.
"""
import math
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import model2_bound as mb  # noqa: E402  (the Python force code of the second model)

PI = math.pi
T0 = time.time()
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
NX = mb.NX

def sub_integral(q):
    return 1 + (1 - q * q) / (2 * q) * math.log((1 + q) / (1 - q))

def kernel_gas(q, k, m, masses, md, diag):
    N = mb.numerators(q, k, m, mb.XN)
    C = {e: {key: mb.coeffs(vals) for key, vals in N[e].items()} for e in N}
    pk = {"contact": {}, "contact_l": {}, "vt": {}, "vs": {}, "n1s": {}, "lims": {}, "heavy": [[{}, {}] for _ in masses]}
    Qt = mb.qints(q * q + k * k + md * md, 2 * q * k) if md > 0 else None
    Q0 = None if diag else mb.qints(q * q + k * k, 2 * q * k)
    QM = [mb.qints(q * q + k * k + M * M, 2 * q * k) for M in masses]
    for key in C["a"]:
        cv, cz, cr, ca, cb, cg = C["v"][key], C["zc"][key], C["zr"][key], C["a"][key], C["b"][key], C["gp"][key]
        ctr = [cz[j] - cr[j] for j in range(NX)]
        pk["contact"][key] = sum(cv[j] * mb.mom(j) for j in range(NX))
        pk["contact_l"][key] = sum(C["vl"][key][j] * mb.mom(j) for j in range(NX))
        pk["vt"][key] = sum(cr[j] * Qt[j] for j in range(NX)) if Qt else 0.0
        if diag:
            pk["n1s"][key] = sum(ctr)
            pk["lims"][key] = 0.5 * sum(ctr[j] * (-sum(mb.mom(i) for i in range(j))) for j in range(NX))
        else:
            pk["vs"][key] = sum(ctr[j] * Q0[j] for j in range(NX))
        for ig, M in enumerate(masses):
            Q = QM[ig]
            pk["heavy"][ig][0][key] = sum((ca[j] - cb[j] / (M * M)) * Q[j] for j in range(NX))
            pk["heavy"][ig][1][key] = sum((ca[j] - 4 * m * m * cg[j] / (M * M)) * Q[j] for j in range(NX))
    return pk

def gas_grid(m, kf, nside, masses, md):
    xs, ws = mb.gauss_legendre(nside)
    s = 9.0
    den = math.expm1(s)
    pts = []
    for x, w in zip(xs, ws):
        u = 0.5 * (x + 1)
        g = math.expm1(s * u) / den
        dg = s * math.exp(s * u) / den
        pts.append((kf - kf * g, 0.5 * w * kf * dg))
        pts.append((kf + (1 - kf) * g, 0.5 * w * (1 - kf) * dg))
    pts.sort()
    ks = [a for a, _ in pts]
    wk = [b for _, b in pts]
    n = len(ks)
    sl = []
    for i in range(n):
        tot = sum(wk[j] * (ks[j] / ks[i]) * math.log(abs((ks[i] + ks[j]) / (ks[i] - ks[j]))) for j in range(n) if j != i)
        sl.append(tot - sub_integral(ks[i]))
    pk = {}
    for i in range(n):
        for j in range(i, n):
            pk[(i, j)] = kernel_gas(ks[i], ks[j], m, masses, md, i == j)
    return {"n": n, "ks": ks, "wk": wk, "sl": sl, "pk": pk}

def hmatrix(gr, b, like, G, ga2, ig, form, gv2, gl=0.0):
    name, j, chs = mb.BLOCKS[b]
    nch = len(chs)
    n = gr["n"]
    size = n * nch
    H = [[0.0] * size for _ in range(size)]
    pref0 = 1 / (2 * PI) ** 3
    sgn = -1.0 if like else 1.0
    gg = gl if like else G
    for i in range(n):
        for jj in range(i, n):
            p = gr["pk"][(i, jj)]
            pref = pref0 * gr["ks"][i] * gr["ks"][jj] * math.sqrt(gr["wk"][i] * gr["wk"][jj])
            for a, cb in enumerate(chs):
                for bb, ck in enumerate(chs):
                    key = (j, cb, ck)
                    ct = p["contact_l"][key] if like else p["contact"][key]
                    u = pref * (gg * ct + sgn * ga2 * p["heavy"][ig][form][key] + sgn * gv2 * p["vt"][key])
                    if jj != i:
                        u += pref * sgn * gv2 * p["vs"][key]
                    else:
                        u += pref0 * sgn * gv2 * (gr["wk"][i] * p["lims"][key] - p["n1s"][key] * gr["sl"][i])
                    H[i * nch + a][jj * nch + bb] = u
                    if jj > i:
                        H[jj * nch + bb][i * nch + a] = u
    return H, nch

def afun(xi, temp):
    if abs(xi) < 1e-14 * temp:
        return 1 / (4 * temp)
    return math.tanh(xi / (2 * temp)) / (2 * xi)

def mmat(H, nch, xis, temp):
    size = len(H)
    sa = [math.sqrt(afun(xis[r // nch], temp)) for r in range(size)]
    return [[-sa[r] * H[r][c] * sa[c] for c in range(size)] for r in range(size)]

def count_below(A, e):
    """number of eigenvalues of the symmetric matrix A below e: negative pivots of A - e (Sylvester's law of inertia)"""
    n = len(A)
    a = [row[:] for row in A]
    for i in range(n):
        a[i][i] -= e
    neg = 0
    for i in range(n):
        piv = a[i][i]
        if piv == 0.0:
            piv = 1e-300
        if piv < 0:
            neg += 1
        ai = a[i]
        for r in range(i + 1, n):
            f = a[r][i] / piv
            if f != 0.0:
                ar = a[r]
                for c in range(i + 1, n):
                    ar[c] -= f * ai[c]
    return neg

def lambda_max(A):
    n = len(A)
    lo = min(A[i][i] - sum(abs(A[i][j]) for j in range(n) if j != i) for i in range(n)) - 1
    hi = max(A[i][i] + sum(abs(A[i][j]) for j in range(n) if j != i) for i in range(n)) + 1
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if count_below(A, mid) == n:
            hi = mid
        else:
            lo = mid
        if hi - lo < 1e-14 * (1 + abs(mid)):
            break
    return 0.5 * (lo + hi)

def pairs_at(H, nch, xis, temp):
    """True when the largest eigenvalue of M(T) is at least 1"""
    M = mmat(H, nch, xis, temp)
    return count_below(M, 1.0) < len(M)

def critical_temperature(H, nch, xis):
    lo_t, hi_t = 1e-9, 1.0
    if pairs_at(H, nch, xis, hi_t):
        return hi_t
    if not pairs_at(H, nch, xis, lo_t):
        return 0.0
    a, b = math.log(lo_t), math.log(hi_t)
    for _ in range(40):
        mid = 0.5 * (a + b)
        if pairs_at(H, nch, xis, math.exp(mid)):
            a = mid
        else:
            b = mid
        if b - a < 1e-6:
            break
    return math.exp(0.5 * (a + b))

def lin_solve(A, b):
    n = len(b)
    M = [A[i][:] + [b[i]] for i in range(n)]
    for i in range(n):
        p = max(range(i, n), key=lambda r: abs(M[r][i]))
        M[i], M[p] = M[p], M[i]
        for r in range(i + 1, n):
            f = M[r][i] / M[i][i]
            if f != 0.0:
                for c in range(i, n + 1):
                    M[r][c] -= f * M[i][c]
    x = [0.0] * n
    for i in reversed(range(n)):
        x[i] = (M[i][n] - sum(M[i][c] * x[c] for c in range(i + 1, n))) / M[i][i]
    return x

def leading_shape(gr, H, xis, tc, kf):
    n = gr["n"]
    M = mmat(H, 1, xis, tc)
    lm = lambda_max(M)
    shift = lm + 1e-9 * (1 + abs(lm))
    z = [1.0] * n
    for _ in range(8):
        A = [[M[r][c] - (shift if r == c else 0.0) for c in range(n)] for r in range(n)]
        z = lin_solve(A, z)
        nz = math.sqrt(sum(v * v for v in z))
        z = [v / nz for v in z]
    sa = [math.sqrt(afun(xis[i], tc)) for i in range(n)]
    d = [z[i] / (sa[i] * gr["ks"][i] * math.sqrt(gr["wk"][i])) for i in range(n)]
    iF = min(range(n), key=lambda i: abs(gr["ks"][i] - kf))
    return [v / d[iF] for v in d]

def gap_zero(gr, H, m, kf, start):
    n = gr["n"]
    D = [gr["ks"][i] * math.sqrt(gr["wk"][i]) for i in range(n)]
    B = [[H[i][j] * D[j] / D[i] for j in range(n)] for i in range(n)]
    eps = [math.sqrt(k * k + m * m) for k in gr["ks"]]
    nwant = kf ** 3 / (3 * PI * PI)
    wq = [gr["wk"][j] * gr["ks"][j] ** 2 / (2 * PI * PI * nwant) for j in range(n)]
    def resid(dl, mu):
        E = [math.sqrt((eps[j] - mu) ** 2 + dl[j] ** 2) for j in range(n)]
        g = [dl[j] / (2 * E[j]) for j in range(n)]
        r = [dl[i] + sum(B[i][j] * g[j] for j in range(n)) for i in range(n)]
        r.append(sum(wq[j] * (1 - (eps[j] - mu) / E[j]) for j in range(n)) - 1.0)
        return r
    def size(r, dl):
        big = max(abs(v) for v in dl)
        return max(max(abs(v) for v in r[:n]) / big, abs(r[n]))
    dl = start[:]
    mu = math.sqrt(kf * kf + m * m)
    r = resid(dl, mu)
    for _ in range(100):
        cur = size(r, dl)
        if cur < 1e-12:
            break
        E = [math.sqrt((eps[j] - mu) ** 2 + dl[j] ** 2) for j in range(n)]
        xi = [eps[j] - mu for j in range(n)]
        J = [[(B[i][j] * xi[j] ** 2 / (2 * E[j] ** 3)) + (1.0 if i == j else 0.0) for j in range(n)] + [sum(B[i][j] * dl[j] * xi[j] / (2 * E[j] ** 3) for j in range(n))] for i in range(n)]
        J.append([wq[j] * xi[j] * dl[j] / E[j] ** 3 for j in range(n)] + [sum(wq[j] * dl[j] ** 2 / E[j] ** 3 for j in range(n))])
        step = lin_solve(J, [-v for v in r])
        t = 1.0
        ok = False
        for _ in range(40):
            trial = [dl[i] + t * step[i] for i in range(n)]
            tmu = mu + t * step[n]
            rt = resid(trial, tmu)
            if size(rt, trial) < (1 - 1e-4 * t) * cur:
                dl, mu, r, ok = trial, tmu, rt, True
                break
            t *= 0.5
        if not ok:
            break
    return dl, mu, size(resid(dl, mu), dl)

def gap_at_kf(gr, dl, kf):
    iF = max(i for i in range(gr["n"]) if gr["ks"][i] < kf)
    k0, k1 = gr["ks"][iF], gr["ks"][iF + 1]
    return dl[iF] + (dl[iF + 1] - dl[iF]) * (kf - k0) / (k1 - k0)

def read_rows(path):
    with open(path) as fh:
        return [line.split("\t") for line in fh.read().splitlines()[1:]]

VERSION = int(sys.argv[1]) if len(sys.argv) > 1 else 1  # version of the potential: 1 (G_x = G, G_1 = 0) or 2 (G_x = 0, G_1 = G)
OUT = "reports/model2" if VERSION == 1 else "reports/model2v2"

def main():
    print("version %d of the potential" % VERSION)
    rust = read_rows(os.path.join(ROOT, OUT, "pairing_n12_rust.tsv"))
    rustgap = read_rows(os.path.join(ROOT, OUT, "pairing_n12_gap_rust.tsv"))
    m, kf = 0.3, 0.1
    epsf = math.sqrt(kf * kf + m * m)
    G = 1 / (4 * mb.i_closed(m))
    f = m * math.sqrt(mb.j_closed(m))
    gas = [0.5, 2.0]
    masses = [ga * f for ga in gas]
    q1 = q2 = q4 = 0.0
    q1w = q2w = q4w = ""
    q3 = True
    count = 0
    rows = []
    for gv in (0.0, 1.0):
        md = math.sqrt(gv * gv * kf * epsf / (2 * PI * PI))
        gr = gas_grid(m, kf, 12, masses, md)
        xis = [math.sqrt(k * k + m * m) - epsf for k in gr["ks"]]
        print("grid for g_V = %s done (%.1f s)" % (gv, time.time() - T0), flush=True)
        for form in (0, 1):
            fname = "AB"[form]
            for ig, ga in enumerate(gas):
                tc1s0 = 0.0
                mats = []
                for like in (False, True):
                    for b in range(len(mb.BLOCKS)):
                        if like and mb.ls_of(b) % 2 == 1:
                            continue
                        gx, gl = (G, 0.0) if VERSION == 1 else (0.0, G)
                        H, nch = hmatrix(gr, b, like, gx, ga * ga, ig, form, gv * gv, gl)
                        l3 = lambda_max(mmat(H, nch, xis, 1e-3))
                        l5 = lambda_max(mmat(H, nch, xis, 1e-5))
                        tc = critical_temperature(H, nch, xis)
                        pname = "like" if like else "(+)(-)"
                        bname = mb.BLOCKS[b][0]
                        match = [r for r in rust if r[0] == fname and float(r[1]) == m and float(r[2]) == kf and float(r[3]) == ga and float(r[4]) == gv and r[5] == pname and r[6] == bname]
                        if len(match) != 1:
                            raise SystemExit("no unique Rust row for %s %s %s %s %s" % (fname, ga, gv, pname, bname))
                        r3, r5, rtc = float(match[0][7]), float(match[0][8]), float(match[0][9])
                        for mine, theirs in ((l3, r3), (l5, r5)):
                            d = abs(mine - theirs) / (1 + abs(theirs))
                            if d > q1:
                                q1, q1w = d, "form %s g_A %s g_V %s %s %s: %.12e against %.12e" % (fname, ga, gv, pname, bname, mine, theirs)
                        if not (tc == 0.0 and rtc == 0.0):
                            d = abs(tc - rtc) / max(tc, rtc)
                            if d > q2:
                                q2, q2w = d, "form %s g_A %s g_V %s %s %s: %.8e against %.8e" % (fname, ga, gv, pname, bname, tc, rtc)
                        count += 1
                        tag = "form %s, m_star = %s, k_F = %s, g_A = %s, g_V = %s, %s %s" % (fname, m, kf, ga, gv, pname, bname)
                        rows.append((tag + ": lambda_max at T = 1e-3", "%.15e" % l3))
                        rows.append((tag + ": lambda_max at T = 1e-5", "%.15e" % l5))
                        rows.append((tag + ": T_c", "%.12e" % tc))
                        if not like and b == 0:
                            tc1s0 = tc
                        else:
                            mats.append((H, nch, pname + " " + bname))
                # Q3: at T_c of 1S0 no other channel pairs
                for H, nch, name in mats:
                    if pairs_at(H, nch, xis, tc1s0 * (1 + 1e-6)):
                        q3 = False
                        print("Q3 fails for", name)
                # Q4: the gap at T = 0
                H, _ = hmatrix(gr, 0, False, gx, ga * ga, ig, form, gv * gv, gl)
                shape = leading_shape(gr, H, xis, tc1s0, kf)
                dl, mu, res = gap_zero(gr, H, m, kf, [1.76 * tc1s0 * v for v in shape])
                dkf = gap_at_kf(gr, dl, kf)
                match = [r for r in rustgap if r[0] == fname and float(r[3]) == ga and float(r[4]) == gv]
                rd, rmu = float(match[0][5]), float(match[0][6])
                for mine, theirs in ((dkf, rd), (mu, rmu)):
                    d = abs(mine - theirs) / abs(theirs)
                    if d > q4:
                        q4, q4w = d, "form %s g_A %s g_V %s: %.12e against %.12e" % (fname, ga, gv, mine, theirs)
                rows.append(("form %s, m_star = %s, k_F = %s, g_A = %s, g_V = %s: Delta(k_F) at T = 0 (N = 12 per side)" % (fname, m, kf, ga, gv), "%.15e" % dkf))
                rows.append(("form %s, m_star = %s, k_F = %s, g_A = %s, g_V = %s: mu at T = 0 (N = 12 per side)" % (fname, m, kf, ga, gv), "%.15e" % mu))
                print("form %s g_A %s g_V %s: T_c(1S0) = %.6e, Delta(k_F) = %.6e, mu - eps_F = %.3e, residual %.1e (%.1f s)" % (fname, ga, gv, tc1s0, dkf, mu - epsf, res, time.time() - T0), flush=True)
    checks = [
        ("Q1", "largest eigenvalue of M at T = 1e-3 and 1e-5 (%d channels x 2) against the Rust program: largest |difference|/(1 + |value|) %.2e (%s)" % (count, q1, q1w), q1 < 1e-9),
        ("Q2", "T_c of %d channels against the Rust program: largest relative difference %.2e (%s)" % (count, q2, q2w), q2 < 1e-4),
        ("Q3", "at T_c of 1S0 of (+)(-) no other channel pairs, in all 8 parameter sets: %s" % q3, q3),
        ("Q4", "gap at k_F and mu at T = 0 of 1S0 against the Rust program: largest relative difference %.2e (%s)" % (q4, q4w), q4 < 1e-8),
    ]
    allok = all(c[2] for c in checks)
    for cid, what, ok in checks:
        print("%-4s %-9s %s" % (cid, "verified" if ok else "FAILS", what))
        rows.append(("check " + cid, ("verified" if ok else "FAILS") + " -- " + what))
    print("ALL CHECKS VERIFIED" if allok else "SOME CHECKS FAIL")
    print("time %.1f s" % (time.time() - T0))
    with open(os.path.join(ROOT, OUT, "pairing_python.tsv"), "w") as fh:
        fh.write("quantity\tvalue\n")
        for a, b in rows:
            fh.write("%s\t%s\n" % (a, b))
    return 0 if allok else 1

if __name__ == "__main__":
    sys.exit(main())
