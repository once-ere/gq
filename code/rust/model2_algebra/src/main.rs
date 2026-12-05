//! model2_algebra -- PROJECT gq, second model: the algebra of the candidate checked in a second language.
//!
//! WHY THIS PROGRAM EXISTS
//!   Hard rule E4 of the project: a statement that denies something ("is not invariant", "vanishes", "is
//!   unbroken") needs a computation in two independent languages.  The Wolfram program
//!   code/wolfram/check_model2_algebra.wls checks the algebra of the candidate exactly (checks MA1 to MA8).  This
//!   program repeats the checks that contain such statements, in floating-point arithmetic, with its own
//!   construction of every matrix, so that the two programs share nothing but the definitions:
//!     RA1 (= MA2, MA3)  under U(1)_A with the angle a the bilinears S = Psibar Psi and P = Psibar i gammaCh tau3 Psi
//!                       turn as S -> cos a S + sin a P, P -> -sin a S + cos a P (for twelve angles); under U(1)_V
//!                       both are invariant; the mass term S is not invariant under U(1)_A (at a = pi/2 it becomes P);
//!     RA2 (= MA4)       the anomaly coefficients of the charges of T_V and T_A vanish;
//!     RA3 (= MA6)       with the condensate s 1_8 the derivative at a = 0 of the transformed mass matrix is zero for
//!                       U(1)_V and U(1)_N and equals 2 i s T_A for U(1)_A (central differences, step 1e-5);
//!     RA4 (= MA7)       the pair matrix K = Sing (x) (E tau3) is antisymmetric, invariant under U(1)_V and U(1)_A, and
//!                       is multiplied by exp(2 i a) under U(1)_N.
//!   CONVENTIONS: gamma^0 = [[0,1],[1,0]] in 2x2 blocks, gamma^j = [[0,sigma_j],[-sigma_j,0]],
//!   gammaCh = i g0 g1 g2 g3 = diag(-1,-1,1,1); the 8 components: Dirac index slower, member index faster
//!   (member 1 = (+), member 2 = (-)); T_V = 1 (x) tau3/2, T_A = gammaCh (x) tau3/2; C = i gamma^2 gamma^0,
//!   Sing = C gammaCh, E = [[0,1],[-1,0]]; under Psi -> U Psi a bilinear matrix M becomes Ub M U with
//!   Ub = G0 U^dagger G0 (G0 = gamma^0 (x) 1_2), a pair matrix K becomes U^T K U.
//!
//! BUILD AND RUN (from the folder of this crate):  timeout -k 10 360 cargo run --release -q
//!   It writes ../../../reports/model2/algebra_rust.tsv and prints one line for each check and, at the end,
//!   "ALL CHECKS VERIFIED" or "SOME CHECKS FAIL".  Rust standard library only.

use std::fs;

#[derive(Clone, Copy, Debug, PartialEq)]
struct C { re: f64, im: f64 }
impl C {
    fn new(re: f64, im: f64) -> C { C { re, im } }
    fn add(self, o: C) -> C { C::new(self.re + o.re, self.im + o.im) }
    fn sub(self, o: C) -> C { C::new(self.re - o.re, self.im - o.im) }
    fn mul(self, o: C) -> C { C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re) }
    fn conj(self) -> C { C::new(self.re, -self.im) }
    fn scale(self, s: f64) -> C { C::new(self.re * s, self.im * s) }
    fn abs(self) -> f64 { (self.re * self.re + self.im * self.im).sqrt() }
    fn expi(phi: f64) -> C { C::new(phi.cos(), phi.sin()) }
}
const Z: C = C { re: 0.0, im: 0.0 };
const ONE: C = C { re: 1.0, im: 0.0 };
const I: C = C { re: 0.0, im: 1.0 };
type M = Vec<Vec<C>>;

fn zeros(n: usize) -> M { vec![vec![Z; n]; n] }
fn eye(n: usize) -> M { let mut m = zeros(n); for i in 0..n { m[i][i] = ONE; } m }
fn mul(a: &M, b: &M) -> M {
    let n = a.len(); let mut c = zeros(n);
    for i in 0..n { for k in 0..n { if a[i][k] == Z { continue; } for j in 0..n { c[i][j] = c[i][j].add(a[i][k].mul(b[k][j])); } } }
    c
}
fn lin(a: &M, x: C, b: &M, y: C) -> M {
    let n = a.len(); let mut c = zeros(n);
    for i in 0..n { for j in 0..n { c[i][j] = a[i][j].mul(x).add(b[i][j].mul(y)); } }
    c
}
fn dagger(a: &M) -> M { let n = a.len(); let mut c = zeros(n); for i in 0..n { for j in 0..n { c[i][j] = a[j][i].conj(); } } c }
fn transpose(a: &M) -> M { let n = a.len(); let mut c = zeros(n); for i in 0..n { for j in 0..n { c[i][j] = a[j][i]; } } c }
fn kron(a: &M, b: &M) -> M {
    let (n, m) = (a.len(), b.len()); let mut c = zeros(n * m);
    for i in 0..n { for j in 0..n { for k in 0..m { for l in 0..m { c[i * m + k][j * m + l] = a[i][j].mul(b[k][l]); } } } }
    c
}
fn maxdiff(a: &M, b: &M) -> f64 {
    let mut d: f64 = 0.0;
    for i in 0..a.len() { for j in 0..a.len() { d = d.max(a[i][j].sub(b[i][j]).abs()); } }
    d
}
fn from(rows: &[[(f64, f64); 2]; 2]) -> M { rows.iter().map(|r| r.iter().map(|&(x, y)| C::new(x, y)).collect()).collect() }
fn blocks(a: &M, b: &M, c: &M, d: &M) -> M {
    let mut m = zeros(4);
    for i in 0..2 { for j in 0..2 { m[i][j] = a[i][j]; m[i][j + 2] = b[i][j]; m[i + 2][j] = c[i][j]; m[i + 2][j + 2] = d[i][j]; } }
    m
}
/// U = exp(i a T) for a diagonal matrix T (all generators of this program are diagonal in this basis)
fn exp_diag(t: &M, a: f64) -> M {
    let n = t.len(); let mut u = zeros(n);
    for i in 0..n { assert!(t[i][i].im == 0.0); for j in 0..n { if i != j { assert!(t[i][j] == Z); } } u[i][i] = C::expi(a * t[i][i].re); }
    u
}

fn main() {
    let s0 = eye(2);
    let sx = from(&[[(0., 0.), (1., 0.)], [(1., 0.), (0., 0.)]]);
    let sy = from(&[[(0., 0.), (0., -1.)], [(0., 1.), (0., 0.)]]);
    let sz = from(&[[(1., 0.), (0., 0.)], [(0., 0.), (-1., 0.)]]);
    let z2 = zeros(2);
    let neg = |m: &M| lin(m, C::new(-1., 0.), &zeros(2), Z);
    let g0 = blocks(&z2, &s0, &s0, &z2);
    let g1 = blocks(&z2, &sx, &neg(&sx), &z2);
    let g2 = blocks(&z2, &sy, &neg(&sy), &z2);
    let g3 = blocks(&z2, &sz, &neg(&sz), &z2);
    let gch = { let p = mul(&mul(&mul(&g0, &g1), &g2), &g3); lin(&p, I, &zeros(4), Z) };
    let i4 = eye(4); let i8 = eye(8);
    let half = C::new(0.5, 0.);
    let tv = lin(&kron(&i4, &sz), half, &zeros(8), Z);
    let ta = lin(&kron(&gch, &sz), half, &zeros(8), Z);
    let big0 = kron(&g0, &s0);
    let sm = i8.clone();
    let pm = lin(&kron(&gch, &sz), I, &zeros(8), Z);
    let bil = |m: &M, u: &M| mul(&mul(&mul(&mul(&big0, &dagger(u)), &big0), m), u);
    let mut rows: Vec<(String, String, bool)> = Vec::new();

    // RA1
    let mut dev: f64 = 0.0;
    for k in 0..12 {
        let a = -2.9 + 0.53 * k as f64;
        let (ua, uv) = (exp_diag(&ta, a), exp_diag(&tv, a));
        dev = dev.max(maxdiff(&bil(&sm, &ua), &lin(&sm, C::new(a.cos(), 0.), &pm, C::new(a.sin(), 0.))));
        dev = dev.max(maxdiff(&bil(&pm, &ua), &lin(&sm, C::new(-a.sin(), 0.), &pm, C::new(a.cos(), 0.))));
        dev = dev.max(maxdiff(&bil(&sm, &uv), &sm)).max(maxdiff(&bil(&pm, &uv), &pm));
    }
    let at_half_pi = maxdiff(&bil(&sm, &exp_diag(&ta, std::f64::consts::FRAC_PI_2)), &pm);
    let change = maxdiff(&bil(&sm, &exp_diag(&ta, std::f64::consts::FRAC_PI_2)), &sm);
    let ok1 = dev < 1e-12 && at_half_pi < 1e-12 && change > 1.0;
    rows.push(("RA1".into(), format!("U(1)_A turns (S, P) by the angle a, U(1)_V leaves both: largest deviation {:.2e} over 12 angles; at a = pi/2 the mass term S becomes P (deviation {:.2e}), so it is not invariant (largest change of its matrix {:.3})", dev, at_half_pi, change), ok1));

    // RA2: charges (V, A) of the four Weyl fields: rows 0 (left, (+)), 1 (left, (-)), 4 (right, (+)), 5 (right, (-))
    let q = |r: usize| (tv[r][r].re, ta[r][r].re);
    let left = [q(0), q(1)]; let right = [q(4), q(5)];
    let same_blocks = q(0) == q(2) && q(1) == q(3) && q(4) == q(6) && q(5) == q(7);
    let mut sums = Vec::new();
    for c in 0..8 { // the 8 choices (x, y, z) in {V, A}^3
        let pick = |w: (f64, f64), b: usize| if (c >> b) & 1 == 0 { w.0 } else { w.1 };
        let f = |w: &(f64, f64)| pick(*w, 0) * pick(*w, 1) * pick(*w, 2);
        sums.push(left.iter().map(f).sum::<f64>() - right.iter().map(f).sum::<f64>());
    }
    let grav = [left.iter().map(|w| w.0).sum::<f64>() - right.iter().map(|w| w.0).sum::<f64>(),
                left.iter().map(|w| w.1).sum::<f64>() - right.iter().map(|w| w.1).sum::<f64>()];
    let ok2 = same_blocks && sums.iter().chain(grav.iter()).all(|x| x.abs() < 1e-15);
    rows.push(("RA2".into(), format!("anomaly coefficients (left minus right, products of three charges among V, A): {:?}; with gravity: {:?}; all zero", sums, grav), ok2));

    // RA3
    let s = 0.37; let h = 1e-5;
    let m0 = lin(&i8, C::new(s, 0.), &zeros(8), Z);
    let deriv = |t: &M| { let p = bil(&m0, &exp_diag(t, h)); let mm = bil(&m0, &exp_diag(t, -h)); lin(&p, C::new(0.5 / h, 0.), &mm, C::new(-0.5 / h, 0.)) };
    let (dv, dn, da) = (deriv(&tv), deriv(&i8), deriv(&ta));
    let expect_a = lin(&ta, C::new(0., 2. * s), &zeros(8), Z);
    let (ev, en, ea) = (maxdiff(&dv, &zeros(8)), maxdiff(&dn, &zeros(8)), maxdiff(&da, &expect_a));
    let ok3 = ev < 1e-9 && en < 1e-9 && ea < 1e-9 && maxdiff(&expect_a, &zeros(8)) > 0.3;
    rows.push(("RA3".into(), format!("condensate s = 0.37: derivative of the transformed mass matrix at a = 0 is zero for U(1)_V ({:.1e}) and U(1)_N ({:.1e}) and 2 i s T_A for U(1)_A (deviation {:.1e}): U(1)_A broken, the others unbroken", ev, en, ea), ok3));

    // RA4
    let cc = lin(&mul(&g2, &g0), I, &zeros(4), Z);
    let sing = mul(&cc, &gch);
    let e = from(&[[(0., 0.), (1., 0.)], [(-1., 0.), (0., 0.)]]);
    let k = kron(&sing, &mul(&e, &sz));
    let anti = maxdiff(&transpose(&k), &lin(&k, C::new(-1., 0.), &zeros(8), Z));
    let mut inv: f64 = 0.0; let mut num: f64 = 0.0;
    for j in 0..12 {
        let a = -2.7 + 0.47 * j as f64;
        for t in [&tv, &ta] { let u = exp_diag(t, a); inv = inv.max(maxdiff(&mul(&mul(&transpose(&u), &k), &u), &k)); }
        let u = exp_diag(&i8, a);
        num = num.max(maxdiff(&mul(&mul(&transpose(&u), &k), &u), &lin(&k, C::expi(2. * a), &zeros(8), Z)));
    }
    let nonzero = maxdiff(&k, &zeros(8));
    let ok4 = anti < 1e-15 && inv < 1e-12 && num < 1e-12 && nonzero > 0.5;
    rows.push(("RA4".into(), format!("pair matrix Sing(x)(E tau3): antisymmetric ({:.1e}), nonzero; invariant under U(1)_V and U(1)_A ({:.1e}, 12 angles); U(1)_N gives exp(2 i a) ({:.1e})", anti, inv, num), ok4));

    let mut out = String::from("id\twhat\tverdict\n");
    for (id, what, ok) in &rows {
        let v = if *ok { "verified" } else { "FAILS" };
        println!("{:<5}{:<10}{}", id, v, what);
        out.push_str(&format!("{}\t{}\t{}\n", id, what, v));
    }
    fs::create_dir_all("../../../reports/model2").expect("folder");
    fs::write("../../../reports/model2/algebra_rust.tsv", out).expect("write");
    println!("{}", if rows.iter().all(|r| r.2) { "ALL CHECKS VERIFIED" } else { "SOME CHECKS FAIL" });
}
