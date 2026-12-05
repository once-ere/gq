//! modes -- PROJECT gq, item [5] (the part that the first superfluid programs left open):
//! the collective modes of the superfluid of pairs of dark spinors, its motion in
//! time after a small disturbance, the masses that the condensate gives to the
//! gauge boson of dark fermion number, and the pairing strength that the exchange
//! of zeugons provides.
//!
//! THE MODEL (units: momentum cutoff k_max = 1).  Two members (+), (-) of mass
//! m_star, two spin states each; chemical potential mu_N; eps(k) = sqrt(k^2 + m_star^2);
//! reduced pairing interaction of strength G_pair.  For each momentum there are two kinds of
//! pairs: a pair of particles (energy 2 (eps - mu_N), dark fermion number +2) and a pair of
//! antiparticles (energy 2 (eps + mu_N), dark fermion number -2).  Each is described by a
//! "pseudospin" s = (sx, sy, sz) with sx - i sy = pair amplitude and
//!     particles:      sz = (occupation of the pair) - 1/2,     xi = eps - mu_N,
//!     antiparticles:  sz = 1/2 - (occupation of the pair),     xi = -(eps + mu_N).
//! The opposite definition for the antiparticles is forced by the dark fermion number: to
//! create a pair of antiparticles lowers it by 2, as to remove a pair of particles does, so
//! both couple to the pair field in the same way only with this definition; and then
//! 2 Sum_j W_j sz_j is the density of dark fermion number (up to a constant) for both kinds.
//! (CORRECTION, 5 December 2026: the first version of this program gave the antiparticles
//! xi = +(eps + mu_N).  The static quantities, which contain xi^2 only, were right; the mixing
//! of amplitude and phase and the motion in time were not.  Found by the check of Part I that
//! compares the kinetic coefficient of the phase with the thermodynamic value (1/8) dn_N/dmu_N.)
//! With the pair field Delta = Delta_1 + i Delta_2 the mean-field equations of motion are
//!     ds/dt = s x b,      b = (2 Delta_1, -2 Delta_2, -2 xi),
//!     Delta_1 =  G_pair * Sum_j W_j sx_j,     Delta_2 = -G_pair * Sum_j W_j sy_j,
//! where j runs over the nodes of the momentum integral and over the two branches and
//! W_j = 2 * (weight of the node) * k_j^2/(2 pi^2)   (the 2 counts the two spin orders of a pair).
//! Ground state: s = (Delta/(2E), 0, -xi/(2E)), E = sqrt(xi^2 + Delta^2), with the gap equation
//!     1/G_pair = Sum_j W_j/(2 E_j)        ( = Int_k [1/E_- + 1/E_+] ).
//! A change of the chemical potential shifts every xi by the same amount, xi -> xi - d(mu_N).
//!
//! PART I.  LINEAR RESPONSE OF THE GROUND STATE (frequency omega).  A small change (d1, d2) of
//! (Delta_1, Delta_2) obeys  K11 d1 + K12 d2 = 0,  K21 d1 + K22 d2 = 0  with
//!     K11 = (4 Delta^2 - omega^2) J(omega)          (amplitude channel)
//!     K22 = -omega^2 J(omega)                       (phase channel)
//!     K12 = -i omega M(omega) = -K21
//!     J = Sum_j W_j / (2 E_j (4 E_j^2 - omega^2)),     M = Sum_j W_j xi_j / (E_j (4 E_j^2 - omega^2))
//! (algebra: Wolfram program modes.wls).  The program computes
//!   - (1/2) V'' = K11(0), the curvature of the effective potential at its minimum;
//!   - Z_amp, defined by K11 = (1/2) V'' - (1/2) Z_amp omega^2 + ...: the coefficient of the
//!     kinetic term (1/2) Z_amp (d|Delta|/dt)^2 of the amplitude in a local Lagrangian;
//!   - the frequency sqrt(V''/Z_amp) that this local Lagrangian would give, against the exact
//!     zero of K11 at omega = 2 Delta_0;
//!   - the curve K11(omega)/K11(0), and the size of the mixing M with the phase channel;
//!   - a check of the whole construction: the kinetic coefficient of the phase that follows from the
//!     kernels after the amplitude is eliminated, Delta_0^2 J(0) + M(0)^2/(4 J(0)), must equal the
//!     thermodynamic value (1/8) dn_N/dmu_N.
//!
//! PART II.  MOTION AFTER A SMALL DISTURBANCE.  The system starts in the ground state that
//! belongs to the coupling G_i and moves with the coupling G_f = G_pair.  The equations above
//! are integrated with the second-order backward differentiation formula (BDF2; first step
//! with the trapezoidal rule).  For given Delta at the new time the equation of each
//! pseudospin is linear and is solved in closed form; the two unknowns (Delta_1, Delta_2)
//! are found by Newton's method.  Each run is made with N and 2N steps and extrapolated.
//! No Runge-Kutta method is used.
//! OUTPUT: |Delta(t)|; its late-time mean, the frequency of its oscillation (compared with
//! twice the late-time mean) and the power with which the oscillation dies away
//! (expected: 1/2).
//!
//! PART III.  GAUGE BOSONS AND THE PAIRING STRENGTH.
//!   - the mass that the condensate gives to the gauge boson B of dark fermion number:
//!     electric m_el = g_N sqrt(dn_N/dmu_N), magnetic m_mag = g_N sqrt(n_N/mu_N);
//!   - the screening mass of the zeugon in the unpaired gas: m_D^2 = (g_I^2/4)(2 k_F mu_N/pi^2);
//!   - the pairing strength from the exchange of one zeugon with that static screening,
//!     averaged over the Fermi surface:
//!         G_zeugon = (g_I^2/(32 k_F^2)) ln(1 + 4 k_F^2/m_D^2);
//!   - the gap that belongs to it, from the gap equation; for very small gaps from its
//!     exact weak-coupling form  1/G = 2 N_F ln(1/Delta) + C0,  N_F = k_F mu_N/(2 pi^2),
//!     with the constant C0 computed here.
//!
//! BUILD AND RUN (from code/rust/modes): cargo run --release
//! OUTPUT (folder reports/modes): results_rust.tsv, kernel_rust.tsv, quench_rust.tsv,
//! quench_small_rust.tsv, zeugon_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865; // mass of the dark spinor after the first breaking
const MU: f64 = 0.6; // chemical potential of dark fermion number (benchmark)
const G_PAIR: f64 = 12.0; // pairing coupling (benchmark)

// ----------------------------------------------------------------------------
// quadrature
// ----------------------------------------------------------------------------
/// nodes and weights of the n-point Gauss-Legendre rule on [a, b]
fn gauss_legendre(n: usize, a: f64, b: f64) -> (Vec<f64>, Vec<f64>) {
    let (mut xs, mut ws) = (vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        let mut x = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        let mut dp = 1.0;
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n {
                let p2 = ((2 * k - 1) as f64 * x * p1 - (k - 1) as f64 * p0) / k as f64;
                p0 = p1;
                p1 = p2;
            }
            dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            let dx = p1 / dp;
            x -= dx;
            if dx.abs() < 1e-15 {
                break;
            }
        }
        xs[i] = 0.5 * (a + b) + 0.5 * (b - a) * x;
        ws[i] = (b - a) / ((1.0 - x * x) * dp * dp);
    }
    (xs, ws)
}

/// The modes of the model: for each node of the momentum integral two entries (a pair of particles
/// and a pair of antiparticles), with xi and the weight W = 2 w k^2/(2 pi^2).
struct Modes {
    xi: Vec<f64>,
    w: Vec<f64>,
}
/// n nodes on [0, k_F] and n on [k_F, 1] (the integrands have a kink or a peak at k_F)
fn modes(n: usize) -> Modes {
    let kf = (MU * MU - M_STAR * M_STAR).sqrt();
    let (mut xi, mut w) = (Vec::new(), Vec::new());
    for (a, b) in [(0.0, kf), (kf, 1.0)] {
        let (ks, ws) = gauss_legendre(n, a, b);
        for (k, wk) in ks.iter().zip(ws.iter()) {
            let eps = (k * k + M_STAR * M_STAR).sqrt();
            let weight = 2.0 * wk * k * k / (2.0 * PI * PI);
            xi.push(eps - MU); // pair of particles
            w.push(weight);
            xi.push(-(eps + MU)); // pair of antiparticles (see the header)
            w.push(weight);
        }
    }
    Modes { xi, w }
}
impl Modes {
    fn sum<F: Fn(f64) -> f64>(&self, f: F) -> f64 {
        self.xi.iter().zip(self.w.iter()).map(|(&x, &w)| w * f(x)).sum()
    }
    /// the gap for the coupling g: root of 1/g = Sum W/(2E)
    fn gap(&self, g: f64) -> f64 {
        let f = |d: f64| self.sum(|x| 0.5 / (x * x + d * d).sqrt()) - 1.0 / g;
        let (mut lo, mut hi) = (1e-14, 2.0);
        if f(lo) < 0.0 {
            return 0.0;
        }
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if f(mid) > 0.0 { lo = mid } else { hi = mid }
        }
        0.5 * (lo + hi)
    }
}

// ----------------------------------------------------------------------------
// Part II: the equations of motion
// ----------------------------------------------------------------------------
#[derive(Clone)]
struct State {
    sx: Vec<f64>,
    sy: Vec<f64>,
    sz: Vec<f64>,
}
fn ground_state(md: &Modes, delta: f64) -> State {
    let n = md.xi.len();
    let mut s = State { sx: vec![0.0; n], sy: vec![0.0; n], sz: vec![0.0; n] };
    for j in 0..n {
        let e = (md.xi[j] * md.xi[j] + delta * delta).sqrt();
        s.sx[j] = 0.5 * delta / e;
        s.sz[j] = -0.5 * md.xi[j] / e;
    }
    s
}
fn pair_field(md: &Modes, s: &State, g: f64) -> (f64, f64) {
    let (mut a, mut b) = (0.0, 0.0);
    for j in 0..md.xi.len() {
        a += md.w[j] * s.sx[j];
        b += md.w[j] * s.sy[j];
    }
    (g * a, -g * b)
}
/// Solve s + beta (b x s) = c for s, b = (2 d1, -2 d2, -2 xi), for every mode; this is the implicit
/// step  s_new - beta (s_new x b) = c.  Returns the new state.
fn implicit_spins(md: &Modes, c: &State, beta: f64, d1: f64, d2: f64) -> State {
    let n = md.xi.len();
    let mut s = State { sx: vec![0.0; n], sy: vec![0.0; n], sz: vec![0.0; n] };
    for j in 0..n {
        let (bx, by, bz) = (2.0 * d1, -2.0 * d2, -2.0 * md.xi[j]);
        let (cx, cy, cz) = (c.sx[j], c.sy[j], c.sz[j]);
        let bc = bx * cx + by * cy + bz * cz;
        let (kx, ky, kz) = (by * cz - bz * cy, bz * cx - bx * cz, bx * cy - by * cx); // b x c
        let den = 1.0 + beta * beta * (bx * bx + by * by + bz * bz);
        s.sx[j] = (cx - beta * kx + beta * beta * bc * bx) / den;
        s.sy[j] = (cy - beta * ky + beta * beta * bc * by) / den;
        s.sz[j] = (cz - beta * kz + beta * beta * bc * bz) / den;
    }
    s
}
/// One implicit step: find (d1, d2) at the new time with  d = pair_field(implicit_spins(c, beta, d)).
fn implicit_step(md: &Modes, c: &State, beta: f64, g: f64, guess: (f64, f64)) -> (State, (f64, f64)) {
    let (mut d1, mut d2) = guess;
    let res = |d1: f64, d2: f64| {
        let s = implicit_spins(md, c, beta, d1, d2);
        let (p1, p2) = pair_field(md, &s, g);
        (d1 - p1, d2 - p2)
    };
    for _ in 0..50 {
        let (r1, r2) = res(d1, d2);
        let e = 1e-7;
        let (a1, a2) = res(d1 + e, d2);
        let (b1, b2) = res(d1, d2 + e);
        let (j11, j21, j12, j22) = ((a1 - r1) / e, (a2 - r2) / e, (b1 - r1) / e, (b2 - r2) / e);
        let det = j11 * j22 - j12 * j21;
        let (x1, x2) = ((r1 * j22 - r2 * j12) / det, (j11 * r2 - j21 * r1) / det);
        d1 -= x1;
        d2 -= x2;
        if x1.abs() < 1e-15 && x2.abs() < 1e-15 {
            break;
        }
    }
    (implicit_spins(md, c, beta, d1, d2), (d1, d2))
}
/// derivative ds/dt = s x b for the state s with its own pair field
fn rhs(md: &Modes, s: &State, g: f64) -> State {
    let (d1, d2) = pair_field(md, s, g);
    let n = md.xi.len();
    let mut f = State { sx: vec![0.0; n], sy: vec![0.0; n], sz: vec![0.0; n] };
    for j in 0..n {
        let (bx, by, bz) = (2.0 * d1, -2.0 * d2, -2.0 * md.xi[j]);
        f.sx[j] = s.sy[j] * bz - s.sz[j] * by;
        f.sy[j] = s.sz[j] * bx - s.sx[j] * bz;
        f.sz[j] = s.sx[j] * by - s.sy[j] * bx;
    }
    f
}
/// Integrate from the ground state of coupling g_i with the coupling g_f up to time t_end with
/// `steps` steps; returns |Delta| at every `every`-th step (including t = 0).
fn evolve(md: &Modes, g_i: f64, g_f: f64, t_end: f64, steps: usize, every: usize) -> Vec<f64> {
    let h = t_end / steps as f64;
    let n = md.xi.len();
    let mut prev = ground_state(md, md.gap(g_i));
    let mut out = Vec::new();
    let (d1, d2) = pair_field(md, &prev, g_f);
    out.push((d1 * d1 + d2 * d2).sqrt());
    // first step: trapezoidal rule,  s1 - (h/2) f(s1) = s0 + (h/2) f(s0)
    let f0 = rhs(md, &prev, g_f);
    let mut c = prev.clone();
    for j in 0..n {
        c.sx[j] += 0.5 * h * f0.sx[j];
        c.sy[j] += 0.5 * h * f0.sy[j];
        c.sz[j] += 0.5 * h * f0.sz[j];
    }
    let (mut cur, mut d) = implicit_step(md, &c, 0.5 * h, g_f, (d1, d2));
    if every == 1 {
        out.push((d.0 * d.0 + d.1 * d.1).sqrt());
    }
    let mut d_prev = (d1, d2);
    for i in 2..=steps {
        // BDF2:  s_new - (2h/3) f(s_new) = (4 s_cur - s_prev)/3
        for j in 0..n {
            c.sx[j] = (4.0 * cur.sx[j] - prev.sx[j]) / 3.0;
            c.sy[j] = (4.0 * cur.sy[j] - prev.sy[j]) / 3.0;
            c.sz[j] = (4.0 * cur.sz[j] - prev.sz[j]) / 3.0;
        }
        let guess = (2.0 * d.0 - d_prev.0, 2.0 * d.1 - d_prev.1);
        let (new, d_new) = implicit_step(md, &c, 2.0 * h / 3.0, g_f, guess);
        prev = cur;
        cur = new;
        d_prev = d;
        d = d_new;
        if i % every == 0 {
            out.push((d.0 * d.0 + d.1 * d.1).sqrt());
        }
    }
    out
}
/// |Delta(t)| at the times i * dt_out, extrapolated from runs with `steps` and 2 `steps` steps
fn evolve_extrapolated(md: &Modes, g_i: f64, g_f: f64, t_end: f64, steps: usize, every: usize) -> (Vec<f64>, f64) {
    let a = evolve(md, g_i, g_f, t_end, steps, every);
    let b = evolve(md, g_i, g_f, t_end, 2 * steps, 2 * every);
    let mut worst = 0.0_f64;
    let out = a
        .iter()
        .zip(b.iter())
        .map(|(&x, &y)| {
            worst = worst.max((y - x).abs() / 3.0);
            (4.0 * y - x) / 3.0
        })
        .collect();
    (out, worst)
}

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/modes/");
    let mut ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        if v != 0.0 && (v.abs() < 1e-3 || v.abs() >= 1e6) {
            println!("{:<100}{:>18.8e}", name, v);
        } else {
            println!("{:<100}{:>18.10}", name, v);
        }
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };
    let kf = (MU * MU - M_STAR * M_STAR).sqrt();

    // ---------------- Part I ----------------
    let fine = modes(1200);
    let d0 = fine.gap(G_PAIR);
    show("I. gap Delta_0 (benchmark), from the gap equation on the fine set of modes", d0, &mut res);
    ok &= (d0 - 0.0943713398).abs() < 2e-9;
    let d0_half = modes(600).gap(G_PAIR);
    show("I. check of the quadrature: Delta_0 with half as many modes, difference", d0_half - d0, &mut res);
    let e = |x: f64| (x * x + d0 * d0).sqrt();
    let half_vpp = d0 * d0 * fine.sum(|x| 0.5 / e(x).powi(3));
    show("I. (1/2) V'' = Delta_0^2 Sum W/(2 E^3): curvature of the effective potential at the minimum", half_vpp, &mut res);
    let z_amp = fine.sum(|x| x * x / (4.0 * e(x).powi(5)));
    show("I. Z_amp = Sum W xi^2/(4 E^5): coefficient of the kinetic term of the amplitude", z_amp, &mut res);
    let w_loc = (2.0 * half_vpp / z_amp).sqrt();
    show("I. frequency sqrt(V''/Z_amp) of the local Lagrangian", w_loc, &mut res);
    show("I. the same in units of Delta_0 (weak-coupling value: sqrt(12) = 3.4641)", w_loc / d0, &mut res);
    show("I. exact zero of the amplitude channel: 2 Delta_0", 2.0 * d0, &mut res);
    let jj = |om: f64| fine.sum(|x| 0.5 / (e(x) * (4.0 * e(x) * e(x) - om * om)));
    let mm = |om: f64| fine.sum(|x| x / (e(x) * (4.0 * e(x) * e(x) - om * om)));
    let k11 = |om: f64| (4.0 * d0 * d0 - om * om) * jj(om);
    show("I. check: K11(0) - (1/2) V''", k11(0.0) - half_vpp, &mut res);
    // check of Z_amp by a difference quotient of K11
    let om = 0.02 * d0;
    let z_num = 2.0 * (k11(0.0) - k11(om)) / (om * om);
    show("I. check: Z_amp from the difference quotient of K11, relative difference", z_num / z_amp - 1.0, &mut res);
    ok &= (z_num / z_amp - 1.0).abs() < 1e-3;
    show("I. mixing with the phase channel at omega = 0: M(0)^2/(4 Delta_0^2 J(0)^2)", mm(0.0).powi(2) / (4.0 * d0 * d0 * jj(0.0).powi(2)), &mut res);
    // the coefficients of the Lagrangian of slow changes (Wolfram check L10):
    //   (1/2) Z_amp (d|Delta|/dt)^2 + Delta_0^2 J(0) (dphi/dt)^2 - 2 Delta_0 X(0) (|Delta| - Delta_0) dphi/dt
    // (the sum called M in this program is called X in the document)
    show("I. J(0) = Sum W/(8 E^3)", jj(0.0), &mut res);
    show("I. X(0) = Sum W xi/(4 E^3) (with its sign)", mm(0.0), &mut res);
    show("I. coefficient Delta_0^2 J(0) of (dphi/dt)^2", d0 * d0 * jj(0.0), &mut res);
    show("I. coefficient 2 Delta_0 X(0) of the term that couples amplitude and phase", 2.0 * d0 * mm(0.0), &mut res);
    let dgap_kernels = mm(0.0) / (2.0 * d0 * jj(0.0));
    show("I. dDelta_0/dmu_N from the kernels: X(0)/(2 Delta_0 J(0))", dgap_kernels, &mut res);
    let phase_kin = d0 * d0 * jj(0.0) + mm(0.0).powi(2) / (4.0 * jj(0.0));
    show("I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0))", phase_kin, &mut res);
    let mut kern = String::from("omega/(2 Delta_0)\tK11/K11(0)\tlocal approximation 1 - Z omega^2/V''\tM^2/((4 Delta_0^2 - omega^2) J^2)\n");
    // equal steps up to 0.98, then points that approach the threshold (the kernel falls there like a square root)
    let mut xs: Vec<f64> = (0..=98).map(|i| i as f64 * 0.01).collect();
    xs.extend([0.985, 0.99, 0.993, 0.996, 0.998, 0.999, 0.9995, 0.9998, 0.9999]);
    for x in xs {
        let om = 2.0 * d0 * x;
        let _ = writeln!(kern, "{:.4}\t{:.8}\t{:.8}\t{:.8}", x, k11(om) / half_vpp, 1.0 - 0.5 * z_amp * om * om / half_vpp,
            mm(om).powi(2) / ((4.0 * d0 * d0 - om * om) * jj(om).powi(2)));
    }
    // the square-root law at the threshold: K11/K11(0) divided by sqrt(1 - x^2) tends to a constant
    for x in [0.99, 0.999, 0.9999] {
        let om = 2.0 * d0 * x;
        show(&format!("I. K11/K11(0) / sqrt(1 - x^2) at x = omega/(2 Delta_0) = {x}"), k11(om) / half_vpp / (1.0 - x * x).sqrt(), &mut res);
    }
    std::fs::write(format!("{dir}kernel_rust.tsv"), kern).expect("write");
    for x in [0.5, 0.9, 0.98] {
        show(&format!("I. K11/K11(0) at omega = {x} * 2 Delta_0"), k11(2.0 * d0 * x) / half_vpp, &mut res);
    }

    // ---------------- Part II ----------------
    // (a) a small system, for the comparison with the Python and Wolfram programs
    let small = modes(20);
    let (g_i, g_f) = (11.8, G_PAIR);
    show("II. small system (20 + 20 nodes): gap for G_i = 11.8", small.gap(g_i), &mut res);
    show("II. small system: gap for G_f = 12", small.gap(g_f), &mut res);
    let (ts, err) = evolve_extrapolated(&small, g_i, g_f, 40.0, 16000, 2000);
    let mut qs = String::from("t\t|Delta|\n");
    for (i, v) in ts.iter().enumerate() {
        let t = i as f64 * 5.0;
        show(&format!("II. small system: |Delta| at t = {t}"), *v, &mut res);
        let _ = writeln!(qs, "{}\t{:.12e}", t, v);
    }
    show("II. small system: largest extrapolation error estimate", err, &mut res);
    ok &= err < 1e-7;
    std::fs::write(format!("{dir}quench_small_rust.tsv"), qs).expect("write");

    // (b) the large system: the long run
    let big = modes(400);
    let (di, df) = (big.gap(g_i), big.gap(g_f));
    show("II. large system (400 + 400 nodes): gap for G_i = 11.8", di, &mut res);
    show("II. large system: gap for G_f = 12", df, &mut res);
    let (t_end, steps, every) = (800.0, 160000, 50); // output every 0.25
    let (series, err) = evolve_extrapolated(&big, g_i, g_f, t_end, steps, every);
    show("II. large system: largest extrapolation error estimate of |Delta(t)|", err, &mut res);
    ok &= err < 1e-6;
    let dt = t_end / (steps / every) as f64;
    let mut q = String::from("t\t|Delta|\n");
    for (i, v) in series.iter().enumerate() {
        let _ = writeln!(q, "{:.2}\t{:.10e}", i as f64 * dt, v);
    }
    std::fs::write(format!("{dir}quench_rust.tsv"), q).expect("write");
    // late-time analysis: local maxima and minima by parabolic interpolation
    let mut ext: Vec<(f64, f64, bool)> = Vec::new(); // (time, value, is maximum)
    for i in 1..series.len() - 1 {
        let (a, b, c) = (series[i - 1], series[i], series[i + 1]);
        if (b > a && b >= c) || (b < a && b <= c) {
            let den = a - 2.0 * b + c;
            let shift = if den != 0.0 { 0.5 * (a - c) / den } else { 0.0 };
            let t = (i as f64 + shift) * dt;
            let v = b - 0.25 * (a - c) * shift;
            if t >= 100.0 {
                ext.push((t, v, b > a));
            }
        }
    }
    // the mean value: average of the mid-points of neighbouring extrema
    let mids: Vec<f64> = ext.windows(2).map(|p| 0.5 * (p[0].1 + p[1].1)).collect();
    let d_inf = mids.iter().sum::<f64>() / mids.len() as f64;
    show("II. large system: late-time mean of |Delta|, Delta_inf (100 <= t <= 800)", d_inf, &mut res);
    show("II. large system: Delta_inf / (gap of the final coupling) - 1", d_inf / df - 1.0, &mut res);
    // the frequency in two windows: it must approach 2 Delta_inf
    for (lo, hi) in [(100.0, 400.0), (400.0, 800.0)] {
        let maxima: Vec<&(f64, f64, bool)> = ext.iter().filter(|e| e.2 && e.0 >= lo && e.0 <= hi).collect();
        let period = (maxima.last().unwrap().0 - maxima[0].0) / (maxima.len() - 1) as f64;
        let omega = 2.0 * PI / period;
        show(&format!("II. large system, {lo} <= t <= {hi}: number of maxima"), maxima.len() as f64, &mut res);
        show(&format!("II. large system, {lo} <= t <= {hi}: frequency of the oscillation"), omega, &mut res);
        show(&format!("II. large system, {lo} <= t <= {hi}: frequency / (2 Delta_inf)"), omega / (2.0 * d_inf), &mut res);
        ok &= (omega / (2.0 * d_inf) - 1.0).abs() < 0.01;
    }
    // decay: half the difference of neighbouring extrema against the time, least squares in logarithms
    let (mut s1, mut sx, mut sxx, mut sy, mut sxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in ext.windows(2) {
        let (t, a) = (0.5 * (p[0].0 + p[1].0), 0.5 * (p[0].1 - p[1].1).abs());
        let (x, y) = (t.ln(), a.ln());
        s1 += 1.0;
        sx += x;
        sxx += x * x;
        sy += y;
        sxy += x * y;
    }
    let slope = (s1 * sxy - sx * sy) / (s1 * sxx - sx * sx);
    show("II. large system: power p of the decay, amplitude ~ t^(-p) (expected 0.5), 100 <= t <= 800", -slope, &mut res);
    ok &= (-slope - 0.5).abs() < 0.05;
    show("II. large system: amplitude times sqrt(t) at the first extremum used", 0.5 * (ext[0].1 - ext[1].1).abs() * (0.5 * (ext[0].0 + ext[1].0)).sqrt(), &mut res);
    let m = ext.len();
    show("II. large system: amplitude times sqrt(t) at the last extremum used", 0.5 * (ext[m - 2].1 - ext[m - 1].1).abs() * (0.5 * (ext[m - 2].0 + ext[m - 1].0)).sqrt(), &mut res);
    show("II. large system: first extremum used, time", ext[0].0, &mut res);
    show("II. large system: last extremum used, time", ext[m - 1].0, &mut res);

    // ---------------- Part III ----------------
    // density and its derivative in the paired state (benchmark); modes for another chemical potential
    let dens_gap = |mu: f64| -> (f64, f64) {
        // n_N = 2 Int_k [(1 - xi_-/E_-) - (1 - xi_+/E_+)] with the gap of that chemical potential
        let kfm = (mu * mu - M_STAR * M_STAR).sqrt();
        let mut pts: Vec<(f64, f64)> = Vec::new();
        for (a, b) in [(0.0, kfm), (kfm, 1.0)] {
            let (ks, ws) = gauss_legendre(600, a, b);
            for (k, w) in ks.iter().zip(ws.iter()) {
                pts.push((*k, *w * k * k / (2.0 * PI * PI)));
            }
        }
        let gapf = |d: f64| -> f64 {
            pts.iter().map(|(k, w)| {
                let eps = (k * k + M_STAR * M_STAR).sqrt();
                w * (1.0 / ((eps - mu).powi(2) + d * d).sqrt() + 1.0 / ((eps + mu).powi(2) + d * d).sqrt())
            }).sum::<f64>() - 1.0 / G_PAIR
        };
        let (mut lo, mut hi) = (1e-12, 2.0);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if gapf(mid) > 0.0 { lo = mid } else { hi = mid }
        }
        let d = 0.5 * (lo + hi);
        let n: f64 = pts.iter().map(|(k, w)| {
            let eps = (k * k + M_STAR * M_STAR).sqrt();
            let (xm, xp) = (eps - mu, eps + mu);
            2.0 * w * ((1.0 - xm / (xm * xm + d * d).sqrt()) - (1.0 - xp / (xp * xp + d * d).sqrt()))
        }).sum();
        (n, d)
    };
    let n0 = dens_gap(MU).0;
    let hh = 1e-4;
    let (up, down) = (dens_gap(MU + hh), dens_gap(MU - hh));
    let dn = (up.0 - down.0) / (2.0 * hh);
    // a second check of the sign and size of X(0): the gap as a function of the chemical potential
    let dgap_numeric = (up.1 - down.1) / (2.0 * hh);
    show("III. check: dDelta_0/dmu_N from the gap equation at mu_N +- 0.0001", dgap_numeric, &mut res);
    show("III. check: (dDelta_0/dmu_N from the kernels) / (from the gap equation) - 1", dgap_kernels / dgap_numeric - 1.0, &mut res);
    ok &= (dgap_kernels / dgap_numeric - 1.0).abs() < 1e-5;
    show("III. density n_N of the superfluid (benchmark)", n0, &mut res);
    show("III. dn_N/dmu_N", dn, &mut res);
    show("III. check: (1/8) dn_N/dmu_N", dn / 8.0, &mut res);
    // the coefficient of (grad phi)^2 in the Lagrangian of the phase: (n_N/(2 mu_N)) (1/2)^2
    show("III. coefficient of the gradient term of the phase, n_N/(8 mu_N)", n0 / (8.0 * MU), &mut res);
    show("III. check: kinetic coefficient of the phase from the kernels / ((1/8) dn_N/dmu_N) - 1", phase_kin / (dn / 8.0) - 1.0, &mut res);
    ok &= (phase_kin / (dn / 8.0) - 1.0).abs() < 1e-6;
    show("III. electric mass of the boson B in the superfluid, m_el/g_N = sqrt(dn_N/dmu_N)", dn.sqrt(), &mut res);
    show("III. magnetic mass of the boson B in the superfluid, m_mag/g_N = sqrt(n_N/mu_N)", (n0 / MU).sqrt(), &mut res);
    show("III. penetration depth of the field of B, g_N/m_mag (units 1/k_max)", (MU / n0).sqrt(), &mut res);
    ok &= (n0 - 0.0070383618).abs() < 1e-8;
    // the unpaired gas: density of states and the screening mass of the zeugon
    let nf = kf * MU / (2.0 * PI * PI);
    let dn_normal = 2.0 * kf * MU / (PI * PI);
    show("III. Fermi momentum k_F", kf, &mut res);
    show("III. density of states per mode at the Fermi surface, N_F = k_F mu_N/(2 pi^2)", nf, &mut res);
    show("III. unpaired gas: dn_N/dmu_N = 2 k_F mu_N/pi^2", dn_normal, &mut res);
    show("III. screening mass of the zeugon in the unpaired gas, m_D/g_I = sqrt(dn/dmu)/2", 0.5 * dn_normal.sqrt(), &mut res);
    // the constant C0 of the weak-coupling gap equation 1/G = 2 N_F ln(1/Delta) + C0
    let (xi_a, xi_b) = (MU - M_STAR, (1.0 + M_STAR * M_STAR).sqrt() - MU);
    let mut c0 = nf * (4.0 * xi_a * xi_b).ln();
    for (a, b) in [(0.0, kf), (kf, 1.0)] {
        let (ks, ws) = gauss_legendre(600, a, b);
        for (k, w) in ks.iter().zip(ws.iter()) {
            let eps = (k * k + M_STAR * M_STAR).sqrt();
            c0 += w * (k * k / (2.0 * PI * PI) - nf * k / eps) / (eps - MU).abs(); // particle branch, singular part removed
            c0 += w * k * k / (2.0 * PI * PI) / (eps + MU); // antiparticle branch
        }
    }
    show("III. constant C0 of the weak-coupling form 1/G = 2 N_F ln(1/Delta) + C0", c0, &mut res);
    let weak = |g: f64| (-(1.0 / g - c0) / (2.0 * nf)).exp();
    // check of the weak-coupling form against the full gap equation
    for g in [3.0, 4.0, 6.0] {
        let full = fine.gap(g);
        show(&format!("III. check, G = {g}: gap from the full gap equation"), full, &mut res);
        show(&format!("III. check, G = {g}: weak-coupling form / full - 1"), weak(g) / full - 1.0, &mut res);
    }
    ok &= (weak(3.0) / fine.gap(3.0) - 1.0).abs() < 0.01;
    let mut zt = String::from("g_I\talpha_Z = g_I^2/(16 pi)\tm_D\tG_zeugon\tgap\tlog10(gap)\n");
    for gi in [0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0] {
        let md2 = 0.25 * gi * gi * dn_normal;
        let gz = gi * gi / (32.0 * kf * kf) * (1.0 + 4.0 * kf * kf / md2).ln();
        let log10_gap = -(1.0 / gz - c0) / (2.0 * nf) / std::f64::consts::LN_10;
        let gap = if gz > 2.5 { fine.gap(gz) } else { weak(gz) };
        let lg = if gz > 2.5 { gap.log10() } else { log10_gap };
        println!("III. g_I = {:<4} alpha_Z = {:.5}  m_D = {:.5}  G_zeugon = {:.5}  log10(gap) = {:.3}", gi, gi * gi / (16.0 * PI), md2.sqrt(), gz, lg);
        let _ = writeln!(zt, "{}\t{:.8}\t{:.8}\t{:.8}\t{:.6e}\t{:.6}", gi, gi * gi / (16.0 * PI), md2.sqrt(), gz, gap, lg);
        let _ = writeln!(res, "III. g_I = {gi}: G_zeugon\t{:.12e}", gz);
        let _ = writeln!(res, "III. g_I = {gi}: log10(gap)\t{:.12e}", lg);
    }
    std::fs::write(format!("{dir}zeugon_rust.tsv"), zt).expect("write");
    show("III. largest G_zeugon for any g_I (limit of very strong coupling): 1/(2 dn/dmu)", 1.0 / (2.0 * dn_normal), &mut res);
    show("III. coupling G for which the gap equals the benchmark gap (by definition)", G_PAIR, &mut res);

    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(res, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{dir}results_rust.tsv"), res).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
