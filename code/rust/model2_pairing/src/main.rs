//! model2_pairing -- PROJECT gq, second model: the pairing of dark spinors in a dense gas, that is, the superfluid.
//!
//! WHY THIS PROGRAM EXISTS
//!   The owner requires a superfluid of pairs of spin zero.  In a gas of dark spinors with a Fermi surface, pairs
//!   form in the channel whose attraction at the Fermi surface is strongest; that channel condenses first when the
//!   gas cools.  This program computes, with the forces of the second model, the critical temperature T_c of every
//!   channel (13 channels: 8 for the pair of one member (+) and one member (-), 5 for two like members), and the
//!   gap at zero temperature in the channel 1S0 of (+)(-).
//!
//! THE SECOND MODEL (every symbol used here is defined here)
//!   Dark spinor Psi: a Dirac spinor (four components, chiral basis) for each of two members (+) and (-); tau_3 =
//!   diag(1,-1) on the members.  gamma^0 = [[0,1],[1,0]], gamma^j = [[0,s_j],[-s_j,0]] (s_j Pauli matrices),
//!   gammaCh = diag(-1,-1,1,1), beta = gamma^0, alpha_j = gamma^0 gamma^j, Sigma_j = gammaCh alpha_j.
//!   Gauge group U(1)_V x U(1)_A, generators T_V = 1 x tau_3/2 and T_A = gammaCh x tau_3/2, couplings g_V, g_A.
//!   Potential V2' = -2 G [S_+ S_- - P_+ P_-], S_pm = psibar_pm psi_pm, P_pm = psibar_pm i gammaCh psi_pm, G > 0.
//!   Momentum cutoff |k| <= k_max = 1 for every dark spinor (the unit of all quantities).
//!   First breaking (vacuum): 1 = 4 G I(m_star), I(m) = (1/(4 pi^2)) [sqrt(1+m^2) - m^2 asinh(1/m)];
//!   f^2 = m_star^2 J(m_star), J(m) = (1/(2 pi^2)) [asinh(1/m) - 1/sqrt(1+m^2)]; the axial boson (the boson of
//!   U(1)_A, which gets its mass by the Higgs mechanism) has the mass M_A = g_A f; the vector boson stays massless.
//!
//! THE GAS.  Equal numbers of (+) and (-) (the gas is neutral under U(1)_V, whose boson is massless), both with the
//!   Fermi momentum k_F; eps_k = sqrt(k^2 + m^2), xi_k = eps_k - mu.  In the normal state mu = eps_F = eps_{k_F}.
//!
//! THE FORCES IN THE GAS (the treatment of this program; what it leaves out is listed below)
//!   The forces of lowest order between two dark spinors, static, as in the two-body program model2_bound:
//!     V2' (contact), the axial boson in form A (unitary gauge) or form B (Feynman-'t Hooft gauge with its would-be
//!     Goldstone boson), the vector boson in Feynman gauge.
//!   One change for the gas: the time component of the massless vector boson is screened (Thomas-Fermi):
//!     g_V^2 zr/p^2  ->  g_V^2 zr/(p^2 + m_D^2),   m_D^2 = g_V^2 k_F eps_F/(2 pi^2)
//!   (m_D^2 = g_V^2 sum over the two members of (1/2)^2 dn/dmu, dn/dmu = k_F eps_F/pi^2 for one member with two spin
//!   states).  Its space components (the current-current part) are not screened at zero frequency.
//!   The vacuum values m_star, f, M_A and G are used; the change of the mass in the gas is computed only as a test
//!   of this (check K5 and the printed m(k_F)/m_star - 1 from 1 = 4 G [I(m) - I_F(m)], I_F(m) = (1/(2 pi^2))
//!   Int_0^k_F k^2/eps_k dk = (1/(4 pi^2)) [k_F sqrt(k_F^2+m^2) - m^2 asinh(k_F/m)], the Pauli blocking of the normal
//!   state).  NOT included: the change of f and M_A in the gas, the screening of the axial boson by the gas, the
//!   frequency dependence of all forces, pairs of antiparticles.
//!
//! THE GAP EQUATION (channel with the functions of the direction Y^(c) of the program model2_bound)
//!   Delta_c(q) = -(1/(2 pi)^3) Int_0^1 k^2 dk sum_c' Ut_cc'(q,k) Delta_c'(k) a(k),
//!   Ut the radial kernel of the program model2_bound (the same forces, with the screening above);
//!   at a temperature T, linearised:  a(k) = tanh(xi_k/(2T))/(2 xi_k);
//!   at T = 0 in the channel 1S0:     a(k) = 1/(2 E_k), E_k = sqrt(xi_k^2 + Delta(k)^2), Delta(k) the physical
//!   gap (the gap of each of the two spin pairings ((+) up, (-) down) and ((+) down, (-) up)).
//!   Like pairs: the boson forces with the opposite sign, no V2', only channels with L + S even (L orbital angular
//!   momentum, S spin); for two identical fermions the antisymmetrised gap equation has this same form.
//!   T_c: with the matrix H (the potential part of the two-body matrix, H_ij = (1/(2 pi)^3) k_i k_j sqrt(w_i w_j)
//!   Ut(k_i, k_j), plus the subtraction terms of the singular part of the vector boson), the linearised equation is
//!   z = M z, M = -A^(1/2) H A^(1/2), A = diag(a(k_i)); T_c is the temperature at which the largest eigenvalue of M
//!   is 1 (it falls when T rises).
//!   T = 0: Delta = -D^-1 H D (Delta/(2E)), D = diag(k_i sqrt(w_i)), solved together with the density equation
//!   n = (1/(2 pi^2)) Int k^2 dk (1 - xi_k/E_k) (one member, two spin states) = k_F^3/(3 pi^2) for mu, by Newton's
//!   method (the mean-field theory of Leggett, valid from weak pairing to tightly bound pairs; mu < m_star means
//!   that the pairs are bound molecules).  A parameter set lies outside the validity of the vacuum forces when the
//!   mass in the gas differs from m_star by more than 5 percent; such sets are marked.
//!   Condensation energy per volume: (1/pi^2) Int k^2 dk [|xi_k| - E_k + Delta^2/(2 E_k)] (both spin pairings).
//!   The first excited states: one quasi-particle costs min_k E_k (the gap of the spectrum); a state of two
//!   quasi-particles (fermion number unchanged) costs at least 2 min_k E_k.
//!
//!   (A first version of the density used 1/pi^2 in place of 1/(2 pi^2); the program then fixed mu at half the
//!   density, mu lay about 0.34 (eps_F - m_star) too low, and the gaps did not belong to the Fermi surface k_F.
//!   Found by the weak-coupling test K3, corrected before any result was used.)
//!
//! GRID.  [0, k_F] and [k_F, 1] each with N Gauss-Legendre points u in (0,1): k = k_F - k_F g(u) and
//!   k = k_F + (1 - k_F) g(u), g(u) = (exp(s u) - 1)/(exp(s) - 1), s = 9 (points dense at k_F).
//!   The singular part of the vector boson at k = q is subtracted as in model2_bound (function (k/q) L(q,k)).
//!
//! CHECKS printed by the program:
//!   K1  the matrix M is symmetric, and lambda(T) falls when T rises wherever it is positive (all channels, all
//!       parameter sets)
//!   K2a convergence: T_c and the gap of 1S0 of (+)(-) with N = 32 and N = 48 points per side agree (relative 2e-2)
//!       for the parameter sets of the convergence table (m_star = 0.3 with g_V = 1 or k_F = 0.1)
//!   K2b with N = 48 points per side 1S0 of (+)(-) still has the highest T_c of the 13 channels in those sets
//!   K3  weak coupling: the kernel of one case (m_star = 0.3, k_F = 0.1, form B, g_A = 0.5, g_V = 0) multiplied by a
//!       factor of at most 1 (version 1: 0.62 to 0.5; version 2: 1 to 0.8; a test of the numerics, not of the model);
//!       where the gap at the Fermi surface is below
//!       2e-3 (eps_F - m_star), Delta(k_F)/T_c lies within 3 percent of pi exp(-gamma_E) = 1.7639 (the ratio of the
//!       theory of Bardeen, Cooper and Schrieffer)
//!   K4  the solution at T = 0 satisfies the gap equation (relative residual below 1e-8) and the density equation
//!       (computed only where T_c lies above the resolution of the grid at the Fermi surface, 3 min_i |xi_i|; below it
//!       T_c is reported as not resolved)
//!   K5  the mass in the gas: I_F(m) by quadrature against its closed form, and m(k_F)/m_star - 1 printed
//! BUILD AND RUN (from code/rust/model2_pairing):  timeout -k 10 360 cargo run --release
//! VERSION 2 OF THE POTENTIAL (argument 2; outputs in reports/model2v2/): V2 = -G_1 [S_+^2 + P_+^2 + S_-^2 + P_-^2]
//!   - 2 G_x [S_+ S_- - P_+ P_-] with G_x = 0 for the forces and G_1 = G: no contact between (+) and (-), the contact
//!   -2 G_1 [<beta>_1 <beta>_2 + <beta i gammaCh>_1 <beta i gammaCh>_2] between like members.
//! OUTPUT (version 1): reports/model2/pairing_rust.tsv, reports/model2/pairing_tc_rust.tsv; for the comparison with the Python
//!   program code/python/model2_pairing.py (12 points per side, m_star = 0.3, k_F = 0.1, g_A = 0.5 and 2, g_V = 0
//!   and 1, both forms): reports/model2/pairing_n12_rust.tsv (largest eigenvalue of M at T = 1e-3 and 1e-5 and T_c of
//!   all 13 channels) and reports/model2/pairing_n12_gap_rust.tsv (the gap at k_F and mu at T = 0 of 1S0 of (+)(-)).
//!   Rust standard library only.
#![allow(dead_code)]

use std::fs;
use std::time::Instant;

include!("../../model2_bound/src/kernel.rs");

include!("gas.rs");

const FORM_NAME: [&str; 2] = ["A", "B"];
fn main() {
    // version of the potential (argument; none = 1), as in the program model2_bound:
    //   1: cross coupling G_x = G, coupling within one member G_1 = 0;  2: G_x = 0, G_1 = G
    let version: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(1);
    assert!(version == 1 || version == 2, "version must be 1 or 2");
    let (fx, f1) = if version == 1 { (1.0, 0.0) } else { (0.0, 1.0) };
    let outdir = if version == 1 { "../../../reports/model2" } else { "../../../reports/model2v2" };
    println!("VERSION {} OF THE POTENTIAL", version);
    let clock = Instant::now();
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut checks: Vec<(String, String, bool)> = Vec::new();
    let d = dirac();
    let v = vertices(&d);
    let st = spin_states();
    let (cxs, bws, fws) = chebyshev();
    let t = Tools { d, v, st, five: five_matrices(), cx: cxs, bw: bws, fw: fws, gy: gauss_legendre(48) };
    let m_list = [0.1, 0.3, 0.5];
    let kf_list = [0.05, 0.1, 0.2, 0.3];
    let ga_list = [0.5, 2.0];
    let gv_list = [0.0, 1.0];
    let mut table = String::from("form\tm_star\tk_F\tg_A\tg_V\tpair\tblock\tT_c\tflag (0 found, 1 below 1e-9, 2 above 1)\n");
    let mut k1_asym: f64 = 0.0;
    let mut k1_mono = true;
    let mut k3: f64 = 0.0;
    let mut k3_n = 0;
    let mut k4: f64 = 0.0;
    let mut k5: f64 = 0.0;
    let mut summary: Vec<String> = Vec::new();
    let mut mass_change: Vec<(f64, f64, f64)> = Vec::new();
    let mut count_1s0_first = [0usize; 2];
    let mut count_none = [0usize; 2];
    let mut count_other = [0usize; 2];
    let mut conv: Vec<(String, f64, f64)> = Vec::new();
    let mut k2b_n = 0;
    let mut k2b_ok = true;
    for &m in &m_list {
        let g = 1.0 / (4.0 * i_closed(m));
        let f = m * j_closed(m).sqrt();
        rows.push((format!("m_star = {}: G", m), format!("{:.12e}", g)));
        rows.push((format!("m_star = {}: f", m), format!("{:.12e}", f)));
        // K5: the mass in the gas (normal state)
        let (xs, ws) = gauss_legendre(200);
        for &kf in &kf_list {
            let epsf = (kf * kf + m * m).sqrt();
            let ifq: f64 = xs
                .iter()
                .zip(ws.iter())
                .map(|(x, w)| {
                    let k = 0.5 * kf * (x + 1.0);
                    0.5 * kf * w * k * k / (k * k + m * m).sqrt()
                })
                .sum::<f64>()
                / (2.0 * PI * PI);
            k5 = k5.max((ifq - ifermi(m, kf)).abs() / ifermi(m, kf));
            let (mut a, mut b) = (1e-9, m);
            for _ in 0..200 {
                let mid = 0.5 * (a + b);
                if 4.0 * g * (i_closed(mid) - ifermi(mid, kf)) > 1.0 {
                    a = mid;
                } else {
                    b = mid;
                }
            }
            let mk = 0.5 * (a + b);
            mass_change.push((m, kf, mk / m - 1.0));
            rows.push((format!("m_star = {}, k_F = {}: m(k_F)/m_star - 1 (normal state)", m, kf), format!("{:.6e}", mk / m - 1.0)));
            rows.push((format!("m_star = {}, k_F = {}: eps_F", m, kf), format!("{:.12e}", epsf)));
            println!("m_star {} k_F {}: eps_F = {:.6}, mass in the gas m(k_F)/m_star - 1 = {:.3e}", m, kf, epsf, mk / m - 1.0);
        }
        let masses: Vec<f64> = ga_list.iter().map(|ga| ga * f).collect();
        for &kf in &kf_list {
            let epsf = (kf * kf + m * m).sqrt();
            for &gv in &gv_list {
                let md = (gv * gv * kf * epsf / (2.0 * PI * PI)).sqrt();
                let gr = gas_grid(&t, m, kf, 32, &masses, md);
                let xis: Vec<f64> = gr.ks.iter().map(|k| (k * k + m * m).sqrt() - epsf).collect();
                // the resolution of the grid at the Fermi surface: a critical temperature below 3 min|xi| is reported but
                // not resolved, and no gap at T = 0 is computed for it
                let t_floor = 3.0 * xis.iter().map(|x| x.abs()).fold(f64::INFINITY, f64::min);
                let conv_set = m == 0.3 && (gv == 1.0 || kf == 0.1);
                let gr48 = if conv_set { Some(gas_grid(&t, m, kf, 48, &masses, md)) } else { None };
                for form in 0..2 {
                    for (ig, &ga) in ga_list.iter().enumerate() {
                        let mut tcs: Vec<(f64, String)> = Vec::new();
                        let mut tc1s0 = 0.0;
                        let mut tc1s0_48 = 0.0;
                        let mut other48: f64 = 0.0;
                        for like in [false, true] {
                            for b in 0..NSB {
                                if like && sb_ls(b) % 2 == 1 {
                                    continue;
                                }
                                let (h, size) = hmatrix(&gr, b, like, fx * g, f1 * g, ga * ga, ig, form, gv * gv);
                                let nch = SB_CH[b].len();
                                let (tc, flag, asym, mono) = critical_temperature(&h, size, nch, &xis);
                                k1_asym = k1_asym.max(asym);
                                k1_mono &= mono;
                                let pname = if like { "like" } else { "(+)(-)" };
                                table += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6e}\t{}\n", FORM_NAME[form], m, kf, ga, gv, pname, SB_NAME[b], tc, flag);
                                if !like && b == 0 {
                                    tc1s0 = tc;
                                }
                                tcs.push((tc, format!("{} {}", pname, SB_NAME[b])));
                                if let Some(g48) = &gr48 {
                                    let xis48: Vec<f64> = g48.ks.iter().map(|k| (k * k + m * m).sqrt() - epsf).collect();
                                    let (h48, s48) = hmatrix(g48, b, like, fx * g, f1 * g, ga * ga, ig, form, gv * gv);
                                    let (tc48, _, _, _) = critical_temperature(&h48, s48, nch, &xis48);
                                    if !like && b == 0 {
                                        conv.push((format!("T_c form {} m_star {} k_F {} g_A {} g_V {} (+)(-) 1S0", FORM_NAME[form], m, kf, ga, gv), tc, tc48));
                                        tc1s0_48 = tc48;
                                    } else {
                                        other48 = other48.max(tc48);
                                    }
                                }
                            }
                        }
                        tcs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
                        if gr48.is_some() {
                            k2b_n += 1;
                            if !(tc1s0_48 > other48) {
                                k2b_ok = false;
                            }
                        }
                        let tag = format!("form {}, m_star = {}, k_F = {}, g_A = {}, g_V = {}", FORM_NAME[form], m, kf, ga, gv);
                        let dm = mass_change.iter().find(|z| z.0 == m && z.1 == kf).unwrap().2;
                        let valid = dm.abs() <= 0.05;
                        rows.push((format!("{}: within the validity of the vacuum forces (|m(k_F)/m_star - 1| <= 0.05; 1 = yes)", tag), format!("{}", if valid { 1 } else { 0 })));
                        let outcome = if tcs[0].0 == 0.0 {
                            count_none[form] += 1;
                            "no channel pairs above T = 1e-9".to_string()
                        } else if tcs[0].1 == "(+)(-) 1S0" {
                            count_1s0_first[form] += 1;
                            format!("1S0 of (+)(-) has the highest T_c = {:.4e} = {:.4e} eps_F; next {} at {:.4e}", tcs[0].0, tcs[0].0 / epsf, tcs[1].1, tcs[1].0)
                        } else {
                            count_other[form] += 1;
                            format!("{} has the highest T_c = {:.4e}; 1S0 of (+)(-) has {:.4e}", tcs[0].1, tcs[0].0, tc1s0)
                        };
                        rows.push((format!("{}: T_c of 1S0 of (+)(-)", tag), format!("{:.12e}", tc1s0)));
                        rows.push((format!("{}: highest T_c of all other channels", tag), format!("{:.12e}", tcs.iter().find(|x| x.1 != "(+)(-) 1S0").unwrap().0)));
                        if tc1s0 > 0.0 && tc1s0 < t_floor {
                            rows.push((format!("{}: T_c of 1S0 below the resolution of the grid 3 min|xi| (1 = yes)", tag), "1".into()));
                            summary.push(format!("{}{}: {}; T_c below the resolution of the grid ({:.3e}); no gap at T = 0 computed", if valid { "" } else { "[outside validity] " }, tag, outcome, t_floor));
                        } else if tc1s0 > 0.0 {
                            let (h, _) = hmatrix(&gr, 0, false, fx * g, f1 * g, ga * ga, ig, form, gv * gv);
                            let shape = leading_shape(&gr, &h, &xis, tc1s0, kf);
                            let start: Vec<f64> = shape.iter().map(|x| 1.76 * tc1s0 * x).collect();
                            let epsv: Vec<f64> = gr.ks.iter().map(|k| (k * k + m * m).sqrt()).collect();
                            let (delta, mu, res, dens) = gap_zero(&gr, &h, &epsv, epsf, kf, &start, 1.0);
                            k4 = k4.max(res).max(dens);
                            let df = gap_at_kf(&gr, &delta, kf);
                            let mut emin = f64::INFINITY;
                            let mut econd = 0.0;
                            for i in 0..gr.n {
                                let xi = (gr.ks[i] * gr.ks[i] + m * m).sqrt() - mu;
                                let e = (xi * xi + delta[i] * delta[i]).sqrt();
                                emin = emin.min(e);
                                econd += gr.wk[i] * gr.ks[i] * gr.ks[i] * (xi.abs() - e + delta[i] * delta[i] / (2.0 * e));
                            }
                            econd /= PI * PI;
                            let ratio = df / tc1s0;
                            rows.push((format!("{}: gap at the Fermi surface at T = 0, 1S0 of (+)(-)", tag), format!("{:.12e}", df)));
                            rows.push((format!("{}: gap divided by eps_F", tag), format!("{:.12e}", df / epsf)));
                            rows.push((format!("{}: smallest quasi-particle energy min E_k", tag), format!("{:.12e}", emin)));
                            rows.push((format!("{}: mu - eps_F at T = 0", tag), format!("{:.12e}", mu - epsf)));
                            rows.push((format!("{}: condensation energy per volume", tag), format!("{:.12e}", econd)));
                            rows.push((format!("{}: gap/T_c", tag), format!("{:.12e}", ratio)));
                            summary.push(format!("{}{}: {}; T=0: Delta(k_F) = {:.4e} ({:.4e} eps_F), mu - m_star = {:.4e}, min E = {:.4e}, Delta/T_c = {:.4}, condensation energy {:.4e}", if valid { "" } else { "[outside validity] " }, tag, outcome, df, df / epsf, mu - m, emin, ratio, econd));
                            rows.push((format!("{}: mu - m_star at T = 0", tag), format!("{:.12e}", mu - m)));
                            if let Some(g48) = &gr48 {
                                let (h48, _) = hmatrix(g48, 0, false, fx * g, f1 * g, ga * ga, ig, form, gv * gv);
                                let xis48: Vec<f64> = g48.ks.iter().map(|k| (k * k + m * m).sqrt() - epsf).collect();
                                let shape48 = leading_shape(g48, &h48, &xis48, tc1s0, kf);
                                let start48: Vec<f64> = shape48.iter().map(|x| 1.76 * tc1s0 * x).collect();
                                let eps48: Vec<f64> = g48.ks.iter().map(|k| (k * k + m * m).sqrt()).collect();
                                let (d48, _, _, _) = gap_zero(g48, &h48, &eps48, epsf, kf, &start48, 1.0);
                                let df48 = gap_at_kf(g48, &d48, kf);
                                conv.push((format!("gap form {} m_star {} k_F {} g_A {} g_V {} 1S0", FORM_NAME[form], m, kf, ga, gv), df, df48));
                            }
                        } else {
                            summary.push(format!("{}{}: {}", if valid { "" } else { "[outside validity] " }, tag, outcome));
                        }
                    }
                }
            }
        }
        println!("m_star = {} done ({:.1} s)", m, clock.elapsed().as_secs_f64());
    }
    // ---------------- 12 points per side, for the comparison with the Python program code/python/model2_pairing.py
    let mut n12 = String::from("form\tm_star\tk_F\tg_A\tg_V\tpair\tblock\tlambda_max(T=1e-3)\tlambda_max(T=1e-5)\tT_c\n");
    let mut n12gap = String::from("form\tm_star\tk_F\tg_A\tg_V\tDelta(k_F) at T = 0\tmu at T = 0\n");
    {
        let m: f64 = 0.3;
        let kf: f64 = 0.1;
        let epsf = (kf * kf + m * m).sqrt();
        let g = 1.0 / (4.0 * i_closed(m));
        let f = m * j_closed(m).sqrt();
        let gas = [0.5, 2.0];
        let masses: Vec<f64> = gas.iter().map(|ga| ga * f).collect();
        for &gv in &[0.0, 1.0] {
            let md = (gv * gv * kf * epsf / (2.0 * PI * PI)).sqrt();
            let gr = gas_grid(&t, m, kf, 12, &masses, md);
            let xis: Vec<f64> = gr.ks.iter().map(|k| (k * k + m * m).sqrt() - epsf).collect();
            for form in 0..2 {
                for (ig, &ga) in gas.iter().enumerate() {
                    for like in [false, true] {
                        for b in 0..NSB {
                            if like && sb_ls(b) % 2 == 1 {
                                continue;
                            }
                            let (h, size) = hmatrix(&gr, b, like, fx * g, f1 * g, ga * ga, ig, form, gv * gv);
                            let nch = SB_CH[b].len();
                            let (l3, _) = lambda_t(&h, size, nch, &xis, 1e-3);
                            let (l5, _) = lambda_t(&h, size, nch, &xis, 1e-5);
                            let (tc, _, _, _) = critical_temperature(&h, size, nch, &xis);
                            n12 += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.15e}\t{:.15e}\t{:.15e}\n", FORM_NAME[form], m, kf, ga, gv, if like { "like" } else { "(+)(-)" }, SB_NAME[b], l3, l5, tc);
                            if !like && b == 0 && tc > 0.0 {
                                let shape = leading_shape(&gr, &h, &xis, tc, kf);
                                let start: Vec<f64> = shape.iter().map(|x| 1.76 * tc * x).collect();
                                let epsv: Vec<f64> = gr.ks.iter().map(|k| (k * k + m * m).sqrt()).collect();
                                let (delta, mu, _, _) = gap_zero(&gr, &h, &epsv, epsf, kf, &start, 1.0);
                                n12gap += &format!("{}\t{}\t{}\t{}\t{}\t{:.15e}\t{:.15e}\n", FORM_NAME[form], m, kf, ga, gv, gap_at_kf(&gr, &delta, kf), mu);
                            }
                        }
                    }
                }
            }
        }
    }
    checks.push(("K1".into(), format!("M is symmetric (largest asymmetry {:.2e}) and lambda(T) falls with T in every channel and parameter set: {}", k1_asym, k1_mono), k1_asym < 1e-12 && k1_mono));
    let mut k2: f64 = 0.0;
    let mut k2_where = String::new();
    for (label, a, b) in &conv {
        let dev = if *a == 0.0 && *b == 0.0 { 0.0 } else { (a - b).abs() / a.abs().max(b.abs()) };
        if dev > k2 {
            k2 = dev;
            k2_where = format!("{}: {:.6e} against {:.6e}", label, a, b);
        }
    }
    checks.push(("K2a".into(), format!("T_c and the gap at T = 0 of 1S0 of (+)(-), N = 32 against N = 48 points per side ({} values): largest relative difference {:.2e} ({})", conv.len(), k2, k2_where), k2 < 2e-2));
    checks.push(("K2b".into(), format!("with N = 48 points per side the 1S0 of (+)(-) still has the highest T_c of all 13 channels in all {} parameter sets of the convergence table: {}", k2b_n, k2b_ok), k2b_ok && k2b_n > 0));
    // K3: the weak-coupling test.  The kernel of 1S0 of (+)(-) for m_star = 0.3, k_F = 0.1, form B, g_A = 0.5, g_V = 0
    // is multiplied by a factor s < 1 (a test of the numerics only, not the model) until the gap is small.
    {
        let m: f64 = 0.3;
        let kf: f64 = 0.1;
        let epsf = (kf * kf + m * m).sqrt();
        let f = m * j_closed(m).sqrt();
        let g = 1.0 / (4.0 * i_closed(m));
        let gr = gas_grid(&t, m, kf, 48, &[0.5 * f], 0.0);
        let xis: Vec<f64> = gr.ks.iter().map(|k| (k * k + m * m).sqrt() - epsf).collect();
        let (h, size) = hmatrix(&gr, 0, false, fx * g, f1 * g, 0.25, 0, 1, 0.0);
        // the factors on the kernel: version 1 as in its first run; version 2 (weaker kernel of 1S0) from 1 down
        let factors: &[f64] = if version == 1 { &[0.62, 0.58, 0.55, 0.52, 0.5] } else { &[1.0, 0.95, 0.9, 0.85, 0.8] };
        for &sc in factors {
            let hs: Vec<f64> = h.iter().map(|x| sc * x).collect();
            let (tc, flag, _, _) = critical_temperature(&hs, size, 1, &xis);
            if flag != 0 {
                continue;
            }
            let hs2: Vec<f64> = h.iter().map(|x| sc * x).collect();
            let shape = leading_shape(&gr, &hs2, &xis, tc, kf);
            let start: Vec<f64> = shape.iter().map(|x| 1.76 * tc * x).collect();
            let epsv: Vec<f64> = gr.ks.iter().map(|k| (k * k + m * m).sqrt()).collect();
            let (delta, _mu, res, dn) = gap_zero(&gr, &h, &epsv, epsf, kf, &start, sc);
            let df = gap_at_kf(&gr, &delta, kf);
            let ratio = df / tc;
            println!("K3 test: factor {} on the kernel: T_c = {:.4e}, Delta(k_F) = {:.4e} = {:.3e} (eps_F - m_star), Delta/T_c = {:.4}, residuals {:.1e} {:.1e}", sc, tc, df, df / (epsf - m), ratio, res, dn);
            rows.push((format!("weak-coupling test, factor {}: T_c", sc), format!("{:.12e}", tc)));
            rows.push((format!("weak-coupling test, factor {}: Delta(k_F)", sc), format!("{:.12e}", df)));
            if df < 2e-3 * (epsf - m) && df > 0.0 {
                k3 = k3.max((ratio - PI * (-0.5772156649015329_f64).exp()).abs() / 1.7639);
                k3_n += 1;
            }
        }
    }
    checks.push(("K3".into(), format!("weak coupling (kernel of one case multiplied by a factor below 1): in {} cases with Delta(k_F) < 2e-3 (eps_F - m_star), Delta(k_F)/T_c against pi exp(-gamma_E) = 1.7639: largest relative deviation {:.2e}", k3_n, k3), k3_n > 0 && k3 < 0.03));
    checks.push(("K4".into(), format!("the solutions at T = 0 satisfy the gap and density equations: largest relative residual {:.2e}", k4), k4 < 1e-8));
    checks.push(("K5".into(), format!("I_F(m) by quadrature against its closed form: largest relative deviation {:.2e}", k5), k5 < 1e-12));
    println!();
    for s in &summary {
        println!("{}", s);
    }
    println!();
    for form in 0..2 {
        let total = count_1s0_first[form] + count_none[form] + count_other[form];
        println!("form {}: of {} parameter sets, 1S0 of (+)(-) has the highest T_c in {}, no channel pairs above 1e-9 in {}, another channel highest in {}", FORM_NAME[form], total, count_1s0_first[form], count_none[form], count_other[form]);
        rows.push((format!("form {}: parameter sets with 1S0 of (+)(-) highest", FORM_NAME[form]), format!("{}", count_1s0_first[form])));
        rows.push((format!("form {}: parameter sets with no pairing above 1e-9", FORM_NAME[form]), format!("{}", count_none[form])));
        rows.push((format!("form {}: parameter sets with another channel highest", FORM_NAME[form]), format!("{}", count_other[form])));
    }
    println!();
    let mut all_ok = true;
    for (id, what, ok) in &checks {
        println!("{:<4} {:<9} {}", id, if *ok { "verified" } else { "FAILS" }, what);
        all_ok &= *ok;
        rows.push((format!("check {}", id), format!("{} -- {}", if *ok { "verified" } else { "FAILS" }, what)));
    }
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECKS FAIL" });
    println!("time {:.1} s", clock.elapsed().as_secs_f64());
    let mut out = String::from("quantity\tvalue\n");
    for (a, b) in &rows {
        out += &format!("{}\t{}\n", a, b);
    }
    fs::create_dir_all(outdir).expect("folder");
    fs::write(format!("{}/pairing_rust.tsv", outdir), out).expect("write");
    fs::write(format!("{}/pairing_tc_rust.tsv", outdir), table).expect("write");
    fs::write(format!("{}/pairing_n12_rust.tsv", outdir), n12).expect("write");
    fs::write(format!("{}/pairing_n12_gap_rust.tsv", outdir), n12gap).expect("write");
}
