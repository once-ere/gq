#!/usr/bin/env python3
"""
pair_bound.py -- PROJECT gq: one member (+) and one member (-) of the dark spinor as a bound state
of two slow particles held together by the zeugon, in the state of spin zero (the pair of the
project) and in the state of spin one.  The method is different from that of the Rust program
pair_bound (which follows the solution of the differential equation outward and counts its nodes):
here the wave function is a sum of basis functions and the energy is the lowest eigenvalue of a
matrix (the variational method of Rayleigh and Ritz).

THE EQUATIONS (units of the pair: length = the Bohr radius r_B = 32 pi/(g_I^2 m_star), energy = the
Rydberg energy E_Ry = 1/(m_star r_B^2); rho = r/r_B; eps = E_b/E_Ry the binding energy; sigma = m_Y r_B):
  one state (spin zero; or spin one with the central force only), u(rho) = rho x wave function:
    -u'' + V(rho) u = -eps u,     V(rho) = -(2/rho) (1 - gamma exp(-sigma rho)),
    u(rho_c) = 0 (rho_c = 0, or the radius of a hard core),
    gamma = 2 (1 + sin^2 theta_star) for spin zero, (4/3) sin^2 theta_star - 2 cos^2 theta_star for spin one;
  spin one with the tensor force, which couples the state without orbital angular momentum (u) to the
  state with orbital angular momentum two (w), v_C = V with the gamma of spin one,
  v_T = -(4/3) sin^2 theta_star (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho):
    -u'' + v_C u + sqrt8 v_T w = -eps u ,
    -w'' + (6/rho^2 + v_C - 2 v_T) w + sqrt8 v_T u = -eps w ,       u(rho_c) = w(rho_c) = 0 .
  (The forces are the checks F7, F8 of check_pair_forces.wls and W3 to W8 of check_pair_spin1.wls.)

METHOD A (one state): functions of Laguerre type.  With t = rho - rho_c and z = 2 beta t the basis is
    S_n(z) = z exp(-z/2) L_n(z),    n = 0, 1, ..., N-1,
where L_n is the Laguerre polynomial with upper index 1 (L_0 = 1, L_1 = 2 - z,
(n+1) L_{n+1} = (2n+2-z) L_n - (n+1) L_{n-1}).  They vanish at z = 0 and obey
    S_n'' = (1/4 - (n+1)/z) S_n,   Int S_m S_n dz/z = (n+1) delta_mn,
    O_mn = Int S_m S_n dz = (2n+2)(n+1) delta_mn - (n+1)(n+2) delta_{m,n+1} - n(n+1) delta_{m,n-1}.
In this basis  -u'' + V u = E u  becomes  (K + W) c = E O c  with
    K_mn = beta^2 (4 (n+1)^2 delta_mn - O_mn),      W_mn = Int S_m(z) S_n(z) V(rho_c + z/(2 beta)) dz.
W is computed by Gauss-Legendre quadrature on many panels; for rho_c = 0 the part -2/rho of V is
put in exactly, W = -4 beta (n+1) delta_mn.

METHOD B (two coupled states with a hard core): piecewise cubic functions of the logarithm of the radius.
With x = ln(rho/rho_c) and (u, w) = sqrt(rho) y(x) the equations are
    -y'' + P(x) y = -eps rho^2 y,     P = rho^2 {{v_C, sqrt8 v_T}, {sqrt8 v_T, v_C - 2 v_T + 6/rho^2}} + 1/4,
with y = 0 at x = 0 (the hard core) and at x = ln(rho_max/rho_c) (far outside; a trial function that vanishes
there is allowed, so the bound stays a bound).  On a uniform grid in x the trial functions are the cubic
polynomials on each interval that are fixed by the values and the slopes of y at the grid points (Hermite
finite elements).  The eigenvalue problem  A c = E B c,  A = Int (y'.y' + y.P y) dx,  B = Int rho^2 y.y dx,
has matrices with a narrow band.  The same method with the tensor force switched off treats one state.

STATES WITH ORBITAL ANGULAR MOMENTUM (method B; checks W11 and W12 of check_pair_spin1.wls).  The force of the heavy
bosons exchanges the two particles, so that it has the opposite sign in a state with odd orbital angular momentum;
the contact terms do not act there.  With L for the orbital angular momentum the radial equation has the centrifugal
term L(L+1)/rho^2, the central force v_C = -(2/rho)(1 -/+ gamma exp(-sigma rho)) (upper sign: L even, lower sign:
L odd; gamma of spin zero or of spin one), and for spin one the tensor force +/- v_T Ten, where the tensor operator
Ten has the value -4 in the state 3P0, +2 in 3P1 and in 3D2, and between the two parts (orbital angular momentum
J-1 and J+1) of a coupled state with the total angular momentum J the matrix
    {{-2(J-1)/(2J+1), 6 sqrt(J(J+1))/(2J+1)}, {6 sqrt(J(J+1))/(2J+1), -2(J+2)/(2J+1)}} .
NAMES OF THE STATES, in the usual way of spectroscopy: first the number 2 x (spin) + 1, then a letter for the orbital
angular momentum (S, P, D, F, G for 0, 1, 2, 3, 4), then the total angular momentum J; two names joined by a dash
are two radial functions coupled by the tensor force: 1S0 (the pair of the project), 3S1-3D1, 1P1, 3P0, 3P1,
3P2-3F2, 1D2, 3D2, 3D3-3G3.  In method B the general problem is
    P = rho^2 {{v_C + t0 v_T + c0/rho^2, t1 v_T}, {t1 v_T, v_C + t2 v_T + c1/rho^2}} + 1/4
with the centrifugal terms (c0, c1) and the matrix (t0, t1, t2) of the tensor operator (with its sign); for one
radial function only the first row and column are kept.
THE RADIUS OF THE HARD CORE BELOW WHICH THE FORCES OF SHORT RANGE ALONE BIND A STATE (zeugon switched off): the
matrix A of method B, built out to a very large radius, has a negative eigenvalue if and only if a trial function
with negative energy exists; the radius of the core at which this begins is found by bisection.  (A trial function
with negative energy proves a bound state, so the radius found here cannot exceed the true one.)

IN BOTH METHODS the eigenvalues are found by bisection: the number of eigenvalues below a trial value E is
the number of negative pivots in the elimination of H - E O (Sylvester's law of inertia).  The lowest
eigenvalue of a variational calculation lies above the true energy, so the binding energy found here is a
LOWER bound that rises towards the true value as the basis grows; the program prints it for several sizes.

CHECKS
  V1  hydrogen (gamma = 0, rho_c = 0): eps = 1 and 1/4, exactly in the basis A for beta = 1 and 1/2
  V2  the binding energy grows with N (variational principle) and its last change is below 5e-8
  V3  the values agree with those of the Rust program to 5e-8 or better, and never exceed them by more
      than 1e-9 (the Rust values are not bounds; their own error estimate is 1e-11; the elements of the
      matrices here reach 10^6, so that rounding errors of the elimination of the size 1e-10 are expected)
  V4  method B on the hydrogen problem with a hard core of radius 0.001: agreement with the Rust program to 1e-8
  V5  spin one, central force only (method A): agreement with the Rust program as in V3
  V6  spin zero and spin one with the same hard core (1, 1.5, 2 and 3 times 1/k_max), spin one with and
      without the tensor force (method B): every value agrees with the Rust program to 2e-7, none exceeds it
      by more than 2e-9, and none falls when the grid is made finer
  V7  method B with a centrifugal term on the hydrogen problem: eps = 1/4, 1/9, 1/16 for the orbital angular
      momentum one, two, three (to 1e-8)
  V8  the seven kinds of state with orbital angular momentum, with the same four hard cores: every value agrees
      with the Rust program to 2e-7 of the larger of the value and 1, and none exceeds it by more than 2e-9
      of that
  V9  the state 3P0 for hard cores below its critical radius: agreement with the Rust program to 2e-7 of the
      value; and the radius at which the states 3P0 and 3S1-3D1 are bound equally lies within one part in a
      million of the radius of the Rust program (at 0.999999 times that radius 3P0 is bound more strongly than
      3S1-3D1, at 1.000001 times less strongly; the binding energy of 3P0 changes so fast with the radius there
      that the two energies themselves need not agree closely at one given radius)
  V10 the radius of the hard core below which the forces of short range alone bind a state, for the five
      kinds of state with an attraction of short range and g_I = 1 and 2: agreement with the Rust program to
      1e-6 of the value

The scale beta of the basis A is 5 for the ground states and 2.5 for the next state: a basis function then
falls off faster than the wave function, which costs more functions at large distances but resolves the
small region near the origin in which the heavy bosons and the hard core act.  (With beta = 1.5 and 48
functions the binding energy for g_I = 0.5 was still 1.5e-7 too low; this was seen in the comparison
with the Rust program and is the reason for the larger scale.)  For the coupled problem the basis A needs
far more functions than can be handled here, because the tensor force acts at distances a thousand times
smaller than the size of the pair (with 64 functions the binding energy was still 0.005 too low for
g_I = 0.5); this is the reason for method B, whose grid is uniform in the logarithm of the radius.

USE:    python3 code/python/pair_bound.py      (standard library only; about two minutes)
OUTPUT: reports/pair/bound_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path


def gauss_legendre(n: int) -> tuple[list[float], list[float]]:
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


GL_X, GL_W = gauss_legendre(24)


def quadrature_points(z_small: float, z_max: float) -> tuple[list[float], list[float]]:
    """Panels: [0, z_small], then panels that grow by the factor 1.5 until they are 5 wide, then width 5."""
    edges = [0.0, z_small]
    while edges[-1] < z_max:
        width = min(0.5 * edges[-1], 5.0)
        edges.append(edges[-1] + width)
    zs, ws = [], []
    for a, b in zip(edges[:-1], edges[1:]):
        half, mid = 0.5 * (b - a), 0.5 * (a + b)
        for x, w in zip(GL_X, GL_W):
            zs.append(mid + half * x)
            ws.append(half * w)
    return zs, ws


def basis_values(n_basis: int, zs: list[float]) -> list[list[float]]:
    """values[n][q] = S_n(z_q) = z exp(-z/2) L_n(z), by the recurrence of the Laguerre polynomials."""
    out = [[0.0] * len(zs) for _ in range(n_basis)]
    for q, z in enumerate(zs):
        pref = z * math.exp(-0.5 * z)
        l0, l1 = 1.0, 2.0 - z
        out[0][q] = pref * l0
        if n_basis > 1:
            out[1][q] = pref * l1
        for n in range(1, n_basis - 1):
            l0, l1 = l1, ((2 * n + 2 - z) * l1 - (n + 1) * l0) / (n + 1)
            out[n + 1][q] = pref * l1
    return out


def overlap(n_basis: int) -> list[list[float]]:
    o = [[0.0] * n_basis for _ in range(n_basis)]
    for n in range(n_basis):
        o[n][n] = (2 * n + 2) * (n + 1)
        if n + 1 < n_basis:
            o[n + 1][n] = o[n][n + 1] = -(n + 1) * (n + 2)
    return o


def matrices(n_basis: int, beta: float, gamma: float, sigma: float, core: float):
    """The matrices H = K + W, O, and R (the radius rho), all in the basis S_n."""
    z_max = 4.0 * n_basis + 80.0
    z_small = 0.25 * min(1.0 / n_basis, 2.0 * beta / max(sigma, 1.0))
    zs, ws = quadrature_points(z_small, z_max)
    vals = basis_values(n_basis, zs)
    o = overlap(n_basis)
    if core == 0.0:
        pot = [(2.0 * gamma / (z / (2.0 * beta))) * math.exp(-sigma * z / (2.0 * beta)) * w for z, w in zip(zs, ws)]
    else:
        pot = [-(2.0 / (core + z / (2.0 * beta))) * (1.0 - gamma * math.exp(-sigma * (core + z / (2.0 * beta)))) * w
               for z, w in zip(zs, ws)]
    rad = [(core + z / (2.0 * beta)) * w for z, w in zip(zs, ws)]
    h = [[0.0] * n_basis for _ in range(n_basis)]
    r = [[0.0] * n_basis for _ in range(n_basis)]
    weighted_pot = [[v * p for v, p in zip(vals[n], pot)] for n in range(n_basis)]
    weighted_rad = [[v * p for v, p in zip(vals[n], rad)] for n in range(n_basis)]
    for m in range(n_basis):
        for n in range(m, n_basis):
            w_mn = math.sumprod(vals[m], weighted_pot[n])
            k_mn = beta * beta * ((4.0 * (n + 1) ** 2 if m == n else 0.0) - o[m][n])
            if core == 0.0 and m == n:
                w_mn += -4.0 * beta * (n + 1)
            h[m][n] = h[n][m] = k_mn + w_mn
            r[m][n] = r[n][m] = math.sumprod(vals[m], weighted_rad[n])
    return h, o, r


def count_below(h: list[list[float]], o: list[list[float]], energy: float) -> int:
    """Number of eigenvalues of H c = E O c below `energy`: negative pivots of H - energy O."""
    n = len(h)
    a = [[h[i][j] - energy * o[i][j] for j in range(n)] for i in range(n)]
    negative = 0
    for k in range(n):
        piv = a[k][k]
        if piv == 0.0:
            piv = 1e-300
        if piv < 0.0:
            negative += 1
        row_k = a[k]
        for i in range(k + 1, n):
            f = a[i][k] / piv
            if f != 0.0:
                row_i = a[i]
                for j in range(k + 1, n):
                    row_i[j] -= f * row_k[j]
    return negative


def eigenvalue(h, o, level: int) -> float:
    """The eigenvalue number `level` (0: lowest), by bisection on the count."""
    lo, hi = -4.0, 0.0
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        if count_below(h, o, mid) > level:
            hi = mid
        else:
            lo = mid
    return 0.5 * (lo + hi)


def solve(a: list[list[float]], b: list[float]) -> list[float]:
    """Gaussian elimination with partial pivoting."""
    n = len(b)
    m = [row[:] + [b[i]] for i, row in enumerate(a)]
    for k in range(n):
        p = max(range(k, n), key=lambda i: abs(m[i][k]))
        m[k], m[p] = m[p], m[k]
        for i in range(k + 1, n):
            f = m[i][k] / m[k][k]
            if f != 0.0:
                for j in range(k, n + 1):
                    m[i][j] -= f * m[k][j]
    x = [0.0] * n
    for i in range(n - 1, -1, -1):
        x[i] = (m[i][n] - sum(m[i][j] * x[j] for j in range(i + 1, n))) / m[i][i]
    return x


def mean_radius(h, o, r, energy: float) -> float:
    """<rho> in the eigenvector that belongs to `energy` (two steps of inverse iteration)."""
    n = len(h)
    shifted = [[h[i][j] - (energy - 1e-7) * o[i][j] for j in range(n)] for i in range(n)]
    c = [1.0] * n
    for _ in range(3):
        rhs = [sum(o[i][j] * c[j] for j in range(n)) for i in range(n)]
        c = solve(shifted, rhs)
        norm = math.sqrt(sum(c[i] * o[i][j] * c[j] for i in range(n) for j in range(n)))
        c = [x / norm for x in c]
    return sum(c[i] * r[i][j] * c[j] for i in range(n) for j in range(n))


# ---------------------------------------------------------------------------
# method B: piecewise cubic functions of x = ln(rho/rho_c) for two coupled states
# ---------------------------------------------------------------------------
ROOT8 = math.sqrt(8.0)
GL6_X, GL6_W = gauss_legendre(6)
BAND = 7        # each grid point has four unknowns (two functions, value and slope), coupled to those of its neighbours


SD_CEN = (0.0, 6.0)             # the coupled state 3S1-3D1: centrifugal terms of its two parts
SD_TM = (0.0, ROOT8, -2.0)      # and the matrix of the tensor operator between them


def banded_matrices(gamma: float, ten: float, sigma: float, core: float, rho_max: float, dx: float,
                    cen: tuple[float, float] = SD_CEN, tm: tuple[float, float, float] = SD_TM,
                    zeugon: float = 1.0, n_fn: int = 2):
    """The band matrices A and B of method B; a[i][k] is the element (i, i+k).
    cen: the centrifugal terms L(L+1) of the radial functions; tm = (t0, t1, t2): the matrix {{t0, t1}, {t1, t2}}
    that multiplies v_T; zeugon: 1 with the attraction of the zeugon, 0 without; n_fn: number of radial functions."""
    n_el = int(round(math.log(rho_max / core) / dx))
    dx = math.log(rho_max / core) / n_el
    fns = tuple(range(n_fn))
    # unknown number of (grid point, function, kind); kind 0: value, 1: slope; the values at the two ends are zero
    index: dict[tuple[int, int, int], int] = {}
    for node in range(n_el + 1):
        for fn in fns:
            for kind in (0, 1):
                if kind == 0 and node in (0, n_el):
                    continue
                index[(node, fn, kind)] = len(index)
    n = len(index)
    a = [[0.0] * (BAND + 1) for _ in range(n)]
    b = [[0.0] * (BAND + 1) for _ in range(n)]
    for el in range(n_el):
        for xg, wg in zip(GL6_X, GL6_W):
            xi = 0.5 * (xg + 1.0)
            weight = 0.5 * wg * dx
            rho = core * math.exp((el + xi) * dx)
            e = math.exp(-sigma * rho)
            v_c = -(2.0 / rho) * (zeugon - gamma * e)
            sr = sigma * rho
            v_t = -ten * (1.0 / rho) * (1.0 + 3.0 / sr + 3.0 / (sr * sr)) * e
            r2 = rho * rho
            pot = ((r2 * (v_c + tm[0] * v_t) + (cen[0] + 0.25), r2 * tm[1] * v_t),
                   (r2 * tm[1] * v_t, r2 * (v_c + tm[2] * v_t) + (cen[1] + 0.25)))
            # the four cubic functions of one interval and their derivatives: value and slope at the left end, at the right end
            hv = (1 - 3 * xi ** 2 + 2 * xi ** 3, dx * (xi - 2 * xi ** 2 + xi ** 3), 3 * xi ** 2 - 2 * xi ** 3, dx * (-xi ** 2 + xi ** 3))
            hd = ((-6 * xi + 6 * xi ** 2) / dx, 1 - 4 * xi + 3 * xi ** 2, (6 * xi - 6 * xi ** 2) / dx, -2 * xi + 3 * xi ** 2)
            local = [(index.get((el + s // 2, fn, s % 2), -1), s, fn) for fn in fns for s in range(4)]
            for i, si, fi in local:
                if i < 0:
                    continue
                for j, sj, fj in local:
                    if j < i:
                        continue
                    val = hv[si] * hv[sj] * pot[fi][fj]
                    if fi == fj:
                        val += hd[si] * hd[sj]
                        b[i][j - i] += weight * r2 * hv[si] * hv[sj]
                    a[i][j - i] += weight * val
    return a, b


def count_below_banded(a, b, energy: float) -> int:
    """Number of eigenvalues of A c = E B c below `energy` (band matrices): negative pivots of A - energy B."""
    n = len(a)
    m = [[x - energy * y for x, y in zip(ra, rb)] for ra, rb in zip(a, b)]
    negative = 0
    for i in range(n):
        row = m[i]
        piv = row[0]
        if piv == 0.0:
            piv = 1e-300
        if piv < 0.0:
            negative += 1
        for k in range(1, min(BAND, n - 1 - i) + 1):
            f = row[k] / piv
            if f != 0.0:
                target = m[i + k]
                for l in range(k, BAND + 1):
                    target[l - k] -= f * row[l]
    return negative


def eigenvalue_banded(a, b, level: int) -> float:
    lo, hi = -8.0, 0.0
    steps = 46
    # a strongly bound state can lie below -8: widen the interval until at most `level` eigenvalues lie below lo
    while count_below_banded(a, b, lo) > level:
        lo *= 4.0
        steps += 2
        if lo < -1e12:
            raise ArithmeticError("no lower limit of the eigenvalue found")
    for _ in range(steps):
        mid = 0.5 * (lo + hi)
        if count_below_banded(a, b, mid) > level:
            hi = mid
        else:
            lo = mid
    return 0.5 * (lo + hi)


def binding_b(gamma: float, ten: float, sigma: float, core: float, level: int, dx: float) -> float:
    """Binding energy number `level` of the coupled state 3S1-3D1 by method B (with ten = 0: of one state
    without orbital angular momentum)."""
    rho_max = 45.0 if level == 0 else 90.0
    a, b = banded_matrices(gamma, ten, sigma, core, rho_max, dx)
    return -eigenvalue_banded(a, b, level)


# the seven kinds of state with orbital angular momentum: name -> (number of radial functions, centrifugal terms,
# matrix of the tensor operator with its sign, which gamma (0: spin zero, 1: spin one), sign of gamma, outer radius)
ROOT6 = math.sqrt(6.0)
ROOT12 = math.sqrt(12.0)
KINDS = {
    "1P1": (1, (2.0, 0.0), (0.0, 0.0, 0.0), 0, -1.0, 90.0),
    "3P0": (1, (2.0, 0.0), (4.0, 0.0, 0.0), 1, -1.0, 90.0),
    "3P1": (1, (2.0, 0.0), (-2.0, 0.0, 0.0), 1, -1.0, 90.0),
    "3P2-3F2": (2, (2.0, 12.0), (0.4, -1.2 * ROOT6, 1.6), 1, -1.0, 90.0),
    "1D2": (1, (6.0, 0.0), (0.0, 0.0, 0.0), 0, 1.0, 160.0),
    "3D2": (1, (6.0, 0.0), (2.0, 0.0, 0.0), 1, 1.0, 160.0),
    "3D3-3G3": (2, (6.0, 20.0), (-4.0 / 7.0, 6.0 * ROOT12 / 7.0, -10.0 / 7.0), 1, 1.0, 160.0),
}


def binding_kind(name: str, gammas: tuple[float, float], ten: float, sigma: float, core: float, dx: float) -> float:
    """Binding energy of the lowest state of the kind `name` (gammas: gamma of spin zero and of spin one)."""
    n_fn, cen, tm, which, sign, rho_max = KINDS[name]
    a, b = banded_matrices(sign * gammas[which], ten, sigma, core, rho_max, dx, cen=cen, tm=tm, n_fn=n_fn)
    return -eigenvalue_banded(a, b, 0)


def critical_core(name: str, gammas: tuple[float, float], ten: float, sigma: float, dx: float, far: float,
                  lo: float, hi: float) -> float:
    """The radius of the hard core (units of r_B) below which the forces of short range alone bind a state of the
    kind `name` (or 3S1-3D1): bisection between lo (bound) and hi (not bound) on the question whether the matrix A,
    built out to the radius far/sigma without the zeugon, has a negative eigenvalue."""
    if name == "3S1-3D1":
        n_fn, cen, tm, gam = 2, SD_CEN, SD_TM, gammas[1]
    else:
        n_fn, cen, tm, which, sign, _ = KINDS[name]
        gam = sign * gammas[which]

    def bound(core: float) -> bool:
        a, b = banded_matrices(gam, ten, sigma, core, far / sigma, dx, cen=cen, tm=tm, zeugon=0.0, n_fn=n_fn)
        return count_below_banded(a, b, 0.0) > 0

    if not bound(lo) or bound(hi):
        return float("nan")
    while hi / lo - 1.0 > 2e-8:
        mid = math.sqrt(lo * hi)
        if bound(mid):
            lo = mid
        else:
            hi = mid
    return math.sqrt(lo * hi)


def read_table(path: Path) -> dict[str, float]:
    out: dict[str, float] = {}
    for line in path.read_text().splitlines()[1:]:
        parts = line.split("\t")
        if len(parts) == 2:
            try:
                out[parts[0]] = float(parts[1])
            except ValueError:
                pass
    return out


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    rows: list[tuple[str, str]] = []
    all_ok = True

    fb = read_table(root / "reports" / "dark" / "first_breaking_python.tsv")
    m = fb["m_star"]
    ups = fb["upsilon_star (minimum of V)"]
    gp = fb["G_P (broken benchmark)"]
    # the decay constant f and the mass of the heavy bosons, from the formulas of the model
    f2 = (m * m / (4.0 * math.pi ** 2)) * (math.log(1.0 + 1.0 / (m * m)) - 1.0 / (1.0 + m * m))
    my_g = (ups / m) * math.sqrt(f2)
    s2 = (ups / m) ** 2
    gamma = 2.0 * (1.0 + s2)
    sigma_g = 32.0 * math.pi * my_g / m
    rb_g2 = 32.0 * math.pi / m
    v_c = 1.0 / (2.0 * f2) - gp * s2
    r_c = (m * v_c / (4.0 * math.pi)) / (1.0 + m * v_c / (2.0 * math.pi ** 2))

    print("THE PAIR OF TWO DARK SPINORS AS A BOUND STATE: variational computation")
    print()

    def put(name: str, x: float) -> None:
        print(f"{name:<98} {x:16.10f}")
        rows.append((name, f"{x:.12e}"))

    put("gamma = 2 (1 + sin^2 theta_star)", gamma)
    put("sigma times g_I", sigma_g)
    put("contact strength V_c = 1/(2 f^2) - G_P sin^2 theta_star", v_c)
    put("scattering length of the contact terms, kinetic energy q^2/m_star: r_c", r_c)

    # ---- V1: hydrogen ----
    h, o, _ = matrices(8, 1.0, 0.0, 1.0, 0.0)
    e_1s = -eigenvalue(h, o, 0)
    h, o, _ = matrices(8, 0.5, 0.0, 1.0, 0.0)
    e_2s = -eigenvalue(h, o, 1)
    v1 = max(abs(e_1s - 1.0), abs(e_2s - 0.25))
    print(f"V1  {'verified' if v1 < 1e-12 else 'FAILS'}  hydrogen: eps = {e_1s:.14f} (exact 1), {e_2s:.14f} (exact 1/4); largest error {v1:.2e}")
    all_ok = all_ok and v1 < 1e-12
    rows.append(("check V1: hydrogen, largest error of the two lowest eigenvalues", f"{v1:.3e}"))

    rust_path = root / "reports" / "pair" / "bound_rust.tsv"
    rust = read_table(rust_path) if rust_path.exists() else {}
    worst_growth, worst_last, worst_diff, worst_above = 0.0, 0.0, 0.0, 0.0
    sizes = (48, 72, 96)
    print()
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        core = r_c / (rb_g2 / (g * g))
        tag = f"g_I = {g:g}: "
        results: dict[str, list[float]] = {"ground": [], "next": [], "core": []}
        radius = 0.0
        for n_basis in sizes:
            h, o, r = matrices(n_basis, 5.0, gamma, sigma, 0.0)
            e0 = eigenvalue(h, o, 0)
            results["ground"].append(-e0)
            if n_basis == sizes[-1]:
                radius = mean_radius(h, o, r, e0)
            h, o, _ = matrices(n_basis, 2.5, gamma, sigma, 0.0)
            results["next"].append(-eigenvalue(h, o, 1))
            h, o, _ = matrices(n_basis, 5.0, gamma, sigma, core)
            results["core"].append(-eigenvalue(h, o, 0))
        print(f"g_I = {g:<4g} sigma = {sigma:8.4f}")
        for key, label in (("ground", "ground state: E_b/E_Ry"), ("next", "next state of the same kind: E_b/E_Ry"),
                           ("core", "ground state with the hard core: E_b/E_Ry")):
            vals = results[key]
            print(f"          {label:<42} N = {sizes[0]}: {vals[0]:.10f}   N = {sizes[1]}: {vals[1]:.10f}   N = {sizes[2]}: {vals[2]:.10f}")
            rows.append((tag + label, f"{vals[2]:.12e}"))
            # variational principle: the binding energy may not fall when the basis grows
            worst_growth = max(worst_growth, vals[0] - vals[1], vals[1] - vals[2])
            worst_last = max(worst_last, abs(vals[2] - vals[1]))
            name = tag + {"ground": "ground state: E_b/E_Ry", "next": "next state of the same kind: E_b/E_Ry",
                          "core": "ground state with the hard core: E_b/E_Ry"}[key]
            if name in rust:
                worst_diff = max(worst_diff, abs(vals[2] - rust[name]))
                worst_above = max(worst_above, vals[2] - rust[name])
        print(f"          ground state: mean radius in units of r_B   {radius:.8f}")
        rows.append((tag + "ground state: mean radius in units of r_B", f"{radius:.12e}"))
        name = tag + "ground state: mean radius in units of r_B"
        if name in rust:
            worst_diff = max(worst_diff, abs(radius - rust[name]) * 1e-2)   # the radius is compared to 1e-5

    print()
    v2 = worst_growth < 1e-11 and worst_last < 5e-8
    print(f"V2  {'verified' if v2 else 'FAILS'}  the binding energy never falls when the basis grows (largest fall {max(worst_growth, 0.0):.1e}); last change at most {worst_last:.2e}")
    all_ok = all_ok and v2
    rows.append(("check V2: largest change of a binding energy between the two largest bases", f"{worst_last:.3e}"))
    if rust:
        v3 = worst_diff < 5e-8 and worst_above < 1e-9
        print(f"V3  {'verified' if v3 else 'FAILS'}  largest difference from the Rust program {worst_diff:.2e}; largest excess over it {max(worst_above, 0.0):.2e}")
        all_ok = all_ok and v3
        rows.append(("check V3: largest difference of a binding energy from the Rust program", f"{worst_diff:.3e}"))
    else:
        print("the table of the Rust program is not there; comparison skipped")
        all_ok = False

    # ---- the pair of spin one ----
    print()
    print("THE PAIR OF SPIN ONE")
    c2 = 1.0 - s2
    gamma1 = 4.0 * s2 / 3.0 - 2.0 * c2
    ten = 4.0 * s2 / 3.0
    v_c1 = 1.0 / (6.0 * f2) - gp * s2
    r_c1 = (m * v_c1 / (4.0 * math.pi)) / (1.0 + m * v_c1 / (2.0 * math.pi ** 2))
    put("spin one: gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star", gamma1)
    put("spin one: strength (4/3) sin^2 theta_star of the tensor force", ten)
    put("spin one: contact strength V_c1 = 1/(6 f^2) - G_P sin^2 theta_star", v_c1)
    put("spin one: scattering length of the contact terms, kinetic energy q^2/m_star", r_c1)

    # ---- V4: method B on hydrogen with a hard core ----
    name = "check K4: hydrogen with a hard core of radius 0.001, eigenvalue"
    e_b = binding_b(0.0, 0.0, 1.0, 1.0e-3, 0, 0.04)
    if name in rust:
        v4 = abs(e_b - rust[name])
        print(f"V4  {'verified' if v4 < 1e-8 else 'FAILS'}  method B, hydrogen with a hard core of radius 0.001: eps = {e_b:.12f}, Rust program {rust[name]:.12f}, difference {v4:.2e}")
        all_ok = all_ok and v4 < 1e-8
        rows.append(("check V4: method B, hydrogen with a hard core of radius 0.001, difference from the Rust program", f"{v4:.3e}"))
    else:
        all_ok = False

    # ---- V5: spin one, central force only, method A ----
    print()
    print("Spin one, central force only (method A)")
    w5_diff, w5_above, w5_last, w5_growth = 0.0, 0.0, 0.0, 0.0
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        core1 = r_c1 / (rb_g2 / (g * g))
        tag = f"g_I = {g:g}: spin one, central force only: "
        res: dict[str, list[float]] = {"ground state: E_b/E_Ry": [], "next state of the same kind: E_b/E_Ry": [], "ground state with the hard core: E_b/E_Ry": []}
        for n_basis in sizes:
            h, o, _ = matrices(n_basis, 5.0, gamma1, sigma, 0.0)
            res["ground state: E_b/E_Ry"].append(-eigenvalue(h, o, 0))
            h, o, _ = matrices(n_basis, 2.5, gamma1, sigma, 0.0)
            res["next state of the same kind: E_b/E_Ry"].append(-eigenvalue(h, o, 1))
            h, o, _ = matrices(n_basis, 5.0, gamma1, sigma, core1)
            res["ground state with the hard core: E_b/E_Ry"].append(-eigenvalue(h, o, 0))
        print(f"g_I = {g:<4g}")
        for label, vals in res.items():
            print(f"          {label:<42} N = {sizes[0]}: {vals[0]:.10f}   N = {sizes[1]}: {vals[1]:.10f}   N = {sizes[2]}: {vals[2]:.10f}")
            rows.append((tag + label, f"{vals[2]:.12e}"))
            w5_growth = max(w5_growth, vals[0] - vals[1], vals[1] - vals[2])
            w5_last = max(w5_last, abs(vals[2] - vals[1]))
            if tag + label in rust:
                w5_diff = max(w5_diff, abs(vals[2] - rust[tag + label]))
                w5_above = max(w5_above, vals[2] - rust[tag + label])
            else:
                all_ok = False
    v5 = w5_diff < 5e-8 and w5_above < 1e-9 and w5_growth < 1e-11 and w5_last < 5e-8
    print(f"V5  {'verified' if v5 else 'FAILS'}  spin one, central force only: largest difference from the Rust program {w5_diff:.2e}; largest excess over it {max(w5_above, 0.0):.2e}; last change with the size of the basis {w5_last:.2e}")
    all_ok = all_ok and v5
    rows.append(("check V5: spin one, central force only, largest difference of a binding energy from the Rust program", f"{w5_diff:.3e}"))

    # ---- V6: spin zero and spin one with the same hard core, method B ----
    print()
    print("Spin zero and spin one with the same hard core (radius in units of 1/k_max), method B; E_b/E_Ry")
    print(f"{'g_I':<5} {'core':<5} {'spin zero':>14} {'spin one, central':>20} {'spin one, tensor':>20} {'the same, coarser grid':>24} {'tensor, next state':>20}")
    w6_diff, w6_above, w6_fall = 0.0, 0.0, 0.0
    fine, coarse = 0.04, 0.08
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        for rc in (1.0, 1.5, 2.0, 3.0):
            core = rc / rb
            tag = f"g_I = {g:g}, hard core {rc:g}/k_max: "
            e_s0 = binding_b(gamma, 0.0, sigma, core, 0, fine)
            e_s1 = binding_b(gamma1, 0.0, sigma, core, 0, fine)
            e_t0 = binding_b(gamma1, ten, sigma, core, 0, fine)
            e_t0c = binding_b(gamma1, ten, sigma, core, 0, coarse)
            e_t1 = binding_b(gamma1, ten, sigma, core, 1, fine)
            print(f"{g:<5g} {rc:<5g} {e_s0:14.9f} {e_s1:20.9f} {e_t0:20.9f} {e_t0c:24.9f} {e_t1:20.9f}")
            w6_fall = max(w6_fall, e_t0c - e_t0)
            for label, val in (("spin zero: E_b/E_Ry", e_s0), ("spin one, central force only: E_b/E_Ry", e_s1),
                               ("spin one with the tensor force: E_b/E_Ry", e_t0), ("spin one with the tensor force, next state: E_b/E_Ry", e_t1)):
                rows.append((tag + label, f"{val:.12e}"))
                if tag + label in rust:
                    w6_diff = max(w6_diff, abs(val - rust[tag + label]))
                    w6_above = max(w6_above, val - rust[tag + label])
                else:
                    all_ok = False
    v6 = w6_diff < 2e-7 and w6_above < 2e-9 and w6_fall < 1e-11
    print(f"V6  {'verified' if v6 else 'FAILS'}  spin zero and spin one with the same hard core: largest difference from the Rust program {w6_diff:.2e}; largest excess over it {max(w6_above, 0.0):.2e}; no value falls on the finer grid (largest fall {max(w6_fall, 0.0):.1e})")
    all_ok = all_ok and v6
    rows.append(("check V6: spin zero and spin one with the same hard core, largest difference of a binding energy from the Rust program", f"{w6_diff:.3e}"))

    # ---- V7: method B with a centrifugal term, hydrogen ----
    print()
    v7 = 0.0
    vals7 = []
    for cen_l, exact, far in ((2.0, 0.25, 90.0), (6.0, 1.0 / 9.0, 160.0), (12.0, 1.0 / 16.0, 250.0)):
        a, b = banded_matrices(0.0, 0.0, 1.0, 1.0e-3, far, fine, cen=(cen_l, 0.0), tm=(0.0, 0.0, 0.0), n_fn=1)
        e_h = -eigenvalue_banded(a, b, 0)
        vals7.append(e_h)
        v7 = max(v7, abs(e_h - exact))
    print(f"V7  {'verified' if v7 < 1e-8 else 'FAILS'}  method B with a centrifugal term, hydrogen: eps = {vals7[0]:.12f}, {vals7[1]:.12f}, {vals7[2]:.12f} (exact 1/4, 1/9, 1/16); largest error {v7:.2e}")
    all_ok = all_ok and v7 < 1e-8
    rows.append(("check V7: method B with a centrifugal term, hydrogen, largest error", f"{v7:.3e}"))

    # ---- V8: the seven kinds of state with orbital angular momentum, same hard cores ----
    print()
    print("States with orbital angular momentum, lowest state of each kind, with the same hard cores (method B); E_b/E_Ry")
    print(f"{'g_I':<5} {'core':<5} " + " ".join(f"{k:>16}" for k in KINDS))
    gammas = (gamma, gamma1)
    w8_diff, w8_above = 0.0, 0.0
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        for rc in (1.0, 1.5, 2.0, 3.0):
            core = rc / rb
            line = f"{g:<5g} {rc:<5g}"
            for kname in KINDS:
                val = binding_kind(kname, gammas, ten, sigma, core, fine)
                line += f" {val:16.9f}"
                key = f"g_I = {g:g}, hard core {rc:g}/k_max: state {kname}: E_b/E_Ry"
                rows.append((key, f"{val:.12e}"))
                if key in rust:
                    scale = max(1.0, rust[key])
                    w8_diff = max(w8_diff, abs(val - rust[key]) / scale)
                    w8_above = max(w8_above, (val - rust[key]) / scale)
                else:
                    all_ok = False
            print(line)
    v8 = w8_diff < 2e-7 and w8_above < 2e-9
    print(f"V8  {'verified' if v8 else 'FAILS'}  states with orbital angular momentum: largest difference from the Rust program {w8_diff:.2e}; largest excess over it {max(w8_above, 0.0):.2e} (both relative to the larger of the value and 1)")
    all_ok = all_ok and v8
    rows.append(("check V8: states with orbital angular momentum, largest relative difference of a binding energy from the Rust program", f"{w8_diff:.3e}"))

    # ---- V9: the state 3P0 below its critical radius; the radius at which 3P0 and 3S1-3D1 are bound equally ----
    print()
    w9_diff = 0.0
    for g in (1.0, 2.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        for rc in (1.4, 1.3, 1.2, 1.1):
            val = binding_kind("3P0", gammas, ten, sigma, rc / rb, fine)
            key = f"g_I = {g:g}, hard core {rc:g}/k_max: state 3P0: E_b/E_Ry"
            print(f"g_I = {g:<4g} core {rc:g}/k_max: state 3P0: E_b/E_Ry = {val:.6f}")
            rows.append((key, f"{val:.12e}"))
            if key in rust:
                w9_diff = max(w9_diff, abs(val / rust[key] - 1.0))
            else:
                all_ok = False
    w9_cross = True
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        key = f"g_I = {g:g}: radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)"
        if key in rust:
            diffs = []
            for factor in (0.999999, 1.000001):
                core = factor * rust[key] / rb
                e_p = binding_kind("3P0", gammas, ten, sigma, core, fine)
                e_s = binding_b(gamma1, ten, sigma, core, 0, fine)
                diffs.append(e_p - e_s)
                rows.append((f"g_I = {g:g}: at {factor:.6f} times the radius of the Rust program at which 3P0 and 3S1-3D1 are bound equally: E_b/E_Ry of 3P0 minus that of 3S1-3D1", f"{e_p - e_s:.6e}"))
            print(f"g_I = {g:<4g} radius of equal binding of the Rust program {rust[key]:.6f}/k_max: E_b/E_Ry of 3P0 minus that of 3S1-3D1 is {diffs[0]:+.3e} at 0.999999 times that radius and {diffs[1]:+.3e} at 1.000001 times")
            w9_cross = w9_cross and diffs[0] > 0.0 and diffs[1] < 0.0
        else:
            all_ok = False
    v9 = w9_diff < 2e-7 and w9_cross
    print(f"V9  {'verified' if v9 else 'FAILS'}  3P0 below its critical radius: largest relative difference from the Rust program {w9_diff:.2e}; the radius of equal binding lies within one part in a million of that of the Rust program: {'yes' if w9_cross else 'NO'}")
    all_ok = all_ok and v9
    rows.append(("check V9: state 3P0 below its critical radius, largest relative difference from the Rust program", f"{w9_diff:.3e}"))
    rows.append(("check V9: the radius of equal binding of 3P0 and 3S1-3D1 lies within one part in a million of that of the Rust program (1 = yes)", f"{1 if w9_cross else 0}"))

    # ---- V10: the radius of the hard core below which the forces of short range alone bind a state ----
    print()
    print("The radius of the hard core below which the forces of short range alone bind a state (units of 1/k_max), method B")
    w10 = 0.0
    far = 4.0e7
    for g in (1.0, 2.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        for kname in ("3P0", "3S1-3D1", "3P2-3F2", "3D2", "3D3-3G3"):
            if kname == "3S1-3D1":
                key = f"g_I = {g:g}: spin one: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)"
            else:
                key = f"g_I = {g:g}: state {kname}: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)"
            val = critical_core(kname, gammas, ten, sigma, 0.06, far, 0.1 / rb, 3.0 / rb) * rb
            rows.append((key, f"{val:.12e}"))
            if key in rust:
                w10 = max(w10, abs(val / rust[key] - 1.0))
                print(f"g_I = {g:<4g} {kname:<8} {val:.7f}   Rust program {rust[key]:.7f}")
            else:
                all_ok = False
    v10 = w10 < 1e-6
    print(f"V10 {'verified' if v10 else 'FAILS'}  critical radii of the hard core: largest relative difference from the Rust program {w10:.2e}")
    all_ok = all_ok and v10
    rows.append(("check V10: critical radii of the hard core, largest relative difference from the Rust program", f"{w10:.3e}"))

    out = root / "reports" / "pair"
    out.mkdir(parents=True, exist_ok=True)
    with open(out / "bound_python.tsv", "w") as fh:
        fh.write("quantity\tvalue\n")
        for a, b in rows:
            fh.write(f"{a}\t{b}\n")
        fh.write(f"all checks pass (1 = yes)\t{1 if all_ok else 0}\n")
    print()
    print("written reports/pair/bound_python.tsv")
    print("ALL CHECKS VERIFIED" if all_ok else "SOME CHECK FAILS")
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
