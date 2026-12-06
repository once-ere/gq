// Independent screened-onset calculation: midpoint quadratures throughout, no
// dependencies. Mirrors sol/screening.py: finite-temperature static polarization by
// the exact one-dimensional reduction, added to both vector propagators, and the
// self-consistent pairing onset with the singlet-versus-triplet comparison.
pub(crate) const AZ: f64 = 1.6;
pub(crate) const MZ2: f64 = 64.0;
pub(crate) const MW2: f64 = 576.0;
pub(crate) const AW: f64 = AZ * MZ2 / MW2;
pub(crate) const REP: f64 = 6.0 * AW;
const PF: f64 = 0.1;
pub(crate) const MU: f64 = PF * PF / 2.0;
pub(crate) const PI: f64 = std::f64::consts::PI;

pub(crate) fn occupation(k: f64, temperature: f64) -> f64 {
    let x = (k * k / 2.0 - MU) / temperature;
    if x > 500.0 {
        0.0
    } else {
        1.0 / (x.exp() + 1.0)
    }
}

/// Static density response (1/(pi^2 q)) int dk k f(k) ln|(2k+q)/(2k-q)|, by a
/// midpoint rule refined near the Fermi momentum and near the logarithmic point.
fn chi0(q: f64, temperature: f64) -> f64 {
    if q == 0.0 {
        let n = 6000;
        return (0..n)
            .map(|i| {
                let k = 1.5 * (i as f64 + 0.5) / n as f64;
                (1.5 / n as f64) * occupation(k, temperature)
            })
            .sum::<f64>()
            / (PI * PI);
    }
    // Fine spacing resolves both the occupation step (width T/PF) and the
    // integrable logarithm at k = q/2; midpoint nodes never hit it exactly.
    let n = 24000;
    let mut total = 0.0;
    for i in 0..n {
        let k = 1.5 * (i as f64 + 0.5) / n as f64;
        let ratio = ((2.0 * k + q) / (2.0 * k - q)).abs();
        total += (1.5 / n as f64) * k * occupation(k, temperature) * ratio.ln();
    }
    total / (PI * PI * q)
}

pub(crate) fn polarization_table(temperature: f64, points: usize) -> Vec<(f64, f64)> {
    // g^2 (mass/cutoff) = 8 pi^2 a_Z s_Z^2; summed squared charge is 1/2.
    let scale = AZ * 8.0 * PI * PI * MZ2 * 0.5;
    (0..points)
        .map(|j| {
            let q = 2.0 * j as f64 / (points - 1) as f64;
            (q, scale * chi0(q, temperature))
        })
        .collect()
}

fn interpolate(table: &[(f64, f64)], q: f64) -> f64 {
    for pair in table.windows(2) {
        let ((q0, d0), (q1, d1)) = (pair[0], pair[1]);
        if q0 <= q && q <= q1 {
            return d0 + (d1 - d0) * (q - q0) / (q1 - q0);
        }
    }
    panic!("momentum transfer {q} outside the polarization table");
}

/// S-wave screened kernels on the radial grid: (singlet, triplet).
fn kernels(p: &[f64], table: &[(f64, f64)], angular: usize) -> (Vec<f64>, Vec<f64>) {
    let n = p.len();
    let mut singlet = vec![0.0; n * n];
    let mut triplet = vec![0.0; n * n];
    for (i, &pi_) in p.iter().enumerate() {
        for (j, &kj) in p.iter().enumerate() {
            let (mut z, mut w) = (0.0, 0.0);
            for a in 0..angular {
                let c = -1.0 + 2.0 * (a as f64 + 0.5) / angular as f64;
                let q2 = pi_ * pi_ + kj * kj - 2.0 * pi_ * kj * c;
                let shift = interpolate(table, q2.max(0.0).sqrt());
                z += (AZ * MZ2) / (MZ2 + shift + q2) / angular as f64;
                w += (AW * MW2) / (MW2 + shift + q2) / angular as f64;
            }
            singlet[i * n + j] = z - 2.0 * w;
            triplet[i * n + j] = z + 2.0 * w - REP;
        }
    }
    (singlet, triplet)
}

pub(crate) fn thermal_weight(p: &[f64], temperature: f64) -> Vec<f64> {
    p.iter()
        .map(|&k| {
            let xi = (k * k - PF * PF) / 2.0;
            let chi = if xi == 0.0 {
                0.25 / temperature
            } else {
                (xi / (2.0 * temperature)).tanh() / (2.0 * xi)
            };
            k * k * chi / p.len() as f64
        })
        .collect()
}

pub(crate) fn radius(kernel: &[f64], weight: &[f64]) -> f64 {
    let n = weight.len();
    let mut x = vec![1.0; n];
    for _ in 0..200 {
        let mut y = vec![0.0; n];
        let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
        for (i, row) in kernel.chunks_exact(n).enumerate() {
            y[i] = row.iter().zip(weight).zip(&x).map(|((k, w), v)| k * w * v).sum();
            lo = lo.min(y[i] / x[i]);
            hi = hi.max(y[i] / x[i]);
        }
        assert!(lo > 0.0, "sign-changing action in the Perron bound");
        if hi - lo < 1e-11 {
            return (hi + lo) / 2.0;
        }
        x.iter_mut().zip(&y).for_each(|(v, y)| *v = y / hi);
    }
    panic!("Perron iteration did not converge");
}

fn run(nodes: usize, qpoints: usize, angular: usize) -> (f64, f64, f64, f64) {
    let p: Vec<f64> = (0..nodes).map(|i| (i as f64 + 0.5) / nodes as f64).collect();
    let root = |temperature: f64| {
        let table = polarization_table(temperature, qpoints);
        let (s, _) = kernels(&p, &table, angular);
        radius(&s, &thermal_weight(&p, temperature))
    };
    let (mut lo, mut hi) = (1e-5, 0.018930888312);
    assert!(root(lo) > 1.0 && root(hi) < 1.0, "onset not bracketed");
    for _ in 0..26 {
        let mid = (lo + hi) / 2.0;
        if root(mid) > 1.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let tc = (lo + hi) / 2.0;
    let table = polarization_table(tc, qpoints);
    let (s, t) = kernels(&p, &table, angular);
    let entrywise = s
        .iter()
        .zip(&t)
        .map(|(a, b)| a - b)
        .fold(f64::INFINITY, f64::min);
    let majorant: Vec<f64> = t.iter().map(|&v| v.max(1e-12)).collect();
    let triplet_bound = radius(&majorant, &thermal_weight(&p, tc));
    (tc, entrywise, triplet_bound, s.iter().copied().fold(f64::INFINITY, f64::min))
}

fn main() {
    println!("id\tverdict\tdetail");
    let (tc, entrywise, triplet_bound, minimum) = run(96, 81, 96);
    let (tc_coarse, ..) = run(48, 41, 48);
    assert!(tc > 0.0 && tc < 0.018930888312);
    println!("SR2-R1\tverified\tScreened pairing onset Tc={tc:.10} below the unscreened value");
    assert!(entrywise > 0.0 && minimum > 0.0 && triplet_bound < 1.0);
    println!(
        "SR2-R2\tverified\tSinglet exceeds triplet entrywise by at least {entrywise:.6}, \
         stays positive (minimum {minimum:.6}), triplet root bound {triplet_bound:.6}"
    );
    let shift = ((tc - tc_coarse) / tc).abs();
    assert!(shift < 2e-3, "resolution shift {shift}");
    println!("SR2-R3\tverified\tHalving all grids moves Tc by {shift:.3e} relative; coarse {tc_coarse:.10}");
}
