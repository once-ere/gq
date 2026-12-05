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
//!       factor below 1 (a test of the numerics, not of the model); where the gap at the Fermi surface is below
//!       2e-3 (eps_F - m_star), Delta(k_F)/T_c lies within 3 percent of pi exp(-gamma_E) = 1.7639 (the ratio of the
//!       theory of Bardeen, Cooper and Schrieffer)
//!   K4  the solution at T = 0 satisfies the gap equation (relative residual below 1e-8) and the density equation
//!   K5  the mass in the gas: I_F(m) by quadrature against its closed form, and m(k_F)/m_star - 1 printed
//! BUILD AND RUN (from code/rust/model2_pairing):  timeout -k 10 360 cargo run --release
//! OUTPUT: reports/model2/pairing_rust.tsv, reports/model2/pairing_tc_rust.tsv; for the comparison with the Python
//!   program code/python/model2_pairing.py (12 points per side, m_star = 0.3, k_F = 0.1, g_A = 0.5 and 2, g_V = 0
//!   and 1, both forms): reports/model2/pairing_n12_rust.tsv (largest eigenvalue of M at T = 1e-3 and 1e-5 and T_c of
//!   all 13 channels) and reports/model2/pairing_n12_gap_rust.tsv (the gap at k_F and mu at T = 0 of 1S0 of (+)(-)).
//!   Rust standard library only.
#![allow(dead_code)]

use std::fs;
use std::time::Instant;

include!("../../model2_bound/src/kernel.rs");

/// kernel pieces in the gas for one pair of grid momenta (q = k_i, k = k_j, i <= j) and every channel pair
struct PKm {
    contact: [f64; NCP],
    heavy: Vec<[[f64; NCP]; 2]>, // for every M_A: forms A and B (times g_A^2)
    vt: [f64; NCP],              // Int dx N_zr/(q^2+k^2+m_D^2-2qkx)            (times g_V^2)
    vs: [f64; NCP],              // Int dx (N_zc - N_zr)/(q^2+k^2-2qkx), q != k   (times g_V^2)
    n1s: [f64; NCP],             // (N_zc - N_zr) at x = 1, q = k
    lims: [f64; NCP],            // (1/2) Int dx [(N_zc-N_zr)(x) - (N_zc-N_zr)(1)]/(1-x), q = k
}
fn kernel_gas(t: &Tools, m: f64, q: f64, k: f64, masses: &[f64], md: f64, diag: bool) -> PKm {
    let (n, _) = numerators(t, m, q, k, None, -0.25, true, false);
    let mut pk = PKm { contact: [0.0; NCP], heavy: vec![[[0.0; NCP]; 2]; masses.len()], vt: [0.0; NCP], vs: [0.0; NCP], n1s: [0.0; NCP], lims: [0.0; NCP] };
    for cp in 0..NCP {
        let mut c = 0.0;
        for s in 0..MX {
            c += t.fw[s] * n[cp][2][s];
        }
        pk.contact[cp] = c;
        let nzr = n[cp][5];
        let mut ntr = [0.0; MX];
        for s in 0..MX {
            ntr[s] = n[cp][3][s] - n[cp][5][s];
        }
        if md > 0.0 {
            pk.vt[cp] = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &nzr), q * q + k * k + md * md, 2.0 * q * k);
        }
        if diag {
            let n1 = interpolate(1.0, &t.cx, &t.bw, &ntr);
            pk.n1s[cp] = n1;
            let mut l = 0.0;
            for s in 0..MX {
                l += t.fw[s] * (ntr[s] - n1) / (1.0 - t.cx[s]);
            }
            pk.lims[cp] = 0.5 * l;
        } else {
            pk.vs[cp] = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &ntr), q * q + k * k, 2.0 * q * k);
        }
        let (na, nb, ng) = (n[cp][0], n[cp][1], n[cp][4]);
        for (ig, &mm) in masses.iter().enumerate() {
            pk.heavy[ig][0][cp] = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &na) - interpolate(x, &t.cx, &t.bw, &nb) / (mm * mm), q * q + k * k + mm * mm, 2.0 * q * k);
            pk.heavy[ig][1][cp] = ang(t, &|x: f64| interpolate(x, &t.cx, &t.bw, &na) - 4.0 * m * m * interpolate(x, &t.cx, &t.bw, &ng) / (mm * mm), q * q + k * k + mm * mm, 2.0 * q * k);
        }
    }
    pk
}
struct GasGrid {
    n: usize,
    ks: Vec<f64>,
    wk: Vec<f64>,
    sl: Vec<f64>,
    pk: Vec<PKm>,
}
fn gas_grid(t: &Tools, m: f64, kf: f64, nside: usize, masses: &[f64], md: f64) -> GasGrid {
    let (xs, ws) = gauss_legendre(nside);
    let s: f64 = 9.0;
    let den = s.exp_m1();
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for (x, w) in xs.iter().zip(ws.iter()) {
        let u = 0.5 * (x + 1.0);
        let g = (s * u).exp_m1() / den;
        let dg = s * (s * u).exp() / den;
        pts.push((kf - kf * g, 0.5 * w * kf * dg));
        pts.push((kf + (1.0 - kf) * g, 0.5 * w * (1.0 - kf) * dg));
    }
    pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let ks: Vec<f64> = pts.iter().map(|p| p.0).collect();
    let wk: Vec<f64> = pts.iter().map(|p| p.1).collect();
    let n = ks.len();
    let mut sl = vec![0.0; n];
    for i in 0..n {
        let mut sum = 0.0;
        for j in 0..n {
            if j != i {
                sum += wk[j] * (ks[j] / ks[i]) * lfun(ks[i], ks[j]);
            }
        }
        sl[i] = sum - sub_integral(ks[i]);
    }
    let mut pk = Vec::with_capacity(n * (n + 1) / 2);
    for i in 0..n {
        for j in i..n {
            pk.push(kernel_gas(t, m, ks[i], ks[j], masses, md, i == j));
        }
    }
    GasGrid { n, ks, wk, sl, pk }
}
/// the potential matrix H of block b (no kinetic term), chi-form, with the subtraction terms on the diagonal
fn hmatrix(gr: &GasGrid, b: usize, like: bool, g: f64, ga2: f64, ig: usize, form: usize, gv2: f64) -> (Vec<f64>, usize) {
    let j = SB_J[b];
    let chs = SB_CH[b];
    let nch = chs.len();
    let size = gr.n * nch;
    let mut h = vec![0.0; size * size];
    let pref0 = 1.0 / (2.0 * PI).powi(3);
    let sgn = if like { -1.0 } else { 1.0 };
    let gg = if like { 0.0 } else { g };
    for i in 0..gr.n {
        for jj in i..gr.n {
            let p = &gr.pk[pidx(gr.n, i, jj)];
            let pref = pref0 * gr.ks[i] * gr.ks[jj] * (gr.wk[i] * gr.wk[jj]).sqrt();
            for (a, &cb) in chs.iter().enumerate() {
                for (bb, &ck) in chs.iter().enumerate() {
                    let cp = OFF[j] + cb * NCH[j] + ck;
                    let mut u = pref * (gg * p.contact[cp] + sgn * ga2 * p.heavy[ig][form][cp] + sgn * gv2 * p.vt[cp]);
                    if jj != i {
                        u += pref * sgn * gv2 * p.vs[cp];
                    } else {
                        u += pref0 * sgn * gv2 * (gr.wk[i] * p.lims[cp] - p.n1s[cp] * gr.sl[i]);
                    }
                    h[(i * nch + a) * size + (jj * nch + bb)] = u;
                    if jj > i {
                        h[(jj * nch + bb) * size + (i * nch + a)] = u;
                    }
                }
            }
        }
    }
    (h, size)
}
fn afun(xi: f64, temp: f64) -> f64 {
    if xi.abs() < 1e-14 * temp {
        1.0 / (4.0 * temp)
    } else {
        (xi / (2.0 * temp)).tanh() / (2.0 * xi)
    }
}
/// largest eigenvalue of M(T) = -A^(1/2) H A^(1/2), and the largest asymmetry of M
fn lambda_t(h: &[f64], size: usize, nch: usize, xis: &[f64], temp: f64) -> (f64, f64) {
    let sa: Vec<f64> = (0..size).map(|r| afun(xis[r / nch], temp).sqrt()).collect();
    let mut mm = vec![0.0; size * size];
    for r in 0..size {
        for c in 0..size {
            mm[r * size + c] = -sa[r] * h[r * size + c] * sa[c];
        }
    }
    let mut asym: f64 = 0.0;
    for r in 0..size {
        for c in (r + 1)..size {
            asym = asym.max((mm[r * size + c] - mm[c * size + r]).abs());
        }
    }
    let ev = eigenvalues(&mm, size);
    (ev[size - 1], asym)
}
/// T_c by bisection in ln T on (1e-9, 1); returns (T_c, flag) with flag 0: found, 1: below 1e-9, 2: above 1;
/// also the largest asymmetry and whether lambda fell monotonically on a coarse scan
fn critical_temperature(h: &[f64], size: usize, nch: usize, xis: &[f64]) -> (f64, usize, f64, bool) {
    let (lo_t, hi_t) = (1e-9_f64, 1.0_f64);
    let (l_lo, a1) = lambda_t(h, size, nch, xis, lo_t);
    let (l_hi, a2) = lambda_t(h, size, nch, xis, hi_t);
    let mut asym = a1.max(a2);
    let mut mono = true;
    let mut prev = l_lo;
    for e in [-7.0, -5.0, -3.0, -1.0] {
        let (l, a) = lambda_t(h, size, nch, xis, 10f64.powf(e));
        asym = asym.max(a);
        // lambda falls with T wherever it is positive (an attractive channel); in a purely repulsive channel the
        // largest eigenvalue is negative and rises toward zero with T, which is not a fault
        if prev > 0.0 && l > prev + 1e-12 * (1.0 + prev.abs()) {
            mono = false;
        }
        prev = l;
    }
    if l_hi >= 1.0 {
        return (hi_t, 2, asym, mono);
    }
    if l_lo < 1.0 {
        return (0.0, 1, asym, mono);
    }
    let (mut a, mut b) = (lo_t.ln(), hi_t.ln());
    for _ in 0..40 {
        let mid = 0.5 * (a + b);
        let (l, _) = lambda_t(h, size, nch, xis, mid.exp());
        if l >= 1.0 {
            a = mid;
        } else {
            b = mid;
        }
        if b - a < 1e-6 {
            break;
        }
    }
    ((0.5 * (a + b)).exp(), 0, asym, mono)
}
/// The shape of the gap that appears at T_c (single channel): the eigenvector z of M(T_c) for its largest eigenvalue,
/// turned into Delta = D^-1 A^-1/2 z, normalised so that Delta = 1 at the grid point nearest to k_F.
fn leading_shape(gr: &GasGrid, h: &[f64], xis: &[f64], tc: f64, kf: f64) -> Vec<f64> {
    let n = gr.n;
    let sa: Vec<f64> = (0..n).map(|r| afun(xis[r], tc).sqrt()).collect();
    let mut mm = vec![0.0; n * n];
    for r in 0..n {
        for c in 0..n {
            mm[r * n + c] = -sa[r] * h[r * n + c] * sa[c];
        }
    }
    let ev = eigenvalues(&mm, n);
    let lmax = ev[n - 1];
    // inverse iteration on -(M) near -lmax: eigenvector of M for lmax
    let neg: Vec<f64> = mm.iter().map(|x| -x).collect();
    let z = eigenvector(&neg, n, -lmax);
    let mut delta: Vec<f64> = (0..n).map(|i| z[i] / (sa[i] * gr.ks[i] * gr.wk[i].sqrt())).collect();
    let mut i_f = 0;
    for i in 0..n {
        if (gr.ks[i] - kf).abs() < (gr.ks[i_f] - kf).abs() {
            i_f = i;
        }
    }
    let norm = delta[i_f];
    for x in delta.iter_mut() {
        *x /= norm;
    }
    delta
}
/// Solve the linear system a x = b (n x n, row by row) by elimination with partial pivoting.
fn solve_linear(a: &mut Vec<f64>, b: &mut Vec<f64>, n: usize) -> Vec<f64> {
    for i in 0..n {
        let mut piv = i;
        for r in (i + 1)..n {
            if a[r * n + i].abs() > a[piv * n + i].abs() {
                piv = r;
            }
        }
        if piv != i {
            for l in 0..n {
                a.swap(i * n + l, piv * n + l);
            }
            b.swap(i, piv);
        }
        let d = a[i * n + i];
        for r in (i + 1)..n {
            let f = a[r * n + i] / d;
            if f != 0.0 {
                for l in i..n {
                    a[r * n + l] -= f * a[i * n + l];
                }
                b[r] -= f * b[i];
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum = b[i];
        for l in (i + 1)..n {
            sum -= a[i * n + l] * x[l];
        }
        x[i] = sum / a[i * n + i];
    }
    x
}
/// The gap at T = 0 in the channel 1S0 (single channel) with mu fixed by the density, by Newton's method on the
/// n + 1 equations  R_i = Delta_i + sum_j B_ij g_j = 0  (B = D^-1 H D, g_j = Delta_j/(2 E_j)) and
/// R_n = (density(mu, Delta) - k_F^3/(3 pi^2))/(k_F^3/(3 pi^2)) = 0, with a backtracking line search; the start is
/// the given Delta (the shape that appears at T_c, scaled to 1.76 T_c at k_F) and mu = eps_F.
/// `scale` multiplies H (1 for the model; smaller values only in the weak-coupling test K3).
/// Returns (Delta on the grid, mu, largest relative residual of the gap equation, relative error of the density).
fn gap_zero(gr: &GasGrid, h: &[f64], m: f64, kf: f64, start: &[f64], scale: f64) -> (Vec<f64>, f64, f64, f64) {
    let n = gr.n;
    let dd: Vec<f64> = (0..n).map(|i| gr.ks[i] * gr.wk[i].sqrt()).collect();
    let eps: Vec<f64> = gr.ks.iter().map(|k| (k * k + m * m).sqrt()).collect();
    let bmat: Vec<f64> = (0..n * n).map(|idx| scale * h[idx] * dd[idx % n] / dd[idx / n]).collect();
    let nwant = kf * kf * kf / (3.0 * PI * PI);
    let dens = |delta: &[f64], mu: f64| -> f64 {
        let mut s = 0.0;
        for j in 0..n {
            let xi = eps[j] - mu;
            let e = (xi * xi + delta[j] * delta[j]).sqrt();
            s += gr.wk[j] * gr.ks[j] * gr.ks[j] * (1.0 - xi / e);
        }
        s / (2.0 * PI * PI)
    };
    let resid = |delta: &[f64], mu: f64| -> Vec<f64> {
        let g: Vec<f64> = (0..n).map(|j| { let xi = eps[j] - mu; delta[j] / (2.0 * (xi * xi + delta[j] * delta[j]).sqrt()) }).collect();
        let mut r: Vec<f64> = (0..n).map(|i| delta[i] + (0..n).map(|j| bmat[i * n + j] * g[j]).sum::<f64>()).collect();
        r.push((dens(delta, mu) - nwant) / nwant);
        r
    };
    let norm = |r: &[f64], delta: &[f64]| -> f64 {
        let big = delta.iter().map(|x| x.abs()).fold(1e-300, f64::max);
        let a = r[..n].iter().map(|x| x.abs()).fold(0.0, f64::max) / big;
        a.max(r[n].abs())
    };
    let mut mu = (kf * kf + m * m).sqrt();
    let mut delta: Vec<f64> = start.to_vec();
    let mut r = resid(&delta, mu);
    for _ in 0..100 {
        let cur = norm(&r, &delta);
        if cur < 1e-12 {
            break;
        }
        // Jacobian
        let nn = n + 1;
        let mut jac = vec![0.0; nn * nn];
        let mut dg = vec![0.0; n];
        let mut dgmu = vec![0.0; n];
        for j in 0..n {
            let xi = eps[j] - mu;
            let e = (xi * xi + delta[j] * delta[j]).sqrt();
            dg[j] = xi * xi / (2.0 * e * e * e);
            dgmu[j] = delta[j] * xi / (2.0 * e * e * e);
        }
        for i in 0..n {
            for j in 0..n {
                jac[i * nn + j] = bmat[i * n + j] * dg[j] + if i == j { 1.0 } else { 0.0 };
            }
            jac[i * nn + n] = (0..n).map(|j| bmat[i * n + j] * dgmu[j]).sum::<f64>();
        }
        let mut dmu = 0.0;
        for j in 0..n {
            let xi = eps[j] - mu;
            let e = (xi * xi + delta[j] * delta[j]).sqrt();
            let w = gr.wk[j] * gr.ks[j] * gr.ks[j] / (2.0 * PI * PI * nwant);
            jac[n * nn + j] = w * xi * delta[j] / (e * e * e);
            dmu += w * delta[j] * delta[j] / (e * e * e);
        }
        jac[n * nn + n] = dmu;
        let mut rhs: Vec<f64> = r.iter().map(|x| -x).collect();
        let step = solve_linear(&mut jac, &mut rhs, nn);
        let mut tstep = 1.0;
        let mut accepted = false;
        for _ in 0..40 {
            let trial: Vec<f64> = (0..n).map(|i| delta[i] + tstep * step[i]).collect();
            let mut tmu = mu + tstep * step[n];
            if !tmu.is_finite() {
                tmu = mu;
            }
            let rt = resid(&trial, tmu);
            if norm(&rt, &trial) < (1.0 - 1e-4 * tstep) * cur {
                delta = trial;
                mu = tmu;
                r = rt;
                accepted = true;
                break;
            }
            tstep *= 0.5;
        }
        if !accepted {
            break;
        }
    }
    let rr = resid(&delta, mu);
    let big = delta.iter().map(|x| x.abs()).fold(1e-300, f64::max);
    let res = rr[..n].iter().map(|x| x.abs()).fold(0.0, f64::max) / big;
    (delta, mu, res, rr[n].abs())
}
fn ifermi(m: f64, kf: f64) -> f64 {
    (kf * (kf * kf + m * m).sqrt() - m * m * (kf / m).asinh()) / (4.0 * PI * PI)
}
/// the gap at k_F by linear interpolation between the two grid points around k_F
fn gap_at_kf(gr: &GasGrid, delta: &[f64], kf: f64) -> f64 {
    let mut i_f = 0;
    for i in 0..gr.n {
        if gr.ks[i] < kf {
            i_f = i;
        }
    }
    let (k0, k1) = (gr.ks[i_f], gr.ks[i_f + 1]);
    delta[i_f] + (delta[i_f + 1] - delta[i_f]) * (kf - k0) / (k1 - k0)
}

const FORM_NAME: [&str; 2] = ["A", "B"];
fn main() {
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
                                let (h, size) = hmatrix(&gr, b, like, g, ga * ga, ig, form, gv * gv);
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
                                    let (h48, s48) = hmatrix(g48, b, like, g, ga * ga, ig, form, gv * gv);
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
                        if tc1s0 > 0.0 {
                            let (h, _) = hmatrix(&gr, 0, false, g, ga * ga, ig, form, gv * gv);
                            let shape = leading_shape(&gr, &h, &xis, tc1s0, kf);
                            let start: Vec<f64> = shape.iter().map(|x| 1.76 * tc1s0 * x).collect();
                            let (delta, mu, res, dens) = gap_zero(&gr, &h, m, kf, &start, 1.0);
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
                                let (h48, _) = hmatrix(g48, 0, false, g, ga * ga, ig, form, gv * gv);
                                let xis48: Vec<f64> = g48.ks.iter().map(|k| (k * k + m * m).sqrt() - epsf).collect();
                                let shape48 = leading_shape(g48, &h48, &xis48, tc1s0, kf);
                                let start48: Vec<f64> = shape48.iter().map(|x| 1.76 * tc1s0 * x).collect();
                                let (d48, _, _, _) = gap_zero(g48, &h48, m, kf, &start48, 1.0);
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
                            let (h, size) = hmatrix(&gr, b, like, g, ga * ga, ig, form, gv * gv);
                            let nch = SB_CH[b].len();
                            let (l3, _) = lambda_t(&h, size, nch, &xis, 1e-3);
                            let (l5, _) = lambda_t(&h, size, nch, &xis, 1e-5);
                            let (tc, _, _, _) = critical_temperature(&h, size, nch, &xis);
                            n12 += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.15e}\t{:.15e}\t{:.15e}\n", FORM_NAME[form], m, kf, ga, gv, if like { "like" } else { "(+)(-)" }, SB_NAME[b], l3, l5, tc);
                            if !like && b == 0 && tc > 0.0 {
                                let shape = leading_shape(&gr, &h, &xis, tc, kf);
                                let start: Vec<f64> = shape.iter().map(|x| 1.76 * tc * x).collect();
                                let (delta, mu, _, _) = gap_zero(&gr, &h, m, kf, &start, 1.0);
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
        let (h, size) = hmatrix(&gr, 0, false, g, 0.25, 0, 1, 0.0);
        for &sc in &[0.62, 0.58, 0.55, 0.52, 0.5] {
            let hs: Vec<f64> = h.iter().map(|x| sc * x).collect();
            let (tc, flag, _, _) = critical_temperature(&hs, size, 1, &xis);
            if flag != 0 {
                continue;
            }
            let hs2: Vec<f64> = h.iter().map(|x| sc * x).collect();
            let shape = leading_shape(&gr, &hs2, &xis, tc, kf);
            let start: Vec<f64> = shape.iter().map(|x| 1.76 * tc * x).collect();
            let (delta, _mu, res, dn) = gap_zero(&gr, &h, m, kf, &start, sc);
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
    fs::create_dir_all("../../../reports/model2").expect("folder");
    fs::write("../../../reports/model2/pairing_rust.tsv", out).expect("write");
    fs::write("../../../reports/model2/pairing_tc_rust.tsv", table).expect("write");
    fs::write("../../../reports/model2/pairing_n12_rust.tsv", n12).expect("write");
    fs::write("../../../reports/model2/pairing_n12_gap_rust.tsv", n12gap).expect("write");
}
