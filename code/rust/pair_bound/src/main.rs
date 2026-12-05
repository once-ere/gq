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
//! STATES WITH ORBITAL ANGULAR MOMENTUM (checks W11 and W12 of check_pair_spin1.wls).  The heavy bosons turn a
//! member (+) into a member (-): their force exchanges the two particles.  Between two states of the relative
//! motion that are even under the exchange of the two places it is the force written above; between two states
//! that are odd (odd orbital angular momentum) it has the opposite sign.  The contact terms do not act on slow
//! particles in a state with orbital angular momentum (the wave function vanishes where the particles touch).
//! With L for the orbital angular momentum, the radial equation has the centrifugal term L(L+1)/rho^2 and
//!     spin zero, L even:  v_C = -(2/rho)(1 - gamma_0 exp(-sigma rho)) ;
//!     spin zero, L odd:   v_C = -(2/rho)(1 + gamma_0 exp(-sigma rho)) ;
//!     spin one,  L even:  v_C = -(2/rho)(1 - gamma_1 exp(-sigma rho))  and the tensor force  +v_T Ten ;
//!     spin one,  L odd:   v_C = -(2/rho)(1 + gamma_1 exp(-sigma rho))  and the tensor force  -v_T Ten .
//! On the three states of spin one the tensor operator is the matrix Ten = 2 - 6 n n (n: the direction from one
//! particle to the other): it has the value -4 where the spin vector points along n, and +2 where it is
//! perpendicular to n.  NAMES OF THE STATES, in the usual way of spectroscopy: first the number 2 x (spin) + 1,
//! then a letter for the orbital angular momentum (S, P, D, F, G for 0, 1, 2, 3, 4), then the total angular
//! momentum J; two names joined by a dash are two radial functions coupled by the tensor force:
//!     1S0 (the pair of the project), 3S1-3D1, 1P1, 3P0, 3P1, 3P2-3F2, 1D2, 3D2, 3D3-3G3
//! are all the states in which a part has the orbital angular momentum zero, one or two.  Values of Ten:
//! 3P0: -4;  3P1: +2;  3D2: +2;  between the two parts (orbital angular momentum J-1 and J+1) of a coupled state:
//!     {{-2(J-1)/(2J+1), 6 sqrt(J(J+1))/(2J+1)}, {6 sqrt(J(J+1))/(2J+1), -2(J+2)/(2J+1)}} ,
//! which is {{0, sqrt8}, {sqrt8, -2}} for J = 1, {{-2/5, 6 sqrt6/5}, {6 sqrt6/5, -8/5}} for J = 2 and
//! {{-4/7, 6 sqrt12/7}, {6 sqrt12/7, -10/7}} for J = 3.  The attraction of the tensor force is therefore
//! 4 |v_T| in the state 3P0 and in one mixture of 3P2-3F2 (odd L), and 2 |v_T| in one mixture of 3S1-3D1, in 3D2
//! and in one mixture of 3D3-3G3 (even L).  Because |v_T| grows like 1/rho^3, each of these states is bound by
//! the forces of short range alone when the hard core is small enough; the program finds that radius for each.
//! METHOD, ONE STATE WITH ORBITAL ANGULAR MOMENTUM: the same recurrence in the form of Johnson for one function,
//! R[n] = U[n] - 1/R[n-1]; the number of states bound more strongly than eps is the number of negative R[n].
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
//!   K7  the program for one state with orbital angular momentum: hydrogen, eps = 1/4, 1/9, 1/16 for the lowest
//!       state with the orbital angular momentum one, two, three; and without orbital angular momentum it gives
//!       the same eigenvalues as the first program for one state with a hard core (to 2e-9)
//!   K8  a pure force -beta/rho^3 with the centrifugal term L(L+1)/rho^2 and no other force: the radius of the
//!       hard core at which a state of zero binding energy appears is 4 beta/j^2, where j is the first zero of
//!       the Bessel function of the order 2L+1 (L = 1 and 2)
//!   K9  the program for two coupled states with centrifugal terms: hydrogen gives 1/4, 1/9, 1/16, 1/16 for the
//!       parts with the orbital angular momentum one and three; and with the tensor force switched off the
//!       coupled state 3P2-3F2 gives the eigenvalue of the program for one state
//!   K10 accuracy of the eigenvalues of the states with orbital angular momentum in the table (difference of
//!       two extrapolations and change by a larger outer radius, relative to the eigenvalue): below 2e-8
//!   K11 the radii of the hard core below which the forces of short range alone bind a state do not change by
//!       more than 1e-7 of their value when the outer radius of the search is made ten times smaller
//!
//! RUN (from the folder code/rust/pair_bound):  cargo run --release
//! OUTPUT: reports/pair/bound_rust.tsv (quantity, value), reports/pair/bound_table_rust.tsv (one row for each
//! gauge coupling), reports/pair/bound_scan_rust.tsv (the binding energy as a function of sigma),
//! reports/pair/bound_wave_rust.tsv (potential and radial function for the figure),
//! reports/pair/bound_spin_rust.tsv (spin zero and spin one for each gauge coupling and each radius of the core),
//! reports/pair/bound_spin1_central_rust.tsv (spin one with the central force only, one row for each gauge coupling),
//! reports/pair/bound_core_scan_rust.tsv (the binding energies as functions of the radius of the hard core, for a figure),
//! reports/pair/bound_orbital_rust.tsv (the seven kinds of state with orbital angular momentum, for each gauge
//! coupling and each radius of the core), reports/pair/bound_orbital_scan_rust.tsv (all nine kinds of state as
//! functions of the radius of the hard core, for a figure), reports/pair/bound_critical_rust.tsv (the radius of
//! the hard core below which the forces of short range alone bind each kind of state).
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

/// The central force and the function v_T of the tensor force, in units of the Rydberg energy:
/// v_C = -(2/rho)(zeugon - gamma exp(-sigma rho)),  v_T = -ten (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho).
/// `zeugon` is a switch for the attraction of the zeugon (1: on; 0: off, to ask whether the forces of short
/// range alone bind the pair).  For odd orbital angular momentum the force of the heavy bosons has the opposite
/// sign: then gamma is given with a minus sign, and so is the value of the tensor operator.
fn v_central(gamma: f64, zeugon: f64, sigma: f64, rho: f64) -> f64 {
    -(2.0 / rho) * (zeugon - gamma * (-sigma * rho).exp())
}
fn v_tensor(ten: f64, sigma: f64, rho: f64) -> f64 {
    let x = sigma * rho;
    -ten * (1.0 / rho) * (1.0 + 3.0 / x + 3.0 / (x * x)) * (-x).exp()
}

/// The problem of two coupled states (spin one with the tensor force): central strength gamma, strength
/// `ten` of the tensor force, inverse range sigma, radius of the hard core (it must be positive), the switch
/// for the zeugon, the centrifugal terms cen[0], cen[1] (L(L+1) of the two radial functions), and the matrix
/// {{tm[0], tm[1]}, {tm[1], tm[2]}} that multiplies v_T: the matrix of the tensor operator between the two
/// parts, with the opposite sign for odd orbital angular momentum (see the head of the file).
#[derive(Clone, Copy)]
struct Coupled {
    gamma: f64,
    ten: f64,
    sigma: f64,
    core: f64,
    zeugon: f64,
    cen: [f64; 2],
    tm: [f64; 3],
}
/// The coupled state 3S1-3D1: orbital angular momentum zero and two, tensor matrix {{0, sqrt8}, {sqrt8, -2}}.
fn sd(gamma: f64, ten: f64, sigma: f64, core: f64, zeugon: f64) -> Coupled {
    Coupled { gamma, ten, sigma, core, zeugon, cen: [0.0, 6.0], tm: [0.0, 8.0_f64.sqrt(), -2.0] }
}
/// The number of states of the coupled problem that are bound more strongly than eps: the number of
/// negative eigenvalues of the matrices R[n] of Johnson's form of Numerov's recurrence (see the head of the file).
fn count_coupled(p: &Coupled, eps: f64, dt: f64, rho_max: f64) -> usize {
    let t0 = p.core.ln();
    let m = ((rho_max.ln() - t0) / dt).round() as usize;
    let h2 = dt * dt / 12.0;
    let (ca, cd) = (p.cen[0] + 0.25, p.cen[1] + 0.25);
    let mut count = 0usize;
    // the inverse of R[0] is zero, because the solutions vanish at the hard core
    let (mut ia, mut ib, mut id) = (0.0_f64, 0.0_f64, 0.0_f64);
    for i in 1..=m {
        let rho = (t0 + (i as f64) * dt).exp();
        let (vc, vt) = (v_central(p.gamma, p.zeugon, p.sigma, rho), v_tensor(p.ten, p.sigma, rho));
        // Q = rho^2 (V + eps) + 1/4,
        // V = {{vc + tm[0] vt + cen[0]/rho^2, tm[1] vt}, {tm[1] vt, vc + tm[2] vt + cen[1]/rho^2}}
        let qa = rho * rho * (vc + p.tm[0] * vt + eps) + ca;
        let qb = rho * rho * p.tm[1] * vt;
        let qd = rho * rho * (vc + p.tm[2] * vt + eps) + cd;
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

/// One state with orbital angular momentum: centrifugal term cen = L(L+1), central strength gamma, and the
/// tensor force tval * v_T, where tval is the value of the tensor operator in the state (gamma and tval with
/// the opposite sign for odd orbital angular momentum).  The radius of the hard core must be positive.
#[derive(Clone, Copy)]
struct Single {
    gamma: f64,
    ten: f64,
    sigma: f64,
    core: f64,
    zeugon: f64,
    cen: f64,
    tval: f64,
}
/// The number of states of the problem `Single` that are bound more strongly than eps: Johnson's form of
/// Numerov's recurrence for one function, R[n] = U[n] - 1/R[n-1]; every negative R[n] is one node.
fn count_single(p: &Single, eps: f64, dt: f64, rho_max: f64) -> usize {
    let t0 = p.core.ln();
    let m = ((rho_max.ln() - t0) / dt).round() as usize;
    let h2 = dt * dt / 12.0;
    let c = p.cen + 0.25;
    let mut count = 0usize;
    let mut inv = 0.0_f64; // the inverse of R[0] is zero, because the solution vanishes at the hard core
    for i in 1..=m {
        let rho = (t0 + (i as f64) * dt).exp();
        let q = rho * rho * (v_central(p.gamma, p.zeugon, p.sigma, rho) + p.tval * v_tensor(p.ten, p.sigma, rho) + eps) + c;
        if h2 * q > 0.5 {
            break; // as in the coupled problem: far outside the solution only grows
        }
        let r = 12.0 / (1.0 - h2 * q) - 10.0 - inv;
        if r < 0.0 {
            count += 1;
        }
        inv = 1.0 / r;
    }
    count
}

/// A count of the states that are bound more strongly than eps, as a function of (eps, dt, rho_max).
type Count<'a> = &'a dyn Fn(f64, f64, f64) -> usize;
/// Eigenvalue number `level` for the step dt, by bisection on such a count.
fn eigen_count_h(count: Count, level: usize, dt: f64, rho_max: f64) -> f64 {
    let mut lo = 1e-6;
    let mut hi = 4.0;
    // a strongly bound state can lie above 4: widen the interval until no more than `level` states lie above hi
    while count(hi, dt, rho_max) > level {
        hi *= 4.0;
        if hi > 1e12 {
            return f64::INFINITY;
        }
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if count(mid, dt, rho_max) <= level {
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
/// Eigenvalue with extrapolation in the step (as in `eigen`): the value, the difference of the two
/// extrapolated values, and the change by a larger outer radius.
fn eigen_count(count: Count, level: usize, dt: f64) -> (f64, f64, f64) {
    let rough = eigen_count_h(count, level, 2.0 * dt, 60.0);
    let rho_max = (34.0 / rough.sqrt()).max(40.0);
    let e1 = eigen_count_h(count, level, dt, rho_max);
    let e2 = eigen_count_h(count, level, 0.5 * dt, rho_max);
    let e4 = eigen_count_h(count, level, 0.25 * dt, rho_max);
    let ex_a = e2 + (e2 - e1) / 15.0;
    let ex_b = e4 + (e4 - e2) / 15.0;
    let e2_far = eigen_count_h(count, level, 0.5 * dt, 1.25 * rho_max);
    (ex_b, (ex_b - ex_a).abs(), (e2_far - e2).abs())
}
fn eigen_coupled(p: &Coupled, level: usize, dt: f64) -> (f64, f64, f64) {
    eigen_count(&|eps, d, r| count_coupled(p, eps, d, r), level, dt)
}
fn eigen_single(p: &Single, level: usize, dt: f64) -> (f64, f64, f64) {
    eigen_count(&|eps, d, r| count_single(p, eps, d, r), level, dt)
}
/// One of the kinds of state with orbital angular momentum: one radial function, or two coupled ones.
#[derive(Clone, Copy)]
enum Kind {
    One(Single),
    Two(Coupled),
}
impl Kind {
    fn count(&self, eps: f64, dt: f64, rho_max: f64) -> usize {
        match self {
            Kind::One(s) => count_single(s, eps, dt, rho_max),
            Kind::Two(c) => count_coupled(c, eps, dt, rho_max),
        }
    }
    fn eigen(&self, level: usize, dt: f64) -> (f64, f64, f64) {
        eigen_count(&|eps, d, r| self.count(eps, d, r), level, dt)
    }
}

/// The radius of the hard core at which a state of zero binding energy appears.  `bound(core)` says whether a
/// bound state exists for that radius; it must be true at `lo` and false at `hi`.  Bisection on a logarithmic scale.
fn critical_radius(bound: &dyn Fn(f64) -> bool, lo0: f64, hi0: f64) -> f64 {
    let (mut lo, mut hi) = (lo0, hi0);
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
/// A state of almost zero binding energy is seen as a node of the solution far outside: the states are counted
/// at the binding energy CRIT_EPS, and the solution is followed out to the radius `far`/sigma (without the zeugon
/// the forces end at a few times 1/sigma).  For a state that has a part without orbital angular momentum the radius
/// of the core found in this way differs from the true one by about (range of the forces)/(outer radius), so the
/// outer radius must be very large: CRIT_FAR.  (The first version of this program used 4000/sigma and the binding
/// energy 1e-12; its radii for the state 3S1-3D1 were too small by 1 to 4 units in the fifth decimal.  Check K11.)
const CRIT_EPS: f64 = 1.0e-18;
const CRIT_FAR: f64 = 4.0e7;
/// The radius of the hard core (in units of r_B) below which the forces of short range alone, without the
/// attraction of the zeugon, bind the pair of spin one in the state 3S1-3D1.
fn critical_core(gamma: f64, ten: f64, sigma: f64, dt: f64, far: f64) -> f64 {
    let bound = |core: f64| -> bool { count_coupled(&sd(gamma, ten, sigma, core, 0.0), CRIT_EPS, dt, far / sigma) > 0 };
    critical_radius(&bound, 1e-3 / sigma, 20.0 / sigma)
}

/// The Bessel function J_n(x) of whole order n by its power series (for the check K8 only; x below 12).
fn bessel_j(n: usize, x: f64) -> f64 {
    let half = 0.5 * x;
    let mut term = 1.0;
    for k in 1..=n {
        term *= half / (k as f64); // (x/2)^n / n!
    }
    let mut sum = term;
    for k in 1..80 {
        term *= -half * half / ((k as f64) * ((k + n) as f64));
        sum += term;
    }
    sum
}
/// The first positive zero of J_n: J_n is positive between 0 and that zero, which lies above n.
fn bessel_zero(n: usize) -> f64 {
    let mut a = n as f64;
    let mut b = a + 0.25;
    while bessel_j(n, b) > 0.0 {
        a = b;
        b += 0.25;
    }
    for _ in 0..80 {
        let mid = 0.5 * (a + b);
        if bessel_j(n, mid) > 0.0 {
            a = mid;
        } else {
            b = mid;
        }
    }
    0.5 * (a + b)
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
            let two = sd(gam, 0.0, sigma, core, 1.0);
            for level in 0..2 {
                let (ea, _, _) = eigen(&one, level, h);
                let (eb, _, _) = eigen_coupled(&two, level, h);
                k5 = k5.max((ea - eb).abs());
            }
        }
        // hydrogen with a small hard core: the levels are 1 (1s), 1/4 (2s), then the state with orbital angular
        // momentum two at 1/9 (the hard core lowers the third state without orbital angular momentum below it)
        let hyd2 = sd(0.0, 0.0, 1.0, 1.0e-3, 1.0);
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
            let cp = sd(gamma1, ten, sigma, core, 1.0);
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
        let rstar = critical_core(gamma1, ten, sigma, h, CRIT_FAR) * rb;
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
            let (e, _, _) = eigen_coupled(&sd(gamma1, ten, sigma, rc / rb, 1.0), 0, h);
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

    // ---------------- states with orbital angular momentum one and two ----------------
    println!();
    println!("STATES WITH ORBITAL ANGULAR MOMENTUM (one member (+) and one member (-); the names are explained at the head of the program)");
    let root6 = 6.0_f64.sqrt();
    let root12 = 12.0_f64.sqrt();
    let names = ["1P1", "3P0", "3P1", "3P2-3F2", "1D2", "3D2", "3D3-3G3"];
    // the state number `which` (in the order of `names`); for odd orbital angular momentum the central term of
    // the heavy bosons and the tensor operator enter with the opposite sign
    let kind = |which: usize, sigma: f64, core: f64, zeugon: f64| -> Kind {
        match which {
            0 => Kind::One(Single { gamma: -gamma, ten, sigma, core, zeugon, cen: 2.0, tval: 0.0 }),
            1 => Kind::One(Single { gamma: -gamma1, ten, sigma, core, zeugon, cen: 2.0, tval: 4.0 }),
            2 => Kind::One(Single { gamma: -gamma1, ten, sigma, core, zeugon, cen: 2.0, tval: -2.0 }),
            3 => Kind::Two(Coupled { gamma: -gamma1, ten, sigma, core, zeugon, cen: [2.0, 12.0], tm: [0.4, -1.2 * root6, 1.6] }),
            4 => Kind::One(Single { gamma, ten, sigma, core, zeugon, cen: 6.0, tval: 0.0 }),
            5 => Kind::One(Single { gamma: gamma1, ten, sigma, core, zeugon, cen: 6.0, tval: 2.0 }),
            _ => Kind::Two(Coupled { gamma: gamma1, ten, sigma, core, zeugon, cen: [6.0, 20.0], tm: [-4.0 / 7.0, 6.0 * root12 / 7.0, -10.0 / 7.0] }),
        }
    };

    // K7: the program for one state with a centrifugal term
    {
        let mut k7a: f64 = 0.0;
        let mut vals = [0.0_f64; 3];
        for (i, (cen, exact)) in [(2.0, 0.25), (6.0, 1.0 / 9.0), (12.0, 1.0 / 16.0)].iter().enumerate() {
            let (e, _, _) = eigen_single(&Single { gamma: 0.0, ten: 0.0, sigma: 1.0, core: 1.0e-3, zeugon: 1.0, cen: *cen, tval: 0.0 }, 0, h);
            vals[i] = e;
            k7a = k7a.max((e - exact).abs());
        }
        let mut k7b: f64 = 0.0;
        let core = 1.0 / rb_g2; // g_I = 1, a hard core of the radius 1/k_max
        for &gam in [gamma, gamma1].iter() {
            for level in 0..2 {
                let (ea, _, _) = eigen(&Problem { gamma: gam, sigma: sigma_g, core }, level, h);
                let (eb, _, _) = eigen_single(&Single { gamma: gam, ten: 0.0, sigma: sigma_g, core, zeugon: 1.0, cen: 0.0, tval: 0.0 }, level, h);
                k7b = k7b.max((ea - eb).abs());
            }
        }
        let good = k7a < 2e-9 && k7b < 2e-9;
        println!("K7  {}  one state with orbital angular momentum: hydrogen eps = {:.12}, {:.12}, {:.12} (exact 1/4, 1/9, 1/16), largest error {:.2e}; without orbital angular momentum against the first program: largest difference {:.2e}",
            if good { "verified" } else { "FAILS  " }, vals[0], vals[1], vals[2], k7a, k7b);
        all_ok &= good;
        rows.push(("check K7: hydrogen, lowest states with the orbital angular momentum one, two, three: largest error".into(), format!("{:.3e}", k7a)));
        rows.push(("check K7: program for one state with orbital angular momentum, set to zero, minus the first program for one state: largest difference".into(), format!("{:.3e}", k7b)));
    }
    // K8: a pure force -beta/rho^3 (beta = 1) with the centrifugal term: critical radius of the hard core 4 beta/j^2
    {
        let mut k8: f64 = 0.0;
        let mut text = String::new();
        let sig = 1.0e-4; // v_T -> -(3 ten/sigma^2)/rho^3 for sigma rho << 1; ten = sigma^2/3 gives beta = 1
        for &(ell, cen) in [(1usize, 2.0_f64), (2usize, 6.0_f64)].iter() {
            let j = bessel_zero(2 * ell + 1);
            let exact = 4.0 / (j * j);
            let bound = |core: f64| -> bool {
                count_single(&Single { gamma: 0.0, ten: sig * sig / 3.0, sigma: sig, core, zeugon: 0.0, cen, tval: 1.0 }, 1e-12, h, 1.0e7) > 0
            };
            let found = critical_radius(&bound, 1.0e-2, 1.0);
            k8 = k8.max((found / exact - 1.0).abs());
            text.push_str(&format!(" L = {}: first zero of J_{} = {:.12}, 4/j^2 = {:.10}, found {:.10};", ell, 2 * ell + 1, j, exact, found));
            rows.push((format!("check K8: first zero of the Bessel function of the order {}", 2 * ell + 1), format!("{:.12e}", j)));
            rows.push((format!("check K8: pure force -1/rho^3 with orbital angular momentum {}: critical radius of the hard core, found", ell), format!("{:.12e}", found)));
        }
        println!("K8  {}  a pure force -1/rho^3 with a centrifugal term:{} largest relative difference {:.2e} (allowed: 1e-6)",
            if k8 < 1e-6 { "verified" } else { "FAILS  " }, text, k8);
        all_ok &= k8 < 1e-6;
        rows.push(("check K8: critical radius of the hard core for a pure force -1/rho^3, largest relative difference from 4/j^2".into(), format!("{:.3e}", k8)));
    }
    // K9: the program for two coupled states with centrifugal terms
    {
        let hyd3 = Coupled { gamma: 0.0, ten: 0.0, sigma: 1.0, core: 1.0e-3, zeugon: 1.0, cen: [2.0, 12.0], tm: [0.0, 0.0, 0.0] };
        let exact = [0.25, 1.0 / 9.0, 1.0 / 16.0, 1.0 / 16.0];
        let mut k9a: f64 = 0.0;
        for (level, ex) in exact.iter().enumerate() {
            let (e, _, _) = eigen_coupled(&hyd3, level, h);
            k9a = k9a.max((e - ex).abs());
        }
        let core = 1.0 / rb_g2;
        let mut k9b: f64 = 0.0;
        for level in 0..2 {
            let (ea, _, _) = eigen_coupled(&Coupled { gamma: -gamma1, ten: 0.0, sigma: sigma_g, core, zeugon: 1.0, cen: [2.0, 12.0], tm: [0.4, -1.2 * root6, 1.6] }, level, h);
            let (eb, _, _) = eigen_single(&Single { gamma: -gamma1, ten: 0.0, sigma: sigma_g, core, zeugon: 1.0, cen: 2.0, tval: 0.0 }, level, h);
            k9b = k9b.max((ea - eb).abs());
        }
        let good = k9a < 2e-9 && k9b < 2e-9;
        println!("K9  {}  two coupled states with centrifugal terms: hydrogen (1/4, 1/9, 1/16, 1/16), largest error {:.2e}; 3P2-3F2 with the tensor force switched off against one state: largest difference {:.2e}",
            if good { "verified" } else { "FAILS  " }, k9a, k9b);
        all_ok &= good;
        rows.push(("check K9: hydrogen by the coupled program with the orbital angular momentum one and three, largest error".into(), format!("{:.3e}", k9a)));
        rows.push(("check K9: 3P2-3F2 with the tensor force off minus the program for one state, largest difference".into(), format!("{:.3e}", k9b)));
    }

    // the table: every kind of state with the same hard cores as above
    println!();
    println!("Lowest state of each kind, E_b/E_Ry, with the same hard cores (radius in units of 1/k_max)");
    println!("{:<6} {:<6} {:>16} {:>16} {:>16} {:>16} {:>16} {:>16} {:>16}", "g_I", "core", names[0], names[1], names[2], names[3], names[4], names[5], names[6]);
    let mut orbital_table: Vec<Vec<f64>> = Vec::new();
    let mut worst_orb: f64 = 0.0;
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        for &rc in cores.iter() {
            let core = rc / rb;
            let mut line = vec![g, rc, core];
            let mut text = format!("{:<6} {:<6}", g, rc);
            for (which, name) in names.iter().enumerate() {
                let (e, a, b) = kind(which, sigma, core, 1.0).eigen(0, h);
                worst_orb = worst_orb.max(a.max(b) / e.max(1.0));
                text.push_str(&format!(" {:>16.9}", e));
                line.push(e);
                rows.push((format!("g_I = {}, hard core {}/k_max: state {}: E_b/E_Ry", g, rc, name), format!("{:.12e}", e)));
                rows.push((format!("g_I = {}, hard core {}/k_max: state {}: E_b", g, rc, name), format!("{:.12e}", e * ery)));
            }
            println!("{}", text);
            orbital_table.push(line);
        }
    }
    println!("K10 {}  accuracy of these eigenvalues (difference of two extrapolations and change by a larger outer radius, relative to the eigenvalue where it exceeds 1): {:.2e}",
        if worst_orb < 2e-8 { "verified" } else { "FAILS  " }, worst_orb);
    all_ok &= worst_orb < 2e-8;
    rows.push(("check K10: accuracy of the eigenvalues of the states with orbital angular momentum".into(), format!("{:.3e}", worst_orb)));

    // the radius of the hard core below which the forces of short range alone bind each kind of state
    println!();
    println!("The radius of the hard core below which the forces of short range alone (zeugon switched off) bind the pair, in units of 1/k_max");
    println!("{:<6} {:>12} {:>12} {:>12} {:>12} {:>12}", "g_I", "3P0", "3S1-3D1", "3P2-3F2", "3D2", "3D3-3G3");
    let mut critical_table: Vec<Vec<f64>> = Vec::new();
    let mut k11: f64 = 0.0;
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let crit_far = |which: usize, far: f64| -> f64 {
            let bound = |core: f64| -> bool { kind(which, sigma, core, 0.0).count(CRIT_EPS, h, far / sigma) > 0 };
            critical_radius(&bound, 1e-3 / sigma, 20.0 / sigma) * rb
        };
        let crit = |which: usize| -> f64 { crit_far(which, CRIT_FAR) };
        let c_sd = critical_core(gamma1, ten, sigma, h, CRIT_FAR) * rb;
        let (c_p0, c_pf, c_d2, c_dg) = (crit(1), crit(3), crit(5), crit(6));
        // K11: the same radii with a ten times smaller outer radius
        k11 = k11.max((critical_core(gamma1, ten, sigma, h, 0.1 * CRIT_FAR) * rb / c_sd - 1.0).abs());
        for (which, c) in [(1usize, c_p0), (3, c_pf), (5, c_d2), (6, c_dg)].iter() {
            k11 = k11.max((crit_far(*which, 0.1 * CRIT_FAR) / c - 1.0).abs());
        }
        println!("{:<6} {:>12.6} {:>12.6} {:>12.6} {:>12.6} {:>12.6}", g, c_p0, c_sd, c_pf, c_d2, c_dg);
        for (name, x) in [("3P0", c_p0), ("3P2-3F2", c_pf), ("3D2", c_d2), ("3D3-3G3", c_dg)].iter() {
            rows.push((format!("g_I = {}: state {}: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)", g, name), format!("{:.12e}", x)));
        }
        // the states without an attraction of short range: no bound state without the zeugon even for a very small core
        let none = [0usize, 2, 4].iter().all(|&w| kind(w, sigma, 1e-3 / sigma, 0.0).count(CRIT_EPS, h, CRIT_FAR / sigma) == 0);
        rows.push((format!("g_I = {}: the states 1P1, 3P1, 1D2 have no bound state without the zeugon for a hard core of 0.001/sigma (1 = yes)", g), format!("{}", if none { 1 } else { 0 })));
        all_ok &= none;
        critical_table.push(vec![g, c_p0, c_sd, c_pf, c_d2, c_dg]);
    }
    println!("K11 {}  a ten times smaller outer radius changes none of these radii by more than 1e-7 of its value: largest relative change {:.2e}",
        if k11 < 1e-7 { "verified" } else { "FAILS  " }, k11);
    all_ok &= k11 < 1e-7;
    rows.push(("check K11: critical radii of the hard core, largest relative change by a ten times smaller outer radius".into(), format!("{:.3e}", k11)));
    // the same radii for the pure force 1/rho^3 of the tensor force at short distance, state 3P0 and state 3D2:
    // 4 beta/j^2 with beta = 4 x (3 ten/sigma^2) and 2 x (3 ten/sigma^2), in units of 1/k_max (the same for every g_I)
    {
        let beta_unit = 3.0 * ten / (sigma_g * sigma_g) * rb_g2; // (3 ten/sigma^2) r_B, the same for every g_I
        let (j3, j5) = (bessel_zero(3), bessel_zero(5));
        put("pure force 1/r^3 of the tensor force at short distance: its strength m_star |V_T| r^3 in units of 1/k_max", beta_unit, &mut rows);
        put("pure force 1/r^3: critical radius of the hard core for the state 3P0, 16 x (that strength)/j^2 with the first zero j of J_3", 16.0 * beta_unit / (j3 * j3), &mut rows);
        put("pure force 1/r^3: critical radius of the hard core for the state 3D2, 8 x (that strength)/j^2 with the first zero j of J_5", 8.0 * beta_unit / (j5 * j5), &mut rows);
    }

    // the radius of the hard core at which the state 3P0 and the state 3S1-3D1 are bound equally (zeugon on)
    println!();
    println!("The radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (zeugon switched on)");
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let both = |rc: f64| -> (f64, f64) {
            let core = rc / rb;
            let (ep, _, _) = kind(1, sigma, core, 1.0).eigen(0, h);
            let (es, _, _) = eigen_coupled(&sd(gamma1, ten, sigma, core, 1.0), 0, h);
            (ep, es)
        };
        let (mut lo, mut hi) = (0.95_f64, 1.6_f64);
        let (pl, sl) = both(lo);
        let (ph, sh) = both(hi);
        let good = pl > sl && ph < sh;
        all_ok &= good;
        if good {
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                let (pm, sm) = both(mid);
                if pm > sm {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
        }
        let rx = 0.5 * (lo + hi);
        let (px, sx) = both(rx);
        println!("g_I = {:<4} radius = {:.6} / k_max   there E_b/E_Ry = {:.6} (3P0) and {:.6} (3S1-3D1)", g, rx, px, sx);
        rows.push((format!("g_I = {}: radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)", g), format!("{:.12e}", rx)));
        rows.push((format!("g_I = {}: E_b/E_Ry of the state 3S1-3D1 at that radius", g), format!("{:.12e}", sx)));
    }

    // the state 3P0 below its critical radius: where the treatment for slow particles ends
    println!();
    println!("The state 3P0 for hard cores below its critical radius (zeugon switched on)");
    for &g in [1.0_f64, 2.0].iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        for &rc in [1.4_f64, 1.3, 1.2, 1.1, 1.0].iter() {
            let (e, _, _) = kind(1, sigma, rc / rb, 1.0).eigen(0, h);
            println!("g_I = {:<4} core {:.1}/k_max:  E_b/E_Ry = {:>14.4}   E_b = {:.6} k_max = {:.4} m_star", g, rc, e, e * ery, e * ery / m);
            let tag = format!("g_I = {}, hard core {}/k_max: state 3P0: ", g, rc);
            if rc != 1.0 {
                rows.push((format!("{}E_b/E_Ry", tag), format!("{:.12e}", e)));
                rows.push((format!("{}E_b", tag), format!("{:.12e}", e * ery)));
            }
            rows.push((format!("{}E_b divided by m_star", tag), format!("{:.12e}", e * ery / m)));
        }
    }

    // all nine kinds of state as functions of the radius of the hard core (for a figure)
    let mut orbital_scan: Vec<Vec<f64>> = Vec::new();
    for &g in [1.0_f64, 2.0].iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let nsc = 96;
        for i in 0..=nsc {
            let rc = 0.5 * (8.0_f64).powf(i as f64 / nsc as f64); // from 0.5 to 4 cutoff lengths
            let core = rc / rb;
            let (e_s0, _, _) = eigen(&Problem { gamma, sigma, core }, 0, h);
            let (e_sd, _, _) = eigen_coupled(&sd(gamma1, ten, sigma, core, 1.0), 0, h);
            let mut line = vec![g, rc, e_s0, e_sd];
            for which in 0..names.len() {
                let (e, _, _) = kind(which, sigma, core, 1.0).eigen(0, h);
                line.push(e);
            }
            orbital_scan.push(line);
        }
    }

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
            let (e_t0, _, _) = eigen_coupled(&sd(gamma1, ten, sigma, core, 1.0), 0, h);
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
    let mut out = fs::File::create("../../../reports/pair/bound_orbital_rust.tsv").expect("bound_orbital_rust.tsv");
    writeln!(out, "g_I\tcore_kmax\tcore_rB\teps_1P1\teps_3P0\teps_3P1\teps_3P2_3F2\teps_1D2\teps_3D2\teps_3D3_3G3").unwrap();
    for r in orbital_table.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_orbital_scan_rust.tsv").expect("bound_orbital_scan_rust.tsv");
    writeln!(out, "g_I\tcore_kmax\teps_1S0\teps_3S1_3D1\teps_1P1\teps_3P0\teps_3P1\teps_3P2_3F2\teps_1D2\teps_3D2\teps_3D3_3G3").unwrap();
    for r in orbital_scan.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_critical_rust.tsv").expect("bound_critical_rust.tsv");
    writeln!(out, "g_I\tcrit_3P0\tcrit_3S1_3D1\tcrit_3P2_3F2\tcrit_3D2\tcrit_3D3_3G3").unwrap();
    for r in critical_table.iter() {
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
    println!("written reports/pair/bound_rust.tsv, bound_table_rust.tsv, bound_scan_rust.tsv, bound_wave_rust.tsv, bound_spin_rust.tsv, bound_spin1_central_rust.tsv, bound_core_scan_rust.tsv, bound_orbital_rust.tsv, bound_orbital_scan_rust.tsv, bound_critical_rust.tsv");
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECK FAILS" });
    if !all_ok {
        std::process::exit(1);
    }
}
