//! pair_bound -- PROJECT gq: one member (+) and one member (-) of the dark spinor as a bound state
//! of two slow particles held together by the zeugon, in the state of spin zero (the pair of the
//! project) and in the state of spin one.
//!
//! THE FORCES (checks F7, F8 of the Wolfram program check_pair_forces.wls and W3 to W8 of
//! check_pair_spin1.wls; the gauge coupling g_N of dark fermion number is set to zero).  At the distance r,
//! without orbital angular momentum:
//!     spin zero:  V(r) = -(alpha_Z/r) [1 - gamma_0 exp(-m_Y r)] + V_c0 delta^3(r),
//!                 gamma_0 = 2 (1 + sin^2 theta_star),          V_c0 = 1/(2 f^2) - G_P sin^2 theta_star ;
//!     spin one:   V(r) = -(alpha_Z/r) [1 - gamma_1 exp(-m_Y r)] + V_c1 delta^3(r) + (tensor force),
//!                 gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star,   V_c1 = 1/(6 f^2) - G_P sin^2 theta_star ;
//!     alpha_Z = g_I^2/(16 pi): the attraction of the zeugon is the same in both; the repulsion of the two heavy
//!     bosons of mass m_Y and their contact term are about three times weaker for spin one.
//!     The tensor force acts in the states of spin one only.  It is  V_T(r) Ten  with the tensor operator
//!     Ten = 3 (sigma1.n)(sigma2.n) - sigma1.sigma2  (n: the direction from one particle to the other) and
//!         V_T(r) = -(2/3) sin^2 theta_star (alpha_Z/r) (1 + 3/(m_Y r) + 3/(m_Y r)^2) exp(-m_Y r) ;
//!     it couples the state without orbital angular momentum (radial function u) to the state with orbital
//!     angular momentum two (radial function w), with the matrix {{0, sqrt8}, {sqrt8, -2}} (check W8).
//! With the reduced mass m_star/2 the Schroedinger equation of the relative motion is
//!     -(1/m_star) Laplace psi + V psi = -E_b psi      (E_b > 0: the binding energy).
//! UNITS OF THE PAIR.  Length: the Bohr radius r_B = 2/(alpha_Z m_star) = 32 pi/(g_I^2 m_star);
//! energy: the Rydberg energy E_Ry = alpha_Z^2 m_star/4 = 1/(m_star r_B^2).  With rho = r/r_B,
//! eps = E_b/E_Ry, sigma = m_Y r_B = 32 pi (m_Y/g_I)/(g_I m_star), and without the contact terms:
//!     one state:   u'' = [ -(2/rho)(1 - gamma exp(-sigma rho)) + eps ] u,     u(0) = 0,  u -> 0 at infinity;
//!     spin one with the tensor force, v_C = -(2/rho)(1 - gamma_1 exp(-sigma rho)),
//!                  v_T = -(4/3) sin^2 theta_star (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho):
//!         u'' = [ v_C + eps ] u + sqrt8 v_T w ,
//!         w'' = [ 6/rho^2 + v_C - 2 v_T + eps ] w + sqrt8 v_T u .
//! For gamma = 0 the first is the hydrogen problem: eps = 1 for the ground state and 1/4 for the next state.
//!
//! THE CONTACT TERMS (an estimate).  A force of zero range acts on slow particles only through its
//! scattering length.  For the contact potential V_c delta^3(r), cut off at the momentum k_max = 1 and
//! with the kinetic energy q^2/m_star of the relative motion, the sum of all repeated scatterings gives
//!     r_c = (m_star V_c/(4 pi)) / (1 + m_star V_c k_max/(2 pi^2)) ;
//! a second value is computed with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star) in its place, to show
//! how much the estimate depends on the treatment of the fast particles.  A positive scattering length r_c
//! acts like a hard core of that radius: the boundary condition u(0) = 0 is replaced by u(r_c/r_B) = 0.
//! THE TENSOR FORCE AND THE HARD CORE.  At distances below 1/m_Y the tensor force grows like 1/r^3:
//! V_T -> -[1/(2 f^2)]/(4 pi r^3), the same for every g_I.  A force that attracts like 1/r^3 has no lowest
//! state unless something stops it at short distance; in the model that is the momentum cutoff k_max.  Here a
//! hard core of a chosen radius (1, 1.5, 2 and 3 times 1/k_max) stands for it, in both spin states alike, and
//! the result is shown as a function of that radius: it is an estimate, and it depends on the radius.
//! TWO LIKE MEMBERS (for comparison).  Their potential energy is +alpha_Z/r - G_P sin^2 theta_star delta^3(r):
//! the zeugon repels them at every distance, the heavy bosons do not act between them (check F6), and the
//! potential attracts at contact.  A contact attraction of the strength V binds two particles only if
//! 1 + m_star V k_max/(2 pi^2) < 0, that is, if |V| > 2 pi^2/(m_star k_max); the program prints both numbers.
//!
//! METHOD, ONE STATE.  The radius is written rho = exp(t) and the function w(t) = u(rho)/sqrt(rho) is used; then
//!     d^2 w/dt^2 = Q(t) w,      Q = rho^2 F(rho) + 1/4,      F = -(2/rho)(1 - gamma exp(-sigma rho)) + eps,
//! an equation without a singular point.  It is solved by Numerov's three-term recurrence on a uniform
//! grid in t of step dt,
//!     w[n+1] (1 - dt^2 Q[n+1]/12) = 2 w[n] (1 + 5 dt^2 Q[n]/12) - w[n-1] (1 - dt^2 Q[n-1]/12),
//! started at rho = 1e-8 from the power series of the regular solution (or at the hard core, where w = 0).
//! For a trial value of eps the solution is followed outward and its nodes are counted; the eigenvalue
//! number n (0: the ground state) is the value of eps at which the count changes from n to n+1, found by
//! bisection.  Every eigenvalue is computed with the steps dt, dt/2 and dt/4 (dt = 0.004) and extrapolated
//! (the error of the recurrence is of the order dt^4), and once more with a larger outer radius.
//! METHOD, TWO COUPLED STATES.  The same recurrence for the pair y = (u, w)/sqrt(rho), where Q is a symmetric
//! 2x2 matrix, in the form of Johnson: with T[n] = dt^2 Q[n]/12 and F[n] = (1 - T[n]) y[n] for two independent
//! solutions that vanish at the hard core (F is then a 2x2 matrix), the ratio R[n] = F[n+1] F[n]^-1 obeys
//!     R[n] = U[n] - R[n-1]^-1 ,      U[n] = 12 (1 - T[n])^-1 - 10 ,      R[1] = U[1] ,
//! and R[n] is a symmetric matrix.  The number of states that are bound more strongly than the trial value eps
//! is the number of negative eigenvalues of all the R[n] together (for one state: the number of nodes).
//! No Runge-Kutta method is used.
//!
//! CHECKS printed by the program:
//!   K1  gamma = 0 (hydrogen): eps = 1 and 1/4
//!   K2  a weak heavy-boson term (gamma = 0.01): eps = 1 - 8 gamma/(2 + sigma)^2 to first order
//!   K3  the two extrapolated values of every eigenvalue differ by less than 2e-9, and a larger outer radius
//!       changes no eigenvalue by more than 2e-9
//!   K4  a small hard core in the hydrogen problem: eps = 1 - 4 (r_c/r_B) to first order
//!   K5  the program for two coupled states, with the tensor force switched off, gives the same eigenvalues as
//!       the program for one state (to 2e-9), and it finds the state with orbital angular momentum two of the
//!       hydrogen problem at eps = 1/9
//!   K6  for every gauge coupling and every radius of the hard core the pair of spin one is bound more
//!       strongly than the pair of spin zero, already without the tensor force; and the tensor force
//!       increases its binding energy further (as the variational principle demands)
//!
//! RUN (from the folder code/rust/pair_bound):  cargo run --release
//! OUTPUT: reports/pair/bound_rust.tsv (quantity, value), reports/pair/bound_table_rust.tsv (one row for each
//! gauge coupling), reports/pair/bound_scan_rust.tsv (the binding energy as a function of sigma),
//! reports/pair/bound_wave_rust.tsv (potential and radial function for the figure),
//! reports/pair/bound_spin_rust.tsv (spin zero and spin one for each gauge coupling and each radius of the core),
//! reports/pair/bound_spin1_central_rust.tsv (spin one with the central force only, one row for each gauge coupling),
//! reports/pair/bound_core_scan_rust.tsv (the binding energies as functions of the radius of the hard core, for a figure).
//! The program uses the Rust standard library only.

use std::fs;
use std::io::Write;

const PI: f64 = std::f64::consts::PI;

/// The problem: strength gamma and inverse range sigma of the heavy-boson term, radius of the hard core.
#[derive(Clone, Copy)]
struct Problem {
    gamma: f64,
    sigma: f64,
    core: f64,
}
impl Problem {
    /// the potential in units of the Rydberg energy: -(2/rho)(1 - gamma exp(-sigma rho))
    fn pot(&self, rho: f64) -> f64 {
        -(2.0 / rho) * (1.0 - self.gamma * (-self.sigma * rho).exp())
    }
    /// its derivative with respect to rho
    fn dpot(&self, rho: f64) -> f64 {
        let e = (-self.sigma * rho).exp();
        (2.0 / (rho * rho)) * (1.0 - self.gamma * e) - (2.0 / rho) * self.gamma * self.sigma * e
    }
}

/// The regular solution near the origin as a power series: u = rho + a2 rho^2 + ..., from the expansion
/// F = c[-1]/rho + c[0] + c[1] rho + ...  of  F = -(2/rho)(1 - gamma exp(-sigma rho)) + eps.
fn series_u(p: &Problem, eps: f64, rho: f64) -> f64 {
    const NT: usize = 14;
    // c[j] is the coefficient of rho^(j-1) in F, j = 0..NT
    let mut c = [0.0_f64; NT + 1];
    c[0] = -2.0 * (1.0 - p.gamma);
    let mut term = 2.0 * p.gamma; // 2 gamma (-sigma)^j / j!  for the power rho^(j-1)
    for j in 1..=NT {
        term *= -p.sigma / (j as f64);
        c[j] = term;
    }
    c[1] += eps;
    // a[n] is the coefficient of rho^n in u, a[1] = 1;  n (n-1) a[n] = sum_{j=0}^{n-2} c[j] a[n-1-j]
    let mut a = [0.0_f64; NT + 2];
    a[1] = 1.0;
    for n in 2..=NT {
        let mut s = 0.0;
        for j in 0..=(n - 2) {
            s += c[j] * a[n - 1 - j];
        }
        a[n] = s / ((n * (n - 1)) as f64);
    }
    let mut s = 0.0;
    for n in (1..=NT).rev() {
        s = s * rho + a[n];
    }
    s * rho
}

/// The grid.  The radius is rho = exp(t), and t runs with the uniform step dt from t0 = ln(rho_start)
/// to ln(rho_max).  For the function w(t) = u(rho)/sqrt(rho) the equation u'' = F u becomes
///     d^2 w/dt^2 = Q(t) w,      Q = rho^2 F(rho) + 1/4 ,
/// which has no singular point, so that the error of Numerov's recurrence is a smooth function of dt.
/// rho_start is the radius of the hard core, or 1e-8 when there is none.
struct Grid {
    dt: f64,
    rho: Vec<f64>,
    qa: Vec<f64>, // rho^2 V + 1/4
    qb: Vec<f64>, // rho^2  (the coefficient of eps in Q)
}
const RHO_MIN: f64 = 1.0e-8;
fn grid(p: &Problem, dt: f64, rho_max: f64) -> Grid {
    let start = if p.core > 0.0 { p.core } else { RHO_MIN };
    let t0 = start.ln();
    let m = ((rho_max.ln() - t0) / dt).round() as usize;
    let mut rho = Vec::with_capacity(m + 1);
    let mut qa = Vec::with_capacity(m + 1);
    let mut qb = Vec::with_capacity(m + 1);
    for i in 0..=m {
        let r = (t0 + (i as f64) * dt).exp();
        rho.push(r);
        qa.push(r * r * p.pot(r) + 0.25);
        qb.push(r * r);
    }
    Grid { dt, rho, qa, qb }
}

/// Follow the solution outward for the trial value eps; return the number of nodes.  If store is given,
/// the values of u = sqrt(rho) w on the grid are written into it.
fn shoot(p: &Problem, g: &Grid, eps: f64, mut store: Option<&mut Vec<f64>>) -> usize {
    let m = g.rho.len() - 1;
    let dt = g.dt;
    let q = |i: usize| g.qa[i] + eps * g.qb[i];
    // the first two values
    let (w0, w1) = if p.core > 0.0 {
        // w(t0) = 0, slope 1:  w = s + Q s^3/6 + Q' s^4/12,  Q' = dQ/dt = rho (2 rho (V + eps) + rho^2 V')
        let r = p.core;
        let q0 = q(0);
        let dq = r * (2.0 * r * (p.pot(r) + eps) + r * r * p.dpot(r));
        (0.0, dt + q0 * dt * dt * dt / 6.0 + dq * dt * dt * dt * dt / 12.0)
    } else {
        (series_u(p, eps, g.rho[0]) / g.rho[0].sqrt(), series_u(p, eps, g.rho[1]) / g.rho[1].sqrt())
    };
    let h2 = dt * dt / 12.0;
    let mut wm = w0;
    let mut wc = w1;
    let mut nodes = 0usize;
    if let Some(s) = store.as_deref_mut() {
        s.clear();
        s.push(w0 * g.rho[0].sqrt());
        s.push(w1 * g.rho[1].sqrt());
    }
    let mut qm = q(0);
    let mut qc = q(1);
    for i in 2..=m {
        let qp = q(i);
        let wp = (2.0 * wc * (1.0 + 5.0 * h2 * qc) - wm * (1.0 - h2 * qm)) / (1.0 - h2 * qp);
        if (wp > 0.0) != (wc > 0.0) && wc != 0.0 {
            nodes += 1;
        }
        wm = wc;
        wc = wp;
        qm = qc;
        qc = qp;
        if wc.abs() > 1e120 {
            wm *= 1e-120;
            wc *= 1e-120;
            if let Some(s) = store.as_deref_mut() {
                for x in s.iter_mut() {
                    *x *= 1e-120;
                }
            }
        }
        if let Some(s) = store.as_deref_mut() {
            s.push(wc * g.rho[i].sqrt());
        }
    }
    nodes
}

/// The eigenvalue number `level` (0: ground state) for the step dt and the outer radius rho_max.
fn eigen_h(p: &Problem, level: usize, dt: f64, rho_max: f64) -> f64 {
    let g = grid(p, dt, rho_max);
    let mut lo = 1e-6; // at least level+1 nodes
    let mut hi = 4.0; // no node
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if shoot(p, &g, mid, None) <= level {
            hi = mid;
        } else {
            lo = mid;
        }
        if hi - lo < 1e-14 * hi.max(1e-3) {
            break;
        }
    }
    0.5 * (lo + hi)
}

/// Eigenvalue with extrapolation in the step.  Three steps dt, dt/2, dt/4 give two extrapolated values
/// (the error of the recurrence is of the order dt^4, so e(dt/2) + (e(dt/2) - e(dt))/15 removes its
/// leading term); the second is returned.  Also returned: the difference of the two extrapolated values (an
/// estimate of the error that is left), and the change of the value at the step dt/2 when the outer radius
/// is made larger by one quarter.
fn eigen(p: &Problem, level: usize, dt: f64) -> (f64, f64, f64) {
    // a first rough value fixes the outer radius: the solution decays like exp(-sqrt(eps) rho)
    let rough = eigen_h(p, level, 2.0 * dt, 60.0);
    let rho_max = (34.0 / rough.sqrt()).max(40.0);
    let e1 = eigen_h(p, level, dt, rho_max);
    let e2 = eigen_h(p, level, 0.5 * dt, rho_max);
    let e4 = eigen_h(p, level, 0.25 * dt, rho_max);
    let ex_a = e2 + (e2 - e1) / 15.0;
    let ex_b = e4 + (e4 - e2) / 15.0;
    let e2_far = eigen_h(p, level, 0.5 * dt, 1.25 * rho_max);
    (ex_b, (ex_b - ex_a).abs(), (e2_far - e2).abs())
}

/// The normalized radial function of the ground state on the grid (cut where its divergent tail begins),
/// the mean radius, and the probability to find the pair at a distance smaller than rho_inner.
struct State {
    rho: Vec<f64>,
    u: Vec<f64>,
    mean_radius: f64,
    prob_inner: f64,
}
fn state(p: &Problem, eps: f64, dt: f64, rho_inner: f64) -> State {
    let rho_max = (34.0 / eps.sqrt()).max(40.0);
    let g = grid(p, dt, rho_max);
    let mut u: Vec<f64> = Vec::new();
    shoot(p, &g, eps, Some(&mut u));
    // The ground state rises from the origin to one maximum and then falls.  Because eps is known to a
    // finite accuracy only, the numerical solution turns into the growing solution far outside; it is cut
    // off at the point where its absolute value stops falling.
    let mut i = 1;
    while i + 1 < u.len() && u[i + 1].abs() >= u[i].abs() {
        i += 1; // the rise to the maximum
    }
    while i + 1 < u.len() && u[i + 1].abs() < u[i].abs() {
        i += 1; // the fall
    }
    u.truncate(i + 1);
    let rho: Vec<f64> = g.rho[..u.len()].to_vec();
    // integrals over rho = integrals over t with the weight rho (trapezoidal rule in t; the integrand
    // vanishes at both ends to the accuracy needed)
    let mut norm = 0.0;
    let mut r1 = 0.0;
    let mut pin = 0.0;
    for (x, r) in u.iter().zip(rho.iter()) {
        let w = x * x * r * dt;
        norm += w;
        r1 += w * r;
        if *r < rho_inner {
            pin += w;
        }
    }
    let s = 1.0 / norm.sqrt();
    for x in u.iter_mut() {
        *x *= s;
    }
    State { rho, u, mean_radius: r1 / norm, prob_inner: pin / norm }
}
impl State {
    /// u at the radius r (linear interpolation in the logarithm of the radius; zero outside the grid)
    fn at(&self, r: f64) -> f64 {
        if r <= self.rho[0] || r >= self.rho[self.rho.len() - 1] {
            return 0.0;
        }
        let mut lo = 0;
        let mut hi = self.rho.len() - 1;
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.rho[mid] <= r {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let w = (r.ln() - self.rho[lo].ln()) / (self.rho[hi].ln() - self.rho[lo].ln());
        self.u[lo] * (1.0 - w) + self.u[hi] * w
    }
}

/// The problem of two coupled states (spin one with the tensor force): central strength gamma, strength
/// `ten` of the tensor force (v_T = -ten (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho)),
/// inverse range sigma, radius of the hard core (it must be positive), and a switch for the attraction of
/// the zeugon (1: on; 0: off, to ask whether the forces of short range alone bind the pair).
#[derive(Clone, Copy)]
struct Coupled {
    gamma: f64,
    ten: f64,
    sigma: f64,
    core: f64,
    zeugon: f64,
}
impl Coupled {
    fn v_c(&self, rho: f64) -> f64 {
        -(2.0 / rho) * (self.zeugon - self.gamma * (-self.sigma * rho).exp())
    }
    fn v_t(&self, rho: f64) -> f64 {
        let x = self.sigma * rho;
        -self.ten * (1.0 / rho) * (1.0 + 3.0 / x + 3.0 / (x * x)) * (-x).exp()
    }
}
/// The number of states of the coupled problem that are bound more strongly than eps: the number of
/// negative eigenvalues of the matrices R[n] of Johnson's form of Numerov's recurrence (see the head of the file).
fn count_coupled(p: &Coupled, eps: f64, dt: f64, rho_max: f64) -> usize {
    let t0 = p.core.ln();
    let m = ((rho_max.ln() - t0) / dt).round() as usize;
    let h2 = dt * dt / 12.0;
    let root8 = 8.0_f64.sqrt();
    let mut count = 0usize;
    // the inverse of R[0] is zero, because the solutions vanish at the hard core
    let (mut ia, mut ib, mut id) = (0.0_f64, 0.0_f64, 0.0_f64);
    for i in 1..=m {
        let rho = (t0 + (i as f64) * dt).exp();
        let (vc, vt) = (p.v_c(rho), p.v_t(rho));
        // Q = rho^2 (V + eps) + 1/4, V = {{vc, sqrt8 vt}, {sqrt8 vt, vc - 2 vt + 6/rho^2}}
        let qa = rho * rho * (vc + eps) + 0.25;
        let qb = rho * rho * root8 * vt;
        let qd = rho * rho * (vc - 2.0 * vt + eps) + 6.25;
        // Far outside, for a large trial binding energy, dt^2 Q/12 approaches 1 and the recurrence loses its
        // meaning.  There both solutions only grow (Q is huge and positive), no further bound state can be
        // counted, and the count ends.  (For the binding energies of the tables this point is never reached.)
        if h2 * qa.max(qd) > 0.5 {
            break;
        }
        // 1 - T and its inverse
        let (ta, tb, td) = (1.0 - h2 * qa, -h2 * qb, 1.0 - h2 * qd);
        let det = ta * td - tb * tb;
        let (ua, ub, ud) = (12.0 * td / det - 10.0, -12.0 * tb / det, 12.0 * ta / det - 10.0);
        let (ra, rb, rd) = (ua - ia, ub - ib, ud - id);
        let dr = ra * rd - rb * rb;
        if dr < 0.0 {
            count += 1; // one negative eigenvalue
        } else if ra + rd < 0.0 {
            count += 2; // two negative eigenvalues
        }
        ia = rd / dr;
        ib = -rb / dr;
        id = ra / dr;
    }
    count
}
/// Eigenvalue number `level` of the coupled problem for the step dt.
fn eigen_coupled_h(p: &Coupled, level: usize, dt: f64, rho_max: f64) -> f64 {
    let mut lo = 1e-6;
    let mut hi = 4.0;
    // a strongly bound state can lie above 4: widen the interval until no more than `level` states lie above hi
    while count_coupled(p, hi, dt, rho_max) > level {
        hi *= 4.0;
        if hi > 1e12 {
            return f64::INFINITY;
        }
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if count_coupled(p, mid, dt, rho_max) <= level {
            hi = mid;
        } else {
            lo = mid;
        }
        if hi - lo < 1e-14 * hi.max(1e-3) {
            break;
        }
    }
    0.5 * (lo + hi)
}
/// Eigenvalue of the coupled problem with extrapolation in the step (as in `eigen`): the value, the difference
/// of the two extrapolated values, and the change by a larger outer radius.
fn eigen_coupled(p: &Coupled, level: usize, dt: f64) -> (f64, f64, f64) {
    let rough = eigen_coupled_h(p, level, 2.0 * dt, 60.0);
    let rho_max = (34.0 / rough.sqrt()).max(40.0);
    let e1 = eigen_coupled_h(p, level, dt, rho_max);
    let e2 = eigen_coupled_h(p, level, 0.5 * dt, rho_max);
    let e4 = eigen_coupled_h(p, level, 0.25 * dt, rho_max);
    let ex_a = e2 + (e2 - e1) / 15.0;
    let ex_b = e4 + (e4 - e2) / 15.0;
    let e2_far = eigen_coupled_h(p, level, 0.5 * dt, 1.25 * rho_max);
    (ex_b, (ex_b - ex_a).abs(), (e2_far - e2).abs())
}
/// The radius of the hard core (in units of r_B) below which the forces of short range alone, without the
/// attraction of the zeugon, bind the pair of spin one: the radius at which a state of zero binding energy
/// appears.  Found by bisection on the count of states at a very small binding energy.
fn critical_core(gamma: f64, ten: f64, sigma: f64, dt: f64) -> f64 {
    let bound = |core: f64| -> bool {
        let p = Coupled { gamma, ten, sigma, core, zeugon: 0.0 };
        // without the zeugon the forces end at a few times 1/sigma; a state of almost zero energy is seen
        // as a node of the solution far outside
        count_coupled(&p, 1e-12, dt, 4000.0 / sigma) > 0
    };
    let mut lo = 1e-3 / sigma; // bound
    let mut hi = 20.0 / sigma; // not bound
    if !bound(lo) || bound(hi) {
        return f64::NAN;
    }
    for _ in 0..60 {
        let mid = (lo * hi).sqrt();
        if bound(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
        if hi / lo - 1.0 < 1e-10 {
            break;
        }
    }
    (lo * hi).sqrt()
}

fn read_value(text: &str, key: &str) -> f64 {
    for line in text.lines() {
        let mut it = line.split('\t');
        if let (Some(a), Some(b)) = (it.next(), it.next()) {
            if a == key {
                return b.trim().parse::<f64>().expect("a number in the table");
            }
        }
    }
    panic!("no row '{}'", key);
}

fn main() {
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut all_ok = true;
    let h = 4.0e-3; // the step dt of the grid in t = ln(rho)

    // ---------------- the constants of the model ----------------
    let fb = fs::read_to_string("../../../reports/dark/first_breaking_rust.tsv")
        .expect("run from code/rust/pair_bound; reports/dark/first_breaking_rust.tsv must exist");
    let m_ds = read_value(&fb, "m_ds");
    let ups = read_value(&fb, "upsilon_star");
    let m = read_value(&fb, "m_star = sqrt(m_ds^2+upsilon_star^2)");
    let gp = read_value(&fb, "G_P (broken benchmark)");
    let f = read_value(&fb, "f(m_star)");
    let my_g = read_value(&fb, "m_Y / g_I = (upsilon_star/m_star) f");
    let s2 = (ups / m) * (ups / m);
    let _ = m_ds;
    let gamma = 2.0 * (1.0 + s2);
    let sigma_g = 32.0 * PI * my_g / m; // sigma times g_I
    let rb_g2 = 32.0 * PI / m; // Bohr radius times g_I^2
    let ery_g4 = m / (1024.0 * PI * PI); // Rydberg energy divided by g_I^4
    let v_c = 1.0 / (2.0 * f * f) - gp * s2;
    // scattering length of the contact terms: sum of the repeated scatterings with the cutoff k_max = 1
    let rc_nr = (m * v_c / (4.0 * PI)) / (1.0 + m * v_c / (2.0 * PI * PI));
    // the same with the kinetic energy 2 (sqrt(q^2+m^2) - m): Int d^3q/(2 pi)^3 1/(2 (eps_q - m))
    //   = (1/(4 pi^2)) Int_0^1 (eps_q + m) dq = (1/(4 pi^2)) [ m + (1/2)(sqrt(1+m^2) + m^2 asinh(1/m)) ]
    let loop_rel = (m + 0.5 * ((1.0 + m * m).sqrt() + m * m * (1.0 / m).asinh())) / (4.0 * PI * PI);
    let rc_rel = (m * v_c / (4.0 * PI)) / (1.0 + v_c * loop_rel);

    println!("THE PAIR OF TWO DARK SPINORS AS A BOUND STATE");
    println!();
    println!("Constants of the model (units: momentum cutoff k_max = 1)");
    let put = |name: &str, x: f64, rows: &mut Vec<(String, String)>| {
        println!("{:<92} {:>18.10}", name, x);
        rows.push((name.to_string(), format!("{:.12e}", x)));
    };
    put("m_star", m, &mut rows);
    put("sine squared of the mixing angle", s2, &mut rows);
    put("gamma = 2 (1 + sin^2 theta_star): strength of the heavy-boson term", gamma, &mut rows);
    put("sigma times g_I = 32 pi (m_Y/g_I)/m_star: (mass of the heavy bosons) x (Bohr radius) x g_I", sigma_g, &mut rows);
    put("Bohr radius times g_I^2: 32 pi/m_star", rb_g2, &mut rows);
    put("Rydberg energy divided by g_I^4: m_star/(1024 pi^2)", ery_g4, &mut rows);
    put("contact strength V_c = 1/(2 f^2) - G_P sin^2 theta_star", v_c, &mut rows);
    put("scattering length of the contact terms, kinetic energy q^2/m_star: r_c", rc_nr, &mut rows);
    put("the same with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star)", rc_rel, &mut rows);
    put("r_c divided by the Bohr radius and by g_I^2", rc_nr / rb_g2, &mut rows);
    // two like members: the zeugon repels them, the heavy bosons do not act, the potential attracts at contact
    let v_like = -gp * s2;
    let v_crit = 2.0 * PI * PI / m;
    let a_like = (m * v_like / (4.0 * PI)) / (1.0 + m * v_like / (2.0 * PI * PI));
    put("two like members: contact potential -G_P sin^2 theta_star", v_like, &mut rows);
    put("strength at which a contact attraction binds two particles (cutoff k_max, kinetic energy q^2/m_star): 2 pi^2/m_star", v_crit, &mut rows);
    put("two like members: scattering length of the contact attraction (negative: attraction without a bound state)", a_like, &mut rows);
    put("the same strength with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star)", 1.0 / loop_rel, &mut rows);
    put("two like members: scattering length with that kinetic energy", (m * v_like / (4.0 * PI)) / (1.0 + v_like * loop_rel), &mut rows);

    // ---------------- checks of the method ----------------
    println!();
    println!("Checks of the method");
    let hyd = Problem { gamma: 0.0, sigma: 1.0, core: 0.0 };
    let (e0, d0a, d0b) = eigen(&hyd, 0, h);
    let (e1, d1a, d1b) = eigen(&hyd, 1, h);
    let k1 = (e0 - 1.0).abs().max((e1 - 0.25).abs());
    println!("K1  {}  hydrogen: eps = {:.12} (exact 1), {:.12} (exact 1/4); largest error {:.2e}", if k1 < 1e-9 { "verified" } else { "FAILS  " }, e0, e1, k1);
    all_ok &= k1 < 1e-9;
    rows.push(("check K1: hydrogen, largest error of the two lowest eigenvalues".into(), format!("{:.3e}", k1)));
    let weak = Problem { gamma: 0.01, sigma: sigma_g, core: 0.0 };
    let (ew, _, _) = eigen(&weak, 0, h);
    let first_order = 1.0 - 8.0 * weak.gamma / ((2.0 + weak.sigma) * (2.0 + weak.sigma));
    // the second order is of the size (8 gamma/(2+sigma)^2)^2
    let k2 = (ew - first_order).abs();
    let k2_tol = 10.0 * (1.0 - first_order) * (1.0 - first_order);
    println!("K2  {}  weak heavy-boson term (gamma = 0.01, sigma = {:.4}): eps = {:.12}, first order {:.12}, difference {:.2e} (allowed: {:.2e})",
        if k2 < k2_tol { "verified" } else { "FAILS  " }, weak.sigma, ew, first_order, k2, k2_tol);
    all_ok &= k2 < k2_tol;
    rows.push(("check K2: weak heavy-boson term, eigenvalue minus first-order formula".into(), format!("{:.3e}", k2)));
    let small_core = Problem { gamma: 0.0, sigma: 1.0, core: 1.0e-3 };
    let (ec, _, _) = eigen(&small_core, 0, h);
    let k4 = (ec - (1.0 - 4.0e-3)).abs();
    println!("K4  {}  hydrogen with a hard core of radius 0.001: eps = {:.12}, first order {:.12}, difference {:.2e} (allowed: 1e-4)",
        if k4 < 1e-4 { "verified" } else { "FAILS  " }, ec, 1.0 - 4.0e-3, k4);
    all_ok &= k4 < 1e-4;
    rows.push(("check K4: hydrogen with a small hard core, eigenvalue minus first-order formula".into(), format!("{:.3e}", k4)));
    rows.push(("check K4: hydrogen with a hard core of radius 0.001, eigenvalue".into(), format!("{:.12e}", ec)));
    let mut worst_num = d0a.max(d0b).max(d1a).max(d1b);

    // ---------------- the pair for several gauge couplings ----------------
    println!();
    println!("The pair for several gauge couplings g_I (energies in units of k_max, lengths in units of 1/k_max)");
    let couplings = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0];
    let mut table: Vec<Vec<f64>> = Vec::new();
    let mut states: Vec<(f64, State, Problem)> = Vec::new();
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let p = Problem { gamma, sigma, core: 0.0 };
        let (eps0, a0, b0) = eigen(&p, 0, h);
        let (eps1, a1, b1) = eigen(&p, 1, h);
        worst_num = worst_num.max(a0).max(b0).max(a1).max(b1);
        let rho_zero = gamma.ln() / sigma; // inside this radius the force is repulsive
        let st = state(&p, eps0, 0.25 * h, rho_zero);
        // with the hard core that stands for the contact terms
        let core = rc_nr / (rb_g2 / (g * g));
        let pc = Problem { gamma, sigma, core };
        let (epsc, ac, bc) = eigen(&pc, 0, h);
        worst_num = worst_num.max(ac).max(bc);
        let pc_rel = Problem { gamma, sigma, core: rc_rel / (rb_g2 / (g * g)) };
        let (epsc_rel, _, _) = eigen(&pc_rel, 0, h);
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        let alpha = g * g / (16.0 * PI);
        println!("g_I = {:<4} alpha_Z = {:.5}  sigma = {:8.4}  r_B = {:10.3}  E_Ry = {:.4e}", g, alpha, sigma, rb, ery);
        println!("          ground state  E_b/E_Ry = {:.9}   next state {:.9}   mean radius/r_B = {:.6}   probability inside the repulsive region = {:.6}",
            eps0, eps1, st.mean_radius, st.prob_inner);
        println!("          with the hard core of the contact terms (radius/r_B = {:.6}): E_b/E_Ry = {:.9}   (other estimate of the core: {:.9})", core, epsc, epsc_rel);
        println!("          E_b = {:.6e}   with core {:.6e}   mean radius = {:.3}   m_Y x mean radius = {:.3}", eps0 * ery, epsc * ery, st.mean_radius * rb, st.mean_radius * sigma);
        let tag = format!("g_I = {}: ", g);
        let mut putq = |name: &str, x: f64| rows.push((format!("{}{}", tag, name), format!("{:.12e}", x)));
        putq("alpha_Z = g_I^2/(16 pi)", alpha);
        putq("sigma = m_Y r_B", sigma);
        putq("Bohr radius r_B", rb);
        putq("Rydberg energy E_Ry", ery);
        putq("ground state: E_b/E_Ry", eps0);
        putq("next state of the same kind: E_b/E_Ry", eps1);
        putq("ground state: mean radius in units of r_B", st.mean_radius);
        putq("ground state: probability inside the radius where the force is repulsive", st.prob_inner);
        putq("radius where the force changes sign, ln(gamma)/sigma, in units of r_B", rho_zero);
        putq("hard core of the contact terms: radius in units of r_B", core);
        putq("ground state with the hard core: E_b/E_Ry", epsc);
        putq("ground state with the hard core, second estimate of its radius: E_b/E_Ry", epsc_rel);
        putq("ground state: E_b", eps0 * ery);
        putq("ground state with the hard core: E_b", epsc * ery);
        putq("ground state: mean radius", st.mean_radius * rb);
        putq("chemical potential at which pairs appear, m_star - E_b/2 (with the hard core)", m - 0.5 * epsc * ery);
        putq("ground state: mean radius times the mass of the heavy bosons", st.mean_radius * sigma);
        putq("lowering of the binding energy by the hard core, in per cent", 100.0 * (1.0 - epsc / eps0));
        putq("excitation energy of the next state: difference of the two binding energies, in units of E_Ry", eps0 - eps1);
        putq("excitation energy of the next state: difference of the two binding energies", (eps0 - eps1) * ery);
        putq("first-order formula for the ground state, 1 - 8 gamma/(2 + sigma)^2", 1.0 - 8.0 * gamma / ((2.0 + sigma) * (2.0 + sigma)));
        putq("Fermi momentum of an unpaired gas of the density 2/r_B^3: (3 pi^2)^(1/3)/r_B", (3.0 * PI * PI).powf(1.0 / 3.0) / rb);
        table.push(vec![g, alpha, sigma, rb, ery, eps0, eps1, st.mean_radius, st.prob_inner, core, epsc, epsc_rel, eps0 * ery, epsc * ery, st.mean_radius * rb]);
        states.push((g, st, p));
    }
    // ---------------- the pair of spin one ----------------
    println!();
    println!("THE PAIR OF SPIN ONE (one member (+) and one member (-))");
    let c2 = 1.0 - s2;
    let gamma1 = 4.0 * s2 / 3.0 - 2.0 * c2; // central term of the heavy bosons in units of the zeugon attraction
    let ten = 4.0 * s2 / 3.0; // strength of the tensor force in the same units
    let v_c1 = 1.0 / (6.0 * f * f) - gp * s2;
    let rc1_nr = (m * v_c1 / (4.0 * PI)) / (1.0 + m * v_c1 / (2.0 * PI * PI));
    let rc1_rel = (m * v_c1 / (4.0 * PI)) / (1.0 + v_c1 * loop_rel);
    put("spin one: gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star: strength of the central heavy-boson term", gamma1, &mut rows);
    put("spin one: strength (4/3) sin^2 theta_star of the tensor force", ten, &mut rows);
    put("spin one: contact strength V_c1 = 1/(6 f^2) - G_P sin^2 theta_star", v_c1, &mut rows);
    put("spin one: scattering length of the contact terms, kinetic energy q^2/m_star", rc1_nr, &mut rows);
    put("spin one: the same with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star)", rc1_rel, &mut rows);
    put("tensor force at short distance: V_T r^3 = -[1/(2 f^2)]/(4 pi)", -1.0 / (2.0 * f * f) / (4.0 * PI), &mut rows);
    put("tensor force: the length m_star [1/(2 f^2)]/(2 pi) at which 2 |V_T| equals the kinetic energy 1/(m_star r^2)", m / (2.0 * f * f) / (2.0 * PI), &mut rows);

    // K5: the program for two coupled states against the program for one state
    {
        let sigma = sigma_g; // g_I = 1
        let core = 1.0 / rb_g2; // a hard core of the radius 1/k_max
        let mut k5: f64 = 0.0;
        for &gam in [gamma, gamma1].iter() {
            let one = Problem { gamma: gam, sigma, core };
            let two = Coupled { gamma: gam, ten: 0.0, sigma, core, zeugon: 1.0 };
            for level in 0..2 {
                let (ea, _, _) = eigen(&one, level, h);
                let (eb, _, _) = eigen_coupled(&two, level, h);
                k5 = k5.max((ea - eb).abs());
            }
        }
        // hydrogen with a small hard core: the levels are 1 (1s), 1/4 (2s), then the state with orbital angular
        // momentum two at 1/9 (the hard core lowers the third state without orbital angular momentum below it)
        let hyd2 = Coupled { gamma: 0.0, ten: 0.0, sigma: 1.0, core: 1.0e-3, zeugon: 1.0 };
        let (ed, _, _) = eigen_coupled(&hyd2, 2, h);
        let k5d = (ed - 1.0 / 9.0).abs();
        let good = k5 < 2e-9 && k5d < 2e-9;
        println!("K5  {}  two coupled states with the tensor force switched off against one state: largest difference {:.2e}; state with orbital angular momentum two of hydrogen: eps = {:.12} (exact 1/9), error {:.2e}",
            if good { "verified" } else { "FAILS  " }, k5, ed, k5d);
        all_ok &= good;
        rows.push(("check K5: coupled program with the tensor force off minus the program for one state, largest difference".into(), format!("{:.3e}", k5)));
        rows.push(("check K5: hydrogen, state with orbital angular momentum two, error of eps = 1/9".into(), format!("{:.3e}", k5d)));
    }

    // spin one, central force only (the state without orbital angular momentum alone)
    println!();
    println!("Spin one, central force only (no tensor force): a lower bound of the binding energy of the pair of spin one");
    let mut central1: Vec<Vec<f64>> = Vec::new();
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        let p1 = Problem { gamma: gamma1, sigma, core: 0.0 };
        let (e0, a0, b0) = eigen(&p1, 0, h);
        let (e1, a1, b1) = eigen(&p1, 1, h);
        let st1 = state(&p1, e0, 0.25 * h, 0.0);
        let core1 = rc1_nr / rb;
        let (ec, ac, bc) = eigen(&Problem { gamma: gamma1, sigma, core: core1 }, 0, h);
        let (ec_rel, _, _) = eigen(&Problem { gamma: gamma1, sigma, core: rc1_rel / rb }, 0, h);
        worst_num = worst_num.max(a0).max(b0).max(a1).max(b1).max(ac).max(bc);
        println!("g_I = {:<4} ground state E_b/E_Ry = {:.9}   next state {:.9}   mean radius/r_B = {:.6}   with the hard core of its contact terms (radius/r_B = {:.6}): {:.9}   (other estimate: {:.9})",
            g, e0, e1, st1.mean_radius, core1, ec, ec_rel);
        let tag = format!("g_I = {}: spin one, central force only: ", g);
        let mut putq = |name: &str, x: f64| rows.push((format!("{}{}", tag, name), format!("{:.12e}", x)));
        putq("ground state: E_b/E_Ry", e0);
        putq("next state of the same kind: E_b/E_Ry", e1);
        putq("ground state: mean radius in units of r_B", st1.mean_radius);
        putq("hard core of the contact terms: radius in units of r_B", core1);
        putq("ground state with the hard core: E_b/E_Ry", ec);
        putq("ground state with the hard core, second estimate of its radius: E_b/E_Ry", ec_rel);
        putq("ground state: E_b", e0 * ery);
        putq("ground state with the hard core: E_b", ec * ery);
        central1.push(vec![g, e0, e1, st1.mean_radius, core1, ec, ec_rel]);
    }

    // spin zero and spin one with the same hard core; spin one with and without the tensor force
    println!();
    println!("Spin zero and spin one with the same hard core (radius in units of 1/k_max); E_b/E_Ry of the ground state");
    println!("{:<6} {:<6} {:>14} {:>22} {:>22} {:>26}", "g_I", "core", "spin zero", "spin one, central", "spin one, tensor", "spin one, tensor, next");
    let cores = [1.0, 1.5, 2.0, 3.0];
    let mut spin_table: Vec<Vec<f64>> = Vec::new();
    let mut worst_cpl: f64 = 0.0;
    let mut k6 = true;
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        for &rc in cores.iter() {
            let core = rc / rb;
            let (e_s0, a0, b0) = eigen(&Problem { gamma, sigma, core }, 0, h);
            let (e_s1, a1, b1) = eigen(&Problem { gamma: gamma1, sigma, core }, 0, h);
            let cp = Coupled { gamma: gamma1, ten, sigma, core, zeugon: 1.0 };
            let (e_t0, at0, bt0) = eigen_coupled(&cp, 0, h);
            let (e_t1, at1, bt1) = eigen_coupled(&cp, 1, h);
            worst_num = worst_num.max(a0).max(b0).max(a1).max(b1);
            worst_cpl = worst_cpl.max(at0).max(bt0).max(at1).max(bt1);
            k6 = k6 && e_s1 > e_s0 && e_t0 > e_s1;
            println!("{:<6} {:<6} {:>14.9} {:>22.9} {:>22.9} {:>26.9}", g, rc, e_s0, e_s1, e_t0, e_t1);
            let tag = format!("g_I = {}, hard core {}/k_max: ", g, rc);
            let mut putq = |name: &str, x: f64| rows.push((format!("{}{}", tag, name), format!("{:.12e}", x)));
            putq("radius of the core in units of r_B", core);
            putq("spin zero: E_b/E_Ry", e_s0);
            putq("spin one, central force only: E_b/E_Ry", e_s1);
            putq("spin one with the tensor force: E_b/E_Ry", e_t0);
            putq("spin one with the tensor force, next state: E_b/E_Ry", e_t1);
            putq("spin one with the tensor force: E_b", e_t0 * ery);
            putq("spin one with the tensor force minus spin zero, in units of E_Ry", e_t0 - e_s0);
            spin_table.push(vec![g, rc, core, e_s0, e_s1, e_t0, e_t1]);
        }
    }
    println!("K6  {}  for every gauge coupling and every radius of the hard core: spin one (central force only) is bound more strongly than spin zero, and the tensor force increases the binding energy; accuracy of the coupled eigenvalues (difference of two extrapolations, larger outer radius): {:.2e}",
        if k6 && worst_cpl < 2e-8 { "verified" } else { "FAILS  " }, worst_cpl);
    all_ok &= k6 && worst_cpl < 2e-8;
    rows.push(("check K6: accuracy of the eigenvalues of the coupled problem (largest difference of two extrapolations or change by a larger outer radius)".into(), format!("{:.3e}", worst_cpl)));

    // the radius of the hard core below which the forces of short range alone bind the pair of spin one
    println!();
    println!("The radius of the hard core below which the forces of short range alone (zeugon switched off) bind the pair of spin one");
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let rstar = critical_core(gamma1, ten, sigma, h) * rb;
        println!("g_I = {:<4} critical radius of the core = {:.6} / k_max", g, rstar);
        rows.push((format!("g_I = {}: spin one: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)", g), format!("{:.12e}", rstar)));
    }

    // below the critical radius: the lowest state for three smaller cores, to show where the treatment for slow particles ends
    println!();
    println!("Below the critical radius: the lowest state of the pair of spin one (zeugon switched on)");
    for &g in [1.0_f64, 2.0].iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        for &rc in [0.9_f64, 0.8, 0.7].iter() {
            let (e, _, _) = eigen_coupled(&Coupled { gamma: gamma1, ten, sigma, core: rc / rb, zeugon: 1.0 }, 0, h);
            println!("g_I = {:<4} core {:.1}/k_max:  E_b/E_Ry = {:>14.4}   E_b = {:.6} k_max = {:.4} m_star", g, rc, e, e * ery, e * ery / m);
            let tag = format!("g_I = {}, hard core {}/k_max: spin one with the tensor force: ", g, rc);
            rows.push((format!("{}E_b/E_Ry", tag), format!("{:.12e}", e)));
            rows.push((format!("{}E_b", tag), format!("{:.12e}", e * ery)));
            rows.push((format!("{}E_b divided by m_star", tag), format!("{:.12e}", e * ery / m)));
        }
    }

    println!();
    println!("K3  {}  largest difference of the two extrapolated values of an eigenvalue, or change by a larger outer radius: {:.2e}",
        if worst_num < 2e-9 { "verified" } else { "FAILS  " }, worst_num);
    all_ok &= worst_num < 2e-9;
    rows.push(("check K3: largest difference of the two extrapolated values of an eigenvalue, or change by a larger outer radius".into(), format!("{:.3e}", worst_num)));

    // ---------------- the density at which the pairs overlap, and the benchmark ----------------
    println!();
    println!("The density of the benchmark in the units of the pair");
    let mu = 0.6_f64;
    let kf = (mu * mu - m * m).sqrt();
    let n_bench = 2.0 * kf.powi(3) / (3.0 * PI * PI); // unpaired gas at mu_N = 0.6: two members, two spin states
    put("benchmark: Fermi momentum k_F", kf, &mut rows);
    put("benchmark: density of the unpaired gas, 2 k_F^3/(3 pi^2)", n_bench, &mut rows);
    for &g in couplings.iter() {
        let rb = rb_g2 / (g * g);
        let x = n_bench * rb.powi(3);
        println!("g_I = {:<4} (density of the benchmark) x r_B^3 = {:.4e}     k_F r_B = {:.3}", g, x, kf * rb);
        rows.push((format!("g_I = {}: (density of the benchmark) x r_B^3", g), format!("{:.12e}", x)));
        rows.push((format!("g_I = {}: k_F r_B at the benchmark", g), format!("{:.12e}", kf * rb)));
        rows.push((format!("g_I = {}: density at which one pair fills the volume r_B^3, 2/r_B^3", g), format!("{:.12e}", 2.0 / rb.powi(3))));
    }

    // ---------------- the binding energy as a function of sigma ----------------
    let mut scan: Vec<(f64, f64, f64)> = Vec::new();
    let nscan = 44;
    for i in 0..=nscan {
        let sigma = 2.0 * (64.0_f64 / 2.0).powf(i as f64 / nscan as f64);
        let p = Problem { gamma, sigma, core: 0.0 };
        let (e0s, _, _) = eigen(&p, 0, h);
        let (e1s, _, _) = eigen(&p, 1, h);
        scan.push((sigma, e0s, e1s));
    }

    // ---------------- spin zero and spin one as functions of the radius of the hard core (for a figure) ----------------
    let mut core_scan: Vec<Vec<f64>> = Vec::new();
    for &g in [1.0_f64, 2.0].iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let nsc = 40;
        for i in 0..=nsc {
            let rc = 0.96 * (4.0_f64 / 0.96).powf(i as f64 / nsc as f64); // from 0.96 to 4 cutoff lengths
            let core = rc / rb;
            let (e_s0, _, _) = eigen(&Problem { gamma, sigma, core }, 0, h);
            let (e_s1, _, _) = eigen(&Problem { gamma: gamma1, sigma, core }, 0, h);
            let (e_t0, _, _) = eigen_coupled(&Coupled { gamma: gamma1, ten, sigma, core, zeugon: 1.0 }, 0, h);
            core_scan.push(vec![g, rc, e_s0, e_s1, e_t0]);
        }
    }

    // ---------------- files ----------------
    fs::create_dir_all("../../../reports/pair").expect("create reports/pair");
    let mut out = fs::File::create("../../../reports/pair/bound_rust.tsv").expect("bound_rust.tsv");
    writeln!(out, "quantity\tvalue").unwrap();
    for (a, b) in rows.iter() {
        writeln!(out, "{}\t{}", a, b).unwrap();
    }
    writeln!(out, "all checks pass (1 = yes)\t{}", if all_ok { 1 } else { 0 }).unwrap();
    let mut out = fs::File::create("../../../reports/pair/bound_table_rust.tsv").expect("bound_table_rust.tsv");
    writeln!(out, "g_I\talpha_Z\tsigma\tr_B\tE_Ry\teps_ground\teps_next\tmean_radius_rB\tprob_inner\tcore_rB\teps_core\teps_core_rel\tE_b\tE_b_core\tmean_radius").unwrap();
    for r in table.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_scan_rust.tsv").expect("bound_scan_rust.tsv");
    writeln!(out, "sigma\tg_I\teps_ground\teps_next").unwrap();
    for (s, a, b) in scan.iter() {
        writeln!(out, "{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}", s, sigma_g / s, a, b).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_spin_rust.tsv").expect("bound_spin_rust.tsv");
    writeln!(out, "g_I\tcore_kmax\tcore_rB\teps_spin0\teps_spin1_central\teps_spin1_tensor\teps_spin1_tensor_next").unwrap();
    for r in spin_table.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_core_scan_rust.tsv").expect("bound_core_scan_rust.tsv");
    writeln!(out, "g_I\tcore_kmax\teps_spin0\teps_spin1_central\teps_spin1_tensor").unwrap();
    for r in core_scan.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_spin1_central_rust.tsv").expect("bound_spin1_central_rust.tsv");
    writeln!(out, "g_I\teps_ground\teps_next\tmean_radius_rB\tcore_rB\teps_core\teps_core_rel").unwrap();
    for r in central1.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    // potential and squared radial function for g_I = 1, 2, 3 on a logarithmic set of radii
    let mut out = fs::File::create("../../../reports/pair/bound_wave_rust.tsv").expect("bound_wave_rust.tsv");
    writeln!(out, "rho\tV_g1\tu2_g1\tV_g2\tu2_g2\tV_g3\tu2_g3").unwrap();
    let pick = [1.0, 2.0, 3.0];
    let npts = 240;
    for i in 0..=npts {
        let rho = 1.0e-3 * (30.0_f64 / 1.0e-3).powf(i as f64 / npts as f64);
        let mut cells: Vec<String> = vec![format!("{:.8e}", rho)];
        for g in pick.iter() {
            for (gg, st, p) in states.iter() {
                if (gg - g).abs() < 1e-12 {
                    let u = st.at(rho);
                    cells.push(format!("{:.8e}", p.pot(rho)));
                    cells.push(format!("{:.8e}", u * u));
                }
            }
        }
        writeln!(out, "{}", cells.join("\t")).unwrap();
    }
    println!();
    println!("written reports/pair/bound_rust.tsv, bound_table_rust.tsv, bound_scan_rust.tsv, bound_wave_rust.tsv, bound_spin_rust.tsv, bound_spin1_central_rust.tsv, bound_core_scan_rust.tsv");
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECK FAILS" });
    if !all_ok {
        std::process::exit(1);
    }
}
