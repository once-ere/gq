#!/usr/bin/env python3
"""
pair_spin1.py -- PROJECT gq: the forces between a member (+) and a member (-) of the dark
spinor in ALL FOUR SPIN STATES of the two particles (the state of spin zero, which is the
pair of the project, and the three states of spin one), computed with the fermion operators
themselves (second quantization).  Independent of the Wolfram program check_pair_spin1.wls
(exact algebra with projectors) and of the Rust program pair_spin1 (explicit spinors, the
isospin and the sign of the exchange term put in by hand): here no sign and no isospin
factor is put in by hand.

WHY THIS PROGRAM EXISTS.  Until 5 December 2026 the documents of the project examined only
pairs of spin zero.  A member (+) and a member (-) can also form a pair of spin one, which
no document had examined.

THE MODEL (flat space-time, units c = hbar = 1), in the "mass basis" (the field with the
ordinary mass m_star = sqrt(m_ds^2 + upsilon_star^2)); c = m_ds/m_star, s = upsilon_star/m_star:
  quartic term of V_ds:  -(G_P/2) sum_n (Psi^dagger O_n Psi)^2 ,
      O_1 = beta i gCh (x) tau_1,  O_2 = beta i gCh (x) tau_2,  O_3 = beta (c i gCh (x) tau_3 + s)
  zeugon:        density  Psi^dagger (1 (x) tau_3/2) Psi
  heavy bosons:  densities Psi^dagger Y_a Psi, currents Psi^dagger alpha_j Y_a Psi  (a = 1, 2) with
      Y_1 = (c 1 (x) tau_1 - s gCh (x) tau_2)/2,   Y_2 = (c 1 (x) tau_2 + s gCh (x) tau_1)/2 .
An 8-component index is (Dirac index, isospin index), Dirac index slower.

METHOD.  Sixteen one-particle states ("modes"): four places for the momentum (k, -k, q, -q);
member (+) or (-); spin component +1/2 or -1/2 in the rest frame of the particle.  The spinor of
a moving particle is  u(k,t) = sqrt(2 eps/(eps+m)) Lam(k) u(0,t),  Lam(k) = (1 + h(k)/eps)/2,
h(k) = alpha.k + beta m,  u(0,t) = (chi_t, chi_t)/sqrt2.  Each mode has the 8-component wave
function U = (Dirac spinor) (x) (isospin).  A two-body force
    V = (1/2) sum v[a,b,c,d] c^dagger_a c^dagger_b c_d c_c ,
    v[a,b,c,d] = sum_terms (U_a^dagger O U_c) (U_b^dagger O' U_d) ,
has, between the two-particle states |k,l> = c^dagger_k c^dagger_l |0>, the matrix element
    <i,j| V |k,l> = (1/2) ( v[i,j,k,l] - v[i,j,l,k] - v[j,i,k,l] + v[j,i,l,k] ),
which follows from the anticommutation rules alone.

THE PAIR STATES are taken from the wave functions of the Wolfram program,
    Phi_n(k) = (2 eps/(eps+m)) Lam(k) Phi_n Lam(-k)^T ,   Phi_0 = Lam(0) Sing/sqrt2  (spin zero),
    Phi_a = Lam(0) Sig_a Sing/sqrt2  (spin one, a = 1, 2, 3),   Sig_a = gCh alpha_a :
    |k; n> = sum_{i,j} [ U_i^dagger Phi_n(k) conj(U_j) ] c^dagger_i c^dagger_j |0>,
with i running over the modes "member (+), momentum k" and j over "member (-), momentum -k".

QUANTITIES (each a 4x4 matrix in the spin states n', n):
    vds  = M/G_P of the quartic term of V_ds;  zrho = density-density factor of the zeugon with the
    charges (+1/2)(-1/2);  yt = time factor T of the heavy bosons;  ys[i][j] = their space factor S_ij.

CHECKS
  J1  the four pair states are orthonormal (at rest and for moving particles)
  J2  particles at rest, 20 random masses and mixing angles: vds = -s^2 and zrho = -1/4 on the diagonal
      for all four spin states; yt = +c^2/2 for spin zero and -c^2/2 for spin one; ys[i][j] =
      -(s^2/2) delta_ij for spin zero and -(s^2/2)(delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai)
      for spin one; between spin zero and spin one only a part of ys antisymmetric in i, j
      (the checks W3, W4, W5 of the Wolfram program)
  J3  moving particles, the benchmark of the project at three pairs of momenta: all quantities agree
      with the table of the Rust program (which must have run before; the mass and the mixing angle are
      read from that table, so that both programs use exactly the same numbers)
  J4  THE SIGN OF THE FORCE OF THE HEAVY BOSONS IN STATES WITH ODD ORBITAL ANGULAR MOMENTUM.  Here the force
      is built with its dependence on the momentum that the boson carries: for the modes c -> a at the
      first vertex and d -> b at the second, with p = (momentum of c) - (momentum of a),
          v[a,b,c,d] = sum_bosons [ rho rho - j.j - (p.j)(p.j)/m_Y^2 ] / (p^2 + m_Y^2) ,
      rho = U_a^dagger Y U_c, j_i = U_a^dagger alpha_i Y U_c (and the same with b, d), the static field of a
      massive vector boson; nothing else is put in.  For two slow pairs the program verifies, at two speeds
      (momenta of 3.5e-5 and of 3.5e-3 times the mass; mass of the boson 1.5 times the unit of these momenta):
      (a) <q; n'| V |k; n> = F_n'n(k + q), where F(p) = [T - S_ii - p_i p_j S_ij/m_Y^2]/(p^2 + m_Y^2) is built
          from the factors T, S_ij of particles at rest (check J2): the boson carries the SUM of the two
          relative momenta, because it turns the member (+) into the member (-);
      (b) between the combinations |k; n; even> = (|k; n> + |-k; n>)/sqrt2 the element is F(q-k) + F(q+k), which
          is the element of a force of the strength +F acting at the distance of the two particles; between
          the combinations |k; n; odd> = (|k; n> - |-k; n>)/sqrt2 it is -[F(q-k) - F(q+k)], the element of
          a force of the strength -F: THE OPPOSITE SIGN; between an even and an odd combination it vanishes;
      (c) for comparison, the zeugon (which leaves each member what it is): its element is Z(k - q), and it
          has the same sign between even and between odd combinations.
      (|-k; n> is the pair with the member (+) at -k and the member (-) at k.  A state with even orbital
      angular momentum is made of even combinations, a state with odd orbital angular momentum of odd ones.)
      These statements hold for slow particles, and the program measures how well.  Between two even or two
      odd combinations the deviations are of second order in the speed (ten thousand times smaller at the
      hundred times smaller momenta), for the heavy bosons and for the zeugon alike: the opposite sign in the
      states with odd orbital angular momentum is exact up to that order.  The deviation of (a), and the
      element between an even and an odd combination, are of first order in the speed (a hundred times
      smaller at the hundred times smaller momenta): the force of the heavy bosons has a correction of first
      order in the speed that connects even with odd combinations.  It is not part of the force for slow
      particles that the project uses.  Between the state of spin zero and the states of spin one there is no
      force at the speeds of Part 2 either (the entries <0|n> of the table of Part 2 vanish).

  J5  moving particles (the three pairs of momenta of J3): none of the five quantities has an element
      between the state of spin zero and a state of spin one (the two currents enter through their trace and
      through their part along k + q, as in the force)

USE:    python3 code/python/pair_spin1.py      (standard library only; a few seconds)
OUTPUT: reports/pair/spin1_forces_python.tsv  (quantity, value)
"""
import math
import random
import sys
from pathlib import Path

Matrix = list[list[complex]]
Vec3 = tuple[float, float, float]


def zeros(n: int, m: int) -> Matrix:
    return [[0j] * m for _ in range(n)]


def mul(a: Matrix, b: Matrix) -> Matrix:
    n, m, p = len(a), len(b), len(b[0])
    out = zeros(n, p)
    for i in range(n):
        for k in range(m):
            x = a[i][k]
            if x != 0:
                for j in range(p):
                    out[i][j] += x * b[k][j]
    return out


def add(a: Matrix, b: Matrix, fb: complex = 1.0) -> Matrix:
    return [[a[i][j] + fb * b[i][j] for j in range(len(a[0]))] for i in range(len(a))]


def scale(x: complex, a: Matrix) -> Matrix:
    return [[x * y for y in row] for row in a]


def transpose(a: Matrix) -> Matrix:
    return [list(r) for r in zip(*a)]


def kron(a: Matrix, b: Matrix) -> Matrix:
    n, m, p, q = len(a), len(a[0]), len(b), len(b[0])
    out = zeros(n * p, m * q)
    for i in range(n):
        for j in range(m):
            for k in range(p):
                for l in range(q):
                    out[i * p + k][j * q + l] = a[i][j] * b[k][l]
    return out


def apply(a: Matrix, v: list[complex]) -> list[complex]:
    return [sum(x * y for x, y in zip(row, v)) for row in a]


# ---------------------------------------------------------------------------
# the matrices of the project (chiral basis)
# ---------------------------------------------------------------------------
S0: Matrix = [[1, 0], [0, 1]]
SIG: list[Matrix] = [[[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]]
Z2: Matrix = [[0, 0], [0, 0]]


def blocks(a: Matrix, b: Matrix, c: Matrix, d: Matrix) -> Matrix:
    return [a[0] + b[0], a[1] + b[1], c[0] + d[0], c[1] + d[1]]


G0 = blocks(Z2, S0, S0, Z2)
GAM = [blocks(Z2, sg, scale(-1, sg), Z2) for sg in SIG]
GCH: Matrix = [[-1, 0, 0, 0], [0, -1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]
I4: Matrix = [[1 if i == j else 0 for j in range(4)] for i in range(4)]
ALPHA = [mul(G0, g) for g in GAM]
SIGMA4 = [mul(GCH, a) for a in ALPHA]                 # Sig_a = diag(sigma_a, sigma_a)
C_LL = scale(1j, mul(GAM[1], G0))
SING = mul(C_LL, GCH)
LAM0 = scale(0.5, add(I4, G0))
ROOT2 = math.sqrt(2.0)
PHI_REST: list[Matrix] = [scale(1 / ROOT2, mul(LAM0, SING))] + [scale(1 / ROOT2, mul(LAM0, mul(SIGMA4[a], SING))) for a in range(3)]


def dot(a: Vec3, b: Vec3) -> float:
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def neg(p: Vec3) -> Vec3:
    return (-p[0], -p[1], -p[2])


def projector(k: Vec3, m: float) -> Matrix:
    """Lam(k) = (1 + h(k)/eps)/2, the projector on the particle states of momentum k."""
    eps = math.sqrt(dot(k, k) + m * m)
    h = scale(m, G0)
    for j in range(3):
        h = add(h, ALPHA[j], k[j])
    return scale(0.5, add(I4, h, 1 / eps))


def spinor(k: Vec3, t: int, m: float) -> list[complex]:
    """Spinor of a particle of momentum k with the spin component t (0: +1/2, 1: -1/2) in its rest frame."""
    eps = math.sqrt(dot(k, k) + m * m)
    rest = [0j] * 4
    rest[t] = rest[t + 2] = 1 / ROOT2
    return [math.sqrt(2 * eps / (eps + m)) * x for x in apply(projector(k, m), rest)]


def pair_wave(k: Vec3, n: int, m: float) -> Matrix:
    """Phi_n(k) = (2 eps/(eps+m)) Lam(k) Phi_n Lam(-k)^T ."""
    eps = math.sqrt(dot(k, k) + m * m)
    return scale(2 * eps / (eps + m), mul(projector(k, m), mul(PHI_REST[n], transpose(projector(neg(k), m)))))


class Mode:
    """One one-particle state: place of the momentum (0: k, 1: -k, 2: q, 3: -q), member (0: (+), 1: (-)), spin."""

    def __init__(self, place: int, p: Vec3, member: int, t: int, m: float) -> None:
        self.place, self.p, self.member, self.t = place, p, member, t
        self.dirac = spinor(p, t, m)
        iso = [1.0, 0.0] if member == 0 else [0.0, 1.0]
        self.wave = [self.dirac[a] * iso[i] for a in range(4) for i in range(2)]


def sandwich_table(modes: list[Mode], op: Matrix) -> Matrix:
    n = len(modes)
    out = zeros(n, n)
    for c_ in range(n):
        v = apply(op, modes[c_].wave)
        for a_ in range(n):
            out[a_][c_] = sum(x.conjugate() * y for x, y in zip(modes[a_].wave, v))
    return out


State = dict[tuple[int, int], complex]


def pair_state(modes: list[Mode], place: int, n: int, m: float, mirrored: bool = False) -> State:
    """|p; n>: the member (+) at the place `place` (momentum p), the member (-) at the place place+1 (momentum -p).
    mirrored: the member (+) at the place place+1 (momentum -p) and the member (-) at the place `place`."""
    place_plus, place_minus = (place + 1, place) if mirrored else (place, place + 1)
    first = [i for i, md in enumerate(modes) if md.place == place_plus and md.member == 0]
    second = [i for i, md in enumerate(modes) if md.place == place_minus and md.member == 1]
    phi = pair_wave(modes[first[0]].p, n, m)
    amp: State = {}
    for i in first:
        for j in second:
            amp[(i, j)] = sum(modes[i].dirac[a].conjugate() * phi[a][b] * modes[j].dirac[b].conjugate() for a in range(4) for b in range(4))
    return amp


def overlap(bra: State, ket: State) -> complex:
    return sum(x.conjugate() * ket.get(key, 0j) for key, x in bra.items())


def element(terms: list[tuple[Matrix, Matrix]], bra: State, ket: State) -> complex:
    """<bra| V |ket> from the anticommutation rules: (1/2)(v[ijkl] - v[ijlk] - v[jikl] + v[jilk])."""

    def v(a: int, b: int, c_: int, d: int) -> complex:
        return sum(ta[a][c_] * tb[b][d] for ta, tb in terms)

    total = 0j
    for (i, j), aq in bra.items():
        for (k, l), ak in ket.items():
            total += aq.conjugate() * ak * 0.5 * (v(i, j, k, l) - v(i, j, l, k) - v(j, i, k, l) + v(j, i, l, k))
    return total


class Forces:
    """All quantities for one pair of momenta."""

    def __init__(self, k: Vec3, q: Vec3, m: float, c: float, s: float) -> None:
        places = [k, neg(k), q, neg(q)]
        modes = [Mode(pl, places[pl], member, t, m) for pl in range(4) for member in (0, 1) for t in (0, 1)]
        b8 = kron(G0, S0)
        one8 = kron(I4, S0)
        v_ds = [mul(b8, scale(1j, kron(GCH, SIG[0]))), mul(b8, scale(1j, kron(GCH, SIG[1]))),
                mul(b8, add(scale(1j * c, kron(GCH, SIG[2])), scale(s, one8)))]
        t3 = kron(I4, scale(0.5, SIG[2]))
        y_a = [add(scale(c / 2, kron(I4, SIG[0])), scale(-s / 2, kron(GCH, SIG[1]))),
               add(scale(c / 2, kron(I4, SIG[1])), scale(s / 2, kron(GCH, SIG[0])))]
        al8 = [kron(a, S0) for a in ALPHA]
        tab = lambda op: sandwich_table(modes, op)
        t_vds = [tab(o) for o in v_ds]
        t_t3 = tab(t3)
        t_y = [tab(y) for y in y_a]
        t_jy = [[tab(mul(al8[i], y)) for i in range(3)] for y in y_a]
        self.kets = [pair_state(modes, 0, n, m) for n in range(4)]
        self.bras = [pair_state(modes, 2, n, m) for n in range(4)]
        rng4 = range(4)
        self.vds = [[-element([(t, t) for t in t_vds], self.bras[nb], self.kets[na]) for na in rng4] for nb in rng4]
        self.zrho = [[element([(t_t3, t_t3)], self.bras[nb], self.kets[na]) for na in rng4] for nb in rng4]
        self.yt = [[element([(t, t) for t in t_y], self.bras[nb], self.kets[na]) for na in rng4] for nb in rng4]
        self.ys = [[[[element([(t_jy[a][i], t_jy[a][j]) for a in range(2)], self.bras[nb], self.kets[na])
                      for j in range(3)] for i in range(3)] for na in rng4] for nb in rng4]


def kd(a: int, b: int) -> float:
    return 1.0 if a == b else 0.0


def combine(x: State, y: State, sign: float) -> State:
    """(x + sign y)/sqrt2 for two pair states."""
    out: State = {}
    for key, val in x.items():
        out[key] = out.get(key, 0j) + val / ROOT2
    for key, val in y.items():
        out[key] = out.get(key, 0j) + sign * val / ROOT2
    return out


def sign_check(k: Vec3, q: Vec3, m: float, c: float, s: float, m_y: float) -> tuple[float, float, float, float, float]:
    """Check J4 (see the head of the file).  Returns the largest deviations of (a), of (b) between combinations of
    the same kind, of (b) between an even and an odd combination, and of (c), each divided by the largest element
    of F(k+q) (for (c): of Z(k-q)); and for (a) the same deviation when k - q is put in the place of k + q."""
    places = [k, neg(k), q, neg(q)]
    modes = [Mode(pl, places[pl], member, t, m) for pl in range(4) for member in (0, 1) for t in (0, 1)]
    t3 = kron(I4, scale(0.5, SIG[2]))
    y_a = [add(scale(c / 2, kron(I4, SIG[0])), scale(-s / 2, kron(GCH, SIG[1]))),
           add(scale(c / 2, kron(I4, SIG[1])), scale(s / 2, kron(GCH, SIG[0])))]
    al8 = [kron(a, S0) for a in ALPHA]
    t_t3 = sandwich_table(modes, t3)
    t_y = [sandwich_table(modes, y) for y in y_a]
    t_jy = [[sandwich_table(modes, mul(al8[i], y)) for i in range(3)] for y in y_a]
    my2 = m_y * m_y

    def carried(a: int, c_: int) -> Vec3:
        return (modes[c_].p[0] - modes[a].p[0], modes[c_].p[1] - modes[a].p[1], modes[c_].p[2] - modes[a].p[2])

    def v_heavy(a: int, b: int, c_: int, d: int) -> complex:
        p = carried(a, c_)
        out = 0j
        for n in range(2):
            out += t_y[n][a][c_] * t_y[n][b][d]
            pj_a = 0j
            pj_b = 0j
            for i in range(3):
                out -= t_jy[n][i][a][c_] * t_jy[n][i][b][d]
                pj_a += p[i] * t_jy[n][i][a][c_]
                pj_b += p[i] * t_jy[n][i][b][d]
            out -= pj_a * pj_b / my2
        return out / (dot(p, p) + my2)

    def v_zeugon(a: int, b: int, c_: int, d: int) -> complex:
        p = carried(a, c_)
        x = t_t3[a][c_] * t_t3[b][d]
        return x / dot(p, p) if x != 0 else 0j

    def element_of(vfun, bra: State, ket: State) -> complex:
        total = 0j
        for (i, j), aq in bra.items():
            for (kk, l), ak in ket.items():
                total += aq.conjugate() * ak * 0.5 * (vfun(i, j, kk, l) - vfun(i, j, l, kk) - vfun(j, i, kk, l) + vfun(j, i, l, kk))
        return total

    # the factors of particles at rest, and the force F(p) built from them
    zero: Vec3 = (0.0, 0.0, 0.0)
    rest = Forces(zero, zero, m, c, s)

    def force(pv: Vec3, nb: int, na: int) -> complex:
        tr = sum(rest.ys[nb][na][i][i] for i in range(3))
        lo = sum(rest.ys[nb][na][i][j] * pv[i] * pv[j] for i in range(3) for j in range(3))
        return (rest.yt[nb][na] - tr - lo / my2) / (dot(pv, pv) + my2)

    def coulomb(pv: Vec3, nb: int, na: int) -> complex:
        return rest.zrho[nb][na] / dot(pv, pv)

    psum = (k[0] + q[0], k[1] + q[1], k[2] + q[2])
    pdif = (q[0] - k[0], q[1] - k[1], q[2] - k[2])
    rng4 = range(4)
    ket = [pair_state(modes, 0, n, m) for n in rng4]
    ket_m = [pair_state(modes, 0, n, m, mirrored=True) for n in rng4]
    bra = [pair_state(modes, 2, n, m) for n in rng4]
    bra_m = [pair_state(modes, 2, n, m, mirrored=True) for n in rng4]
    scale_f = max(abs(force(psum, nb, na)) for nb in rng4 for na in rng4)
    scale_z = max(abs(coulomb(pdif, nb, na)) for nb in rng4 for na in rng4)
    dev_a = dev_wrong = dev_same = dev_mixed = dev_c = 0.0
    for nb in rng4:
        for na in rng4:
            e = element_of(v_heavy, bra[nb], ket[na])
            dev_a = max(dev_a, abs(e - force(psum, nb, na)) / scale_f)
            dev_wrong = max(dev_wrong, abs(e - force(pdif, nb, na)) / scale_f)
            f_sum, f_dif = force(psum, nb, na), force(pdif, nb, na)
            z_sum, z_dif = coulomb(psum, nb, na), coulomb(pdif, nb, na)
            for sb in (1.0, -1.0):
                for sa in (1.0, -1.0):
                    eh = element_of(v_heavy, combine(bra[nb], bra_m[nb], sb), combine(ket[na], ket_m[na], sa))
                    ez = element_of(v_zeugon, combine(bra[nb], bra_m[nb], sb), combine(ket[na], ket_m[na], sa))
                    if sb != sa:
                        want_h, want_z = 0j, 0j
                    elif sa > 0:
                        want_h, want_z = f_dif + f_sum, z_dif + z_sum
                    else:
                        want_h, want_z = -(f_dif - f_sum), z_dif - z_sum
                    if sb == sa:
                        dev_same = max(dev_same, abs(eh - want_h) / scale_f)
                    else:
                        dev_mixed = max(dev_mixed, abs(eh - want_h) / scale_f)
                    dev_c = max(dev_c, abs(ez - want_z) / scale_z)
    return dev_a, dev_same, dev_mixed, dev_c, dev_wrong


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
    rng = random.Random(20261205)

    def record(ident: str, what: str, x: float, tol: float) -> None:
        nonlocal all_ok
        good = x < tol
        all_ok = all_ok and good
        print(f"{ident:<4} {'verified' if good else 'FAILS':<9} largest deviation {x:9.2e}   {what}")
        rows.append((f"check {ident}: largest deviation ({what})", f"{x:.3e}"))

    print("PART 1. Checks")
    # ---- J2 (and J1 at rest): particles at rest ----
    dev1 = 0.0
    dev2 = 0.0
    zero: Vec3 = (0.0, 0.0, 0.0)
    for _ in range(20):
        m = rng.uniform(0.1, 1.0)
        th = rng.uniform(0.0, math.pi / 2)
        c, s = math.cos(th), math.sin(th)
        f = Forces(zero, zero, m, c, s)
        for nb in range(4):
            for na in range(4):
                dev1 = max(dev1, abs(overlap(f.kets[nb], f.kets[na]) - kd(na, nb)))
                dev2 = max(dev2, abs(f.vds[nb][na] + s * s * kd(na, nb)), abs(f.zrho[nb][na] + 0.25 * kd(na, nb)))
                sign = 1.0 if na == 0 else -1.0
                dev2 = max(dev2, abs(f.yt[nb][na] - sign * 0.5 * c * c * kd(na, nb)))
                for i in range(3):
                    for j in range(3):
                        if na == 0 and nb == 0:
                            dev2 = max(dev2, abs(f.ys[0][0][i][j] + 0.5 * s * s * kd(i, j)))
                        elif na > 0 and nb > 0:
                            a, b = na - 1, nb - 1
                            form = -0.5 * s * s * (kd(a, b) * kd(i, j) - kd(b, i) * kd(a, j) - kd(b, j) * kd(a, i))
                            dev2 = max(dev2, abs(f.ys[nb][na][i][j] - form))
                        else:
                            dev2 = max(dev2, abs(f.ys[nb][na][i][j] + f.ys[nb][na][j][i]))

    # ---- J3: the benchmark at three pairs of momenta, against the table of the Rust program ----
    rust_path = root / "reports" / "pair" / "spin1_forces_rust.tsv"
    dev3 = float("inf")
    dev5 = float("inf")
    cases: list[tuple[Vec3, Vec3]] = [((0.1, -0.2, 0.3), (0.25, 0.15, -0.1)), ((0.0, 0.0, 0.4), (0.4, 0.0, 0.0)), ((0.3, 0.4, 0.5), (-0.6, 0.2, 0.7))]
    shown: list[str] = []
    if rust_path.exists():
        rust = read_table(rust_path)
        m, c, s = rust["m_star"], rust["cosine of the mixing angle, m_ds/m_star"], rust["sine of the mixing angle, upsilon_star/m_star"]
        dev3 = 0.0
        dev5 = 0.0
        for ic, (k, q) in enumerate(cases):
            f = Forces(k, q, m, c, s)
            pp = (k[0] + q[0], k[1] + q[1], k[2] + q[2])
            for nb in range(4):
                for na in range(4):
                    dev1 = max(dev1, abs(overlap(f.kets[nb], f.kets[na]) - kd(na, nb)), abs(overlap(f.bras[nb], f.bras[na]) - kd(na, nb)))
                    tr = sum(f.ys[nb][na][i][i] for i in range(3))
                    lo = sum(f.ys[nb][na][i][j] * pp[i] * pp[j] for i in range(3) for j in range(3))
                    tag = f"case {ic + 1} <{nb}|{na}>"
                    for qn, x in (("vds", f.vds[nb][na]), ("zrho", f.zrho[nb][na]), ("yt", f.yt[nb][na]), ("ys trace", tr), ("ys longitudinal", lo)):
                        dev3 = max(dev3, abs(x.real - rust[f"{tag} {qn} re"]), abs(x.imag - rust[f"{tag} {qn} im"]))
                        if (na == 0) != (nb == 0):
                            dev5 = max(dev5, abs(x))
                        rows.append((f"{tag} {qn} re", f"{x.real:.12e}"))
                        rows.append((f"{tag} {qn} im", f"{x.imag:.12e}"))
            shown.append(f"case {ic + 1}: k = {k}, q = {q}")
            for n in range(4):
                shown.append(f"   <{n}|{n}>: vds {f.vds[n][n].real:16.12f}  zrho {f.zrho[n][n].real:16.12f}  yt {f.yt[n][n].real:16.12f}")
    else:
        print("the table of the Rust program is not there: run the Rust program pair_spin1 first")

    # ---- J4: the sign of the force of the heavy bosons between odd combinations (slow particles) ----
    dev4 = float("inf")
    j4_lines: list[str] = []
    j4_good = False
    if rust_path.exists():
        results4 = []
        for unit in (1.0e-5, 1.0e-3):
            k_slow: Vec3 = (0.6 * unit, -0.8 * unit, 1.1 * unit)
            q_slow: Vec3 = (-0.9 * unit, 0.5 * unit, 0.7 * unit)
            res = sign_check(k_slow, q_slow, m, c, s, 1.5 * unit)
            results4.append(res)
            speed = math.sqrt(dot(k_slow, k_slow)) / m
            j4_lines.append(f"     momenta of {speed:.2e} times the mass: (a) {res[0]:.2e}   (b) same kind {res[1]:.2e}, even with odd {res[2]:.2e}   (c) {res[3]:.2e}   with F(k-q) in the place of F(k+q): {res[4]:.3f}")
            tag = f"check J4, momenta of {speed:.2e} times the mass: "
            rows.append((tag + "(a) <q|V|k> of the heavy bosons minus F(k+q), largest deviation relative to the largest element", f"{res[0]:.3e}"))
            rows.append((tag + "(a) the same with F(k-q) in the place of F(k+q) (it must be large)", f"{res[4]:.3e}"))
            rows.append((tag + "(b) heavy bosons between two even or two odd combinations, largest relative deviation", f"{res[1]:.3e}"))
            rows.append((tag + "(b) heavy bosons between an even and an odd combination, largest relative size", f"{res[2]:.3e}"))
            rows.append((tag + "(c) zeugon between even and odd combinations, largest relative deviation", f"{res[3]:.3e}"))
        slow, fast = results4
        dev4 = max(slow[0], slow[1], slow[2], slow[3])
        # at the hundred times larger momenta a deviation of first order in the speed is a hundred times larger,
        # one of second order ten thousand times
        ratios = [fast[i] / slow[i] for i in (0, 1, 2, 3)]
        j4_good = (50.0 < ratios[0] < 200.0 and 5.0e3 < ratios[1] < 2.0e4 and 50.0 < ratios[2] < 200.0 and 5.0e3 < ratios[3] < 2.0e4
                   and slow[4] > 0.1 and fast[4] > 0.1 and max(fast[:4]) < 1e-3)
        j4_lines.append(f"     ratios of the two rows: (a) {ratios[0]:.1f}   (b) same kind {ratios[1]:.0f}, even with odd {ratios[2]:.1f}   (c) {ratios[3]:.0f}   (100: first order in the speed; 10000: second order)")
        rows.append(("check J4: ratio of the deviations (a) at the two speeds (100: first order in the speed)", f"{ratios[0]:.3e}"))
        rows.append(("check J4: ratio of the deviations (b), two even or two odd combinations, at the two speeds (10000: second order in the speed)", f"{ratios[1]:.3e}"))
        rows.append(("check J4: ratio of the sizes (b), even with odd, at the two speeds (100: first order)", f"{ratios[2]:.3e}"))
        rows.append(("check J4: ratio of the deviations (c), zeugon, at the two speeds (10000: second order)", f"{ratios[3]:.3e}"))

    record("J1", "the four pair states are orthonormal (at rest and for moving particles)", dev1, 1e-12)
    record("J2", "particles at rest: V_ds -s^2 and zeugon -1/4 in all four spin states; heavy bosons T = +c^2/2 (spin zero), -c^2/2 (spin one), S_ij as in check W5", dev2, 1e-12)
    record("J3", "moving particles, benchmark, three pairs of momenta, 4x4 spin states, five quantities: difference from the Rust program", dev3, 1e-10)
    record("J4", "slow particles, heavy bosons with the momentum they carry: <q|V|k> = F(k+q); between even combinations the force +F, between odd combinations the force -F (the opposite sign); the zeugon has the same sign in both (deviation at the lower speed)", dev4, 1e-5)
    record("J5", "moving particles, three pairs of momenta: largest element of the five quantities between the state of spin zero and a state of spin one", dev5, 1e-12)
    for line in j4_lines:
        print(line)
    print(f"     J4: the deviations between combinations of the same kind are of second order in the speed, the others of first order, and F(k-q) in the place of F(k+q) fails at both speeds: {'yes' if j4_good else 'NO'}")
    all_ok = all_ok and j4_good
    rows.append(("check J4: orders in the speed as stated, and the formula with k - q fails (1 = yes)", f"{1 if j4_good else 0}"))
    print()
    print("PART 2. The benchmark of the project at three pairs of momenta (to be compared with the output of the Rust program)")
    for line in shown:
        print(line)

    out = root / "reports" / "pair"
    out.mkdir(parents=True, exist_ok=True)
    with open(out / "spin1_forces_python.tsv", "w") as fh:
        fh.write("quantity\tvalue\n")
        for a, b in rows:
            fh.write(f"{a}\t{b}\n")
        fh.write(f"all checks pass (1 = yes)\t{1 if all_ok else 0}\n")
    print()
    print("written reports/pair/spin1_forces_python.tsv")
    print("ALL CHECKS VERIFIED" if all_ok else "SOME CHECK FAILS")
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
