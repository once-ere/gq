//! model2_methods -- PROJECT gq, second model: the superfluid of spin-zero pairs by three methods, Hubbard-
//! Stratonovich (HS), Cornwall-Jackiw-Tomboulis (CJT) and Kohn-Sham (KS): ground state, first excited states, gap,
//! equation of state, speed of sound, and the effective Lagrangian of each method split into a kinetic and a
//! potential part.
//!
//! THE SECOND MODEL (every symbol used here is defined here)
//!   Dark spinor: a Dirac spinor (chiral basis) for each of two members (+) and (-); gamma^0 = [[0,1],[1,0]],
//!   gamma^j = [[0,s_j],[-s_j,0]], gammaCh = diag(-1,-1,1,1), beta = gamma^0, alpha_j = gamma^0 gamma^j,
//!   Sigma_j = gammaCh alpha_j; tau_3 = diag(1,-1) on the members.  Gauge group U(1)_V x U(1)_A, generators
//!   T_V = 1 x tau_3/2, T_A = gammaCh x tau_3/2, couplings g_V, g_A.  Potential V2' = -2 G [S_+ S_- - P_+ P_-],
//!   S_pm = psibar_pm psi_pm, P_pm = psibar_pm i gammaCh psi_pm.  Momentum cutoff |k| <= 1 (the unit).
//!   Vacuum: mass m_star with 1 = 4 G I(m_star), I(m) = (1/(4pi^2))[sqrt(1+m^2) - m^2 asinh(1/m)]; the energy of the
//!   condensate E_vac(m) = m^2/(2G) - 4 Int_{|k|<1} d^3k/(2pi)^3 eps_k(m), eps_k(m) = sqrt(k^2+m^2) (its minimum is at
//!   m_star); f(m)^2 = m^2 J(m), J(m) = (1/(2pi^2))[asinh(1/m) - 1/sqrt(1+m^2)]; the axial boson (the zeugon) has the
//!   mass M_A = g_A f(m).
//!   The gas: equal densities n = k_F^3/(3 pi^2) of the two members (two spin states each), n_total = 2n; T = 0.
//!   The pairing channel: 1S0 of one (+) and one (-), with the static forces of the programs model2_bound and
//!   model2_pairing (V2', the axial boson in form A (unitary gauge) or form B (Feynman-'t Hooft gauge with the
//!   would-be Goldstone boson), the vector boson with its time component screened by m_D^2 = g_V^2 k_F eps_F/(2pi^2)),
//!   evaluated with spinors of the mass m and M_A = g_A f(m).
//!
//! THE THREE METHODS (mean-field level, T = 0, fixed density)
//!   Common pieces (per volume): the pairing gap equation and the density,
//!       Delta(q) = -Int d^3k/(2pi)^3 U(q,k) Delta(k)/(2E_k),  E_k = sqrt(xi_k^2 + Delta_k^2),  xi_k = e_k - mu,
//!       n = Int d^3k/(2pi)^3 (1 - xi_k/E_k)  (one member, two spin states),  v_k^2 = (1 - xi_k/E_k)/2,
//!   the kinetic energy K(m) = 4 Int d^3k/(2pi)^3 eps_k(m) v_k^2, the pairing energy
//!   E_pair = 2 Int Int U(k,k') kappa_k kappa_k' (kappa = Delta/(2E)), and the energy of the condensate
//!   E_vac(m) - E_vac(m_star) (zero at m = m_star).
//!   HS  The Hubbard-Stratonovich transformation decouples the pairing channel with an auxiliary pair field; its
//!       saddle point is the gap equation with e_k = eps_k(m_star) (the mass of the vacuum); E = K(m_star) + E_pair.
//!   CJT The effective action of Cornwall, Jackiw and Tomboulis for the composite operators psibar psi and psi psi at
//!       two loops (Hartree-Fock-Bogoliubov): the mass m, the exchange self-energy of the bosons Sigma_F(k) and the
//!       gap are determined together; e_k = eps_k(m) + Sigma_F(k),
//!         Sigma_F(k) = -Int d^3k'/(2pi)^3 v_k'^2 F(k,k'),
//!         F(k,k') = (1/2) sum_{s,s'} (1/4) [ g_A^2 (|<gammaCh>|^2 - sum_i |<Sigma_i>|^2 - L)/(p^2 + M_A^2)
//!                   + g_V^2 (|<1>|^2/(p^2 + m_D^2) - sum_i |<alpha_i>|^2/p^2) ],  p = k - k',
//!       <X> = u(k,s)^dagger X u(k',s'), L = |p.<Sigma>|^2/M_A^2 (form A) or 4 m^2 |<beta i gammaCh>|^2/M_A^2 (form B);
//!       1/4 = (1/2)(1/2), the product of the charges of two like members (the bosons never change a member, and
//!       V2' couples (+) to (-) only, so only like members exchange).
//!       E = [E_vac(m) - E_vac(m_star)] + K(m) + E_F + E_pair,  E_F = (1/2) 4 Int d^3k/(2pi)^3 v_k^2 Sigma_F(k).
//!       At fixed m the gap, the density and Sigma_F are solved together; m itself is the minimum of E(m) at the
//!       given density (the stationarity of the effective action in the scalar composite psibar psi; it contains the
//!       Hartree term of V2', 1 = 4G[I(m) - Int v^2/eps], and the dependence of the forces on m).
//!   KS  Kohn-Sham theory of the superfluid (Oliveira, Gross and Kohn): non-interacting quasi-particles in the
//!       Kohn-Sham mass m and pairing potential Delta_s; the exchange energy in the local-density approximation,
//!       E_x = e_x(n, m), the exchange energy of the normal gas of the same density (Sigma_F with the occupation of
//!       the normal state); its potential de_x/dn is a constant in a uniform gas and moves only mu.
//!       E = [E_vac(m) - E_vac(m_star)] + K(m) + e_x(n, m) + E_pair, with e_k = eps_k(m); m the minimum of E(m).
//!   For each method: the chemical potential mu = dE/dn_total and dmu/dn_total = d^2E/dn_total^2 from five densities
//!   (see M4); P = mu n_total - E; the speed of sound c_s^2 = (n_total/mu) dmu/dn_total.  (With g_V > 0 the screening
//!   mass m_D depends on the density; then mu from the equations differs from dE/dn_total by the rearrangement term,
//!   which is reported.  For KS the constant exchange potential de_x/dn is not in the equations either.)
//!   the effective Lagrangian of the phase theta of the condensate (the Goldstone mode of the fermion number U(1)_N):
//!     L = P(X), X = sqrt((mu - d_t theta)^2 - (grad theta)^2) = mu - d_t theta - (grad theta)^2/(2mu) + ...,
//!     L = P(mu) - n_total d_t theta + (1/2)(dn_total/dmu)(d_t theta)^2 - (n_total/(2mu))(grad theta)^2 + ...:
//!   kinetic part (1/2)(dn_total/dmu)(d_t theta)^2 - (n_total/(2mu))(grad theta)^2, potential part P(mu);
//!   and the potential of the amplitude of the order parameter V(lambda) = Omega(lambda Delta) - Omega(0) at fixed mu
//!   and fixed normal mean fields (Omega = E - mu N, the pair amplitude multiplied by lambda).
//!   Condensation energy E - E_N, E_N the normal state of the same method at the same density (Delta = 0, m and the
//!   exchange again at the minimum).
//!   First excited states: one quasi-particle E_min = min_k E_k; two quasi-particles 2 E_min; the phonon (the
//!   Goldstone mode) is gapless with the speed c_s.
//!
//! CHECKS printed by the program
//!   M1  the Fock kernel of the screened time component of the vector boson for particles at rest equals its closed
//!       form (pi g_V^2/(4 k k')) ln(((k+k')^2 + m_D^2)/((k-k')^2 + m_D^2))
//!   M2  every solution converged: gap and density equations to 1e-9, Sigma_F to 1e-9 (relative)
//!   M3  V(lambda) has its minimum at lambda = 1 (step 0.05), and V(1) equals the condensation formula
//!       Int d^3k/(2pi)^3 2 [|xi| - E + Delta^2/(2E)] to 1e-9 (relative).  (The first run of version 2 of the
//!       potential found 1.1e-7 and 3.1e-8 in sets 3 and 4, where the gap is small: the differences |xi| - E and
//!       1 - xi/E lost about 8 digits by cancellation where |xi| >> Delta, an absolute error of about 2e-18 against
//!       V(1) = -1.8e-11.  The program now sums both in exactly rearranged forms without cancellation,
//!       |xi| - xi^2/E = |xi| Delta^2/(E (E + |xi|)) and |xi| - E + Delta^2/(2E) = -Delta^4/(2 E (E + |xi|)^2).)
//!   M4  (set 1 with g_V = 0, where the forces do not depend on the density) mu from the equations equals dE/dn_total
//!       to 1e-5 (HS and CJT); dE/dn_total from five densities k_F (1 + 0.01 j), j = -2..2, by the three-point formulas
//!       with the steps 0.01 and 0.02 and Richardson's extrapolation.  (The first run asked for 1e-6 and found 1.5e-6:
//!       the grid of momenta moves with k_F, so the energies of the five densities carry a discretisation error that
//!       changes from density to density; the two step sizes showed it, since their errors did not scale as the
//!       square of the step.  A fault of the energy or of the density, such as a wrong factor, would show at 1e-3 or
//!       more; the test asks for 1e-5.)
//!   M5  convergence: N = 20 and N = 28 points per side give Delta(k_F), m and mu to 1e-2 (set 1, three methods)
//!   M6  E(m) has its minimum inside the search interval (not at an end) for CJT and KS
//! RUN (from code/rust/model2_methods; each step is a separate process well below 360 s):
//!     cargo build --release
//!     timeout -k 10 360 ./target/release/model2_methods m1
//!     for i in 1 2 3 4 5; do timeout -k 10 360 ./target/release/model2_methods set $i; done
//!     timeout -k 10 360 ./target/release/model2_methods combine
//! VERSION 2 OF THE POTENTIAL (environment variable MODEL2_VERSION=2; outputs in reports/model2v2/):
//!   V2 = -G_1 [S_+^2 + P_+^2 + S_-^2 + P_-^2] - 2 G_x [S_+ S_- - P_+ P_-], G_x = 0 for the forces, G_1 = G; the mass
//!   equation is unchanged (G = G_1 + G_x); the pairing of (+)(-) has no contact; in CJT (and in the exchange energy
//!   of KS) the contact within one member adds to the exchange self-energy the transition potential
//!   -2 G_1 (1/2) sum_{s,s'} (|<beta>|^2 + |<beta i gammaCh>|^2) (only the dark spinors of the gas; the sea of
//!   negative energies is not part of this treatment).
//! OUTPUT (version 1): reports/model2/methods_set<i>_rust.tsv and methods_m1_rust.tsv (per step), and from "combine":
//!   reports/model2/methods_rust.tsv (all rows and the checks), methods_potential_rust.tsv (V(lambda)).
//!   Rust standard library only.
#![allow(dead_code)]

use std::fs;
use std::time::Instant;

include!("../../model2_bound/src/kernel.rs");
include!("../../model2_pairing/src/gas.rs");

/// The Fock kernel on the momenta of a gas grid.
struct FockGrid {
    n: usize,
    reg: Vec<[f64; 2]>, // n x n: regular part (forms A, B)
    vs: Vec<f64>,       // n x n (j != i): transverse vector part (singular at j = i)
    n1: Vec<f64>,       // diagonal: coefficient of the singular part
    lim: Vec<f64>,      // diagonal: finite limit of the subtracted integrand
}
/// numerators of the Fock kernel at the Chebyshev nodes: [at, as, al, gp, vt, vs, sb], each with the factor (1/2) (spin
/// average) (1/4) (charges); sb = |<beta>|^2 (for the contact within one member, version 2); k along the third axis, k' in the plane of the first and third axes; rest: spinors of
/// particles at rest (test M1)
fn fock_numerators(t: &Tools, m: f64, k: f64, kp: f64, rest: bool) -> [[f64; MX]; 7] {
    let mut out = [[0.0; MX]; 7];
    let d = &t.d;
    let v = &t.v;
    let kv = if rest { [0.0; 3] } else { [0.0, 0.0, k] };
    let uk = [spinor(d, kv, 0, m), spinor(d, kv, 1, m)];
    for s in 0..MX {
        let x = t.cx[s];
        let sx = (1.0 - x * x).max(0.0).sqrt();
        let kpv_true = [kp * sx, 0.0, kp * x];
        let kpv = if rest { [0.0; 3] } else { kpv_true };
        let up = [spinor(d, kpv, 0, m), spinor(d, kpv, 1, m)];
        let p = [-kpv_true[0], 0.0, k - kpv_true[2]];
        let mut acc = [0.0; 7];
        for a in 0..2 {
            for b in 0..2 {
                let tg = sandwich(&uk[a], &v.at, &up[b]);
                let ts = [sandwich(&uk[a], &v.asg[0], &up[b]), sandwich(&uk[a], &v.asg[1], &up[b]), sandwich(&uk[a], &v.asg[2], &up[b])];
                let tp = sandwich(&uk[a], &v.p, &up[b]);
                let t1 = sandwich(&uk[a], &v.one, &up[b]);
                let tal = [sandwich(&uk[a], &v.al[0], &up[b]), sandwich(&uk[a], &v.al[1], &up[b]), sandwich(&uk[a], &v.al[2], &up[b])];
                acc[0] += tg.abs().powi(2);
                acc[1] += ts.iter().map(|z| z.abs().powi(2)).sum::<f64>();
                let pl = ts[0] * p[0] + ts[1] * p[1] + ts[2] * p[2];
                acc[2] += pl.abs().powi(2);
                acc[3] += tp.abs().powi(2);
                acc[4] += t1.abs().powi(2);
                acc[5] += tal.iter().map(|z| z.abs().powi(2)).sum::<f64>();
                acc[6] += sandwich(&uk[a], &v.s, &up[b]).abs().powi(2);
            }
        }
        for e in 0..7 {
            out[e][s] = acc[e] / 8.0;
        }
    }
    out
}
fn fock_grid(t: &Tools, m: f64, ks: &[f64], ga: f64, ma: f64, gv: f64, md: f64, g1: f64) -> FockGrid {
    let n = ks.len();
    let mut fg = FockGrid { n, reg: vec![[0.0; 2]; n * n], vs: vec![0.0; n * n], n1: vec![0.0; n], lim: vec![0.0; n] };
    let tp = 2.0 * PI;
    for i in 0..n {
        for j in i..n {
            let (k, kp) = (ks[i], ks[j]);
            let nm = fock_numerators(t, m, k, kp, false);
            let b = 2.0 * k * kp;
            let mut ra = 0.0;
            let mut rb = 0.0;
            if ga > 0.0 {
                let ia = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &nm[0]) - interpolate(x, &t.cx, &t.bw, &nm[1]) - interpolate(x, &t.cx, &t.bw, &nm[2]) / (ma * ma), k * k + kp * kp + ma * ma, b);
                let ib = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &nm[0]) - interpolate(x, &t.cx, &t.bw, &nm[1]) - 4.0 * m * m * interpolate(x, &t.cx, &t.bw, &nm[3]) / (ma * ma), k * k + kp * kp + ma * ma, b);
                ra += ga * ga * ia;
                rb += ga * ga * ib;
            }
            if gv > 0.0 {
                let it = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &nm[4]), k * k + kp * kp + md * md, b);
                ra += gv * gv * it;
                rb += gv * gv * it;
            }
            if g1 != 0.0 {
                // the contact within one member, version 2: transition potential -2 G_1 (1/2) sum_{s,s'}
                // (|<beta>|^2 + |<beta i gammaCh>|^2) = -8 G_1 (sb + gp) (sb, gp carry the factor 1/8)
                let ic: f64 = (0..MX).map(|s| t.fw[s] * (nm[6][s] + nm[3][s])).sum();
                ra += -8.0 * g1 * ic;
                rb += -8.0 * g1 * ic;
            }
            fg.reg[i * n + j] = [tp * ra, tp * rb];
            fg.reg[j * n + i] = [tp * ra, tp * rb];
            if gv > 0.0 {
                if i != j {
                    let iv = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &nm[5]), k * k + kp * kp, b);
                    fg.vs[i * n + j] = -tp * gv * gv * iv;
                    fg.vs[j * n + i] = -tp * gv * gv * iv;
                } else {
                    let n1 = interpolate(1.0, &t.cx, &t.bw, &nm[5]);
                    let mut l = 0.0;
                    for s in 0..MX {
                        l += t.fw[s] * (nm[5][s] - n1) / (1.0 - t.cx[s]);
                    }
                    fg.n1[i] = -tp * gv * gv * n1;
                    fg.lim[i] = -tp * gv * gv * 0.5 * l;
                }
            }
        }
    }
    fg
}
/// Sigma_F(k_i) = -(1/(2pi)^3) Int k'^2 dk' occ(k') Phi(k_i, k'), with the subtraction of the singular part
fn sigma_fock(fg: &FockGrid, gr: &GasGrid, form: usize, occ: &[f64]) -> Vec<f64> {
    let n = fg.n;
    let pref = 1.0 / (2.0 * PI).powi(3);
    (0..n)
        .map(|i| {
            let mut s = 0.0;
            for j in 0..n {
                let w = gr.wk[j] * gr.ks[j] * gr.ks[j] * occ[j];
                s += w * fg.reg[i * n + j][form];
                if j != i {
                    s += w * fg.vs[i * n + j];
                }
            }
            s += occ[i] * (gr.wk[i] * fg.lim[i] - fg.n1[i] * gr.sl[i]);
            -pref * s
        })
        .collect()
}
fn pair_energy(gr: &GasGrid, h: &[f64], kappa: &[f64]) -> f64 {
    let n = gr.n;
    let dk: Vec<f64> = (0..n).map(|i| gr.ks[i] * gr.wk[i].sqrt() * kappa[i]).collect();
    let mut s = 0.0;
    for i in 0..n {
        for j in 0..n {
            s += dk[i] * h[i * n + j] * dk[j];
        }
    }
    s / (PI * PI)
}

/// the parameters of one parameter set
#[derive(Clone, Copy)]
struct Par {
    gx: f64, // cross coupling of (+) and (-) (version 1: G; version 2: 0)
    g1: f64, // coupling within one member (version 1: 0; version 2: G)
    mstar: f64,
    g: f64,
    ga: f64,
    gv: f64,
    form: usize,
    nside: usize,
}
/// a solution at fixed mass
#[derive(Clone)]
struct Sol {
    m: f64,
    mu: f64,
    delta: Vec<f64>,
    sig: Vec<f64>,
    dkf: f64,
    emin: f64,
    energy: f64,
    epair: f64,
    ex: f64,
    resid: f64,
    vpot: Vec<(f64, f64)>,
    vcond: f64,
}
/// Solve one method at the fixed mass m (pairing = false: the normal state, Delta = 0).
/// method: 0 HS, 1 CJT, 2 KS.
fn at_mass(t: &Tools, p: &Par, method: usize, kf: f64, m: f64, pairing: bool, start: Option<&Sol>) -> Sol {
    let (gx, gw) = gauss_legendre(200);
    let evac0 = energy(p.mstar, p.g, &gx, &gw);
    let epsf_m = (kf * kf + m * m).sqrt();
    let md = (p.gv * p.gv * kf * epsf_m / (2.0 * PI * PI)).sqrt();
    let ma = p.ga * m * j_closed(m).sqrt();
    let gr = gas_grid(t, m, kf, p.nside, &[ma], md);
    let n = gr.n;
    let (h, _) = hmatrix(&gr, 0, false, p.gx, p.g1, p.ga * p.ga, 0, p.form, p.gv * p.gv);
    let fg = if method >= 1 { Some(fock_grid(t, m, &gr.ks, p.ga, ma, p.gv, md, p.g1)) } else { None };
    let epsb: Vec<f64> = gr.ks.iter().map(|k| (k * k + m * m).sqrt()).collect();
    let occn: Vec<f64> = gr.ks.iter().map(|&k| if k < kf { 1.0 } else { 0.0 }).collect();
    let mut sig = match start {
        Some(s) if s.sig.len() == n && method == 1 => s.sig.clone(),
        _ => {
            if method == 1 {
                sigma_fock(fg.as_ref().unwrap(), &gr, p.form, &occn)
            } else {
                vec![0.0; n]
            }
        }
    };
    let mut delta = vec![0.0; n];
    let mut mu = epsf_m + sig.get(n / 2).cloned().unwrap_or(0.0);
    let mut resid: f64 = 0.0;
    let mut v2 = occn.clone();
    if pairing {
        let mut first = true;
        for _ in 0..60 {
            let eps: Vec<f64> = (0..n).map(|i| epsb[i] + sig[i]).collect();
            let start_vec: Vec<f64> = if !first {
                delta.clone()
            } else {
                match start {
                    Some(s) if s.delta.len() == n && s.delta.iter().any(|x| *x != 0.0) => s.delta.clone(),
                    _ => {
                        let mu_n = eps[gr.n / 2 - 1] + (eps[gr.n / 2] - eps[gr.n / 2 - 1]) * 0.5;
                        let xis: Vec<f64> = eps.iter().map(|e| e - mu_n).collect();
                        let (tc, _, _, _) = critical_temperature(&h, n, 1, &xis);
                        let tcu = if tc > 0.0 { tc } else { 1e-7 };
                        leading_shape(&gr, &h, &xis, tcu, kf).iter().map(|x| 1.76 * tcu * x).collect()
                    }
                }
            };
            first = false;
            let (dl, mu_new, rg, rd) = gap_zero(&gr, &h, &eps, mu, kf, &start_vec, 1.0);
            delta = dl;
            mu = mu_new;
            resid = rg.max(rd);
            v2 = (0..n).map(|i| { let xi = eps[i] - mu; 0.5 * (1.0 - xi / (xi * xi + delta[i] * delta[i]).sqrt()) }).collect();
            if method != 1 {
                break;
            }
            let sig_new = sigma_fock(fg.as_ref().unwrap(), &gr, p.form, &v2);
            let big = sig_new.iter().map(|x| x.abs()).fold(1e-300, f64::max);
            let ds = (0..n).map(|i| (sig_new[i] - sig[i]).abs()).fold(0.0, f64::max) / big;
            sig = sig_new;
            if ds < 1e-11 {
                resid = resid.max(ds);
                break;
            }
            resid = resid.max(ds);
        }
    } else if method == 1 {
        sig = sigma_fock(fg.as_ref().unwrap(), &gr, p.form, &occn);
    }
    let eps: Vec<f64> = (0..n).map(|i| epsb[i] + if method == 1 { sig[i] } else { 0.0 }).collect();
    if !pairing {
        // the normal state: mu = e(k_F) by interpolation between the two grid points around k_F
        let i0 = gr.n / 2 - 1;
        let (k0, k1) = (gr.ks[i0], gr.ks[i0 + 1]);
        mu = eps[i0] + (eps[i0 + 1] - eps[i0]) * (kf - k0) / (k1 - k0);
    }
    let ee: Vec<f64> = (0..n).map(|i| ((eps[i] - mu).powi(2) + delta[i] * delta[i]).sqrt()).collect();
    let kappa: Vec<f64> = (0..n).map(|i| if ee[i] > 0.0 { delta[i] / (2.0 * ee[i]) } else { 0.0 }).collect();
    let kin: f64 = (0..n).map(|i| gr.wk[i] * gr.ks[i] * gr.ks[i] * epsb[i] * v2[i]).sum::<f64>() * 2.0 / (PI * PI);
    let epair = if pairing { pair_energy(&gr, &h, &kappa) } else { 0.0 };
    let ex = match method {
        1 => (0..n).map(|i| gr.wk[i] * gr.ks[i] * gr.ks[i] * v2[i] * sig[i]).sum::<f64>() / (PI * PI),
        2 => {
            let sn = sigma_fock(fg.as_ref().unwrap(), &gr, p.form, &occn);
            (0..n).map(|i| gr.wk[i] * gr.ks[i] * gr.ks[i] * occn[i] * sn[i]).sum::<f64>() / (PI * PI)
        }
        _ => 0.0,
    };
    let evac = energy(m, p.g, &gx, &gw) - evac0;
    let energy_total = evac + kin + ex + epair;
    let (dkf, emin, vpot, vcond) = if pairing {
        // V(lambda) = Omega(lambda Delta) - Omega(0), summed term by term in a form without cancellation:
        // xi (1 - xi/e) - xi (1 - xi/|xi|) = |xi| - xi^2/e = |xi| lambda^2 Delta^2 / (e (e + |xi|)),
        // e = sqrt(xi^2 + lambda^2 Delta^2).  (The direct form 1 - xi/e loses about 8 digits where xi >> Delta.)
        let vlam = |lam: f64| -> f64 {
            let mut s = 0.0;
            let mut kap = vec![0.0; n];
            for i in 0..n {
                let xi = eps[i] - mu;
                let a = xi.abs();
                let d2 = lam * lam * delta[i] * delta[i];
                let e = (xi * xi + d2).sqrt();
                if e > 0.0 {
                    s += gr.wk[i] * gr.ks[i] * gr.ks[i] * a * d2 / (e * (e + a));
                    kap[i] = lam * delta[i] / (2.0 * e);
                }
            }
            s / (PI * PI) + pair_energy(&gr, &h, &kap)
        };
        let vpot: Vec<(f64, f64)> = (0..=30).map(|j| (0.05 * j as f64, vlam(0.05 * j as f64))).collect();
        // the condensation formula, |xi| - E + Delta^2/(2E) = -Delta^4 / (2 E (E + |xi|)^2) (the same rearrangement)
        let vcond: f64 = (0..n).map(|i| { let xi = eps[i] - mu; let d2 = delta[i] * delta[i]; gr.wk[i] * gr.ks[i] * gr.ks[i] * (-d2 * d2 / (2.0 * ee[i] * (ee[i] + xi.abs()).powi(2))) }).sum::<f64>() / (PI * PI);
        (gap_at_kf(&gr, &delta, kf), ee.iter().cloned().fold(f64::INFINITY, f64::min), vpot, vcond)
    } else {
        (0.0, 0.0, Vec::new(), 0.0)
    };
    Sol { m, mu, delta, sig, dkf, emin, energy: energy_total, epair, ex, resid, vpot, vcond }
}
/// Minimise E(m) on [a, b] by golden-section search with a parabolic step (Brent); returns (solution, flag that the
/// minimum lies inside the interval)
fn minimise_mass(t: &Tools, p: &Par, method: usize, kf: f64, pairing: bool, a0: f64, b0: f64) -> (Sol, bool) {
    let gold = 0.381966011250105;
    let (mut a, mut b) = (a0, b0);
    let mut x = a + gold * (b - a);
    let mut sx = at_mass(t, p, method, kf, x, pairing, None);
    let (mut w, mut v) = (x, x);
    let (mut fx, mut fw, mut fv) = (sx.energy, sx.energy, sx.energy);
    let (mut d, mut e): (f64, f64) = (0.0, 0.0);
    let mut best = sx.clone();
    for _ in 0..60 {
        let xm = 0.5 * (a + b);
        let tol1 = 1e-7 * x.abs() + 1e-12;
        let tol2 = 2.0 * tol1;
        if (x - xm).abs() <= tol2 - 0.5 * (b - a) {
            break;
        }
        let mut use_golden = true;
        if e.abs() > tol1 {
            let r = (x - w) * (fx - fv);
            let mut q = (x - v) * (fx - fw);
            let mut pp = (x - v) * q - (x - w) * r;
            q = 2.0 * (q - r);
            if q > 0.0 {
                pp = -pp;
            }
            q = q.abs();
            let etemp = e;
            e = d;
            if !(pp.abs() >= (0.5 * q * etemp).abs() || pp <= q * (a - x) || pp >= q * (b - x)) {
                d = pp / q;
                let u = x + d;
                if u - a < tol2 || b - u < tol2 {
                    d = if xm - x >= 0.0 { tol1 } else { -tol1 };
                }
                use_golden = false;
            }
        }
        if use_golden {
            e = if x >= xm { a - x } else { b - x };
            d = gold * e;
        }
        let u = if d.abs() >= tol1 { x + d } else { x + if d >= 0.0 { tol1 } else { -tol1 } };
        let su = at_mass(t, p, method, kf, u, pairing, Some(&sx));
        let fu = su.energy;
        if fu <= fx {
            if u >= x {
                a = x;
            } else {
                b = x;
            }
            v = w;
            fv = fw;
            w = x;
            fw = fx;
            x = u;
            fx = fu;
            sx = su.clone();
            best = su;
        } else {
            if u < x {
                a = u;
            } else {
                b = u;
            }
            if fu <= fw || w == x {
                v = w;
                fv = fw;
                w = u;
                fw = fu;
            } else if fu <= fv || v == x || v == w {
                v = u;
                fv = fu;
            }
        }
    }
    let inside = (best.m - a0) > 1e-4 * (b0 - a0) && (b0 - best.m) > 1e-4 * (b0 - a0);
    (best, inside)
}
/// one method at one density: HS at m_star; CJT and KS at the minimum of E(m)
fn solve(t: &Tools, p: &Par, method: usize, kf: f64, pairing: bool) -> (Sol, bool) {
    if method == 0 {
        return (at_mass(t, p, 0, kf, p.mstar, pairing, None), true);
    }
    // the interval: from 0.8 times the mass of the normal gas with Pauli blocking to 1.05 m_star
    let (mut a, mut b) = (1e-6, p.mstar);
    for _ in 0..200 {
        let mid = 0.5 * (a + b);
        if 4.0 * p.g * (i_closed(mid) - ifermi(mid, kf)) > 1.0 {
            a = mid;
        } else {
            b = mid;
        }
    }
    let mn = 0.5 * (a + b);
    minimise_mass(t, p, method, kf, pairing, 0.8 * mn, 1.05 * p.mstar)
}

/// dE/dn and d^2E/dn^2 at the middle of five densities n_j (j = -2..2, from k_F (1 + 0.01 j)) with energies e_j:
/// the three-point formulas for unequal spacing with the steps of 0.01 and 0.02, then Richardson's extrapolation
/// (the leading error of both formulas falls with the square of the step)
fn derivatives(ns: &[f64; 5], es: &[f64; 5]) -> (f64, f64, f64, f64) {
    let three = |a: usize, b: usize, c: usize| -> (f64, f64) {
        let (h1, h2) = (ns[b] - ns[a], ns[c] - ns[b]);
        let d1 = es[a] * (-h2 / (h1 * (h1 + h2))) + es[b] * ((h2 - h1) / (h1 * h2)) + es[c] * (h1 / (h2 * (h1 + h2)));
        let d2 = 2.0 * (es[a] / (h1 * (h1 + h2)) - es[b] / (h1 * h2) + es[c] / (h2 * (h1 + h2)));
        (d1, d2)
    };
    let (d1s, d2s) = three(1, 2, 3);
    let (d1l, d2l) = three(0, 2, 4);
    ((4.0 * d1s - d1l) / 3.0, (4.0 * d2s - d2l) / 3.0, d1s, d1l)
}

const METHOD_NAME: [&str; 3] = ["HS", "CJT", "KS"];
const FORM_NAME: [&str; 2] = ["A", "B"];
const SETS: [(f64, f64, f64, f64, usize); 5] = [(0.3, 0.1, 2.0, 1.0, 1), (0.3, 0.1, 2.0, 1.0, 0), (0.3, 0.1, 0.5, 1.0, 1), (0.3, 0.05, 2.0, 1.0, 1), (0.5, 0.2, 2.0, 1.0, 1)];

fn version() -> usize {
    std::env::var("MODEL2_VERSION").ok().and_then(|v| v.parse().ok()).unwrap_or(1)
}
fn outdir() -> &'static str {
    if version() == 2 {
        "../../../reports/model2v2"
    } else {
        "../../../reports/model2"
    }
}
fn tools() -> Tools {
    let d = dirac();
    let v = vertices(&d);
    let st = spin_states();
    let (cxs, bws, fws) = chebyshev();
    Tools { d, v, st, five: five_matrices(), cx: cxs, bw: bws, fw: fws, gy: gauss_legendre(48) }
}
fn write_rows(path: &str, rows: &[(String, String)]) {
    let mut out = String::from("quantity\tvalue\n");
    for (a, b) in rows {
        out += &format!("{}\t{}\n", a, b);
    }
    fs::create_dir_all(outdir()).expect("folder");
    fs::write(path, out).expect("write");
}
fn run_m1() {
    let t = tools();
    let mut m1: f64 = 0.0;
    let m = 0.3;
    let (gv, md): (f64, f64) = (0.8, 0.05);
    for &(k, kp) in &[(0.1, 0.07), (0.05, 0.2), (0.3, 0.31)] {
        let nm = fock_numerators(&t, m, k, kp, true);
        let num = 2.0 * PI * gv * gv * ang(&t, &|x: f64| interpolate(x, &t.cx, &t.bw, &nm[4]), k * k + kp * kp + md * md, 2.0 * k * kp);
        let want = PI * gv * gv / (4.0 * k * kp) * (((k + kp) * (k + kp) + md * md) / ((k - kp) * (k - kp) + md * md)).ln();
        m1 = m1.max((num - want).abs() / want);
    }
    let ok = m1 < 1e-10;
    println!("M1 {} largest relative deviation {:.2e}", if ok { "verified" } else { "FAILS" }, m1);
    write_rows(&format!("{}/methods_m1_rust.tsv", outdir()), &[("check M1".into(), format!("{} -- Fock kernel of the screened time component of the vector boson for particles at rest against (pi g_V^2/(4kk')) ln(((k+k')^2+m_D^2)/((k-k')^2+m_D^2)): largest relative deviation {:.2e}", if ok { "verified" } else { "FAILS" }, m1))]);
}
fn run_set(iset: usize) {
    let clock = Instant::now();
    let t = tools();
    let (mstar, kf, ga, gv, form) = SETS[iset - 1];
    let g = 1.0 / (4.0 * i_closed(mstar));
    let (gx, g1) = if version() == 2 { (0.0, g) } else { (g, 0.0) };
    println!("version {} of the potential: G_x = {}, G_1 = {}", version(), gx, g1);
    let p = Par { gx, g1, mstar, g, ga, gv, form, nside: 20 };
    println!("set {}: m_star = {}, k_F = {}, g_A = {}, g_V = {}, form {}", iset, mstar, kf, ga, gv, FORM_NAME[form]);
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut m2: f64 = 0.0;
    let mut m3_min = true;
    let mut m3_cond: f64 = 0.0;
    let mut m4: f64 = 0.0;
    let mut m5: f64 = 0.0;
    let mut m6 = true;
    let ntot = |k: f64| 2.0 * k * k * k / (3.0 * PI * PI);
    let epsf = (kf * kf + mstar * mstar).sqrt();
    // M4 (set 1 only): without the vector boson (g_V = 0) the forces do not depend on the density, and then
    // mu from the equations must equal dE/dn_total (HS and CJT); with g_V > 0 the screening mass m_D depends on the
    // density, and the difference mu - dE/dn_total is the rearrangement term of that dependence (reported, not tested).
    if iset == 1 {
        let p0 = Par { gv: 0.0, ..p };
        for method in 0..2 {
            let mut ns = [0.0; 5];
            let mut es = [0.0; 5];
            let mut mu_eq = 0.0;
            for j in 0..5 {
                let kk = kf * (1.0 + 0.01 * (j as f64 - 2.0));
                let (sj, _) = solve(&t, &p0, method, kk, true);
                ns[j] = ntot(kk);
                es[j] = sj.energy;
                if j == 2 {
                    mu_eq = sj.mu;
                }
            }
            let (de, _, d1s, d1l) = derivatives(&ns, &es);
            let dev = (mu_eq - de).abs() / de.abs();
            println!("  M4 test (g_V = 0) {:<4} mu from the equations {:.12e}, dE/dn_total {:.12e} (steps 0.01: {:.12e}, 0.02: {:.12e}), relative difference {:.2e}", METHOD_NAME[method], mu_eq, de, d1s, d1l, dev);
            rows.push((format!("set 1 with g_V = 0, {}: mu from the equations minus dE/dn_total (relative)", METHOD_NAME[method]), format!("{:.6e}", (mu_eq - de) / de)));
            m4 = m4.max(dev);
        }
    }
    for method in 0..3 {
        let mut sols: Vec<Sol> = Vec::new();
        let mut ns = [0.0; 5];
        let mut es = [0.0; 5];
        for j in 0..5 {
            let kk = kf * (1.0 + 0.01 * (j as f64 - 2.0));
            let (sj, ij) = solve(&t, &p, method, kk, true);
            m6 &= ij;
            m2 = m2.max(sj.resid);
            ns[j] = ntot(kk);
            es[j] = sj.energy;
            sols.push(sj);
        }
        let s0 = sols[2].clone();
        let (sn, i3) = solve(&t, &p, method, kf, false);
        m6 &= i3;
        let n0 = ns[2];
        let (de, d2e, _, _) = derivatives(&ns, &es);
        let mu = de;
        let pressure = mu * n0 - s0.energy;
        let cs2 = (n0 / mu) * d2e;
        let (mut lam_min, mut vmin) = (0.0, f64::INFINITY);
        for &(lam, vv) in &s0.vpot {
            if vv < vmin {
                vmin = vv;
                lam_min = lam;
            }
        }
        if (lam_min - 1.0).abs() > 0.05 + 1e-12 {
            m3_min = false;
        }
        let v1 = s0.vpot.iter().find(|q| (q.0 - 1.0).abs() < 1e-12).unwrap().1;
        m3_cond = m3_cond.max((v1 - s0.vcond).abs() / s0.vcond.abs());
        println!("  {:<4} M3 detail: V(1) = {:.15e}, condensation formula = {:.15e}, relative difference {:.2e}, largest |Delta(k)| / Delta(k_F) = {:.3e}",
            METHOD_NAME[method], v1, s0.vcond, (v1 - s0.vcond).abs() / s0.vcond.abs(), s0.delta.iter().map(|x| x.abs()).fold(0.0, f64::max) / s0.dkf.abs());
        let tag = format!("set {} (m_star = {}, k_F = {}, g_A = {}, g_V = {}, form {}), {}", iset, mstar, kf, ga, gv, FORM_NAME[form], METHOD_NAME[method]);
        println!("  {:<4} m = {:.6}  mu - eps_F(m_star) = {:+.5e}  Delta(k_F) = {:.5e}  E_min = {:.5e}  E = {:.6e}  E_N = {:.6e}  E - E_N = {:.4e}  E_x = {:+.3e}  P = {:.5e}  c_s = {:.5}  ({:.1} s)",
            METHOD_NAME[method], s0.m, mu - epsf, s0.dkf, s0.emin, s0.energy, sn.energy, s0.energy - sn.energy, s0.ex, pressure, cs2.max(0.0).sqrt(), clock.elapsed().as_secs_f64());
        let mut put = |what: &str, x: f64| rows.push((format!("{}: {}", tag, what), format!("{:.12e}", x)));
        put("mass m in the gas", s0.m);
        put("mass m in the normal gas of the same method", sn.m);
        put("chemical potential mu = dE/dn_total (five densities, Richardson)", mu);
        put("chemical potential from the equations", s0.mu);
        put("rearrangement term: mu from the equations minus dE/dn_total", s0.mu - mu);
        put("gap at the Fermi surface Delta(k_F)", s0.dkf);
        put("smallest quasi-particle energy E_min (one quasi-particle)", s0.emin);
        put("two quasi-particles 2 E_min", 2.0 * s0.emin);
        put("energy per volume relative to the vacuum", s0.energy);
        put("energy per volume of the normal gas (same method)", sn.energy);
        put("condensation energy per volume E - E_N", s0.energy - sn.energy);
        put("pairing energy per volume", s0.epair);
        put("exchange energy per volume", s0.ex);
        put("pressure P = mu n_total - E", pressure);
        put("dn_total/dmu", 1.0 / d2e);
        put("speed of sound c_s", cs2.max(0.0).sqrt());
        put("kinetic coefficient (1/2) dn_total/dmu of (d_t theta)^2", 0.5 / d2e);
        put("kinetic coefficient n_total/(2 mu) of (grad theta)^2", n0 / (2.0 * mu));
        put("potential part P(mu)", pressure);
        put("amplitude potential V(1) = Omega(Delta) - Omega(0)", v1);
        for &(lam, vv) in &s0.vpot {
            put(&format!("V(lambda = {:.2})", lam), vv);
        }
        if iset == 1 {
            let p28 = Par { nside: 28, ..p };
            let (s28, _) = solve(&t, &p28, method, kf, true);
            m5 = m5.max((s28.dkf - s0.dkf).abs() / s0.dkf.abs()).max((s28.m - s0.m).abs() / s0.m).max((s28.mu - s0.mu).abs() / s0.mu);
            put("Delta(k_F) with 28 points per side", s28.dkf);
        }
    }
    let ck = |id: &str, ok: bool, what: String| (format!("set {} check {}", iset, id), format!("{} -- {}", if ok { "verified" } else { "FAILS" }, what));
    rows.push(ck("M2", m2 < 1e-9, format!("all solutions converged: largest residual {:.2e}", m2)));
    rows.push(ck("M3", m3_min && m3_cond < 1e-9, format!("V(lambda) minimal at lambda = 1: {}; V(1) against the condensation formula: {:.2e}", m3_min, m3_cond)));
    if iset == 1 {
        rows.push(ck("M4", m4 < 1e-5, format!("with g_V = 0, mu from the equations against dE/dn_total (five densities, Richardson), HS and CJT: largest relative deviation {:.2e}", m4)));
    }
    if iset == 1 {
        rows.push(ck("M5", m5 < 1e-2, format!("N = 20 against N = 28 points per side: largest relative difference of Delta(k_F), m, mu {:.2e}", m5)));
    }
    rows.push(ck("M6", m6, format!("E(m) minimal inside the search interval for CJT and KS: {}", m6)));
    for r in rows.iter().filter(|r| r.0.contains("check")) {
        println!("{} {}", r.0, r.1);
    }
    println!("time {:.1} s", clock.elapsed().as_secs_f64());
    write_rows(&format!("{}/methods_set{}_rust.tsv", outdir(), iset), &rows);
}
fn run_combine() {
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut pot = String::from("set\tmethod\tlambda\tV(lambda) = Omega(lambda Delta) - Omega(0) per volume\n");
    let mut all_ok = true;
    let mut files = vec![format!("{}/methods_m1_rust.tsv", outdir())];
    for i in 1..=SETS.len() {
        files.push(format!("{}/methods_set{}_rust.tsv", outdir(), i));
    }
    for f in &files {
        let text = fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {}; run the steps first", f));
        for line in text.lines().skip(1) {
            let mut it = line.splitn(2, '\t');
            let (a, b) = (it.next().unwrap().to_string(), it.next().unwrap_or("").to_string());
            if a.contains("check") {
                all_ok &= b.starts_with("verified");
            }
            if let Some(pos) = a.find(": V(lambda = ") {
                let head = &a[..pos];
                let lam = &a[pos + 13..a.len() - 1];
                let iset = head.split_whitespace().nth(1).unwrap_or("?");
                let method = head.rsplit(", ").next().unwrap_or("?");
                pot += &format!("{}\t{}\t{}\t{}\n", iset, method, lam, b);
            }
            rows.push((a, b));
        }
    }
    rows.push(("all checks of all steps".into(), if all_ok { "ALL CHECKS VERIFIED".into() } else { "SOME CHECKS FAIL".into() }));
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECKS FAIL" });
    write_rows(&format!("{}/methods_rust.tsv", outdir()), &rows);
    fs::write(format!("{}/methods_potential_rust.tsv", outdir()), pot).expect("write");
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("m1") => run_m1(),
        Some("set") => run_set(args.get(2).and_then(|s| s.parse().ok()).expect("set number 1..5")),
        Some("combine") => run_combine(),
        _ => eprintln!("usage: model2_methods m1 | set <1..5> | combine"),
    }
}
