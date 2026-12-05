//! model2_bound -- PROJECT gq, second model: the first breaking with numbers, and the two-body states of two
//! dark spinors with the momentum cutoff of the model, in every block of total angular momentum 0, 1 and 2,
//! for the pair of one member (+) and one member (-) and for the pair of two like members.
//!
//! WHY THIS PROGRAM EXISTS
//!   The owner requires the superfluid of pairs of spin zero.  The second model was chosen so that its forces
//!   favour that pair.  Before any sentence says so (rule: program, then verified output, then sentence), this
//!   program computes the two-body states of the model in all blocks and finds the lowest one, for a table of
//!   values of the parameters.
//!
//! THE SECOND MODEL (every symbol used by this program is defined here)
//!   The dark spinor Psi has eight components: a Dirac spinor (four components) for each of two members (+) and
//!   (-).  tau_3 = diag(1, -1) acts on the members.  Chiral basis: gamma^0 = [[0,1],[1,0]],
//!   gamma^j = [[0, s_j],[-s_j, 0]] (s_j the Pauli matrices), gammaCh = diag(-1,-1,1,1) (the chirality matrix),
//!   beta = gamma^0, alpha_j = gamma^0 gamma^j, Sigma_j = gammaCh alpha_j.
//!   Gauge group U(1)_V x U(1)_A with the generators T_V = 1 x tau_3/2 and T_A = gammaCh x tau_3/2 and the
//!   couplings g_V and g_A.  Potential (no mass term; a mass term is not invariant under U(1)_A):
//!       V2' = -2 G [ S_+ S_- - P_+ P_- ],   S_pm = psibar_pm psi_pm,   P_pm = psibar_pm i gammaCh psi_pm,
//!   psi_+ and psi_- the two members, psibar = psi^dagger beta, G > 0.
//!   UNITS: every dark spinor has a momentum |k| <= k_max (the momentum cutoff of the model); k_max = 1.
//!
//! PART 1. THE FIRST BREAKING (mean field)
//!   Both members get the mass m_star, with the gap equation
//!       1 = 4 G I(m_star),   I(m) = Int_{|k|<1} d^3k/((2 pi)^3 eps_k) = (1/(4 pi^2)) [sqrt(1+m^2) - m^2 asinh(1/m)],
//!   eps_k = sqrt(k^2 + m^2).  It has a solution m_star > 0 exactly when G > G_c = 1/(4 I(0)) = pi^2.
//!   The energy density along the direction m_+ = m_- = m (the channel S_+ + S_- in which V2' attracts) is
//!       E(m) = m^2/(2 G) - 4 Int_{|k|<1} d^3k/(2 pi)^3 eps_k   (+ a constant);  dE/dm = m [1/G - 4 I(m)].
//!   The condensate breaks U(1)_A and leaves U(1)_V.  The boson of U(1)_A gets the mass M_A = g_A f with
//!       f^2 = m_star^2 J(m_star),   J(m) = Int_{|k|<1} d^3k/((2 pi)^3 eps_k^3) = (1/(2 pi^2)) [asinh(1/m) - 1/sqrt(1+m^2)].
//!   Origin of f: the energy of the vacuum in a constant time component A_0 of the axial boson is lowered in
//!   second order by  -(1/2) M_A^2 A_0^2,  M_A^2 = g_A^2 sum_members (1/2)^2 sum_{s,s'} Int d^3k/(2 pi)^3
//!   |u_s(k)^dagger gammaCh v_s'(k)|^2/eps_k ,  with u (v) the spinors of positive (negative) energy of the Dirac
//!   Hamiltonian h(k) = alpha.k + beta m, normalised to 1;  sum_{s,s'} |u^dagger gammaCh v|^2 = 2 m^2/eps^2 (check B3),
//!   while the vector charge density gives sum |u^dagger v|^2 = 0 (no mass for the boson of U(1)_V; check B3).
//!   The program takes m_star as the input and computes G = 1/(4 I(m_star)), f and M_A.
//!
//! PART 2. THE TWO-BODY STATES
//!   A pair at rest:  sum_n Int d^3k/(2 pi)^3 psi_n(k) |k; n>,  |k; n> = particle 1 at the momentum k, particle 2
//!   at -k, in the spin state n (n = 0: spin zero, spin matrix -i s_2/sqrt2; n = 1, 2, 3: spin one, spin matrices
//!   s_a (-i s_2)/sqrt2).  Only |k| <= 1.  Only states of positive energy (no pairs of antiparticles).  Equation:
//!       (2 eps_q - E) psi_n'(q) + sum_n Int_{|k|<=1} d^3k/(2 pi)^3 U_n'n(q, k) psi_n(k) = 0 .
//!   E < 2 m_star is a bound state; E_b = 2 m_star - E is its binding energy.
//!   The forces of lowest order between the members (+) (particle 1) and (-) (particle 2), with c = (1/2)(-1/2):
//!     V2':           G vds,   vds = -2 [ <beta>_1 <beta>_2 - <beta i gammaCh>_1 <beta i gammaCh>_2 ]
//!     axial boson:   g_A^2 [ T - S_ii - p_i p_j S_ij/M_A^2 ]/(p^2 + M_A^2),   T = c <gammaCh>_1 <gammaCh>_2,
//!                    S_ij = c <Sigma_i>_1 <Sigma_j>_2   (static, unitary gauge; checks MP4 and RP4 of the programs
//!                    check_model2_pair.wls and model2_pair)
//!     vector boson:  g_V^2 [ zr - zj_ii ]/p^2,   zr = c <1>_1 <1>_2,   zj_ij = c <alpha_i>_1 <alpha_j>_2
//!                    (static, Feynman gauge: the same as the Coulomb gauge for particles on their mass shell)
//!   The axial boson is treated in two forms that agree for particles on their mass shell (|q| = |k|) and differ
//!   off it; the program gives the results of both:
//!     form A (unitary gauge): as above;
//!     form B (Feynman-'t Hooft gauge): g_A^2 [ T - S_ii ]/(p^2 + M_A^2) plus the exchange of the would-be
//!                    Goldstone boson pi of U(1)_A, whose coupling to the dark spinor follows from the mass term
//!                    -m_star [psibar_+ exp(i theta gammaCh) psi_+ + psibar_- exp(-i theta gammaCh) psi_-], pi = f theta:
//!                    -(m_star/f) pi Psibar i gammaCh tau_3 Psi.  Its static force between (+) and (-) is
//!                    -(4 m_star^2/f^2) c <beta i gammaCh>_1 <beta i gammaCh>_2/(p^2 + M_A^2).
//!                    On the mass shell, p.<Sigma>_1 = -2 i m_star <beta i gammaCh>_1 (the divergence of the axial
//!                    current), so that p_i p_j S_ij = 4 m_star^2 c <beta i gammaCh>_1 <beta i gammaCh>_2 and the two
//!                    forms agree (check C12).  For fast particles the term p_i p_j S_ij/M_A^2 of form A does not
//!                    fall off at large p, while the Goldstone term of form B does.
//!   with p = k - q, <X>_1 = u(q)^dagger X u(k) for particle 1 and <X>_2 = u(-q)^dagger X u(-k) for particle 2
//!   (spinors of positive energy; the spin indices are contracted with the spin matrices of the states).
//!   There is no exchange term for (+)(-): every force keeps each member what it is (checks MP6, RP2).
//!   LIKE PAIRS (+)(+) (and (-)(-), the same by the exchange of the members): c = +1/4, so both boson forces
//!   change sign, and V2' gives nothing (checks MP5, RP3).  The two particles are identical; only the states with
//!   L + S even exist (L orbital angular momentum, S spin), and in them the antisymmetrised kernel equals the
//!   direct kernel (check C6 tests that the exchange kernel is (-1)^(L+S+1) times the direct kernel).
//!
//! STATES.  psi_n(k) = sum_c Y^(c)_n(direction of k) phi_c(k), with the functions of the direction
//!   J = 0:  1S0: Y_0 = 1/sqrt(4 pi);   3P0: Y_a = n_a/sqrt(4 pi);
//!   J = 1 (e one of three unit vectors):  1P1: Y_0 = sqrt(3/(4 pi)) e.n;  3S1: Y_a = e_a/sqrt(4 pi);
//!         3D1: Y_a = (2 e_a - 6 n_a n.e)/sqrt(32 pi);   3P1: Y_a = sqrt(3/(8 pi)) (e x n)_a;
//!   J = 2 (S one of five symmetric traceless matrices with trace of S^2 equal to 1):
//!         1D2: Y_0 = sqrt(15/(8 pi)) n.S.n;   3P2: Y_a = sqrt(3/(4 pi)) (S.n)_a;
//!         3F2: Y_a = sqrt(25/(8 pi)) [n_a (n.S.n) - (2/5)(S.n)_a];   3D2: Y_a = sqrt(5/(4 pi)) (n x S.n)_a
//!   (names: 2S+1, the letter of L, J).  For each J the program computes the kernels between all four (for J = 0:
//!   two) channels; it checks that the forces connect no channels of different parity (-1)^L and none of
//!   different spin S (check C5), and solves the eight blocks
//!       {1S0}, {3P0}, {1P1}, {3S1, 3D1}, {3P1}, {1D2}, {3P2, 3F2}, {3D2}.
//!   Radial equation of a block:
//!       (2 eps_q - E) phi_c(q) + (1/(2 pi)^3) Int_0^1 k^2 dk sum_c' Ut_cc'(q, k) phi_c'(k) = 0,
//!       Ut_cc'(q, k) = (8 pi^2/(2J+1)) Int_-1^1 dx sum_m Y^(c,m)(q^).U(q, k).Y^(c',m)(k^),
//!   x the cosine of the angle between q and k (k along the third axis, q in the plane of the first and third).
//!
//! METHOD.  (1) For fixed lengths q, k every numerator is a polynomial in x; it is computed at the 12 zeros of the
//!   Chebyshev polynomial of degree 12 and interpolated (check C2).  (2) Contact terms: Fejer's quadrature on these
//!   points.  Boson terms: Int dx N(x)/(D - b x), D = q^2 + k^2 + M^2, b = 2 q k, with the variable
//!   y = ln(D - b x) and 48 Gauss-Legendre points in y.  (3) Momenta: N Gauss-Legendre points in u on (0, 1),
//!   k = p0 (exp(s u) - 1), s = ln(1 + 1/p0) (points dense near p0); p0 = min(0.05, Bohr momentum of the vector
//!   boson) when g_V > 0, else 0.05.  (4) The massless vector boson: its kernel has a logarithmic singularity at
//!   k = q.  It is subtracted (method of Lande):
//!       Int_0^1 dk k^2 U(q,k) phi(k) = Int_0^1 dk [k^2 U(q,k) phi(k) - c(q) (k/q) L(q,k) phi(q)]
//!                                      + c(q) [1 + ((1 - q^2)/(2q)) ln((1+q)/(1-q))] phi(q),
//!   L(q,k) = ln|(q+k)/(q-k)|, c(q) = g_V^2 N_zc(q, q, x = 1) (Int_0^1 dk (k/q) L(q,k) = 1 + ((1-q^2)/(2q))
//!   ln((1+q)/(1-q)), check C9), and at k = q the bracket has the finite limit (g_V^2/2) Int dx [N_zc(x) - N_zc(1)]/(1 - x).
//!   The subtracted function (k/q) L(q,k) vanishes like k^2 at k = 0.  (A first version subtracted (q/k) L(q,k),
//!   which tends to 2 at k = 0; the part of its integral below the smallest grid momentum was then missed, and in
//!   the block 3P2-3F2 of the like pairs this produced a spurious eigenvalue below the threshold, of about 1e-8,
//!   carried by the smallest grid momentum alone and shrinking with N.  Checks C10 and C11 now guard against such
//!   states.)  (5) With chi_c(k_i) = k_i sqrt(w_i) phi_c(k_i) the equation
//!   is the eigenvalue problem of a real symmetric matrix; all its eigenvalues are found by Householder's reduction
//!   and the QL algorithm, and the lowest one is checked by bisection with Sylvester's law of inertia (check C8).
//!
//! CHECKS printed by the program (verdict "verified" or "FAILS"):
//!   B1  I(m) and J(m) by quadrature agree with their closed forms; G_c = pi^2
//!   B2  the energy E(m) along m_+ = m_- has its minimum (scan) at the m_star of the gap equation
//!   B3  sum_{s,s'} |u^dagger gammaCh v|^2 = 2 m^2/eps^2 and sum |u^dagger v|^2 = 0 from explicit spinors
//!   C1  the functions of the direction are orthonormal
//!   C2  interpolation in x reproduces directly computed numerators
//!   C3  the kernel is real and symmetric: U_cc'(q,k) = U_c'c(k,q), imaginary parts zero
//!   C4  the kernels of slow particles (factors at rest) of 1S0 and 3S1 agree with their closed forms (divided by 4 pi)
//!           1S0: -2 G - 1/(4 f^2) - (g_A^2/2) A(M_A) - (g_V^2/4) A(0)
//!           3S1: -2 G + 1/(12 f^2) + (g_A^2/6) A(M_A) - (g_V^2/4) A(0)
//!       with A(M) = ln((D + 2qk)/(D - 2qk))/(4 q k), D = q^2 + k^2 + M^2
//!   C5  no kernel element connects channels of different parity or of different spin
//!   C6  like pairs: the exchange kernel is (-1)^(L+S+1) times the direct kernel in every block
//!   C7  hydrogen test: only the vector boson, factors at rest, kinetic energy 2 m + k^2/m: the lowest levels of
//!       1S0, 1P1, 1D2 and the second level of 1S0 are -E_Ry/n^2 (n = 1, 2, 3, 2), E_Ry = m g_V^4/(1024 pi^2),
//!       to a relative 2e-3
//!   C8  the lowest eigenvalue from the QL algorithm agrees with the one from bisection
//!   C9  the integral of (k/q) L(q,k) by quadrature agrees with its closed form
//!   C10 convergence: wherever the lowest eigenvalue of a block lies below the threshold with N = 96 or N = 128
//!       momenta, the two agree to a relative 1e-3 or an absolute 1e-9
//!   C11 no state counted as bound has more than 1 percent of its norm at the smallest grid momentum
//!   C12 on the mass shell (|q| = |k|) the numerator p_i p_j S_ij of form A equals 4 m_star^2 times the Goldstone
//!       numerator c <beta i gammaCh>_1 <beta i gammaCh>_2 of form B, in every channel pair
//!
//! BUILD AND RUN (from the folder code/rust/model2_bound):  timeout -k 10 360 cargo run --release
//! OUTPUT: reports/model2/bound_rust.tsv (quantity, value), reports/model2/bound_table_rust.tsv (the lowest
//!   eigenvalue of every block for every parameter set and both forms) and reports/model2/bound_n24_rust.tsv (the two
//!   lowest eigenvalues of every block with N = 24 momenta for m_star = 0.3, g_A = 0.5 and 2, g_V = 0 and 1, both
//!   forms, for the comparison with the Python program code/python/model2_bound.py).  Rust standard library only.

use std::fs;
use std::ops::{Add, Mul, Neg, Sub};
use std::time::Instant;

const PI: f64 = std::f64::consts::PI;

// ------------------------------------------------------------------------------------------------
// complex numbers and 4x4 matrices
// ------------------------------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
struct Cx {
    re: f64,
    im: f64,
}
const ZERO: Cx = Cx { re: 0.0, im: 0.0 };
const ONE: Cx = Cx { re: 1.0, im: 0.0 };
const IM: Cx = Cx { re: 0.0, im: 1.0 };
impl Cx {
    fn conj(self) -> Cx {
        Cx { re: self.re, im: -self.im }
    }
    fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
}
impl Add for Cx {
    type Output = Cx;
    fn add(self, o: Cx) -> Cx {
        Cx { re: self.re + o.re, im: self.im + o.im }
    }
}
impl Sub for Cx {
    type Output = Cx;
    fn sub(self, o: Cx) -> Cx {
        Cx { re: self.re - o.re, im: self.im - o.im }
    }
}
impl Mul for Cx {
    type Output = Cx;
    fn mul(self, o: Cx) -> Cx {
        Cx { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }
}
impl Mul<f64> for Cx {
    type Output = Cx;
    fn mul(self, o: f64) -> Cx {
        Cx { re: self.re * o, im: self.im * o }
    }
}
impl Neg for Cx {
    type Output = Cx;
    fn neg(self) -> Cx {
        Cx { re: -self.re, im: -self.im }
    }
}
type M2 = [[Cx; 2]; 2];
type M4 = [[Cx; 4]; 4];
type V4 = [Cx; 4];
type T2 = [[Cx; 2]; 2];
const Z4: M4 = [[ZERO; 4]; 4];

fn mmul(a: &M4, b: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for k in 0..4 {
            let x = a[i][k];
            if x.re == 0.0 && x.im == 0.0 {
                continue;
            }
            for j in 0..4 {
                c[i][j] = c[i][j] + x * b[k][j];
            }
        }
    }
    c
}
fn madd(a: &M4, b: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            c[i][j] = a[i][j] + b[i][j];
        }
    }
    c
}
fn mscale(x: Cx, a: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            c[i][j] = x * a[i][j];
        }
    }
    c
}
fn ident() -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        c[i][i] = ONE;
    }
    c
}
fn apply(a: &M4, v: &V4) -> V4 {
    let mut r = [ZERO; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i] = r[i] + a[i][j] * v[j];
        }
    }
    r
}
/// u^dagger A v
fn sandwich(u: &V4, a: &M4, v: &V4) -> Cx {
    let av = apply(a, v);
    let mut s = ZERO;
    for i in 0..4 {
        s = s + u[i].conj() * av[i];
    }
    s
}

// ------------------------------------------------------------------------------------------------
// Dirac matrices (chiral basis), spinors, spin states (as in the programs pair_spin1 and model2_pair)
// ------------------------------------------------------------------------------------------------
struct Dirac {
    g0: M4,
    gch: M4,
    al: [M4; 3],
    one: M4,
}
fn pauli() -> [M2; 3] {
    [[[ZERO, ONE], [ONE, ZERO]], [[ZERO, -IM], [IM, ZERO]], [[ONE, ZERO], [ZERO, -ONE]]]
}
fn dirac() -> Dirac {
    let sg = pauli();
    let mut g0 = Z4;
    for i in 0..2 {
        g0[i][i + 2] = ONE;
        g0[i + 2][i] = ONE;
    }
    let mut gam = [Z4; 3];
    for j in 0..3 {
        for a in 0..2 {
            for b in 0..2 {
                gam[j][a][b + 2] = sg[j][a][b];
                gam[j][a + 2][b] = -sg[j][a][b];
            }
        }
    }
    let mut gch = Z4;
    gch[0][0] = -ONE;
    gch[1][1] = -ONE;
    gch[2][2] = ONE;
    gch[3][3] = ONE;
    let al = [mmul(&g0, &gam[0]), mmul(&g0, &gam[1]), mmul(&g0, &gam[2])];
    Dirac { g0, gch, al, one: ident() }
}
fn neg3(k: [f64; 3]) -> [f64; 3] {
    [-k[0], -k[1], -k[2]]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// the Dirac Hamiltonian h(k) = alpha.k + beta m
fn hamiltonian(d: &Dirac, k: [f64; 3], m: f64) -> M4 {
    let mut h = mscale(ONE * m, &d.g0);
    for j in 0..3 {
        h = madd(&h, &mscale(ONE * k[j], &d.al[j]));
    }
    h
}
/// spinor of positive energy, momentum k, spin component t in the rest frame (0: +1/2, 1: -1/2):
/// u(k,t) = (eps + h(k)) u(0,t)/sqrt(2 eps (eps + m)),  u(0,t) = (chi_t, chi_t)/sqrt2,  u^dagger u = 1
fn spinor(d: &Dirac, k: [f64; 3], t: usize, m: f64) -> V4 {
    let eps = (dot3(k, k) + m * m).sqrt();
    let f = 1.0 / 2.0_f64.sqrt();
    let mut rest = [ZERO; 4];
    rest[t] = ONE * f;
    rest[t + 2] = ONE * f;
    let boost = madd(&mscale(ONE * eps, &d.one), &hamiltonian(d, k, m));
    let v = apply(&boost, &rest);
    let norm = 1.0 / (2.0 * eps * (eps + m)).sqrt();
    [v[0] * norm, v[1] * norm, v[2] * norm, v[3] * norm]
}
/// spinor of negative energy of h(k): v(k,t) = (eps - h(k)) v(0,t)/sqrt(2 eps (eps + m)), v(0,t) = (chi_t, -chi_t)/sqrt2
fn spinor_neg(d: &Dirac, k: [f64; 3], t: usize, m: f64) -> V4 {
    let eps = (dot3(k, k) + m * m).sqrt();
    let f = 1.0 / 2.0_f64.sqrt();
    let mut rest = [ZERO; 4];
    rest[t] = ONE * f;
    rest[t + 2] = -ONE * f;
    let boost = madd(&mscale(ONE * eps, &d.one), &mscale(-ONE, &hamiltonian(d, k, m)));
    let v = apply(&boost, &rest);
    let norm = 1.0 / (2.0 * eps * (eps + m)).sqrt();
    [v[0] * norm, v[1] * norm, v[2] * norm, v[3] * norm]
}
/// spin matrices of the four pair states: A^0 = -i s_2/sqrt2, A^a = s_a (-i s_2)/sqrt2
fn spin_states() -> [M2; 4] {
    let sg = pauli();
    let f = 1.0 / 2.0_f64.sqrt();
    let e: M2 = [[ZERO, -ONE], [ONE, ZERO]];
    let mut out = [[[ZERO; 2]; 2]; 4];
    for t in 0..2 {
        for u in 0..2 {
            out[0][t][u] = e[t][u] * f;
            for a in 0..3 {
                let mut x = ZERO;
                for r in 0..2 {
                    x = x + sg[a][t][r] * e[r][u];
                }
                out[a + 1][t][u] = x * f;
            }
        }
    }
    out
}

/// The vertices of the second model (matrices X in psi^dagger X psi).
struct Vert {
    s: M4,        // beta              (S = psibar psi)
    p: M4,        // beta i gammaCh    (P = psibar i gammaCh psi)
    at: M4,       // gammaCh           (time component of the axial current)
    asg: [M4; 3], // Sigma_j = gammaCh alpha_j (space components of the axial current)
    al: [M4; 3],  // alpha_j           (space components of the vector current)
    one: M4,      // 1                 (time component of the vector current)
}
fn vertices(d: &Dirac) -> Vert {
    let igch = mscale(IM, &d.gch);
    Vert {
        s: d.g0,
        p: mmul(&d.g0, &igch),
        at: d.gch,
        asg: [mmul(&d.gch, &d.al[0]), mmul(&d.gch, &d.al[1]), mmul(&d.gch, &d.al[2])],
        al: d.al,
        one: d.one,
    }
}

/// All factors for one pair of momenta, as 4x4 matrices over the spin states (bra n' at q, ket n at k).
struct Fac {
    vds: [[Cx; 4]; 4],
    yt: [[Cx; 4]; 4],
    ys: [[[[Cx; 3]; 3]; 4]; 4],
    yp: [[Cx; 4]; 4], // c <beta i gammaCh>_1 <beta i gammaCh>_2 (the Goldstone boson of form B)
    zr: [[Cx; 4]; 4],
    zj: [[[[Cx; 3]; 3]; 4]; 4],
}
fn table(bra: &[V4; 2], x: &M4, ket: &[V4; 2]) -> T2 {
    let mut t = [[ZERO; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            t[i][j] = sandwich(&bra[i], x, &ket[j]);
        }
    }
    t
}
/// direct term:  sum conj(A'[t][u]) A[a][b] <u_q,t|X|u_k,a> <w_q,u|Y|w_k,b>
fn direct(aq: &M2, ak: &M2, uu: &T2, ww: &T2) -> Cx {
    let mut tot = ZERO;
    for t in 0..2 {
        for u in 0..2 {
            let c = aq[t][u].conj();
            for a in 0..2 {
                for b in 0..2 {
                    tot = tot + c * ak[a][b] * uu[t][a] * ww[u][b];
                }
            }
        }
    }
    tot
}
/// exchange term:  sum conj(A'[t][u]) A[a][b] <w_q,u|X|u_k,a> <u_q,t|Y|w_k,b>
fn exchange(aq: &M2, ak: &M2, wu: &T2, uw: &T2) -> Cx {
    let mut tot = ZERO;
    for t in 0..2 {
        for u in 0..2 {
            let c = aq[t][u].conj();
            for a in 0..2 {
                for b in 0..2 {
                    tot = tot + c * ak[a][b] * wu[u][a] * uw[t][b];
                }
            }
        }
    }
    tot
}
/// The factors of a pair: particle 1 from k to q (spinors u), particle 2 from -k to -q (spinors w).
/// cc: product of the charges of the two particles under tau_3/2 (-1/4 for (+)(-), +1/4 for like pairs);
/// with_v2: include V2' (only for (+)(-)); exch: the exchange terms instead of the direct ones (check C6).
fn factors(d: &Dirac, v: &Vert, st: &[M2; 4], k: [f64; 3], q: [f64; 3], m: f64, cc: f64, with_v2: bool, exch: bool) -> Fac {
    let uk = [spinor(d, k, 0, m), spinor(d, k, 1, m)];
    let wk = [spinor(d, neg3(k), 0, m), spinor(d, neg3(k), 1, m)];
    let uq = [spinor(d, q, 0, m), spinor(d, q, 1, m)];
    let wq = [spinor(d, neg3(q), 0, m), spinor(d, neg3(q), 1, m)];
    // first table: the line of particle 1 (direct) or "particle 1 to the place of 2" (exchange)
    let t1 = |x: &M4| -> T2 { if exch { table(&wq, x, &uk) } else { table(&uq, x, &uk) } };
    let t2 = |x: &M4| -> T2 { if exch { table(&uq, x, &wk) } else { table(&wq, x, &wk) } };
    let term = |aq: &M2, ak: &M2, a: &T2, b: &T2| -> Cx { if exch { exchange(aq, ak, a, b) } else { direct(aq, ak, a, b) } };
    let (s1, s2) = (t1(&v.s), t2(&v.s));
    let (p1, p2) = (t1(&v.p), t2(&v.p));
    let (at1, at2) = (t1(&v.at), t2(&v.at));
    let as1 = [t1(&v.asg[0]), t1(&v.asg[1]), t1(&v.asg[2])];
    let as2 = [t2(&v.asg[0]), t2(&v.asg[1]), t2(&v.asg[2])];
    let (o1, o2) = (t1(&v.one), t2(&v.one));
    let al1 = [t1(&v.al[0]), t1(&v.al[1]), t1(&v.al[2])];
    let al2 = [t2(&v.al[0]), t2(&v.al[1]), t2(&v.al[2])];
    let mut out = Fac { vds: [[ZERO; 4]; 4], yt: [[ZERO; 4]; 4], ys: [[[[ZERO; 3]; 3]; 4]; 4], yp: [[ZERO; 4]; 4], zr: [[ZERO; 4]; 4], zj: [[[[ZERO; 3]; 3]; 4]; 4] };
    for nb in 0..4 {
        for na in 0..4 {
            let (aq, ak) = (&st[nb], &st[na]);
            if with_v2 {
                out.vds[nb][na] = (term(aq, ak, &s1, &s2) - term(aq, ak, &p1, &p2)) * (-2.0);
            }
            out.yt[nb][na] = term(aq, ak, &at1, &at2) * cc;
            out.yp[nb][na] = term(aq, ak, &p1, &p2) * cc;
            out.zr[nb][na] = term(aq, ak, &o1, &o2) * cc;
            for i in 0..3 {
                for j in 0..3 {
                    out.ys[nb][na][i][j] = term(aq, ak, &as1[i], &as2[j]) * cc;
                    out.zj[nb][na][i][j] = term(aq, ak, &al1[i], &al2[j]) * cc;
                }
            }
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------
// the functions of the direction
// ------------------------------------------------------------------------------------------------
const NJ: usize = 3;
const NCH: [usize; NJ] = [2, 4, 4];
const MULT: [usize; NJ] = [1, 3, 5];
const OFF: [usize; NJ] = [0, 4, 20];
const NCP: usize = 36; // channel pairs of all J together
const CH_L: [[usize; 4]; NJ] = [[0, 1, 0, 0], [1, 0, 2, 1], [2, 1, 3, 2]];
const CH_S: [[usize; 4]; NJ] = [[0, 1, 0, 0], [0, 1, 1, 1], [0, 1, 1, 1]];
const NSB: usize = 8;
const SB_J: [usize; NSB] = [0, 0, 1, 1, 1, 2, 2, 2];
const SB_CH: [&[usize]; NSB] = [&[0], &[1], &[0], &[1, 2], &[3], &[0], &[1, 2], &[3]];
const SB_NAME: [&str; NSB] = ["1S0", "3P0", "1P1", "3S1-3D1", "3P1", "1D2", "3P2-3F2", "3D2"];
/// L + S of each block (for like pairs only even values exist)
fn sb_ls(b: usize) -> usize {
    let c = SB_CH[b][0];
    CH_L[SB_J[b]][c] + CH_S[SB_J[b]][c]
}

fn five_matrices() -> [[[f64; 3]; 3]; 5] {
    let r2 = 1.0 / 2.0_f64.sqrt();
    let r6 = 1.0 / 6.0_f64.sqrt();
    [
        [[r2, 0.0, 0.0], [0.0, -r2, 0.0], [0.0, 0.0, 0.0]],
        [[-r6, 0.0, 0.0], [0.0, -r6, 0.0], [0.0, 0.0, 2.0 * r6]],
        [[0.0, r2, 0.0], [r2, 0.0, 0.0], [0.0, 0.0, 0.0]],
        [[0.0, 0.0, r2], [0.0, 0.0, 0.0], [r2, 0.0, 0.0]],
        [[0.0, 0.0, 0.0], [0.0, 0.0, r2], [0.0, r2, 0.0]],
    ]
}
fn mat_vec(s: &[[f64; 3]; 3], n: [f64; 3]) -> [f64; 3] {
    [dot3(s[0], n), dot3(s[1], n), dot3(s[2], n)]
}
/// function number c of total angular momentum j, member mm of its multiplet, at the direction n: its four
/// components over the spin states (0: spin zero; 1, 2, 3: spin one)
fn yfun(j: usize, c: usize, mm: usize, n: [f64; 3], five: &[[[f64; 3]; 3]; 5]) -> [f64; 4] {
    let fp = 4.0 * PI;
    let unit = |i: usize| -> [f64; 3] {
        let mut e = [0.0; 3];
        e[i] = 1.0;
        e
    };
    let vecf = |f: f64, v: [f64; 3]| -> [f64; 4] { [0.0, f * v[0], f * v[1], f * v[2]] };
    match (j, c) {
        (0, 0) => [1.0 / fp.sqrt(), 0.0, 0.0, 0.0],
        (0, _) => vecf(1.0 / fp.sqrt(), n),
        (1, 0) => [(3.0 / fp).sqrt() * dot3(unit(mm), n), 0.0, 0.0, 0.0],
        (1, 1) => vecf(1.0 / fp.sqrt(), unit(mm)),
        (1, 2) => {
            let e = unit(mm);
            let ne = dot3(n, e);
            vecf(1.0 / (32.0 * PI).sqrt(), [2.0 * e[0] - 6.0 * n[0] * ne, 2.0 * e[1] - 6.0 * n[1] * ne, 2.0 * e[2] - 6.0 * n[2] * ne])
        }
        (1, _) => vecf((3.0 / (8.0 * PI)).sqrt(), cross3(unit(mm), n)),
        (2, 0) => {
            let sn = mat_vec(&five[mm], n);
            [(15.0 / (8.0 * PI)).sqrt() * dot3(n, sn), 0.0, 0.0, 0.0]
        }
        (2, 1) => vecf((3.0 / fp).sqrt(), mat_vec(&five[mm], n)),
        (2, 2) => {
            let sn = mat_vec(&five[mm], n);
            let nsn = dot3(n, sn);
            vecf((25.0 / (8.0 * PI)).sqrt(), [n[0] * nsn - 0.4 * sn[0], n[1] * nsn - 0.4 * sn[1], n[2] * nsn - 0.4 * sn[2]])
        }
        _ => vecf((5.0 / fp).sqrt(), cross3(n, mat_vec(&five[mm], n))),
    }
}

// ------------------------------------------------------------------------------------------------
// quadrature, interpolation, special functions
// ------------------------------------------------------------------------------------------------
fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut xs = vec![0.0; n];
    let mut ws = vec![0.0; n];
    for i in 0..n {
        let mut x = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        let mut dp = 1.0;
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n {
                let p2 = ((2 * k - 1) as f64 * x * p1 - (k - 1) as f64 * p0) / k as f64;
                p0 = p1;
                p1 = p2;
            }
            dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            let dx = p1 / dp;
            x -= dx;
            if dx.abs() < 1e-16 {
                break;
            }
        }
        xs[i] = x;
        ws[i] = 2.0 / ((1.0 - x * x) * dp * dp);
    }
    (xs, ws)
}
const MX: usize = 12;
/// zeros of the Chebyshev polynomial of degree MX, barycentric weights, Fejer weights on (-1, 1)
fn chebyshev() -> ([f64; MX], [f64; MX], [f64; MX]) {
    let mut x = [0.0; MX];
    let mut bw = [0.0; MX];
    let mut fw = [0.0; MX];
    for s in 0..MX {
        let th = PI * (s as f64 + 0.5) / MX as f64;
        x[s] = th.cos();
        bw[s] = if s % 2 == 0 { th.sin() } else { -th.sin() };
        let mut sum = 0.0;
        for j in 1..=(MX / 2) {
            sum += (2.0 * j as f64 * th).cos() / (4.0 * (j * j) as f64 - 1.0);
        }
        fw[s] = (2.0 / MX as f64) * (1.0 - 2.0 * sum);
    }
    (x, bw, fw)
}
fn interpolate(x: f64, xs: &[f64; MX], bw: &[f64; MX], f: &[f64; MX]) -> f64 {
    let mut num = 0.0;
    let mut den = 0.0;
    for s in 0..MX {
        let d = x - xs[s];
        if d.abs() < 1e-15 {
            return f[s];
        }
        num += bw[s] * f[s] / d;
        den += bw[s] / d;
    }
    num / den
}
/// L(q, k) = ln|(q + k)/(q - k)|
fn lfun(q: f64, k: f64) -> f64 {
    ((q + k) / (q - k)).abs().ln()
}
/// Int_0^1 dk (k/q) L(q, k) = 1 + ((1 - q^2)/(2 q)) ln((1 + q)/(1 - q)),  0 < q < 1
fn sub_integral(q: f64) -> f64 {
    1.0 + (1.0 - q * q) / (2.0 * q) * ((1.0 + q) / (1.0 - q)).ln()
}

// ------------------------------------------------------------------------------------------------
// part 1: the first breaking
// ------------------------------------------------------------------------------------------------
fn i_closed(m: f64) -> f64 {
    if m == 0.0 {
        return 1.0 / (4.0 * PI * PI);
    }
    ((1.0 + m * m).sqrt() - m * m * (1.0 / m).asinh()) / (4.0 * PI * PI)
}
fn j_closed(m: f64) -> f64 {
    ((1.0 / m).asinh() - 1.0 / (1.0 + m * m).sqrt()) / (2.0 * PI * PI)
}
/// (1/(2 pi^2)) Int_0^1 k^2 g(k) dk by Gauss-Legendre with 200 points
fn radial(g: &dyn Fn(f64) -> f64) -> f64 {
    let (xs, ws) = gauss_legendre(200);
    let mut s = 0.0;
    for (x, w) in xs.iter().zip(ws.iter()) {
        let k = 0.5 * (x + 1.0);
        s += 0.5 * w * k * k * g(k);
    }
    s / (2.0 * PI * PI)
}
/// the energy density along m_+ = m_- = m, without its constant: m^2/(2G) - 4 Int d^3k/(2pi)^3 eps_k
fn energy(m: f64, g: f64, xs: &[f64], ws: &[f64]) -> f64 {
    let mut s = 0.0;
    for (x, w) in xs.iter().zip(ws.iter()) {
        let k = 0.5 * (x + 1.0);
        s += 0.5 * w * k * k * (k * k + m * m).sqrt();
    }
    m * m / (2.0 * g) - 4.0 * s / (2.0 * PI * PI)
}

// ------------------------------------------------------------------------------------------------
// part 2: numerators, kernels, matrices
// ------------------------------------------------------------------------------------------------
struct Tools {
    d: Dirac,
    v: Vert,
    st: [M2; 4],
    five: [[[f64; 3]; 3]; 5],
    cx: [f64; MX],
    bw: [f64; MX],
    fw: [f64; MX],
    gy: (Vec<f64>, Vec<f64>),
}
/// numerators of the 36 channel pairs at one x: [cp][quantity]: 0: a = T - S_ii, 1: b = p_i p_j S_ij,
/// 2: v = vds, 3: zc = zr - zj_ii, 4: gp = c <beta i gammaCh>_1 <beta i gammaCh>_2;  p = k - q (direct) or k + q (exchange)
const NQ: usize = 5;
fn contract(t: &Tools, q: f64, k: f64, x: f64, fac: &Fac, exch: bool) -> ([[f64; NQ]; NCP], f64) {
    let kv = [0.0, 0.0, k];
    let sinx = (1.0 - x * x).max(0.0).sqrt();
    let qhat = [sinx, 0.0, x];
    let qv = [q * qhat[0], 0.0, q * qhat[2]];
    let khat = [0.0, 0.0, 1.0];
    let p = if exch { [kv[0] + qv[0], kv[1] + qv[1], kv[2] + qv[2]] } else { [kv[0] - qv[0], kv[1] - qv[1], kv[2] - qv[2]] };
    let mut mat = [[[ZERO; 4]; 4]; NQ];
    for nb in 0..4 {
        for na in 0..4 {
            let mut tr_s = ZERO;
            let mut lo_s = ZERO;
            let mut tr_z = ZERO;
            for i in 0..3 {
                tr_s = tr_s + fac.ys[nb][na][i][i];
                tr_z = tr_z + fac.zj[nb][na][i][i];
                for j in 0..3 {
                    lo_s = lo_s + fac.ys[nb][na][i][j] * (p[i] * p[j]);
                }
            }
            mat[0][nb][na] = fac.yt[nb][na] - tr_s;
            mat[1][nb][na] = lo_s;
            mat[2][nb][na] = fac.vds[nb][na];
            mat[3][nb][na] = fac.zr[nb][na] - tr_z;
            mat[4][nb][na] = fac.yp[nb][na];
        }
    }
    let mut out = [[0.0; NQ]; NCP];
    let mut imag: f64 = 0.0;
    for j in 0..NJ {
        let norm = 8.0 * PI * PI / (2 * j + 1) as f64;
        for cb in 0..NCH[j] {
            for ck in 0..NCH[j] {
                let mut sum = [ZERO; NQ];
                for mm in 0..MULT[j] {
                    let yb = yfun(j, cb, mm, qhat, &t.five);
                    let yk = yfun(j, ck, mm, khat, &t.five);
                    for nb in 0..4 {
                        if yb[nb] == 0.0 {
                            continue;
                        }
                        for na in 0..4 {
                            if yk[na] == 0.0 {
                                continue;
                            }
                            let w = yb[nb] * yk[na];
                            for e in 0..NQ {
                                sum[e] = sum[e] + mat[e][nb][na] * w;
                            }
                        }
                    }
                }
                let idx = OFF[j] + cb * NCH[j] + ck;
                for e in 0..NQ {
                    out[idx][e] = sum[e].re * norm;
                    imag = imag.max((sum[e].im * norm).abs());
                }
            }
        }
    }
    (out, imag)
}
/// numerators at the MX Chebyshev points: n[cp][quantity][s]
type Num = Vec<[[f64; MX]; NQ]>;
fn numerators(t: &Tools, m: f64, q: f64, k: f64, rest: Option<&Fac>, cc: f64, with_v2: bool, exch: bool) -> (Num, f64) {
    let mut n: Num = vec![[[0.0; MX]; NQ]; NCP];
    let mut imag: f64 = 0.0;
    for s in 0..MX {
        let x = t.cx[s];
        let sinx = (1.0 - x * x).max(0.0).sqrt();
        let qv = [q * sinx, 0.0, q * x];
        let own;
        let fac = match rest {
            Some(f) => f,
            None => {
                own = factors(&t.d, &t.v, &t.st, [0.0, 0.0, k], qv, m, cc, with_v2, exch);
                &own
            }
        };
        let (c, im) = contract(t, q, k, x, fac, exch);
        imag = imag.max(im);
        for cp in 0..NCP {
            for e in 0..NQ {
                n[cp][e][s] = c[cp][e];
            }
        }
    }
    (n, imag)
}
/// Int_-1^1 dx N(x)/(D - b x), b > 0, D > b, with y = ln(D - b x) and Gauss-Legendre points in y
fn ang(t: &Tools, nv: &dyn Fn(f64) -> f64, dd: f64, bb: f64) -> f64 {
    let delta = (2.0 * bb / (dd - bb)).ln_1p();
    let mut s = 0.0;
    for (u, w) in t.gy.0.iter().zip(t.gy.1.iter()) {
        let x = 1.0 - (dd - bb) * (0.5 * delta * (u + 1.0)).exp_m1() / bb;
        s += w * nv(x);
    }
    s * delta / (2.0 * bb)
}
/// kernel pieces of one pair of grid momenta (q = k_i bra, k = k_j ket), for every channel pair
#[derive(Clone)]
struct PK {
    contact: [f64; NCP],    // Int dx N_v                  (times G)
    vecr: [f64; NCP],       // Int dx N_zc/(q^2+k^2-2qkx)  (times g_V^2), only for q != k
    n1: [f64; NCP],         // N_zc at x = 1, only for q = k
    lim: [f64; NCP],        // (1/2) Int dx (N_zc(x) - N_zc(1))/(1 - x), only for q = k
    heavy: Vec<[[f64; NCP]; 2]>, // for every M = g_A f, form A: Int dx (N_a - N_b/M^2)/(q^2+k^2+M^2-2qkx),
                                 // form B: Int dx (N_a - 4 m^2 N_gp/M^2)/(q^2+k^2+M^2-2qkx)   (times g_A^2)
}
fn pair_kernel(t: &Tools, m: f64, q: f64, k: f64, rest: Option<&Fac>, masses: &[f64], diag: bool) -> (PK, f64) {
    let (n, imag) = numerators(t, m, q, k, rest, -0.25, true, false);
    let mut pk = PK { contact: [0.0; NCP], vecr: [0.0; NCP], n1: [0.0; NCP], lim: [0.0; NCP], heavy: vec![[[0.0; NCP]; 2]; masses.len()] };
    for cp in 0..NCP {
        let mut c = 0.0;
        for s in 0..MX {
            c += t.fw[s] * n[cp][2][s];
        }
        pk.contact[cp] = c;
        let nz = n[cp][3];
        if diag {
            let n1 = interpolate(1.0, &t.cx, &t.bw, &nz);
            pk.n1[cp] = n1;
            let mut l = 0.0;
            for s in 0..MX {
                l += t.fw[s] * (nz[s] - n1) / (1.0 - t.cx[s]);
            }
            pk.lim[cp] = 0.5 * l;
        } else {
            pk.vecr[cp] = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &nz), q * q + k * k, 2.0 * q * k);
        }
        let (na, nb, ng) = (n[cp][0], n[cp][1], n[cp][4]);
        for (ig, &mm) in masses.iter().enumerate() {
            pk.heavy[ig][0][cp] = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &na) - interpolate(x, &t.cx, &t.bw, &nb) / (mm * mm), q * q + k * k + mm * mm, 2.0 * q * k);
            pk.heavy[ig][1][cp] = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &na) - 4.0 * m * m * interpolate(x, &t.cx, &t.bw, &ng) / (mm * mm), q * q + k * k + mm * mm, 2.0 * q * k);
        }
    }
    (pk, imag)
}
struct Grid {
    n: usize,
    ks: Vec<f64>,
    wk: Vec<f64>,
    sl: Vec<f64>, // sum_{j != i} w_j (k_j/q_i) L(q_i, k_j) - [1 + ((1 - q_i^2)/(2 q_i)) ln((1 + q_i)/(1 - q_i))]
    pk: Vec<PK>,  // i <= j
    imag: f64,
}
fn pidx(n: usize, i: usize, j: usize) -> usize {
    i * n - i * (i + 1) / 2 + j
}
fn make_grid(t: &Tools, m: f64, n: usize, p0: f64, rest: Option<&Fac>, masses: &[f64]) -> Grid {
    let (xs, ws) = gauss_legendre(n);
    let s = (1.0 / p0).ln_1p();
    let mut pairs: Vec<(f64, f64)> = xs
        .iter()
        .zip(ws.iter())
        .map(|(x, w)| {
            let u = 0.5 * (x + 1.0);
            (p0 * (s * u).exp_m1(), 0.5 * w * p0 * s * (s * u).exp())
        })
        .collect();
    pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let ks: Vec<f64> = pairs.iter().map(|p| p.0).collect();
    let wk: Vec<f64> = pairs.iter().map(|p| p.1).collect();
    let mut sl = vec![0.0; n];
    for i in 0..n {
        let mut sum = 0.0;
        for j in 0..n {
            if j != i {
                sum += wk[j] * (ks[j] / ks[i]) * lfun(ks[i], ks[j]);
            }
        }
        sl[i] = sum - sub_integral(ks[i]);
    }
    let mut pk = Vec::with_capacity(n * (n + 1) / 2);
    let mut imag: f64 = 0.0;
    for i in 0..n {
        for j in i..n {
            let (p, im) = pair_kernel(t, m, ks[i], ks[j], rest, masses, i == j);
            imag = imag.max(im);
            pk.push(p);
        }
    }
    Grid { n, ks, wk, sl, pk, imag }
}
/// The matrix of block b.  like = false: (+)(-) with G, g_A^2, g_V^2; like = true: the boson forces with the
/// opposite sign and no V2'.  form: 0 = A (unitary gauge), 1 = B (Feynman-'t Hooft gauge with the Goldstone boson).
/// nonrel: kinetic energy 2m + k^2/m instead of 2 eps_k.
fn matrix(gr: &Grid, b: usize, like: bool, g: f64, ga2: f64, ig: usize, form: usize, gv2: f64, m: f64, nonrel: bool) -> (Vec<f64>, usize) {
    let j = SB_J[b];
    let chs = SB_CH[b];
    let nch = chs.len();
    let size = gr.n * nch;
    let mut h = vec![0.0; size * size];
    let pref0 = 1.0 / (2.0 * PI).powi(3);
    let sgn = if like { -1.0 } else { 1.0 };
    let gg = if like { 0.0 } else { g };
    for i in 0..gr.n {
        for jj in i..gr.n {
            let p = &gr.pk[pidx(gr.n, i, jj)];
            let pref = pref0 * gr.ks[i] * gr.ks[jj] * (gr.wk[i] * gr.wk[jj]).sqrt();
            for (a, &cb) in chs.iter().enumerate() {
                for (bb, &ck) in chs.iter().enumerate() {
                    let cp = OFF[j] + cb * NCH[j] + ck;
                    let mut u = pref * (gg * p.contact[cp] + sgn * ga2 * p.heavy[ig][form][cp]);
                    if jj != i {
                        u += pref * sgn * gv2 * p.vecr[cp];
                    } else {
                        u += pref0 * sgn * gv2 * (gr.wk[i] * p.lim[cp] - p.n1[cp] * gr.sl[i]);
                    }
                    h[(i * nch + a) * size + (jj * nch + bb)] = u;
                    if jj > i {
                        h[(jj * nch + bb) * size + (i * nch + a)] = u;
                    }
                }
            }
        }
        let kin = if nonrel { 2.0 * m + gr.ks[i] * gr.ks[i] / m } else { 2.0 * (gr.ks[i] * gr.ks[i] + m * m).sqrt() };
        for c in 0..nch {
            h[(i * nch + c) * size + (i * nch + c)] += kin;
        }
    }
    (h, size)
}

// ------------------------------------------------------------------------------------------------
// eigenvalues of a real symmetric matrix: Householder reduction and QL algorithm; bisection as a check
// ------------------------------------------------------------------------------------------------
fn eigenvalues(h: &[f64], n: usize) -> Vec<f64> {
    let mut z = h.to_vec();
    let mut d = vec![0.0; n];
    let mut e = vec![0.0; n];
    for i in (1..n).rev() {
        let l = i - 1;
        let mut hh = 0.0;
        if l > 0 {
            let mut scale = 0.0;
            for k in 0..i {
                scale += z[i * n + k].abs();
            }
            if scale == 0.0 {
                e[i] = z[i * n + l];
            } else {
                for k in 0..i {
                    z[i * n + k] /= scale;
                    hh += z[i * n + k] * z[i * n + k];
                }
                let f = z[i * n + l];
                let g = if f >= 0.0 { -hh.sqrt() } else { hh.sqrt() };
                e[i] = scale * g;
                hh -= f * g;
                z[i * n + l] = f - g;
                let mut ff = 0.0;
                for jj in 0..i {
                    let mut g2 = 0.0;
                    for k in 0..=jj {
                        g2 += z[jj * n + k] * z[i * n + k];
                    }
                    for k in (jj + 1)..i {
                        g2 += z[k * n + jj] * z[i * n + k];
                    }
                    e[jj] = g2 / hh;
                    ff += e[jj] * z[i * n + jj];
                }
                let hhh = ff / (hh + hh);
                for jj in 0..i {
                    let f2 = z[i * n + jj];
                    let g3 = e[jj] - hhh * f2;
                    e[jj] = g3;
                    for k in 0..=jj {
                        z[jj * n + k] -= f2 * e[k] + g3 * z[i * n + k];
                    }
                }
            }
        } else {
            e[i] = z[i * n + l];
        }
        d[i] = hh;
    }
    for i in 0..n {
        d[i] = z[i * n + i];
    }
    // QL with implicit shifts
    for i in 1..n {
        e[i - 1] = e[i];
    }
    e[n - 1] = 0.0;
    for l in 0..n {
        let mut iter = 0;
        loop {
            let mut mm = l;
            while mm < n - 1 {
                let dd = d[mm].abs() + d[mm + 1].abs();
                if e[mm].abs() <= f64::EPSILON * dd {
                    break;
                }
                mm += 1;
            }
            if mm == l {
                break;
            }
            iter += 1;
            if iter > 60 {
                panic!("QL: too many iterations");
            }
            let mut g = (d[l + 1] - d[l]) / (2.0 * e[l]);
            let mut r = g.hypot(1.0);
            g = d[mm] - d[l] + e[l] / (g + if g >= 0.0 { r.abs() } else { -r.abs() });
            let (mut s, mut c, mut p) = (1.0, 1.0, 0.0);
            let mut i = mm as isize - 1;
            let mut early = false;
            while i >= l as isize {
                let iu = i as usize;
                let f = s * e[iu];
                let b = c * e[iu];
                r = f.hypot(g);
                e[iu + 1] = r;
                if r == 0.0 {
                    d[iu + 1] -= p;
                    e[mm] = 0.0;
                    early = true;
                    break;
                }
                s = f / r;
                c = g / r;
                g = d[iu + 1] - p;
                r = (d[iu] - g) * s + 2.0 * c * b;
                p = s * r;
                d[iu + 1] = g + p;
                g = c * r - b;
                i -= 1;
            }
            if early {
                continue;
            }
            d[l] -= p;
            e[l] = g;
            e[mm] = 0.0;
        }
    }
    d.sort_by(|a, b| a.partial_cmp(b).unwrap());
    d
}
fn count_below(h: &[f64], n: usize, e: f64) -> usize {
    let mut a = h.to_vec();
    for i in 0..n {
        a[i * n + i] -= e;
    }
    let mut neg = 0;
    for i in 0..n {
        let mut piv = a[i * n + i];
        if piv == 0.0 {
            piv = 1e-300;
        }
        if piv < 0.0 {
            neg += 1;
        }
        for j in (i + 1)..n {
            let f = a[j * n + i] / piv;
            if f != 0.0 {
                for l in (i + 1)..n {
                    a[j * n + l] -= f * a[i * n + l];
                }
            }
        }
    }
    neg
}
fn lowest_by_bisection(h: &[f64], n: usize) -> f64 {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for i in 0..n {
        let mut r = 0.0;
        for j in 0..n {
            if j != i {
                r += h[i * n + j].abs();
            }
        }
        lo = lo.min(h[i * n + i] - r);
        hi = hi.max(h[i * n + i] + r);
    }
    lo -= 1.0;
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if count_below(h, n, mid) > 0 {
            hi = mid;
        } else {
            lo = mid;
        }
        if hi - lo < 1e-13 {
            break;
        }
    }
    0.5 * (lo + hi)
}

// ------------------------------------------------------------------------------------------------
// main
// ------------------------------------------------------------------------------------------------
/// An eigenvector of h for the eigenvalue e0, by inverse iteration (elimination with pivoting), normalised to 1.
fn eigenvector(h: &[f64], n: usize, e0: f64) -> Vec<f64> {
    let shift = e0 - 1e-9 * (1.0 + e0.abs());
    let mut x = vec![1.0; n];
    for _ in 0..6 {
        let mut a = h.to_vec();
        for i in 0..n {
            a[i * n + i] -= shift;
        }
        let mut b = x.clone();
        for i in 0..n {
            let mut piv = i;
            for r in (i + 1)..n {
                if a[r * n + i].abs() > a[piv * n + i].abs() {
                    piv = r;
                }
            }
            if piv != i {
                for l in 0..n {
                    a.swap(i * n + l, piv * n + l);
                }
                b.swap(i, piv);
            }
            let d = a[i * n + i];
            for r in (i + 1)..n {
                let f = a[r * n + i] / d;
                if f != 0.0 {
                    for l in i..n {
                        a[r * n + l] -= f * a[i * n + l];
                    }
                    b[r] -= f * b[i];
                }
            }
        }
        for i in (0..n).rev() {
            let mut sum = b[i];
            for l in (i + 1)..n {
                sum -= a[i * n + l] * b[l];
            }
            b[i] = sum / a[i * n + i];
        }
        let norm = b.iter().map(|v| v * v).sum::<f64>().sqrt();
        x = b.iter().map(|v| v / norm).collect();
    }
    x
}

// ------------------------------------------------------------------------------------------------
// main
// ------------------------------------------------------------------------------------------------
const FORM_NAME: [&str; 2] = ["A", "B"];
fn main() {
    let clock = Instant::now();
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut checks: Vec<(String, String, bool)> = Vec::new();
    let put = |rows: &mut Vec<(String, String)>, name: String, x: f64| {
        rows.push((name, format!("{:.12e}", x)));
    };

    // ---------------- part 1: the first breaking ----------------
    let m_list = [0.1, 0.2, 0.3, 0.5];
    let ga_list = [0.25, 0.5, 1.0, 2.0, 4.0];
    let gv_list = [0.0, 0.5, 1.0, 2.0];
    println!("PART 1. THE FIRST BREAKING (units k_max = 1)");
    let gc = 1.0 / (4.0 * i_closed(0.0));
    let mut b1: f64 = (gc - PI * PI).abs() / (PI * PI);
    let mut b2_ok = true;
    let mut fs = Vec::new();
    let mut gs = Vec::new();
    let (gx, gw) = gauss_legendre(200);
    for &m in &m_list {
        let iq = radial(&|k: f64| 1.0 / (k * k + m * m).sqrt());
        let jq = radial(&|k: f64| 1.0 / (k * k + m * m).powf(1.5));
        b1 = b1.max((iq - i_closed(m)).abs() / i_closed(m)).max((jq - j_closed(m)).abs() / j_closed(m));
        let g = 1.0 / (4.0 * i_closed(m));
        let f = m * j_closed(m).sqrt();
        // B2: the minimum of E(m) along m_+ = m_- by a scan of 2000 points on (0, 1.5)
        let mut best = (0.0, f64::INFINITY);
        for s in 1..=2000 {
            let mm = 1.5 * s as f64 / 2000.0;
            let en = energy(mm, g, &gx, &gw);
            if en < best.1 {
                best = (mm, en);
            }
        }
        b2_ok &= (best.0 - m).abs() <= 1.5 / 2000.0;
        println!("m_star = {:<5} G = {:.6} (G/G_c = {:.6})  f = {:.6}  1/(4 f^2) = {:.4}  minimum of E(m) found by the scan at m = {:.4}", m, g, g / (PI * PI), f, 0.25 / (f * f), best.0);
        put(&mut rows, format!("m_star = {}: G", m), g);
        put(&mut rows, format!("m_star = {}: G/G_c", m), g / (PI * PI));
        put(&mut rows, format!("m_star = {}: f", m), f);
        put(&mut rows, format!("m_star = {}: 1/(4 f^2)", m), 0.25 / (f * f));
        put(&mut rows, format!("m_star = {}: minimum of E(m) by the scan", m), best.0);
        fs.push(f);
        gs.push(g);
    }
    put(&mut rows, "G_c".into(), gc);
    checks.push(("B1".into(), format!("I(m), J(m) by quadrature against the closed forms, and G_c = pi^2: largest relative deviation {:.2e}", b1), b1 < 1e-10));
    checks.push(("B2".into(), "the minimum of E(m) along m_+ = m_- lies at the m_star of the gap equation (scan step 7.5e-4), for every m_star".into(), b2_ok));

    let d = dirac();
    let v = vertices(&d);
    let st = spin_states();
    // B3
    let mut b3: f64 = 0.0;
    for &m in &m_list {
        for kk in [[0.3, -0.2, 0.5], [0.0, 0.0, 0.9], [0.7, 0.1, 0.0]] {
            let eps2 = dot3(kk, kk) + m * m;
            let mut sa = 0.0;
            let mut sv = 0.0;
            for s1 in 0..2 {
                for s2 in 0..2 {
                    let u = spinor(&d, kk, s1, m);
                    let w = spinor_neg(&d, kk, s2, m);
                    sa += sandwich(&u, &d.gch, &w).abs().powi(2);
                    sv += sandwich(&u, &d.one, &w).abs().powi(2);
                }
            }
            b3 = b3.max((sa - 2.0 * m * m / eps2).abs()).max(sv);
        }
    }
    checks.push(("B3".into(), format!("sum |u^dagger gammaCh v|^2 = 2 m^2/eps^2 and sum |u^dagger v|^2 = 0 from explicit spinors (4 masses, 3 momenta): largest deviation {:.2e}", b3), b3 < 1e-14));

    // ---------------- part 2: checks of the method ----------------
    let (cxs, bws, fws) = chebyshev();
    let t = Tools { d, v, st, five: five_matrices(), cx: cxs, bw: bws, fw: fws, gy: gauss_legendre(48) };

    // C1: orthonormality of the functions of the direction
    let mut c1: f64 = 0.0;
    {
        let (xs, ws) = gauss_legendre(24);
        for j in 0..NJ {
            for ca in 0..NCH[j] {
                for cb in 0..NCH[j] {
                    for ma in 0..MULT[j] {
                        for mb in 0..MULT[j] {
                            let mut s = 0.0;
                            for (x, w) in xs.iter().zip(ws.iter()) {
                                for a in 0..64 {
                                    let ph = 2.0 * PI * (a as f64 + 0.5) / 64.0;
                                    let sx = (1.0 - x * x).sqrt();
                                    let n = [sx * ph.cos(), sx * ph.sin(), *x];
                                    let ya = yfun(j, ca, ma, n, &t.five);
                                    let yb = yfun(j, cb, mb, n, &t.five);
                                    s += w * (2.0 * PI / 64.0) * (0..4).map(|r| ya[r] * yb[r]).sum::<f64>();
                                }
                            }
                            let want = if ca == cb && ma == mb { 1.0 } else { 0.0 };
                            c1 = c1.max((s - want).abs());
                        }
                    }
                }
            }
        }
    }
    checks.push(("C1".into(), format!("the functions of the direction are orthonormal: largest deviation {:.2e}", c1), c1 < 1e-12));

    // C2: interpolation in x
    let mut c2: f64 = 0.0;
    {
        let m = 0.3;
        for &(q, k) in &[(0.2, 0.7), (0.9, 0.35), (0.05, 0.6)] {
            let (n, _) = numerators(&t, m, q, k, None, -0.25, true, false);
            for &x in &[-0.83_f64, -0.2, 0.41, 0.97] {
                let sinx = (1.0 - x * x).sqrt();
                let fac = factors(&t.d, &t.v, &t.st, [0.0, 0.0, k], [q * sinx, 0.0, q * x], m, -0.25, true, false);
                let (c, _) = contract(&t, q, k, x, &fac, false);
                let mut big: f64 = 1e-30;
                for cp in 0..NCP {
                    for e in 0..NQ {
                        big = big.max(c[cp][e].abs());
                    }
                }
                for cp in 0..NCP {
                    for e in 0..NQ {
                        c2 = c2.max((interpolate(x, &t.cx, &t.bw, &n[cp][e]) - c[cp][e]).abs() / big);
                    }
                }
            }
        }
    }
    checks.push(("C2".into(), format!("numerators interpolated from 12 points in x against direct values (3 pairs of momenta, 4 values of x): largest relative deviation {:.2e}", c2), c2 < 1e-11));

    // C3, C5: symmetry and the absence of couplings between parities and spins (m = 0.3, a few momenta)
    let mut c3: f64 = 0.0;
    let mut c3i: f64 = 0.0;
    let mut c5: f64 = 0.0;
    {
        let m = 0.3;
        let masses = [0.07, 0.2];
        for &(q, k) in &[(0.2, 0.7), (0.9, 0.35), (0.05, 0.6), (0.5, 0.51)] {
            let (a, ia) = pair_kernel(&t, m, q, k, None, &masses, false);
            let (b, ib) = pair_kernel(&t, m, k, q, None, &masses, false);
            c3i = c3i.max(ia).max(ib);
            for j in 0..NJ {
                for cb in 0..NCH[j] {
                    for ck in 0..NCH[j] {
                        let x = OFF[j] + cb * NCH[j] + ck;
                        let y = OFF[j] + ck * NCH[j] + cb;
                        let mut vals_a = vec![a.contact[x], a.vecr[x]];
                        let mut vals_b = vec![b.contact[y], b.vecr[y]];
                        for ig in 0..2 {
                            for fm in 0..2 {
                                vals_a.push(a.heavy[ig][fm][x]);
                                vals_b.push(b.heavy[ig][fm][y]);
                            }
                        }
                        let scale = 1.0 + vals_a.iter().map(|z| z.abs()).fold(0.0, f64::max);
                        for (za, zb) in vals_a.iter().zip(vals_b.iter()) {
                            c3 = c3.max((za - zb).abs() / scale);
                        }
                        let same = (CH_L[j][cb] % 2 == CH_L[j][ck] % 2) && CH_S[j][cb] == CH_S[j][ck];
                        if !same {
                            for za in &vals_a {
                                c5 = c5.max(za.abs());
                            }
                        }
                    }
                }
            }
        }
    }
    checks.push(("C3".into(), format!("U_cc'(q,k) = U_c'c(k,q) for every piece of the kernel, both forms (largest relative deviation {:.2e}); imaginary parts at most {:.2e}", c3, c3i), c3 < 1e-12 && c3i < 1e-13));
    checks.push(("C5".into(), format!("no element connects channels of different parity or spin (both forms): largest such element {:.2e}", c5), c5 < 1e-12));

    // C4: slow particles, closed forms for 1S0 and 3S1 (divided by 4 pi), form A
    let mut c4: f64 = 0.0;
    {
        let m = 0.3;
        let g = 1.0 / (4.0 * i_closed(m));
        let f = m * j_closed(m).sqrt();
        let ga = 1.3;
        let mm = ga * f;
        let gv = 0.7;
        let restf = factors(&t.d, &t.v, &t.st, [0.0; 3], [0.0; 3], m, -0.25, true, false);
        for &(q, k) in &[(0.2, 0.7), (0.9, 0.35), (0.05, 0.6)] {
            let (pk, _) = pair_kernel(&t, m, q, k, Some(&restf), &[mm], false);
            let a = |mass: f64| {
                let dd = q * q + k * k + mass * mass;
                ((dd + 2.0 * q * k) / (dd - 2.0 * q * k)).ln() / (4.0 * q * k)
            };
            let u1s0 = (g * pk.contact[0] + ga * ga * pk.heavy[0][0][0] + gv * gv * pk.vecr[0]) / (4.0 * PI);
            let w1s0 = -2.0 * g - 0.25 / (f * f) - 0.5 * ga * ga * a(mm) - 0.25 * gv * gv * a(0.0);
            let cp = OFF[1] + NCH[1] + 1; // (3S1, 3S1)
            let u3s1 = (g * pk.contact[cp] + ga * ga * pk.heavy[0][0][cp] + gv * gv * pk.vecr[cp]) / (4.0 * PI);
            let w3s1 = -2.0 * g + 1.0 / (12.0 * f * f) + ga * ga * a(mm) / 6.0 - 0.25 * gv * gv * a(0.0);
            c4 = c4.max((u1s0 - w1s0).abs() / w1s0.abs()).max((u3s1 - w3s1).abs() / w3s1.abs());
        }
    }
    checks.push(("C4".into(), format!("slow-particle kernels of 1S0 and 3S1 (form A) against their closed forms: largest relative deviation {:.2e}", c4), c4 < 1e-10));

    // C6: like pairs, exchange kernel = (-1)^(L+S+1) times the direct kernel
    let mut c6: f64 = 0.0;
    {
        let m = 0.3;
        let mm: f64 = 0.15;
        for &(q, k) in &[(0.2, 0.7), (0.9, 0.35), (0.45, 0.5)] {
            let (nd, _) = numerators(&t, m, q, k, None, 0.25, false, false);
            let (ne, _) = numerators(&t, m, q, k, None, 0.25, false, true);
            for j in 0..NJ {
                for cb in 0..NCH[j] {
                    for ck in 0..NCH[j] {
                        let same = (CH_L[j][cb] % 2 == CH_L[j][ck] % 2) && CH_S[j][cb] == CH_S[j][ck];
                        if !same {
                            continue;
                        }
                        let cp = OFF[j] + cb * NCH[j] + ck;
                        let sign = if (CH_L[j][cb] + CH_S[j][cb]) % 2 == 0 { -1.0 } else { 1.0 };
                        let dd = q * q + k * k;
                        let pieces: [(usize, usize, f64); 3] = [(0, 1, mm), (0, 4, mm), (3, 3, 0.0)];
                        for &(e1, e2, mass) in &pieces {
                            let (da, db) = (nd[cp][e1], nd[cp][e2]);
                            let (ea, eb) = (ne[cp][e1], ne[cp][e2]);
                            let w2 = if e1 == 3 { 0.0 } else { 1.0 / (mm * mm) };
                            let dir_v = ang(&t, &|x: f64| interpolate(x, &t.cx, &t.bw, &da) - w2 * interpolate(x, &t.cx, &t.bw, &db), dd + mass * mass, 2.0 * q * k);
                            let exc_v = ang(&t, &|x: f64| interpolate(-x, &t.cx, &t.bw, &ea) - w2 * interpolate(-x, &t.cx, &t.bw, &eb), dd + mass * mass, 2.0 * q * k);
                            c6 = c6.max((exc_v - sign * dir_v).abs() / (1e-3 + dir_v.abs()));
                        }
                    }
                }
            }
        }
    }
    checks.push(("C6".into(), format!("like pairs: exchange kernel = (-1)^(L+S+1) x direct kernel in every block, for the axial boson of both forms and the vector boson (3 pairs of momenta): largest relative deviation {:.2e}", c6), c6 < 1e-10));

    // C9: the subtraction integral
    let mut c9: f64 = 0.0;
    {
        let (xs, ws) = gauss_legendre(400);
        for &q in &[0.003, 0.1, 0.5, 0.9, 0.999] {
            // Int_0^q and Int_q^1 of (k/q) L(q,k), with k = q (1 - s^2) and k = q + (1 - q) s^2 (s in (0,1))
            let mut s1 = 0.0;
            let mut s2 = 0.0;
            for (x, w) in xs.iter().zip(ws.iter()) {
                let s = 0.5 * (x + 1.0);
                let k1 = q * (1.0 - s * s);
                if k1 > 0.0 {
                    s1 += 0.5 * w * (k1 / q) * lfun(q, k1) * (2.0 * q * s);
                }
                let k2 = q + (1.0 - q) * s * s;
                s2 += 0.5 * w * (k2 / q) * lfun(q, k2) * (2.0 * (1.0 - q) * s);
            }
            let want = sub_integral(q);
            c9 = c9.max((s1 + s2 - want).abs() / want);
        }
    }
    checks.push(("C9".into(), format!("Int_0^1 (k/q) L(q,k) dk by quadrature against 1 + ((1-q^2)/(2q)) ln((1+q)/(1-q)) (5 values of q): largest relative deviation {:.2e}", c9), c9 < 1e-6));

    // C12: the on-shell identity between the two forms
    let mut c12: f64 = 0.0;
    {
        for &m in &[0.1, 0.3] {
            for &qk in &[0.05, 0.4, 0.95] {
                let (n, _) = numerators(&t, m, qk, qk, None, -0.25, true, false);
                // scale: the largest |p_i p_j S_ij| of all channel pairs and angles at this momentum
                let big = (0..NCP).map(|cp| n[cp][1].iter().map(|z| z.abs()).fold(0.0, f64::max)).fold(1e-300, f64::max);
                for cp in 0..NCP {
                    for s in 0..MX {
                        c12 = c12.max((n[cp][1][s] - 4.0 * m * m * n[cp][4][s]).abs() / big);
                    }
                }
            }
        }
    }
    checks.push(("C12".into(), format!("on the mass shell (|q| = |k|, 2 masses, 3 momenta, 12 angles) p_i p_j S_ij = 4 m_star^2 c <beta i gammaCh>_1 <beta i gammaCh>_2 in every channel pair: largest deviation relative to the largest |p_i p_j S_ij| {:.2e}", c12), c12 < 1e-12));

    // C7: hydrogen test
    let mut c7: f64 = 0.0;
    let mut c8: f64 = 0.0;
    {
        let m = 0.3;
        let gv: f64 = 1.0;
        let ery = m * gv.powi(4) / (1024.0 * PI * PI);
        let pb = m * gv * gv / (32.0 * PI);
        let restf = factors(&t.d, &t.v, &t.st, [0.0; 3], [0.0; 3], m, -0.25, true, false);
        let gr = make_grid(&t, m, 96, pb, Some(&restf), &[1.0]);
        let mut line = String::new();
        for (b, want_n) in [(0usize, 1.0f64), (2, 2.0), (5, 3.0)] {
            let (h, size) = matrix(&gr, b, false, 0.0, 0.0, 0, 0, gv * gv, m, true);
            let ev = eigenvalues(&h, size);
            let e0 = ev[0] - 2.0 * m;
            let want = -ery / (want_n * want_n);
            c7 = c7.max((e0 - want).abs() / want.abs());
            line += &format!("  {}: {:.6e} (want {:.6e})", SB_NAME[b], e0, want);
            if b == 0 {
                let e1 = ev[1] - 2.0 * m;
                c7 = c7.max((e1 + ery / 4.0).abs() / (ery / 4.0));
                line += &format!("  2S: {:.6e} (want {:.6e})", e1, -ery / 4.0);
                let eb = lowest_by_bisection(&h, size);
                c8 = c8.max((eb - ev[0]).abs());
            }
        }
        println!("C7 hydrogen test (E_Ry = {:.6e}):{}", ery, line);
        put(&mut rows, "hydrogen test: E_Ry".into(), ery);
    }
    checks.push(("C7".into(), format!("hydrogen test with the subtraction of the singularity: largest relative deviation {:.2e}", c7), c7 < 2e-3));
    println!("checks of the method done ({:.1} s)", clock.elapsed().as_secs_f64());
    for (id, what, ok) in &checks {
        println!("{:<5}{:<10}{}", id, if *ok { "verified" } else { "FAILS" }, what);
    }

    // ---------------- the table of the parameters ----------------
    println!();
    println!("PART 2. THE LOWEST EIGENVALUE MINUS 2 m_star OF EVERY BLOCK (negative: a bound state); N = 96 momenta");
    let mut table = String::from("form\tm_star\tg_A\tg_V\tpair\tblock\tlowest eigenvalue minus 2 m_star (N=96)\tthe same (N=128)\tnumber below 2 m_star (N=96)\n");
    let mut c10: f64 = 0.0;
    let mut c10_where = String::new();
    let mut c11: f64 = 0.0;
    let mut c11_where = String::new();
    let mut imag_all: f64 = 0.0;
    let mut verdicts: Vec<String> = Vec::new();
    let mut count = [[0usize; 4]; 2]; // per form: [1S0 bound and lowest, nothing bound, another block lowest, like pair bound]
    for (im_, &m) in m_list.iter().enumerate() {
        let g = gs[im_];
        let f = fs[im_];
        let masses: Vec<f64> = ga_list.iter().map(|ga| ga * f).collect();
        for &gv in &gv_list {
            let pb = m * gv * gv / (32.0 * PI);
            let p0 = if gv > 0.0 { pb.min(0.05) } else { 0.05 };
            let g96 = make_grid(&t, m, 96, p0, None, &masses);
            let g64 = make_grid(&t, m, 128, p0, None, &masses); // the finer grid of check C10
            imag_all = imag_all.max(g96.imag).max(g64.imag);
            for form in 0..2 {
                for (ig, &ga) in ga_list.iter().enumerate() {
                    let mut best: (f64, String) = (f64::INFINITY, String::new());
                    let mut e1s0 = f64::INFINITY;
                    let mut second: (f64, String) = (f64::INFINITY, String::new());
                    let mut like_bound = false;
                    let mut rms1s0 = 0.0;
                    let mut line = format!("{} m_star {:<4} g_A {:<5} g_V {:<4}|", FORM_NAME[form], m, ga, gv);
                    for like in [false, true] {
                        for b in 0..NSB {
                            if like && sb_ls(b) % 2 == 1 {
                                continue;
                            }
                            let (h, size) = matrix(&g96, b, like, g, ga * ga, ig, form, gv * gv, m, false);
                            let ev = eigenvalues(&h, size);
                            let (h64, s64) = matrix(&g64, b, like, g, ga * ga, ig, form, gv * gv, m, false);
                            let ev64 = eigenvalues(&h64, s64);
                            let e0 = ev[0] - 2.0 * m;
                            let e064 = ev64[0] - 2.0 * m;
                            let nb = ev.iter().filter(|&&x| x < 2.0 * m).count();
                            let pname = if like { "like" } else { "(+)(-)" };
                            if e0 < 0.0 || e064 < 0.0 {
                                let dev = (e0 - e064).abs();
                                if dev > 1e-9 && dev > 1e-3 * e0.abs() && dev / (1e-12 + e0.abs()) > c10 {
                                    c10 = dev / (1e-12 + e0.abs());
                                    c10_where = format!("form {} m_star {} g_A {} g_V {} {} {}: {:.6e} against {:.6e}", FORM_NAME[form], m, ga, gv, pname, SB_NAME[b], e0, e064);
                                }
                            }
                            if e0 < 0.0 {
                                let x = eigenvector(&h, size, ev[0]);
                                let nch = SB_CH[b].len();
                                let w0: f64 = (0..nch).map(|c| x[c] * x[c]).sum();
                                if w0 > c11 {
                                    c11 = w0;
                                    c11_where = format!("form {} m_star {} g_A {} g_V {} {} {}", FORM_NAME[form], m, ga, gv, pname, SB_NAME[b]);
                                }
                                if !like && b == 0 {
                                    let mut k2 = 0.0;
                                    for i in 0..g96.n {
                                        k2 += x[i] * x[i] * g96.ks[i] * g96.ks[i];
                                    }
                                    rms1s0 = k2.sqrt();
                                }
                            }
                            table += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{:.10e}\t{:.10e}\t{}\n", FORM_NAME[form], m, ga, gv, pname, SB_NAME[b], e0, e064, nb);
                            let tag = format!("{}{}", if like { "L:" } else { "" }, SB_NAME[b]);
                            line += &format!(" {} {:.3e}", tag, e0);
                            if like && e0 < 0.0 {
                                like_bound = true;
                            }
                            if !like && b == 0 {
                                e1s0 = e0;
                            } else if e0 < second.0 {
                                second = (e0, format!("{} {}", pname, SB_NAME[b]));
                            }
                            if e0 < best.0 {
                                best = (e0, format!("{} {}", pname, SB_NAME[b]));
                            }
                        }
                    }
                    let kind = if e1s0 < 0.0 && e1s0 < second.0 {
                        0
                    } else if best.0 >= 0.0 {
                        1
                    } else {
                        2
                    };
                    count[form][kind] += 1;
                    if like_bound {
                        count[form][3] += 1;
                    }
                    println!("{}", line);
                    let what = match kind {
                        0 => format!("1S0 of (+)(-) is bound and the lowest state; binding energy {:.6e} = {:.4} m_star, root mean square momentum {:.4} k_max; next lowest {} at {:.6e}", -e1s0, -e1s0 / m, rms1s0, second.1, second.0),
                        1 => "no block has a bound state".to_string(),
                        _ => format!("the lowest state is {} at {:.6e}, not 1S0 of (+)(-) ({:.6e})", best.1, best.0, e1s0),
                    };
                    verdicts.push(format!("form {} m_star {} g_A {} g_V {}: {}", FORM_NAME[form], m, ga, gv, what));
                    let tag = format!("form {}, m_star = {}, g_A = {}, g_V = {}", FORM_NAME[form], m, ga, gv);
                    put(&mut rows, format!("{}: 1S0 of (+)(-), lowest eigenvalue minus 2 m_star", tag), e1s0);
                    put(&mut rows, format!("{}: lowest eigenvalue minus 2 m_star of all other blocks of both pairs", tag), second.0);
                    rows.push((format!("{}: outcome (0 = 1S0 of (+)(-) bound and lowest, 1 = nothing bound, 2 = another block lowest)", tag), format!("{}", kind)));
                    if kind == 0 {
                        put(&mut rows, format!("{}: 1S0 of (+)(-), root mean square momentum of the bound state", tag), rms1s0);
                    }
                }
            }
        }
        println!("  (m_star = {} done, {:.1} s)", m, clock.elapsed().as_secs_f64());
    }

    // ---------------- 24 momenta, for the comparison with the Python program code/python/model2_bound.py ----------------
    let mut n24 = String::from("form\tm_star\tg_A\tg_V\tpair\tblock\tlowest eigenvalue minus 2 m_star (N=24)\tsecond eigenvalue minus 2 m_star (N=24)\n");
    {
        let im_ = 2;
        let m = m_list[im_];
        let g = gs[im_];
        let f = fs[im_];
        let gas = [0.5, 2.0];
        let masses: Vec<f64> = gas.iter().map(|ga| ga * f).collect();
        for &gv in &[0.0, 1.0] {
            let pb = m * gv * gv / (32.0 * PI);
            let p0 = if gv > 0.0 { pb.min(0.05) } else { 0.05 };
            let g24 = make_grid(&t, m, 24, p0, None, &masses);
            for form in 0..2 {
                for (ig, &ga) in gas.iter().enumerate() {
                    for like in [false, true] {
                        for b in 0..NSB {
                            if like && sb_ls(b) % 2 == 1 {
                                continue;
                            }
                            let (h, size) = matrix(&g24, b, like, g, ga * ga, ig, form, gv * gv, m, false);
                            let ev = eigenvalues(&h, size);
                            n24 += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{:.15e}\t{:.15e}\n", FORM_NAME[form], m, ga, gv, if like { "like" } else { "(+)(-)" }, SB_NAME[b], ev[0] - 2.0 * m, ev[1] - 2.0 * m);
                        }
                    }
                }
            }
        }
    }
    // C8 also on realistic matrices
    {
        let m = 0.3;
        let f = fs[2];
        let g = gs[2];
        let masses = [f];
        let gr = make_grid(&t, m, 48, 0.05, None, &masses);
        for form in 0..2 {
            for b in 0..NSB {
                let (h, size) = matrix(&gr, b, false, g, 1.0, 0, form, 0.0, m, false);
                let ev = eigenvalues(&h, size);
                let eb = lowest_by_bisection(&h, size);
                c8 = c8.max((eb - ev[0]).abs());
            }
        }
    }
    checks.push(("C8".into(), format!("lowest eigenvalue by the QL algorithm against bisection (hydrogen matrix and eight blocks of both forms with g_A = 1): largest difference {:.2e}", c8), c8 < 1e-9));
    checks.push(("C10".into(), if c10 == 0.0 { "wherever a block has an eigenvalue below the threshold, N = 96 and N = 128 agree to a relative 1e-3 or an absolute 1e-9 (both forms, all parameter sets)".to_string() } else { format!("N = 96 and N = 128 differ by a relative {:.2e} at {}", c10, c10_where) }, c10 == 0.0));
    checks.push(("C11".into(), format!("largest part of the norm of a state counted as bound at the smallest grid momentum: {:.2e} ({})", c11, c11_where), c11 < 0.01));
    checks.push(("C3b".into(), format!("imaginary parts of all numerators on all grids at most {:.2e}", imag_all), imag_all < 1e-12));

    println!();
    println!("VERDICTS");
    for vline in &verdicts {
        println!("{}", vline);
    }
    println!();
    for form in 0..2 {
        let line = format!("form {}: of {} parameter sets, 1S0 of (+)(-) bound and lowest in {}, nothing bound in {}, another block lowest in {}; like pairs bound in {}", FORM_NAME[form], count[form].iter().take(3).sum::<usize>(), count[form][0], count[form][1], count[form][2], count[form][3]);
        println!("{}", line);
        rows.push((format!("form {}: parameter sets with 1S0 of (+)(-) bound and lowest", FORM_NAME[form]), format!("{}", count[form][0])));
        rows.push((format!("form {}: parameter sets with no bound state", FORM_NAME[form]), format!("{}", count[form][1])));
        rows.push((format!("form {}: parameter sets with another block lowest", FORM_NAME[form]), format!("{}", count[form][2])));
        rows.push((format!("form {}: parameter sets with a bound like pair", FORM_NAME[form]), format!("{}", count[form][3])));
    }
    println!();
    println!("CHECKS");
    let mut all_ok = true;
    for (id, what, ok) in &checks {
        println!("{:<5}{:<10}{}", id, if *ok { "verified" } else { "FAILS" }, what);
        all_ok &= *ok;
        rows.push((format!("check {}", id), format!("{} -- {}", if *ok { "verified" } else { "FAILS" }, what)));
    }
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECKS FAIL" });
    println!("time {:.1} s", clock.elapsed().as_secs_f64());
    let mut out = String::from("quantity\tvalue\n");
    for (a, b) in &rows {
        out += &format!("{}\t{}\n", a, b);
    }
    fs::create_dir_all("../../../reports/model2").expect("folder");
    fs::write("../../../reports/model2/bound_rust.tsv", out).expect("write");
    fs::write("../../../reports/model2/bound_table_rust.tsv", table).expect("write");
    fs::write("../../../reports/model2/bound_n24_rust.tsv", n24).expect("write");
}
