//! pair_forces -- PROJECT gq: the forces between two dark spinors in the channels of a
//! spin-zero pair, after the first symmetry breaking.  Numerical computation with explicit
//! spinors and explicit two-particle states (the Wolfram program check_pair_forces.wls does
//! the same in exact algebra with projectors; the Python program pair_forces.py does it with
//! the fermion operators themselves).
//!
//! WHY THIS PROGRAM EXISTS.  Documents of the project said, until 5 December 2026, that the
//! potential V_ds of the dark spinor does not act in the pair channel.  That sentence had been
//! written without a computation, and it is false.
//!
//! THE MODEL (flat space-time, units c = hbar = 1, momentum cutoff k_max = 1).
//!   V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gCh tau_iota Psi)^2 .
//!   After the first breaking (vacuum value upsilon_star in the isospin direction 3) and in the
//!   "mass basis" (the field with the ordinary mass m_star = sqrt(m_ds^2 + upsilon_star^2)):
//!     quartic term:  -(G_P/2) [ (Psibar i gCh tau_1 Psi)^2 + (Psibar i gCh tau_2 Psi)^2
//!                               + (Psibar (c i gCh tau_3 + s) Psi)^2 ],
//!     c = m_ds/m_star,  s = upsilon_star/m_star   (cosine and sine of the mixing angle);
//!     zeugon current:            g_I Psibar gamma^mu (tau_3/2) Psi          (charges +1/2, -1/2);
//!     currents of Y^1 and Y^2:   g_I Psibar gamma^mu (c tau_1/2 - s gCh tau_2/2) Psi,
//!                                g_I Psibar gamma^mu (c tau_2/2 + s gCh tau_1/2) Psi .
//!   (These forms are check F1 of the Wolfram program.)
//!
//! DIRAC MATRICES (chiral basis, as everywhere in the project).
//!   gamma^0 = [[0,1],[1,0]], gamma^j = [[0,sigma_j],[-sigma_j,0]], gCh = diag(-1,-1,1,1),
//!   alpha_j = gamma^0 gamma^j = diag(-sigma_j, sigma_j), beta = gamma^0,
//!   Dirac Hamiltonian h(k) = alpha.k + beta m,   C = i gamma^2 gamma^0,   Sing = C gCh.
//!
//! PARTICLE STATES.  A particle of momentum k (length |k|, direction n) and helicity h = +1 or -1
//!   has the spinor  u_h(k) = ( sqrt((eps - h|k|)/(2 eps)) chi_h(n), sqrt((eps + h|k|)/(2 eps)) chi_h(n) ),
//!   eps = sqrt(|k|^2 + m^2), with the two-component spinor chi_h(n) of spin h/2 along n.
//!
//! PAIR STATES.  The pair operator of the project, Psi^T (Sing (x) E tau_3) Psi, contains, for the
//!   member (+) at momentum k and the member (-) at momentum -k, the coefficients
//!       N_{h h'} = u_h(k)^T Sing u_h'(-k)        (a 2x2 matrix; the program checks that it is unitary).
//!   The normalized pair state is  |pair k> = (1/sqrt 2) sum_{h h'} conj(N_{h h'}) |(+) k h ; (-) -k h'> .
//!   A pair of two like members has the same coefficients with both particles of the kind (+).
//!
//! MATRIX ELEMENTS.  For a two-body force  coupling x (O)_1 (O')_2 x D(momentum transferred)  between two
//!   identical fermions, <c d|V|a b> = V_{cd,ab} - V_{dc,ab} (direct term minus exchange term).
//!   The isospin matrix elements are put in by hand here:
//!     pair of the project, vertex with tau_3 or 1:   direct term only;
//!     pair of the project, vertex with tau_1, tau_2: exchange term only (the member (+) becomes (-));
//!       <-|tau_1|+><+|tau_1|-> = 1,  <-|tau_2|+><+|tau_2|-> = (i)(-i) = 1;
//!     pair of like members, vertex with tau_3 or 1:  direct and exchange term.
//!   M denotes the matrix element times the volume.  Pairing coupling in the convention of the project
//!   (reduced interaction -(G/Vol) P^dagger P; a contact potential V_c corresponds to G = -V_c/2):
//!     G = -M/2 for the pair of the project,  G = -M/4 for a pair of like members.
//!
//! WHAT IS COMPUTED.
//!   Part 1: at 2000 random momenta, masses and mixing angles the explicit matrix elements are compared
//!           with the closed forms (checks N1 to N5):
//!     N1  N is unitary
//!     N2  V_ds, pair of the project:  M = -(G_P/2)[(1+2s^2) m^2/(ek eq) - 1 - 3 k.q/(ek eq)]
//!     N3  V_ds, pair of like members: M = -G_P[(s^2-c^2) + m^2/(ek eq)]
//!     N4  zeugon: density-density factor (1/2)(1+(k.q+m^2)/(ek eq)); current-current factor, transverse
//!         to p = q-k: -[1 - (m^2 + (k.p)(q.p)/p^2)/(ek eq)]
//!     N5  heavy bosons, with p = k+q: T = (1/4)[1+(m^2(c^2-s^2)-k.q)/(ek eq)],
//!         S = -(1/4)[3+(k.q-3m^2(c^2-s^2))/(ek eq)],
//!         L = -(1/4)[p^2+(p^2 k.q-2(p.k)(p.q)-p^2 m^2(c^2-s^2))/(ek eq)]
//!           (That the heavy bosons do not act between two like members is a statement about isospin
//!           matrix elements, <+|tau_1|+> = <+|tau_2|+> = 0; this program puts the isospin in by hand and
//!           therefore cannot test it.  It is tested by check F6 of the Wolfram program and by the Python
//!           program, which both carry the isospin index through the computation.)
//!   Part 2: the numbers for the benchmark of the project (read from reports/dark/first_breaking_rust.tsv).
//!
//! RUN (from the folder code/rust/pair_forces):  cargo run --release
//! OUTPUT: reports/pair/forces_rust.tsv (columns: quantity, value); the same numbers on the screen.
//! The program uses the Rust standard library only.

use std::fs;
use std::io::Write;
use std::ops::{Add, Mul, Neg, Sub};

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
    fn abs(self) -> f64 {
        (self.re * self.re + self.im * self.im).sqrt()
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
/// u^dagger . A . v
fn sandwich(u: &V4, a: &M4, v: &V4) -> Cx {
    let mut s = ZERO;
    for i in 0..4 {
        for j in 0..4 {
            s = s + u[i].conj() * a[i][j] * v[j];
        }
    }
    s
}
/// u^T . A . v  (no complex conjugation)
fn bilinear(u: &V4, a: &M4, v: &V4) -> Cx {
    let mut s = ZERO;
    for i in 0..4 {
        for j in 0..4 {
            s = s + u[i] * a[i][j] * v[j];
        }
    }
    s
}

// ----------------------------------------------------------------------------------------
// the Dirac matrices of the project (chiral basis)
// ----------------------------------------------------------------------------------------
struct Dirac {
    g0: M4,
    gch: M4,
    al: [M4; 3],
    sing: M4,
    one: M4,
}
fn dirac() -> Dirac {
    let sig: [[[Cx; 2]; 2]; 3] = [
        [[ZERO, ONE], [ONE, ZERO]],
        [[ZERO, -IM], [IM, ZERO]],
        [[ONE, ZERO], [ZERO, -ONE]],
    ];
    let mut g0 = Z4;
    for i in 0..2 {
        g0[i][i + 2] = ONE;
        g0[i + 2][i] = ONE;
    }
    let mut gam = [Z4; 3];
    for j in 0..3 {
        for a in 0..2 {
            for b in 0..2 {
                gam[j][a][b + 2] = sig[j][a][b];
                gam[j][a + 2][b] = -sig[j][a][b];
            }
        }
    }
    let mut gch = Z4;
    gch[0][0] = -ONE;
    gch[1][1] = -ONE;
    gch[2][2] = ONE;
    gch[3][3] = ONE;
    let al = [mmul(&g0, &gam[0]), mmul(&g0, &gam[1]), mmul(&g0, &gam[2])];
    let c_ll = mscale(IM, &mmul(&gam[1], &g0)); // C = i gamma^2 gamma^0
    let sing = mmul(&c_ll, &gch);
    Dirac { g0, gch, al, sing, one: ident() }
}

/// the spinor of a particle of momentum k and helicity hel (+1 or -1), mass m
fn spinor(k: [f64; 3], hel: i32, m: f64) -> V4 {
    let kk = (k[0] * k[0] + k[1] * k[1] + k[2] * k[2]).sqrt();
    let eps = (kk * kk + m * m).sqrt();
    // direction; for |k| = 0 any direction serves
    let (th, ph) = if kk > 0.0 { ((k[2] / kk).clamp(-1.0, 1.0).acos(), k[1].atan2(k[0])) } else { (0.0, 0.0) };
    let (ch, sh) = ((th / 2.0).cos(), (th / 2.0).sin());
    let eip = Cx { re: ph.cos(), im: ph.sin() };
    let chi: [Cx; 2] = if hel > 0 { [ONE * ch, eip * sh] } else { [-(eip.conj()) * sh, ONE * ch] };
    let h = hel as f64;
    let a = ((eps - h * kk) / (2.0 * eps)).max(0.0).sqrt();
    let b = ((eps + h * kk) / (2.0 * eps)).max(0.0).sqrt();
    [chi[0] * a, chi[1] * a, chi[0] * b, chi[1] * b]
}
fn neg(k: [f64; 3]) -> [f64; 3] {
    [-k[0], -k[1], -k[2]]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// the particle states of a pair: spinors of the first particle (momentum k), of the second
/// (momentum -k), and the normalized coefficients conj(N)/sqrt(2); also the deviation of N from a
/// unitary matrix
struct Pair {
    u: [V4; 2],
    w: [V4; 2],
    a: [[Cx; 2]; 2],
    unitarity: f64,
}
fn pair(d: &Dirac, k: [f64; 3], m: f64) -> Pair {
    let u = [spinor(k, 1, m), spinor(k, -1, m)];
    let w = [spinor(neg(k), 1, m), spinor(neg(k), -1, m)];
    let mut n = [[ZERO; 2]; 2];
    for s in 0..2 {
        for t in 0..2 {
            n[s][t] = bilinear(&u[s], &d.sing, &w[t]);
        }
    }
    // N N^dagger - 1
    let mut dev: f64 = 0.0;
    for s in 0..2 {
        for t in 0..2 {
            let mut x = ZERO;
            for r in 0..2 {
                x = x + n[s][r] * n[t][r].conj();
            }
            if s == t {
                x = x - ONE;
            }
            dev = dev.max(x.abs());
        }
    }
    let mut a = [[ZERO; 2]; 2];
    let f = 1.0 / 2.0_f64.sqrt();
    for s in 0..2 {
        for t in 0..2 {
            a[s][t] = n[s][t].conj() * f;
        }
    }
    Pair { u, w, a, unitarity: dev }
}

/// sum over the spin states of  conj(Aq) Ak [ <u_q|X|u_k> <w_q|Y|w_k> ]   (direct term), and of
/// conj(Aq) Ak [ <w_q|X|u_k> <u_q|Y|w_k> ]   (exchange term: the first particle ends at -q)
fn direct(pq: &Pair, pk: &Pair, x: &M4, y: &M4) -> Cx {
    let mut tot = ZERO;
    for a in 0..2 {
        for b in 0..2 {
            for t in 0..2 {
                for u in 0..2 {
                    tot = tot + pq.a[t][u].conj() * pk.a[a][b] * sandwich(&pq.u[t], x, &pk.u[a]) * sandwich(&pq.w[u], y, &pk.w[b]);
                }
            }
        }
    }
    tot
}
fn exchange(pq: &Pair, pk: &Pair, x: &M4, y: &M4) -> Cx {
    let mut tot = ZERO;
    for a in 0..2 {
        for b in 0..2 {
            for t in 0..2 {
                for u in 0..2 {
                    tot = tot + pq.a[t][u].conj() * pk.a[a][b] * sandwich(&pq.w[u], x, &pk.u[a]) * sandwich(&pq.u[t], y, &pk.w[b]);
                }
            }
        }
    }
    tot
}

/// everything that is compared, computed with explicit states
struct Explicit {
    m_v: Cx,       // V_ds, pair of the project, divided by G_P
    m_like: Cx,    // V_ds, pair of like members, divided by G_P
    z_rho: Cx,     // zeugon, density-density factor (without the charges)
    z_jj: Cx,      // zeugon, current-current factor transverse to q-k (without the charges)
    y_t: Cx,       // heavy bosons, time
    y_s: Cx,       // heavy bosons, space
    y_l: Cx,       // heavy bosons, longitudinal
    unit: f64,
}
fn explicit(d: &Dirac, k: [f64; 3], q: [f64; 3], m: f64, c: f64, s: f64) -> Explicit {
    let pk = pair(d, k, m);
    let pq = pair(d, q, m);
    let ig = mscale(IM, &d.gch);
    // vertices of V_ds, with the gamma^0 of Psibar: beta (s + i c gCh) on (+), beta (s - i c gCh) on (-), beta i gCh
    let vp = mmul(&d.g0, &madd(&mscale(ONE * s, &d.one), &mscale(ONE * c, &ig)));
    let vm = mmul(&d.g0, &madd(&mscale(ONE * s, &d.one), &mscale(ONE * (-c), &ig)));
    let vx = mmul(&d.g0, &ig);
    // pair of the project: direct term with tau_3-type vertex, exchange term with tau_1 and tau_2 (factor 2)
    let m_v = -(direct(&pq, &pk, &vp, &vm) - exchange(&pq, &pk, &vx, &vx) * 2.0);
    // pair of like members (both (+)): direct minus exchange with the vertex vp
    let m_like = -(direct(&pq, &pk, &vp, &vp) - exchange(&pq, &pk, &vp, &vp));
    // zeugon
    let z_rho = direct(&pq, &pk, &d.one, &d.one);
    let p = [q[0] - k[0], q[1] - k[1], q[2] - k[2]];
    let p2 = dot3(p, p);
    let mut z_jj = ZERO;
    for i in 0..3 {
        for j in 0..3 {
            let proj = (if i == j { 1.0 } else { 0.0 }) - if p2 > 0.0 { p[i] * p[j] / p2 } else { 0.0 };
            z_jj = z_jj + direct(&pq, &pk, &d.al[i], &d.al[j]) * proj;
        }
    }
    // heavy bosons.  Y^1: vertex (c tau_1 - s gCh tau_2)/2; the matrix element "(-) from (+)" is (c - i s gCh)/2,
    // "(+) from (-)" is (c + i s gCh)/2.  Y^2 gives the same product (factors i and -i).  Exchange term, sign -1.
    let v_mp = madd(&mscale(ONE * (c / 2.0), &d.one), &mscale(IM * (-s / 2.0), &d.gch));
    let v_pm = madd(&mscale(ONE * (c / 2.0), &d.one), &mscale(IM * (s / 2.0), &d.gch));
    let pp = [k[0] + q[0], k[1] + q[1], k[2] + q[2]];
    let y_t = -(exchange(&pq, &pk, &v_mp, &v_pm) * 2.0);
    let mut y_s = ZERO;
    let mut y_l = ZERO;
    for i in 0..3 {
        for j in 0..3 {
            let e = -(exchange(&pq, &pk, &mmul(&d.al[i], &v_mp), &mmul(&d.al[j], &v_pm)) * 2.0);
            if i == j {
                y_s = y_s + e;
            }
            y_l = y_l + e * (pp[i] * pp[j]);
        }
    }
    Explicit { m_v, m_like, z_rho, z_jj, y_t, y_s, y_l, unit: pk.unitarity.max(pq.unitarity) }
}

/// the closed forms (checks F3 to F6 of the Wolfram program)
struct Closed {
    m_v: f64,
    m_like: f64,
    z_rho: f64,
    z_jj: f64,
    y_t: f64,
    y_s: f64,
    y_l: f64,
}
fn closed(k: [f64; 3], q: [f64; 3], m: f64, c: f64, s: f64) -> Closed {
    let ek = (dot3(k, k) + m * m).sqrt();
    let eq = (dot3(q, q) + m * m).sqrt();
    let ee = ek * eq;
    let kq = dot3(k, q);
    let c2s2 = c * c - s * s;
    let p = [q[0] - k[0], q[1] - k[1], q[2] - k[2]];
    let p2 = dot3(p, p);
    let pp = [k[0] + q[0], k[1] + q[1], k[2] + q[2]];
    let pp2 = dot3(pp, pp);
    Closed {
        m_v: -0.5 * ((1.0 + 2.0 * s * s) * m * m / ee - 1.0 - 3.0 * kq / ee),
        m_like: -((s * s - c * c) + m * m / ee),
        z_rho: 0.5 * (1.0 + (kq + m * m) / ee),
        z_jj: -(1.0 - (m * m + if p2 > 0.0 { dot3(k, p) * dot3(q, p) / p2 } else { 0.0 }) / ee),
        y_t: 0.25 * (1.0 + (m * m * c2s2 - kq) / ee),
        y_s: -0.25 * (3.0 + (kq - 3.0 * m * m * c2s2) / ee),
        y_l: -0.25 * (pp2 + (pp2 * kq - 2.0 * dot3(pp, k) * dot3(pp, q) - pp2 * m * m * c2s2) / ee),
    }
}

// ----------------------------------------------------------------------------------------
// a small random number generator (xorshift64*), so that the run can be repeated exactly
// ----------------------------------------------------------------------------------------
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = self.0.wrapping_mul(0x2545F4914F6CDD1D);
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    fn vec(&mut self, rmax: f64) -> [f64; 3] {
        loop {
            let v = [2.0 * self.next() - 1.0, 2.0 * self.next() - 1.0, 2.0 * self.next() - 1.0];
            let r2 = dot3(v, v);
            if r2 <= 1.0 && r2 > 1e-6 {
                return [v[0] * rmax, v[1] * rmax, v[2] * rmax];
            }
        }
    }
}

fn read_value(text: &str, key: &str) -> f64 {
    for line in text.lines() {
        let mut it = line.split('\t');
        if let (Some(a), Some(b)) = (it.next(), it.next()) {
            if a == key {
                return b.trim().parse::<f64>().expect("a number in the table of the first breaking");
            }
        }
    }
    panic!("the table of the first breaking has no row '{}'", key);
}

fn main() {
    let d = dirac();
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut all_ok = true;

    // ---------------- Part 1: explicit states against the closed forms ----------------
    println!("PART 1. Explicit two-particle states against the closed forms, 2000 random cases");
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let mut dev = [0.0_f64; 8];
    let ntest = 2000;
    for it in 0..ntest {
        let m = 0.1 + 0.9 * rng.next();
        let th = 0.5 * std::f64::consts::PI * rng.next();
        let (c, s) = (th.cos(), th.sin());
        let k = rng.vec(1.5);
        // every fourth case on the energy shell |q| = |k|
        let q = if it % 4 == 0 {
            let v = rng.vec(1.0);
            let f = (dot3(k, k) / dot3(v, v)).sqrt();
            [v[0] * f, v[1] * f, v[2] * f]
        } else {
            rng.vec(1.5)
        };
        let e = explicit(&d, k, q, m, c, s);
        let f = closed(k, q, m, c, s);
        dev[0] = dev[0].max(e.unit);
        dev[1] = dev[1].max((e.m_v.re - f.m_v).abs()).max(e.m_v.im.abs());
        dev[2] = dev[2].max((e.m_like.re - f.m_like).abs()).max(e.m_like.im.abs());
        dev[3] = dev[3].max((e.z_rho.re - f.z_rho).abs()).max(e.z_rho.im.abs());
        dev[4] = dev[4].max((e.z_jj.re - f.z_jj).abs()).max(e.z_jj.im.abs());
        dev[5] = dev[5].max((e.y_t.re - f.y_t).abs()).max(e.y_t.im.abs());
        dev[6] = dev[6].max((e.y_s.re - f.y_s).abs()).max(e.y_s.im.abs());
        dev[7] = dev[7].max((e.y_l.re - f.y_l).abs()).max(e.y_l.im.abs());
    }
    let tol = 1e-11;
    let checks = [
        ("N1", "the coefficients N of the pair form a unitary 2x2 matrix", dev[0]),
        ("N2", "V_ds, pair of the project: M/G_P = -(1/2)[(1+2s^2)m^2/(ek eq) - 1 - 3k.q/(ek eq)]", dev[1]),
        ("N3", "V_ds, pair of like members: M/G_P = -[(s^2-c^2) + m^2/(ek eq)]", dev[2]),
        ("N4", "zeugon: density-density and transverse current-current factors", dev[3].max(dev[4])),
        ("N5", "heavy bosons, pair of the project: the factors T, S, L", dev[5].max(dev[6]).max(dev[7])),
    ];
    for (id, what, x) in checks.iter() {
        let v = if *x < tol { "verified" } else { all_ok = false; "FAILS" };
        println!("{:<4} {:<9} largest deviation {:9.2e}   {}", id, v, x, what);
        rows.push((format!("check {}: largest deviation ({})", id, what), format!("{:.3e}", x)));
    }

    // ---------------- Part 2: the benchmark of the project ----------------
    println!();
    println!("PART 2. The benchmark of the project");
    let text = fs::read_to_string("../../../reports/dark/first_breaking_rust.tsv")
        .expect("run from code/rust/pair_forces; the table reports/dark/first_breaking_rust.tsv must exist");
    let m_ds = read_value(&text, "m_ds");
    let ups = read_value(&text, "upsilon_star");
    let m = read_value(&text, "m_star = sqrt(m_ds^2+upsilon_star^2)");
    let gp = read_value(&text, "G_P (broken benchmark)");
    let f = read_value(&text, "f(m_star)");
    let my_g = read_value(&text, "m_Y / g_I = (upsilon_star/m_star) f");
    let (c, s) = (m_ds / m, ups / m);
    let mu = 0.6_f64; // the chemical potential of the benchmark
    let kf = (mu * mu - m * m).sqrt();
    let pi = std::f64::consts::PI;
    let put = |name: &str, x: f64, rows: &mut Vec<(String, String)>| {
        println!("{:<78} {:>18.12}", name, x);
        rows.push((name.to_string(), format!("{:.12e}", x)));
    };
    put("m_ds", m_ds, &mut rows);
    put("upsilon_star", ups, &mut rows);
    put("m_star", m, &mut rows);
    put("G_P", gp, &mut rows);
    put("cosine of the mixing angle, m_ds/m_star", c, &mut rows);
    put("sine of the mixing angle, upsilon_star/m_star", s, &mut rows);
    put("cosine squared", c * c, &mut rows);
    put("sine squared", s * s, &mut rows);
    put("mu_N (benchmark)", mu, &mut rows);
    put("k_F = sqrt(mu_N^2 - m_star^2)", kf, &mut rows);
    put("m_star^2/mu_N^2", m * m / (mu * mu), &mut rows);
    // V_ds in the pair of the project, s-wave (the term with k.q averages to zero)
    let g_pm = |k: f64, q: f64| -> f64 {
        let ee = ((k * k + m * m) * (q * q + m * m)).sqrt();
        0.25 * gp * ((1.0 + 2.0 * s * s) * m * m / ee - 1.0)
    };
    let g_pp = |k: f64, q: f64| -> f64 {
        let ee = ((k * k + m * m) * (q * q + m * m)).sqrt();
        0.25 * gp * ((s * s - c * c) + m * m / ee)
    };
    put("V_ds, pair of the project, coupling for slow particles: G_P s^2/2", g_pm(0.0, 0.0), &mut rows);
    put("V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)", g_pm(kf, kf), &mut rows);
    put("V_ds, pair of the project, coupling at the cutoff (k = q = 1)", g_pm(1.0, 1.0), &mut rows);
    put("V_ds, pair of the project: momentum at which the coupling (k = q) changes sign, sqrt(2) s m_star", 2.0_f64.sqrt() * s * m, &mut rows);
    put("V_ds, pair of the project: coefficient (G_P/4)(1+2s^2) of m_star^2/(ek eq)", 0.25 * gp * (1.0 + 2.0 * s * s), &mut rows);
    put("V_ds, pair of the project: constant term -G_P/4", -0.25 * gp, &mut rows);
    put("V_ds, pair of the project: coefficient -3G_P/4 of k.q/(ek eq)", -0.75 * gp, &mut rows);
    put("V_ds, pair of the project, at the Fermi surface, forward (q = k)", g_pm(kf, kf) - 0.75 * gp * kf * kf / (mu * mu), &mut rows);
    put("V_ds, pair of the project, at the Fermi surface, backward (q = -k)", g_pm(kf, kf) + 0.75 * gp * kf * kf / (mu * mu), &mut rows);
    put("V_ds, pair of like members, coupling for slow particles", g_pp(0.0, 0.0), &mut rows);
    put("V_ds, pair of like members, coupling at the Fermi surface", g_pp(kf, kf), &mut rows);
    put("V_ds, pair of like members, coupling at the cutoff", g_pp(1.0, 1.0), &mut rows);
    put("V_ds at the Fermi surface: like members minus pair of the project", g_pp(kf, kf) - g_pm(kf, kf), &mut rows);
    // the same two numbers from the explicit states (one configuration with q perpendicular to k)
    let e = explicit(&d, [0.0, 0.0, kf], [kf, 0.0, 0.0], m, c, s);
    put("the same from explicit states, pair of the project (q perpendicular to k): -M/2", -0.5 * gp * e.m_v.re, &mut rows);
    put("the same from explicit states, pair of like members: -M/4", -0.25 * gp * e.m_like.re, &mut rows);
    if (-0.5 * gp * e.m_v.re - g_pm(kf, kf)).abs() > 1e-10 || (-0.25 * gp * e.m_like.re - g_pp(kf, kf)).abs() > 1e-10 {
        all_ok = false;
    }
    // gauge bosons, slow particles
    put("f(m_star)", f, &mut rows);
    put("m_Y/g_I", my_g, &mut rows);
    put("check: m_Y/g_I - s f", my_g - s * f, &mut rows);
    put("heavy bosons, slow particles: strength of their Yukawa repulsion in units of the zeugon attraction, 2(1+s^2)", 2.0 * (1.0 + s * s), &mut rows);
    put("gauge bosons, slow particles: the zeugon wins beyond the distance ln(2(1+s^2)) / m_Y; ln(2(1+s^2))", (2.0 * (1.0 + s * s)).ln(), &mut rows);
    put("largest momentum transferred at the Fermi surface, 2 k_F", 2.0 * kf, &mut rows);
    put("half of the difference of the two couplings of V_ds at the Fermi surface", 0.5 * (g_pp(kf, kf) - g_pm(kf, kf)), &mut rows);
    put("heavy bosons, slow particles: contact term g_I^2 s^2/(2 m_Y^2) = 1/(2 f^2)", 1.0 / (2.0 * f * f), &mut rows);
    put("V_ds, slow particles: contact potential -G_P s^2", -gp * s * s, &mut rows);
    put("sum of the two contact terms for slow particles, 1/(2f^2) - G_P s^2", 1.0 / (2.0 * f * f) - gp * s * s, &mut rows);
    put("zeugon: alpha_Z/g_I^2 = 1/(16 pi)", 1.0 / (16.0 * pi), &mut rows);
    put("Bohr radius times g_I^2: 32 pi/m_star", 32.0 * pi / m, &mut rows);
    put("Rydberg energy divided by g_I^4: m_star/(1024 pi^2)", m / (1024.0 * pi * pi), &mut rows);
    put("(mass of the heavy bosons) x (Bohr radius) x g_I", my_g * 32.0 * pi / m, &mut rows);
    if (my_g - s * f).abs() > 1e-10 {
        all_ok = false;
    }

    fs::create_dir_all("../../../reports/pair").expect("create reports/pair");
    let mut out = fs::File::create("../../../reports/pair/forces_rust.tsv").expect("create forces_rust.tsv");
    writeln!(out, "quantity\tvalue").unwrap();
    for (a, b) in rows.iter() {
        writeln!(out, "{}\t{}", a, b).unwrap();
    }
    writeln!(out, "all checks pass (1 = yes)\t{}", if all_ok { 1 } else { 0 }).unwrap();
    println!();
    println!("written reports/pair/forces_rust.tsv");
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECK FAILS" });
    if !all_ok {
        std::process::exit(1);
    }
}
