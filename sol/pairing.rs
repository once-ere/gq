// Independent midpoint/Gauss integration of the static cutoff kernel. No dependencies.
const AZ: f64 = 1.6;
const MZ2: f64 = 64.0;
const MW2: f64 = 576.0;
const AW: f64 = AZ * MZ2 / MW2;
const REP: f64 = 6.0 * AW;
const PF: f64 = 0.1;

const ANGLES: [(f64, f64); 4] = [
    (0.1834346424956498, 0.3626837833783620),
    (0.5255324099163290, 0.3137066458778873),
    (0.7966664774136267, 0.2223810344533745),
    (0.9602898564975363, 0.1012285362903763),
];

fn angular(p: f64, k: f64, m2: f64) -> f64 {
    let a = m2 + p * p + k * k;
    ANGLES
        .iter()
        .map(|(x, w)| {
            let b = 2.0 * p * k * x;
            0.5 * w * m2 * (1.0 / (a - b) + 1.0 / (a + b))
        })
        .sum()
}

fn radius(kernel: &[f64], radial: &[f64]) -> f64 {
    let n = radial.len();
    let mut x = vec![1.0; n];
    let mut y = vec![0.0; n];
    for _ in 0..64 {
        let mut lower = f64::INFINITY;
        let mut upper: f64 = 0.0;
        for (i, row) in kernel.chunks_exact(n).enumerate() {
            y[i] = row
                .iter()
                .zip(radial)
                .zip(&x)
                .map(|((k, w), x)| k * w * x)
                .sum();
            lower = lower.min(y[i] / x[i]);
            upper = upper.max(y[i] / x[i]);
        }
        assert!(lower > 0.0, "sign-changing action in Perron bound");
        if upper - lower < 2e-12 {
            return (upper + lower) / 2.0;
        }
        x.iter_mut().zip(&y).for_each(|(x, y)| *x = y / upper);
    }
    panic!("Perron iteration did not converge");
}

fn crossing(func: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    assert!(func(lo) > 1.0 && func(hi) < 1.0, "root not bracketed");
    for _ in 0..43 {
        let mid = (lo + hi) / 2.0;
        if func(mid) > 1.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

fn projection(kernel: &[f64], weights: &[f64], factors: &[f64]) -> Vec<f64> {
    kernel
        .chunks_exact(weights.len())
        .map(|row| {
            row.iter()
                .zip(weights)
                .zip(factors)
                .map(|((v, w), f)| v * w * f)
                .sum()
        })
        .collect()
}

fn matched_actions(w: &[f64], wave: &[f64], den: &[f64], e: f64, z: f64, quartic: f64) -> [f64; 3] {
    let rows = || w.iter().zip(wave).zip(den);
    let pair = |shift| {
        rows()
            .map(|((&w, &u), &b)| w * u * u / (b - shift))
            .sum::<f64>()
    };
    let p0 = pair(0.0);
    let quadratic = |shift| {
        let pi = pair(shift);
        let cost = rows()
            .map(|((&w, &u), &b)| {
                let f = p0 * u / (pi * (b - shift));
                w * (b - shift) * f * f
            })
            .sum::<f64>();
        [
            2.0 * (p0 - pi),
            2.0 * p0 * (p0 / pi - 1.0),
            2.0 * (cost - p0),
        ]
    };
    let delta = e * 1e-4;
    let time_error = quadratic(-delta)
        .iter()
        .zip(quadratic(delta))
        .map(|(low, high)| ((low - high) / (2.0 * delta * z) - 1.0).abs())
        .fold(0.0, f64::max);
    let space_error = quadratic(-delta)
        .iter()
        .map(|k| (k / (4.0 * delta * z) - 0.25).abs())
        .fold(0.0, f64::max);
    let free = |source: f64| -> (f64, f64, f64) {
        rows().fold(
            (0.0, 0.0, 0.0),
            |(loop_e, anomalous, kinetic), ((&w, &u), &b)| {
                let gap = source * u;
                let qp = gap.hypot(b / 2.0);
                let half_angle = gap / (qp + b / 2.0);
                (
                    loop_e + w * gap * half_angle,
                    anomalous + w * u * gap / (2.0 * qp),
                    kinetic + w * b * half_angle.powi(2) / (1.0 + half_angle.powi(2)),
                )
            },
        )
    };
    let potential_error = |field: f64| {
        let density = p0 * field;
        let (mut low, mut high) = (field, field * 2.0);
        assert!(free(low).1 < density && free(high).1 > density);
        for _ in 0..44 {
            let mid = (low + high) * 0.5;
            if free(mid).1 < density {
                low = mid;
            } else {
                high = mid;
            }
        }
        let source = (low + high) * 0.5;
        let (loop_e, _, kinetic) = free(source);
        let canonical = (z * field * field).powi(2) * quartic;
        [
            p0 * field * field - free(field).0,
            2.0 * source * density - loop_e - density * density / p0,
            kinetic - density * density / p0,
        ]
        .iter()
        .map(|v| (2.0 * v / canonical - 1.0).abs())
        .fold(0.0, f64::max)
    };
    let coarse = potential_error(e * 0.02);
    assert!(potential_error(e * 0.005) < coarse / 8.0);
    [time_error, space_error, coarse]
}

fn mean_field(kernel: &[f64], p: &[f64], binding: f64) -> [f64; 9] {
    let weight: Vec<_> = p.iter().map(|q| q * q / p.len() as f64).collect();
    let xi: Vec<_> = p.iter().map(|q| q * q / 2.0 + binding / 4.0).collect();
    let stationary = |route: usize| {
        let mut d = vec![0.1; p.len()];
        for _ in 0..1000 {
            let anomalous: Vec<_> = xi
                .iter()
                .zip(&d)
                .map(|(&x, &d)| match route {
                    0 => d / (2.0 * x.hypot(d)), // HS loop
                    1 => 0.5 * d.atan2(x).sin(), // quasifree variational angle
                    2 => {
                        // KS lower-eigenvector projector
                        let ratio = d / (x + x.hypot(d));
                        ratio / (1.0 + ratio * ratio)
                    }
                    _ => unreachable!(),
                })
                .collect();
            let next = projection(kernel, &weight, &anomalous);
            if d.iter().zip(&next).all(|(a, b)| (a - b).abs() < 1e-13) {
                return next;
            }
            d = next;
        }
        panic!("gap iteration did not converge")
    };
    let d = stationary(0);
    let routes: Vec<_> = (1..=2).map(stationary).collect();
    assert!(routes
        .iter()
        .all(|other| d.iter().zip(other).all(|(a, b)| (a - b).abs() < 1e-10)));
    let at = |p_out: f64| {
        p.iter()
            .zip(&xi)
            .zip(&d)
            .zip(&weight)
            .map(|(((&q, &x), &d), &w)| {
                let interaction = AZ * angular(p_out, q, MZ2) - 2.0 * AW * angular(p_out, q, MW2);
                w * interaction * d / (2.0 * x.hypot(d))
            })
            .sum::<f64>()
    };
    let gap_at_cutoff = at(1.0);
    let threshold = 2.0
        * xi.iter()
            .zip(&d)
            .map(|(x, d)| x.hypot(*d))
            .reduce(f64::min)
            .expect("nonempty grid")
            .min((binding / 4.0).hypot(at(0.0)));
    let grand: f64 = xi
        .iter()
        .zip(&d)
        .zip(&weight)
        .map(|((&x, &d), &w)| {
            let e = x.hypot(d);
            2.0 * w * (d * d / (2.0 * e) + x - e)
        })
        .sum();
    let denominator: Vec<_> = p.iter().map(|q| q * q + binding).collect();
    let mut pole = vec![1.0; p.len()];
    for _ in 0..24 {
        let f: Vec<_> = pole.iter().zip(&denominator).map(|(d, c)| d / c).collect();
        pole = projection(kernel, &weight, &f);
        let norm = pole
            .iter()
            .copied()
            .reduce(f64::max)
            .expect("nonempty grid");
        pole.iter_mut().for_each(|d| *d /= norm);
    }
    let z = 2.0
        * pole
            .iter()
            .zip(&denominator)
            .zip(&weight)
            .map(|((d, c), w)| w * (d / c).powi(2))
            .sum::<f64>();
    let u = 2.0
        * pole
            .iter()
            .zip(&denominator)
            .zip(&weight)
            .map(|((d, c), w)| w * d.powi(4) / c.powi(3))
            .sum::<f64>();
    let quartic = u / (z * z);
    let rest = 2.0e12 - binding;
    let dilute = 1e-4;
    let pressure = quartic * dilute * dilute;
    let density = rest * dilute + pressure;
    assert!(density > 3.0 * pressure && pressure > 0.0);
    let [time_error, space_error, action_error] =
        matched_actions(&weight, &pole, &denominator, binding, z, quartic);
    [
        gap_at_cutoff,
        threshold,
        grand,
        z,
        quartic,
        pressure / density,
        time_error,
        space_error,
        action_error,
    ]
}

fn run(n: usize) -> ([f64; 7], [f64; 9]) {
    let p: Vec<_> = (0..n).map(|i| (i as f64 + 0.5) / n as f64).collect();
    let mut s = Vec::with_capacity(n * n);
    let mut t = Vec::with_capacity(n * n);
    let mut t0 = Vec::with_capacity(n * n);
    for &i in &p {
        for &j in &p {
            let z = AZ * angular(i, j, MZ2);
            let w = 2.0 * AW * angular(i, j, MW2);
            s.push(z - w);
            t.push(z + w - REP);
            t0.push(z + w);
        }
    }
    let vacuum = |b| {
        p.iter()
            .map(|p| p * p / (p * p + b) / n as f64)
            .collect::<Vec<_>>()
    };
    let thermal = |temperature: f64| {
        p.iter()
            .map(|p| {
                let xi = (p * p - PF * PF) / 2.0;
                let chi = if xi == 0.0 {
                    0.25 / temperature
                } else {
                    (xi / (2.0 * temperature)).tanh() / (2.0 * xi)
                };
                p * p * chi / n as f64
            })
            .collect::<Vec<_>>()
    };
    let b = crossing(|b| radius(&s, &vacuum(b)), 0.0, 0.1);
    let tc = crossing(|t| radius(&s, &thermal(t)), 0.002, 0.08);
    let wt = thermal(0.8 * tc);
    (
        [
            b,
            tc,
            radius(&s, &vacuum(0.0)),
            radius(&t, &vacuum(0.0)),
            radius(&t0, &vacuum(0.0)),
            radius(&s, &wt),
            radius(&t, &wt),
        ],
        mean_field(&s, &p, b),
    )
}

fn main() {
    println!("id\tverdict\tdetail");
    let (
        [b, tc, s, t, t0, thermal_s, thermal_t],
        [gap, threshold, grand, z, quartic, w, time_error, space_error, action_error],
    ) = run(384);
    let (coarse, coarse_field) = run(192);
    let angular_bound = AZ / MZ2 + 2.0 * AW / MW2;
    let like_bound = 4.0 * AZ / MZ2;
    let off_bound = 8.0 * AW / MW2;
    assert!(s > 1.1 && t < 0.95 && b > 0.0);
    println!("SR-R1\tverified\tVacuum l=0 singlet threshold={s:.12}, triplet={t:.12}, singlet binding={b:.12}");
    assert!(angular_bound < 1.0 && like_bound < 1.0 && off_bound < 1.0 && REP > 2.0 * AW);
    println!("SR-R2\tverified\tPositive vacuum kernel root bounds for all l>=1, like l=0, and both opposite l=0 without neutral exchange: {angular_bound:.12}, {like_bound:.12}, {off_bound:.12}");
    assert!(t0 > s && thermal_s > 1.0 && thermal_t < 1.0);
    println!("SR-R3\tverified\tWithout the contact, opposite triplet threshold={t0:.12}; at T=0.8 Tc the roots are {thermal_s:.12} and {thermal_t:.12}, Tc={tc:.12}");
    let shift = (b - coarse[0]).abs().max((tc - coarse[1]).abs());
    assert!(shift < 1e-7, "resolution shift={shift}");
    println!("SR-R4\tverified\tMidpoint refinement 192 to 384 nodes, maximal change in binding or Tc={shift:.12}");
    assert!(
        gap > 0.01 && threshold > 0.03 && grand < 0.0 && (gap - coarse_field[0]).abs() < 2e-7,
        "gap at cutoff={gap}, coarse gap={}, threshold={threshold}, grand potential={grand}",
        coarse_field[0]
    );
    println!("SR-R5\tverified\tThree quasifree stationarity routes agree; gap at cutoff={gap:.12}, sampled two-quasiparticle threshold={threshold:.12}, grand potential={grand:.12}");
    assert!(z > 0.0 && quartic > 0.0 && w > 0.0);
    println!("SR-R6\tverified\tPole weight={z:.12}, canonical quartic={quartic:.12}, dilute paired EOS w={w:.9e}");
    assert!(time_error < 1e-6 && space_error < 1e-4 && action_error < 2e-3);
    println!("SR-R7a\tverified\tFor three projected forms, largest relative pole-slope error={time_error:.3e}, absolute gradient error={space_error:.3e}, relative static-quartic error={action_error:.3e}.");
}
