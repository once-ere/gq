"""Independent checks of the remaining Lord identities: 4.50 exactly, 4.16 numerically.

The Bianchi identity 4.50 is tested in exact arithmetic on a constant
metric-compatible connection family with torsion, in the conventions of the committed
study (the first lower connection index labels the vector and the second the
derivative). The finite Lorentz transformation 4.16 is tested in floating point on a
position-dependent Clifford frame built from a determinant-one shear, with the
spinor matrix of a boost composed with a quarter-turn; the corrected form must agree
and the printed coefficient and derivative order must fail.
"""

from fractions import Fraction as Q
from itertools import product

from pairing import report


ETA = (1, -1, -1, -1)


def rot(a, b):
    return [[(int(i == a and j == b) - int(i == b and j == a)) * ETA[j]
             for j in range(4)] for i in range(4)]


def add(x, y, s=1):
    return [[a + s * b for a, b in zip(row_x, row_y, strict=True)]
            for row_x, row_y in zip(x, y, strict=True)]


def bianchi():
    conn = [add(rot(0, 1), rot(2, 3)), add(rot(1, 2), rot(0, 3)),
            rot(0, 2), add(rot(1, 3), rot(0, 2))]
    conn = [[[Q(v) for v in row] for row in m] for m in conn]

    def gam(i, j, k):
        return conn[j][k][i]

    def tor(i, j, k):
        return gam(i, j, k) - gam(j, i, k)

    def cur(m, n, r, s):
        # Constant connection: the curvature is the commutator part alone.
        return sum(conn[n][s][b] * conn[m][b][r] - conn[m][s][b] * conn[n][b][r]
                   for b in range(4))

    def cov_cur(l, m, n, r, s):
        return sum(gam(b, l, s) * cur(m, n, r, b) - gam(m, l, b) * cur(b, n, r, s)
                   - gam(n, l, b) * cur(m, b, r, s) - gam(r, l, b) * cur(m, n, b, s)
                   for b in range(4))

    printed_holds, plus_fails = True, False
    for l, m, n, r, s in product(range(4), repeat=5):
        cyc = ((l, m, n), (m, n, l), (n, l, m))
        lhs = sum(cov_cur(a, b, c, r, s) for a, b, c in cyc)
        rhs = sum(tor(a, b, al) * cur(c, al, r, s)
                  for a, b, c in cyc for al in range(4))
        printed_holds &= lhs == -rhs
        plus_fails |= lhs != rhs
    return printed_holds, plus_fails


# --- small dense linear algebra over complex floats -------------------------

def mm(a, b):
    n = len(a)
    return [[sum(a[i][k] * b[k][j] for k in range(n)) for j in range(n)]
            for i in range(n)]


def inv(m):
    n = len(m)
    a = [list(map(complex, row)) + [1.0 + 0j if i == j else 0j for j in range(n)]
         for i, row in enumerate(m)]
    for col in range(n):
        pivot = max(range(col, n), key=lambda r: abs(a[r][col]))
        a[col], a[pivot] = a[pivot], a[col]
        scale = a[col][col]
        a[col] = [v / scale for v in a[col]]
        for r in range(n):
            if r != col and a[r][col] != 0:
                factor = a[r][col]
                a[r] = [v - factor * w for v, w in zip(a[r], a[col])]
    return [row[n:] for row in a]


def dag(m):
    return [[m[j][i].conjugate() for j in range(len(m))] for i in range(len(m))]


def trace(m):
    return sum(m[i][i] for i in range(len(m)))


SIGMA = ([[1, 0], [0, 1]], [[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])


def adj2(m):
    return [[m[1][1], -m[0][1]], [-m[1][0], m[0][0]]]


def dirac(m):
    out = [[0j] * 4 for _ in range(4)]
    a = adj2(m)
    for i, j in product(range(2), repeat=2):
        out[i][2 + j] = complex(m[i][j])
        out[2 + i][j] = complex(a[i][j])
    return out


def blocks(a, b):
    out = [[0j] * 4 for _ in range(4)]
    for i, j in product(range(2), repeat=2):
        out[i][j] = complex(a[i][j])
        out[2 + i][2 + j] = complex(b[i][j])
    return out


def frame_matrix(t):
    shear = mm([[1, t + 1j * t * t], [0, 1]], [[1, 0], [2 * t, 1]])
    return blocks(inv(dag(shear)), shear)


def transformation_4_16():
    root2 = 2 ** 0.5
    two = mm([[root2, 0], [0, 1 / root2]],
             [[1 / root2, -1j / root2], [-1j / root2, 1 / root2]])
    l_std = blocks(inv(dag(two)), two)
    lam = [[(trace(mm(SIGMA[a], mm(mm(two, SIGMA[b]), dag(two)))) / 2).real
            for b in range(4)] for a in range(4)]
    inv_lam = [[v.real for v in row] for row in inv([[complex(v) for v in r]
                                                     for r in lam])]

    t0, h = 0.4, 1e-5
    ss = frame_matrix(t0)
    ss_inv = inv(ss)
    gammas = [mm(mm(ss, dirac(s)), ss_inv) for s in SIGMA]
    gdown = [[[ETA[a] * v for v in row] for row in gammas[a]] for a in range(4)]
    biv = [[[[0.5 * (x - y) for x, y in zip(r1, r2)]
             for r1, r2 in zip(mm(gdown[a], gdown[b]), mm(gdown[b], gdown[a]))]
            for b in range(4)] for a in range(4)]
    biv_up = [[[[ETA[a] * ETA[b] * v for v in row] for row in biv[a][b]]
               for b in range(4)] for a in range(4)]

    def project(g):
        return [[(-trace(mm(biv[b][c], g)) / 4).real for c in range(4)]
                for b in range(4)]

    a_in = [[0, 1, -2, 0], [-1, 0, 3, 1], [2, -3, 0, -1], [0, -1, 1, 0]]
    weights = [1, 2, -1, 3]
    g_l = 3.0
    base = [[0j] * 4 for _ in range(4)]
    for b, c in product(range(4), repeat=2):
        if a_in[b][c]:
            for i, j in product(range(4), repeat=2):
                base[i][j] += (g_l / 2) * a_in[b][c] * biv_up[b][c][i][j]

    def lorentz_at(t):
        f = frame_matrix(t)
        return mm(mm(f, l_std), inv(f))

    lx = lorentz_at(t0)
    lx_inv = inv(lx)
    d_lx = [[(p - q) / (2 * h) for p, q in zip(r1, r2)]
            for r1, r2 in zip(lorentz_at(t0 + h), lorentz_at(t0 - h))]
    d_lx_inv = [[(p - q) / (2 * h) for p, q in zip(r1, r2)]
                for r1, r2 in zip(inv(lorentz_at(t0 + h)), inv(lorentz_at(t0 - h)))]

    conjugated = mm(mm(lx, base), lx_inv)
    rotated = [[v / g_l for v in row] for row in project(conjugated)]
    inhomogeneous = mm(d_lx, lx_inv)

    worst_corrected = worst_printed = 0.0
    for a in range(4):
        # Corrected 4.14: transformed derivation picks the inverse-Lorentz row
        # entry for the single varying (time) direction.
        prime = [[sum(inv_lam[a][b] * weights[b] for b in range(4)) * conjugated[i][j]
                  + inv_lam[a][0] * inhomogeneous[i][j] for j in range(4)]
                 for i in range(4)]
        measured = project(prime)
        for b, c in product(range(4), repeat=2):
            tensor = sum(inv_lam[a][e] * weights[e] for e in range(4)) * rotated[b][c]
            corr = tensor - (1 / (4 * g_l)) * inv_lam[a][0] * \
                (trace(mm(biv[b][c], inhomogeneous))).real
            prin = tensor - (1 / g_l) * (trace(mm(biv[b][c],
                                                  mm(lx, d_lx_inv))).real
                                         if a == 0 else 0.0)
            worst_corrected = max(worst_corrected, abs(measured[b][c] / g_l - corr))
            worst_printed = max(worst_printed, abs(measured[b][c] / g_l - prin))
    return worst_corrected, worst_printed


def main():
    print("id\tverdict\tdetail")
    printed_holds, plus_fails = bianchi()
    report("SR2-P50", printed_holds and plus_fails,
           "Lord 4.50 holds exactly as printed on the constant torsionful family: "
           "the cyclic covariant curvature derivative equals minus the cyclic "
           "torsion contraction, and the opposite sign fails")
    worst_corrected, worst_printed = transformation_4_16()
    report("SR2-P16", worst_corrected < 1e-7 and worst_printed > 1e-3,
           f"Lord 4.16 numerically: the corrected form agrees within "
           f"{worst_corrected:.3g} and the printed coefficient and derivative "
           f"order miss by {worst_printed:.3g} at the sampled shear point")


if __name__ == "__main__":
    main()
