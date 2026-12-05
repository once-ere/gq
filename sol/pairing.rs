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
    ANGLES.iter().map(|(x, w)| {
        let b = 2.0 * p * k * x;
        0.5 * w * m2 * (1.0 / (a - b) + 1.0 / (a + b))
    }).sum()
}

fn radius(kernel: &[f64], radial: &[f64]) -> f64 {
    let n = radial.len();
    let mut x = vec![1.0; n];
    let mut y = vec![0.0; n];
    for _ in 0..64 {
        let mut lower = f64::INFINITY;
        let mut upper: f64 = 0.0;
        for (i, row) in kernel.chunks_exact(n).enumerate() {
            y[i] = row.iter().zip(radial).zip(&x).map(|((k, w), x)| k * w * x).sum();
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

fn run(n: usize) -> [f64; 7] {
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
    let vacuum = |b| p.iter().map(|p| p * p / (p * p + b) / n as f64).collect::<Vec<_>>();
    let thermal = |temperature: f64| p.iter().map(|p| {
        let xi = (p * p - PF * PF) / 2.0;
        let chi = if xi == 0.0 { 0.25 / temperature }
                  else { (xi / (2.0 * temperature)).tanh() / (2.0 * xi) };
        p * p * chi / n as f64
    }).collect::<Vec<_>>();
    let b = crossing(|b| radius(&s, &vacuum(b)), 0.0, 0.1);
    let tc = crossing(|t| radius(&s, &thermal(t)), 0.002, 0.08);
    let wt = thermal(0.8 * tc);
    [
        b, tc, radius(&s, &vacuum(0.0)), radius(&t, &vacuum(0.0)),
        radius(&t0, &vacuum(0.0)), radius(&s, &wt), radius(&t, &wt),
    ]
}

fn main() {
    println!("id\tverdict\tdetail");
    let [b, tc, s, t, t0, thermal_s, thermal_t] = run(384);
    let coarse = run(192);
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
}
