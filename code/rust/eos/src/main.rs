//! eos -- PROJECT gq, items [3] and [6] (first analysis): the equation of state
//! of the superfluid of pairs of dark spinors, as a source of gravity.
//!
//! MODEL (as in the program "superfluid"; units k_max = 1).  Two members (+),(-)
//! of mass m_star, two spin states each (4 fermion modes per momentum), chemical
//! potential mu_N, eps(k) = sqrt(k^2 + m_star^2), xi_-+ = eps -+ mu_N,
//! E_-+ = sqrt(xi_-+^2 + Delta^2), reduced pairing coupling G_pair,
//! I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk.
//!   gap equation      1/G_pair = I[1/E_- + 1/E_+]                (gives Delta_0(mu_N))
//!   pressure          P_E(mu_N) = P_free(mu_N) - V_HS(Delta_0),
//!                     P_free = 4 I[theta(k_F - k)(mu_N - eps)]   (free Fermi gas),
//!                     V_HS = Delta^2/G_pair - 2 I[(E_- - |xi_-|) + (E_+ - xi_+)];
//!   density           n_N = 2 I[(1 - xi_-/E_-) - (1 - xi_+/E_+)]   (= dP_E/dmu_N, checked)
//!   energy density    rho_E = mu_N n_N - P_E
//!   equation of state w_E = P_E / rho_E
//!   speed of the phase mode  c_s^2 = dP_E/drho_E = n_N/(mu_N dn_N/dmu_N)
//! The pressure is measured from the state with mu_N = 0 and Delta = 0: the
//! energy of the filled Dirac sea (the vacuum energy) is NOT included here; it
//! is discussed in the document.
//! CHECKS: (1) n_N from its formula against the numerical derivative dP_E/dmu_N;
//! (2) c_s^2 from n/(mu dn/dmu) against the numerical derivative dP_E/drho_E.
//! BUILD AND RUN (from code/rust/eos): cargo run --release
//! It also prints the condensation energy V_HS(Delta_0) at the benchmark mu_N = 0.6.
//! OUTPUT: reports/eos/eos_rust.tsv (mu_N, k_F, Delta_0, n_N, P_E, rho_E, w_E, cs2)

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865;
const G_PAIR: f64 = 12.0;
const NS: usize = 4000;

fn int3<F: Fn(f64) -> f64>(f: F, ksplit: f64) -> f64 {
    let seg = |a: f64, b: f64| -> f64 {
        if b <= a {
            return 0.0;
        }
        let h = (b - a) / NS as f64;
        let g = |k: f64| k * k * f(k);
        let mut s = g(a) + g(b);
        for i in 1..NS {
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
fn e(x: f64, d: f64) -> f64 {
    (x * x + d * d).sqrt()
}
fn gap_rhs(d: f64, mu: f64) -> f64 {
    int3(|k| 1.0 / e(eps(k) - mu, d) + 1.0 / e(eps(k) + mu, d), kf(mu))
}
fn gap(mu: f64) -> f64 {
    let (mut lo, mut hi) = (1e-12, 2.0);
    if gap_rhs(lo, mu) < 1.0 / G_PAIR {
        return 0.0;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid, mu) > 1.0 / G_PAIR { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}
fn v_hs(d: f64, mu: f64) -> f64 {
    d * d / G_PAIR - 2.0 * int3(|k| (e(eps(k) - mu, d) - (eps(k) - mu).abs()) + (e(eps(k) + mu, d) - (eps(k) + mu)), kf(mu))
}
fn p_free(mu: f64) -> f64 {
    4.0 * int3(|k| if eps(k) < mu { mu - eps(k) } else { 0.0 }, kf(mu))
}
fn pressure(mu: f64) -> f64 {
    p_free(mu) - v_hs(gap(mu), mu)
}
fn density(mu: f64) -> f64 {
    let d = gap(mu);
    2.0 * int3(|k| (1.0 - (eps(k) - mu) / e(eps(k) - mu, d)) - (1.0 - (eps(k) + mu) / e(eps(k) + mu, d)), kf(mu))
}

fn main() {
    let mut out = String::from("mu_N\tk_F\tDelta_0\tn_N\tP_E\trho_E\tw_E\tcs2\n");
    let h = 1e-4;
    let mut worst_n = 0.0_f64;
    let mut worst_cs = 0.0_f64;
    println!("{:>7} {:>8} {:>10} {:>11} {:>11} {:>11} {:>8} {:>8}", "mu_N", "k_F", "Delta_0", "n_N", "P_E", "rho_E", "w_E", "cs2");
    for mu in [0.44, 0.46, 0.50, 0.55, 0.60, 0.70, 0.80] {
        let (d, n, p) = (gap(mu), density(mu), pressure(mu));
        let rho = mu * n - p;
        let dn = (density(mu + h) - density(mu - h)) / (2.0 * h);
        let cs2 = n / (mu * dn);
        // checks
        let n_num = (pressure(mu + h) - pressure(mu - h)) / (2.0 * h);
        let rho_p = (mu + h) * density(mu + h) - pressure(mu + h);
        let rho_m = (mu - h) * density(mu - h) - pressure(mu - h);
        let cs2_num = (pressure(mu + h) - pressure(mu - h)) / (rho_p - rho_m);
        worst_n = worst_n.max((n_num - n).abs() / n);
        worst_cs = worst_cs.max((cs2_num - cs2).abs() / cs2);
        println!("{:7.3} {:8.4} {:10.6} {:11.4e} {:11.4e} {:11.4e} {:8.4} {:8.4}", mu, kf(mu), d, n, p, rho, p / rho, cs2);
        let _ = writeln!(out, "{}\t{:.6}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.6}\t{:.6}", mu, kf(mu), d, n, p, rho, p / rho, cs2);
    }
    // the two vacuum-like energies that the document quotes, at the benchmark mu_N = 0.6
    println!("condensation energy V_HS(Delta_0) at mu_N = 0.6: {:.7e}", v_hs(gap(0.6), 0.6));
    println!("density of the unpaired gas at mu_N = 0.6: {:.7e}", 2.0 * kf(0.6).powi(3) / (3.0 * PI * PI));
    println!("check: largest relative difference between n_N and dP_E/dmu_N: {:.2e}", worst_n);
    println!("check: largest relative difference between the two forms of c_s^2: {:.2e}", worst_cs);
    let ok = worst_n < 1e-4 && worst_cs < 1e-3;
    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(out, "# check n = dP/dmu, largest relative difference\t{:.3e}", worst_n);
    let _ = writeln!(out, "# check cs2 two ways, largest relative difference\t{:.3e}", worst_cs);
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/eos/eos_rust.tsv"), out).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
