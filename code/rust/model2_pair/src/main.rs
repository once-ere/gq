//! model2_pair -- PROJECT gq, second model: the forces between two dark spinors, checked in a second language.
//!
//! WHY THIS PROGRAM EXISTS
//!   Hard rule E4: a statement that something vanishes needs computations in two independent languages.  The
//!   Wolfram program code/wolfram/check_model2_pair.wls computes the forces of the candidate exactly, with the
//!   pair states built from projectors.  This program builds the pair states in another way, from explicit
//!   spinors of each particle, and repeats the checks in floating-point arithmetic:
//!     RP1 (= MP2, MP3)  two particles at rest, (+)(-): the zeugon density factor is -1/4 in all four spin states,
//!                       its space factors vanish; the axial boson has the time factor 0 and the space factors
//!                       +(1/4) delta_ij (spin zero) and -(1/4)(delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai)
//!                       (spin one); (+)(+) spin zero: zeugon density +1/4, exchange -1/4;
//!     RP2 (= MP6)       moving particles (random momenta): for (+)(-) the zeugon and the axial boson have no
//!                       exchange term;
//!     RP3 (= MP5, MP6)  V2' at rest gives M = -2G in each state of (+)(-) and nothing between spin zero and spin
//!                       one; for (+)(+) every matrix element of V2' vanishes, at rest and for random momenta;
//!     RP4 (= MP4)       the static force of the axial boson assembled from the factors of RP1, for random
//!                       transferred momenta, equals -(gA^2/4)[2/(p^2+MA^2) + 1/MA^2] (spin zero) and
//!                       (gA^2/4)[delta_ab(1 + p^2/(3MA^2)) - 2(p_a p_b - p^2 delta_ab/3)/MA^2]/(p^2+MA^2) (spin one).
//!   CONSTRUCTION.  Chiral basis: gamma^0 = [[0,1],[1,0]], gamma^j = [[0,s_j],[-s_j,0]], gammaCh = diag(-1,-1,1,1).
//!   The spinor of a particle of mass m, momentum k and spin t (t = 0, 1) is u = (eps + h(k)) u0 / sqrt(2 eps (eps+m))
//!   with u0 = (e_t + e_{t+2})/sqrt2 and h(k) = al.k + be m.  A state of two particles is the 8x8 matrix
//!   W = sum_{t,u} A_tu (u1_t (x) chi1)(u2_u (x) chi2)^T with the spin matrix A (spin zero -i s2/sqrt2; spin one
//!   s_a (-i s2)/sqrt2), particle 1 with momentum k, particle 2 with -k.  dir = Tr[W(q)^+ O W(k) O'^T],
//!   exc = Tr[W(q)^+ O W(k)^T O'^T], with the vertices O = g0.Gamma (8x8, Dirac index slower).
//!
//! BUILD AND RUN (from the folder of this crate):  timeout -k 10 360 cargo run --release -q
//!   It writes ../../../reports/model2/pair_checks_rust.tsv and prints "ALL CHECKS VERIFIED" or
//!   "SOME CHECKS FAIL".  Rust standard library only.

use std::fs;

#[derive(Clone, Copy, Debug, PartialEq)]
struct C { re: f64, im: f64 }
impl C {
    fn new(re: f64, im: f64) -> C { C { re, im } }
    fn add(self, o: C) -> C { C::new(self.re + o.re, self.im + o.im) }
    fn sub(self, o: C) -> C { C::new(self.re - o.re, self.im - o.im) }
    fn mul(self, o: C) -> C { C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re) }
    fn conj(self) -> C { C::new(self.re, -self.im) }
    fn sc(self, s: f64) -> C { C::new(self.re * s, self.im * s) }
    fn abs(self) -> f64 { self.re.hypot(self.im) }
}
const Z: C = C { re: 0.0, im: 0.0 };
const ONE: C = C { re: 1.0, im: 0.0 };
const I: C = C { re: 0.0, im: 1.0 };
type M = Vec<Vec<C>>;
fn zeros(n: usize) -> M { vec![vec![Z; n]; n] }
fn eye(n: usize) -> M { let mut m = zeros(n); for i in 0..n { m[i][i] = ONE; } m }
fn mul(a: &M, b: &M) -> M { let n = a.len(); let mut c = zeros(n); for i in 0..n { for k in 0..n { if a[i][k] == Z { continue; } for j in 0..n { c[i][j] = c[i][j].add(a[i][k].mul(b[k][j])); } } } c }
fn scale(a: &M, x: C) -> M { a.iter().map(|r| r.iter().map(|v| v.mul(x)).collect()).collect() }
fn add(a: &M, b: &M) -> M { a.iter().zip(b).map(|(r, s)| r.iter().zip(s).map(|(x, y)| x.add(*y)).collect()).collect() }
fn dagger(a: &M) -> M { let n = a.len(); let mut c = zeros(n); for i in 0..n { for j in 0..n { c[i][j] = a[j][i].conj(); } } c }
fn transpose(a: &M) -> M { let n = a.len(); let mut c = zeros(n); for i in 0..n { for j in 0..n { c[i][j] = a[j][i]; } } c }
fn trace(a: &M) -> C { (0..a.len()).fold(Z, |s, i| s.add(a[i][i])) }
fn kron(a: &M, b: &M) -> M { let (n, m) = (a.len(), b.len()); let mut c = zeros(n * m); for i in 0..n { for j in 0..n { for k in 0..m { for l in 0..m { c[i * m + k][j * m + l] = a[i][j].mul(b[k][l]); } } } } c }
fn m2(r: [[(f64, f64); 2]; 2]) -> M { r.iter().map(|x| x.iter().map(|&(a, b)| C::new(a, b)).collect()).collect() }
fn blocks(a: &M, b: &M, c: &M, d: &M) -> M { let mut m = zeros(4); for i in 0..2 { for j in 0..2 { m[i][j] = a[i][j]; m[i][j + 2] = b[i][j]; m[i + 2][j] = c[i][j]; m[i + 2][j + 2] = d[i][j]; } } m }
fn apply(a: &M, v: &[C]) -> Vec<C> { a.iter().map(|r| r.iter().zip(v).fold(Z, |s, (x, y)| s.add(x.mul(*y)))).collect() }   // matrix times column
fn outer(a: &[C], b: &[C]) -> M { a.iter().map(|x| b.iter().map(|y| x.mul(*y)).collect()).collect() }

struct Rng(u64);
impl Rng { fn next(&mut self) -> f64 { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((self.0 >> 11) as f64) / ((1u64 << 53) as f64) - 0.5 } }

struct D { g0: M, al: [M; 3], gch: M, sig: [M; 3], one: M }
fn dirac() -> D {
    let s0 = eye(2); let z2 = zeros(2);
    let s = [m2([[(0., 0.), (1., 0.)], [(1., 0.), (0., 0.)]]), m2([[(0., 0.), (0., -1.)], [(0., 1.), (0., 0.)]]), m2([[(1., 0.), (0., 0.)], [(0., 0.), (-1., 0.)]])];
    let g0 = blocks(&z2, &s0, &s0, &z2);
    let gj: Vec<M> = (0..3).map(|j| blocks(&z2, &s[j], &scale(&s[j], C::new(-1., 0.)), &z2)).collect();
    let gch = { let p = mul(&mul(&mul(&g0, &gj[0]), &gj[1]), &gj[2]); scale(&p, I) };
    let al = [mul(&g0, &gj[0]), mul(&g0, &gj[1]), mul(&g0, &gj[2])];
    let sig = [mul(&gch, &al[0]), mul(&gch, &al[1]), mul(&gch, &al[2])];
    D { g0, al, gch, sig, one: eye(4) }
}
fn spinor(d: &D, k: [f64; 3], t: usize, m: f64) -> Vec<C> {
    let eps = (k[0] * k[0] + k[1] * k[1] + k[2] * k[2] + m * m).sqrt();
    let mut h = scale(&d.g0, C::new(m, 0.));
    for j in 0..3 { h = add(&h, &scale(&d.al[j], C::new(k[j], 0.))); }
    let boost = add(&scale(&d.one, C::new(eps, 0.)), &h);
    let mut u0 = vec![Z; 4]; u0[t] = C::new(0.5f64.sqrt(), 0.); u0[t + 2] = C::new(0.5f64.sqrt(), 0.);
    let v = apply(&boost, &u0);
    let norm = 1.0 / (2.0 * eps * (eps + m)).sqrt();
    (0..4).map(|i| v[i].sc(norm)).collect()
}
fn spin_mats() -> Vec<M> {
    let e = m2([[(0., 0.), (-1., 0.)], [(1., 0.), (0., 0.)]]);  // -i s2
    let f = C::new(0.5f64.sqrt(), 0.);
    let s = [m2([[(0., 0.), (1., 0.)], [(1., 0.), (0., 0.)]]), m2([[(0., 0.), (0., -1.)], [(0., 1.), (0., 0.)]]), m2([[(1., 0.), (0., 0.)], [(0., 0.), (-1., 0.)]])];
    let mut out = vec![scale(&e, f)];
    for a in 0..3 { out.push(scale(&mul(&s[a], &e), f)); }
    out
}
/// the 8x8 two-particle amplitude
fn state(d: &D, k: [f64; 3], m: f64, a: &M, c1: &[C], c2: &[C]) -> M {
    let mut w = zeros(8);
    let mk = [-k[0], -k[1], -k[2]];
    for t in 0..2 { for u in 0..2 {
        if a[t][u] == Z { continue; }
        let u1: Vec<C> = spinor(d, k, t, m).iter().flat_map(|x| c1.iter().map(move |y| x.mul(*y))).collect();
        let u2: Vec<C> = spinor(d, mk, u, m).iter().flat_map(|x| c2.iter().map(move |y| x.mul(*y))).collect();
        w = add(&w, &scale(&outer(&u1, &u2), a[t][u]));
    } }
    w
}
fn dir(wq: &M, wk: &M, o: &M, op: &M) -> C { trace(&mul(&mul(&mul(&dagger(wq), o), wk), &transpose(op))) }
fn exc(wq: &M, wk: &M, o: &M, op: &M) -> C { trace(&mul(&mul(&mul(&dagger(wq), o), &transpose(wk)), &transpose(op))) }

fn main() {
    let d = dirac();
    let s0 = eye(2);
    let t3h = m2([[(0.5, 0.), (0., 0.)], [(0., 0.), (-0.5, 0.)]]);
    let t3 = m2([[(1., 0.), (0., 0.)], [(0., 0.), (-1., 0.)]]);
    let zt = kron(&d.one, &t3h);
    let zs: Vec<M> = (0..3).map(|j| kron(&d.al[j], &t3h)).collect();
    let at = kron(&d.gch, &t3h);
    let asv: Vec<M> = (0..3).map(|j| kron(&d.sig[j], &t3h)).collect();
    let b8 = kron(&d.g0, &s0);
    let v2v = [mul(&b8, &kron(&d.one, &s0)), mul(&b8, &kron(&d.one, &t3)), mul(&b8, &kron(&scale(&d.gch, I), &t3)), mul(&b8, &kron(&scale(&d.gch, I), &s0))];
    let v2e = [1.0, -1.0, 1.0, -1.0];
    let gg = 1.0; // G = 1: the matrix elements of V2' are -G times the bracket
    let mv2 = |wq: &M, wk: &M| -> C { let mut t = Z; for n in 0..4 { t = t.add(dir(wq, wk, &v2v[n], &v2v[n]).sub(exc(wq, wk, &v2v[n], &v2v[n])).sc(v2e[n])); } t.sc(-gg) };
    let (cp, cm) = ([ONE, Z], [Z, ONE]);
    let sm = spin_mats();
    let m = 3.0 / 7.0;
    let rest = [0., 0., 0.];
    let w: Vec<M> = sm.iter().map(|a| state(&d, rest, m, a, &cp, &cm)).collect();     // (+)(-): 0 = spin zero, 1..3 = spin one
    let wpp = state(&d, rest, m, &sm[0], &cp, &cp);
    let kd = |a: usize, b: usize| if a == b { 1.0 } else { 0.0 };
    let mut rows: Vec<(String, String, bool)> = Vec::new();

    // RP1
    let mut dev: f64 = 0.0;
    for a in 0..4 { for b in 0..4 {
        dev = dev.max(dir(&w[b], &w[a], &zt, &zt).sub(C::new(-0.25 * kd(a, b), 0.)).abs());
        dev = dev.max(dir(&w[b], &w[a], &at, &at).abs());
        for i in 0..3 { for j in 0..3 {
            dev = dev.max(dir(&w[b], &w[a], &zs[i], &zs[j]).abs());
            let expect = if a == 0 && b == 0 { 0.25 * kd(i, j) } else if a > 0 && b > 0 { let (aa, bb) = (a - 1, b - 1); -0.25 * (kd(aa, bb) * kd(i, j) - kd(bb, i) * kd(aa, j) - kd(bb, j) * kd(aa, i)) } else { f64::NAN };
            if !expect.is_nan() { dev = dev.max(dir(&w[b], &w[a], &asv[i], &asv[j]).sub(C::new(expect, 0.)).abs()); }
            else { dev = dev.max(dir(&w[b], &w[a], &asv[i], &asv[j]).add(dir(&w[b], &w[a], &asv[j], &asv[i])).abs()); }
        } }
    } }
    dev = dev.max(dir(&wpp, &wpp, &zt, &zt).sub(C::new(0.25, 0.)).abs()).max(exc(&wpp, &wpp, &zt, &zt).sub(C::new(-0.25, 0.)).abs());
    rows.push(("RP1".into(), format!("at rest: zeugon density -1/4 (all four states of (+)(-)), space factors 0; axial time factor 0, space factors as stated, spin 0 - spin 1 antisymmetric in i, j; (+)(+): +1/4 and exchange -1/4; largest deviation {:.2e}", dev), dev < 1e-13));

    // RP2
    let mut rng = Rng(20261205);
    let mut ex: f64 = 0.0;
    let all_v: Vec<&M> = [&zt, &at].into_iter().chain(zs.iter()).chain(asv.iter()).collect();
    for _ in 0..6 {
        let k = [rng.next(), rng.next(), rng.next()]; let q = [rng.next(), rng.next(), rng.next()];
        let wk: Vec<M> = sm.iter().map(|a| state(&d, k, m, a, &cp, &cm)).collect();
        let wq: Vec<M> = sm.iter().map(|a| state(&d, q, m, a, &cp, &cm)).collect();
        for x in &wq { for y in &wk { for o1 in &all_v { for o2 in &all_v { ex = ex.max(exc(x, y, o1, o2).abs()); } } } }
    }
    rows.push(("RP2".into(), format!("moving particles (six random pairs of momenta): for (+)(-) the zeugon and the axial boson have no exchange term; largest exchange element {:.2e}", ex), ex < 1e-14));

    // RP3
    let mut d3: f64 = 0.0;
    for a in 0..4 { for b in 0..4 { d3 = d3.max(mv2(&w[b], &w[a]).sub(C::new(-2.0 * gg * kd(a, b), 0.)).abs()); } }
    let mut pp: f64 = mv2(&wpp, &wpp).abs();
    for _ in 0..6 {
        let k = [rng.next(), rng.next(), rng.next()]; let q = [rng.next(), rng.next(), rng.next()];
        for a in &sm { for b in &sm { pp = pp.max(mv2(&state(&d, q, m, b, &cp, &cp), &state(&d, k, m, a, &cp, &cp)).abs()); } }
    }
    rows.push(("RP3".into(), format!("V2' at rest: -2G in each state of (+)(-), nothing between spin 0 and spin 1 (deviation {:.2e}); (+)(+): every element vanishes at rest and for six random pairs of momenta (largest {:.2e})", d3, pp), d3 < 1e-13 && pp < 1e-14));

    // RP4
    let ss: Vec<Vec<Vec<Vec<C>>>> = (0..4).map(|b| (0..4).map(|a| (0..3).map(|i| (0..3).map(|j| dir(&w[b], &w[a], &asv[i], &asv[j])).collect()).collect()).collect()).collect();
    let (ga, ma) = (0.8, 0.35);
    let mut d4: f64 = 0.0;
    for _ in 0..6 {
        let p = [rng.next() * 3.0, rng.next() * 3.0, rng.next() * 3.0];
        let p2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
        let force = |b: usize, a: usize| { let mut t = Z; for i in 0..3 { t = t.sub(ss[b][a][i][i]); for j in 0..3 { t = t.sub(ss[b][a][i][j].sc(p[i] * p[j] / (ma * ma))); } } t.sc(ga * ga / (p2 + ma * ma)) };
        d4 = d4.max(force(0, 0).sub(C::new(-(ga * ga / 4.0) * (2.0 / (p2 + ma * ma) + 1.0 / (ma * ma)), 0.)).abs());
        for a in 0..3 { for b in 0..3 {
            let e = (ga * ga / 4.0) * (kd(a, b) * (1.0 + p2 / (3.0 * ma * ma)) - 2.0 * (p[a] * p[b] - p2 * kd(a, b) / 3.0) / (ma * ma)) / (p2 + ma * ma);
            d4 = d4.max(force(b + 1, a + 1).sub(C::new(e, 0.)).abs());
        } }
    }
    rows.push(("RP4".into(), format!("static force of the axial boson (gA = 0.8, MA = 0.35, six random transferred momenta) equals the closed forms for spin zero and spin one; largest deviation {:.2e}", d4), d4 < 1e-12));

    let mut out = String::from("id\twhat\tverdict\n");
    for (id, what, ok) in &rows { let v = if *ok { "verified" } else { "FAILS" }; println!("{:<5}{:<10}{}", id, v, what); out.push_str(&format!("{}\t{}\t{}\n", id, what, v)); }
    fs::create_dir_all("../../../reports/model2").expect("folder");
    fs::write("../../../reports/model2/pair_checks_rust.tsv", out).expect("write");
    println!("{}", if rows.iter().all(|r| r.2) { "ALL CHECKS VERIFIED" } else { "SOME CHECKS FAIL" });
}
