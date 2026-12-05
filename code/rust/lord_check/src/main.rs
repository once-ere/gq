//! lord_check -- PROJECT gq, item [7](ii).
//!
//! An INDEPENDENT check, in floating point, of the equations of Section 4 of
//! E. A. Lord, "General relativity from gauge invariance", Proc. Camb. Phil.
//! Soc. 69, 423 (1971).  It repeats, with a different method and a different
//! language, the exact checks of the Wolfram programs
//! code/wolfram/check_lord_part1.wls and check_lord_part2.wls, and must reach
//! the same verdicts.  It shares no code with them.
//!
//! METHOD.  Complex double-precision numbers, written here from scratch (the
//! standard library only, no external crates).  Quantities at a point are
//! random (a fixed seed, so every run is the same).  A first derivative of a
//! field at the point is an independent random matrix inside the set that
//! Lord's definitions allow.  Where fields must vary in space-time, they are
//! polynomials in the coordinates and derivatives are taken by the five-point
//! central difference, which is exact (up to rounding) for polynomials of
//! degree at most 4 and accurate to about 1e-11 for the smooth rational
//! functions that occur.  A relation "holds" if its largest residual (divided
//! by the size of its terms where finite differences are used) is below the
//! tolerance; it "fails" if it is above 1e-3.  Anything in between is
//! reported as "undecided".
//!
//! LORD'S CONVENTIONS (his symbol -> name here): eta = diag(1,-1,-1,-1) -> ETA;
//! sigma^mu = (1, Pauli) -> sigma_std(); sigmabar = -eps sigma^T eps -> sbar();
//! eps = {{0,1},{-1,0}} -> eps(); gamma^mu = {{0,sigma},{sigmabar,0}} -> gam_up();
//! L4 = diag(L, (L^dag)^-1) -> four(); D_a psi = d_a psi - Gamma_a psi;
//! Gamma_a = (1/2) g a_abc gamma^{bc}; Gamma_{mu nu}^rho with nu the derivative
//! index; T_{mu nu}^rho = Gamma_{mu nu}^rho - Gamma_{nu mu}^rho; R as (4.46).
//! In PROJECT gq: g -> g_Lord, C_ba^e -> C^Lord, Gamma_a -> Gamma^Lord, a_abc -> a^Lord.
//!
//! BUILD AND RUN (from code/rust/lord_check):
//!     cargo run --release
//! OUTPUT: standard output, and reports/lord/checks_rust.tsv of the repository
//! (columns: id, equation, verdict, relative_residual, detail).

use std::fmt::Write as _;
use std::ops::{Add, Mul, Neg, Sub};

const TOL: f64 = 1e-8;
const TOL_FD: f64 = 1e-6; // for checks that use finite differences

// ---------------------------------------------------------------- complex numbers
#[derive(Clone, Copy, Debug, PartialEq)]
struct C {
    re: f64,
    im: f64,
}
impl C {
    const fn new(re: f64, im: f64) -> C {
        C { re, im }
    }
    fn r(x: f64) -> C {
        C::new(x, 0.0)
    }
    fn conj(self) -> C {
        C::new(self.re, -self.im)
    }
    fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    fn inv(self) -> C {
        let d = self.re * self.re + self.im * self.im;
        C::new(self.re / d, -self.im / d)
    }
}
impl Add for C {
    type Output = C;
    fn add(self, o: C) -> C {
        C::new(self.re + o.re, self.im + o.im)
    }
}
impl Sub for C {
    type Output = C;
    fn sub(self, o: C) -> C {
        C::new(self.re - o.re, self.im - o.im)
    }
}
impl Mul for C {
    type Output = C;
    fn mul(self, o: C) -> C {
        C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}
impl Neg for C {
    type Output = C;
    fn neg(self) -> C {
        C::new(-self.re, -self.im)
    }
}
const ZERO: C = C::new(0.0, 0.0);
const ONE: C = C::new(1.0, 0.0);
const I: C = C::new(0.0, 1.0);

// ---------------------------------------------------------------- square complex matrices
#[derive(Clone, Debug)]
struct M {
    n: usize,
    a: Vec<C>, // row-major
}
impl M {
    fn zeros(n: usize) -> M {
        M { n, a: vec![ZERO; n * n] }
    }
    fn id(n: usize) -> M {
        let mut m = M::zeros(n);
        for i in 0..n {
            m.a[i * n + i] = ONE;
        }
        m
    }
    fn from(n: usize, v: &[C]) -> M {
        M { n, a: v.to_vec() }
    }
    fn g(&self, i: usize, j: usize) -> C {
        self.a[i * self.n + j]
    }
    fn s(&mut self, i: usize, j: usize, v: C) {
        self.a[i * self.n + j] = v;
    }
    fn mul(&self, o: &M) -> M {
        let n = self.n;
        let mut r = M::zeros(n);
        for i in 0..n {
            for k in 0..n {
                let x = self.g(i, k);
                if x == ZERO {
                    continue;
                }
                for j in 0..n {
                    r.a[i * n + j] = r.a[i * n + j] + x * o.g(k, j);
                }
            }
        }
        r
    }
    fn add(&self, o: &M) -> M {
        M { n: self.n, a: self.a.iter().zip(&o.a).map(|(x, y)| *x + *y).collect() }
    }
    fn sub(&self, o: &M) -> M {
        M { n: self.n, a: self.a.iter().zip(&o.a).map(|(x, y)| *x - *y).collect() }
    }
    fn sc(&self, c: C) -> M {
        M { n: self.n, a: self.a.iter().map(|x| *x * c).collect() }
    }
    fn dag(&self) -> M {
        let n = self.n;
        let mut r = M::zeros(n);
        for i in 0..n {
            for j in 0..n {
                r.s(i, j, self.g(j, i).conj());
            }
        }
        r
    }
    fn tr_(&self) -> M {
        let n = self.n;
        let mut r = M::zeros(n);
        for i in 0..n {
            for j in 0..n {
                r.s(i, j, self.g(j, i));
            }
        }
        r
    }
    fn trace(&self) -> C {
        (0..self.n).fold(ZERO, |s, i| s + self.g(i, i))
    }
    fn maxabs(&self) -> f64 {
        self.a.iter().fold(0.0, |m, x| m.max(x.abs()))
    }
    /// inverse by Gauss-Jordan elimination with partial pivoting
    fn inv(&self) -> M {
        let n = self.n;
        let mut a = self.clone();
        let mut b = M::id(n);
        for c in 0..n {
            let p = (c..n).max_by(|&i, &j| a.g(i, c).abs().partial_cmp(&a.g(j, c).abs()).unwrap()).unwrap();
            for j in 0..n {
                a.a.swap(c * n + j, p * n + j);
                b.a.swap(c * n + j, p * n + j);
            }
            let d = a.g(c, c).inv();
            for j in 0..n {
                a.s(c, j, a.g(c, j) * d);
                b.s(c, j, b.g(c, j) * d);
            }
            for i in 0..n {
                if i != c {
                    let f = a.g(i, c);
                    for j in 0..n {
                        a.s(i, j, a.g(i, j) - f * a.g(c, j));
                        b.s(i, j, b.g(i, j) - f * b.g(c, j));
                    }
                }
            }
        }
        b
    }
}
fn comm(x: &M, y: &M) -> M {
    x.mul(y).sub(&y.mul(x))
}
/// block-diagonal 4x4 matrix diag(a, b) of two 2x2 matrices
fn blk(a: &M, b: &M) -> M {
    let mut m = M::zeros(4);
    for i in 0..2 {
        for j in 0..2 {
            m.s(i, j, a.g(i, j));
            m.s(i + 2, j + 2, b.g(i, j));
        }
    }
    m
}

// ---------------------------------------------------------------- reproducible random numbers
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64* generator
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0 // uniform in [-1, 1)
    }
    fn c(&mut self) -> C {
        C::new(self.f(), self.f())
    }
}

// ---------------------------------------------------------------- Lord's objects
const ETA: [f64; 4] = [1.0, -1.0, -1.0, -1.0];
fn sigma_std() -> [M; 4] {
    [
        M::id(2),
        M::from(2, &[ZERO, ONE, ONE, ZERO]),
        M::from(2, &[ZERO, -I, I, ZERO]),
        M::from(2, &[ONE, ZERO, ZERO, -ONE]),
    ]
}
fn eps() -> M {
    M::from(2, &[ZERO, ONE, -ONE, ZERO])
}
fn sbar(s: &M) -> M {
    eps().mul(&s.tr_()).mul(&eps()).sc(-ONE) // (1.2)
}
fn gam_up(sig: &[M; 4]) -> [M; 4] {
    let mk = |a: usize| {
        let mut m = M::zeros(4);
        let sb = sbar(&sig[a]);
        for i in 0..2 {
            for j in 0..2 {
                m.s(i, j + 2, sig[a].g(i, j));
                m.s(i + 2, j, sb.g(i, j));
            }
        }
        m
    };
    [mk(0), mk(1), mk(2), mk(3)]
}
fn lower(g: &[M; 4]) -> [M; 4] {
    [g[0].sc(C::r(ETA[0])), g[1].sc(C::r(ETA[1])), g[2].sc(C::r(ETA[2])), g[3].sc(C::r(ETA[3]))]
}
/// gamma^{ab} = (gamma^a gamma^b - gamma^b gamma^a)/2
fn pair(g: &[M; 4], a: usize, b: usize) -> M {
    comm(&g[a], &g[b]).sc(C::r(0.5))
}
fn rand_sl2(r: &mut Rng) -> M {
    loop {
        let (a, b, c) = (r.c(), r.c(), r.c());
        if a.abs() > 0.2 {
            let d = (ONE + b * c) * a.inv();
            return M::from(2, &[a, b, c, d]);
        }
    }
}
fn rand_sl2alg(r: &mut Rng) -> M {
    let (p, q, s) = (r.c(), r.c(), r.c());
    M::from(2, &[p, q, s, -p])
}
fn four(l: &M) -> M {
    blk(l, &l.dag().inv())
}
/// a derivative d L4 allowed by L4 = diag(L, (L^dag)^-1): L4 diag(Z, -Z^dag), Z traceless
fn dfour(l4: &M, r: &mut Rng) -> M {
    let z = rand_sl2alg(r);
    l4.mul(&blk(&z, &z.dag().sc(-ONE)))
}
fn conj_sig(s: &M, sig: &[M; 4]) -> [M; 4] {
    let f = |a: usize| s.mul(&sig[a]).mul(&s.dag());
    [f(0), f(1), f(2), f(3)]
}
/// Lambda_nu^mu from (1.8): sum_nu Lambda_nu^mu L sigma^nu L^dag = sigma^mu; returned as lam[nu][mu]
fn lambda_of(l: &M, sig: &[M; 4]) -> [[f64; 4]; 4] {
    // K[nu][rho] = (1/2) tr(L sigma^nu L^dag sigmabar_rho), sigmabar_rho = eta_rho sigmabar^rho
    let mut k = M::zeros(4);
    for nu in 0..4 {
        let x = l.mul(&sig[nu]).mul(&l.dag());
        for rho in 0..4 {
            k.s(nu, rho, x.mul(&sbar(&sig[rho])).trace() * C::r(0.5 * ETA[rho]));
        }
    }
    let ki = k.inv();
    let mut lam = [[0.0; 4]; 4];
    for nu in 0..4 {
        for mu in 0..4 {
            lam[nu][mu] = ki.g(mu, nu).re; // Lambda = (K^-1)^T
        }
    }
    lam
}
fn inv4(m: &[[f64; 4]; 4]) -> [[f64; 4]; 4] {
    let mut x = M::zeros(4);
    for i in 0..4 {
        for j in 0..4 {
            x.s(i, j, C::r(m[i][j]));
        }
    }
    let y = x.inv();
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = y.g(i, j).re;
        }
    }
    r
}

// ---------------------------------------------------------------- reporting
struct Report {
    rows: Vec<(String, String, String, f64, String)>,
}
impl Report {
    fn add(&mut self, id: &str, eq: &str, verdict: &str, res: f64, detail: &str) {
        println!("{:7}{:15}{:44}{:10.2e}  {}", id, eq, verdict, res, detail);
        self.rows.push((id.into(), eq.into(), verdict.into(), res, detail.into()));
    }
}
fn rel(res: f64, scale: f64) -> f64 {
    res / scale.max(1e-300)
}
fn verdict(printed: f64, corrected: Option<f64>, tol: f64) -> String {
    if printed < tol {
        "holds as printed".into()
    } else if printed > 1e-3 {
        match corrected {
            Some(c) if c < tol => "FAILS as printed; holds after correction".into(),
            _ => "FAILS".into(),
        }
    } else {
        "undecided".into()
    }
}

// ---------------------------------------------------------------- polynomial fields in 4 variables
/// a real polynomial of degree <= 2: c0 + c1.x + x.c2.x
#[derive(Clone)]
struct P2 {
    c0: f64,
    c1: [f64; 4],
    c2: [[f64; 4]; 4],
}
impl P2 {
    fn rand(r: &mut Rng, s: f64) -> P2 {
        let mut c2 = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in i..4 {
                c2[i][j] = r.f() * s;
            }
        }
        P2 { c0: r.f() * s, c1: [r.f() * s, r.f() * s, r.f() * s, r.f() * s], c2 }
    }
    fn at(&self, x: &[f64; 4]) -> f64 {
        let mut v = self.c0;
        for i in 0..4 {
            v += self.c1[i] * x[i];
            for j in 0..4 {
                v += self.c2[i][j] * x[i] * x[j];
            }
        }
        v
    }
}
/// five-point central difference of a vector-valued function along coordinate k at the point x
fn d5<F: Fn(&[f64; 4]) -> Vec<f64>>(f: &F, x: &[f64; 4], k: usize, h: f64) -> Vec<f64> {
    let sh = |t: f64| {
        let mut y = *x;
        y[k] += t;
        f(&y)
    };
    let (a, b, c, d) = (sh(-2.0 * h), sh(-h), sh(h), sh(2.0 * h));
    (0..a.len()).map(|i| (a[i] - 8.0 * b[i] + 8.0 * c[i] - d[i]) / (12.0 * h)).collect()
}

fn main() {
    let mut rep = Report { rows: vec![] };
    let mut r = Rng(0x9E3779B97F4A7C15 ^ 19711971);
    let ss = sigma_std();
    let gstd = gam_up(&ss);
    let mv = |m: &M, v: &[C]| -> Vec<C> { (0..4).map(|i| (0..4).fold(ZERO, |s, j| s + m.g(i, j) * v[j])).collect() };

    // ---------------- the restriction on sigma^a(x), and (1.14), (1.16)
    {
        let clifford_res = |g: &[M; 4]| -> f64 {
            let mut res = 0.0_f64;
            for a in 0..4 {
                for b in 0..4 {
                    let e = if a == b { ETA[a] } else { 0.0 };
                    let x = g[a].mul(&g[b]).add(&g[b].mul(&g[a])).sc(C::r(0.5)).sub(&M::id(4).sc(C::r(e)));
                    res = res.max(x.maxabs());
                }
            }
            res
        };
        let s = rand_sl2(&mut r);
        let res = clifford_res(&gam_up(&conj_sig(&s, &ss)));
        let mut hs: Vec<M> = vec![];
        for _ in 0..4 {
            let (p, q, b) = (r.f(), r.f(), r.c());
            hs.push(M::from(2, &[C::r(p), b, b.conj(), C::r(q)]));
        }
        let resh = clifford_res(&gam_up(&[hs[0].clone(), hs[1].clone(), hs[2].clone(), hs[3].clone()]));
        let v = if res < TOL && resh > 1e-3 { "FAILS as stated; holds after restriction" } else { "undecided" };
        rep.add("R1", "(4.2) text", v, resh, &format!("random Hermitian set: Clifford residual {:.2e}; sigma = S sigma_std S^dag: {:.2e}", resh, res));

        let cc = blk(&eps(), &eps().sc(-ONE));
        let mut res = 0.0_f64;
        for a in 0..4 {
            res = res.max(cc.mul(&gstd[a]).mul(&cc.inv()).add(&gstd[a].tr_()).maxabs());
        }
        rep.add("R2", "(1.14)", &verdict(res, None, TOL), res, "C gamma C^-1 = -gamma^T");
        let l = rand_sl2(&mut r);
        let lam = lambda_of(&l, &ss);
        let l4 = four(&l);
        let mut res = 0.0_f64;
        for mu in 0..4 {
            let mut s = M::zeros(4);
            for nu in 0..4 {
                s = s.add(&l4.mul(&gstd[nu]).mul(&l4.inv()).sc(C::r(lam[nu][mu])));
            }
            res = res.max(s.sub(&gstd[mu]).maxabs());
        }
        rep.add("R3", "(1.16)", &verdict(res, None, TOL), res, "Lambda L4 gamma L4^-1 = gamma");
    }

    // ---------------- (4.14): candidate laws for Gamma_a under the Lorentz rotation
    {
        let s = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s, &ss));
        let l0 = rand_sl2(&mut r);
        let li = inv4(&lambda_of(&l0, &ss)); // d'_a = sum_b li[a][b] d_b
        let l4 = four(&s.mul(&l0).mul(&s.inv()));
        let l4i = l4.inv();
        let dl4: Vec<M> = (0..4).map(|_| dfour(&l4, &mut r)).collect();
        let psi: Vec<C> = (0..4).map(|_| r.c()).collect();
        let dpsi: Vec<Vec<C>> = (0..4).map(|_| (0..4).map(|_| r.c()).collect()).collect();
        let gam: Vec<M> = (0..4).map(|_| (0..16).fold(M::zeros(4), |m, k| m.add(&pair(&gu, k / 4, k % 4).sc(r.c())))).collect();
        let lpsi = mv(&l4, &psi);
        let dpsip: Vec<Vec<C>> = (0..4)
            .map(|a| {
                let mut v = vec![ZERO; 4];
                for b in 0..4 {
                    let (t1, t2) = (mv(&dl4[b], &psi), mv(&l4, &dpsi[b]));
                    for i in 0..4 {
                        v[i] = v[i] + (t1[i] + t2[i]) * C::r(li[a][b]);
                    }
                }
                v
            })
            .collect();
        let rhs: Vec<Vec<C>> = (0..4)
            .map(|a| {
                let mut v = vec![ZERO; 4];
                for b in 0..4 {
                    let gp = mv(&gam[b], &psi);
                    let t = mv(&l4, &(0..4).map(|i| dpsi[b][i] - gp[i]).collect::<Vec<C>>());
                    for i in 0..4 {
                        v[i] = v[i] + t[i] * C::r(li[a][b]);
                    }
                }
                v
            })
            .collect();
        let residual = |gp: &Vec<M>| -> f64 {
            let mut m = 0.0_f64;
            for a in 0..4 {
                let t = mv(&gp[a], &lpsi);
                for i in 0..4 {
                    m = m.max((dpsip[a][i] - t[i] - rhs[a][i]).abs());
                }
            }
            m
        };
        let rot = |b: usize| l4.mul(&gam[b]).mul(&l4i);
        let lterm = |b: usize| l4.mul(&l4i.mul(&dl4[b]).mul(&l4i).sc(-ONE)); // L (d_b L^-1)
        let dterm = |b: usize| dl4[b].mul(&l4i); // (d_b L) L^-1
        let sum_li = |a: usize, f: &dyn Fn(usize) -> M| -> M { (0..4).fold(M::zeros(4), |s, b| s.add(&f(b).sc(C::r(li[a][b])))) };
        let printed_old: Vec<M> = (0..4).map(|a| sum_li(a, &rot).add(&lterm(a))).collect();
        let printed_new: Vec<M> = (0..4).map(|a| sum_li(a, &|b| rot(b).add(&lterm(b)))).collect();
        let corrected: Vec<M> = (0..4).map(|a| sum_li(a, &|b| rot(b).add(&dterm(b)))).collect();
        let (r1, r2, r3) = (residual(&printed_old), residual(&printed_new), residual(&corrected));
        rep.add("R4", "(4.14)", &verdict(r1.min(r2), Some(r3), TOL), r1.min(r2),
            &format!("printed (old d_a) {:.2e}; printed (new d'_a) {:.2e}; corrected +(d'_a L)L^-1 {:.2e}", r1, r2, r3));
    }

    // ---------------- (4.31): local change of representation
    {
        let s0 = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s0, &ss));
        let s4 = four(&rand_sl2(&mut r));
        let s4i = s4.inv();
        let ds: Vec<M> = (0..4).map(|_| dfour(&s4, &mut r)).collect();
        let psi: Vec<C> = (0..4).map(|_| r.c()).collect();
        let dpsi: Vec<Vec<C>> = (0..4).map(|_| (0..4).map(|_| r.c()).collect()).collect();
        let gam: Vec<M> = (0..4).map(|_| (0..16).fold(M::zeros(4), |m, k| m.add(&pair(&gu, k / 4, k % 4).sc(r.c())))).collect();
        let res = |sign: f64| -> f64 {
            // sign = +1: corrected +(d S) S^-1 ; sign = -1: printed + S d S^-1 = -(d S) S^-1
            let mut m = 0.0_f64;
            for a in 0..4 {
                let gp = s4.mul(&gam[a]).mul(&s4i).add(&ds[a].mul(&s4i).sc(C::r(sign)));
                let (l1, l2, l3) = (mv(&ds[a], &psi), mv(&s4, &dpsi[a]), mv(&gp, &mv(&s4, &psi)));
                let gpsi = mv(&gam[a], &psi);
                let rhs = mv(&s4, &(0..4).map(|i| dpsi[a][i] - gpsi[i]).collect::<Vec<C>>());
                for i in 0..4 {
                    m = m.max((l1[i] + l2[i] - l3[i] - rhs[i]).abs());
                }
            }
            m
        };
        let (rp, rc) = (res(-1.0), res(1.0));
        rep.add("R5", "(4.31)", &verdict(rp, Some(rc), TOL), rp, &format!("printed +S d_a S^-1 {:.2e}; corrected +(d_a S)S^-1 {:.2e}", rp, rc));
    }

    // ---------------- (4.15) inversion, (4.32) coefficient, (4.19), (4.20), (4.24)
    {
        let gcoup = 1.3;
        let s0 = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s0, &ss));
        let gl = lower(&gu);
        let mut a = [[[ZERO; 4]; 4]; 4]; // a_{abc}, antisymmetric in b, c
        for i in 0..4 {
            for b in 0..4 {
                for c in (b + 1)..4 {
                    let v = r.c();
                    a[i][b][c] = v;
                    a[i][c][b] = -v;
                }
            }
        }
        let gam: Vec<M> = (0..4)
            .map(|i| (0..16).fold(M::zeros(4), |m, k| m.add(&pair(&gu, k / 4, k % 4).sc(a[i][k / 4][k % 4] * C::r(0.5 * gcoup)))))
            .collect();
        let mut res = 0.0_f64;
        for i in 0..4 {
            for d in 0..4 {
                for e in 0..4 {
                    let p = pair(&gl, d, e).mul(&gam[i]).trace() * C::r(-1.0 / (4.0 * gcoup));
                    res = res.max((p - a[i][d][e]).abs());
                }
            }
        }
        rep.add("R6", "(4.15) inv.", &verdict(res, None, TOL), res, "a_ade = -(1/(4g)) tr(gamma_de Gamma_a)");

        // (4.32): with the corrected (4.31), fit c in delta a_ibc = c tr[gamma'_bc (d_i S) S^-1]
        let s4 = four(&rand_sl2(&mut r));
        let s4i = s4.inv();
        let ds: Vec<M> = (0..4).map(|_| dfour(&s4, &mut r)).collect();
        let gln = [s4.mul(&gl[0]).mul(&s4i), s4.mul(&gl[1]).mul(&s4i), s4.mul(&gl[2]).mul(&s4i), s4.mul(&gl[3]).mul(&s4i)];
        let (mut num, mut den) = (ZERO, 0.0);
        let mut pairs_db = vec![];
        for i in 0..4 {
            let gp = s4.mul(&gam[i]).mul(&s4i).add(&ds[i].mul(&s4i));
            for b in 0..4 {
                for c in 0..4 {
                    let delta = pair(&gln, b, c).mul(&gp).trace() * C::r(-1.0 / (4.0 * gcoup)) - a[i][b][c];
                    let basis = pair(&gln, b, c).mul(&ds[i]).mul(&s4i).trace();
                    num = num + delta * basis.conj();
                    den += basis.abs().powi(2);
                    pairs_db.push((delta, basis));
                }
            }
        }
        let cfit = C::new(num.re / den, num.im / den);
        let fit_res = pairs_db.iter().fold(0.0_f64, |m, (d, b)| m.max((*d - cfit * *b).abs()));
        // printed: delta a = -(1/g) tr[gamma (S d S^-1)] = +(1/g) tr[gamma (d S) S^-1]
        let (printed_c, corr_c) = (1.0 / gcoup, -1.0 / (4.0 * gcoup));
        let (rp, rcor) = ((cfit - C::r(printed_c)).abs(), (cfit - C::r(corr_c)).abs().max(fit_res));
        rep.add("R7", "(4.32)", &verdict(rp, Some(rcor), TOL), rp,
            &format!("fitted coefficient of tr[gamma_bc (d_a S)S^-1] = {:.10} {:+.1e}i (fit residual {:.1e}); printed means +1/g = {:.10}; correct -1/(4g) = {:.10}", cfit.re, cfit.im, fit_res, printed_c, corr_c));

        // (4.19), (4.20), (4.24) with d_a gamma_b = [Y_a, gamma_b]
        let y: Vec<M> = (0..4)
            .map(|_| {
                let z = rand_sl2alg(&mut r);
                four(&s0).mul(&blk(&z, &z.dag().sc(-ONE))).mul(&four(&s0).inv())
            })
            .collect();
        let mut csol = [[[ZERO; 4]; 4]; 4]; // [b][a][e] = C_ba^e
        let mut res19 = 0.0_f64;
        for i in 0..4 {
            for b in 0..4 {
                let x = comm(&y[i], &gl[b]).sub(&comm(&gam[i], &gl[b]));
                for e in 0..4 {
                    csol[b][i][e] = x.mul(&gu[e]).trace() * C::r(0.25);
                }
                let recon = (0..4).fold(M::zeros(4), |m, e| m.add(&gl[e].sc(csol[b][i][e])));
                res19 = res19.max(x.sub(&recon).maxabs());
            }
        }
        rep.add("R8", "(4.19)", &verdict(res19, None, TOL), res19, "C chosen so that D_a gamma_b = 0");
        let (mut rp20, mut rc20, mut r24) = (0.0_f64, 0.0_f64, 0.0_f64);
        for b in 0..4 {
            for i in 0..4 {
                for e in 0..4 {
                    let tr = comm(&y[i], &gl[b]).mul(&gu[e]).trace();
                    let ae = a[i][b][e] * C::r(ETA[e]); // a_ib^e
                    rp20 = rp20.max((csol[b][i][e] - (ae * C::r(gcoup) + tr * C::r(0.5))).abs());
                    rc20 = rc20.max((csol[b][i][e] - (ae * C::r(2.0 * gcoup) + tr * C::r(0.25))).abs());
                    r24 = r24.max((csol[b][i][e] * C::r(ETA[e]) + csol[e][i][b] * C::r(ETA[b])).abs());
                }
            }
        }
        rep.add("R9", "(4.20)", &verdict(rp20, Some(rc20), TOL), rp20, &format!("printed g a + (1/2)tr {:.2e}; corrected 2 g a + (1/4)tr {:.2e}", rp20, rc20));
        rep.add("R10", "(4.24)", &verdict(r24, None, TOL), r24, "C_bae = -C_eab");
    }

    // ---------------- (4.21)-(4.23): the non-tensor term under the Lorentz rotation
    {
        let s = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s, &ss));
        let gl = lower(&gu);
        let l0 = rand_sl2(&mut r);
        let li = inv4(&lambda_of(&l0, &ss));
        let l4 = four(&s.mul(&l0).mul(&s.inv()));
        let l4i = l4.inv();
        let dl: Vec<M> = (0..4).map(|_| dfour(&l4, &mut r)).collect();
        let (mut rp, mut rc) = (0.0_f64, 0.0_f64);
        for a in 0..4 {
            for b in 0..4 {
                for e in 0..4 {
                    let gbe = comm(&gl[b], &gu[e]).sc(C::r(0.5));
                    let exact = (0..4).fold(ZERO, |sm, f| sm + comm(&dl[f].mul(&l4i), &gl[b]).mul(&gu[e]).trace() * C::r(0.5 * li[a][f]));
                    let corrected = (0..4).fold(ZERO, |sm, f| sm + gbe.mul(&dl[f]).mul(&l4i).trace() * C::r(li[a][f]));
                    let printed = gbe.mul(&l4.mul(&l4i.mul(&dl[a]).mul(&l4i).sc(-ONE))).trace() * C::r(0.5);
                    rp = rp.max((exact - printed).abs());
                    rc = rc.max((exact - corrected).abs());
                }
            }
        }
        rep.add("R11", "(4.23)", &verdict(rp, Some(rc), TOL), rp, &format!("printed +(1/2)tr[gamma_b^e L d_a L^-1] {:.2e}; corrected (L^-1)_a^f tr[gamma_b^e (d_f L)L^-1] {:.2e}", rp, rc));
    }

    // ---------------- (4.45),(4.46),(4.50),(4.51): an arbitrary quadratic connection (real)
    {
        let gp: Vec<P2> = (0..64).map(|_| P2::rand(&mut r, 0.5)).collect();
        let gam = |x: &[f64; 4]| -> Vec<f64> { gp.iter().map(|p| p.at(x)).collect() }; // index m*16+n*4+r
        let gi = |m: usize, n: usize, rr: usize| m * 16 + n * 4 + rr;
        let h = 1e-2;
        let riem = |x: &[f64; 4]| -> Vec<f64> {
            let g = gam(x);
            let dg: Vec<Vec<f64>> = (0..4).map(|k| d5(&gam, x, k, h)).collect();
            let mut out = vec![0.0; 256];
            for m in 0..4 {
                for n in 0..4 {
                    for rr in 0..4 {
                        for s in 0..4 {
                            let mut v = dg[n][gi(rr, m, s)] - dg[m][gi(rr, n, s)];
                            for l in 0..4 {
                                v += g[gi(rr, m, l)] * g[gi(l, n, s)] - g[gi(rr, n, l)] * g[gi(l, m, s)];
                            }
                            out[m * 64 + n * 16 + rr * 4 + s] = v;
                        }
                    }
                }
            }
            out
        };
        let tor = |x: &[f64; 4]| -> Vec<f64> {
            let g = gam(x);
            let mut out = vec![0.0; 64];
            for m in 0..4 {
                for n in 0..4 {
                    for rr in 0..4 {
                        out[gi(m, n, rr)] = g[gi(m, n, rr)] - g[gi(n, m, rr)];
                    }
                }
            }
            out
        };
        let x0 = [0.0; 4];
        let (g0, rr0, t0) = (gam(&x0), riem(&x0), tor(&x0));
        let vp: Vec<P2> = (0..4).map(|_| P2::rand(&mut r, 0.7)).collect();
        let vfun = |y: &[f64; 4]| -> Vec<f64> { vp.iter().map(|p| p.at(y)).collect() };
        let dv = |x: &[f64; 4]| -> Vec<f64> {
            let g = gam(x);
            let v = vfun(x);
            let mut out = vec![0.0; 16];
            for n in 0..4 {
                let dvn = d5(&vfun, x, n, h);
                for rr in 0..4 {
                    let mut s = dvn[rr];
                    for sg in 0..4 {
                        s -= g[gi(rr, n, sg)] * v[sg];
                    }
                    out[n * 4 + rr] = s;
                }
            }
            out
        };
        let dv0 = dv(&x0);
        let ddv: Vec<Vec<f64>> = (0..4).map(|m| d5(&dv, &x0, m, h)).collect();
        let v0 = vfun(&x0);
        let (mut res, mut scale) = (0.0_f64, 0.0_f64);
        for m in 0..4 {
            for n in 0..4 {
                for rr in 0..4 {
                    let covd = |mm: usize, nn: usize| -> f64 {
                        let mut s = ddv[mm][nn * 4 + rr];
                        for sg in 0..4 {
                            s -= g0[gi(nn, mm, sg)] * dv0[sg * 4 + rr] + g0[gi(rr, mm, sg)] * dv0[nn * 4 + sg];
                        }
                        s
                    };
                    let lhs = covd(m, n) - covd(n, m);
                    let rhs: f64 = (0..4).map(|s| rr0[m * 64 + n * 16 + rr * 4 + s] * v0[s] + t0[gi(m, n, s)] * dv0[s * 4 + rr]).sum();
                    res = res.max((lhs - rhs).abs());
                    scale = scale.max(lhs.abs());
                }
            }
        }
        rep.add("R12", "(4.45),(4.46)", &verdict(rel(res, scale), None, TOL_FD), rel(res, scale), "commutator on a covector, arbitrary connection");
        let dr: Vec<Vec<f64>> = (0..4).map(|l| d5(&riem, &x0, l, h)).collect();
        let dt: Vec<Vec<f64>> = (0..4).map(|l| d5(&tor, &x0, l, h)).collect();
        let ri = |m: usize, n: usize, rr: usize, s: usize| m * 64 + n * 16 + rr * 4 + s;
        let cov_r = |l: usize, m: usize, n: usize, rr: usize, s: usize| -> f64 {
            let mut v = dr[l][ri(m, n, rr, s)];
            for p in 0..4 {
                v -= g0[gi(m, l, p)] * rr0[ri(p, n, rr, s)] + g0[gi(n, l, p)] * rr0[ri(m, p, rr, s)] + g0[gi(rr, l, p)] * rr0[ri(m, n, p, s)]
                    - g0[gi(p, l, s)] * rr0[ri(m, n, rr, p)];
            }
            v
        };
        let cov_t = |l: usize, m: usize, n: usize, rr: usize| -> f64 {
            let mut v = dt[l][gi(m, n, rr)];
            for p in 0..4 {
                v -= g0[gi(m, l, p)] * t0[gi(p, n, rr)] + g0[gi(n, l, p)] * t0[gi(m, p, rr)] - g0[gi(p, l, rr)] * t0[gi(m, n, p)];
            }
            v
        };
        let (mut r50p, mut r50c, mut s50, mut r51p, mut r51c, mut s51) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for l in 0..4 {
            for m in 0..4 {
                for n in 0..4 {
                    for s in 0..4 {
                        for rr in 0..4 {
                            let lhs = cov_r(l, m, n, rr, s) + cov_r(m, n, l, rr, s) + cov_r(n, l, m, rr, s);
                            let tr_: f64 = (0..4)
                                .map(|a| t0[gi(l, m, a)] * rr0[ri(n, a, rr, s)] + t0[gi(m, n, a)] * rr0[ri(l, a, rr, s)] + t0[gi(n, l, a)] * rr0[ri(m, a, rr, s)])
                                .sum();
                            r50p = r50p.max((lhs + tr_).abs());
                            r50c = r50c.max((lhs - tr_).abs());
                            s50 = s50.max(lhs.abs());
                        }
                        let lhs51 = rr0[ri(l, m, n, s)] + rr0[ri(m, n, l, s)] + rr0[ri(n, l, m, s)];
                        let tt: f64 = (0..4)
                            .map(|a| t0[gi(l, m, a)] * t0[gi(n, a, s)] + t0[gi(m, n, a)] * t0[gi(l, a, s)] + t0[gi(n, l, a)] * t0[gi(m, a, s)])
                            .sum();
                        let dts = cov_t(l, m, n, s) + cov_t(m, n, l, s) + cov_t(n, l, m, s);
                        r51p = r51p.max((lhs51 + dts + tt).abs());
                        r51c = r51c.max((lhs51 - dts - tt).abs());
                        s51 = s51.max(lhs51.abs());
                    }
                }
            }
        }
        rep.add("R13", "(4.50)", &verdict(rel(r50p, s50), Some(rel(r50c, s50)), TOL_FD), rel(r50p, s50),
            &format!("printed sign {:.2e}; opposite sign {:.2e}", rel(r50p, s50), rel(r50c, s50)));
        rep.add("R14", "(4.51)", &verdict(rel(r51p, s51), Some(rel(r51c, s51)), TOL_FD), rel(r51p, s51),
            &format!("printed sign {:.2e}; opposite sign {:.2e}", rel(r51p, s51), rel(r51c, s51)));
    }

    // ---------------- (4.43) and (4.48): a frame h(x), and C(x) or a(x); the affine connection of (4.37)
    {
        let hp: Vec<P2> = (0..16).map(|_| P2::rand(&mut r, 0.08)).collect();
        let hmat = |x: &[f64; 4]| -> [[f64; 4]; 4] {
            let mut m = [[0.0; 4]; 4];
            for a in 0..4 {
                for mu in 0..4 {
                    m[a][mu] = (if a == mu { 1.0 } else { 0.0 }) + hp[a * 4 + mu].at(x);
                }
            }
            m
        };
        let hvec = |x: &[f64; 4]| -> Vec<f64> { hmat(x).iter().flatten().copied().collect() };
        let h = 1e-3;
        // Gamma_{mu nu}^rho = h^b_mu h^a_nu (C_ba^e h_e^rho - h_a^l partial_l h_b^rho); c[b*16+a*4+e] = C_{bae}
        let gamma_aff = |x: &[f64; 4], cfun: &dyn Fn(&[f64; 4]) -> Vec<f64>| -> Vec<f64> {
            let hm = hmat(x);
            let hi = inv4(&hm); // hi[mu][a] = h^a_mu
            let dh: Vec<Vec<f64>> = (0..4).map(|l| d5(&hvec, x, l, h)).collect();
            let c = cfun(x);
            let mut out = vec![0.0; 64];
            for m in 0..4 {
                for n in 0..4 {
                    for rr in 0..4 {
                        let mut s = 0.0;
                        for a in 0..4 {
                            for b in 0..4 {
                                let mut inner = 0.0;
                                for e in 0..4 {
                                    inner += c[b * 16 + a * 4 + e] * ETA[e] * hm[e][rr];
                                }
                                for l in 0..4 {
                                    inner -= hm[a][l] * dh[l][b * 4 + rr];
                                }
                                s += hi[m][b] * hi[n][a] * inner;
                            }
                        }
                        out[m * 16 + n * 4 + rr] = s;
                    }
                }
            }
            out
        };
        let cp: Vec<P2> = (0..64).map(|_| P2::rand(&mut r, 0.3)).collect();
        let cfun = |x: &[f64; 4]| -> Vec<f64> {
            let mut c = vec![0.0; 64];
            for b in 0..4 {
                for a in 0..4 {
                    for e in (b + 1)..4 {
                        let v = cp[b * 16 + a * 4 + e].at(x);
                        c[b * 16 + a * 4 + e] = v;
                        c[e * 16 + a * 4 + b] = -v;
                    }
                }
            }
            c
        };
        let x0 = [0.0; 4];
        let g0 = gamma_aff(&x0, &cfun);
        let gdn = |x: &[f64; 4]| -> Vec<f64> {
            let hm = hmat(x);
            let mut gup = [[0.0; 4]; 4];
            for m in 0..4 {
                for n in 0..4 {
                    for a in 0..4 {
                        gup[m][n] += hm[a][m] * ETA[a] * hm[a][n];
                    }
                }
            }
            inv4(&gup).iter().flatten().copied().collect()
        };
        let gd0 = gdn(&x0);
        let dgd: Vec<Vec<f64>> = (0..4).map(|l| d5(&gdn, &x0, l, h)).collect();
        let gup0 = inv4(&{
            let mut m = [[0.0; 4]; 4];
            for i in 0..4 {
                for j in 0..4 {
                    m[i][j] = gd0[i * 4 + j];
                }
            }
            m
        });
        let (mut rc, mut r43, mut r43o, mut sc) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for n in 0..4 {
            for rr in 0..4 {
                for s in 0..4 {
                    let mut v = dgd[n][rr * 4 + s];
                    for l in 0..4 {
                        v -= g0[rr * 16 + n * 4 + l] * gd0[l * 4 + s] + g0[s * 16 + n * 4 + l] * gd0[rr * 4 + l];
                    }
                    rc = rc.max(v.abs());
                }
            }
        }
        let tl = |a: usize, b: usize, c: usize| -> f64 { (0..4).map(|l| (g0[a * 16 + b * 4 + l] - g0[b * 16 + a * 4 + l]) * gd0[l * 4 + c]).sum() };
        for m in 0..4 {
            for n in 0..4 {
                for rr in 0..4 {
                    let sym = 0.5 * (g0[m * 16 + n * 4 + rr] + g0[n * 16 + m * 4 + rr]);
                    let (mut p, mut o) = (0.0, 0.0);
                    for s in 0..4 {
                        let ch = dgd[n][s * 4 + m] + dgd[m][n * 4 + s] - dgd[s][m * 4 + n];
                        p += 0.5 * gup0[rr][s] * (ch + tl(n, s, m) + tl(m, s, n));
                        o += 0.5 * gup0[rr][s] * (ch - tl(n, s, m) - tl(m, s, n));
                    }
                    r43 = r43.max((sym - p).abs());
                    r43o = r43o.max((sym - o).abs());
                    sc = sc.max(sym.abs());
                }
            }
        }
        rep.add("R15", "(4.43) text", &verdict(rc, None, TOL_FD), rc, "D_mu g_{rho sigma} = 0 for C skew");
        rep.add("R16", "(4.43)", &verdict(rel(r43, sc), Some(rel(r43o, sc)), TOL_FD), rel(r43, sc),
            &format!("printed torsion terms {:.2e}; opposite sign {:.2e}", rel(r43, sc), rel(r43o, sc)));

        // (4.48): gamma constant, a(x) random, Gamma_a = (1/2) g a_abc gamma^{bc}, C_{bae} = factor g a_{abe}
        let gcoup = 0.7;
        let ap: Vec<P2> = (0..64).map(|_| P2::rand(&mut r, 0.3)).collect();
        let afun = |x: &[f64; 4]| -> Vec<f64> {
            let mut a = vec![0.0; 64];
            for i in 0..4 {
                for b in 0..4 {
                    for c in (b + 1)..4 {
                        let v = ap[i * 16 + b * 4 + c].at(x);
                        a[i * 16 + b * 4 + c] = v;
                        a[i * 16 + c * 4 + b] = -v;
                    }
                }
            }
            a
        };
        let pairs: Vec<M> = (0..16).map(|k| pair(&gstd, k / 4, k % 4)).collect();
        let gsp = |x: &[f64; 4]| -> Vec<f64> {
            let a = afun(x);
            let hi = inv4(&hmat(x));
            let mut out = vec![0.0; 4 * 32];
            for mu in 0..4 {
                let mut m = M::zeros(4);
                for i in 0..4 {
                    let gi_ = (0..16).fold(M::zeros(4), |acc, k| acc.add(&pairs[k].sc(C::r(0.5 * gcoup * a[i * 16 + k]))));
                    m = m.add(&gi_.sc(C::r(hi[mu][i])));
                }
                for k in 0..16 {
                    out[mu * 32 + 2 * k] = m.a[k].re;
                    out[mu * 32 + 2 * k + 1] = m.a[k].im;
                }
            }
            out
        };
        let tomat = |v: &[f64], mu: usize| -> M { M { n: 4, a: (0..16).map(|k| C::new(v[mu * 32 + 2 * k], v[mu * 32 + 2 * k + 1])).collect() } };
        let gs0 = gsp(&x0);
        let dgs: Vec<Vec<f64>> = (0..4).map(|l| d5(&gsp, &x0, l, h)).collect();
        let fmn = |m: usize, n: usize| -> M { tomat(&dgs[n], m).sub(&tomat(&dgs[m], n)).add(&comm(&tomat(&gs0, m), &tomat(&gs0, n))) };
        let hm0 = hmat(&x0);
        let kfit = |factor: f64| -> (f64, f64) {
            let cf = |x: &[f64; 4]| -> Vec<f64> {
                let a = afun(x);
                let mut c = vec![0.0; 64];
                for b in 0..4 {
                    for i in 0..4 {
                        for e in 0..4 {
                            c[b * 16 + i * 4 + e] = factor * gcoup * a[i * 16 + b * 4 + e];
                        }
                    }
                }
                c
            };
            let gaff = |x: &[f64; 4]| gamma_aff(x, &cf);
            let ga0 = gaff(&x0);
            let dga: Vec<Vec<f64>> = (0..4).map(|l| d5(&gaff, &x0, l, h)).collect();
            let (mut num, mut den) = (0.0, 0.0);
            let mut terms = vec![];
            for m in 0..4 {
                for n in 0..4 {
                    let mut comb = M::zeros(4);
                    for al in 0..4 {
                        for be in 0..4 {
                            let mut rl = 0.0;
                            for s in 0..4 {
                                let mut rv = dga[n][al * 16 + m * 4 + s] - dga[m][al * 16 + n * 4 + s];
                                for l in 0..4 {
                                    rv += ga0[al * 16 + m * 4 + l] * ga0[l * 16 + n * 4 + s] - ga0[al * 16 + n * 4 + l] * ga0[l * 16 + m * 4 + s];
                                }
                                rl += rv * gd0[s * 4 + be];
                            }
                            let gab = (0..16).fold(M::zeros(4), |acc, k| acc.add(&pairs[k].sc(C::r(hm0[k / 4][al] * hm0[k % 4][be]))));
                            comb = comb.add(&gab.sc(C::r(rl)));
                        }
                    }
                    let f = fmn(m, n);
                    for k in 0..16 {
                        num += f.a[k].re * comb.a[k].re + f.a[k].im * comb.a[k].im;
                        den += comb.a[k].abs().powi(2);
                    }
                    terms.push((f, comb));
                }
            }
            let k = num / den;
            let res = terms.iter().fold(0.0_f64, |mx, (f, c)| mx.max(f.sub(&c.sc(C::r(k))).maxabs()));
            let scale = terms.iter().fold(0.0_f64, |mx, (f, _)| mx.max(f.maxabs()));
            (k, res / scale)
        };
        let (kc, rcor) = kfit(2.0);
        let (kp, rpr) = kfit(1.0);
        let v = if rcor < TOL_FD && (kc - 0.5).abs() > 1e-3 {
            "FAILS as printed; holds after correction"
        } else if rcor < TOL_FD {
            "holds as printed"
        } else {
            "undecided"
        };
        rep.add("R17", "(4.48)", v, (kc - 0.5).abs(),
            &format!("with C = 2 g a: best k = {:.10} (relative residual {:.1e}); with the printed C = g a: best k = {:.6}, relative residual {:.2e} (no exact k)", kc, rcor, kp, rpr));
    }

    // ---------------- write the table
    let mut out = String::from("id\tequation\tverdict\trelative_residual\tdetail\n");
    for (id, eq, v, res, d) in &rep.rows {
        let _ = writeln!(out, "{}\t{}\t{}\t{:.3e}\t{}", id, eq, v, res, d);
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/lord/checks_rust.tsv");
    std::fs::write(path, out).expect("cannot write the report");
    println!("written reports/lord/checks_rust.tsv with {} checks", rep.rows.len());
}
