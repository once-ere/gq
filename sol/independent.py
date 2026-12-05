"""Independent Clifford, exchange and static-metric checks using small exact samples."""

from fractions import Fraction as Q
from itertools import product

from pairing import report


def entries(n, f):
    return [[f(i, j) for j in range(n)] for i in range(n)]


def mm(a, b):
    return entries(len(a), lambda i, j: sum(x * y for x, y in zip(a[i], (row[j] for row in b))))


def add(a, b, scale=1):
    return entries(len(a), lambda i, j: a[i][j] + scale * b[i][j])


def mul(a, scale):
    return entries(len(a), lambda i, j: scale * a[i][j])


def trace(a):
    return sum(row[i] for i, row in enumerate(a))


def bracket(a, b):
    return add(mm(a, b), mm(b, a), -1)


def diag(a, b):
    return entries(4, lambda i, j: a[i][j] if i < 2 and j < 2 else
                   b[i-2][j-2] if i >= 2 and j >= 2 else 0)


def main():
    print("id\tverdict\tdetail")
    eye = entries(4, lambda i, j: int(i == j))
    zero = mul(eye, 0)
    sigma = [[[1, 0], [0, 1]], [[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]]
    eta = [1, -1, -1, -1]
    gu = [entries(4, lambda i, j: s[i % 2][j % 2] * (1 if i < 2 else sign)
                  if (i < 2) != (j < 2) else 0) for s, sign in zip(sigma, eta)]
    gd = [mul(g, sign) for g, sign in zip(gu, eta)]
    doubled = mul(gu[0], 2)
    report("SR-I1", mm(doubled, doubled) == mul(eye, 4) and mm(doubled, doubled) != eye,
           "Doubled time basis is independent but its Dirac anticommutator differs from the fixed metric")

    b = diag([[0, 1], [0, 0]], [[0, 0], [-1, 0]])
    u, ui = add(eye, b, 2), add(eye, b, -2)
    report("SR-I2", mm(u, ui) == eye and mm(b, b) == zero and
           add(b, mm(mm(b, ui), u), -1) == zero and add(b, mm(mm(b, ui), u)) != zero,
           "For a determinant-one shear and zero initial connection the corrected law cancels dS; the printed law doubles it")

    gd = [mm(mm(u, g), ui) for g in gd]
    gu = [mm(mm(u, g), ui) for g in gu]
    gamma2 = {(i, j): mul(bracket(gd[i], gd[j]), 0.5) for i, j in product(range(4), repeat=2)}
    gamma_ab = mul(gamma2[1, 2], 3)  # g = 3 and the only independent entry a_12 = 1
    residual = []
    wrong = []
    for i, j in product(range(4), repeat=2):
        dg = bracket(b, gd[i])
        contraction = trace(mm(dg, gu[j]))
        target = trace(mm(add(dg, bracket(gamma_ab, gd[i]), -1), gu[j])) / 4
        a_ij = (int((i, j) == (1, 2)) - int((i, j) == (2, 1))) * eta[j]
        residual.append(target - (6 * a_ij + contraction / 4))
        wrong.append(target - (3 * a_ij + contraction / 2))
    report("SR-I3", all(x == 0 for x in residual) and any(x != 0 for x in wrong),
           "Independent Clifford projection matches corrected coefficients of Lord 4.20 and rejects the printed pair")
    reconstructed = zero
    inhom = mm(b, ui)
    for i, j in product(range(4), repeat=2):
        coefficient = -trace(mm(gamma2[i, j], inhom)) / 12
        reconstructed = add(reconstructed, gamma2[i, j], coefficient * 1.5 * eta[i] * eta[j])
    report("SR-I4", reconstructed == inhom and mul(reconstructed, -4) != inhom,
           "Independent bivector reconstruction verifies the corrected inhomogeneity of Lord 4.32")

    # In the two spin space total S^2 = 3 I/2 + sigma.sigma/2; exchange supplies its independent eigenspaces.
    exchange = entries(4, lambda i, j: int(i == 2*(j % 2) + j//2))
    coupling = entries(4, lambda i, j: sum(s[i//2][j//2] * s[i % 2][j % 2] for s in sigma[1:]))
    projector = mul(add(mul(eye, 3), coupling), 0.25)
    report("SR-I5", projector == mul(add(eye, exchange), 0.5) and mm(projector, projector) == projector,
           "The rest contact equals the symmetric-spin projector; it gives zero on the antisymmetric spin vector")

    # Exact radial Ricci numerators for a metric diag(f,-1/f,-r^2,-r^2*sin(theta)^2).
    for length, r in [(Q(1), Q(4)), (Q(3, 5), Q(2)), (Q(7, 3), Q(11))]:
        f = 1 - 2*length/r
        fp, fpp = 2*length/r**2, -4*length/r**3
        if fpp/2 + fp/r or 1-f-r*fp:
            raise ArithmeticError("Static curvature sample was not vacuum")
    report("SR-I6", True, "Three exact rational radial evaluations verify the zero Ricci combinations in Schwarzschild exterior")

    # A second, constant metric-compatible family for the printed cyclic sign and spin lift.
    def rot(a, b):
        return entries(4, lambda i, j: (int(i == a and j == b) - int(i == b and j == a)) * eta[j])

    conn = [add(rot(0, 1), rot(2, 3)), add(rot(1, 2), rot(0, 3)), rot(0, 2), add(rot(1, 3), rot(0, 2))]

    def gam(a, b, c):
        return conn[b][c][a]

    def tors(a, b, c):
        return gam(a,b,c)-gam(b,a,c)

    def term(a, b, c, mu):
        return sum(gam(j,a,mu)*tors(b,c,j)-gam(b,a,j)*tors(j,c,mu)-
                   gam(c,a,j)*tors(b,j,mu)+tors(a,b,j)*tors(c,j,mu) for j in range(4))

    wrong_sign = False
    for a, b, c, mu in product(range(4), repeat=4):
        cyc = ((a,b,c), (b,c,a), (c,a,b))
        lhs = sum(bracket(conn[j], conn[i])[mu][k] for i,j,k in cyc)
        rhs = sum(term(i,j,k,mu) for i,j,k in cyc)
        if lhs != rhs:
            raise ArithmeticError("Constant torsion sample failed cyclic identity")
        wrong_sign |= lhs != -rhs
    report("SR-I7", wrong_sign, "Constant metric-compatible connection independently rejects the printed cyclic torsion sign of Lord 4.51")

    def spin_lift(vector_conn):
        out = zero
        for i, j in product(range(4), repeat=2):
            out = add(out, mm(gu[i], gu[j]), eta[i]*vector_conn[i][j]/4)
        return out

    connection_spin = [spin_lift(m) for m in conn]
    wrong_factor = False
    for a,b in product(range(4), repeat=2):
        lhs = bracket(connection_spin[a], connection_spin[b])
        lifted = spin_lift(bracket(conn[a], conn[b]))
        if lhs != lifted:
            raise ArithmeticError("Constant spin lift failed curvature identity")
        wrong_factor |= lhs != mul(lifted, 2)
    report("SR-I8", wrong_factor, "Constant connection spin lift independently checks the quarter factor and rejects the doubled curvature of Lord 4.48")


if __name__ == "__main__":
    main()
