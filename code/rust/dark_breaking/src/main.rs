//! dark_breaking -- PROJECT gq, items [1]-[3]: the first spontaneous symmetry
//! breaking of the dark spinor, SU(2)_I -> U(1)_cust, in the mean-field
//! (Hubbard-Stratonovich) treatment of the potential V_ds.
//!
//! THE MODEL (symbols of the MASTER provenance of gq).
//! The dark spinor Psi_ds is a Dirac field that is a doublet of dark isospin.
//! Its potential is
//!     V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gammaCh tau_iota Psi)^2 ,
//! a quadratic (mass) term and a quartic term in the pseudoscalar, isovector
//! channel (gammaCh: the chirality matrix; tau_iota: Pauli matrices on dark
//! isospin; G_P > 0 has the dimension 1/mass^2).  Writing the quartic term with
//! an auxiliary isovector field Upsilon^iota (the order parameter) and
//! integrating out the dark spinor in a constant Upsilon^iota = (0,0,upsilon)
//! gives the effective potential (Euclidean momenta, cutoff k_max)
//!     V(upsilon) = upsilon^2/(2 G_P)
//!                  - 4 Int d^4k/(2 pi)^4 ln[1 + upsilon^2/(k^2 + m_ds^2)] ,
//! where 4 = (2 isospin members) x (4 Dirac components)/2.  With
//! Int d^4k/(2 pi)^4 = (1/(8 pi^2)) Int k^3 dk, its stationary points obey
//! upsilon = 0 or the GAP EQUATION
//!     1/G_P = (1/(2 pi^2)) [ k_max^2 - M^2 ln(1 + k_max^2/M^2) ],  M^2 = m_ds^2 + upsilon^2.
//! A solution upsilon_star > 0 exists exactly when G_P > G_crit,
//!     G_crit = 2 pi^2 / [ k_max^2 - m_ds^2 ln(1 + k_max^2/m_ds^2) ]   (= 2 pi^2/k_max^2 for m_ds = 0).
//! Then both members of the doublet have the mass m_star = sqrt(m_ds^2 + upsilon_star^2),
//! and the gauge bosons Y^1, Y^2 of the two broken generators get the mass
//!     m_Y = g_I (upsilon_star/m_star) f(m_star),
//!     f(M)^2 = (M^2/(4 pi^2)) [ ln(1 + k_max^2/M^2) - k_max^2/(k_max^2 + M^2) ],
//! (the decay constant of the Nambu-Jona-Lasinio model for one colour, taken
//! from the literature and not re-derived by this program; the factor
//! upsilon/m_star is the sine of the axial angle of check B3b), while the
//! zeugon Z = Y^3 stays massless.
//!
//! UNITS: k_max = 1 (all masses in units of k_max, G_P in units of 1/k_max^2).
//! METHOD: the integral over k is done by composite Simpson quadrature (20000
//! intervals) AND by its closed form; the two must agree.  The gap equation is
//! solved by bisection.  The minimum of V is located independently by a scan.
//! BUILD AND RUN (from code/rust/dark_breaking):  cargo run --release
//! OUTPUT: reports/dark/first_breaking_rust.tsv (quantity, value) and
//!         reports/dark/potential_rust.tsv (upsilon, V for G_P below and above G_crit).

use std::f64::consts::PI;
use std::fmt::Write as _;

const K_MAX: f64 = 1.0;

/// the one-loop integral  I(u) = Int_0^kmax k^3 ln[1 + u^2/(k^2+m^2)] dk  by Simpson's rule
fn loop_integral_simpson(u: f64, m: f64) -> f64 {
    let n = 20000;
    let h = K_MAX / n as f64;
    let f = |k: f64| k * k * k * (1.0 + u * u / (k * k + m * m)).ln();
    let mut s = f(0.0) + f(K_MAX);
    for i in 1..n {
        s += f(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0
}
/// closed form of Int_0^K k^3 ln(k^2 + a) dk = (1/4)[(K^4 - a^2) ln(K^2 + a) + a^2 ln a - K^4/2 + a K^2]
fn j_closed(a: f64) -> f64 {
    let k2 = K_MAX * K_MAX;
    let la = if a > 0.0 { a * a * a.ln() } else { 0.0 };
    0.25 * ((k2 * k2 - a * a) * (k2 + a).ln() + la - k2 * k2 / 2.0 + a * k2)
}
fn loop_integral_closed(u: f64, m: f64) -> f64 {
    j_closed(m * m + u * u) - j_closed(m * m)
}
/// effective potential V(upsilon)
fn v_eff(u: f64, m: f64, g_p: f64) -> f64 {
    u * u / (2.0 * g_p) - loop_integral_closed(u, m) / (2.0 * PI * PI)
}
/// right side of the gap equation as a function of M^2
fn gap_rhs(msq: f64) -> f64 {
    let k2 = K_MAX * K_MAX;
    let l = if msq > 0.0 { msq * (1.0 + k2 / msq).ln() } else { 0.0 };
    (k2 - l) / (2.0 * PI * PI)
}
fn g_crit(m: f64) -> f64 {
    1.0 / gap_rhs(m * m)
}
/// solve 1/G_P = gap_rhs(M^2) for M^2 by bisection (gap_rhs decreases with M^2)
fn solve_gap(m: f64, g_p: f64) -> Option<f64> {
    if g_p <= g_crit(m) {
        return None;
    }
    let (mut lo, mut hi) = (m * m, 100.0);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid) > 1.0 / g_p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}
fn f_decay(msq: f64) -> f64 {
    let k2 = K_MAX * K_MAX;
    (msq / (4.0 * PI * PI) * ((1.0 + k2 / msq).ln() - k2 / (k2 + msq))).sqrt()
}

fn main() {
    // benchmark parameters (units of k_max)
    let m_ds = 0.05;
    let g_above = 30.0; // above the critical coupling: broken phase
    let g_below = 15.0; // below: symmetric phase
    let gc = g_crit(m_ds);
    let msq = solve_gap(m_ds, g_above).expect("no solution above G_crit");
    let m_star = msq.sqrt();
    let ups = (msq - m_ds * m_ds).sqrt();
    // check 1: Simpson against the closed form
    let d_int = (loop_integral_simpson(ups, m_ds) - loop_integral_closed(ups, m_ds)).abs();
    // check 2: the minimum of V found by a scan agrees with the gap equation
    let (mut best_u, mut best_v) = (0.0, f64::INFINITY);
    for i in 0..=200000 {
        let u = i as f64 * 5e-6;
        let v = v_eff(u, m_ds, g_above);
        if v < best_v {
            best_v = v;
            best_u = u;
        }
    }
    // check 3: below G_crit the minimum is at upsilon = 0
    let below_min_at_zero = (1..=1000).all(|i| v_eff(i as f64 * 1e-3, m_ds, g_below) > v_eff(0.0, m_ds, g_below));
    let f = f_decay(msq);
    let depth = v_eff(ups, m_ds, g_above) - v_eff(0.0, m_ds, g_above);

    let rows: Vec<(&str, f64)> = vec![
        ("m_ds", m_ds),
        ("G_crit(m_ds)", gc),
        ("G_crit(0) = 2 pi^2", 2.0 * PI * PI),
        ("G_P (broken benchmark)", g_above),
        ("upsilon_star", ups),
        ("m_star = sqrt(m_ds^2+upsilon_star^2)", m_star),
        ("upsilon_star from the scan of V", best_u),
        ("V(upsilon_star) - V(0)", depth),
        ("f(m_star)", f),
        ("m_Y / g_I = (upsilon_star/m_star) f", ups / m_star * f),
        ("m_Z (zeugon)", 0.0),
        ("check: |Simpson - closed form| of the loop integral", d_int),
        ("check: |upsilon_scan - upsilon_gap|", (best_u - ups).abs()),
        ("check: minimum at 0 for G_P = 15 (1 = yes)", if below_min_at_zero { 1.0 } else { 0.0 }),
    ];
    let mut out = String::from("quantity\tvalue\n");
    for (k, v) in &rows {
        println!("{:55} {:.12}", k, v);
        let _ = writeln!(out, "{}\t{:.12e}", k, v);
    }
    let ok = d_int < 1e-9 && (best_u - ups).abs() < 1e-5 && below_min_at_zero && depth < 0.0;
    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(out, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/dark/");
    std::fs::write(format!("{root}first_breaking_rust.tsv"), out).expect("write");
    // the potential for the figure, relative to V(0)
    let mut pot = String::from("upsilon\tV_below\tV_above\n");
    for i in 0..=120 {
        let u = i as f64 * 0.005;
        let _ = writeln!(pot, "{:.4}\t{:.10e}\t{:.10e}", u, v_eff(u, m_ds, g_below) - v_eff(0.0, m_ds, g_below), v_eff(u, m_ds, g_above) - v_eff(0.0, m_ds, g_above));
    }
    std::fs::write(format!("{root}potential_rust.tsv"), pot).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
