// Independent first-Matsubara dynamic-screening check: midpoint quadratures, no
// dependencies. Mirrors sol/dynamic.py at the committed screened onset temperature.
const AZ: f64 = 1.6;
const MZ2: f64 = 64.0;
const MW2: f64 = 576.0;
const AW: f64 = AZ * MZ2 / MW2;
const REP: f64 = 6.0 * AW;
const PF: f64 = 0.1;
const MU: f64 = PF * PF / 2.0;
const PI: f64 = std::f64::consts::PI;
const TC: f64 = 0.008090938223;

fn occupation(k: f64, temperature: f64) -> f64 {
    let x = (k * k / 2.0 - MU) / temperature;
    if x > 500.0 {
        0.0
    } else {
        1.0 / (x.exp() + 1.0)
    }
}

/// Imaginary-frequency polarization by the regularized one-dimensional logarithm.
fn chi0(q: f64, nu: f64, temperature: f64) -> f64 {
    if q == 0.0 {
        return 0.0; // only used at nonzero transfers below
    }
    let n = 24000;
    let scale = (nu / q) * (nu / q);
    let mut total = 0.0;
    for i in 0..n {
        let k = 1.5 * (i as f64 + 0.5) / n as f64;
        let num = (k + q / 2.0) * (k + q / 2.0) + scale;
        let den = (k - q / 2.0) * (k - q / 2.0) + scale;
        total += (1.5 / n as f64) * k * occupation(k, temperature) * (num / den).ln();
    }
    total / (2.0 * PI * PI * q)
}

fn table(nu: f64, points: usize) -> Vec<(f64, f64)> {
    let scale = AZ * 8.0 * PI * PI * MZ2 * 0.5;
    (0..points)
        .map(|j| {
            let q = (2.0 * j as f64 / (points - 1) as f64).max(1e-6);
            (2.0 * j as f64 / (points - 1) as f64, scale * chi0(q, nu, TC))
        })
        .collect()
}

fn interpolate(t: &[(f64, f64)], q: f64) -> f64 {
    for pair in t.windows(2) {
        let ((q0, d0), (q1, d1)) = (pair[0], pair[1]);
        if q0 <= q && q <= q1 {
            return d0 + (d1 - d0) * (q - q0) / (q1 - q0);
        }
    }
    panic!("transfer {q} outside the table");
}

fn kernels(p: &[f64], t: &[(f64, f64)], angular: usize) -> (Vec<f64>, Vec<f64>) {
    let n = p.len();
    let mut singlet = vec![0.0; n * n];
    let mut triplet = vec![0.0; n * n];
    for (i, &pi_) in p.iter().enumerate() {
        for (j, &kj) in p.iter().enumerate() {
            let (mut z, mut w) = (0.0, 0.0);
            for a in 0..angular {
                let c = -1.0 + 2.0 * (a as f64 + 0.5) / angular as f64;
                let q2 = pi_ * pi_ + kj * kj - 2.0 * pi_ * kj * c;
                let shift = interpolate(t, q2.max(0.0).sqrt());
                z += (AZ * MZ2) / (MZ2 + shift + q2) / angular as f64;
                w += (AW * MW2) / (MW2 + shift + q2) / angular as f64;
            }
            singlet[i * n + j] = z - 2.0 * w;
            triplet[i * n + j] = z + 2.0 * w - REP;
        }
    }
    (singlet, triplet)
}

fn weight(p: &[f64]) -> Vec<f64> {
    p.iter()
        .map(|&k| {
            let xi = (k * k - PF * PF) / 2.0;
            let chi = if xi == 0.0 {
                0.25 / TC
            } else {
                (xi / (2.0 * TC)).tanh() / (2.0 * xi)
            };
            k * k * chi / p.len() as f64
        })
        .collect()
}

fn radius(kernel: &[f64], w: &[f64]) -> f64 {
    let n = w.len();
    let mut x = vec![1.0; n];
    for _ in 0..200 {
        let mut y = vec![0.0; n];
        let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
        for (i, row) in kernel.chunks_exact(n).enumerate() {
            y[i] = row.iter().zip(w).zip(&x).map(|((k, w), v)| k * w * v).sum();
            lo = lo.min(y[i] / x[i]);
            hi = hi.max(y[i] / x[i]);
        }
        assert!(lo > 0.0);
        if hi - lo < 1e-11 {
            return (hi + lo) / 2.0;
        }
        x.iter_mut().zip(&y).for_each(|(v, y)| *v = y / hi);
    }
    panic!("Perron iteration did not converge");
}

fn main() {
    println!("id\tverdict\tdetail");
    let nu1 = 2.0 * PI * TC;
    for &q in &[0.05, 0.2, 0.6, 1.5] {
        let values: Vec<f64> = (0..4).map(|n| chi0(q, n as f64 * nu1, TC)).collect();
        assert!(values.windows(2).all(|w| w[0] > w[1] && w[1] > 0.0));
    }
    println!("SR2-E1d\tverified\tThe polarization decreases monotonically along the first Matsubara frequencies at every sampled transfer");
    let p: Vec<f64> = (0..96).map(|i| (i as f64 + 0.5) / 96.0).collect();
    let wt = weight(&p);
    let (static_s, _) = kernels(&p, &table(0.0, 81), 96);
    let (dyn_s, dyn_t) = kernels(&p, &table(nu1, 81), 96);
    let r_static = radius(&static_s, &wt);
    let r_dynamic = radius(&dyn_s, &wt);
    assert!((r_static - 1.0).abs() < 2e-3 && r_dynamic > r_static);
    println!(
        "SR2-E2d\tverified\tStatic eigenvalue at the committed onset {r_static:.6}, first-Matsubara {r_dynamic:.6}: sensitivity {:.4}",
        r_dynamic - r_static
    );
    let margin = dyn_s
        .iter()
        .zip(&dyn_t)
        .map(|(a, b)| a - b)
        .fold(f64::INFINITY, f64::min);
    assert!(margin > 0.0);
    println!("SR2-E3d\tverified\tSinglet exceeds triplet entrywise by at least {margin:.6} on the first-Matsubara kernel");
}
