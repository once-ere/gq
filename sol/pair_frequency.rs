// Independent midpoint calculation of the even singlet core and all-frequency tail bounds.
#[allow(dead_code)]
mod screening;

use screening::{
    occupation, polarization_table, radius, thermal_weight, AW, AZ, MU, MW2, MZ2, PI, REP,
};

const MAX_SINGLET: f64 = AZ - 2.0 * AW;

fn upper(core: f64, bound: f64, kept: f64, tail: f64) -> f64 {
    let diagonal = 2.0 * bound * tail;
    let mixed = 2.0 * bound * (kept * tail).sqrt();
    (core + diagonal + (core - diagonal).hypot(2.0 * mixed)) / 2.0
}

fn evaluate(temp: f64, count: usize, nodes: usize, divisions: usize) -> [f64; 4] {
    let p: Vec<_> = (0..nodes)
        .map(|i| (i as f64 + 0.5) / nodes as f64)
        .collect();
    let static_shift = polarization_table(temp, divisions + 1);
    let steps = 1024;
    let dk = 1.5 / f64::from(steps);
    let density: Vec<_> = (0..steps)
        .map(|i| {
            let k = (f64::from(i) + 0.5) * dk;
            (k, dk * k * occupation(k, temp))
        })
        .collect();
    let numerator = AZ * MZ2;
    let screening_scale = numerator * 4.0 * PI * PI;
    let mut transfers = Vec::new();
    for l in 0..2 * count {
        let nu = 2.0 * PI * temp * l as f64;
        let retardation = (nu / 1e6).powi(2);
        let shift: Vec<_> = static_shift
            .iter()
            .map(|&(q, static_value)| {
                if l == 0 {
                    static_value
                } else if q == 0.0 {
                    0.0
                } else {
                    let scale = (nu / q).powi(2);
                    let total: f64 = density
                        .iter()
                        .map(|&(k, weight)| {
                            weight * ((2.0 * k * q) / ((k - 0.5 * q).powi(2) + scale)).ln_1p()
                        })
                        .sum();
                    screening_scale * total / (2.0 * PI * PI * q)
                }
            })
            .collect();
        let mut projected = Vec::new();
        for &a in &p {
            for &b in &p {
                let mut sum = 0.0;
                for j in 0..nodes {
                    let x = (j as f64 + 0.5) / nodes as f64;
                    let q2 = (a - b).powi(2) + 4.0 * a * b * x;
                    let index = q2.sqrt() * divisions as f64 / 2.0;
                    let bin = index as usize;
                    let d = q2
                        + retardation
                        + shift[bin]
                        + (index - bin as f64) * (shift[bin + 1] - shift[bin]);
                    sum += numerator / (MZ2 + d) - 2.0 * numerator / (MW2 + d);
                }
                projected.push(sum / nodes as f64);
            }
        }
        transfers.push(projected);
    }
    let (minimum, maximum) = transfers
        .iter()
        .flatten()
        .copied()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), val| {
            (lo.min(val), hi.max(val))
        });
    assert!(0.0 < minimum && maximum <= MAX_SINGLET);
    let mut weights = Vec::new();
    for m in 0..count {
        let omega = (2 * m + 1) as f64 * PI * temp;
        for &k in &p {
            weights
                .push(temp * k * k / (nodes as f64 * (omega * omega + (k * k / 2.0 - MU).powi(2))));
        }
    }
    let kept: f64 = weights.iter().sum();
    let total = thermal_weight(&p, temp).iter().sum::<f64>() / 2.0;
    let tail = total - kept;
    assert!(0.0 < tail && tail < kept);
    let dim = count * nodes;
    let mut matrix = Vec::with_capacity(dim * dim);
    for row in 0..dim {
        let (n, i) = (row / nodes, row % nodes);
        for column in 0..dim {
            let (m, j) = (column / nodes, column % nodes);
            matrix.push(
                transfers[n.abs_diff(m)][i * nodes + j] + transfers[n + m + 1][i * nodes + j],
            );
        }
    }
    let even = radius(&matrix, &weights);
    [
        even - 5e-12,
        upper(even + 5e-12, MAX_SINGLET, kept, tail),
        upper((maximum - minimum) * kept, MAX_SINGLET, kept, tail),
        2.0 * (AZ + 2.0 * AW - REP).abs().max(REP) * total,
    ]
}

fn main() {
    println!("id\tverdict\tdetail");
    for (id, temp, paired) in [("SR2-Kr1", 0.011, true), ("SR2-Kr2", 0.0135, false)] {
        let fine = evaluate(temp, 112, 42, 80);
        let coarse = evaluate(temp, 96, 24, 60);
        for [lo, hi, odd, triplet] in [fine, coarse] {
            assert!(odd < 1.0 && triplet < 1.0);
            assert!(
                if paired { lo > 1.0 } else { hi < 1.0 },
                "threshold check at T={temp}: [{lo}, {hi}]"
            );
        }
        let [lo, hi, odd, triplet] = fine;
        println!("{id}\tverified\tT={temp}: even singlet interval [{lo:.8}, {hi:.8}], odd-singlet \
                  and triplet upper bounds {odd:.8}, {triplet:.8}; same threshold verdict on the coarser grid");
    }
}
