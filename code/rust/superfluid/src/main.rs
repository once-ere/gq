//! superfluid -- PROJECT gq, items [4] and [5]: the condensation of pairs of
//! dark spinors into a spin-zero superfluid, by three methods:
//!   HS  (Hubbard-Stratonovich), CJT (Cornwall-Jackiw-Tomboulis), KS (Kohn-Sham).
//!
//! THE MODEL.  After the first breaking the dark spinor has two members, (+)
//! and (-), each a Dirac particle of mass m_star with two spin states.  At the
//! chemical potential mu_N of dark fermion number, a particle of momentum k
//! has the energy xi_-(k) = eps(k) - mu_N measured from mu_N, and an
//! antiparticle xi_+(k) = eps(k) + mu_N, with eps(k) = sqrt(k^2 + m_star^2).
//! The pair operator K of gq pairs a member (+) of momentum k and spin s with
//! a member (-) of momentum -k and spin -s, the two spin orders with opposite
//! signs (the spin singlet: spin zero, T3 = 0, N_f = 2): two pairs for each k
//! among the particles, and two among the antiparticles.
//! The attraction in this channel (zeugon exchange minus the repulsion of the
//! fermion-number boson) is represented by the reduced pairing interaction
//!     H_pair = -(G_pair/Vol) P^dagger P,   P = sum over k of (c_-k,down^(-) c_k,up^(+) - c_-k,up^(-) c_k,down^(+)),
//! with a coupling G_pair > 0 (dimension 1/mass^2) and momenta |k| <= k_max.
//!
//! HS.  Write H_pair with an auxiliary complex pair field Delta and integrate
//! out the fermions.  Result, relative to Delta = 0 (E_-+ = sqrt(xi_-+^2 + Delta^2)):
//!     V_HS(Delta) = Delta^2/G_pair - 2 Int d^3k/(2 pi)^3 [ (E_- - |xi_-|) + (E_+ - xi_+) ].
//! CJT.  The effective action for the composite (anomalous) propagator, with
//! the two-particle-irreducible part at lowest (Hartree-Fock-Bogoliubov)
//! order, evaluated on a propagator with the trial gap Delta, is the
//! variational energy
//!     V_CJT(Delta) = 2 Int [ xi_-(1 - xi_-/E_-) - (xi_- - |xi_-|) + xi_+(1 - xi_+/E_+) ] - G_pair chi(Delta)^2,
//!     chi(Delta) = Int d^3k/(2 pi)^3 [ Delta/E_- + Delta/E_+ ]   (the anomalous density).
//! KS.  Kohn-Sham scheme for superconductors at FIXED density n_N: a system of
//! non-interacting quasi-particles in a pairing potential Delta_KS and with a
//! chemical potential mu_KS chosen so that the density is n_N; the pairing
//! potential is Delta_KS = -dE_xc/dchi with E_xc = -G_pair chi^2, i.e.
//! Delta_KS = G_pair chi; the two equations are iterated to self-consistency.
//! Its potential is the energy at fixed density,
//!     V_KS(Delta) = [kinetic energy - G_pair chi^2 + mu n_N] at mu = mu(Delta; n_N), minus the same at Delta = 0.
//! All three have the stationarity condition (gap equation)
//!     1/G_pair = Int d^3k/(2 pi)^3 [ 1/E_- + 1/E_+ ],
//! and describe the same state at the stationary point, but differ away from it.
//! Density: n_N = 2 Int d^3k/(2 pi)^3 [ (1 - xi_-/E_-) - (1 - xi_+/E_+) ].
//!
//! STATES.  Ground state: the condensate; its energy density relative to the
//! normal state is V(Delta_0) < 0.  First excited state: one broken pair, two
//! quasi-particles, excitation energy 2 min_k E_-(k); the gap of one
//! quasi-particle is min_k E_-(k) (= Delta_0 when mu_N > m_star).
//! PHASE MODE (item [5]).  For Delta = |Delta| exp(i phi) the kinetic part of
//! the effective Lagrangian of the phase is fixed by the pressure P(mu_N):
//!     L_kin = (1/2)(dn/dmu)(d_t phi/2)^2 - (n_N/(2 mu_N)) (grad phi/2)^2,
//! so the speed of the phase mode is  c_s^2 = n_N / (mu_N dn/dmu).
//!
//! UNITS: k_max = 1.   Int d^3k/(2 pi)^3 = (1/(2 pi^2)) Int_0^1 k^2 dk.
//! NUMERICS: Simpson's rule on [0,k_F] and [k_F,1] separately (the integrands
//! have a kink at the Fermi momentum k_F); bisection for the gap equation;
//! golden-section search for the CJT minimum; damped iteration for KS.
//! BUILD AND RUN (from code/rust/superfluid): cargo run --release
//! OUTPUT: reports/superfluid/results_rust.tsv, recursion_rust.tsv, potentials_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865; // from the first breaking (document S1), units of k_max
const NSIMP: usize = 4000;

/// Int d^3k/(2 pi)^3 f(k) for |k| <= 1, with the interval split at ksplit
fn int3<F: Fn(f64) -> f64>(f: F, ksplit: f64) -> f64 {
    let seg = |a: f64, b: f64| -> f64 {
        if b <= a {
            return 0.0;
        }
        let h = (b - a) / NSIMP as f64;
        let g = |k: f64| k * k * f(k);
        let mut s = g(a) + g(b);
        for i in 1..NSIMP {
            s += g(a + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    let ks = ksplit.clamp(0.0, 1.0);
    (seg(0.0, ks) + seg(ks, 1.0)) / (2.0 * PI * PI)
}
fn eps(k: f64) -> f64 {
    (k * k + M_STAR * M_STAR).sqrt()
}
fn kf(mu: f64) -> f64 {
    if mu > M_STAR { (mu * mu - M_STAR * M_STAR).sqrt() } else { 0.0 }
}
fn e(xi: f64, d: f64) -> f64 {
    (xi * xi + d * d).sqrt()
}
/// right side of the gap equation
fn gap_rhs(d: f64, mu: f64) -> f64 {
    int3(|k| 1.0 / e(eps(k) - mu, d) + 1.0 / e(eps(k) + mu, d), kf(mu))
}
fn v_hs(d: f64, mu: f64, g: f64) -> f64 {
    d * d / g
        - 2.0 * int3(
            |k| {
                let (xm, xp) = (eps(k) - mu, eps(k) + mu);
                (e(xm, d) - xm.abs()) + (e(xp, d) - xp)
            },
            kf(mu),
        )
}
fn chi(d: f64, mu: f64) -> f64 {
    int3(|k| d / e(eps(k) - mu, d) + d / e(eps(k) + mu, d), kf(mu))
}
/// kinetic energy measured from mu: 2 Int [xi_- (1 - xi_-/E_-) + xi_+ (1 - xi_+/E_+)]
fn kin_abs(d: f64, mu: f64) -> f64 {
    2.0 * int3(
        |k| {
            let (xm, xp) = (eps(k) - mu, eps(k) + mu);
            let a = if d > 0.0 { xm * (1.0 - xm / e(xm, d)) } else { xm - xm.abs() };
            let b = if d > 0.0 { xp * (1.0 - xp / e(xp, d)) } else { 0.0 };
            a + b
        },
        kf(mu),
    )
}
fn v_cjt(d: f64, mu: f64, g: f64) -> f64 {
    kin_abs(d, mu) - kin_abs(0.0, mu) - g * chi(d, mu).powi(2)
}
fn density(d: f64, mu: f64) -> f64 {
    2.0 * int3(
        |k| {
            let (xm, xp) = (eps(k) - mu, eps(k) + mu);
            if d > 0.0 {
                (1.0 - xm / e(xm, d)) - (1.0 - xp / e(xp, d))
            } else if xm < 0.0 {
                2.0
            } else {
                0.0
            }
        },
        kf(mu),
    )
}
/// HS: solve the gap equation by bisection (gap_rhs decreases with Delta)
fn solve_hs(mu: f64, g: f64) -> f64 {
    let (mut lo, mut hi) = (1e-12, 2.0);
    if gap_rhs(lo, mu) < 1.0 / g {
        return 0.0;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid, mu) > 1.0 / g {
            lo = mid
        } else {
            hi = mid
        }
    }
    0.5 * (lo + hi)
}
/// CJT: minimize the variational energy directly (golden section on [0, 1])
fn solve_cjt(mu: f64, g: f64) -> f64 {
    let r = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = (0.0, 1.0);
    let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
    let (mut fc, mut fd) = (v_cjt(c, mu, g), v_cjt(d, mu, g));
    for _ in 0..70 {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - r * (b - a);
            fc = v_cjt(c, mu, g);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + r * (b - a);
            fd = v_cjt(d, mu, g);
        }
    }
    0.5 * (a + b)
}
/// the chemical potential that gives the density n at the gap d
fn mu_of_n(n: f64, d: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.5);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if density(d, mid) < n {
            lo = mid
        } else {
            hi = mid
        }
    }
    0.5 * (lo + hi)
}
/// KS: self-consistent iteration at fixed density; returns (Delta_KS, mu_KS, iterations)
fn solve_ks(n: f64, g: f64) -> (f64, f64, usize) {
    let mut d = 0.05; // starting pairing potential
    let mut mu = mu_of_n(n, d);
    for it in 1..=400 {
        let d_next = 0.5 * d + 0.5 * g * chi(d, mu); // Delta_KS = G chi, with damping
        let mu_next = mu_of_n(n, d_next);
        if (d_next - d).abs() < 1e-11 && (mu_next - mu).abs() < 1e-11 {
            return (d_next, mu_next, it);
        }
        d = d_next;
        mu = mu_next;
        if d < 1e-13 {
            return (0.0, mu, it);
        }
    }
    (d, mu, 400)
}
/// energy at fixed density n, relative to the normal state energy f0 at the same density
fn v_ks(d: f64, n: f64, g: f64, f0: f64) -> f64 {
    let mu = mu_of_n(n, d);
    kin_abs(d, mu) - g * chi(d, mu).powi(2) + mu * n - f0
}

fn main() {
    let mu = 0.6; // chemical potential mu_N in units of k_max  (k_F = 0.4201)
    let g = 12.0; // G_pair in units of 1/k_max^2
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/superfluid/");

    let d_hs = solve_hs(mu, g);
    let d_cjt = solve_cjt(mu, g);
    let n = density(d_hs, mu);
    let (d_ks, mu_ks, iters) = solve_ks(n, g);
    let (e_hs, e_cjt) = (v_hs(d_hs, mu, g), v_cjt(d_cjt, mu, g));
    let f0 = {
        let m0 = mu_of_n(n, 0.0);
        kin_abs(0.0, m0) + m0 * n
    };
    let e_ks = v_ks(d_ks, n, g, f0);
    let qp_gap = (0..=20000).map(|i| e(eps(i as f64 / 20000.0) - mu, d_hs)).fold(f64::INFINITY, f64::min);
    let h = 1e-4;
    let dn = (density(solve_hs(mu + h, g), mu + h) - density(solve_hs(mu - h, g), mu - h)) / (2.0 * h);
    let cs2 = n / (mu * dn);
    let n_normal = 4.0 * kf(mu).powi(3) / (6.0 * PI * PI);

    let rows: Vec<(&str, f64)> = vec![
        ("m_star", M_STAR),
        ("mu_N", mu),
        ("k_F = sqrt(mu_N^2 - m_star^2)", kf(mu)),
        ("G_pair", g),
        ("Delta_0 (HS, gap equation)", d_hs),
        ("Delta_0 (CJT, minimum of the variational energy)", d_cjt),
        ("Delta_0 (KS, self-consistent iteration at fixed density)", d_ks),
        ("mu_KS returned by the KS iteration", mu_ks),
        ("KS iterations", iters as f64),
        ("ground state: V_HS(Delta_0) (condensation energy density)", e_hs),
        ("ground state: V_CJT(Delta_0)", e_cjt),
        ("ground state: V_KS(Delta_0) (fixed density)", e_ks),
        ("quasi-particle gap min_k E_-(k)", qp_gap),
        ("first excited state (one broken pair): 2 min_k E_-", 2.0 * qp_gap),
        ("density n_N in the superfluid", n),
        ("density of the normal state at the same mu_N", n_normal),
        ("dn/dmu", dn),
        ("phase stiffness in time (1/8) dn/dmu", dn / 8.0),
        ("phase stiffness in space n/(8 mu)", n / (8.0 * mu)),
        ("c_s^2 = n/(mu dn/dmu)", cs2),
        ("c_s", cs2.sqrt()),
        ("check |Delta_HS - Delta_CJT|", (d_hs - d_cjt).abs()),
        ("check |Delta_HS - Delta_KS|", (d_hs - d_ks).abs()),
        ("check |mu_KS - mu_N|", (mu_ks - mu).abs()),
        ("check |V_HS - V_CJT| at the minimum", (e_hs - e_cjt).abs()),
    ];
    let mut out = String::from("quantity\tvalue\n");
    for (k, v) in &rows {
        println!("{:62} {:.10}", k, v);
        let _ = writeln!(out, "{}\t{:.10e}", k, v);
    }
    let ok = d_hs > 1e-3
        && (d_hs - d_cjt).abs() < 1e-6
        && (d_hs - d_ks).abs() < 1e-6
        && (mu_ks - mu).abs() < 1e-6
        && (e_hs - e_cjt).abs() < 1e-9
        && e_hs < 0.0
        && e_ks < 0.0
        && cs2 > 0.0
        && cs2 < 1.0;
    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(out, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{root}results_rust.tsv"), out).expect("write");

    // the recursion over the potential: raise G_pair until all three methods give a resolved superfluid
    let mut rec = String::from("G_pair\tDelta_HS\tDelta_CJT\tDelta_KS\tall_three_above_1e-4\n");
    for gg in [0.5, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0] {
        let a = solve_hs(mu, gg);
        let b = solve_cjt(mu, gg);
        let (c, _, _) = solve_ks(density(a, mu), gg);
        let all = a > 1e-4 && b > 1e-4 && c > 1e-4;
        println!("G_pair = {:5.1}: Delta HS {:.6e}  CJT {:.6e}  KS {:.6e}  all three above 1e-4: {}", gg, a, b, c, all);
        let _ = writeln!(rec, "{}\t{:.8e}\t{:.8e}\t{:.8e}\t{}", gg, a, b, c, if all { 1 } else { 0 });
    }
    std::fs::write(format!("{root}recursion_rust.tsv"), rec).expect("write");

    let mut pot = String::from("Delta\tV_HS\tV_CJT\tV_KS\n");
    for i in 0..=60 {
        let d = i as f64 * 0.005;
        let _ = writeln!(pot, "{:.4}\t{:.8e}\t{:.8e}\t{:.8e}", d, v_hs(d, mu, g), v_cjt(d, mu, g), v_ks(d, n, g, f0));
    }
    std::fs::write(format!("{root}potentials_rust.tsv"), pot).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
