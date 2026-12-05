//! pair_cutoff -- PROJECT gq: one member (+) and one member (-) of the dark spinor, with the momentum
//! cutoff of the model in place of a hard core, and with the forces for particles of any speed.
//!
//! WHY THIS PROGRAM EXISTS.  The program pair_bound treats the two particles as slow and lets a hard core of a
//! chosen radius stand for the cutoff of the model.  It finds that the order of the states depends on that
//! radius: for a core below about 1.4/k_max a state with orbital angular momentum one (3P0) is bound by the
//! tensor force of the heavy bosons alone, with an energy of the order of the mass.  A hard core is not part of
//! the model.  What the model has is a limit k_max on the momentum of every dark spinor.  This program uses that
//! limit itself, and the particles may be fast.
//!
//! THE EQUATION.  A pair at rest is  sum_n Int d^3k/(2 pi)^3 psi_n(k) |k; n> , where |k; n> has the member (+)
//! at the momentum k and the member (-) at -k, in the spin state n (n = 0: spin zero; n = 1, 2, 3: spin one,
//! the three components of the spin vector; the states are those of the programs pair_spin1).  Only momenta
//! |k| <= k_max = 1 occur.  With eps_k = sqrt(k^2 + m_star^2):
//!     (2 eps_q - E) psi_n'(q) + sum_n Int_{|k| <= k_max} d^3k/(2 pi)^3 U_n'n(q, k) psi_n(k) = 0 ,
//! where U_n'n(q, k) = <q; n'| V |k; n> (without the factor of the volume) for the forces of the lowest order:
//!     the term of fourth order of the potential:  G_P x vds                     (acts at a point),
//!     the two heavy bosons:  g_I^2 [ T - S_ii - p_i p_j S_ij/m_Y^2 ]/(p^2 + m_Y^2),   p = k + q ,
//!     the zeugon:            g_I^2 [ zrho - zj_ii + p_i p_j zj_ij/p^2 ]/p^2,          p = k - q   (not in part A),
//! with the factors vds, T (= yt), S_ij (= ys), zrho, zj computed here from the spinors of particles of any
//! momentum (vds, zrho, yt, ys exactly as in the program pair_spin1; zj_ij is the product of the two currents
//! of the zeugon, with the charges (+1/2)(-1/2)).  Only states of positive energy are kept (no pairs of
//! antiparticles).  E < 2 m_star is a bound state with the binding energy E_b = 2 m_star - E.
//!
//! STATES.  psi_n(k) = sum_c Y^(c)_n(direction of k) phi_c(k), with the functions of the direction
//!   total angular momentum 0:  1S0: Y_0 = 1/sqrt(4 pi);   3P0: Y_a = n_a/sqrt(4 pi);
//!   total angular momentum 1 (e: one of three constant unit vectors):
//!       1P1: Y_0 = sqrt(3/(4 pi)) e.n;   3S1: Y_a = e_a/sqrt(4 pi);
//!       3D1: Y_a = (2 e_a - 6 n_a n.e)/sqrt(32 pi);   3P1: Y_a = sqrt(3/(8 pi)) (e x n)_a;
//!   total angular momentum 2 (S: one of five constant symmetric traceless matrices with trace of S^2 equal to 1):
//!       1D2: Y_0 = sqrt(15/(8 pi)) n.S.n;   3P2: Y_a = sqrt(3/(4 pi)) (S.n)_a;
//!       3F2: Y_a = sqrt(25/(8 pi)) [n_a (n.S.n) - (2/5)(S.n)_a];   3D2: Y_a = sqrt(5/(4 pi)) (n x S.n)_a
//! (names as in spectroscopy: 2 x spin + 1, letter for the orbital angular momentum, total angular momentum).
//! The total angular momentum and the division into spin zero and spin one are exact; within spin one the
//! states of one total angular momentum are coupled, so the equation is solved for the blocks
//!     {1S0}, {3P0}, {1P1}, {3S1, 3D1, 3P1}, {1D2}, {3P2, 3F2, 3D2}.
//! For a block the radial equation is
//!     (2 eps_q - E) phi_c'(q) + (1/(2 pi)^3) Int_0^k_max k^2 dk sum_c Ut_c'c(q, k) phi_c(k) = 0 ,
//!     Ut_c'c(q, k) = (8 pi^2/(2J+1)) Int_-1^1 dx sum_m Y^(c',m)(q^).U(q, k).Y^(c,m)(k^) ,
//! x the cosine of the angle between q and k (the sum over the 2J+1 functions of a multiplet is a scalar, so
//! it depends on x only; k is put along the third axis and q into the plane of the first and third).
//!
//! METHOD.  (1) For fixed lengths q and k every numerator above is a polynomial in x.  It is computed at 12
//! values of x (the zeros of the Chebyshev polynomial of degree 12) and interpolated; the program tests the
//! interpolation at other values of x.  (2) The integral over x of the term of fourth order is done with the
//! weights of Fejer for these 12 points.  For the heavy bosons the variable y = ln(q^2 + k^2 + 2 q k x + m_Y^2)
//! is used, which removes the sharp peak of the denominator; Gauss-Legendre quadrature with 48 points in y.
//! (3) The momenta are the N points of the Gauss-Legendre quadrature on (0, k_max); with
//! chi_c(k_i) = k_i sqrt(w_i) phi_c(k_i) the equation is the eigenvalue problem of a real symmetric matrix.
//! Its lowest eigenvalue is found by bisection: the number of eigenvalues below a trial value is the number of
//! negative pivots of the elimination (Sylvester's law of inertia).
//!
//! PART A (this version): THE FORCES OF SHORT RANGE ALONE, that is, without the zeugon.
//!   three treatments are printed side by side:
//!     "any speed":      the factors from the spinors at the momenta q, k; kinetic energy 2 eps_k   (the model)
//!     "slow, rel.":     the factors of particles at rest (the forces of the program pair_bound, in momentum
//!                       space), kinetic energy 2 eps_k
//!     "slow, nonrel.":  the same factors, kinetic energy 2 m_star + k^2/m_star
//!
//! CHECKS printed by the program:
//!   C1  the functions of the direction are orthonormal (quadrature over the sphere)
//!   C2  the numerators are polynomials in x: the interpolation from 12 points reproduces directly computed
//!       values at other x (to 1e-11 of the largest value)
//!   C3  the matrix of the equation is real and symmetric (largest imaginary part; largest asymmetry)
//!   C4  the slow-particle kernels of 1S0 and 3P0 agree with their closed forms
//!           1S0:  (g_I^2/2)(1 + s^2) A0 + 1/(2 f^2) - G_P s^2
//!           3P0: -(g_I^2/2)[ (s^2 - c^2) A1 + (s^2/m_Y^2)(2 q k A0 - (q^2 + k^2) A1) ]
//!       with A0 = ln((D + 2qk)/(D - 2qk))/(4qk), A1 = (D/(2qk)) A0 - 1/(2qk), D = q^2 + k^2 + m_Y^2
//!   C5  no element connects the block of spin zero with the block of spin one of the same total angular momentum
//!   C6  the lowest eigenvalue of a bound state does not change by more than 1e-6 when N goes from 64 to 96
//!   C7  the factors computed here agree with the table of the program pair_spin1 for moving particles (three
//!       pairs of momenta, 4 x 4 spin states, five quantities), to 1e-12
//!   C8  for a large mass the numerators for particles of any speed go over into those for slow particles: the
//!       difference falls like 1/m^2 between two states of the same orbital parity (it is four times smaller
//!       when the mass is doubled) and like 1/m between an even and an odd state (two times smaller)
//!
//! RUN (from the folder code/rust/pair_cutoff):  cargo run --release
//! OUTPUT: reports/pair/cutoff_rust.tsv (quantity, value); reports/pair/cutoff_kernel_rust.tsv (kernel values at a
//! few momenta, for the comparison with the other programs).  The program uses the Rust standard library only.

use std::fs;
use std::io::Write;
use std::ops::{Add, Mul, Neg, Sub};

const PI: f64 = std::f64::consts::PI;

// ----------------------------------------------------------------------------------------
// complex numbers and 4x4 matrices
// ----------------------------------------------------------------------------------------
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
const Z4: M4 = [[ZERO; 4]; 4];

fn mmul(a: &M4, b: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            let mut s = ZERO;
            for k in 0..4 {
                s = s + a[i][k] * b[k][j];
            }
            c[i][j] = s;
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
    let mut o = [ZERO; 4];
    for i in 0..4 {
        let mut s = ZERO;
        for j in 0..4 {
            s = s + a[i][j] * v[j];
        }
        o[i] = s;
    }
    o
}
fn sandwich(u: &V4, a: &M4, v: &V4) -> Cx {
    let mut s = ZERO;
    for i in 0..4 {
        for j in 0..4 {
            s = s + u[i].conj() * a[i][j] * v[j];
        }
    }
    s
}

// ----------------------------------------------------------------------------------------
// the Dirac matrices of the project (chiral basis), spinors, spin states: as in the program pair_spin1
// ----------------------------------------------------------------------------------------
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
/// the spinor of a particle of momentum k whose spin component in its rest frame is t (0: +1/2, 1: -1/2):
/// u(k,t) = (eps + m + alpha.k) u(0,t)/sqrt(2 eps (eps + m)),  u(0,t) = (chi_t, chi_t)/sqrt2
fn spinor(d: &Dirac, k: [f64; 3], t: usize, m: f64) -> V4 {
    let eps = (dot3(k, k) + m * m).sqrt();
    let f = 1.0 / 2.0_f64.sqrt();
    let mut rest = [ZERO; 4];
    rest[t] = ONE * f;
    rest[t + 2] = ONE * f;
    let mut boost = madd(&mscale(ONE * eps, &d.one), &mscale(ONE * m, &d.g0));
    for j in 0..3 {
        boost = madd(&boost, &mscale(ONE * k[j], &d.al[j]));
    }
    let v = apply(&boost, &rest);
    let norm = 1.0 / (2.0 * eps * (eps + m)).sqrt();
    [v[0] * norm, v[1] * norm, v[2] * norm, v[3] * norm]
}
/// the spin coefficients A^n of the four pair states: A^0 = -i sigma_2/sqrt2, A^a = -sigma_a i sigma_2/sqrt2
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

/// The vertices of the model (mass basis), built once.
struct Vertices {
    vp: M4,       // V_ds on the member (+): beta (s + i c gCh)
    vm: M4,       // V_ds on the member (-): beta (s - i c gCh)
    vx: M4,       // V_ds, the two densities that turn one member into the other: beta i gCh
    v_mp: M4,     // heavy bosons, "(-) from (+)": (c - i s gCh)/2
    v_pm: M4,     // heavy bosons, "(+) from (-)": (c + i s gCh)/2
    av_mp: [M4; 3], // alpha_i times v_mp
    av_pm: [M4; 3], // alpha_i times v_pm
}
fn vertices(d: &Dirac, c: f64, s: f64) -> Vertices {
    let ig = mscale(IM, &d.gch);
    let vp = mmul(&d.g0, &madd(&mscale(ONE * s, &d.one), &mscale(ONE * c, &ig)));
    let vm = mmul(&d.g0, &madd(&mscale(ONE * s, &d.one), &mscale(ONE * (-c), &ig)));
    let vx = mmul(&d.g0, &ig);
    let v_mp = madd(&mscale(ONE * (c / 2.0), &d.one), &mscale(IM * (-s / 2.0), &d.gch));
    let v_pm = madd(&mscale(ONE * (c / 2.0), &d.one), &mscale(IM * (s / 2.0), &d.gch));
    let av_mp = [mmul(&d.al[0], &v_mp), mmul(&d.al[1], &v_mp), mmul(&d.al[2], &v_mp)];
    let av_pm = [mmul(&d.al[0], &v_pm), mmul(&d.al[1], &v_pm), mmul(&d.al[2], &v_pm)];
    Vertices { vp, vm, vx, v_mp, v_pm, av_mp, av_pm }
}

/// All factors for one pair of momenta: 4x4 matrices in the spin states (bra n' at the momentum q, ket n at k).
struct Factors {
    vds: [[Cx; 4]; 4],
    zrho: [[Cx; 4]; 4],
    zj: [[[[Cx; 3]; 3]; 4]; 4],
    yt: [[Cx; 4]; 4],
    ys: [[[[Cx; 3]; 3]; 4]; 4],
}
type T2 = [[Cx; 2]; 2];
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
            for a in 0..2 {
                for b in 0..2 {
                    tot = tot + aq[t][u].conj() * ak[a][b] * uu[t][a] * ww[u][b];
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
            for a in 0..2 {
                for b in 0..2 {
                    tot = tot + aq[t][u].conj() * ak[a][b] * wu[u][a] * uw[t][b];
                }
            }
        }
    }
    tot
}
fn factors(d: &Dirac, v: &Vertices, st: &[M2; 4], k: [f64; 3], q: [f64; 3], m: f64) -> Factors {
    // u: the member (+), momentum k or q;  w: the member (-), momentum -k or -q
    let uk = [spinor(d, k, 0, m), spinor(d, k, 1, m)];
    let wk = [spinor(d, neg3(k), 0, m), spinor(d, neg3(k), 1, m)];
    let uq = [spinor(d, q, 0, m), spinor(d, q, 1, m)];
    let wq = [spinor(d, neg3(q), 0, m), spinor(d, neg3(q), 1, m)];
    let uu_vp = table(&uq, &v.vp, &uk);
    let ww_vm = table(&wq, &v.vm, &wk);
    let wu_vx = table(&wq, &v.vx, &uk);
    let uw_vx = table(&uq, &v.vx, &wk);
    let uu_one = table(&uq, &d.one, &uk);
    let ww_one = table(&wq, &d.one, &wk);
    let uu_al = [table(&uq, &d.al[0], &uk), table(&uq, &d.al[1], &uk), table(&uq, &d.al[2], &uk)];
    let ww_al = [table(&wq, &d.al[0], &wk), table(&wq, &d.al[1], &wk), table(&wq, &d.al[2], &wk)];
    let wu_y = table(&wq, &v.v_mp, &uk);
    let uw_y = table(&uq, &v.v_pm, &wk);
    let wu_ay = [table(&wq, &v.av_mp[0], &uk), table(&wq, &v.av_mp[1], &uk), table(&wq, &v.av_mp[2], &uk)];
    let uw_ay = [table(&uq, &v.av_pm[0], &wk), table(&uq, &v.av_pm[1], &wk), table(&uq, &v.av_pm[2], &wk)];
    let mut out = Factors {
        vds: [[ZERO; 4]; 4],
        zrho: [[ZERO; 4]; 4],
        zj: [[[[ZERO; 3]; 3]; 4]; 4],
        yt: [[ZERO; 4]; 4],
        ys: [[[[ZERO; 3]; 3]; 4]; 4],
    };
    for nb in 0..4 {
        for na in 0..4 {
            let (aq, ak) = (&st[nb], &st[na]);
            out.vds[nb][na] = -(direct(aq, ak, &uu_vp, &ww_vm) - exchange(aq, ak, &wu_vx, &uw_vx) * 2.0);
            out.zrho[nb][na] = direct(aq, ak, &uu_one, &ww_one) * (-0.25);
            out.yt[nb][na] = -(exchange(aq, ak, &wu_y, &uw_y) * 2.0);
            for i in 0..3 {
                for j in 0..3 {
                    out.zj[nb][na][i][j] = direct(aq, ak, &uu_al[i], &ww_al[j]) * (-0.25);
                    out.ys[nb][na][i][j] = -(exchange(aq, ak, &wu_ay[i], &uw_ay[j]) * 2.0);
                }
            }
        }
    }
    out
}

// ----------------------------------------------------------------------------------------
// the functions of the direction (see the head of the file)
// ----------------------------------------------------------------------------------------
const NBLOCK: usize = 6;
const BLOCK_NAME: [&str; NBLOCK] = ["1S0", "3P0", "1P1", "3S1-3D1-3P1", "1D2", "3P2-3F2-3D2"];
const BLOCK_MULT: [usize; NBLOCK] = [1, 1, 3, 3, 5, 5];
const BLOCK_NCH: [usize; NBLOCK] = [1, 1, 1, 3, 1, 3];
const CHAN_NAME: [[&str; 3]; NBLOCK] = [["1S0", "", ""], ["3P0", "", ""], ["1P1", "", ""], ["3S1", "3D1", "3P1"], ["1D2", "", ""], ["3P2", "3F2", "3D2"]];
/// number of (bra channel, ket channel) pairs of all blocks together, and where those of each block begin
const NPAIR_CH: usize = 22;
const PAIR_OFFSET: [usize; NBLOCK] = [0, 1, 2, 3, 12, 13];

/// the five symmetric traceless matrices S with trace of S^2 equal to 1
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
/// The function number c of the block b, member mm of its multiplet, at the direction n: its four components over
/// the spin states (0: spin zero; 1, 2, 3: spin one).
fn yfun(b: usize, c: usize, mm: usize, n: [f64; 3], five: &[[[f64; 3]; 3]; 5]) -> [f64; 4] {
    let four_pi = 4.0 * PI;
    let unit = |i: usize| -> [f64; 3] {
        let mut e = [0.0; 3];
        e[i] = 1.0;
        e
    };
    let vec = |f: f64, v: [f64; 3]| -> [f64; 4] { [0.0, f * v[0], f * v[1], f * v[2]] };
    match b {
        0 => [1.0 / four_pi.sqrt(), 0.0, 0.0, 0.0],
        1 => vec(1.0 / four_pi.sqrt(), n),
        2 => [(3.0 / four_pi).sqrt() * dot3(unit(mm), n), 0.0, 0.0, 0.0],
        3 => {
            let e = unit(mm);
            match c {
                0 => vec(1.0 / four_pi.sqrt(), e),
                1 => {
                    let ne = dot3(n, e);
                    vec(1.0 / (32.0 * PI).sqrt(), [2.0 * e[0] - 6.0 * n[0] * ne, 2.0 * e[1] - 6.0 * n[1] * ne, 2.0 * e[2] - 6.0 * n[2] * ne])
                }
                _ => vec((3.0 / (8.0 * PI)).sqrt(), cross3(e, n)),
            }
        }
        4 => {
            let sn = mat_vec(&five[mm], n);
            [(15.0 / (8.0 * PI)).sqrt() * dot3(n, sn), 0.0, 0.0, 0.0]
        }
        _ => {
            let sn = mat_vec(&five[mm], n);
            let nsn = dot3(n, sn);
            match c {
                0 => vec((3.0 / four_pi).sqrt(), sn),
                1 => vec((25.0 / (8.0 * PI)).sqrt(), [n[0] * nsn - 0.4 * sn[0], n[1] * nsn - 0.4 * sn[1], n[2] * nsn - 0.4 * sn[2]]),
                _ => vec((5.0 / four_pi).sqrt(), cross3(n, sn)),
            }
        }
    }
}

// ----------------------------------------------------------------------------------------
// quadrature and interpolation
// ----------------------------------------------------------------------------------------
/// points and weights of the Gauss-Legendre quadrature on (-1, 1)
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
const MX: usize = 12; // number of values of x at which the numerators are computed
/// the zeros of the Chebyshev polynomial of degree MX, the weights of the barycentric formula for them, and the
/// weights of Fejer's quadrature on (-1, 1) for them (exact for polynomials of degree below MX)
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
/// value at x of the polynomial that takes the values f at the Chebyshev points (barycentric formula)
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

// ----------------------------------------------------------------------------------------
// the numerators of the kernel for one pair of lengths (q, k)
// ----------------------------------------------------------------------------------------
/// For every pair of channels: the values at the MX Chebyshev points of
///   a = T - S_ii,  b = p_i p_j S_ij (p = k + q),  v = vds,  zc = zrho - zj_ii,  zl = p'_i p'_j zj_ij (p' = k - q),
/// each contracted with the functions of the direction, summed over the multiplet and multiplied by
/// 8 pi^2/(2J+1).
#[derive(Clone)]
struct Numerators {
    a: [[f64; MX]; NPAIR_CH],
    b: [[f64; MX]; NPAIR_CH],
    v: [[f64; MX]; NPAIR_CH],
    zc: [[f64; MX]; NPAIR_CH],
    zl: [[f64; MX]; NPAIR_CH],
}
struct Tools {
    d: Dirac,
    v: Vertices,
    st: [M2; 4],
    five: [[[f64; 3]; 3]; 5],
    cx: [f64; MX],
    bw: [f64; MX],
    fw: [f64; MX],
    m: f64,
}
/// the five contracted quantities for all channel pairs at one value of x; `slow` uses the factors of particles at
/// rest (given in rest); returns also the largest imaginary part met
fn contract(t: &Tools, q: f64, k: f64, x: f64, rest: Option<&Factors>) -> ([[f64; 5]; NPAIR_CH], f64) {
    let kv = [0.0, 0.0, k];
    let sinx = (1.0 - x * x).max(0.0).sqrt();
    let qhat = [sinx, 0.0, x];
    let qv = [q * qhat[0], 0.0, q * qhat[2]];
    let khat = [0.0, 0.0, 1.0];
    let own;
    let fac = match rest {
        Some(f) => f,
        None => {
            own = factors(&t.d, &t.v, &t.st, kv, qv, t.m);
            &own
        }
    };
    let ps = [kv[0] + qv[0], kv[1] + qv[1], kv[2] + qv[2]]; // carried by a heavy boson
    let pd = [kv[0] - qv[0], kv[1] - qv[1], kv[2] - qv[2]]; // carried by the zeugon
    // the five 4x4 matrices in the spin states
    let mut mat = [[[ZERO; 4]; 4]; 5];
    for nb in 0..4 {
        for na in 0..4 {
            let mut tr_s = ZERO;
            let mut lo_s = ZERO;
            let mut tr_z = ZERO;
            let mut lo_z = ZERO;
            for i in 0..3 {
                tr_s = tr_s + fac.ys[nb][na][i][i];
                tr_z = tr_z + fac.zj[nb][na][i][i];
                for j in 0..3 {
                    lo_s = lo_s + fac.ys[nb][na][i][j] * (ps[i] * ps[j]);
                    lo_z = lo_z + fac.zj[nb][na][i][j] * (pd[i] * pd[j]);
                }
            }
            mat[0][nb][na] = fac.yt[nb][na] - tr_s;
            mat[1][nb][na] = lo_s;
            mat[2][nb][na] = fac.vds[nb][na];
            mat[3][nb][na] = fac.zrho[nb][na] - tr_z;
            mat[4][nb][na] = lo_z;
        }
    }
    let mut out = [[0.0; 5]; NPAIR_CH];
    let mut imag: f64 = 0.0;
    for b in 0..NBLOCK {
        let nch = BLOCK_NCH[b];
        let norm = 8.0 * PI * PI / BLOCK_MULT[b] as f64;
        for cb in 0..nch {
            for ck in 0..nch {
                let mut sum = [ZERO; 5];
                for mm in 0..BLOCK_MULT[b] {
                    let yb = yfun(b, cb, mm, qhat, &t.five);
                    let yk = yfun(b, ck, mm, khat, &t.five);
                    for nb in 0..4 {
                        if yb[nb] == 0.0 {
                            continue;
                        }
                        for na in 0..4 {
                            if yk[na] == 0.0 {
                                continue;
                            }
                            let w = yb[nb] * yk[na];
                            for e in 0..5 {
                                sum[e] = sum[e] + mat[e][nb][na] * w;
                            }
                        }
                    }
                }
                let idx = PAIR_OFFSET[b] + cb * nch + ck;
                for e in 0..5 {
                    out[idx][e] = sum[e].re * norm;
                    imag = imag.max((sum[e].im * norm).abs());
                }
            }
        }
    }
    (out, imag)
}
fn numerators(t: &Tools, q: f64, k: f64, rest: Option<&Factors>) -> (Numerators, f64) {
    let mut n = Numerators { a: [[0.0; MX]; NPAIR_CH], b: [[0.0; MX]; NPAIR_CH], v: [[0.0; MX]; NPAIR_CH], zc: [[0.0; MX]; NPAIR_CH], zl: [[0.0; MX]; NPAIR_CH] };
    let mut imag: f64 = 0.0;
    for s in 0..MX {
        let (c, im) = contract(t, q, k, t.cx[s], rest);
        imag = imag.max(im);
        for p in 0..NPAIR_CH {
            n.a[p][s] = c[p][0];
            n.b[p][s] = c[p][1];
            n.v[p][s] = c[p][2];
            n.zc[p][s] = c[p][3];
            n.zl[p][s] = c[p][4];
        }
    }
    (n, imag)
}
/// The kernel Ut for one pair of channels: the part of the term of fourth order (without G_P) and the part of the
/// heavy bosons (without g_I^2), for the mass my of the heavy bosons.
///   Int dx N(x)/(D + b x) = (Delta/(2 b)) sum_u w_u N(x_u),  Delta = ln((D + b)/(D - b)),
///   x_u = -1 + (D - b) expm1(Delta (u + 1)/2)/b       (the variable y = ln(D + b x), Gauss-Legendre in y)
fn kernel_parts(t: &Tools, n: &Numerators, p: usize, q: f64, k: f64, my: f64, gy: &(Vec<f64>, Vec<f64>)) -> (f64, f64) {
    let mut contact = 0.0;
    for s in 0..MX {
        contact += t.fw[s] * n.v[p][s];
    }
    let dd = q * q + k * k + my * my;
    let bb = 2.0 * q * k;
    let delta = (2.0 * bb / (dd - bb)).ln_1p();
    let mut heavy = 0.0;
    for (u, w) in gy.0.iter().zip(gy.1.iter()) {
        let x = -1.0 + (dd - bb) * (0.5 * delta * (u + 1.0)).exp_m1() / bb;
        let num = interpolate(x, &t.cx, &t.bw, &n.a[p]) - interpolate(x, &t.cx, &t.bw, &n.b[p]) / (my * my);
        heavy += w * num;
    }
    heavy *= delta / (2.0 * bb);
    (contact, heavy)
}

// ----------------------------------------------------------------------------------------
// the eigenvalue problem
// ----------------------------------------------------------------------------------------
/// number of eigenvalues below e of the real symmetric matrix h (n x n, row by row): the number of negative
/// pivots of the elimination of h - e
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
/// the lowest eigenvalue of h, by bisection between the bounds of Gershgorin
fn lowest_eigenvalue(h: &[f64], n: usize) -> f64 {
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

// ----------------------------------------------------------------------------------------
// the kernels on the grid of the momenta
// ----------------------------------------------------------------------------------------
/// For one pair of grid momenta (bra q = k_i, ket k = k_j, i <= j) and every pair of channels: the part of the
/// term of fourth order (index 0: any speed, 1: slow particles) and, for every gauge coupling, the part of the
/// heavy bosons (the same two treatments).
#[derive(Clone)]
struct PairKernel {
    contact: [[f64; NPAIR_CH]; 2],
    heavy: Vec<[[f64; NPAIR_CH]; 2]>,
}
struct Grid {
    n: usize,
    ks: Vec<f64>,
    wk: Vec<f64>,
    pk: Vec<PairKernel>, // for i <= j, in the order of the loop below
    imag: f64,
}
fn pair_index(n: usize, i: usize, j: usize) -> usize {
    // i <= j
    i * n - i * (i + 1) / 2 + j
}
fn pair_kernel(t: &Tools, q: f64, k: f64, rest: &Factors, mys: &[f64], gy: &(Vec<f64>, Vec<f64>)) -> (PairKernel, f64) {
    let (na, im) = numerators(t, q, k, None);
    let (ns, _) = numerators(t, q, k, Some(rest));
    let mut pkn = PairKernel { contact: [[0.0; NPAIR_CH]; 2], heavy: vec![[[0.0; NPAIR_CH]; 2]; mys.len()] };
    for p in 0..NPAIR_CH {
        for (ig, &my) in mys.iter().enumerate() {
            let (c0, h0) = kernel_parts(t, &na, p, q, k, my, gy);
            let (c1, h1) = kernel_parts(t, &ns, p, q, k, my, gy);
            pkn.contact[0][p] = c0;
            pkn.contact[1][p] = c1;
            pkn.heavy[ig][0][p] = h0;
            pkn.heavy[ig][1][p] = h1;
        }
    }
    (pkn, im)
}
fn make_grid(t: &Tools, n: usize, rest: &Factors, mys: &[f64], gy: &(Vec<f64>, Vec<f64>)) -> Grid {
    let (xs, ws) = gauss_legendre(n);
    // the momenta from 0 to k_max = 1, in rising order
    let mut ks: Vec<f64> = xs.iter().map(|x| 0.5 * (x + 1.0)).collect();
    let mut wk: Vec<f64> = ws.iter().map(|w| 0.5 * w).collect();
    if ks[0] > ks[n - 1] {
        ks.reverse();
        wk.reverse();
    }
    let mut pk = Vec::with_capacity(n * (n + 1) / 2);
    let mut imag: f64 = 0.0;
    for i in 0..n {
        for j in i..n {
            let (p, im) = pair_kernel(t, ks[i], ks[j], rest, mys, gy);
            imag = imag.max(im);
            pk.push(p);
        }
    }
    Grid { n, ks, wk, pk, imag }
}
/// The matrix of the equation for the block b: treatment 0 (any speed) or 1 (slow particles); kinetic energy
/// 2 eps_k (rel = true) or 2 m + k^2/m; the force of the heavy bosons multiplied by `scale`.
fn matrix(gr: &Grid, b: usize, ig: usize, g: f64, gp: f64, m: f64, treat: usize, rel: bool, scale: f64) -> (Vec<f64>, usize) {
    let nch = BLOCK_NCH[b];
    let size = gr.n * nch;
    let mut h = vec![0.0; size * size];
    let pref0 = 1.0 / (2.0 * PI).powi(3);
    for i in 0..gr.n {
        for j in i..gr.n {
            let p = &gr.pk[pair_index(gr.n, i, j)];
            let pref = pref0 * gr.ks[i] * gr.ks[j] * (gr.wk[i] * gr.wk[j]).sqrt();
            for cb in 0..nch {
                for ck in 0..nch {
                    let idx = PAIR_OFFSET[b] + cb * nch + ck;
                    let u = gp * p.contact[treat][idx] + scale * g * g * p.heavy[ig][treat][idx];
                    h[(i * nch + cb) * size + (j * nch + ck)] = pref * u;
                    if j > i {
                        h[(j * nch + ck) * size + (i * nch + cb)] = pref * u;
                    }
                }
            }
        }
        let kin = if rel { 2.0 * (gr.ks[i] * gr.ks[i] + m * m).sqrt() } else { 2.0 * m + gr.ks[i] * gr.ks[i] / m };
        for c in 0..nch {
            h[(i * nch + c) * size + (i * nch + c)] += kin;
        }
    }
    (h, size)
}

/// An eigenvector of h for the eigenvalue nearest to e0, by inverse iteration (elimination with pivoting).
fn eigenvector(h: &[f64], n: usize, e0: f64) -> Vec<f64> {
    let shift = e0 - 1e-7;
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

fn read_value(text: &str, key: &str) -> f64 {
    for line in text.lines() {
        let mut it = line.split('\t');
        if let (Some(a), Some(b)) = (it.next(), it.next()) {
            if a == key {
                return b.trim().parse::<f64>().expect("a number in the table");
            }
        }
    }
    panic!("no row '{}'", key);
}

fn main() {
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut all_ok = true;
    // ---------------- the constants of the model ----------------
    let fb = fs::read_to_string("../../../reports/dark/first_breaking_rust.tsv")
        .expect("run from code/rust/pair_cutoff; reports/dark/first_breaking_rust.tsv must exist");
    let ups = read_value(&fb, "upsilon_star");
    let m = read_value(&fb, "m_star = sqrt(m_ds^2+upsilon_star^2)");
    let gp = read_value(&fb, "G_P (broken benchmark)");
    let f = read_value(&fb, "f(m_star)");
    let my_g = read_value(&fb, "m_Y / g_I = (upsilon_star/m_star) f");
    let s = ups / m;
    let c = (1.0 - s * s).sqrt();
    let (s2, c2) = (s * s, c * c);
    println!("THE PAIR WITH THE MOMENTUM CUTOFF OF THE MODEL (k_max = 1), PART A: THE FORCES OF SHORT RANGE ALONE");
    println!();
    let put = |name: &str, x: f64, rows: &mut Vec<(String, String)>| {
        println!("{:<96} {:>18.10}", name, x);
        rows.push((name.to_string(), format!("{:.12e}", x)));
    };
    put("m_star", m, &mut rows);
    put("sine squared of the mixing angle", s2, &mut rows);
    put("G_P", gp, &mut rows);
    put("decay constant f", f, &mut rows);
    put("mass of the heavy bosons divided by g_I", my_g, &mut rows);
    put("1/(2 f^2), the strength of the term of the heavy bosons that grows with the momentum", 1.0 / (2.0 * f * f), &mut rows);
    put("threshold 2 m_star", 2.0 * m, &mut rows);

    let d = dirac();
    let v = vertices(&d, c, s);
    let st = spin_states();
    let (cxs, bws, fws) = chebyshev();
    let t = Tools { d, v, st, five: five_matrices(), cx: cxs, bw: bws, fw: fws, m };
    let rest = factors(&t.d, &t.v, &t.st, [0.0; 3], [0.0; 3], m);
    let gy = gauss_legendre(48);
    let couplings = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0];
    let mys: Vec<f64> = couplings.iter().map(|g| g * my_g).collect();

    // ---------------- checks of the parts ----------------
    println!();
    println!("Checks");
    // C1: the functions of the direction are orthonormal
    {
        let (xg, wg) = gauss_legendre(24);
        let nphi = 48;
        let mut worst: f64 = 0.0;
        for b in 0..NBLOCK {
            for c1 in 0..BLOCK_NCH[b] {
                for c2n in 0..BLOCK_NCH[b] {
                    for m1 in 0..BLOCK_MULT[b] {
                        for m2 in 0..BLOCK_MULT[b] {
                            let mut sum = 0.0;
                            for (x, w) in xg.iter().zip(wg.iter()) {
                                let sx = (1.0 - x * x).sqrt();
                                for ip in 0..nphi {
                                    let ph = 2.0 * PI * (ip as f64 + 0.5) / nphi as f64;
                                    let n = [sx * ph.cos(), sx * ph.sin(), *x];
                                    let y1 = yfun(b, c1, m1, n, &t.five);
                                    let y2 = yfun(b, c2n, m2, n, &t.five);
                                    let mut dp = 0.0;
                                    for e in 0..4 {
                                        dp += y1[e] * y2[e];
                                    }
                                    sum += w * (2.0 * PI / nphi as f64) * dp;
                                }
                            }
                            let want = if c1 == c2n && m1 == m2 { 1.0 } else { 0.0 };
                            worst = worst.max((sum - want).abs());
                        }
                    }
                }
            }
        }
        println!("C1  {}  the functions of the direction are orthonormal: largest deviation {:.2e}", if worst < 1e-12 { "verified" } else { "FAILS  " }, worst);
        all_ok &= worst < 1e-12;
        rows.push(("check C1: functions of the direction, largest deviation from orthonormality".into(), format!("{:.3e}", worst)));
    }
    // C2: the numerators are polynomials in x;  C5: nothing connects spin zero with spin one
    {
        let pts = [(0.2, 0.3), (0.5, 0.5), (0.9, 0.4), (1.0, 1.0), (0.05, 0.8)];
        let xtest = [-0.93, -0.31, 0.123456, 0.77, 0.995];
        let mut worst: f64 = 0.0;
        let mut mixed: f64 = 0.0;
        for &(q, k) in pts.iter() {
            for (treat, r) in [(0, None), (1, Some(&rest))].iter() {
                let _ = treat;
                let (num, _) = numerators(&t, q, k, *r);
                let mut scale: f64 = 0.0;
                for p in 0..NPAIR_CH {
                    for sx in 0..MX {
                        scale = scale.max(num.a[p][sx].abs()).max(num.b[p][sx].abs()).max(num.v[p][sx].abs()).max(num.zc[p][sx].abs()).max(num.zl[p][sx].abs());
                    }
                }
                for &x in xtest.iter() {
                    let (direct_values, _) = contract(&t, q, k, x, *r);
                    for p in 0..NPAIR_CH {
                        let arrs = [&num.a[p], &num.b[p], &num.v[p], &num.zc[p], &num.zl[p]];
                        for e in 0..5 {
                            let itp = interpolate(x, &t.cx, &t.bw, arrs[e]);
                            worst = worst.max((itp - direct_values[p][e]).abs() / scale);
                        }
                    }
                    // spin zero against spin one, for the total angular momenta 0, 1, 2 (blocks 0|1, 2|3, 4|5)
                    let kv = [0.0, 0.0, k];
                    let sinx = (1.0 - x * x).sqrt();
                    let qhat = [sinx, 0.0, x];
                    let qv = [q * sinx, 0.0, q * x];
                    let own;
                    let fac = match r {
                        Some(ff) => *ff,
                        None => {
                            own = factors(&t.d, &t.v, &t.st, kv, qv, m);
                            &own
                        }
                    };
                    for (b0, b1) in [(0usize, 1usize), (2, 3), (4, 5)].iter() {
                        for c1 in 0..BLOCK_NCH[*b1] {
                            let mut sum = [ZERO; 3];
                            for mm in 0..BLOCK_MULT[*b0] {
                                let y0 = yfun(*b0, 0, mm, qhat, &t.five);
                                let y1 = yfun(*b1, c1, mm, [0.0, 0.0, 1.0], &t.five);
                                for na in 1..4 {
                                    let mut tr = ZERO;
                                    for i in 0..3 {
                                        tr = tr + fac.ys[0][na][i][i];
                                    }
                                    sum[0] = sum[0] + (fac.yt[0][na] - tr) * (y0[0] * y1[na]);
                                    sum[1] = sum[1] + fac.vds[0][na] * (y0[0] * y1[na]);
                                    sum[2] = sum[2] + fac.zrho[0][na] * (y0[0] * y1[na]);
                                }
                            }
                            for e in 0..3 {
                                mixed = mixed.max((sum[e].re * sum[e].re + sum[e].im * sum[e].im).sqrt() * 8.0 * PI * PI / scale);
                            }
                        }
                    }
                }
            }
        }
        println!("C2  {}  the numerators are polynomials in the cosine of the angle: interpolation from {} points against direct values, largest relative difference {:.2e}", if worst < 1e-11 { "verified" } else { "FAILS  " }, MX, worst);
        all_ok &= worst < 1e-11;
        rows.push(("check C2: interpolation of the numerators against direct values, largest relative difference".into(), format!("{:.3e}", worst)));
        println!("C5  {}  nothing connects the state of spin zero with the states of spin one of the same total angular momentum: largest relative element {:.2e}", if mixed < 1e-12 { "verified" } else { "FAILS  " }, mixed);
        all_ok &= mixed < 1e-12;
        rows.push(("check C5: largest relative element between spin zero and spin one".into(), format!("{:.3e}", mixed)));
    }

    // C7: the factors against the table of the program pair_spin1 (moving particles)
    {
        let tab = fs::read_to_string("../../../reports/pair/spin1_forces_rust.tsv").expect("reports/pair/spin1_forces_rust.tsv must exist: run the program pair_spin1 first");
        let cases: [([f64; 3], [f64; 3]); 3] = [([0.1, -0.2, 0.3], [0.25, 0.15, -0.1]), ([0.0, 0.0, 0.4], [0.4, 0.0, 0.0]), ([0.3, 0.4, 0.5], [-0.6, 0.2, 0.7])];
        let mut worst: f64 = 0.0;
        let mut count = 0;
        for (ic, (k, q)) in cases.iter().enumerate() {
            let fac = factors(&t.d, &t.v, &t.st, *k, *q, m);
            let pp = [k[0] + q[0], k[1] + q[1], k[2] + q[2]];
            for nb in 0..4 {
                for na in 0..4 {
                    let mut tr = ZERO;
                    let mut lo = ZERO;
                    for i in 0..3 {
                        tr = tr + fac.ys[nb][na][i][i];
                        for j in 0..3 {
                            lo = lo + fac.ys[nb][na][i][j] * (pp[i] * pp[j]);
                        }
                    }
                    let tag = format!("case {} <{}|{}>", ic + 1, nb, na);
                    for (name, x) in [("vds", fac.vds[nb][na]), ("zrho", fac.zrho[nb][na]), ("yt", fac.yt[nb][na]), ("ys trace", tr), ("ys longitudinal", lo)].iter() {
                        worst = worst.max((x.re - read_value(&tab, &format!("{} {} re", tag, name))).abs());
                        worst = worst.max((x.im - read_value(&tab, &format!("{} {} im", tag, name))).abs());
                        count += 2;
                    }
                }
            }
        }
        println!("C7  {}  the factors for moving particles against the table of the program pair_spin1 ({} numbers): largest difference {:.2e}", if worst < 1e-12 { "verified" } else { "FAILS  " }, count, worst);
        all_ok &= worst < 1e-12;
        rows.push(("check C7: factors for moving particles against the table of the program pair_spin1, largest difference".into(), format!("{:.3e}", worst)));
    }
    // C8: for a large mass the numerators for any speed go over into those for slow particles
    {
        let parity_changing = |p: usize| -> bool {
            // block 3 (channels 3S1, 3D1, 3P1) and block 5 (3P2, 3F2, 3D2): the pairs that contain the third channel once
            for b in [3usize, 5].iter() {
                if p >= PAIR_OFFSET[*b] && p < PAIR_OFFSET[*b] + 9 {
                    let r = p - PAIR_OFFSET[*b];
                    let (cb, ck) = (r / 3, r % 3);
                    return (cb == 2) != (ck == 2);
                }
            }
            false
        };
        let mut dev = [[0.0_f64; 2]; 2]; // [mass][same parity, different parity]
        for (im, mass) in [20.0_f64, 40.0].iter().enumerate() {
            let tb = Tools { d: dirac(), v: vertices(&dirac(), c, s), st: spin_states(), five: five_matrices(), cx: cxs, bw: bws, fw: fws, m: *mass };
            for &(q, k) in [(0.5, 0.5), (0.9, 0.4), (1.0, 1.0)].iter() {
                let (na, _) = numerators(&tb, q, k, None);
                let (ns, _) = numerators(&tb, q, k, Some(&rest));
                let mut scale: f64 = 0.0;
                for p in 0..NPAIR_CH {
                    for sx in 0..MX {
                        scale = scale.max(ns.a[p][sx].abs()).max(ns.b[p][sx].abs()).max(ns.v[p][sx].abs());
                    }
                }
                for p in 0..NPAIR_CH {
                    let which = if parity_changing(p) { 1 } else { 0 };
                    for sx in 0..MX {
                        let dd = (na.a[p][sx] - ns.a[p][sx]).abs().max((na.b[p][sx] - ns.b[p][sx]).abs()).max((na.v[p][sx] - ns.v[p][sx]).abs());
                        dev[im][which] = dev[im][which].max(dd / scale);
                    }
                }
            }
        }
        let (r_same, r_diff) = (dev[0][0] / dev[1][0], dev[0][1] / dev[1][1]);
        let good = (r_same - 4.0).abs() < 0.2 && (r_diff - 2.0).abs() < 0.1 && dev[1][0] < 1e-3;
        println!("C8  {}  mass 20 and 40 in place of m_star: any speed minus slow, relative to the largest numerator: same orbital parity {:.3e} and {:.3e} (ratio {:.3}); even with odd {:.3e} and {:.3e} (ratio {:.3})",
            if good { "verified" } else { "FAILS  " }, dev[0][0], dev[1][0], r_same, dev[0][1], dev[1][1], r_diff);
        all_ok &= good;
        rows.push(("check C8: any speed minus slow for the mass 40, same orbital parity, relative".into(), format!("{:.3e}", dev[1][0])));
        rows.push(("check C8: ratio of that difference for the masses 20 and 40 (4: second order in the speed)".into(), format!("{:.6e}", r_same)));
        rows.push(("check C8: ratio of the difference between an even and an odd state for the masses 20 and 40 (2: first order in the speed)".into(), format!("{:.6e}", r_diff)));
    }

    // ---------------- the kernels on three grids ----------------
    let g24 = make_grid(&t, 24, &rest, &mys, &gy);
    let g64 = make_grid(&t, 64, &rest, &mys, &gy);
    let g96 = make_grid(&t, 96, &rest, &mys, &gy);
    // C3: real and symmetric
    {
        let imag = g24.imag.max(g64.imag).max(g96.imag);
        let mut asym: f64 = 0.0;
        let mut scale: f64 = 0.0;
        let gr = &g96;
        let mut count = 0;
        for i in (0..gr.n).step_by(7) {
            for j in ((i + 1)..gr.n).step_by(11) {
                // the kernel with bra and ket exchanged, computed directly
                let (pt, _) = pair_kernel(&t, gr.ks[j], gr.ks[i], &rest, &mys, &gy);
                let p = &gr.pk[pair_index(gr.n, i, j)];
                for b in 0..NBLOCK {
                    let nch = BLOCK_NCH[b];
                    for cb in 0..nch {
                        for ck in 0..nch {
                            let a = PAIR_OFFSET[b] + cb * nch + ck;
                            let tr = PAIR_OFFSET[b] + ck * nch + cb;
                            for treat in 0..2 {
                                asym = asym.max((p.contact[treat][a] - pt.contact[treat][tr]).abs());
                                scale = scale.max(p.contact[treat][a].abs());
                                for ig in 0..mys.len() {
                                    asym = asym.max((p.heavy[ig][treat][a] - pt.heavy[ig][treat][tr]).abs());
                                    scale = scale.max(p.heavy[ig][treat][a].abs());
                                }
                            }
                        }
                    }
                }
                count += 1;
            }
        }
        // the blocks on the diagonal i = j must be symmetric in the two channels by themselves
        for i in 0..gr.n {
            let p = &gr.pk[pair_index(gr.n, i, i)];
            for b in 0..NBLOCK {
                let nch = BLOCK_NCH[b];
                for cb in 0..nch {
                    for ck in 0..nch {
                        let a = PAIR_OFFSET[b] + cb * nch + ck;
                        let tr = PAIR_OFFSET[b] + ck * nch + cb;
                        for treat in 0..2 {
                            asym = asym.max((p.contact[treat][a] - p.contact[treat][tr]).abs());
                            for ig in 0..mys.len() {
                                asym = asym.max((p.heavy[ig][treat][a] - p.heavy[ig][treat][tr]).abs());
                            }
                        }
                    }
                }
            }
        }
        let good = imag < 1e-11 && asym / scale < 1e-11;
        println!("C3  {}  the kernels are real (largest imaginary part {:.2e}) and symmetric ({} pairs of momenta computed in both orders; largest asymmetry relative to the largest element {:.2e})",
            if good { "verified" } else { "FAILS  " }, imag, count, asym / scale);
        all_ok &= good;
        rows.push(("check C3: largest imaginary part of a numerator".into(), format!("{:.3e}", imag)));
        rows.push(("check C3: largest asymmetry of a kernel relative to the largest element".into(), format!("{:.3e}", asym / scale)));
    }
    // C4: closed forms of the slow-particle kernels of 1S0 and 3P0
    {
        let gr = &g96;
        let mut worst: f64 = 0.0;
        for (ig, &g) in couplings.iter().enumerate() {
            let my = mys[ig];
            for i in 0..gr.n {
                for j in i..gr.n {
                    let (q, k) = (gr.ks[i], gr.ks[j]);
                    let dd = q * q + k * k + my * my;
                    let a0 = ((dd + 2.0 * q * k) / (dd - 2.0 * q * k)).ln() / (4.0 * q * k);
                    let a1 = (dd / (2.0 * q * k)) * a0 - 1.0 / (2.0 * q * k);
                    let p = &gr.pk[pair_index(gr.n, i, j)];
                    let s0 = 4.0 * PI * ((g * g / 2.0) * (1.0 + s2) * a0 + 1.0 / (2.0 * f * f) - gp * s2);
                    let p0 = -4.0 * PI * (g * g / 2.0) * ((s2 - c2) * a1 + (s2 / (my * my)) * (2.0 * q * k * a0 - (q * q + k * k) * a1));
                    let got_s0 = gp * p.contact[1][PAIR_OFFSET[0]] + g * g * p.heavy[ig][1][PAIR_OFFSET[0]];
                    let got_p0 = gp * p.contact[1][PAIR_OFFSET[1]] + g * g * p.heavy[ig][1][PAIR_OFFSET[1]];
                    // a1 is a difference of two large numbers when q k is small: compare where it is well conditioned
                    if q * k > 1e-3 {
                        worst = worst.max((got_s0 - s0).abs() / (4.0 * PI / (2.0 * f * f))).max((got_p0 - p0).abs() / (4.0 * PI / (2.0 * f * f)));
                    }
                }
            }
        }
        println!("C4  {}  slow particles: the kernels of 1S0 and 3P0 against their closed forms (all gauge couplings, all pairs of grid momenta with q k > 0.001): largest difference relative to 4 pi/(2 f^2): {:.2e}",
            if worst < 1e-10 { "verified" } else { "FAILS  " }, worst);
        all_ok &= worst < 1e-10;
        rows.push(("check C4: slow-particle kernels of 1S0 and 3P0 against their closed forms, largest relative difference".into(), format!("{:.3e}", worst)));
    }

    // ---------------- the lowest state of every block ----------------
    println!();
    println!("The lowest eigenvalue minus 2 m_star (negative: a bound state of the forces of short range alone), in units of k_max");
    println!("{:<6} {:<14} {:>16} {:>16} {:>16} {:>12} {:>10}", "g_I", "block", "any speed", "slow, rel.", "slow, nonrel.", "N=64 - N=96", "bound");
    let mut worst_n: f64 = 0.0;
    let mut table: Vec<Vec<f64>> = Vec::new();
    for (ig, &g) in couplings.iter().enumerate() {
        for b in 0..NBLOCK {
            let mut e = [0.0; 3];
            for (iv, (treat, rel)) in [(0usize, true), (1, true), (1, false)].iter().enumerate() {
                let (h, size) = matrix(&g96, b, ig, g, gp, m, *treat, *rel, 1.0);
                e[iv] = lowest_eigenvalue(&h, size) - 2.0 * m;
            }
            let (h64, s64) = matrix(&g64, b, ig, g, gp, m, 0, true, 1.0);
            let e64 = lowest_eigenvalue(&h64, s64) - 2.0 * m;
            let (h, size) = matrix(&g96, b, ig, g, gp, m, 0, true, 1.0);
            let nbound = count_below(&h, size, 2.0 * m - 1e-9);
            // a state that is not bound has its lowest eigenvalue at the lowest kinetic energy of the grid, which
            // depends on N; the comparison of the two grids is made for the bound states
            if nbound > 0 {
                worst_n = worst_n.max((e64 - e[0]).abs());
            }
            println!("{:<6} {:<14} {:>16.9} {:>16.9} {:>16.9} {:>12.2e} {:>10}", g, BLOCK_NAME[b], e[0], e[1], e[2], e64 - e[0], nbound);
            let tag = format!("g_I = {}, block {}: ", g, BLOCK_NAME[b]);
            rows.push((format!("{}lowest eigenvalue minus 2 m_star, any speed", tag), format!("{:.12e}", e[0])));
            rows.push((format!("{}lowest eigenvalue minus 2 m_star, slow particles, kinetic energy 2 eps", tag), format!("{:.12e}", e[1])));
            rows.push((format!("{}lowest eigenvalue minus 2 m_star, slow particles, kinetic energy k^2/m_star", tag), format!("{:.12e}", e[2])));
            rows.push((format!("{}number of states below 2 m_star, any speed", tag), format!("{}", nbound)));
            if nbound > 0 {
                rows.push((format!("{}binding energy divided by m_star, any speed", tag), format!("{:.12e}", -e[0] / m)));
            }
            table.push(vec![g, b as f64, e[0], e[1], e[2], nbound as f64]);
        }
    }
    println!("C6  {}  bound states: the lowest eigenvalue changes by at most {:.2e} between 64 and 96 momenta (allowed: 1e-6)", if worst_n < 1e-6 { "verified" } else { "FAILS  " }, worst_n);
    all_ok &= worst_n < 1e-6;
    rows.push(("check C6: largest change of the lowest eigenvalue of a bound state between 64 and 96 momenta".into(), format!("{:.3e}", worst_n)));

    // ---------------- how much weaker the force of the heavy bosons could be ----------------
    println!();
    println!("The factor by which the force of the heavy bosons must be reduced for the lowest bound state to disappear (any speed)");
    for (ig, &g) in couplings.iter().enumerate() {
        for b in 0..NBLOCK {
            let bound = |scale: f64| -> bool {
                let (h, size) = matrix(&g96, b, ig, g, gp, m, 0, true, scale);
                count_below(&h, size, 2.0 * m - 1e-9) > 0
            };
            if !bound(1.0) {
                continue;
            }
            let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
            if bound(lo) {
                println!("g_I = {:<4} {:<14} bound even without the heavy bosons", g, BLOCK_NAME[b]);
                continue;
            }
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                if bound(mid) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            println!("g_I = {:<4} {:<14} {:.6}", g, BLOCK_NAME[b], 0.5 * (lo + hi));
            rows.push((format!("g_I = {}, block {}: factor on the force of the heavy bosons at which the bound state disappears", g, BLOCK_NAME[b]), format!("{:.12e}", 0.5 * (lo + hi))));
        }
    }

    // the same question upward: by which factor must the force of the heavy bosons grow for a block to bind
    println!();
    println!("The factor by which the force of the heavy bosons must be multiplied for a bound state to appear (any speed; blocks without a bound state)");
    for (ig, &g) in couplings.iter().enumerate() {
        for b in 0..NBLOCK {
            let bound = |scale: f64| -> bool {
                let (h, size) = matrix(&g96, b, ig, g, gp, m, 0, true, scale);
                count_below(&h, size, 2.0 * m - 1e-9) > 0
            };
            if bound(1.0) {
                continue;
            }
            let (mut lo, mut hi) = (1.0_f64, 64.0_f64);
            if !bound(hi) {
                println!("g_I = {:<4} {:<14} no bound state up to the factor 64", g, BLOCK_NAME[b]);
                rows.push((format!("g_I = {}, block {}: no bound state even with 64 times the force of the heavy bosons (1 = yes)", g, BLOCK_NAME[b]), "1".into()));
                continue;
            }
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                if bound(mid) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            println!("g_I = {:<4} {:<14} {:.6}", g, BLOCK_NAME[b], 0.5 * (lo + hi));
            rows.push((format!("g_I = {}, block {}: factor on the force of the heavy bosons at which a bound state appears", g, BLOCK_NAME[b]), format!("{:.12e}", 0.5 * (lo + hi))));
        }
    }

    // ---------------- what the bound state of the block of total angular momentum one is made of ----------------
    println!();
    println!("The bound state of the block 3S1-3D1-3P1 (any speed): its parts, its binding energy, its momenta");
    let ery_g4 = m / (1024.0 * PI * PI); // the Rydberg energy of the zeugon divided by g_I^4
    for (ig, &g) in couplings.iter().enumerate() {
        let b = 3;
        let (h, size) = matrix(&g96, b, ig, g, gp, m, 0, true, 1.0);
        if count_below(&h, size, 2.0 * m - 1e-9) == 0 {
            continue;
        }
        let e0 = lowest_eigenvalue(&h, size);
        let x = eigenvector(&h, size, e0);
        let nch = BLOCK_NCH[b];
        let mut wgt = [0.0; 3];
        let mut k2 = 0.0;
        for i in 0..g96.n {
            for cc in 0..nch {
                let a = x[i * nch + cc] * x[i * nch + cc];
                wgt[cc] += a;
                k2 += a * g96.ks[i] * g96.ks[i];
            }
        }
        // the residual |H x - e0 x| as a test of the vector
        let mut res: f64 = 0.0;
        for r in 0..size {
            let mut sum = -e0 * x[r];
            for l in 0..size {
                sum += h[r * size + l] * x[l];
            }
            res = res.max(sum.abs());
        }
        let eb = 2.0 * m - e0;
        println!("g_I = {:<4} E_b = {:.9} k_max = {:.6} m_star = {:.3} Rydberg energies of the zeugon;  parts: 3S1 {:.6}, 3D1 {:.6}, 3P1 {:.3e};  root mean square momentum {:.6} k_max;  residual {:.1e}",
            g, eb, eb / m, eb / (ery_g4 * g.powi(4)), wgt[0], wgt[1], wgt[2], k2.sqrt(), res);
        let tag = format!("g_I = {}, block 3S1-3D1-3P1, any speed: ", g);
        rows.push((format!("{}binding energy", tag), format!("{:.12e}", eb)));
        rows.push((format!("{}binding energy in Rydberg energies of the zeugon", tag), format!("{:.12e}", eb / (ery_g4 * g.powi(4)))));
        rows.push((format!("{}part 3S1 of the bound state", tag), format!("{:.12e}", wgt[0])));
        rows.push((format!("{}part 3D1 of the bound state", tag), format!("{:.12e}", wgt[1])));
        rows.push((format!("{}part 3P1 of the bound state", tag), format!("{:.12e}", wgt[2])));
        rows.push((format!("{}root mean square momentum of the bound state", tag), format!("{:.12e}", k2.sqrt())));
        all_ok &= res < 1e-9;
    }

    // ---------------- the same matrices with 24 momenta, for the comparison with the other programs ----------------
    println!();
    println!("With 24 momenta (for the comparison with the Python and the Wolfram program): lowest eigenvalue minus 2 m_star, any speed");
    for (ig, &g) in couplings.iter().enumerate() {
        let mut line = format!("g_I = {:<4}", g);
        for b in 0..NBLOCK {
            let (h, size) = matrix(&g24, b, ig, g, gp, m, 0, true, 1.0);
            let e = lowest_eigenvalue(&h, size) - 2.0 * m;
            line.push_str(&format!("  {} {:+.10}", BLOCK_NAME[b], e));
            rows.push((format!("24 momenta: g_I = {}, block {}: lowest eigenvalue minus 2 m_star, any speed", g, BLOCK_NAME[b]), format!("{:.12e}", e)));
        }
        println!("{}", line);
    }

    // ---------------- kernel values at a few momenta, for the other programs ----------------
    let mut kernel_rows: Vec<String> = Vec::new();
    {
        let ig = 1; // g_I = 1
        let g = couplings[ig];
        for &(q, k) in [(0.2, 0.3), (0.5, 0.5), (0.9, 0.4), (1.0, 1.0)].iter() {
            let (p, _) = pair_kernel(&t, q, k, &rest, &mys, &gy);
            for b in 0..NBLOCK {
                let nch = BLOCK_NCH[b];
                for cb in 0..nch {
                    for ck in 0..nch {
                        let idx = PAIR_OFFSET[b] + cb * nch + ck;
                        for (treat, name) in [(0usize, "any speed"), (1, "slow")].iter() {
                            kernel_rows.push(format!("{}\t{}\t{}\t{}\t{}\t{:.12e}\t{:.12e}", name, q, k, CHAN_NAME[b][cb], CHAN_NAME[b][ck],
                                gp * p.contact[*treat][idx], g * g * p.heavy[ig][*treat][idx]));
                        }
                    }
                }
            }
        }
    }

    // ---------------- files ----------------
    fs::create_dir_all("../../../reports/pair").expect("create reports/pair");
    let mut out = fs::File::create("../../../reports/pair/cutoff_rust.tsv").expect("cutoff_rust.tsv");
    writeln!(out, "quantity\tvalue").unwrap();
    for (a, b) in rows.iter() {
        writeln!(out, "{}\t{}", a, b).unwrap();
    }
    writeln!(out, "all checks pass (1 = yes)\t{}", if all_ok { 1 } else { 0 }).unwrap();
    let mut out = fs::File::create("../../../reports/pair/cutoff_kernel_rust.tsv").expect("cutoff_kernel_rust.tsv");
    writeln!(out, "treatment\tq\tk\tbra\tket\tterm_of_fourth_order\theavy_bosons_gI_1").unwrap();
    for r in kernel_rows.iter() {
        writeln!(out, "{}", r).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/cutoff_table_rust.tsv").expect("cutoff_table_rust.tsv");
    writeln!(out, "g_I\tblock\tE_any_minus_2m\tE_slow_rel_minus_2m\tE_slow_nonrel_minus_2m\tbound_states").unwrap();
    for r in table.iter() {
        let sv: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", sv.join("\t")).unwrap();
    }
    println!();
    println!("written reports/pair/cutoff_rust.tsv, cutoff_kernel_rust.tsv, cutoff_table_rust.tsv");
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECK FAILS" });
    if !all_ok {
        std::process::exit(1);
    }
}
