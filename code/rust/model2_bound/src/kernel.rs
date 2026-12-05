// kernel.rs -- PROJECT gq, second model: the shared machinery of the programs model2_bound and model2_pairing
// (spinors, the factors of the forces between two dark spinors, the functions of the direction, the kernels of
// the radial equations, quadrature, eigenvalues).  It is not a program by itself: each program includes it with
// include!("kernel.rs") (model2_bound) or include!("../../model2_bound/src/kernel.rs") (model2_pairing).  The
// definitions of every symbol are in the head of each of those two programs; this file follows them exactly.
// Rust standard library only.

use std::ops::{Add, Mul, Neg, Sub};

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
    vl: [[Cx; 4]; 4], // -2 [<beta>_1 <beta>_2 + <beta i gammaCh>_1 <beta i gammaCh>_2]: the contact within one member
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
    let mut out = Fac { vds: [[ZERO; 4]; 4], vl: [[ZERO; 4]; 4], yt: [[ZERO; 4]; 4], ys: [[[[ZERO; 3]; 3]; 4]; 4], yp: [[ZERO; 4]; 4], zr: [[ZERO; 4]; 4], zj: [[[[ZERO; 3]; 3]; 4]; 4] };
    for nb in 0..4 {
        for na in 0..4 {
            let (aq, ak) = (&st[nb], &st[na]);
            if with_v2 {
                out.vds[nb][na] = (term(aq, ak, &s1, &s2) - term(aq, ak, &p1, &p2)) * (-2.0);
            }
            out.vl[nb][na] = (term(aq, ak, &s1, &s2) + term(aq, ak, &p1, &p2)) * (-2.0);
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
/// 2: v = vds, 3: zc = zr - zj_ii, 4: gp = c <beta i gammaCh>_1 <beta i gammaCh>_2, 5: zr (the time component of the
/// vector boson alone, needed when it is screened in a medium), 6: vl (the contact within one member, version 2 of
/// the potential);  p = k - q (direct) or k + q (exchange)
const NQ: usize = 7;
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
            mat[5][nb][na] = fac.zr[nb][na];
            mat[6][nb][na] = fac.vl[nb][na];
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
    contact: [f64; NCP],    // Int dx N_v                  (times G, the cross coupling of (+) and (-))
    contact_l: [f64; NCP],  // Int dx N_vl                 (times G_1, the coupling within one member; like pairs)
    vecr: [f64; NCP],       // Int dx N_zc/(q^2+k^2-2qkx)  (times g_V^2), only for q != k
    n1: [f64; NCP],         // N_zc at x = 1, only for q = k
    lim: [f64; NCP],        // (1/2) Int dx (N_zc(x) - N_zc(1))/(1 - x), only for q = k
    heavy: Vec<[[f64; NCP]; 2]>, // for every M = g_A f, form A: Int dx (N_a - N_b/M^2)/(q^2+k^2+M^2-2qkx),
                                 // form B: Int dx (N_a - 4 m^2 N_gp/M^2)/(q^2+k^2+M^2-2qkx)   (times g_A^2)
}
fn pair_kernel(t: &Tools, m: f64, q: f64, k: f64, rest: Option<&Fac>, masses: &[f64], diag: bool) -> (PK, f64) {
    let (n, imag) = numerators(t, m, q, k, rest, -0.25, true, false);
    let mut pk = PK { contact: [0.0; NCP], contact_l: [0.0; NCP], vecr: [0.0; NCP], n1: [0.0; NCP], lim: [0.0; NCP], heavy: vec![[[0.0; NCP]; 2]; masses.len()] };
    for cp in 0..NCP {
        let mut c = 0.0;
        for s in 0..MX {
            c += t.fw[s] * n[cp][2][s];
        }
        pk.contact[cp] = c;
        pk.contact_l[cp] = (0..MX).map(|s| t.fw[s] * n[cp][6][s]).sum::<f64>();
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
fn matrix(gr: &Grid, b: usize, like: bool, g: f64, gl: f64, ga2: f64, ig: usize, form: usize, gv2: f64, m: f64, nonrel: bool) -> (Vec<f64>, usize) {
    let j = SB_J[b];
    let chs = SB_CH[b];
    let nch = chs.len();
    let size = gr.n * nch;
    let mut h = vec![0.0; size * size];
    let pref0 = 1.0 / (2.0 * PI).powi(3);
    let sgn = if like { -1.0 } else { 1.0 };
    // the contact: G (cross coupling) between (+) and (-); G_1 (coupling within one member) between like members
    let gg = if like { gl } else { g };
    for i in 0..gr.n {
        for jj in i..gr.n {
            let p = &gr.pk[pidx(gr.n, i, jj)];
            let pref = pref0 * gr.ks[i] * gr.ks[jj] * (gr.wk[i] * gr.wk[jj]).sqrt();
            for (a, &cb) in chs.iter().enumerate() {
                for (bb, &ck) in chs.iter().enumerate() {
                    let cp = OFF[j] + cb * NCH[j] + ck;
                    let ct = if like { p.contact_l[cp] } else { p.contact[cp] };
                    let mut u = pref * (gg * ct + sgn * ga2 * p.heavy[ig][form][cp]);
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
// eigenvectors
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
