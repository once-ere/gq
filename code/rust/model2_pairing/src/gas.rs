// gas.rs -- PROJECT gq, second model: the shared machinery for a gas of dark spinors (the grid dense at the Fermi
// momentum, the kernels in the gas with the screened time component of the vector boson, the potential matrix of a
// block, the linearised gap equation and its critical temperature, the gap at zero temperature by Newton's method).
// It is not a program by itself: model2_pairing includes it with include!("gas.rs") and model2_methods with
// include!("../../model2_pairing/src/gas.rs"), each after kernel.rs.  The definitions of every symbol are in the head
// of each of those programs.  Rust standard library only.

/// kernel pieces in the gas for one pair of grid momenta (q = k_i, k = k_j, i <= j) and every channel pair
struct PKm {
    contact: [f64; NCP],
    contact_l: [f64; NCP],
    heavy: Vec<[[f64; NCP]; 2]>, // for every M_A: forms A and B (times g_A^2)
    vt: [f64; NCP],              // Int dx N_zr/(q^2+k^2+m_D^2-2qkx)            (times g_V^2)
    vs: [f64; NCP],              // Int dx (N_zc - N_zr)/(q^2+k^2-2qkx), q != k   (times g_V^2)
    n1s: [f64; NCP],             // (N_zc - N_zr) at x = 1, q = k
    lims: [f64; NCP],            // (1/2) Int dx [(N_zc-N_zr)(x) - (N_zc-N_zr)(1)]/(1-x), q = k
}
fn kernel_gas(t: &Tools, m: f64, q: f64, k: f64, masses: &[f64], md: f64, diag: bool) -> PKm {
    let (n, _) = numerators(t, m, q, k, None, -0.25, true, false);
    let mut pk = PKm { contact: [0.0; NCP], contact_l: [0.0; NCP], heavy: vec![[[0.0; NCP]; 2]; masses.len()], vt: [0.0; NCP], vs: [0.0; NCP], n1s: [0.0; NCP], lims: [0.0; NCP] };
    for cp in 0..NCP {
        let mut c = 0.0;
        for s in 0..MX {
            c += t.fw[s] * n[cp][2][s];
        }
        pk.contact[cp] = c;
        pk.contact_l[cp] = (0..MX).map(|s| t.fw[s] * n[cp][6][s]).sum::<f64>();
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
fn hmatrix(gr: &GasGrid, b: usize, like: bool, g: f64, gl: f64, ga2: f64, ig: usize, form: usize, gv2: f64) -> (Vec<f64>, usize) {
    let j = SB_J[b];
    let chs = SB_CH[b];
    let nch = chs.len();
    let size = gr.n * nch;
    let mut h = vec![0.0; size * size];
    let pref0 = 1.0 / (2.0 * PI).powi(3);
    let sgn = if like { -1.0 } else { 1.0 };
    let gg = if like { gl } else { g };
    for i in 0..gr.n {
        for jj in i..gr.n {
            let p = &gr.pk[pidx(gr.n, i, jj)];
            let pref = pref0 * gr.ks[i] * gr.ks[jj] * (gr.wk[i] * gr.wk[jj]).sqrt();
            for (a, &cb) in chs.iter().enumerate() {
                for (bb, &ck) in chs.iter().enumerate() {
                    let cp = OFF[j] + cb * NCH[j] + ck;
                    let ct = if like { p.contact_l[cp] } else { p.contact[cp] };
                    let mut u = pref * (gg * ct + sgn * ga2 * p.heavy[ig][form][cp] + sgn * gv2 * p.vt[cp]);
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
/// the given Delta (the shape that appears at T_c, scaled to 1.76 T_c at k_F) and mu = mu0.  eps: the single-particle
/// energies on the grid (sqrt(k^2 + m^2) in the program model2_pairing; with a self-energy in model2_methods).
/// `scale` multiplies H (1 for the model; smaller values only in the weak-coupling test K3).
/// Returns (Delta on the grid, mu, largest relative residual of the gap equation, relative error of the density).
fn gap_zero(gr: &GasGrid, h: &[f64], eps: &[f64], mu0: f64, kf: f64, start: &[f64], scale: f64) -> (Vec<f64>, f64, f64, f64) {
    let n = gr.n;
    let dd: Vec<f64> = (0..n).map(|i| gr.ks[i] * gr.wk[i].sqrt()).collect();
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
    let mut mu = mu0;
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
