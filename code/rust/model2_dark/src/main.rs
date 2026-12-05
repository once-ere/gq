//! model2_dark -- PROJECT gq, second model, version 2 of the potential of the dark spinor: the light axial mode,
//! and with it the questions of dark energy and dark matter (task item [6]).  This is the Rust part of the
//! computation; a separate Python program checks it by independent methods and converts to ordinary units.
//!
//! THE MODEL (every symbol used below is defined here).  The dark spinor Psi has eight anticommuting components:
//! two members (+) and (-), each a four-component Dirac field, psi_+ and psi_-.  Its compact gauge group is
//! U(1)_V x U(1)_A with the generators T_V = 1_4 (x) tau_3/2 (vector) and T_A = gammaCh (x) tau_3/2 (axial), where
//! gammaCh = diag(-1,-1,1,1) is the chirality matrix and tau_3 = diag(1,-1) acts on the member index; g_V and g_A
//! are the two gauge couplings.  The bilinears of one member are S_pm = psibar_pm psi_pm and
//! P_pm = psibar_pm i gammaCh psi_pm.  The potential (version 2) is
//!     V2 = -G_1 [ S_+^2 + P_+^2 + S_-^2 + P_-^2 ] - 2 G_x [ S_+ S_- - P_+ P_- ],      0 < G_x << G_1.
//! The term with G_1 is invariant under the axial rotation U(1)_5, psi_pm -> exp(i b gammaCh) psi_pm (both members
//! turned by the same angle b); the term with G_x is not.
//! UNITS: the momentum cutoff k_max = 1.  Every integral over momenta runs over |k| <= 1; masses, energies and
//! momenta are in units of k_max, energy densities in units of k_max^4.
//!
//! PART A.  THE VACUUM AND THE AXIAL MODE.
//! A.1 Mean field.  Constant order parameters give the member (+) and the member (-) masses of the same size m >= 0
//!     with the chiral phases phi_+ and phi_- (the mass term of one member is -m psibar exp(i phi gammaCh) psi).  The
//!     energy density, measured from zero order parameters, is
//!         E(m, Phi) = m^2 (G_1 - G_x cos Phi) / (2 (G_1^2 - G_x^2))  -  Sea(m),        Phi = phi_+ + phi_-,
//!         Sea(m) = 4 Int d^3k/(2 pi)^3 [ sqrt(k^2 + m^2) - k ] = (2/pi^2) Int_0^1 k^2 [ sqrt(k^2 + m^2) - k ] dk
//!                = (2/pi^2) { [ (2 + m^2) sqrt(1 + m^2) - m^4 asinh(1/m) ] / 8 - 1/4 }.
//!     The first term is (1/2) Y.K^-1.Y, where K is the 4 x 4 matrix of the potential in the bilinears
//!     X = (S_+, P_+, S_-, P_-), V2 = -(1/2) X.K.X, and Y = -m (cos phi_+, sin phi_+, cos phi_-, sin phi_-) are the
//!     mass fields of the Hubbard-Stratonovich transformation (exact algebra: check MD1 of the Wolfram program
//!     check_model2v2_dark.wls).  The second term is the Dirac sea of the two members (two spin states each, the
//!     energy -sqrt(k^2 + m^2) per filled state), measured from m = 0.  A rotation of the gauge group U(1)_A shifts
//!     phi_+ and phi_- by opposite angles and leaves Phi alone; a rotation of U(1)_5 by the angle b shifts both by
//!     2b, and Phi by 4b.
//!     At G_x = 0 the energy does not depend on Phi; its minimum m_star solves the gap equation
//!         1 = 4 G_1 I(m),        I(m) = (1/(4 pi^2)) [ sqrt(1 + m^2) - m^2 asinh(1/m) ],
//!     so G_1 = 1/(4 I(m_star)); the program takes m_star as the parameter of the model.
//! A.2 The potential of the axial mode.  At fixed m the energy depends on Phi exactly through
//!     -(G_x m^2 / (2 (G_1^2 - G_x^2))) cos Phi.  The minimum over m at fixed Phi solves
//!         4 I(m) = (G_1 - G_x cos Phi) / (G_1^2 - G_x^2),
//!     and relaxing m changes the dependence on Phi only at the second order in G_x:
//!         V(Phi) = E_min(Phi) - E_min(0) = V_0 (1 - cos Phi) + O(G_x^2),      V_0 = G_x m_star^2 / (2 G_1^2).
//!     (Derivation: with u = (G_1 - G_x cos Phi)/(G_1^2 - G_x^2), E_min depends on Phi only through u, and
//!     dE_min/du = m^2/2 at the minimum; to first order in G_x, u = (1 - (G_x/G_1) cos Phi)/G_1.)
//!     The second order follows from d^2E_min/du^2 = m dm/du and dm/du = 1/(4 I'(m)) = -1/(4 m J(m)) (because
//!     I'(m) = -m J(m), J defined in A.3), with eps = G_x/G_1:
//!         V(Phi) - V_0 (1 - cos Phi) = + eps^2 sin^2(Phi) / (8 G_1^2 J(m_star)) + O(eps^3),
//!     so the largest deviation, at Phi = pi/2, divided by the height 2 V_0 of the potential is
//!         eps I(m_star) / (2 f^2)   (f^2 = m_star^2 J(m_star), A.3),
//!     and the curvature at Phi = 0 is V''(0) = V_0 (1 + 2 eps I(m_star)/f^2) + O(eps^2).
//! A.3 The kinetic term.  A phase that changes in time, phi(t), is removed from the mass term by the substitution
//!     psi = exp(-i phi gammaCh/2) chi; the kinetic term psibar i gamma^mu d_mu psi then contains
//!     (1/2)(dphi/dt) chi^dagger gammaCh chi, that is, a chiral chemical potential mu_5 = (dphi/dt)/2.  The one-particle
//!     energies of one member at the chiral chemical potential mu_5 are +-sqrt(m^2 + (|k| + mu_5)^2) and
//!     +-sqrt(m^2 + (|k| - mu_5)^2), one pair for each helicity (exact algebra: check MD2), so the energy density of
//!     its Dirac sea is
//!         Omega(mu_5) = -(1/(2 pi^2)) Int_0^1 k^2 [ sqrt(m^2 + (k + mu_5)^2) + sqrt(m^2 + (k - mu_5)^2) ] dk,
//!     and the Lagrangian of the slowly turning phase is -Omega(mu_5) = const + (1/2) chi_5 mu_5^2 + ..., with
//!         chi_5 = -d^2 Omega/d mu_5^2 at mu_5 = 0 = (m^2/pi^2) [ asinh(1/m) - 1/sqrt(1 + m^2) ] = 2 f^2,
//!         f^2 = m^2 J(m),        J(m) = (1/(2 pi^2)) [ asinh(1/m) - 1/sqrt(1 + m^2) ]          (exact: check MD3).
//!     For one member this is (chi_5/8)(dphi/dt)^2 = (f^2/4)(dphi/dt)^2.  For the two members
//!         L = (f^2/4) [ (dphi_+/dt)^2 + (dphi_-/dt)^2 ] - V(Phi) = (f^2/8) [ (dPhi/dt)^2 + (dPhi'/dt)^2 ] - V(Phi),
//!     with Phi' = phi_+ - phi_-.  The direction Phi' is the one that U(1)_A shifts: the zeugon (the gauge boson of
//!     U(1)_A) absorbs it and acquires the mass M_A = g_A f.  The direction Phi is the axial mode, with
//!         L = (1/2) F_Phi^2 (dPhi/dt)^2 - V(Phi),     decay constant F_Phi = f/2,
//!         mass m_5:  m_5^2 = V''(0) / F_Phi^2 = 4 V_0 / f^2 = 2 G_x m_star^2 / (G_1^2 f^2).
//!     (By Lorentz invariance the same coefficient multiplies the square of the gradient; only the time derivative
//!     enters the homogeneous universe of Part B.)
//! CHECKS OF PART A (printed; "verified" or "FAILS")
//!   DK0  at G_x = 0 and for each m_star of the list: the derivative dE/dm(m_star, 0) (central differences with the
//!        steps 1e-4 m_star and 2e-4 m_star, Richardson's extrapolation), divided by m_star/G_1 (the size of each of
//!        its two terms), is below 1e-9: the gap equation is the condition for the minimum; the minimum found by a
//!        golden-section search lies at m_star within 1e-6 (relative); the vacuum energy E(m_star, 0) is negative.
//!   DK1  V(Phi) from the minimization over m at fixed Phi (13 angles in [0, pi]) against V_0 (1 - cos Phi), for
//!        G_x/G_1 = 1e-2, 1e-3, 1e-4: the deviation falls by the factor 10 (within 0.01) from 1e-2 to 1e-3, and at
//!        1e-4 the largest deviation divided by 2 V_0 equals the second-order term eps I(m_star)/(2 f^2) of A.2
//!        within 1 per cent.
//!   DK2  chi_5 from the second difference of Omega(mu_5), computed with the full one-particle energies by
//!        composite Gauss-Legendre quadrature (steps 2e-3 and 4e-3, Richardson's extrapolation), against
//!        2 m^2 J(m): relative deviation below 1e-7.
//!   DK3  m_5^2 from the curvature of the computed V(Phi) at Phi = 0, divided by F_Phi^2 = chi_5/8 (chi_5 of DK2),
//!        against 2 G_x m_star^2/(G_1^2 f^2): the relative deviation falls by the factor 10 (within 0.01) from
//!        G_x/G_1 = 1e-2 to 1e-3, and at 1e-4 it equals the second-order term 2 eps I(m_star)/f^2 of A.2 within
//!        1 per cent.
//!   THE FIRST RUN (5 December 2026, not committed) asked for less: DK0 that the golden-section minimum lie within
//!   1e-7 of m_star (it was 2.6e-7 away for m_star = 0.1: a minimum located by comparing values of the function
//!   cannot be found more precisely than about the square root of their relative rounding error, 1e-8 here), and
//!   DK1 and DK3 that the deviations at G_x/G_1 = 1e-4 be below 1e-3 (they were 1.2171e-3 and 4.8668e-3 for
//!   m_star = 0.1, both falling by the factor 10 per factor 10 in G_x/G_1).  Those limits had been set without the
//!   second-order terms; derived afterwards (A.2), the terms are 1.2168e-3 and 4.8673e-3 for m_star = 0.1, equal to
//!   the found deviations within 3e-4.  The checks now test the stationarity at m_star directly and the
//!   deviations against the derived second-order terms, which is stronger than the first form.
//!
//! PART B.  THE AXIAL MODE IN THE EXPANDING UNIVERSE (dark energy).
//!     The angle measured from the top of the potential is theta = Phi - pi, so that V = V_0 (1 + cos theta).  The
//!     energy density of the true vacuum (Phi = 0) is set to zero: the constant of the potential (the cosmological
//!     constant) is chosen to cancel the negative vacuum energy of the first breaking.  This is an assumption, not
//!     a result of the model.
//!     Variables: l = ln a (a the scale factor, a = 1 today); theta(l); Mbar the reduced Planck mass
//!     (Mbar^2 = 1/(8 pi G_Newton); the Planck mass is M_Pl = sqrt(8 pi) Mbar); F = F_Phi/Mbar; y = F dtheta/dl;
//!     h = H/H_0 (H the Hubble rate, H_0 its present value); energy densities in units of the present critical
//!     density rho_crit = 3 H_0^2 Mbar^2: matter Omega_mat exp(-3 l), the field's potential v = (v0/2)(1 + cos theta)
//!     with v0 = 2 V_0/rho_crit.  Radiation is left out (it is 3 per cent of the matter at the start, z = 99).
//!         h^2 = (Omega_mat exp(-3 l) + v)/(1 - y^2/6)                          (Friedmann's equation)
//!         dtheta/dl = y/F
//!         dy/dl = -(3 + dlnh/dl) y + (3 v0/(2 F)) sin(theta)/h^2             (the field equation)
//!         dlnh/dl = -(1/2)(3 Omega_mat exp(-3 l)/h^2 + y^2)
//!     (From the field equation d^2Phi/dt^2 + 3 H dPhi/dt + V'(Phi)/F_Phi^2 = 0 and 3 Mbar^2 H^2 = rho_mat +
//!     (1/2) F_Phi^2 (dPhi/dt)^2 + V, with d/dt = H d/dl.)  Equation of state of the field:
//!         w = (h^2 y^2/6 - v)/(h^2 y^2/6 + v);     mass of the mode in units of H_0:  m_5/H_0 = sqrt(3 v0/2)/F.
//!     Start at the redshift 99 with theta = delta (the displacement from the top) and the slowly rolling solution of
//!     the matter era, y = (v0/(3 F)) sin(delta)/h^2.  The height v0 is adjusted so that h = 1 today (the field is
//!     then the fraction 1 - Omega_mat of the present density); delta is adjusted so that w today has a chosen value.
//!     Only fields on their first way down are accepted (0 < theta < pi today).
//!     NUMERICAL METHOD: the second-order backward differentiation formula (BDF2; the first step by the trapezoidal
//!     rule), each step solved by Newton's method, with N and 2N steps and Richardson's extrapolation (the error of
//!     BDF2 is proportional to 1/N^2).  No Runge-Kutta method is used.  w(a) is fitted by w_0 + w_a (1 - a), least
//!     squares on 0.4 <= a <= 1 with equal weight per interval of a: the integrals Int w da and Int (1 - a) w da by the
//!     trapezoidal rule in a over the points of the trajectory (the end point a = 0.4 by linear interpolation), the
//!     integrals Int da = 0.6, Int (1-a) da = 0.18, Int (1-a)^2 da = 0.072 exactly; the fit is extrapolated from the
//!     trajectories of N and 2N steps.  CORRECTION (5 December 2026, before any document used the numbers): the first
//!     version weighted each point with the step in a to the previous point and fitted one trajectory without
//!     extrapolation, a rule of the first order whose error reached a few 1e-4 in the fitted w_a; it was found when the
//!     independent Python program extrapolated its own fits and disagreed with this program by 3.7e-4.
//!     Translation to the model: the cutoff is k_max = F Mbar/(f/2), so k_max/M_Pl = F/((f/2) sqrt(8 pi)); the
//!     coupling is G_x = 2 G_1^2 V_0/m_star^2 with V_0/k_max^4 = (3 v0/2)(H_0/Mbar)^2 ((f/2)/F)^4.  This program
//!     prints the dimensionless G_x/(H_0/Mbar)^2; the Python program multiplies by (H_0/Mbar)^2.
//! CHECKS OF PART B
//!   DK4  a field at rest at the top (delta = 0) is a cosmological constant: v0 = 1 - Omega_mat to 1e-9.
//!   DK5  convergence: the differences of theta today for N, 2N, 4N steps have the ratio 4 (within 0.2).
//!   DK6  every accepted solution has h = 1 today (1e-8), w today equal to its target (1e-8), 0 < theta < pi today.
//!
//! BUILD AND RUN (from code/rust/model2_dark):   cargo build --release && ./target/release/model2_dark
//! (about 30 seconds).  OUTPUT (folder reports/model2v2): dark_rust.tsv (every printed quantity and the checks),
//! dark_mstar_rust.tsv (Part A for each m_star), dark_vphi_rust.tsv (V(Phi), computed and formula),
//! dark_quintessence_rust.tsv (the table of Part B), dark_wz_rust.tsv (w(z) for the figure).
//! PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence model) for Patrick Lee Nash,
//! Ph.D., 5 December 2026; standard library only.

use std::f64::consts::PI;
use std::fmt::Write as _;

const OMEGA_MAT: f64 = 0.315; // present matter fraction (Planck 2018, the value used throughout the project)
const Z_START: f64 = 99.0;
const MSTARS: [f64; 4] = [0.1, 0.2, 0.3, 0.5];
const MSTAR_BENCH: f64 = 0.3; // the benchmark of the second model

// ----------------------------------------------------------------------------
// Part A
// ----------------------------------------------------------------------------
fn i_closed(m: f64) -> f64 {
    ((1.0 + m * m).sqrt() - m * m * (1.0 / m).asinh()) / (4.0 * PI * PI)
}
fn j_closed(m: f64) -> f64 {
    ((1.0 / m).asinh() - 1.0 / (1.0 + m * m).sqrt()) / (2.0 * PI * PI)
}
/// Sea(m) = (2/pi^2) Int_0^1 k^2 (sqrt(k^2+m^2) - k) dk in closed form
fn sea(m: f64) -> f64 {
    if m == 0.0 {
        return 0.0;
    }
    let m2 = m * m;
    (2.0 / (PI * PI)) * (((2.0 + m2) * (1.0 + m2).sqrt() - m2 * m2 * (1.0 / m).asinh()) / 8.0 - 0.25)
}
/// E(m, Phi) of A.1
fn energy(m: f64, phi: f64, g1: f64, gx: f64) -> f64 {
    m * m * (g1 - gx * phi.cos()) / (2.0 * (g1 * g1 - gx * gx)) - sea(m)
}
/// the mass at the minimum over m at fixed Phi: 4 I(m) = u (I decreases with m); bisection to the last bit
fn mass_at(phi: f64, g1: f64, gx: f64) -> f64 {
    let u = (g1 - gx * phi.cos()) / (g1 * g1 - gx * gx);
    let (mut lo, mut hi) = (1e-9_f64, 1.0_f64);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if 4.0 * i_closed(mid) > u {
            lo = mid;
        } else {
            hi = mid;
        }
        if hi - lo <= 1e-16 * hi {
            break;
        }
    }
    0.5 * (lo + hi)
}
fn emin_at(phi: f64, g1: f64, gx: f64) -> f64 {
    energy(mass_at(phi, g1, gx), phi, g1, gx)
}
fn golden_min<F: Fn(f64) -> f64>(f: F, mut a: f64, mut b: f64) -> f64 {
    let r = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..200 {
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
/// Gauss-Legendre nodes and weights on [-1, 1] (Newton's method on the Legendre polynomial)
fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut x = vec![0.0; n];
    let mut w = vec![0.0; n];
    for i in 0..n {
        let mut z = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, z);
            for k in 2..=n {
                let p2 = ((2 * k - 1) as f64 * z * p1 - (k - 1) as f64 * p0) / k as f64;
                p0 = p1;
                p1 = p2;
            }
            let dp = n as f64 * (z * p1 - p0) / (z * z - 1.0);
            let dz = p1 / dp;
            z -= dz;
            if dz.abs() < 1e-16 {
                let (mut q0, mut q1) = (1.0, z);
                for k in 2..=n {
                    let q2 = ((2 * k - 1) as f64 * z * q1 - (k - 1) as f64 * q0) / k as f64;
                    q0 = q1;
                    q1 = q2;
                }
                let dq = n as f64 * (z * q1 - q0) / (z * z - 1.0);
                x[i] = z;
                w[i] = 2.0 / ((1.0 - z * z) * dq * dq);
                break;
            }
        }
    }
    (x, w)
}
/// Omega(mu_5) of one member, A.3, by composite Gauss-Legendre quadrature (200 panels of 20 points on [0, 1])
fn omega5(m: f64, mu: f64, gx: &[f64], gw: &[f64]) -> f64 {
    let panels = 200;
    let h = 1.0 / panels as f64;
    let mut s = 0.0;
    for p in 0..panels {
        let a = p as f64 * h;
        for (x, w) in gx.iter().zip(gw.iter()) {
            let k = a + 0.5 * h * (x + 1.0);
            let ep = (m * m + (k + mu) * (k + mu)).sqrt();
            let em = (m * m + (k - mu) * (k - mu)).sqrt();
            s += 0.5 * h * w * k * k * (ep + em);
        }
    }
    -s / (2.0 * PI * PI)
}
fn chi5_numeric(m: f64, gx: &[f64], gw: &[f64]) -> f64 {
    let o0 = omega5(m, 0.0, gx, gw);
    let d = |h: f64| 2.0 * (o0 - omega5(m, h, gx, gw)) / (h * h);
    let h = 2e-3;
    (4.0 * d(h) - d(2.0 * h)) / 3.0
}

// ----------------------------------------------------------------------------
// Part B
// ----------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct Model {
    f: f64,  // F = F_Phi / Mbar
    v0: f64, // height parameter: V_0 = (v0/2) rho_crit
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
/// one implicit step: solve (x, y) = base + beta_h * rhs(l_new, x, y) by Newton's method (numerical Jacobian)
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
/// integrate from the redshift Z_START to today with n steps; returns the list of (l, theta, y)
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
        // BDF2: x_{i} = (4 x_{i-1} - x_{i-2})/3 + (2h/3) f(x_i)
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
/// h^2 today minus 1 (extrapolated from n and 2n steps)
fn closure(f: f64, delta: f64, v0: f64, n: usize) -> f64 {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    (4.0 * hb - ha) / 3.0 - 1.0
}
/// the height v0 for which h = 1 today (bisection); None if no sign change is found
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
        if closure(f, delta, mid, n) > 0.0 {
            hi = mid
        } else {
            lo = mid
        }
    }
    Some(0.5 * (lo + hi))
}
/// the least-squares fit w(a) = c0 + c1 (1 - a) on 0.4 <= a <= 1 (equal weight per interval of a) for one trajectory:
/// trapezoidal rule in a, the end point a = 0.4 by linear interpolation, the moments of (1 - a) exact
fn fit_w(md: &Model, tr: &[(f64, f64, f64)]) -> (f64, f64) {
    let pts: Vec<(f64, f64)> = tr.iter().map(|&(l, th, y)| (l.exp(), w_of(md, l, th, y))).collect();
    let (mut sw, mut sxw) = (0.0, 0.0);
    for k in 1..pts.len() {
        let (a0, w0) = pts[k - 1];
        let (a1, w1) = pts[k];
        if a1 <= 0.4 {
            continue;
        }
        let (aa, wa) = if a0 < 0.4 { (0.4, w0 + (0.4 - a0) / (a1 - a0) * (w1 - w0)) } else { (a0, w0) };
        let da = a1 - aa;
        sw += 0.5 * da * (wa + w1);
        sxw += 0.5 * da * ((1.0 - aa) * wa + (1.0 - a1) * w1);
    }
    let (s1, sx, sxx) = (0.6, 0.18, 0.072);
    let det = s1 * sxx - sx * sx;
    let c1 = (s1 * sxw - sx * sw) / det;
    let c0 = (sw - c1 * sx) / s1;
    (c0, c1)
}
/// present w, the fit (w0_fit, wa_fit) extrapolated from n and 2n steps, and the present angle (2n steps)
fn observables(md: &Model, delta: f64, n: usize) -> (f64, f64, f64, f64) {
    let ta = evolve(md, delta, n);
    let tb = evolve(md, delta, 2 * n);
    let last = *tb.last().unwrap();
    let w0 = w_of(md, 0.0, last.1, last.2);
    let (a0, a1) = fit_w(md, &ta);
    let (b0, b1) = fit_w(md, &tb);
    (w0, (4.0 * b0 - a0) / 3.0, (4.0 * b1 - a1) / 3.0, last.1)
}
/// (w today, h^2 today) extrapolated from n and 2n steps
fn today(f: f64, delta: f64, v0: f64, n: usize) -> (f64, f64) {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (wa, wb) = (w_of(&md, 0.0, a.1, a.2), w_of(&md, 0.0, b.1, b.2));
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    ((4.0 * wb - wa) / 3.0, (4.0 * hb - ha) / 3.0)
}
/// Newton's method in (ln delta, v0) for the two conditions w today = target and h = 1 today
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
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/model2v2/");
    let mut all_ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        println!("{:<112}{:>18.10e}", name, v);
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };
    let verdict = |id: &str, ok: bool, what: String, res: &mut String, all: &mut bool| {
        let v = if ok { "verified" } else { "FAILS" };
        println!("check {} {} -- {}", id, v, what);
        let _ = writeln!(res, "check {}\t{} -- {}", id, v, what);
        *all &= ok;
    };
    let (gx, gw) = gauss_legendre(20);

    // ---------------- Part A ----------------
    let mut mtab = String::from("m_star\tG_1\tf\tF_Phi=f/2\tchi5_numeric\tchi5_formula=2f^2\tE_vac(m_star)\tM_A/g_A=f\t2m_star/f\tk_max/M_Pl per unit F\tm5^2/G_x formula=2m^2/(G1^2 f^2)\n");
    let mut dk0 = true;
    let mut dk2: f64 = 0.0;
    let mut dk1_small: f64 = 0.0;
    let mut dk1_ratio_ok = true;
    let mut dk3_small: f64 = 0.0;
    let mut dk3_ratio_ok = true;
    let mut vcurve = String::from("m_star\tG_x/G_1\tPhi\tV_computed\tV_formula=V_0(1-cos Phi)\n");
    for &ms in MSTARS.iter() {
        let g1 = 1.0 / (4.0 * i_closed(ms));
        let f2 = ms * ms * j_closed(ms);
        let f = f2.sqrt();
        // DK0
        let mnum = golden_min(|m| energy(m, 0.0, g1, 0.0), 1e-4, 0.99);
        let evac = energy(ms, 0.0, g1, 0.0);
        let de = |h: f64| (energy(ms + h, 0.0, g1, 0.0) - energy(ms - h, 0.0, g1, 0.0)) / (2.0 * h);
        let dedm = (4.0 * de(1e-4 * ms) - de(2e-4 * ms)) / 3.0;
        let stat = dedm.abs() / (ms / g1);
        dk0 &= stat < 1e-9 && (mnum - ms).abs() < 1e-6 * ms && evac < 0.0;
        show(&format!("A m_star = {ms}: |dE/dm(m_star, 0)| / (m_star/G_1) (zero at the minimum)"), stat, &mut res);
        show(&format!("A m_star = {ms}: G_1 = 1/(4 I(m_star))"), g1, &mut res);
        show(&format!("A m_star = {ms}: minimum of E(m, 0) found by golden-section search (expected m_star)"), mnum, &mut res);
        show(&format!("A m_star = {ms}: vacuum energy E(m_star, 0), measured from zero order parameters"), evac, &mut res);
        // DK2
        let chi = chi5_numeric(ms, &gx, &gw);
        let dev2 = (chi - 2.0 * f2).abs() / (2.0 * f2);
        dk2 = dk2.max(dev2);
        show(&format!("A m_star = {ms}: chi_5 from the second difference of Omega(mu_5)"), chi, &mut res);
        show(&format!("A m_star = {ms}: chi_5 formula 2 f^2 = 2 m^2 J(m)"), 2.0 * f2, &mut res);
        show(&format!("A m_star = {ms}: f = m_star sqrt(J(m_star)) (the zeugon mass is M_A = g_A f)"), f, &mut res);
        show(&format!("A m_star = {ms}: decay constant of the axial mode F_Phi = f/2"), 0.5 * f, &mut res);
        show(&format!("A m_star = {ms}: largest g_A with M_A < 2 m_star, 2 m_star/f"), 2.0 * ms / f, &mut res);
        show(&format!("A m_star = {ms}: k_max/M_Pl per unit of F = F_Phi/Mbar, 1/((f/2) sqrt(8 pi))"), 1.0 / (0.5 * f * (8.0 * PI).sqrt()), &mut res);
        // DK1 and DK3
        let fphi2 = chi / 8.0; // F_Phi^2 from the numerical chi_5
        let mut devs = Vec::new();
        let mut m5devs = Vec::new();
        for &eps in [1e-2, 1e-3, 1e-4].iter() {
            let gxx = eps * g1;
            let v0 = gxx * ms * ms / (2.0 * g1 * g1);
            let e0 = emin_at(0.0, g1, gxx);
            let mut dev: f64 = 0.0;
            for i in 0..=12 {
                let phi = i as f64 * PI / 12.0;
                let v = emin_at(phi, g1, gxx) - e0;
                let form = v0 * (1.0 - phi.cos());
                dev = dev.max((v - form).abs() / (2.0 * v0));
                let _ = writeln!(vcurve, "{}\t{}\t{:.6}\t{:.12e}\t{:.12e}", ms, eps, phi, v, form);
            }
            devs.push(dev);
            // curvature at Phi = 0: second differences with the steps 0.01 and 0.02, Richardson
            let d2 = |h: f64| 2.0 * (emin_at(h, g1, gxx) - e0) / (h * h);
            let curv = (4.0 * d2(0.01) - d2(0.02)) / 3.0;
            let m5sq = curv / fphi2;
            let m5form = 2.0 * gxx * ms * ms / (g1 * g1 * f2);
            let dev3 = (m5sq - m5form).abs() / m5form;
            m5devs.push(dev3);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: V_0 = G_x m_star^2/(2 G_1^2)"), v0, &mut res);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles"), dev, &mut res);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8"), m5sq, &mut res);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)"), m5form, &mut res);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: relative deviation of m_5^2"), dev3, &mut res);
        }
        // the second-order terms of A.2 at G_x/G_1 = 1e-4
        let pred1 = 1e-4 * i_closed(ms) / (2.0 * f2);
        let pred3 = 2e-4 * i_closed(ms) / f2;
        show(&format!("A m_star = {ms}: second-order term eps I(m_star)/(2 f^2) at eps = 1e-4"), pred1, &mut res);
        show(&format!("A m_star = {ms}: second-order term 2 eps I(m_star)/f^2 at eps = 1e-4"), pred3, &mut res);
        dk1_small = dk1_small.max((devs[2] / pred1 - 1.0).abs());
        let r1 = devs[1] / devs[0];
        dk1_ratio_ok &= (r1 - 0.1).abs() < 0.01;
        dk3_small = dk3_small.max((m5devs[2] / pred3 - 1.0).abs());
        let r3 = m5devs[1] / m5devs[0];
        dk3_ratio_ok &= (r3 - 0.1).abs() < 0.01;
        show(&format!("A m_star = {ms}: ratio of the deviations of V(Phi) for G_x/G_1 = 1e-3 and 1e-2 (0.1 for a first-order correction)"), r1, &mut res);
        show(&format!("A m_star = {ms}: ratio of the deviations of m_5^2 for G_x/G_1 = 1e-3 and 1e-2"), r3, &mut res);
        let _ = writeln!(
            mtab,
            "{}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}",
            ms, g1, f, 0.5 * f, chi, 2.0 * f2, evac, f, 2.0 * ms / f, 1.0 / (0.5 * f * (8.0 * PI).sqrt()), 2.0 * ms * ms / (g1 * g1 * f2)
        );
    }
    verdict("DK0", dk0, "for m_star = 0.1, 0.2, 0.3, 0.5: dE/dm(m_star, 0) = 0 (1e-9 of m_star/G_1); golden-section minimum at m_star (1e-6); E(m_star, 0) < 0".into(), &mut res, &mut all_ok);
    verdict("DK1", dk1_small < 1e-2 && dk1_ratio_ok, format!("V(Phi) = V_0 (1 - cos Phi) + second-order term: deviation 1e-3/1e-2 ratio 0.1 within 0.01 for all m_star: {}; at G_x/G_1 = 1e-4 the deviation equals eps I/(2 f^2) within {:.3e} (relative, largest over m_star)", dk1_ratio_ok, dk1_small), &mut res, &mut all_ok);
    verdict("DK2", dk2 < 1e-7, format!("chi_5 from the full one-particle energies against 2 m^2 J(m): largest relative deviation {:.3e}", dk2), &mut res, &mut all_ok);
    verdict("DK3", dk3_small < 1e-2 && dk3_ratio_ok, format!("m_5^2 from the curvature against 2 G_x m^2/(G_1^2 f^2): deviation ratio 1e-3/1e-2 equal to 0.1 within 0.01: {}; at G_x/G_1 = 1e-4 the deviation equals 2 eps I/f^2 within {:.3e} (relative, largest over m_star)", dk3_ratio_ok, dk3_small), &mut res, &mut all_ok);
    std::fs::write(format!("{dir}dark_mstar_rust.tsv"), mtab).expect("write");
    std::fs::write(format!("{dir}dark_vphi_rust.tsv"), vcurve).expect("write");

    // ---------------- Part B ----------------
    let ms = MSTAR_BENCH;
    let g1 = 1.0 / (4.0 * i_closed(ms));
    let f = (ms * ms * j_closed(ms)).sqrt();
    let fphi = 0.5 * f;
    let f_planck = fphi * (8.0 * PI).sqrt(); // the F for which k_max = M_Pl
    show("B benchmark m_star = 0.3: F at which the cutoff equals the Planck mass, (f/2) sqrt(8 pi)", f_planck, &mut res);
    let n = 4000;
    {
        let v0 = solve_v0(0.34, 0.0, n).unwrap();
        show("B check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)", v0, &mut res);
        verdict("DK4", (v0 - (1.0 - OMEGA_MAT)).abs() < 1e-9, format!("a field at rest at the top is a cosmological constant: v0 = {:.12} (expected 0.685)", v0), &mut res, &mut all_ok);
    }
    {
        let md = Model { f: 0.34, v0: 0.8 };
        let a = *evolve(&md, 0.2, n).last().unwrap();
        let b = *evolve(&md, 0.2, 2 * n).last().unwrap();
        let c = *evolve(&md, 0.2, 4 * n).last().unwrap();
        let ratio = (a.1 - b.1) / (b.1 - c.1);
        show("B check: ratio of successive differences of theta today for N, 2N, 4N steps (4 for a second-order method)", ratio, &mut res);
        verdict("DK5", (ratio - 4.0).abs() < 0.2, format!("BDF2 converges at second order: ratio {:.4}", ratio), &mut res, &mut all_ok);
    }
    let mut dk6 = true;
    let mut table = String::from("F\tk_max/M_Pl(m_star=0.3)\tw_today_target\tdelta\tv0\tw_today\tw0_fit\twa_fit\ttheta_today\tm_5/H0\tG_x/(H0/Mbar)^2(m_star=0.3)\n");
    let mut curves = String::from("F\tz\tw\ttheta\n");
    for fval in [0.05, 0.1, f_planck, 0.34, 1.0] {
        let kmax_mpl = fval / f_planck;
        show(&format!("B F = {fval:.6}: cutoff k_max/M_Pl for m_star = 0.3"), kmax_mpl, &mut res);
        for target in [-0.95, -0.90, -0.82, -0.70] {
            let w_of_delta = |delta: f64| -> Option<(f64, f64)> {
                let v0 = solve_v0(fval, delta, n / 4)?;
                let md = Model { f: fval, v0 };
                let ob = observables(&md, delta, n / 4);
                Some((ob.0, ob.3))
            };
            // Come from very small displacements (1e-30 leaves the field at the top until today) and find the FIRST
            // displacement for which w today exceeds the target: the field is then on its first way down.  While the
            // present angle is below 0.01 it is proportional to delta, so one jump brings it to 0.02; from there steps
            // of 0.05 in ln(delta); then bisection.
            let (mut lo, mut hi) = (1e-30_f64.ln(), f64::NAN);
            let mut ld = lo;
            let mut found = false;
            while ld < 3.0_f64.ln() {
                match w_of_delta(ld.exp()) {
                    Some((w, _)) if w > target => {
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
                let _ = writeln!(table, "{}\t{}\t{}\tno solution", fval, kmax_mpl, target);
                println!("B F = {fval}, w today = {target}: no displacement gives this value");
                continue;
            }
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                match w_of_delta(mid.exp()) {
                    Some((w, _)) if w > target => hi = mid,
                    Some(_) => lo = mid,
                    None => hi = mid,
                }
            }
            let delta = (0.5 * (lo + hi)).exp();
            let v0 = solve_v0(fval, delta, n / 4).unwrap();
            // for a small F the field moves fast at the end: four times as many steps
            let nf = if fval < 0.1 { 4 * n } else { n };
            let (delta, v0) = polish(fval, target, delta, v0, nf);
            let md = Model { f: fval, v0 };
            let (_, c0, c1, th) = observables(&md, delta, nf);
            let (w0, h2) = today(fval, delta, v0, nf);
            let ok = (h2 - 1.0).abs() < 1e-8 && (w0 - target).abs() < 1e-8 && th > 0.0 && th < PI;
            dk6 &= ok;
            let m5 = (1.5 * v0).sqrt() / fval;
            let gx_coef = 2.0 * g1 * g1 * 1.5 * v0 * (fphi / fval).powi(4) / (ms * ms);
            println!(
                "B F = {:<9.6} w today {:<6}: delta = {:.6e}  v0 = {:.6}  w = {:.8}  fit: w0 = {:.4}, wa = {:.4}  theta today = {:.5}  m_5/H0 = {:.4}  G_x/(H0/Mbar)^2 = {:.4e}",
                fval, target, delta, v0, w0, c0, c1, th, m5, gx_coef
            );
            let _ = writeln!(table, "{:.6}\t{:.6}\t{}\t{:.8e}\t{:.8}\t{:.8}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6e}", fval, kmax_mpl, target, delta, v0, w0, c0, c1, th, m5, gx_coef);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: delta\t{:.12e}", delta);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: v0\t{:.12e}", v0);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: w0_fit\t{:.12e}", c0);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: wa_fit\t{:.12e}", c1);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: theta today\t{:.12e}", th);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: m_5/H0\t{:.12e}", m5);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: G_x/(H0/Mbar)^2 for m_star = 0.3\t{:.12e}", gx_coef);
            if (target + 0.82).abs() < 1e-9 {
                let tr = evolve(&md, delta, 2 * nf);
                for k in (0..tr.len()).step_by(40) {
                    let (l, th, y) = tr[k];
                    let z = (-l).exp() - 1.0;
                    if z <= 3.0 {
                        let _ = writeln!(curves, "{:.6}\t{:.6}\t{:.8}\t{:.8}", fval, z, w_of(&md, l, th, y), th);
                    }
                }
            }
        }
    }
    verdict("DK6", dk6, "every solution: h = 1 today (1e-8), w today = target (1e-8), 0 < theta < pi today".into(), &mut res, &mut all_ok);
    std::fs::write(format!("{dir}dark_quintessence_rust.tsv"), table).expect("write");
    std::fs::write(format!("{dir}dark_wz_rust.tsv"), curves).expect("write");
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECKS FAIL" });
    let _ = writeln!(res, "all checks verified (1 = yes)\t{}", if all_ok { 1 } else { 0 });
    std::fs::write(format!("{dir}dark_rust.tsv"), res).expect("write");
    if !all_ok {
        std::process::exit(1);
    }
}
