//! algebra_check -- PROJECT gq, item [8]: exact checks of the algebra and of the worked
//! examples of the manuscript "Toward Quantum Gravity" (checks E1 to E13).
//!
//! WHAT IS CHECKED.  Every statement of Section II of the manuscript (quaternions,
//! bi-quaternions, the space-time M31 and its Lorentz group, octonions, Moufang
//! loops, the Lorentz super-loop, its tangent algebra, its automorphisms, the spinor
//! charges, Dirac spinors) and every worked example of its Appendix C, in EXACT
//! arithmetic: all numbers are complex numbers whose real and imaginary parts are
//! fractions of 128-bit integers.  Nothing is rounded.  An overflow of the integers
//! stops the program (overflow checks are switched on in Cargo.toml).
//!
//! CONVENTIONS (those of the manuscript).
//!   quaternion units e0..e3:   e_j e_k = -delta_jk e0 + sgn(j,k,l) e_l
//!   bi-quaternion b = sum xi_p e_p with complex xi_p (here: array [xi_0..xi_3])
//!   conjugate  bar(b): signs of xi_1..xi_3 changed;   star(b): every xi_p conjugated;
//!   dagger(b) = star(bar(b));   norm N(b) = sum xi_p^2 (squares, not moduli)
//!   matrix M(b) = xi_0 s0 - i (xi_1 s1 + xi_2 s2 + xi_3 s3)   (s: Pauli matrices)
//!   bi-octonion w = a + b e4 (a, b bi-quaternions), rule of Cayley and Dickson:
//!       (a + b e4)(c + d e4) = (a c - bar(d) b) + (d a + b bar(c)) e4
//!   units e4 = (0, e0), e5 = e1 e4 = (0, e1), e6 = (0, e2), e7 = (0, e3)
//!   automorphism phi_{g,v}(a + b e4) = g a bar(g) + (v b bar(g)) e4
//!   matrix of a spinor charge  psi'(b) = E^-1 M(b)^T,  E = [[0,1],[-1,0]]
//!   Lorentz matrix L(g)_{mu nu} = (1/2) tr(s_mu M(g) s_nu M(g)^dagger)
//!   Dirac matrices (chiral basis): gamma^0 = [[0,1],[1,0]], gamma^j = [[0,s_j],[-s_j,0]]
//!   spinor matrix S(g) = diag(M(star g), M(g))
//!
//! RANDOM ELEMENTS.  Where a statement is to hold for all elements it is tested on
//! elements drawn with a fixed pseudo-random sequence (small Gaussian rationals).
//! Unit elements are made by the Cayley transform g = (e0 + u)(e0 - u)^-1 with an
//! imaginary u, which has norm 1 exactly.
//!
//! OUTPUT.  One line per check on the standard output, and the tables
//!   reports/manuscript/algebra_rust.tsv         (id, what, verdict)
//!   reports/manuscript/algebra_values_rust.tsv  (quantity, value)
//! BUILD AND RUN (from code/rust/algebra_check):   cargo run --release

use std::fs;
use std::ops::{Add, Mul, Neg, Sub};

// ---------------------------------------------------------------------------
// rational numbers
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Q {
    n: i128,
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl Q {
    fn new(n: i128, d: i128) -> Q {
        assert!(d != 0, "division by zero");
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Q { n: s * (n / g), d: s * (d / g) }
    }
    fn int(n: i128) -> Q {
        Q { n, d: 1 }
    }
    fn is_zero(self) -> bool {
        self.n == 0
    }
    fn inv(self) -> Q {
        Q::new(self.d, self.n)
    }
}
impl Add for Q {
    type Output = Q;
    fn add(self, o: Q) -> Q {
        let g = gcd(self.d, o.d);
        Q::new(self.n * (o.d / g) + o.n * (self.d / g), (self.d / g) * o.d)
    }
}
impl Neg for Q {
    type Output = Q;
    fn neg(self) -> Q {
        Q { n: -self.n, d: self.d }
    }
}
impl Sub for Q {
    type Output = Q;
    fn sub(self, o: Q) -> Q {
        self + (-o)
    }
}
impl Mul for Q {
    type Output = Q;
    fn mul(self, o: Q) -> Q {
        let g1 = gcd(self.n, o.d).max(1);
        let g2 = gcd(o.n, self.d).max(1);
        Q::new((self.n / g1) * (o.n / g2), (self.d / g2) * (o.d / g1))
    }
}

// ---------------------------------------------------------------------------
// complex rational numbers
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct C {
    re: Q,
    im: Q,
}
const fn qi(n: i128) -> Q {
    Q { n, d: 1 }
}
const ZERO: C = C { re: qi(0), im: qi(0) };
const ONE: C = C { re: qi(1), im: qi(1 - 1) };
const I: C = C { re: qi(0), im: qi(1) };

impl C {
    fn new(re: Q, im: Q) -> C {
        C { re, im }
    }
    fn real(n: i128, d: i128) -> C {
        C { re: Q::new(n, d), im: Q::int(0) }
    }
    fn imag(n: i128, d: i128) -> C {
        C { re: Q::int(0), im: Q::new(n, d) }
    }
    fn conj(self) -> C {
        C { re: self.re, im: -self.im }
    }
    fn is_zero(self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }
    fn inv(self) -> C {
        let m = self.re * self.re + self.im * self.im;
        let mi = m.inv();
        C { re: self.re * mi, im: -(self.im * mi) }
    }
}
impl Add for C {
    type Output = C;
    fn add(self, o: C) -> C {
        C { re: self.re + o.re, im: self.im + o.im }
    }
}
impl Neg for C {
    type Output = C;
    fn neg(self) -> C {
        C { re: -self.re, im: -self.im }
    }
}
impl Sub for C {
    type Output = C;
    fn sub(self, o: C) -> C {
        self + (-o)
    }
}
impl Mul for C {
    type Output = C;
    fn mul(self, o: C) -> C {
        C { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }
}

// ---------------------------------------------------------------------------
// bi-quaternions
// ---------------------------------------------------------------------------
type H = [C; 4];

fn h_zero() -> H {
    [ZERO; 4]
}
fn h_unit(p: usize) -> H {
    let mut h = h_zero();
    h[p] = ONE;
    h
}
fn h_add(a: H, b: H) -> H {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn h_sub(a: H, b: H) -> H {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn h_scale(c: C, a: H) -> H {
    [c * a[0], c * a[1], c * a[2], c * a[3]]
}
fn h_mul(a: H, b: H) -> H {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
fn h_bar(a: H) -> H {
    [a[0], -a[1], -a[2], -a[3]]
}
fn h_star(a: H) -> H {
    [a[0].conj(), a[1].conj(), a[2].conj(), a[3].conj()]
}
fn h_dagger(a: H) -> H {
    h_star(h_bar(a))
}
fn h_norm(a: H) -> C {
    a[0] * a[0] + a[1] * a[1] + a[2] * a[2] + a[3] * a[3]
}
fn h_inv(a: H) -> H {
    h_scale(h_norm(a).inv(), h_bar(a))
}

// ---------------------------------------------------------------------------
// bi-octonions: w = a + b e4
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct O {
    a: H,
    b: H,
}
fn o_unit(p: usize) -> O {
    if p < 4 {
        O { a: h_unit(p), b: h_zero() }
    } else {
        O { a: h_zero(), b: h_unit(p - 4) }
    }
}
fn o_add(x: O, y: O) -> O {
    O { a: h_add(x.a, y.a), b: h_add(x.b, y.b) }
}
fn o_sub(x: O, y: O) -> O {
    O { a: h_sub(x.a, y.a), b: h_sub(x.b, y.b) }
}
fn o_scale(c: C, x: O) -> O {
    O { a: h_scale(c, x.a), b: h_scale(c, x.b) }
}
fn o_neg(x: O) -> O {
    o_scale(-ONE, x)
}
/// the rule of Cayley and Dickson
fn o_mul(x: O, y: O) -> O {
    O {
        a: h_sub(h_mul(x.a, y.a), h_mul(h_bar(y.b), x.b)),
        b: h_add(h_mul(y.b, x.a), h_mul(x.b, h_bar(y.a))),
    }
}
fn o_bar(x: O) -> O {
    O { a: h_bar(x.a), b: h_scale(-ONE, x.b) }
}
fn o_norm(x: O) -> C {
    h_norm(x.a) + h_norm(x.b)
}
fn o_comm(x: O, y: O) -> O {
    o_sub(o_mul(x, y), o_mul(y, x))
}
fn o_jac(x: O, y: O, z: O) -> O {
    o_add(o_add(o_comm(o_comm(x, y), z), o_comm(o_comm(y, z), x)), o_comm(o_comm(z, x), y))
}
fn o_coeffs(x: O) -> [C; 8] {
    [x.a[0], x.a[1], x.a[2], x.a[3], x.b[0], x.b[1], x.b[2], x.b[3]]
}
fn o_from_h(a: H) -> O {
    O { a, b: h_zero() }
}
fn o_charge(b: H) -> O {
    O { a: h_zero(), b }
}

// ---------------------------------------------------------------------------
// matrices
// ---------------------------------------------------------------------------
type Mat = Vec<Vec<C>>;

fn mat(rows: usize, cols: usize) -> Mat {
    vec![vec![ZERO; cols]; rows]
}
fn ident(n: usize) -> Mat {
    let mut m = mat(n, n);
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = ONE;
    }
    m
}
fn mmul(a: &Mat, b: &Mat) -> Mat {
    let mut m = mat(a.len(), b[0].len());
    for i in 0..a.len() {
        for j in 0..b[0].len() {
            let mut s = ZERO;
            for (k, bk) in b.iter().enumerate() {
                s = s + a[i][k] * bk[j];
            }
            m[i][j] = s;
        }
    }
    m
}
fn madd(a: &Mat, b: &Mat) -> Mat {
    a.iter().zip(b).map(|(r, s)| r.iter().zip(s).map(|(x, y)| *x + *y).collect()).collect()
}
fn mscale(c: C, a: &Mat) -> Mat {
    a.iter().map(|r| r.iter().map(|x| c * *x).collect()).collect()
}
fn transpose(a: &Mat) -> Mat {
    let mut m = mat(a[0].len(), a.len());
    for i in 0..a.len() {
        for j in 0..a[0].len() {
            m[j][i] = a[i][j];
        }
    }
    m
}
fn dagger(a: &Mat) -> Mat {
    transpose(a).iter().map(|r| r.iter().map(|x| x.conj()).collect()).collect()
}
fn trace(a: &Mat) -> C {
    let mut s = ZERO;
    for (i, row) in a.iter().enumerate() {
        s = s + row[i];
    }
    s
}
fn det2(a: &Mat) -> C {
    a[0][0] * a[1][1] - a[0][1] * a[1][0]
}
fn inv2(a: &Mat) -> Mat {
    let di = det2(a).inv();
    vec![vec![di * a[1][1], -(di * a[0][1])], vec![-(di * a[1][0]), di * a[0][0]]]
}
fn diag(entries: &[C]) -> Mat {
    let mut m = mat(entries.len(), entries.len());
    for (i, e) in entries.iter().enumerate() {
        m[i][i] = *e;
    }
    m
}
fn kron(a: &Mat, b: &Mat) -> Mat {
    let (ra, ca, rb, cb) = (a.len(), a[0].len(), b.len(), b[0].len());
    let mut m = mat(ra * rb, ca * cb);
    for i in 0..ra {
        for j in 0..ca {
            for k in 0..rb {
                for l in 0..cb {
                    m[i * rb + k][j * cb + l] = a[i][j] * b[k][l];
                }
            }
        }
    }
    m
}
/// block matrix [[a, b], [c, d]] of four 2x2 blocks
fn blocks(a: &Mat, b: &Mat, c: &Mat, d: &Mat) -> Mat {
    let mut m = mat(4, 4);
    for i in 0..2 {
        for j in 0..2 {
            m[i][j] = a[i][j];
            m[i][j + 2] = b[i][j];
            m[i + 2][j] = c[i][j];
            m[i + 2][j + 2] = d[i][j];
        }
    }
    m
}
fn sigma(mu: usize) -> Mat {
    match mu {
        0 => vec![vec![ONE, ZERO], vec![ZERO, ONE]],
        1 => vec![vec![ZERO, ONE], vec![ONE, ZERO]],
        2 => vec![vec![ZERO, -I], vec![I, ZERO]],
        _ => vec![vec![ONE, ZERO], vec![ZERO, -ONE]],
    }
}
/// the matrix M(b) = xi_0 s0 - i (xi_1 s1 + xi_2 s2 + xi_3 s3)
fn m_ll(b: H) -> Mat {
    vec![vec![b[0] - I * b[3], -(I * b[1]) - b[2]], vec![-(I * b[1]) + b[2], b[0] + I * b[3]]]
}
fn eta(mu: usize, nu: usize) -> C {
    if mu != nu {
        ZERO
    } else if mu == 0 {
        ONE
    } else {
        -ONE
    }
}
/// the Lorentz matrix of a unit bi-quaternion
fn lorentz(g: H) -> Mat {
    let m = m_ll(g);
    let md = dagger(&m);
    let half = C::real(1, 2);
    let mut l = mat(4, 4);
    for mu in 0..4 {
        for nu in 0..4 {
            l[mu][nu] = half * trace(&mmul(&mmul(&sigma(mu), &m), &mmul(&sigma(nu), &md)));
        }
    }
    l
}
fn gamma(mu: usize) -> Mat {
    let z = mat(2, 2);
    if mu == 0 {
        blocks(&z, &sigma(0), &sigma(0), &z)
    } else {
        blocks(&z, &sigma(mu), &mscale(-ONE, &sigma(mu)), &z)
    }
}
fn s_ll(g: H) -> Mat {
    let z = mat(2, 2);
    blocks(&m_ll(h_star(g)), &z, &z, &m_ll(g))
}
fn e_ll() -> Mat {
    vec![vec![ZERO, ONE], vec![-ONE, ZERO]]
}
/// the matrix psi'(b) = E^-1 M(b)^T of a spinor charge
fn psi_prime(b: H) -> Mat {
    mmul(&inv2(&e_ll()), &transpose(&m_ll(b)))
}
/// a point of M31 with the coordinates x
fn point(x: [Q; 4]) -> H {
    [C::new(x[0], Q::int(0)), C::new(Q::int(0), x[1]), C::new(Q::int(0), x[2]), C::new(Q::int(0), x[3])]
}
fn interval(x: [Q; 4]) -> Q {
    x[0] * x[0] - x[1] * x[1] - x[2] * x[2] - x[3] * x[3]
}

// ---------------------------------------------------------------------------
// pseudo-random elements (fixed sequence; small numbers, so that nothing overflows)
// ---------------------------------------------------------------------------
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    /// an integer between -m and m
    fn int(&mut self, m: i128) -> i128 {
        (self.next() % (2 * m as u64 + 1)) as i128 - m
    }
    /// a Gaussian integer with parts between -2 and 2
    fn gauss(&mut self) -> C {
        C::new(Q::int(self.int(2)), Q::int(self.int(2)))
    }
    fn biquat(&mut self) -> H {
        [self.gauss(), self.gauss(), self.gauss(), self.gauss()]
    }
    fn bioct(&mut self) -> O {
        O { a: self.biquat(), b: self.biquat() }
    }
    /// a small complex fraction (parts -1, 0, 1 over 2 or 3)
    fn frac(&mut self) -> C {
        let d = 2 + (self.next() % 2) as i128;
        C::new(Q::new(self.int(1), d), Q::new(self.int(1), d))
    }
    /// a unit bi-quaternion by the Cayley transform of an imaginary bi-quaternion
    fn unit_biquat(&mut self) -> H {
        loop {
            let u = [ZERO, self.frac(), self.frac(), self.frac()];
            let den = h_sub(h_unit(0), u);
            if !h_norm(den).is_zero() {
                return h_mul(h_add(h_unit(0), u), h_inv(den));
            }
        }
    }
    /// a unit real quaternion (Cayley transform of a real imaginary quaternion)
    fn unit_quat(&mut self) -> H {
        let mut r = || C::new(Q::new(self.int(2), 2 + (self.next() % 2) as i128), Q::int(0));
        let u = [ZERO, r(), r(), r()];
        h_mul(h_add(h_unit(0), u), h_inv(h_sub(h_unit(0), u)))
    }
    /// a unit bi-octonion by the Cayley transform of an imaginary bi-octonion
    fn unit_bioct(&mut self) -> O {
        loop {
            let u = O { a: [ZERO, self.frac(), ZERO, self.frac()], b: [self.frac(), ZERO, self.frac(), ZERO] };
            let den = o_sub(o_unit(0), u);
            let n = o_norm(den);
            if !n.is_zero() {
                let inv = o_scale(n.inv(), o_bar(den));
                return o_mul(o_add(o_unit(0), u), inv);
            }
        }
    }
    fn rational(&mut self) -> Q {
        Q::new(self.int(5), 1 + (self.next() % 3) as i128)
    }
    /// an octonion of norm 1 with real coefficients, by the Cayley transform of an imaginary
    /// octonion u with real coefficients; the denominator e0 - u has the norm 1 + (sum of the
    /// squares of the seven coefficients of u), which is never zero
    fn unit_oct_real(&mut self) -> O {
        let mut r = || C::new(Q::new(self.int(2), 2 + (self.next() % 2) as i128), Q::int(0));
        let u = O { a: [ZERO, r(), r(), r()], b: [r(), r(), r(), r()] };
        let den = o_sub(o_unit(0), u);
        o_mul(o_add(o_unit(0), u), o_scale(o_norm(den).inv(), o_bar(den)))
    }
}

/// the rank of a list of vectors of complex rationals (Gaussian elimination, exact)
fn rank(mut rows: Vec<Vec<C>>) -> usize {
    let cols = rows[0].len();
    let mut r = 0;
    for c in 0..cols {
        if let Some(p) = (r..rows.len()).find(|&i| !rows[i][c].is_zero()) {
            rows.swap(r, p);
            let pivot_inv = rows[r][c].inv();
            for i in 0..rows.len() {
                if i != r && !rows[i][c].is_zero() {
                    let f = rows[i][c] * pivot_inv;
                    for k in c..cols {
                        let delta = f * rows[r][k];
                        rows[i][k] = rows[i][k] - delta;
                    }
                }
            }
            r += 1;
        }
    }
    r
}

fn main() {
    let mut rng = Rng(20261205);
    let mut results: Vec<(&str, &str, bool)> = Vec::new();
    let mut values: Vec<(String, String)> = Vec::new();
    let e = |p: usize| o_unit(p);
    let q = Q::new;
    let cr = C::real;
    // the two elements of the worked examples
    let g: H = [cr(5, 4), ZERO, ZERO, C::imag(3, 4)]; // the boost
    let v: H = [cr(3, 5), ZERO, cr(4, 5), ZERO]; // the isospin rotation

    // ---- E1: quaternions and the matrix map -----------------------------------
    {
        let mut ok = true;
        let sgn = |j: usize, k: usize| -> (i128, usize) {
            match (j, k) {
                (1, 2) => (1, 3),
                (2, 3) => (1, 1),
                (3, 1) => (1, 2),
                (2, 1) => (-1, 3),
                (3, 2) => (-1, 1),
                (1, 3) => (-1, 2),
                _ => (0, 0),
            }
        };
        for j in 1..4 {
            for k in 1..4 {
                let prod = h_mul(h_unit(j), h_unit(k));
                let expect = if j == k {
                    h_scale(-ONE, h_unit(0))
                } else {
                    let (s, l) = sgn(j, k);
                    h_scale(cr(s, 1), h_unit(l))
                };
                ok &= prod == expect;
            }
        }
        for _ in 0..6 {
            let (b, c) = (rng.biquat(), rng.biquat());
            ok &= m_ll(h_mul(b, c)) == mmul(&m_ll(b), &m_ll(c));
            ok &= det2(&m_ll(b)) == h_norm(b);
            ok &= m_ll(h_dagger(b)) == dagger(&m_ll(b));
            ok &= h_mul(b, h_bar(b)) == h_scale(h_norm(b), h_unit(0));
            // associativity of the bi-quaternions
            let d = rng.biquat();
            ok &= h_mul(h_mul(b, c), d) == h_mul(b, h_mul(c, d));
        }
        results.push(("E1", "quaternion units obey e_j e_k = -delta e0 + sgn e_l; M is multiplicative; det M(b) = N(b); M(b^dagger) = M(b)^dagger; b bar(b) = N(b) e0; associativity", ok));
    }

    // ---- E2: unit bi-quaternions and SL(2,C) ----------------------------------
    {
        let mut ok = true;
        ok &= h_norm(g) == ONE;
        ok &= m_ll(g) == diag(&[cr(2, 1), cr(1, 2)]);
        ok &= m_ll(h_star(g)) == diag(&[cr(1, 2), cr(2, 1)]);
        for _ in 0..5 {
            let u = rng.unit_biquat();
            ok &= h_norm(u) == ONE;
            ok &= h_mul(u, h_bar(u)) == h_unit(0);
            ok &= det2(&m_ll(u)) == ONE;
            ok &= m_ll(h_star(u)) == inv2(&dagger(&m_ll(u)));
            let w = rng.unit_quat();
            ok &= h_norm(w) == ONE && w.iter().all(|x| x.im.is_zero());
            ok &= mmul(&m_ll(w), &dagger(&m_ll(w))) == ident(2);
        }
        results.push(("E2", "unit bi-quaternions: N = 1, inverse = conjugate, det M = 1, M(g~) = (M(g)^dagger)^-1; real ones are unitary; example g = 5/4 e0 + 3/4 i e3 has M(g) = diag(2, 1/2), M(g~) = diag(1/2, 2)", ok));
    }

    // ---- E3: M31 and its Lorentz group ----------------------------------------
    {
        let mut ok = true;
        for _ in 0..5 {
            let x = [rng.rational(), rng.rational(), rng.rational(), rng.rational()];
            let px = point(x);
            ok &= h_dagger(px) == px;
            ok &= h_norm(px) == C::new(interval(x), Q::int(0));
            ok &= det2(&m_ll(px)) == h_norm(px);
            let u = rng.unit_biquat();
            let image = h_mul(h_mul(u, px), h_dagger(u));
            ok &= h_dagger(image) == image && h_norm(image) == h_norm(px);
            let l = lorentz(u);
            ok &= l.iter().flatten().all(|c| c.im.is_zero());
            // coordinates of the image: x'^0 = xi_0, x'^j = xi_j / i
            let coords = [image[0], -(I * image[1]), -(I * image[2]), -(I * image[3])];
            for mu in 0..4 {
                let mut s = ZERO;
                for nu in 0..4 {
                    s = s + l[mu][nu] * C::new(x[nu], Q::int(0));
                }
                ok &= s == coords[mu];
            }
            // L^T eta L = eta
            for mu in 0..4 {
                for nu in 0..4 {
                    let mut s = ZERO;
                    for a in 0..4 {
                        s = s + l[a][mu] * eta(a, a) * l[a][nu];
                    }
                    ok &= s == eta(mu, nu);
                }
            }
            let w = rng.unit_biquat();
            ok &= lorentz(h_mul(u, w)) == mmul(&l, &lorentz(w));
            ok &= lorentz(h_scale(-ONE, u)) == l;
        }
        // the example
        let l = lorentz(g);
        let z = ZERO;
        let expect: Mat = vec![
            vec![cr(17, 8), z, z, cr(15, 8)],
            vec![z, ONE, z, z],
            vec![z, z, ONE, z],
            vec![cr(15, 8), z, z, cr(17, 8)],
        ];
        ok &= l == expect;
        let x = [q(5, 1), q(1, 1), q(2, 1), q(2, 1)];
        let image = h_mul(h_mul(g, point(x)), h_dagger(g));
        ok &= image == point([q(115, 8), q(1, 1), q(2, 1), q(109, 8)]);
        ok &= interval(x) == q(16, 1) && interval([q(115, 8), q(1, 1), q(2, 1), q(109, 8)]) == q(16, 1);
        // frames: the canonical frame and a turned frame
        let frame: Vec<H> = (0..4).map(|mu| if mu == 0 { h_unit(0) } else { h_scale(I, h_unit(mu)) }).collect();
        let u = rng.unit_biquat();
        let turned: Vec<H> = frame.iter().map(|f| h_mul(h_mul(h_star(u), *f), h_dagger(h_star(u)))).collect();
        let half = cr(1, 2);
        for mu in 0..4 {
            ok &= m_ll(frame[mu]) == sigma(mu);
            for nu in 0..4 {
                for fr in [&frame, &turned] {
                    let pol = half * (h_norm(h_add(fr[mu], fr[nu])) - h_norm(fr[mu]) - h_norm(fr[nu]));
                    ok &= pol == eta(mu, nu);
                }
            }
        }
        results.push(("E3", "M31: N(x) = interval = det M(x); x -> g x g^dagger keeps M31 and the interval and is the matrix L(g); L^T eta L = eta; L(gh) = L(g)L(h); L(-g) = L(g); example boost with 17/8, 15/8 maps (5,1,2,2) to (115/8,1,2,109/8), interval 16; frames stay frames", ok));
    }

    // ---- E4: octonions ----------------------------------------------------------
    {
        let mut ok = true;
        let triples = [(1, 2, 3), (1, 4, 5), (2, 4, 6), (3, 4, 7), (1, 7, 6), (2, 5, 7), (3, 6, 5)];
        for (a, b, c) in triples {
            ok &= o_mul(e(a), e(b)) == e(c) && o_mul(e(b), e(c)) == e(a) && o_mul(e(c), e(a)) == e(b);
        }
        for p in 1..8 {
            ok &= o_mul(e(p), e(p)) == o_neg(e(0));
            for r in 1..8 {
                if p != r {
                    ok &= o_mul(e(p), e(r)) == o_neg(o_mul(e(r), e(p)));
                }
            }
        }
        ok &= o_mul(o_mul(e(1), e(2)), e(4)) == e(7);
        ok &= o_mul(e(1), o_mul(e(2), e(4))) == o_neg(e(7));
        let mut nonassoc = 0;
        for p in 0..8 {
            for r in 0..8 {
                for s in 0..8 {
                    if o_mul(o_mul(e(p), e(r)), e(s)) != o_mul(e(p), o_mul(e(r), e(s))) {
                        nonassoc += 1;
                    }
                }
            }
        }
        ok &= nonassoc == 168;
        values.push(("number of ordered triples of octonion units".to_string(), "512".to_string()));
        values.push(("number of ordered triples of octonion units that do not associate".to_string(), nonassoc.to_string()));
        for _ in 0..4 {
            let (x, y, z) = (rng.bioct(), rng.bioct(), rng.bioct());
            ok &= o_mul(o_mul(x, x), y) == o_mul(x, o_mul(x, y));
            ok &= o_mul(o_mul(x, y), y) == o_mul(x, o_mul(y, y));
            ok &= o_mul(z, o_mul(x, o_mul(z, y))) == o_mul(o_mul(o_mul(z, x), z), y);
            ok &= o_mul(o_mul(o_mul(y, z), x), z) == o_mul(y, o_mul(z, o_mul(x, z)));
            ok &= o_mul(o_mul(z, x), o_mul(y, z)) == o_mul(o_mul(z, o_mul(x, y)), z);
            ok &= o_norm(o_mul(x, y)) == o_norm(x) * o_norm(y);
            ok &= o_mul(x, o_bar(x)) == o_scale(o_norm(x), e(0));
        }
        results.push(("E4", "octonions by the rule of Cayley and Dickson: the seven triples; (e1 e2) e4 = e7, e1 (e2 e4) = -e7; exactly 168 of the 512 triples of units do not associate; alternativity, the three Moufang identities and N(xy) = N(x)N(y) for random bi-octonions", ok));
    }

    // ---- E5: loops: the sixteen units, and the Lorentz super-loop -----------------
    {
        let mut ok = true;
        let mut sixteen: Vec<O> = Vec::new();
        for p in 0..8 {
            sixteen.push(e(p));
            sixteen.push(o_neg(e(p)));
        }
        let index = |x: &O| sixteen.iter().position(|y| y == x);
        for a in &sixteen {
            let mut row = [false; 16];
            let mut col = [false; 16];
            for x in &sixteen {
                match (index(&o_mul(*a, *x)), index(&o_mul(*x, *a))) {
                    (Some(i), Some(j)) => {
                        row[i] = true;
                        col[j] = true;
                    }
                    _ => ok = false,
                }
            }
            ok &= row.iter().all(|b| *b) && col.iter().all(|b| *b);
        }
        for x in &sixteen {
            for y in &sixteen {
                for z in &sixteen {
                    ok &= o_mul(*z, o_mul(*x, o_mul(*z, *y))) == o_mul(o_mul(o_mul(*z, *x), *z), *y);
                    ok &= o_mul(o_mul(o_mul(*y, *z), *x), *z) == o_mul(*y, o_mul(*z, o_mul(*x, *z)));
                    ok &= o_mul(o_mul(*z, *x), o_mul(*y, *z)) == o_mul(o_mul(*z, o_mul(*x, *y)), *z);
                }
            }
        }
        // the instance printed in the manuscript
        ok &= o_mul(e(1), e(4)) == e(5) && o_mul(e(2), e(5)) == e(7) && o_mul(e(1), e(7)) == e(6);
        ok &= o_mul(e(1), e(2)) == e(3) && o_mul(e(3), e(1)) == e(2) && o_mul(e(2), e(4)) == e(6);
        ok &= o_mul(e(3), e(4)) == e(7) && o_mul(e(1), e(6)) == o_neg(e(7)) && o_mul(e(4), e(5)) == e(1);
        for _ in 0..3 {
            let (w1, w2, y) = (rng.unit_bioct(), rng.unit_bioct(), rng.bioct());
            ok &= o_norm(w1) == ONE && o_norm(o_mul(w1, w2)) == ONE;
            ok &= o_mul(w1, o_bar(w1)) == e(0);
            ok &= o_mul(o_bar(w1), o_mul(w1, y)) == y && o_mul(o_mul(y, w1), o_bar(w1)) == y;
        }
        // the example w = 3/5 e0 + 4/5 e4
        let w = o_add(o_scale(cr(3, 5), e(0)), o_scale(cr(4, 5), e(4)));
        ok &= o_norm(w) == ONE;
        let x = o_mul(o_bar(w), e(1));
        ok &= x == o_add(o_scale(cr(3, 5), e(1)), o_scale(cr(4, 5), e(5)));
        ok &= o_mul(w, x) == e(1);
        ok &= o_mul(e(4), e(1)) == o_neg(e(5));
        let gw = o_mul(o_from_h(g), w);
        let wg = o_mul(w, o_from_h(g));
        ok &= gw == O { a: h_scale(cr(3, 5), g), b: h_scale(cr(4, 5), g) };
        ok &= wg == O { a: h_scale(cr(3, 5), g), b: h_scale(cr(4, 5), h_bar(g)) };
        ok &= gw != wg;
        results.push(("E5", "the sixteen octonions +-e_p are closed under the product, every row and column of their table is a permutation, and the three Moufang identities hold on all 16^3 triples; unit bi-octonions: products have norm 1, inverse = conjugate, the two divisions; example w = 3/5 e0 + 4/5 e4", ok));
    }

    // ---- E6: the tangent algebra ---------------------------------------------------
    {
        let mut ok = true;
        for _ in 0..5 {
            let (b, bp) = (rng.biquat(), rng.biquat());
            let mut u = rng.biquat();
            u[0] = ZERO;
            let lhs = o_comm(o_from_h(u), o_charge(b));
            ok &= lhs == o_charge(h_scale(cr(2, 1), h_mul(b, u)));
            let br = o_comm(o_charge(b), o_charge(bp));
            let expect = h_sub(h_mul(h_bar(b), bp), h_mul(h_bar(bp), b));
            ok &= br == o_from_h(expect) && expect[0].is_zero();
        }
        ok &= o_comm(e(4), e(5)) == o_scale(cr(2, 1), e(1));
        ok &= o_jac(e(1), e(2), e(4)) == o_scale(cr(12, 1), e(7));
        ok &= o_jac(e(4), e(5), e(6)) == o_scale(cr(-12, 1), e(7));
        let mut rows: Vec<Vec<C>> = Vec::new();
        for p in 1..8 {
            for r in 1..8 {
                for s in 1..8 {
                    rows.push(o_coeffs(o_jac(e(p), e(r), e(s))).to_vec());
                }
            }
        }
        let rk = rank(rows);
        ok &= rk == 7;
        values.push(("rank of the Jacobi sums of all triples of imaginary octonion units (complex dimension of their span)".to_string(), rk.to_string()));
        results.push(("E6", "tangent algebra: [u, b e4] = 2 (b u) e4; [b e4, b' e4] = bar(b) b' - bar(b') b, an imaginary bi-quaternion; [e4, e5] = 2 e1; the Jacobi sum of (e1, e2, e4) is 12 e7, of (e4, e5, e6) is -12 e7; the Jacobi sums of all triples of units span all 7 imaginary directions", ok));
    }

    // ---- E7: the automorphisms -------------------------------------------------------
    {
        let mut ok = true;
        let phi = |gg: H, vv: H, x: O| O { a: h_mul(h_mul(gg, x.a), h_bar(gg)), b: h_mul(h_mul(vv, x.b), h_bar(gg)) };
        for _ in 0..4 {
            let (g1, v1, g2, v2) = (rng.unit_biquat(), rng.unit_quat(), rng.unit_biquat(), rng.unit_quat());
            let (x, y) = (rng.bioct(), rng.bioct());
            ok &= phi(g1, v1, o_mul(x, y)) == o_mul(phi(g1, v1, x), phi(g1, v1, y));
            ok &= o_norm(phi(g1, v1, x)) == o_norm(x);
            ok &= phi(g1, v1, phi(g2, v2, x)) == phi(h_mul(g1, g2), h_mul(v1, v2), x);
            ok &= phi(g1, h_unit(0), o_from_h(g2)) == o_from_h(h_mul(h_mul(g1, g2), h_inv(g1)));
            let minus = h_scale(-ONE, h_unit(0));
            ok &= phi(minus, h_unit(0), x) == O { a: x.a, b: h_scale(-ONE, x.b) };
            // the loop's own conjugation is a different map: g (b e4) bar(g) = (b g g) e4
            let b = rng.biquat();
            let c1 = o_mul(o_mul(o_from_h(g1), o_charge(b)), o_from_h(h_bar(g1)));
            let c2 = o_mul(o_from_h(g1), o_mul(o_charge(b), o_from_h(h_bar(g1))));
            let expect = o_charge(h_mul(h_mul(b, g1), g1));
            ok &= c1 == expect && c2 == expect;
        }
        results.push(("E7", "phi_{g,v}(a + b e4) = g a bar(g) + (v b bar(g)) e4 respects the product and the norm; phi_{g,v} phi_{h,v'} = phi_{gh,vv'}; on unit bi-quaternions it is h -> g h g^-1; the rotation by 2 pi is +1 on bi-quaternions and -1 on spinor charges; g (b e4) bar(g) = (b g g) e4", ok));
    }

    // ---- E8: the spinor charges ----------------------------------------------------------
    {
        let mut ok = true;
        for _ in 0..5 {
            let (b, g1, v1) = (rng.biquat(), rng.unit_biquat(), rng.unit_quat());
            ok &= psi_prime(h_mul(b, h_bar(g1))) == mmul(&m_ll(g1), &psi_prime(b));
            ok &= psi_prime(h_mul(v1, b)) == mmul(&psi_prime(b), &transpose(&m_ll(v1)));
        }
        let z = ZERO;
        ok &= psi_prime(h_unit(0)) == vec![vec![z, -ONE], vec![ONE, z]];
        ok &= o_charge(h_mul(h_unit(0), h_bar(g))) == o_add(o_scale(cr(5, 4), e(4)), o_scale(C::imag(-3, 4), e(7)));
        ok &= psi_prime(h_bar(g)) == vec![vec![z, cr(-2, 1)], vec![cr(1, 2), z]];
        ok &= psi_prime(h_bar(g)) == mmul(&m_ll(g), &psi_prime(h_unit(0)));
        ok &= m_ll(v) == vec![vec![cr(3, 5), cr(-4, 5)], vec![cr(4, 5), cr(3, 5)]];
        ok &= psi_prime(v) == vec![vec![cr(4, 5), cr(-3, 5)], vec![cr(3, 5), cr(4, 5)]];
        results.push(("E8", "spinor charges: psi'(b bar(g)) = M(g) psi'(b) and psi'(v b) = psi'(b) M(v)^T; examples: psi'(e0) = [[0,-1],[1,0]], the boost sends e4 to 5/4 e4 - 3/4 i e7 with psi' = [[0,-2],[1/2,0]], psi'(v) = [[4/5,-3/5],[3/5,4/5]]", ok));
    }

    // ---- E9: Dirac spinors -----------------------------------------------------------------
    {
        let mut ok = true;
        for mu in 0..4 {
            for nu in 0..4 {
                let anti = madd(&mmul(&gamma(mu), &gamma(nu)), &mmul(&gamma(nu), &gamma(mu)));
                ok &= anti == mscale(cr(2, 1) * eta(mu, nu), &ident(4));
            }
        }
        let gch = mscale(I, &mmul(&mmul(&gamma(0), &gamma(1)), &mmul(&gamma(2), &gamma(3))));
        ok &= gch == diag(&[-ONE, -ONE, ONE, ONE]);
        let z2 = mat(2, 2);
        let c_ll = mscale(I, &mmul(&gamma(2), &gamma(0)));
        ok &= c_ll == blocks(&e_ll(), &z2, &z2, &mscale(-ONE, &e_ll()));
        let sing = mmul(&c_ll, &gch);
        ok &= sing == mscale(-ONE, &blocks(&e_ll(), &z2, &z2, &e_ll()));
        ok &= transpose(&sing) == mscale(-ONE, &sing);
        for _ in 0..4 {
            let u = rng.unit_biquat();
            let s = s_ll(u);
            let s_inv = blocks(&inv2(&m_ll(h_star(u))), &z2, &z2, &inv2(&m_ll(u)));
            ok &= mmul(&s, &s_inv) == ident(4);
            let l = lorentz(u);
            for mu in 0..4 {
                let lhs = mmul(&mmul(&s_inv, &gamma(mu)), &s);
                let mut rhs = mat(4, 4);
                for nu in 0..4 {
                    rhs = madd(&rhs, &mscale(l[mu][nu], &gamma(nu)));
                }
                ok &= lhs == rhs;
            }
            ok &= mmul(&mmul(&transpose(&s), &sing), &s) == sing;
        }
        // the example: a particle at rest with spin up, boosted by g (the factor 1/sqrt 2 and the mass are dropped)
        let s = s_ll(g);
        ok &= s == diag(&[cr(1, 2), cr(2, 1), cr(2, 1), cr(1, 2)]);
        let rest: Mat = vec![vec![ONE], vec![ZERO], vec![ONE], vec![ZERO]];
        ok &= mmul(&gamma(0), &rest) == rest;
        let boosted = mmul(&s, &rest);
        ok &= boosted == vec![vec![cr(1, 2)], vec![ZERO], vec![cr(2, 1)], vec![ZERO]];
        // gamma^mu k_mu = gamma^0 k^0 - gamma^3 k^3 with k = (17/8, 0, 0, 15/8)
        let slash = madd(&mscale(cr(17, 8), &gamma(0)), &mscale(cr(-15, 8), &gamma(3)));
        ok &= mmul(&slash, &boosted) == boosted;
        results.push(("E9", "Dirac matrices: Clifford relation; gamma^ch = diag(-1,-1,1,1); S(g)^-1 gamma^mu S(g) = L(g)_{mu nu} gamma^nu; C = diag(E,-E); Sing = -diag(E,E) is antisymmetric and S^T Sing S = Sing; example: S(g) = diag(1/2,2,2,1/2) turns (1,0,1,0) into (1/2,0,2,0), which solves the Dirac equation with k = m (17/8,0,0,15/8)", ok));
    }

    // ---- E10: isospin and the pair matrices -----------------------------------------------------
    {
        let mut ok = true;
        let rot = |uu: &Mat| -> Mat {
            // R_{iota iota'} = (1/2) tr(sigma_iota U sigma_iota' U^dagger)
            let mut r = mat(3, 3);
            for a in 0..3 {
                for b in 0..3 {
                    r[a][b] = cr(1, 2) * trace(&mmul(&mmul(&sigma(a + 1), uu), &mmul(&sigma(b + 1), &dagger(uu))));
                }
            }
            r
        };
        let uu = m_ll(v);
        ok &= mmul(&uu, &dagger(&uu)) == ident(2) && det2(&uu) == ONE;
        let r = rot(&uu);
        let z = ZERO;
        ok &= r == vec![vec![cr(-7, 25), z, cr(24, 25)], vec![z, ONE, z], vec![cr(-24, 25), z, cr(-7, 25)]];
        ok &= mmul(&r, &vec![vec![z], vec![z], vec![ONE]]) == vec![vec![cr(24, 25)], vec![z], vec![cr(-7, 25)]];
        ok &= mmul(&uu, &vec![vec![ONE], vec![z]]) == vec![vec![cr(3, 5)], vec![cr(4, 5)]];
        let el = e_ll();
        ok &= transpose(&el) == mscale(-ONE, &el);
        let z2 = mat(2, 2);
        let sing = mscale(-ONE, &blocks(&el, &z2, &z2, &el));
        for a in 1..4 {
            let et = mmul(&el, &sigma(a));
            ok &= transpose(&et) == et;
            let pair = kron(&sing, &et);
            ok &= transpose(&pair) == mscale(-ONE, &pair);
        }
        let single = kron(&sing, &el);
        ok &= transpose(&single) == single;
        for _ in 0..4 {
            let w = m_ll(rng.unit_quat());
            let rw = rot(&w);
            for a in 0..3 {
                let lhs = mmul(&mmul(&transpose(&w), &mmul(&el, &sigma(a + 1))), &w);
                let mut rhs = mat(2, 2);
                for b in 0..3 {
                    rhs = madd(&rhs, &mscale(rw[a][b], &mmul(&el, &sigma(b + 1))));
                }
                ok &= lhs == rhs;
            }
        }
        // the exchange operator sum_iota (tau/2)x(tau/2) on the four states of two doublets
        let mut ex = mat(4, 4);
        for a in 1..4 {
            ex = madd(&ex, &mscale(cr(1, 4), &kron(&sigma(a), &sigma(a))));
        }
        let col = |c: [i128; 4]| -> Mat { c.iter().map(|x| vec![cr(*x, 1)]).collect() };
        for s in [col([1, 0, 0, 0]), col([0, 1, 1, 0]), col([0, 0, 0, 1])] {
            ok &= mmul(&ex, &s) == mscale(cr(1, 4), &s);
        }
        let anti = col([0, 1, -1, 0]);
        ok &= mmul(&ex, &anti) == mscale(cr(-3, 4), &anti);
        let zz = mscale(cr(1, 4), &kron(&sigma(3), &sigma(3)));
        ok &= mmul(&zz, &col([0, 1, 1, 0])) == mscale(cr(-1, 4), &col([0, 1, 1, 0]));
        results.push(("E10", "isospin: M(v) for v = 3/5 e0 + 4/5 e2 is [[3/5,-4/5],[4/5,3/5]], a rotation about the second axis with cos = -7/25, sin = 24/25; E tau_iota symmetric, Sing x E tau_iota antisymmetric, Sing x E symmetric; U^T (E tau_iota) U = R_{iota iota'} E tau_iota'; the exchange operator is +1/4 on the triplet and -3/4 on the singlet, its third term -1/4 on the pair (+)(-)", ok));
    }

    // ---- E11: the gauge group as a semidirect product (the worked example) -----------------------
    {
        // an element (M, a, U): M a 2x2 matrix of determinant 1, a a translation, U a unitary 2x2 matrix
        type El = (Mat, [Q; 4], Mat);
        let lor = |m: &Mat| -> Mat {
            let md = dagger(m);
            let mut l = mat(4, 4);
            for mu in 0..4 {
                for nu in 0..4 {
                    l[mu][nu] = cr(1, 2) * trace(&mmul(&mmul(&sigma(mu), m), &mmul(&sigma(nu), &md)));
                }
            }
            l
        };
        let act = |l: &Mat, a: [Q; 4]| -> [Q; 4] {
            let mut out = [Q::int(0); 4];
            for mu in 0..4 {
                for nu in 0..4 {
                    out[mu] = out[mu] + l[mu][nu].re * a[nu];
                }
            }
            out
        };
        let add4 = |a: [Q; 4], b: [Q; 4]| [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]];
        let neg4 = |a: [Q; 4]| [-a[0], -a[1], -a[2], -a[3]];
        let prod = |x: &El, y: &El| -> El { (mmul(&x.0, &y.0), add4(act(&lor(&x.0), y.1), x.1), mmul(&x.2, &y.2)) };
        let inverse = |x: &El| -> El {
            let mi = inv2(&x.0);
            (mi.clone(), neg4(act(&lor(&mi), x.1)), inv2(&x.2))
        };
        let zero4 = [Q::int(0); 4];
        let mut ok = true;
        let m = diag(&[cr(2, 1), cr(1, 2)]);
        let a = [q(1, 1), q(0, 1), q(0, 1), q(0, 1)];
        let uu = m_ll(v);
        let boost: El = (m.clone(), zero4, ident(2));
        let trans: El = (ident(2), a, uu.clone());
        let c1 = prod(&prod(&boost, &trans), &inverse(&boost));
        ok &= c1 == (ident(2), [q(17, 8), q(0, 1), q(0, 1), q(15, 8)], uu.clone());
        let t: El = (ident(2), a, ident(2));
        let c2 = prod(&prod(&t, &boost), &inverse(&t));
        ok &= c2 == (m.clone(), [q(-9, 8), q(0, 1), q(0, 1), q(-15, 8)], ident(2));
        // every element is (1, a, U)(M, 0, 1) in exactly one way
        let general: El = (m.clone(), [q(3, 1), q(-1, 2), q(2, 3), q(1, 1)], uu.clone());
        let left: El = (ident(2), general.1, general.2.clone());
        let right: El = (general.0.clone(), zero4, ident(2));
        ok &= prod(&left, &right) == general;
        // associativity of the product on three elements
        let x: El = (m_ll(rng.unit_biquat()), [q(1, 2), q(1, 1), q(0, 1), q(-2, 1)], m_ll(rng.unit_quat()));
        ok &= prod(&prod(&general, &x), &boost) == prod(&general, &prod(&x, &boost));
        ok &= prod(&x, &inverse(&x)) == (ident(2), zero4, ident(2));
        results.push(("E11", "gauge group, elements (M, a, U): boost conjugates the translation (1,0,0,0) into (17/8,0,0,15/8) (the translations with the compact group are a normal subgroup); the translation conjugates the boost into (M, (-9/8,0,0,-15/8), 1) (SL(2,C) is not normal); unique factorization (1,a,U)(M,0,1)", ok));
    }

    // ---- E12: the two-level problem of one pair state ----------------------------------------------
    {
        let mut ok = true;
        for (xi, delta, energy) in [(3i128, 4i128, 5i128), (-5, 12, 13), (0, 7, 7)] {
            ok &= xi * xi + delta * delta == energy * energy;
            // the matrix [[0, -Delta], [-Delta, 2 xi]]: trace 2 xi, determinant -Delta^2
            let (lo, hi) = (xi - energy, xi + energy);
            ok &= lo + hi == 2 * xi && lo * hi == -delta * delta;
            // eigenvector (u, v) of the lower eigenvalue: -Delta v = lo u, so (u, v) = (Delta, -lo) = (Delta, energy - xi)
            let (u, vv) = (Q::int(delta), Q::int(energy - xi));
            // second row: -Delta u + 2 xi v = lo v
            ok &= -(Q::int(delta) * u) + Q::int(2 * xi) * vv == Q::int(lo) * vv;
            let n2 = u * u + vv * vv;
            let occupation = vv * vv * n2.inv();
            let amplitude = u * vv * n2.inv();
            ok &= occupation == Q::new(energy - xi, 2 * energy);
            ok &= amplitude == Q::new(delta, 2 * energy);
        }
        results.push(("E12", "one pair state: the matrix [[0,-Delta],[-Delta,2 xi]] has the eigenvalues xi -+ E, E^2 = xi^2 + Delta^2; in the lower state the occupation is (1/2)(1 - xi/E) and the pair amplitude Delta/(2E) (three rational examples, among them xi = 3, Delta = 4, E = 5)", ok));
    }

    // ---- E13: a super-loop with a compact group: the octonions of norm 1 with real coefficients ------
    // (worked example "A super-loop" of Appendix C).  Its group is the group of the quaternions of norm 1,
    // whose matrices are SU(2); the four directions e4..e7 turn under it as spin one-half.
    {
        let mut ok = true;
        let is_real = |x: O| o_coeffs(x).iter().all(|c| c.im.is_zero());
        // the automorphism of a quaternion gg of norm 1: a + b e4 -> gg a bar(gg) + (b bar(gg)) e4
        let phi = |gg: H, x: O| O { a: h_mul(h_mul(gg, x.a), h_bar(gg)), b: h_mul(x.b, h_bar(gg)) };
        for _ in 0..4 {
            let (x, y) = (rng.unit_oct_real(), rng.unit_oct_real());
            let (g1, g2) = (rng.unit_quat(), rng.unit_quat());
            // (i) a loop: the product of two is real and of norm 1; the inverse is the conjugate; x w = y is solved by w = bar(x) y
            ok &= is_real(x) && o_norm(x) == ONE && is_real(o_mul(x, y)) && o_norm(o_mul(x, y)) == ONE;
            ok &= o_mul(x, o_bar(x)) == o_unit(0) && o_mul(x, o_mul(o_bar(x), y)) == y;
            // (ii) the group inside: the quaternions of norm 1; their matrices are unitary with determinant 1
            ok &= is_real(o_from_h(g1)) && h_norm(h_mul(g1, g2)) == ONE;
            ok &= mmul(&m_ll(g1), &dagger(&m_ll(g1))) == ident(2) && det2(&m_ll(g1)) == ONE;
            // (iii) the automorphism keeps the real octonions and respects the product
            ok &= is_real(phi(g1, x)) && phi(g1, o_mul(x, y)) == o_mul(phi(g1, x), phi(g1, y));
            // (iv) the four other directions turn as spin one-half: the matrix psi' of b is multiplied by M(g)
            let b: H = [C::new(rng.rational(), Q::int(0)), C::new(rng.rational(), Q::int(0)), C::new(rng.rational(), Q::int(0)), C::new(rng.rational(), Q::int(0))];
            ok &= psi_prime(h_mul(b, h_bar(g1))) == mmul(&m_ll(g1), &psi_prime(b));
        }
        // a full turn, g = -e0: every quaternion stays, the four other directions change their sign
        let minus = h_scale(-ONE, h_unit(0));
        let w = o_add(o_scale(cr(3, 5), e(0)), o_scale(cr(4, 5), e(4)));
        ok &= phi(minus, w) == o_add(o_scale(cr(3, 5), e(0)), o_scale(cr(-4, 5), e(4)));
        // the example of the manuscript: g = 3/5 e0 + 4/5 e3, a rotation about the third axis
        let gr: H = [cr(3, 5), ZERO, ZERO, cr(4, 5)];
        ok &= h_norm(gr) == ONE;
        ok &= phi(gr, e(1)) == o_add(o_scale(cr(-7, 25), e(1)), o_scale(cr(24, 25), e(2)));
        ok &= phi(gr, e(2)) == o_add(o_scale(cr(-24, 25), e(1)), o_scale(cr(-7, 25), e(2)));
        ok &= phi(gr, e(3)) == e(3);
        ok &= phi(gr, e(4)) == o_add(o_scale(cr(3, 5), e(4)), o_scale(cr(-4, 5), e(7)));
        ok &= phi(gr, e(5)) == o_add(o_scale(cr(3, 5), e(5)), o_scale(cr(4, 5), e(6)));
        ok &= phi(gr, e(6)) == o_add(o_scale(cr(-4, 5), e(5)), o_scale(cr(3, 5), e(6)));
        ok &= phi(gr, e(7)) == o_add(o_scale(cr(4, 5), e(4)), o_scale(cr(3, 5), e(7)));
        ok &= m_ll(gr) == vec![vec![C::new(q(3, 5), q(-4, 5)), ZERO], vec![ZERO, C::new(q(3, 5), q(4, 5))]];
        results.push(("E13", "a super-loop with a compact group: the octonions of norm 1 with real coefficients are closed under the product, the inverse is the conjugate, they contain the quaternions of norm 1 (matrices in SU(2)); the map a + b e4 -> g a bar(g) + (b bar(g)) e4 of such a quaternion keeps them and respects the product; e4..e7 turn as spin one-half (psi' multiplied by M(g); a full turn gives -1); example g = 3/5 e0 + 4/5 e3: e1 -> -7/25 e1 + 24/25 e2, e2 -> -24/25 e1 - 7/25 e2, e3 -> e3, e4 -> 3/5 e4 - 4/5 e7, e5 -> 3/5 e5 + 4/5 e6, e6 -> -4/5 e5 + 3/5 e6, e7 -> 4/5 e4 + 3/5 e7", ok));
    }

    // ---- output ---------------------------------------------------------------------------------------
    let mut all = true;
    let mut tsv = String::from("id\twhat\tverdict\n");
    for (id, what, ok) in &results {
        let verdict = if *ok { "verified" } else { "FAILS" };
        println!("{:<4} {:<9} {}", id, verdict, what);
        tsv.push_str(&format!("{}\t{}\t{}\n", id, what, verdict));
        all &= *ok;
    }
    let mut vt = String::from("quantity\tvalue\n");
    for (name, val) in &values {
        println!("{:<100} {}", name, val);
        vt.push_str(&format!("{}\t{}\n", name, val));
    }
    println!("ALL CHECKS VERIFIED: {}", all);
    let dir = "../../../reports/manuscript";
    fs::create_dir_all(dir).expect("cannot create the folder reports/manuscript");
    fs::write(format!("{}/algebra_rust.tsv", dir), tsv).expect("cannot write algebra_rust.tsv");
    fs::write(format!("{}/algebra_values_rust.tsv", dir), vt).expect("cannot write algebra_values_rust.tsv");
    if !all {
        std::process::exit(1);
    }
}
