//! gravity -- PROJECT gq, item [7](v): the superfluid of pairs of dark spinors as
//! a source of gravity, (A) in the spatially flat Friedmann-Lemaitre-Robertson-
//! Walker (FLRW) universe and (B) in a static, spherically symmetric ball in
//! hydrostatic equilibrium (the static example).
//!
//! THE MATTER (units: c = hbar = 1, momentum cutoff k_max = 1).
//! The dark spinor has two members (+), (-) of mass m_star and two spin states each
//! (4 fermion modes per momentum).  At zero temperature and chemical potential mu
//! (written mu_N in the documents) pairs condense with the gap Delta_0(mu):
//!   eps(k) = sqrt(k^2 + m_star^2),  xi-+ = eps -+ mu,  E-+ = sqrt(xi-+^2 + Delta^2),
//!   I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk,
//!   gap equation   1/G_pair = I[1/E- + 1/E+],
//!   pressure       P(mu) = 4 I[theta(k_F - k)(mu - eps)] - V_HS(Delta_0),
//!                  V_HS = Delta^2/G_pair - 2 I[(E- - |xi-|) + (E+ - xi+)],
//!   density        n(mu) = 2 I[(1 - xi-/E-) - (1 - xi+/E+)]  (= dP/dmu),
//!   energy density rho = mu n - P,  w = P/rho,  c_s^2 = n/(mu dn/dmu).
//! "Unpaired" means the same formulas with Delta = 0 (a free Fermi gas); it is
//! computed for comparison, to show what the pairing changes.
//! QUADRATURE.  For a small gap the integrands change within the narrow range
//! |k - k_F| ~ Delta/v_F around the Fermi momentum k_F (v_F = k_F/mu is the Fermi
//! velocity).  The integrals are therefore taken with Simpson's rule in the
//! variable tau defined by  k = k_F -+ width sinh(tau)  on the two sides of k_F,
//! with width = Delta/v_F: equal steps of tau are fine steps of k near k_F and
//! coarse steps far from it, and the integrand is smooth in tau however small
//! the gap is.  (With equal steps in k the density of a dilute, weakly paired gas
//! is wrong in the sixth digit; this was found by comparing this program with
//! the Python program, which used a different rule.)  In the same integrals
//! xi- = eps(k) - mu is a difference of two nearly equal numbers close to k_F;
//! it is computed without loss of digits from the identity
//!   eps(k) - mu = (k - k_F)(k + k_F)/(eps(k) + mu)      (because mu^2 = k_F^2 + m_star^2),
//! with k - k_F taken directly from the integration variable.
//! The equation of state is tabulated once on a uniform grid of the variable
//! u = sqrt(mu - m_star), in which P ~ u^5 and n ~ u^3 are smooth at zero density,
//! and interpolated by the cubic polynomial through the four nearest grid points.
//!
//! (A) THE FLRW UNIVERSE.  Einstein's equations give H^2 = (kappa/3) rho (H the
//! Hubble rate, kappa = 8 pi G_Newton), and the number of dark spinors in a
//! comoving volume is conserved: n a^3 = constant (a the scale factor).  So
//!   a(mu) = (n(mu_ref)/n(mu))^(1/3),     t(mu) = Int d(ln a)/H,
//! with a = 1 and t = 0 at the benchmark mu_ref = 0.6.  Time is given in the unit
//! 1/(sqrt(kappa) k_max^2).  No differential equation has to be solved: the time is
//! a quadrature (Simpson's rule on the grid of u).
//!
//! (B) THE STATIC BALL.  In the metric ds^2 = e^(2 Phi) dt^2 - dr^2/(1 - 2 G m(r)/r)
//! - r^2 dOmega^2, Einstein's equations with a perfect fluid are
//!   dm/dr = 4 pi r^2 rho,   dPhi/dr = G (m + 4 pi r^3 P)/(r (r - 2 G m)),
//! and at zero temperature mu e^Phi is constant in the ball, so that
//!   dmu/dr = - mu G (m + 4 pi r^3 P)/(r (r - 2 G m)).
//! Units: r in 1/(sqrt(G) k_max^2), m in 1/(G^(3/2) k_max^2); then G drops out.
//! mu falls from its central value mu_c to m_star at the surface, where n = 0.
//! NUMERICAL METHOD.  mu is used as the independent variable, through
//!   mu(s) = m_star + (mu_c - m_star) (1 - s^2)^2,   0 <= s <= 1,
//! and the unknowns are x = r^2 and y = m/r^3, which are smooth functions of s
//! from the centre (s = 0) to the surface (s = 1):
//!   dx/dmu = -2 (1 - 2 x y)/(mu (y + 4 pi P)),
//!   dy/dmu = -(4 pi rho - 3 y)(1 - 2 x y)/(mu x (y + 4 pi P)),
//!   at the centre x = 0, y = (4 pi/3) rho_c, dy/dmu = (4 pi/5) mu_c dn/dmu.
//! The equations are integrated with the second-order backward differentiation
//! formula (BDF2; the first step with the trapezoidal rule), each implicit step
//! solved by Newton's method.  BDF is the family of methods of the SUNDIALS
//! solvers; no Runge-Kutta method is used.  Every ball is computed with N, 2N and
//! 4N steps; the error of BDF2 is proportional to 1/N^2, so (4 v(2N) - v(N))/3 is
//! the extrapolated value, and the difference between the two extrapolations
//! (from N, 2N and from 2N, 4N) is printed as the estimate of the error.
//!
//! CHECKS MADE BY THE PROGRAM
//!  1. unpaired gas, dilute limit: M R^3 tends to the constant of the Lane-Emden
//!     solution of index 3/2 (the classical result for a cold, non-relativistic
//!     Fermi gas held together by its own gravity);
//!  2. unpaired gas: the maximum mass, compared with the value 0.384/(sqrt 2 m_star^2)
//!     that follows from the classical result of Oppenheimer and Volkoff for two
//!     spin states (0.384 in units 1/(G^(3/2) m^2)), rescaled to four states;
//!  3. the extrapolation errors are below 1e-6;
//!  4. FLRW: d(ln rho)/d(ln a) = -3 (1 + w) (conservation of energy), from the table.
//! BUILD AND RUN (from code/rust/gravity): cargo run --release
//! OUTPUT (folder reports/gravity): eos_table_rust.tsv, flrw_superfluid_rust.tsv,
//! tov_sequence_rust.tsv, tov_profile_rust.tsv, results_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865; // mass of the two members after the first breaking
const G_PAIR: f64 = 12.0; // pairing coupling (benchmark)
const NS: usize = 4000; // Simpson intervals on each side of the Fermi momentum (even)
const MU_MAX: f64 = 0.9; // largest chemical potential of the table (k_F = 0.79 < k_max)
const NT: usize = 600; // intervals of the table in u = sqrt(mu - m_star)
const MU_REF: f64 = 0.6; // benchmark: a = 1 and t = 0 here

// ----------------------------------------------------------------------------
// the microscopic formulas (the same as in the programs "superfluid" and "eos")
// ----------------------------------------------------------------------------
/// (1/(2 pi^2)) Int_0^1 k^2 f(k) dk, split at ksplit (the Fermi momentum), by Simpson's rule in the variable tau
/// with k = ksplit -+ width sinh(tau) on the two sides (see QUADRATURE above); width = infinity gives equal steps in k.
/// The integrand f receives k and dk = k - ksplit (the distance from the Fermi momentum, known without rounding).
fn int3w<F: Fn(f64, f64) -> f64>(f: F, ksplit: f64, width: f64) -> f64 {
    let ks = ksplit.clamp(0.0, 1.0);
    let seg = |len: f64, sign: f64| -> f64 {
        // Integral over k from ks to ks + sign*len
        if len <= 0.0 {
            return 0.0;
        }
        let g = |dk: f64| (ks + dk) * (ks + dk) * f(ks + dk, dk);
        if !width.is_finite() || len / width < 1e-3 {
            let h = len / NS as f64; // equal steps in k
            let mut s = g(0.0) + g(sign * len);
            for i in 1..NS {
                s += g(sign * i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
            }
            return s * h / 3.0;
        }
        let tmax = (len / width).asinh();
        let h = tmax / NS as f64;
        let gt = |tau: f64| g(sign * width * tau.sinh()) * width * tau.cosh();
        let mut s = gt(0.0) + g(sign * len) * width * tmax.cosh();
        for i in 1..NS {
            s += gt(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    (seg(ks, -1.0) + seg(1.0 - ks, 1.0)) / (2.0 * PI * PI)
}
/// xi- = eps(k) - mu without loss of digits near the Fermi momentum: (k - k_F)(k + k_F)/(eps(k) + mu)
fn xi_minus(k: f64, dk: f64, mu: f64) -> f64 {
    let k_f = kf(mu);
    if k_f > 0.0 { dk * (k + k_f) / (eps(k) + mu) } else { eps(k) - mu }
}
/// the width Delta/v_F of the region around the Fermi momentum in which the paired integrands vary
fn width(d: f64, mu: f64) -> f64 {
    let k = kf(mu);
    if d > 0.0 && k > 0.0 { d * mu / k } else { f64::INFINITY }
}
fn eps(k: f64) -> f64 {
    (k * k + M_STAR * M_STAR).sqrt()
}
fn kf(mu: f64) -> f64 {
    if mu > M_STAR { (mu * mu - M_STAR * M_STAR).sqrt() } else { 0.0 }
}
fn e(x: f64, d: f64) -> f64 {
    (x * x + d * d).sqrt()
}
fn gap_rhs(d: f64, mu: f64) -> f64 {
    int3w(|k, dk| 1.0 / e(xi_minus(k, dk, mu), d) + 1.0 / e(eps(k) + mu, d), kf(mu), width(d, mu))
}
/// the gap Delta_0(mu): the root of the gap equation, by bisection (0 if the quadrature finds none)
fn gap(mu: f64) -> f64 {
    // below 1e-14 the gap changes nothing in the fourteen digits that are kept
    let (mut lo, mut hi) = (1e-14, 2.0);
    if gap_rhs(lo, mu) < 1.0 / G_PAIR {
        return 0.0;
    }
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid, mu) > 1.0 / G_PAIR { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}
fn v_hs(d: f64, mu: f64) -> f64 {
    d * d / G_PAIR
        - 2.0
            * int3w(
                |k, dk| {
                    let xm = xi_minus(k, dk, mu);
                    (e(xm, d) - xm.abs()) + (e(eps(k) + mu, d) - (eps(k) + mu))
                },
                kf(mu),
                width(d, mu),
            )
}
fn p_free(mu: f64) -> f64 {
    4.0 * int3w(|k, dk| if dk < 0.0 { -xi_minus(k, dk, mu) } else { 0.0 }, kf(mu), f64::INFINITY)
}
/// (gap, pressure, density) at the chemical potential mu; paired = false sets the gap to zero
fn micro(mu: f64, paired: bool) -> (f64, f64, f64) {
    if mu <= M_STAR {
        return (0.0, 0.0, 0.0);
    }
    let d = if paired { gap(mu) } else { 0.0 };
    let p = p_free(mu) - if d > 0.0 { v_hs(d, mu) } else { 0.0 };
    let n = if d > 0.0 {
        2.0 * int3w(
            |k, dk| {
                let xm = xi_minus(k, dk, mu);
                (1.0 - xm / e(xm, d)) - (1.0 - (eps(k) + mu) / e(eps(k) + mu, d))
            },
            kf(mu),
            width(d, mu),
        )
    } else {
        2.0 * kf(mu).powi(3) / (3.0 * PI * PI) // 4 modes: 4 k_F^3/(6 pi^2)
    };
    (d, p, n)
}

// ----------------------------------------------------------------------------
// the table of the equation of state in u = sqrt(mu - m_star)
// ----------------------------------------------------------------------------
struct Table {
    du: f64,
    gap: Vec<f64>,
    p: Vec<f64>,
    n: Vec<f64>,
    dndu: Vec<f64>,
}
impl Table {
    fn new(paired: bool) -> Table {
        let umax = (MU_MAX - M_STAR).sqrt();
        let du = umax / NT as f64;
        let (mut gap, mut p, mut n) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=NT {
            let u = i as f64 * du;
            let (d, pp, nn) = micro(M_STAR + u * u, paired);
            gap.push(d);
            p.push(pp);
            n.push(nn);
        }
        // dn/du by five-point differences (fourth order); one-sided at the two ends
        let mut dndu = vec![0.0; NT + 1];
        for i in 0..=NT {
            let j = i.clamp(2, NT - 2); // centre of the five-point stencil
            let f = |k: usize| n[k];
            dndu[i] = match i as isize - j as isize {
                0 => (f(j - 2) - 8.0 * f(j - 1) + 8.0 * f(j + 1) - f(j + 2)) / (12.0 * du),
                -1 => (-3.0 * f(j - 2) - 10.0 * f(j - 1) + 18.0 * f(j) - 6.0 * f(j + 1) + f(j + 2)) / (12.0 * du),
                -2 => (-25.0 * f(j - 2) + 48.0 * f(j - 1) - 36.0 * f(j) + 16.0 * f(j + 1) - 3.0 * f(j + 2)) / (12.0 * du),
                1 => (-f(j - 2) + 6.0 * f(j - 1) - 18.0 * f(j) + 10.0 * f(j + 1) + 3.0 * f(j + 2)) / (12.0 * du),
                _ => (3.0 * f(j - 2) - 16.0 * f(j - 1) + 36.0 * f(j) - 48.0 * f(j + 1) + 25.0 * f(j + 2)) / (12.0 * du),
            };
        }
        Table { du, gap, p, n, dndu }
    }
    /// cubic interpolation through the four nearest grid points
    fn cubic(&self, v: &[f64], u: f64) -> f64 {
        let x = (u / self.du).clamp(0.0, NT as f64);
        let i = (x.floor() as usize).clamp(1, NT - 2);
        let t = x - i as f64; // position relative to grid point i; the four points are i-1, i, i+1, i+2
        let (a, b, c, d) = (v[i - 1], v[i], v[i + 1], v[i + 2]);
        -a * t * (t - 1.0) * (t - 2.0) / 6.0 + b * (t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0 - c * (t + 1.0) * t * (t - 2.0) / 2.0
            + d * (t + 1.0) * t * (t - 1.0) / 6.0
    }
    /// (P, n, dn/dmu, gap) at mu
    fn at(&self, mu: f64) -> (f64, f64, f64, f64) {
        let u = (mu - M_STAR).max(0.0).sqrt();
        let dndmu = if u > 1e-9 { self.cubic(&self.dndu, u) / (2.0 * u) } else { 0.0 };
        (self.cubic(&self.p, u), self.cubic(&self.n, u), dndmu, self.cubic(&self.gap, u))
    }
}

// ----------------------------------------------------------------------------
// (B) the static ball: BDF2 in the variable s
// ----------------------------------------------------------------------------
/// derivative of (x, y) = (r^2, m/r^3) with respect to s
fn rhs(tab: &Table, mu_c: f64, s: f64, x: f64, y: f64) -> (f64, f64) {
    let q = 1.0 - s * s;
    let mu = M_STAR + (mu_c - M_STAR) * q * q;
    let dmuds = -4.0 * (mu_c - M_STAR) * s * q;
    if dmuds == 0.0 {
        return (0.0, 0.0); // at the centre and at the surface the finite derivatives are multiplied by 0
    }
    let (p, n, dndmu, _) = tab.at(mu);
    let rho = mu * n - p;
    let den = mu * (y + 4.0 * PI * p);
    let dxdmu = -2.0 * (1.0 - 2.0 * x * y) / den;
    let dydmu = if x > 1e-14 { -(4.0 * PI * rho - 3.0 * y) * (1.0 - 2.0 * x * y) / (den * x) } else { 0.8 * PI * mu * dndmu };
    (dxdmu * dmuds, dydmu * dmuds)
}
/// one implicit step: solve z = base + beta_h * F(s_new, z) for z = (x, y) by Newton's method
fn implicit_step(tab: &Table, mu_c: f64, s_new: f64, base: (f64, f64), beta_h: f64, guess: (f64, f64)) -> (f64, f64) {
    let (mut x, mut y) = guess;
    for _ in 0..60 {
        let res = |x: f64, y: f64| {
            let (fx, fy) = rhs(tab, mu_c, s_new, x, y);
            (x - base.0 - beta_h * fx, y - base.1 - beta_h * fy)
        };
        let (r0, r1) = res(x, y);
        let (hx, hy) = (1e-7 * (x.abs() + 1e-6), 1e-7 * (y.abs() + 1e-6));
        let (ax, ay) = res(x + hx, y);
        let (bx, by) = res(x, y + hy);
        let (j00, j10, j01, j11) = ((ax - r0) / hx, (ay - r1) / hx, (bx - r0) / hy, (by - r1) / hy);
        let det = j00 * j11 - j01 * j10;
        let (dx, dy) = ((r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det);
        x -= dx;
        y -= dy;
        if dx.abs() <= 1e-15 * (x.abs() + 1e-12) && dy.abs() <= 1e-15 * (y.abs() + 1e-12) {
            break;
        }
    }
    (x, y)
}
/// integrate one ball with nsteps steps; returns (radius R, mass M) and, if wanted, the profile (s, r, m, mu)
fn ball(tab: &Table, mu_c: f64, nsteps: usize, profile: Option<&mut Vec<(f64, f64, f64, f64)>>) -> (f64, f64) {
    let h = 1.0 / nsteps as f64;
    let (pc, nc, dndmu_c, _) = tab.at(mu_c);
    let rho_c = mu_c * nc - pc;
    let mut prev = (0.0, 4.0 * PI * rho_c / 3.0); // centre
    let mut prof = profile;
    if let Some(v) = prof.as_deref_mut() {
        v.push((0.0, 0.0, 0.0, mu_c));
    }
    // first step: trapezoidal rule, F(0) = 0; first guess from the series at the centre
    let mu1 = M_STAR + (mu_c - M_STAR) * (1.0 - h * h).powi(2);
    let guess = (
        -2.0 / (mu_c * (prev.1 + 4.0 * PI * pc)) * (mu1 - mu_c),
        prev.1 + 0.8 * PI * mu_c * dndmu_c * (mu1 - mu_c),
    );
    let mut cur = implicit_step(tab, mu_c, h, prev, 0.5 * h, guess);
    let push = |i: usize, z: (f64, f64), prof: &mut Option<&mut Vec<(f64, f64, f64, f64)>>| {
        if let Some(v) = prof.as_deref_mut() {
            let s = i as f64 * h;
            let r = z.0.sqrt();
            v.push((s, r, z.1 * r * r * r, M_STAR + (mu_c - M_STAR) * (1.0 - s * s).powi(2)));
        }
    };
    push(1, cur, &mut prof);
    for i in 2..=nsteps {
        // BDF2: z_new = (4 z_cur - z_prev)/3 + (2h/3) F(s_new, z_new)
        let base = ((4.0 * cur.0 - prev.0) / 3.0, (4.0 * cur.1 - prev.1) / 3.0);
        let guess = (2.0 * cur.0 - prev.0, 2.0 * cur.1 - prev.1);
        let new = implicit_step(tab, mu_c, i as f64 * h, base, 2.0 * h / 3.0, guess);
        prev = cur;
        cur = new;
        push(i, cur, &mut prof);
    }
    let r = cur.0.sqrt();
    (r, cur.1 * r * r * r)
}
/// radius and mass with Richardson extrapolation; returns (R, M, error estimate of R, of M)
fn ball_extrapolated(tab: &Table, mu_c: f64, n0: usize) -> (f64, f64, f64, f64) {
    let (r1, m1) = ball(tab, mu_c, n0, None);
    let (r2, m2) = ball(tab, mu_c, 2 * n0, None);
    let (r4, m4) = ball(tab, mu_c, 4 * n0, None);
    let (ra, ma) = ((4.0 * r2 - r1) / 3.0, (4.0 * m2 - m1) / 3.0);
    let (rb, mb) = ((4.0 * r4 - r2) / 3.0, (4.0 * m4 - m2) / 3.0);
    (rb, mb, (rb - ra).abs(), (mb - ma).abs())
}
/// the central chemical potential with the largest mass, by golden-section search in [lo, hi]
fn max_mass(tab: &Table, mut lo: f64, mut hi: f64) -> (f64, f64, f64) {
    let gr = (5.0_f64.sqrt() - 1.0) / 2.0;
    let f = |mu: f64| ball_extrapolated(tab, mu, 500).1;
    let (mut c, mut d) = (hi - gr * (hi - lo), lo + gr * (hi - lo));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..40 {
        if fc > fd {
            hi = d;
            d = c;
            fd = fc;
            c = hi - gr * (hi - lo);
            fc = f(c);
        } else {
            lo = c;
            c = d;
            fc = fd;
            d = lo + gr * (hi - lo);
            fd = f(d);
        }
    }
    let mu = 0.5 * (lo + hi);
    let (r, m, _, _) = ball_extrapolated(tab, mu, 1000);
    (mu, r, m)
}

/// The Lane-Emden equation of index 3/2, theta'' + (2/xi) theta' + theta^(3/2) = 0, theta(0) = 1, theta'(0) = 0:
/// the structure of a ball of gas with P proportional to rho^(5/3) in Newtonian gravity.  Returns its first
/// zero xi_1 and the number xi_1^2 |theta'(xi_1)|.  Written as a system for theta and phi = -xi^2 theta':
/// theta' = -phi/xi^2, phi' = xi^2 theta^(3/2); started with the series theta = 1 - xi^2/6 + xi^4/80,
/// phi = xi^3/3 - xi^5/20; integrated with the trapezoidal rule (implicit, solved by iteration) with n and 2n
/// steps and extrapolated (error proportional to 1/n^2).
fn lane_emden_three_halves() -> (f64, f64) {
    let run = |n: usize| -> (f64, f64) {
        let x0: f64 = 0.01;
        let h = (4.0 - x0) / n as f64;
        let f = |x: f64, th: f64, ph: f64| (-ph / (x * x), x * x * th.max(0.0).powf(1.5));
        let (mut x, mut th, mut ph) = (x0, 1.0 - x0 * x0 / 6.0 + x0.powi(4) / 80.0, x0.powi(3) / 3.0 - x0.powi(5) / 20.0);
        loop {
            let (f0, g0) = f(x, th, ph);
            let (mut tn, mut pn) = (th + h * f0, ph + h * g0);
            for _ in 0..50 {
                let (f1, g1) = f(x + h, tn, pn);
                tn = th + 0.5 * h * (f0 + f1);
                pn = ph + 0.5 * h * (g0 + g1);
            }
            if tn <= 0.0 {
                // the zero lies in this step: theta is nearly linear here, theta' = -phi/xi^2
                let frac = th / (th - tn);
                return (x + frac * h, ph + frac * (pn - ph));
            }
            x += h;
            th = tn;
            ph = pn;
        }
    };
    let (a, b) = (run(20000), run(40000));
    ((4.0 * b.0 - a.0) / 3.0, (4.0 * b.1 - a.1) / 3.0)
}

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/gravity/");
    let mut ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        // small numbers (errors, differences) in exponent form, the others with ten decimals
        if v != 0.0 && v.abs() < 1e-3 {
            println!("{:<88}{:>16.4e}", name, v);
        } else {
            println!("{:<88}{:>16.10}", name, v);
        }
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };

    // ---- the two tables of the equation of state ----
    let paired = Table::new(true);
    let free = Table::new(false);
    let mut out = String::from("u\tmu_N\tDelta_0\tP_E\tn_N\tdn_N/dmu_N\trho_E\tP_E_unpaired\tn_N_unpaired\n");
    for i in (0..=NT).step_by(10) {
        let u = i as f64 * paired.du;
        let mu = M_STAR + u * u;
        let (p, n, dn, d) = paired.at(mu);
        let (pf, nf, _, _) = free.at(mu);
        let _ = writeln!(out, "{:.6}\t{:.8}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}", u, mu, d, p, n, dn, mu * n - p, pf, nf);
    }
    std::fs::write(format!("{dir}eos_table_rust.tsv"), out).expect("write");
    // the interpolation against a direct evaluation between two grid points
    {
        let mu = 0.6;
        let (d, p, n) = micro(mu, true);
        let (pt, nt, _, dt) = paired.at(mu);
        show("check: table against direct evaluation at mu = 0.6, |dP|/P", ((pt - p) / p).abs(), &mut res);
        show("check: table against direct evaluation at mu = 0.6, |dn|/n", ((nt - n) / n).abs(), &mut res);
        show("check: table against direct evaluation at mu = 0.6, |dDelta|/Delta", ((dt - d) / d).abs(), &mut res);
        ok &= ((pt - p) / p).abs() < 1e-8 && ((nt - n) / n).abs() < 1e-8;
    }

    // ---- (A) the FLRW universe ----
    let (_, n_ref, _, _) = paired.at(MU_REF);
    let du = paired.du;
    // The time between two values of mu: dt = d(ln a)/H with ln a = -(1/3) ln n and H = sqrt(rho/3) (unit
    // sqrt(kappa) k_max^2), so  t(mu_b) - t(mu_a) = Int_{u_b}^{u_a} (2u dn/dmu)/(3n) / sqrt(rho/3) du  for mu_b < mu_a,
    // by Simpson's rule with 2000 intervals in u on the interpolated table.
    let time_direct = |mu_a: f64, mu_b: f64| -> f64 {
        let (ua, ub) = ((mu_a - M_STAR).sqrt(), (mu_b - M_STAR).sqrt());
        let m = 2000;
        let h = (ua - ub) / m as f64;
        let g = |u: f64| {
            let mu = M_STAR + u * u;
            let (p, n, dndmu, _) = paired.at(mu);
            let rho = mu * n - p;
            (2.0 * u * dndmu / (3.0 * n)) / (rho / 3.0).sqrt()
        };
        let mut s = g(ub) + g(ua);
        for j in 1..m {
            s += g(ub + j as f64 * h) * if j % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    let mut out = String::from("mu_N\ta\tt\tDelta_0\trho_E\tP_E\tw_E\tcs2\tH\trho_E/(m_star n_N)\tdlnrho/dlna\t-3(1+w)\n");
    let mut worst_cons = 0.0_f64;
    let mut rows = 0;
    let mut i = NT;
    while i >= 20 {
        let u = i as f64 * du;
        let mu = M_STAR + u * u;
        let (p, n, dndmu, d) = paired.at(mu);
        let rho = mu * n - p;
        let a = (n_ref / n).powf(1.0 / 3.0);
        let w = p / rho;
        let cs2 = n / (mu * dndmu);
        // conservation of energy: d ln rho / d ln a = -3 (1 + w); here d rho = mu dn and d ln a = -dn/(3n)
        let dlnrho_dlna = -3.0 * mu * n / rho;
        worst_cons = worst_cons.max((dlnrho_dlna + 3.0 * (1.0 + w)).abs());
        if (NT - i) % 20 == 0 || (i <= 60 && i % 4 == 0) {
            // the time since the benchmark (a = 1): positive later (smaller mu), negative earlier
            let t = if mu < MU_REF { time_direct(MU_REF, mu) } else { -time_direct(mu, MU_REF) };
            let _ = writeln!(
                out,
                "{:.8}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8}\t{:.8}\t{:.8e}\t{:.8}\t{:.8}\t{:.8}",
                mu, a, t, d, rho, p, w, cs2, (rho / 3.0).sqrt(), rho / (M_STAR * n), dlnrho_dlna, -3.0 * (1.0 + w)
            );
            rows += 1;
        }
        i -= 1;
    }
    std::fs::write(format!("{dir}flrw_superfluid_rust.tsv"), out).expect("write");
    show("FLRW: rows written", rows as f64, &mut res);
    show("FLRW check: largest |dln(rho)/dln(a) + 3(1+w)|", worst_cons, &mut res);
    ok &= worst_cons < 1e-9;
    for mu in [0.9, 0.8, 0.7, 0.6, 0.5, 0.45, 0.435] {
        let (p, n, dndmu, _) = paired.at(mu);
        let rho = mu * n - p;
        show(&format!("FLRW: scale factor a at mu_N = {mu}"), (n_ref / n).powf(1.0 / 3.0), &mut res);
        show(&format!("FLRW: w_E at mu_N = {mu}"), p / rho, &mut res);
        show(&format!("FLRW: c_s^2 at mu_N = {mu}"), n / (mu * dndmu), &mut res);
        let t = if mu < MU_REF { time_direct(MU_REF, mu) } else if mu > MU_REF { -time_direct(mu, MU_REF) } else { 0.0 };
        show(&format!("FLRW: time t at mu_N = {mu} (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)"), t, &mut res);
        show(&format!("FLRW: Hubble rate H at mu_N = {mu} (unit sqrt(kappa) k_max^2)"), (rho / 3.0).sqrt(), &mut res);
        show(&format!("FLRW: gap Delta_0 at mu_N = {mu}"), paired.at(mu).3, &mut res);
    }
    show("FLRW: time from mu_N = 0.8 to 0.6 (unit 1/(sqrt(kappa) k_max^2))", time_direct(0.8, 0.6), &mut res);
    show("FLRW: time from mu_N = 0.6 to 0.5", time_direct(0.6, 0.5), &mut res);
    show("FLRW: time from mu_N = 0.5 to 0.45", time_direct(0.5, 0.45), &mut res);
    {
        // late times: for cold matter H = 2/(3t), so H t tends to 2/3 (t counted from the beginning of the expansion;
        // here the time between two late epochs is used: (t2 - t1) = (2/3)(1/H2 - 1/H1) for exact cold matter)
        let (mu1, mu2) = (0.4300, 0.4295);
        let h_of = |mu: f64| {
            let (p, n, _, _) = paired.at(mu);
            ((mu * n - p) / 3.0).sqrt()
        };
        let ratio = time_direct(mu1, mu2) / ((2.0 / 3.0) * (1.0 / h_of(mu2) - 1.0 / h_of(mu1)));
        show("FLRW: late times, (t2 - t1) / [(2/3)(1/H2 - 1/H1)] (1 for cold matter)", ratio, &mut res);
    }

    // ---- (B) the static ball ----
    // check 1: the dilute, unpaired limit against the Lane-Emden solution of index 3/2
    {
        let mu_c = M_STAR * 1.0005;
        let (r, m, er, em) = ball_extrapolated(&free, mu_c, 2000);
        // P = K rho^(5/3) with K = (1/5)(6 pi^2/g)^(2/3)/m^(8/3), g = 4;  M R^3 = 4 pi (5K/(8 pi))^3 xi1^3 (xi1^2 |theta'|)
        let k = 0.2 * (6.0 * PI * PI / 4.0_f64).powf(2.0 / 3.0) / M_STAR.powf(8.0 / 3.0);
        let (xi1, mfac) = lane_emden_three_halves();
        show("check 1: Lane-Emden index 3/2, first zero xi_1 (computed here)", xi1, &mut res);
        show("check 1: Lane-Emden index 3/2, xi_1^2 |theta'(xi_1)| (computed here)", mfac, &mut res);
        let le = 4.0 * PI * (5.0 * k / (8.0 * PI)).powi(3) * xi1.powi(3) * mfac;
        show("check 1: unpaired, mu_c = 1.0005 m_star: M R^3", m * r.powi(3), &mut res);
        show("check 1: Lane-Emden value of M R^3 (index 3/2, four modes)", le, &mut res);
        let d1 = (m * r.powi(3) / le - 1.0).abs();
        show("check 1: relative difference at mu_c = 1.0005 m_star", d1, &mut res);
        // the difference is a relativistic correction, proportional to mu_c/m_star - 1: half as dilute, half the difference
        let (r2, m2, _, _) = ball_extrapolated(&free, M_STAR * 1.00025, 2000);
        let d2 = (m2 * r2.powi(3) / le - 1.0).abs();
        show("check 1: relative difference at mu_c = 1.00025 m_star", d2, &mut res);
        show("check 1: ratio of the two differences (expected 2)", d1 / d2, &mut res);
        ok &= d1 < 5e-3 && (d1 / d2 - 2.0).abs() < 0.05 && er < 1e-6 * r && em < 1e-6 * m;
    }
    // the sequence of balls, paired and unpaired
    let mut out = String::from("mu_c\trho_c\tR\tM\t2M/R\texp(Phi_c)\tR_unpaired\tM_unpaired\terrR\terrM\n");
    let mut worst_err = 0.0_f64;
    let mut mu_c = 0.44;
    while mu_c < 0.9001 {
        let (r, m, er, em) = ball_extrapolated(&paired, mu_c, 500);
        let (rf, mf, _, _) = ball_extrapolated(&free, mu_c, 500);
        let (p, n, _, _) = paired.at(mu_c);
        worst_err = worst_err.max(er / r).max(em / m);
        let _ = writeln!(
            out,
            "{:.4}\t{:.8e}\t{:.8}\t{:.8}\t{:.8}\t{:.8}\t{:.8}\t{:.8}\t{:.2e}\t{:.2e}",
            mu_c, mu_c * n - p, r, m, 2.0 * m / r, M_STAR * (1.0 - 2.0 * m / r).sqrt() / mu_c, rf, mf, er, em
        );
        mu_c += 0.01;
    }
    std::fs::write(format!("{dir}tov_sequence_rust.tsv"), out).expect("write");
    show("check 3: largest relative extrapolation error in the sequence", worst_err, &mut res);
    ok &= worst_err < 1e-6;
    for mu_c in [0.5, 0.6, 0.7] {
        let (r, m, er, em) = ball_extrapolated(&paired, mu_c, 1000);
        show(&format!("ball, paired, mu_c = {mu_c}: radius R (unit 1/(sqrt(G) k_max^2))"), r, &mut res);
        show(&format!("ball, paired, mu_c = {mu_c}: mass M (unit 1/(G^(3/2) k_max^2))"), m, &mut res);
        show(&format!("ball, paired, mu_c = {mu_c}: error estimate of R"), er, &mut res);
        show(&format!("ball, paired, mu_c = {mu_c}: error estimate of M"), em, &mut res);
    }
    let (mu_p, r_p, m_p) = max_mass(&paired, 0.45, 0.9);
    let (mu_f, r_f, m_f) = max_mass(&free, 0.45, 0.9);
    show("maximum mass, paired: central mu_c", mu_p, &mut res);
    show("maximum mass, paired: M_max", m_p, &mut res);
    show("maximum mass, paired: radius", r_p, &mut res);
    show("maximum mass, paired: 2 M/R", 2.0 * m_p / r_p, &mut res);
    show("maximum mass, unpaired: central mu_c", mu_f, &mut res);
    show("maximum mass, unpaired: M_max", m_f, &mut res);
    show("maximum mass, unpaired: radius", r_f, &mut res);
    let ov = 0.384 / (2.0_f64.sqrt() * M_STAR * M_STAR);
    show("check 2: 0.384/(sqrt(2) m_star^2) (Oppenheimer-Volkoff value, four modes)", ov, &mut res);
    show("check 2: relative difference of the unpaired M_max from it", (m_f / ov - 1.0).abs(), &mut res);
    ok &= (m_f / ov - 1.0).abs() < 5e-3;
    show("effect of the pairing on the maximum mass: M_max(paired)/M_max(unpaired) - 1", m_p / m_f - 1.0, &mut res);
    // the profile of the benchmark ball
    let mut prof = Vec::new();
    let _ = ball(&paired, MU_REF, 2000, Some(&mut prof));
    let mut out = String::from("s\tr\tm\tmu_N\tDelta_0\tP_E\trho_E\n");
    for (j, (s, r, m, mu)) in prof.iter().enumerate() {
        if j % 20 == 0 {
            let (p, n, _, d) = paired.at(*mu);
            let _ = writeln!(out, "{:.5}\t{:.8e}\t{:.8e}\t{:.8}\t{:.8e}\t{:.8e}\t{:.8e}", s, r, m, mu, d, p, mu * n - p);
        }
    }
    std::fs::write(format!("{dir}tov_profile_rust.tsv"), out).expect("write");
    {
        // where inside the benchmark ball the gap has fallen to half its central value (linear interpolation in the profile)
        let r_ball = prof[prof.len() - 1].1;
        let gap_c = paired.at(MU_REF).3;
        let mut r_half = 0.0;
        for w in prof.windows(2) {
            let (g0, g1) = (paired.at(w[0].3).3 / gap_c, paired.at(w[1].3).3 / gap_c);
            if g0 >= 0.5 && g1 < 0.5 {
                r_half = w[0].1 + (w[1].1 - w[0].1) * (g0 - 0.5) / (g0 - g1);
            }
        }
        show("ball, paired, mu_c = 0.6: r/R at which the gap is half its central value", r_half / r_ball, &mut res);
        show("ball, paired, mu_c = 0.6: central gap", gap_c, &mut res);
        show("ball, paired, mu_c = 0.6: exp(Phi_c) = m_star sqrt(1 - 2M/R)/mu_c", M_STAR * (1.0 - 2.0 * prof[prof.len() - 1].2 / r_ball).sqrt() / MU_REF, &mut res);
    }

    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(res, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{dir}results_rust.tsv"), res).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
