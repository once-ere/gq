//! darkenergy -- PROJECT gq, items [3] and [6]: the second version of the potential of
//! the dark spinor, its axial mode, and that mode as a candidate for dark energy.
//!
//! PART I.  THE POTENTIAL OF VERSION 2 IN THE MEAN FIELD (units: momentum cutoff k_max = 1).
//!   V2 = m_ds Psibar Psi - (G_P/2) Sum_iota [ (Psibar tau_iota Psi)^2 + (Psibar i gammaCh tau_iota Psi)^2 ].
//! Constant order parameters Sigma (a vector in dark isospin, for the scalar terms) and
//! Upsilon (for the pseudoscalar terms) give two Dirac fermions with the squared masses
//!   M+-^2 = a +- sqrt(b2),  a = m_ds^2 + Sigma^2 + Upsilon^2,  b2 = 4 |m_ds Sigma - Sigma x Upsilon|^2
//! (checked in exact algebra by the Wolfram program check_axial.wls).  Each Dirac fermion of
//! mass M contributes -2 Int d^4k/(2 pi)^4 ln(k^2 + M^2) to the energy density, so
//!   V(Sigma, Upsilon) = (Sigma^2 + Upsilon^2)/(2 G_P)
//!        - (1/(4 pi^2)) Int_0^1 k^3 [ ln((k^2 + M+^2)/(k^2 + m_ds^2)) + ln((k^2 + M-^2)/(k^2 + m_ds^2)) ] dk,
//! measured from Sigma = Upsilon = 0.  For parallel order parameters, Sigma = upsilon cos(alpha) n,
//! Upsilon = upsilon sin(alpha) n:  M+-^2 = m_ds^2 + upsilon^2 +- 2 m_ds upsilon |cos alpha|.
//! THE PROGRAM COMPUTES
//!   1. for m_ds = 0: the minimum upsilon_star of V along the parallel direction (it is the same
//!      for every alpha: the flat direction of the axial symmetry);
//!   2. that parallel order parameters have a lower energy than non-parallel ones of the same length;
//!   3. for m_ds > 0: V(alpha), minimized over upsilon at each alpha, and its comparison with the
//!      leading formula  8 I2 m_ds^2 upsilon_star^2 cos(alpha)^2,
//!      I2 = (1/(16 pi^2)) (ln(1 + 1/M^2) - 1/(1 + M^2)) at M = upsilon_star;
//!   4. the decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha (the kinetic term of
//!      the mode is (f_A^2/2)(d theta)^2; exact algebra: check_axial.wls, checks A6 to A8), the height
//!      V_A0 = 8 f_A^2 m_ds^2 of the potential (V_A0/2)(1 + cos theta), and the mass of the axial mode,
//!      m_A = sqrt(d^2V/dtheta^2)/f_A = sqrt(d^2V/dalpha^2)/(2 f_A), compared with its exact value 2 m_ds.
//!      (CORRECTION, 5 December 2026: the first version of this program used f_A = 2 upsilon_star sqrt(I2),
//!      twice the true value, and so printed half the true mass.)
//!
//! PART II.  THE AXIAL MODE IN THE EXPANDING UNIVERSE (dark energy).
//! Variables: l = ln(a) (a the scale factor, a = 1 today); theta(l) the angle, measured from the
//! top of its potential; F = f_A/Mbar (Mbar = 1/sqrt(kappa_E), the reduced Planck mass; the Planck
//! mass is M_Pl = sqrt(8 pi) Mbar, so the cutoff is k_max = F M_Pl/(sqrt(8 pi) f_A/k_max) = 5.797 F M_Pl);
//! y = F dtheta/dl; h = H/H_0 (the Hubble rate in units of its present value); energy densities in
//! units of 3 H_0^2 Mbar^2: matter Omega_mat exp(-3 l), potential v = (v0/2)(1 + cos theta).
//!   h^2 = (Omega_mat exp(-3 l) + v)/(1 - y^2/6)                         (Friedmann equation)
//!   dtheta/dl = y/F
//!   dy/dl = -(3 + dlnh/dl) y + (3 v0/(2 F)) sin(theta)/h^2            (field equation)
//!   dlnh/dl = -(1/2)(3 Omega_mat exp(-3 l)/h^2 + y^2)
//! Start at redshift 99 with theta = delta (the displacement from the top) and the slowly rolling
//! solution of the matter era, y = (v0/(3 F)) sin(delta)/h^2.  The height v0 is adjusted so that
//! h = 1 today (then the dark energy is the fraction 1 - Omega_mat of the present density).
//! Equation of state of the field: w_de = (h^2 y^2/6 - v)/(h^2 y^2/6 + v).
//! NUMERICAL METHOD: the second-order backward differentiation formula (BDF2; first step with the
//! trapezoidal rule), each step solved by Newton's method, with N and 2N steps and extrapolation
//! (the error of BDF2 is proportional to 1/N^2).  No Runge-Kutta method is used.
//! OUTPUT OF PART II: for several values of F, the displacement delta that gives a chosen present
//! value w_0 of the equation of state, the fitted slope w_a of w_de(a) = w_0 + w_a (1 - a) (least
//! squares on 0.4 <= a <= 1), and the mass of the mode in units of H_0, m_A/H_0 = sqrt(3 v0/2)/F.
//!
//! BUILD AND RUN (from code/rust/darkenergy): cargo run --release
//! OUTPUT (folder reports/darkenergy): results_rust.tsv, alpha_curve_rust.tsv,
//! quintessence_rust.tsv, wz_curves_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const G_P: f64 = 30.0; // quartic coupling (benchmark of the project)
const NK: usize = 4000; // Simpson intervals in k (even)
const OMEGA_MAT: f64 = 0.315; // present matter fraction (Planck 2018)
const Z_START: f64 = 99.0;

// ----------------------------------------------------------------------------
// Part I: the mean-field potential
// ----------------------------------------------------------------------------
/// (1/(8 pi^2)) Int_0^1 k^3 f(k) dk  =  Int d^4k/(2 pi)^4 f(|k|) with the cutoff |k| <= 1
fn int4<F: Fn(f64) -> f64>(f: F) -> f64 {
    let h = 1.0 / NK as f64;
    let g = |k: f64| k * k * k * f(k);
    let mut s = g(0.0) + g(1.0);
    for i in 1..NK {
        s += g(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0 / (8.0 * PI * PI)
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// the two squared masses for the order parameters sigma, ups and the mass parameter m
fn masses2(sigma: [f64; 3], ups: [f64; 3], m: f64) -> (f64, f64) {
    let a = m * m + dot(sigma, sigma) + dot(ups, ups);
    let c = cross(sigma, ups);
    let v = [m * sigma[0] - c[0], m * sigma[1] - c[1], m * sigma[2] - c[2]];
    let b = 2.0 * dot(v, v).sqrt();
    (a + b, (a - b).max(0.0))
}
/// the mean-field potential, measured from sigma = ups = 0
fn veff(sigma: [f64; 3], ups: [f64; 3], m: f64) -> f64 {
    let (mp, mm) = masses2(sigma, ups, m);
    // k^3 ln(k^2 + 0) is integrable; avoid ln(0) at the single point k = 0, where the weight k^3 vanishes
    let lnr = |k: f64, m2: f64| if k == 0.0 { 0.0 } else { ((k * k + m2) / (k * k + m * m)).ln() };
    (dot(sigma, sigma) + dot(ups, ups)) / (2.0 * G_P) - 2.0 * int4(|k| lnr(k, mp) + lnr(k, mm))
}
/// parallel order parameters of length u at the angle alpha, along the third axis
fn parallel(u: f64, alpha: f64) -> ([f64; 3], [f64; 3]) {
    ([0.0, 0.0, u * alpha.cos()], [0.0, 0.0, u * alpha.sin()])
}
fn golden_min<F: Fn(f64) -> f64>(f: F, mut a: f64, mut b: f64) -> f64 {
    let r = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..90 {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - r * (b - a);
            fc = f(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + r * (b - a);
            fd = f(d);
        }
    }
    0.5 * (a + b)
}
fn i2(m: f64) -> f64 {
    ((1.0 + 1.0 / (m * m)).ln() - 1.0 / (1.0 + m * m)) / (16.0 * PI * PI)
}
/// V minimized over the length upsilon, at the angle alpha, for the mass parameter m
fn v_alpha(alpha: f64, m: f64) -> (f64, f64) {
    let f = |u: f64| {
        let (s, p) = parallel(u, alpha);
        veff(s, p, m)
    };
    let u = golden_min(f, 0.2, 0.7);
    (f(u), u)
}

// ----------------------------------------------------------------------------
// Part II: the axial mode in the expanding universe
// ----------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct Model {
    f: f64,  // F = f_A / reduced Planck mass
    v0: f64, // height of the potential in units of 3 H_0^2 Mbar^2
}
fn hubble2(md: &Model, l: f64, theta: f64, y: f64) -> f64 {
    (OMEGA_MAT * (-3.0 * l).exp() + 0.5 * md.v0 * (1.0 + theta.cos())) / (1.0 - y * y / 6.0)
}
/// derivatives of (theta, y) with respect to l = ln a
fn rhs(md: &Model, l: f64, theta: f64, y: f64) -> (f64, f64) {
    let h2 = hubble2(md, l, theta, y);
    let dlnh = -0.5 * (3.0 * OMEGA_MAT * (-3.0 * l).exp() / h2 + y * y);
    (y / md.f, -(3.0 + dlnh) * y + 1.5 * md.v0 / md.f * theta.sin() / h2)
}
fn implicit_step(md: &Model, l_new: f64, base: (f64, f64), beta_h: f64, guess: (f64, f64)) -> (f64, f64) {
    let (mut x, mut y) = guess;
    for _ in 0..60 {
        let res = |x: f64, y: f64| {
            let (fx, fy) = rhs(md, l_new, x, y);
            (x - base.0 - beta_h * fx, y - base.1 - beta_h * fy)
        };
        let (r0, r1) = res(x, y);
        let (hx, hy) = (1e-7 * (x.abs() + 1e-9), 1e-7 * (y.abs() + 1e-9));
        let (ax, ay) = res(x + hx, y);
        let (bx, by) = res(x, y + hy);
        let (j00, j10, j01, j11) = ((ax - r0) / hx, (ay - r1) / hx, (bx - r0) / hy, (by - r1) / hy);
        let det = j00 * j11 - j01 * j10;
        let (dx, dy) = ((r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det);
        x -= dx;
        y -= dy;
        if dx.abs() <= 1e-14 * (x.abs() + 1e-14) && dy.abs() <= 1e-14 * (y.abs() + 1e-14) {
            break;
        }
    }
    (x, y)
}
/// integrate from redshift Z_START to today with n steps; returns the list of (l, theta, y)
fn evolve(md: &Model, delta: f64, n: usize) -> Vec<(f64, f64, f64)> {
    let l0 = -(1.0 + Z_START).ln();
    let h = -l0 / n as f64;
    let h2i = OMEGA_MAT * (-3.0 * l0).exp();
    let mut prev = (delta, md.v0 / (3.0 * md.f) * delta.sin() / h2i);
    let mut out = Vec::with_capacity(n + 1);
    out.push((l0, prev.0, prev.1));
    let (f0x, f0y) = rhs(md, l0, prev.0, prev.1);
    // first step: trapezoidal rule
    let base = (prev.0 + 0.5 * h * f0x, prev.1 + 0.5 * h * f0y);
    let mut cur = implicit_step(md, l0 + h, base, 0.5 * h, (prev.0 + h * f0x, prev.1 + h * f0y));
    out.push((l0 + h, cur.0, cur.1));
    for i in 2..=n {
        let base = ((4.0 * cur.0 - prev.0) / 3.0, (4.0 * cur.1 - prev.1) / 3.0);
        let new = implicit_step(md, l0 + i as f64 * h, base, 2.0 * h / 3.0, (2.0 * cur.0 - prev.0, 2.0 * cur.1 - prev.1));
        prev = cur;
        cur = new;
        out.push((l0 + i as f64 * h, cur.0, cur.1));
    }
    out
}
fn w_of(md: &Model, l: f64, theta: f64, y: f64) -> f64 {
    let h2 = hubble2(md, l, theta, y);
    let (kin, pot) = (h2 * y * y / 6.0, 0.5 * md.v0 * (1.0 + theta.cos()));
    (kin - pot) / (kin + pot)
}
/// h^2 today minus 1, for given F, delta, v0 (Richardson-extrapolated from n and 2n steps)
fn closure(f: f64, delta: f64, v0: f64, n: usize) -> f64 {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    (4.0 * hb - ha) / 3.0 - 1.0
}
/// the height v0 for which h = 1 today (bisection on [lo, hi]); None if there is no sign change
fn solve_v0(f: f64, delta: f64, n: usize) -> Option<f64> {
    let (mut lo, mut hi) = (0.2, 0.685);
    // for a field still at the top, v0 = 1 - Omega_mat = 0.685 closes the universe; a field that has rolled needs more
    let mut glo = closure(f, delta, lo, n);
    let mut ghi = closure(f, delta, hi, n);
    let mut tries = 0;
    while ghi < 0.0 && tries < 40 {
        lo = hi;
        glo = ghi;
        hi *= 1.15;
        ghi = closure(f, delta, hi, n);
        tries += 1;
    }
    if glo > 0.0 || ghi < 0.0 {
        return None;
    }
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if closure(f, delta, mid, n) > 0.0 { hi = mid } else { lo = mid }
    }
    Some(0.5 * (lo + hi))
}
/// present equation of state w_0, the fit (w0_fit, wa_fit) on 0.4 <= a <= 1, the present angle
fn observables(md: &Model, delta: f64, n: usize) -> (f64, f64, f64, f64) {
    let tr = evolve(md, delta, n);
    let last = *tr.last().unwrap();
    let w0 = w_of(md, 0.0, last.1, last.2);
    // least squares for w = c0 + c1 (1 - a) on the points with a >= 0.4, weighted uniformly in a
    let (mut s1, mut sx, mut sxx, mut sw, mut sxw) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for k in 1..tr.len() {
        let (l, th, y) = tr[k];
        let a = l.exp();
        if a < 0.4 {
            continue;
        }
        let da = a - tr[k - 1].0.exp(); // weight: the step in a
        let x = 1.0 - a;
        let w = w_of(md, l, th, y);
        s1 += da;
        sx += da * x;
        sxx += da * x * x;
        sw += da * w;
        sxw += da * x * w;
    }
    let det = s1 * sxx - sx * sx;
    let c1 = (s1 * sxw - sx * sw) / det;
    let c0 = (sw - c1 * sx) / s1;
    (w0, c0, c1, last.1)
}

/// (w_0, h^2 today) for given F, delta, v0, extrapolated from n and 2n steps (error of BDF2 proportional to 1/n^2)
fn today(f: f64, delta: f64, v0: f64, n: usize) -> (f64, f64) {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (wa, wb) = (w_of(&md, 0.0, a.1, a.2), w_of(&md, 0.0, b.1, b.2));
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    ((4.0 * wb - wa) / 3.0, (4.0 * hb - ha) / 3.0)
}
/// Newton's method in the two unknowns (ln delta, v0) for the two conditions w_0 = target and h = 1 today,
/// started from the result of the coarse search
fn polish(f: f64, target: f64, delta: f64, v0: f64, n: usize) -> (f64, f64) {
    let (mut ld, mut v) = (delta.ln(), v0);
    for _ in 0..12 {
        let g = |ld: f64, v: f64| {
            let (w, h2) = today(f, ld.exp(), v, n);
            (w - target, h2 - 1.0)
        };
        let (g0, g1) = g(ld, v);
        let (e1, e2) = (1e-5, 1e-6);
        let (a0, a1) = g(ld + e1, v);
        let (b0, b1) = g(ld, v + e2);
        let (j00, j10, j01, j11) = ((a0 - g0) / e1, (a1 - g1) / e1, (b0 - g0) / e2, (b1 - g1) / e2);
        let det = j00 * j11 - j01 * j10;
        let (d0, d1) = ((g0 * j11 - g1 * j01) / det, (j00 * g1 - j10 * g0) / det);
        ld -= d0;
        v -= d1;
        if d0.abs() < 1e-11 && d1.abs() < 1e-11 {
            break;
        }
    }
    (ld.exp(), v)
}

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/darkenergy/");
    let mut ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        if v != 0.0 && v.abs() < 1e-3 {
            println!("{:<96}{:>16.6e}", name, v);
        } else {
            println!("{:<96}{:>16.10}", name, v);
        }
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };

    // ---------------- Part I ----------------
    let (v_min0, u_star) = v_alpha(0.5 * PI, 0.0);
    show("I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)", u_star, &mut res);
    show("I.1 m_ds = 0: V(upsilon_star) - V(0)", v_min0, &mut res);
    let spread = [0.0, 0.3, 0.7, 1.1, 1.5]
        .iter()
        .map(|&al| {
            let (s, p) = parallel(u_star, al);
            (veff(s, p, 0.0) - v_min0).abs()
        })
        .fold(0.0, f64::max);
    show("I.1 m_ds = 0: largest change of V along the flat direction (five angles)", spread, &mut res);
    ok &= spread < 1e-12 && (u_star - 0.428345287865).abs() < 1e-7;
    // alignment: order parameters of the same total length with an angle beta between Sigma and Upsilon
    for beta_deg in [30.0_f64, 60.0, 90.0] {
        let beta = beta_deg.to_radians();
        let l = u_star / 2.0_f64.sqrt();
        let s = [l, 0.0, 0.0];
        let p = [l * beta.cos(), l * beta.sin(), 0.0];
        let dv = veff(s, p, 0.0) - v_min0;
        show(&format!("I.2 m_ds = 0: V(non-parallel, angle {beta_deg} degrees between Sigma and Upsilon) - V(parallel)"), dv, &mut res);
        ok &= dv > 0.0;
    }
    let f_a = u_star * i2(u_star).sqrt();
    show("I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha", f_a, &mut res);
    show("I.4 cutoff in Planck masses per unit of F: k_max/(F M_Pl) = 1/(sqrt(8 pi) f_A)", 1.0 / ((8.0 * PI).sqrt() * f_a), &mut res);
    show("I.4 I2 at M = upsilon_star", i2(u_star), &mut res);
    let mut curve = String::from("alpha\tV_exact(m=0.05)\tV_formula(m=0.05)\tV_exact(m=0.005)\tV_formula(m=0.005)\n");
    for m in [0.05, 0.005, 0.0005] {
        let (v_bottom, u_bottom) = v_alpha(0.5 * PI, m);
        let (v_top, u_top) = v_alpha(0.0, m);
        let barrier = v_top - v_bottom;
        let formula = 8.0 * i2(u_star) * m * m * u_star * u_star;
        show(&format!("I.3 m_ds = {m}: barrier V(alpha=0) - V(alpha=pi/2), exact"), barrier, &mut res);
        show(&format!("I.3 m_ds = {m}: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2"), formula, &mut res);
        show(&format!("I.3 m_ds = {m}: exact/formula - 1"), barrier / formula - 1.0, &mut res);
        show(&format!("I.3 m_ds = {m}: upsilon at the bottom (alpha = pi/2)"), u_bottom, &mut res);
        show(&format!("I.3 m_ds = {m}: V at the bottom, measured from zero order parameters (the energy of the first breaking)"), v_bottom, &mut res);
        show(&format!("I.3 m_ds = {m}: upsilon at the top (alpha = 0)"), u_top, &mut res);
        // the shape: largest deviation of [V(alpha) - V(pi/2)]/barrier from cos^2(alpha)
        let mut dev = 0.0_f64;
        for i in 0..=18 {
            let al = i as f64 * PI / 36.0;
            let (v, _) = v_alpha(al, m);
            dev = dev.max(((v - v_bottom) / barrier - al.cos().powi(2)).abs());
        }
        show(&format!("I.3 m_ds = {m}: largest deviation of the shape from cos^2(alpha)"), dev, &mut res);
        // the mass of the axial mode from the curvature at the bottom: m_A^2 = (d^2V/dtheta^2)/f_A^2 = (d^2V/dalpha^2)/(4 f_A^2);
        // second differences with the steps e and e/2, extrapolated (the error is then proportional to e^4)
        let d2 = |e: f64| (v_alpha(0.5 * PI + e, m).0 - 2.0 * v_bottom + v_alpha(0.5 * PI - e, m).0) / (e * e);
        let e = 0.04;
        let curv = (4.0 * d2(0.5 * e) - d2(e)) / 3.0;
        let m_a = (curv / (4.0 * f_a * f_a)).sqrt();
        show(&format!("I.4 m_ds = {m}: mass of the axial mode from the curvature, m_A / (2 m_ds)"), m_a / (2.0 * m), &mut res);
        // the exact one-loop result is m_A = 2 m_ds with the kinetic term at the actual bottom, f_A^2 -> upsilon_bottom^2 I2:
        show(&format!("I.4 m_ds = {m}: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))"),
            (curv / (4.0 * u_bottom * u_bottom * i2((u_bottom * u_bottom + m * m).sqrt()))).sqrt() / (2.0 * m), &mut res);
        if m < 0.01 {
            ok &= (barrier / formula - 1.0).abs() < 0.02 && (m_a / (2.0 * m) - 1.0).abs() < 0.02;
        }
    }
    for i in 0..=36 {
        let al = i as f64 * PI / 36.0;
        let (v1, _) = v_alpha(al, 0.05);
        let (b1, _) = v_alpha(0.5 * PI, 0.05);
        let (v2, _) = v_alpha(al, 0.005);
        let (b2, _) = v_alpha(0.5 * PI, 0.005);
        let f1 = 8.0 * i2(u_star) * 0.05_f64.powi(2) * u_star * u_star * al.cos().powi(2);
        let f2 = 8.0 * i2(u_star) * 0.005_f64.powi(2) * u_star * u_star * al.cos().powi(2);
        let _ = writeln!(curve, "{:.6}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}", al, v1 - b1, f1, v2 - b2, f2);
    }
    std::fs::write(format!("{dir}alpha_curve_rust.tsv"), curve).expect("write");

    // ---------------- Part II ----------------
    let n = 4000;
    // a check of the integrator: a field that sits at the top (delta = 0) is a cosmological constant
    {
        let v0 = solve_v0(0.34, 0.0, n).unwrap();
        show("II.0 check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)", v0, &mut res);
        ok &= (v0 - (1.0 - OMEGA_MAT)).abs() < 1e-9;
    }
    // convergence of the method for one case
    {
        let md = Model { f: 0.34, v0: 0.8 };
        let a = *evolve(&md, 0.2, n).last().unwrap();
        let b = *evolve(&md, 0.2, 2 * n).last().unwrap();
        let c = *evolve(&md, 0.2, 4 * n).last().unwrap();
        let ratio = (a.1 - b.1) / (b.1 - c.1);
        show("II.0 check: ratio of successive differences of theta(today) for N, 2N, 4N steps (4 for second order)", ratio, &mut res);
        ok &= (ratio - 4.0).abs() < 0.2;
    }
    let mut table = String::from("F\tw0_target\tdelta\tv0\tw0\tw0_fit\twa_fit\ttheta_today\tm_A/H0\n");
    let mut curves = String::new();
    // F = 0.1725 is the value for which the cutoff equals the Planck mass (k_max = 0.99993 M_Pl)
    for f in [0.05, 0.1, 0.1725, 0.34, 1.0] {
        show(&format!("II. F = {f}: cutoff k_max / M_Pl"), f / ((8.0 * PI).sqrt() * f_a), &mut res);
        for w0_target in [-0.95, -0.90, -0.82, -0.70] {
            // find delta such that w_0 = w0_target: w_0 grows with delta; bisection on log(delta)
            // (w_0, present angle) for the displacement delta, with the height v0 that closes the universe
            let w0_of = |delta: f64| -> Option<(f64, f64)> {
                let v0 = solve_v0(f, delta, n / 4)?;
                let md = Model { f, v0 };
                let ob = observables(&md, delta, n / 4);
                Some((ob.0, ob.3))
            };
            // Come from very small displacements (1e-30 leaves the field at the top until today, w_0 = -1) and
            // find the FIRST displacement for which w_0 exceeds the target.  The field is then on its way down
            // for the first time (the "thawing" branch).  Larger displacements give fields that have passed
            // the bottom of the potential and oscillate; they also reach the target value of w_0 at some
            // moment, but they are not the case studied here.  While the present angle is below 0.01 it is
            // proportional to delta (the potential is a parabola near its top), so one jump brings it to 0.02;
            // from there steps of 0.05 in ln(delta); then bisection.
            let (mut lo, mut hi) = (1e-30_f64.ln(), f64::NAN);
            let mut ld = lo;
            let mut found = false;
            while ld < 3.0_f64.ln() {
                match w0_of(ld.exp()) {
                    Some((w, _)) if w > w0_target => {
                        hi = ld;
                        found = true;
                        break;
                    }
                    Some((_, th)) => {
                        lo = ld;
                        ld += if th < 0.01 { (0.02 / th).ln() } else { 0.05 };
                    }
                    None => break,
                }
            }
            if !found {
                let _ = writeln!(table, "{}\t{}\tno solution", f, w0_target);
                println!("II. F = {f}, w_0 = {w0_target}: no displacement gives this value");
                continue;
            }
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                match w0_of(mid.exp()) {
                    Some((w, _)) if w > w0_target => hi = mid,
                    Some(_) => lo = mid,
                    None => hi = mid,
                }
            }
            // the coarse search above used n/4 steps; refine both unknowns with the extrapolated integration
            let delta = (0.5 * (lo + hi)).exp();
            let v0 = solve_v0(f, delta, n / 4).unwrap();
            // for a small F the field moves fast at the end (m_A/H_0 = 20 for F = 0.05): four times as many steps
            let nf = if f < 0.1 { 4 * n } else { n };
            let (delta, v0) = polish(f, w0_target, delta, v0, nf);
            let md = Model { f, v0 };
            let (_, c0, c1, th) = observables(&md, delta, 2 * nf);
            let (w0, h2) = today(f, delta, v0, nf);
            ok &= (h2 - 1.0).abs() < 1e-8;
            let ma = (1.5 * v0).sqrt() / f;
            println!(
                "II. F = {:<5} w_0 target {:<6}: delta = {:.6e}  v0 = {:.6}  w_0 = {:.6}  fit: w0 = {:.4}, wa = {:.4}  theta today = {:.5}  m_A/H0 = {:.4}",
                f, w0_target, delta, v0, w0, c0, c1, th, ma
            );
            let _ = writeln!(table, "{}\t{}\t{:.8e}\t{:.8}\t{:.8}\t{:.6}\t{:.6}\t{:.6}\t{:.6}", f, w0_target, delta, v0, w0, c0, c1, th, ma);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: delta\t{:.12e}", delta);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: v0\t{:.12e}", v0);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: w0_fit\t{:.12e}", c0);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: wa_fit\t{:.12e}", c1);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: m_A/H0\t{:.12e}", ma);
            // the field must still be on its first way down: between the top (0) and the bottom (pi)
            ok &= (w0 - w0_target).abs() < 1e-8 && th > 0.0 && th < PI;
            if (w0_target + 0.82).abs() < 1e-9 {
                // the curve w_de(z) for the figure
                let tr = evolve(&md, delta, 2 * nf);
                for k in (0..tr.len()).step_by(40) {
                    let (l, th, y) = tr[k];
                    let z = (-l).exp() - 1.0;
                    if z <= 3.0 {
                        let _ = writeln!(curves, "{}\t{:.6}\t{:.8}\t{:.8}", f, z, w_of(&md, l, th, y), th);
                    }
                }
            }
        }
    }
    std::fs::write(format!("{dir}quintessence_rust.tsv"), table).expect("write");
    std::fs::write(format!("{dir}wz_curves_rust.tsv"), format!("F\tz\tw_de\ttheta\n{curves}")).expect("write");

    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(res, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{dir}results_rust.tsv"), res).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
