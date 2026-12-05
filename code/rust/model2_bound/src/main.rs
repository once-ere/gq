//! model2_bound -- PROJECT gq, second model: the first breaking with numbers, and the two-body states of two
//! dark spinors with the momentum cutoff of the model, in every block of total angular momentum 0, 1 and 2,
//! for the pair of one member (+) and one member (-) and for the pair of two like members.
//!
//! WHY THIS PROGRAM EXISTS
//!   The owner requires the superfluid of pairs of spin zero.  The second model was chosen so that its forces
//!   favour that pair.  Before any sentence says so (rule: program, then verified output, then sentence), this
//!   program computes the two-body states of the model in all blocks and finds the lowest one, for a table of
//!   values of the parameters.
//!
//! THE SECOND MODEL (every symbol used by this program is defined here)
//!   The dark spinor Psi has eight components: a Dirac spinor (four components) for each of two members (+) and
//!   (-).  tau_3 = diag(1, -1) acts on the members.  Chiral basis: gamma^0 = [[0,1],[1,0]],
//!   gamma^j = [[0, s_j],[-s_j, 0]] (s_j the Pauli matrices), gammaCh = diag(-1,-1,1,1) (the chirality matrix),
//!   beta = gamma^0, alpha_j = gamma^0 gamma^j, Sigma_j = gammaCh alpha_j.
//!   Gauge group U(1)_V x U(1)_A with the generators T_V = 1 x tau_3/2 and T_A = gammaCh x tau_3/2 and the
//!   couplings g_V and g_A.  Potential (no mass term; a mass term is not invariant under U(1)_A):
//!       V2' = -2 G [ S_+ S_- - P_+ P_- ],   S_pm = psibar_pm psi_pm,   P_pm = psibar_pm i gammaCh psi_pm,
//!   psi_+ and psi_- the two members, psibar = psi^dagger beta, G > 0.
//!   UNITS: every dark spinor has a momentum |k| <= k_max (the momentum cutoff of the model); k_max = 1.
//!
//! PART 1. THE FIRST BREAKING (mean field)
//!   Both members get the mass m_star, with the gap equation
//!       1 = 4 G I(m_star),   I(m) = Int_{|k|<1} d^3k/((2 pi)^3 eps_k) = (1/(4 pi^2)) [sqrt(1+m^2) - m^2 asinh(1/m)],
//!   eps_k = sqrt(k^2 + m^2).  It has a solution m_star > 0 exactly when G > G_c = 1/(4 I(0)) = pi^2.
//!   The energy density along the direction m_+ = m_- = m (the channel S_+ + S_- in which V2' attracts) is
//!       E(m) = m^2/(2 G) - 4 Int_{|k|<1} d^3k/(2 pi)^3 eps_k   (+ a constant);  dE/dm = m [1/G - 4 I(m)].
//!   The condensate breaks U(1)_A and leaves U(1)_V.  The boson of U(1)_A gets the mass M_A = g_A f with
//!       f^2 = m_star^2 J(m_star),   J(m) = Int_{|k|<1} d^3k/((2 pi)^3 eps_k^3) = (1/(2 pi^2)) [asinh(1/m) - 1/sqrt(1+m^2)].
//!   Origin of f: the energy of the vacuum in a constant time component A_0 of the axial boson is lowered in
//!   second order by  -(1/2) M_A^2 A_0^2,  M_A^2 = g_A^2 sum_members (1/2)^2 sum_{s,s'} Int d^3k/(2 pi)^3
//!   |u_s(k)^dagger gammaCh v_s'(k)|^2/eps_k ,  with u (v) the spinors of positive (negative) energy of the Dirac
//!   Hamiltonian h(k) = alpha.k + beta m, normalised to 1;  sum_{s,s'} |u^dagger gammaCh v|^2 = 2 m^2/eps^2 (check B3),
//!   while the vector charge density gives sum |u^dagger v|^2 = 0 (no mass for the boson of U(1)_V; check B3).
//!   The program takes m_star as the input and computes G = 1/(4 I(m_star)), f and M_A.
//!
//! PART 2. THE TWO-BODY STATES
//!   A pair at rest:  sum_n Int d^3k/(2 pi)^3 psi_n(k) |k; n>,  |k; n> = particle 1 at the momentum k, particle 2
//!   at -k, in the spin state n (n = 0: spin zero, spin matrix -i s_2/sqrt2; n = 1, 2, 3: spin one, spin matrices
//!   s_a (-i s_2)/sqrt2).  Only |k| <= 1.  Only states of positive energy (no pairs of antiparticles).  Equation:
//!       (2 eps_q - E) psi_n'(q) + sum_n Int_{|k|<=1} d^3k/(2 pi)^3 U_n'n(q, k) psi_n(k) = 0 .
//!   E < 2 m_star is a bound state; E_b = 2 m_star - E is its binding energy.
//!   The forces of lowest order between the members (+) (particle 1) and (-) (particle 2), with c = (1/2)(-1/2):
//!     V2':           G vds,   vds = -2 [ <beta>_1 <beta>_2 - <beta i gammaCh>_1 <beta i gammaCh>_2 ]
//!     axial boson:   g_A^2 [ T - S_ii - p_i p_j S_ij/M_A^2 ]/(p^2 + M_A^2),   T = c <gammaCh>_1 <gammaCh>_2,
//!                    S_ij = c <Sigma_i>_1 <Sigma_j>_2   (static, unitary gauge; checks MP4 and RP4 of the programs
//!                    check_model2_pair.wls and model2_pair)
//!     vector boson:  g_V^2 [ zr - zj_ii ]/p^2,   zr = c <1>_1 <1>_2,   zj_ij = c <alpha_i>_1 <alpha_j>_2
//!                    (static, Feynman gauge: the same as the Coulomb gauge for particles on their mass shell)
//!   The axial boson is treated in two forms that agree for particles on their mass shell (|q| = |k|) and differ
//!   off it; the program gives the results of both:
//!     form A (unitary gauge): as above;
//!     form B (Feynman-'t Hooft gauge): g_A^2 [ T - S_ii ]/(p^2 + M_A^2) plus the exchange of the would-be
//!                    Goldstone boson pi of U(1)_A, whose coupling to the dark spinor follows from the mass term
//!                    -m_star [psibar_+ exp(i theta gammaCh) psi_+ + psibar_- exp(-i theta gammaCh) psi_-], pi = f theta:
//!                    -(m_star/f) pi Psibar i gammaCh tau_3 Psi.  Its static force between (+) and (-) is
//!                    -(4 m_star^2/f^2) c <beta i gammaCh>_1 <beta i gammaCh>_2/(p^2 + M_A^2).
//!                    On the mass shell, p.<Sigma>_1 = -2 i m_star <beta i gammaCh>_1 (the divergence of the axial
//!                    current), so that p_i p_j S_ij = 4 m_star^2 c <beta i gammaCh>_1 <beta i gammaCh>_2 and the two
//!                    forms agree (check C12).  For fast particles the term p_i p_j S_ij/M_A^2 of form A does not
//!                    fall off at large p, while the Goldstone term of form B does.
//!   with p = k - q, <X>_1 = u(q)^dagger X u(k) for particle 1 and <X>_2 = u(-q)^dagger X u(-k) for particle 2
//!   (spinors of positive energy; the spin indices are contracted with the spin matrices of the states).
//!   There is no exchange term for (+)(-): every force keeps each member what it is (checks MP6, RP2).
//!   LIKE PAIRS (+)(+) (and (-)(-), the same by the exchange of the members): c = +1/4, so both boson forces
//!   change sign, and V2' gives nothing (checks MP5, RP3).  The two particles are identical; only the states with
//!   L + S even exist (L orbital angular momentum, S spin), and in them the antisymmetrised kernel equals the
//!   direct kernel (check C6 tests that the exchange kernel is (-1)^(L+S+1) times the direct kernel).
//!
//! STATES.  psi_n(k) = sum_c Y^(c)_n(direction of k) phi_c(k), with the functions of the direction
//!   J = 0:  1S0: Y_0 = 1/sqrt(4 pi);   3P0: Y_a = n_a/sqrt(4 pi);
//!   J = 1 (e one of three unit vectors):  1P1: Y_0 = sqrt(3/(4 pi)) e.n;  3S1: Y_a = e_a/sqrt(4 pi);
//!         3D1: Y_a = (2 e_a - 6 n_a n.e)/sqrt(32 pi);   3P1: Y_a = sqrt(3/(8 pi)) (e x n)_a;
//!   J = 2 (S one of five symmetric traceless matrices with trace of S^2 equal to 1):
//!         1D2: Y_0 = sqrt(15/(8 pi)) n.S.n;   3P2: Y_a = sqrt(3/(4 pi)) (S.n)_a;
//!         3F2: Y_a = sqrt(25/(8 pi)) [n_a (n.S.n) - (2/5)(S.n)_a];   3D2: Y_a = sqrt(5/(4 pi)) (n x S.n)_a
//!   (names: 2S+1, the letter of L, J).  For each J the program computes the kernels between all four (for J = 0:
//!   two) channels; it checks that the forces connect no channels of different parity (-1)^L and none of
//!   different spin S (check C5), and solves the eight blocks
//!       {1S0}, {3P0}, {1P1}, {3S1, 3D1}, {3P1}, {1D2}, {3P2, 3F2}, {3D2}.
//!   Radial equation of a block:
//!       (2 eps_q - E) phi_c(q) + (1/(2 pi)^3) Int_0^1 k^2 dk sum_c' Ut_cc'(q, k) phi_c'(k) = 0,
//!       Ut_cc'(q, k) = (8 pi^2/(2J+1)) Int_-1^1 dx sum_m Y^(c,m)(q^).U(q, k).Y^(c',m)(k^),
//!   x the cosine of the angle between q and k (k along the third axis, q in the plane of the first and third).
//!
//! METHOD.  (1) For fixed lengths q, k every numerator is a polynomial in x; it is computed at the 12 zeros of the
//!   Chebyshev polynomial of degree 12 and interpolated (check C2).  (2) Contact terms: Fejer's quadrature on these
//!   points.  Boson terms: Int dx N(x)/(D - b x), D = q^2 + k^2 + M^2, b = 2 q k, with the variable
//!   y = ln(D - b x) and 48 Gauss-Legendre points in y.  (3) Momenta: N Gauss-Legendre points in u on (0, 1),
//!   k = p0 (exp(s u) - 1), s = ln(1 + 1/p0) (points dense near p0); p0 = min(0.05, Bohr momentum of the vector
//!   boson) when g_V > 0, else 0.05.  (4) The massless vector boson: its kernel has a logarithmic singularity at
//!   k = q.  It is subtracted (method of Lande):
//!       Int_0^1 dk k^2 U(q,k) phi(k) = Int_0^1 dk [k^2 U(q,k) phi(k) - c(q) (k/q) L(q,k) phi(q)]
//!                                      + c(q) [1 + ((1 - q^2)/(2q)) ln((1+q)/(1-q))] phi(q),
//!   L(q,k) = ln|(q+k)/(q-k)|, c(q) = g_V^2 N_zc(q, q, x = 1) (Int_0^1 dk (k/q) L(q,k) = 1 + ((1-q^2)/(2q))
//!   ln((1+q)/(1-q)), check C9), and at k = q the bracket has the finite limit (g_V^2/2) Int dx [N_zc(x) - N_zc(1)]/(1 - x).
//!   The subtracted function (k/q) L(q,k) vanishes like k^2 at k = 0.  (A first version subtracted (q/k) L(q,k),
//!   which tends to 2 at k = 0; the part of its integral below the smallest grid momentum was then missed, and in
//!   the block 3P2-3F2 of the like pairs this produced a spurious eigenvalue below the threshold, of about 1e-8,
//!   carried by the smallest grid momentum alone and shrinking with N.  Checks C10 and C11 now guard against such
//!   states.)  (5) With chi_c(k_i) = k_i sqrt(w_i) phi_c(k_i) the equation
//!   is the eigenvalue problem of a real symmetric matrix; all its eigenvalues are found by Householder's reduction
//!   and the QL algorithm, and the lowest one is checked by bisection with Sylvester's law of inertia (check C8).
//!
//! CHECKS printed by the program (verdict "verified" or "FAILS"):
//!   B1  I(m) and J(m) by quadrature agree with their closed forms; G_c = pi^2
//!   B2  the energy E(m) along m_+ = m_- has its minimum (scan) at the m_star of the gap equation
//!   B3  sum_{s,s'} |u^dagger gammaCh v|^2 = 2 m^2/eps^2 and sum |u^dagger v|^2 = 0 from explicit spinors
//!   C1  the functions of the direction are orthonormal
//!   C2  interpolation in x reproduces directly computed numerators
//!   C3  the kernel is real and symmetric: U_cc'(q,k) = U_c'c(k,q), imaginary parts zero
//!   C4  the kernels of slow particles (factors at rest) agree with their closed forms (divided by 4 pi)
//!           1S0 of (+)(-): -2 G_x - 1/(4 f^2) - (g_A^2/2) A(M_A) - (g_V^2/4) A(0)
//!           3S1 of (+)(-): -2 G_x + 1/(12 f^2) + (g_A^2/6) A(M_A) - (g_V^2/4) A(0)
//!           1S0 of like members: -2 G_1 + 1/(4 f^2) + (g_A^2/2) A(M_A) + (g_V^2/4) A(0)
//!       (G_x the cross coupling of (+) and (-), G_1 the coupling within one member: version 1 G_x = G, G_1 = 0;
//!       version 2 G_x = 0, G_1 = G)
//!       with A(M) = ln((D + 2qk)/(D - 2qk))/(4 q k), D = q^2 + k^2 + M^2
//!   C5  no kernel element connects channels of different parity or of different spin
//!   C6  like pairs: the exchange kernel is (-1)^(L+S+1) times the direct kernel in every block
//!   C7  hydrogen test: only the vector boson, factors at rest, kinetic energy 2 m + k^2/m: the lowest levels of
//!       1S0, 1P1, 1D2 and the second level of 1S0 are -E_Ry/n^2 (n = 1, 2, 3, 2), E_Ry = m g_V^4/(1024 pi^2),
//!       to a relative 2e-3
//!   C8  the lowest eigenvalue from the QL algorithm agrees with the one from bisection
//!   C9  the integral of (k/q) L(q,k) by quadrature agrees with its closed form
//!   C10 convergence: wherever the lowest eigenvalue of a block lies below the threshold with N = 96 or N = 128
//!       momenta, the two agree to a relative 1e-3 or an absolute 1e-9
//!   C11 no state counted as bound has more than 1 percent of its norm at the smallest grid momentum
//!   C12 on the mass shell (|q| = |k|) the numerator p_i p_j S_ij of form A equals 4 m_star^2 times the Goldstone
//!       numerator c <beta i gammaCh>_1 <beta i gammaCh>_2 of form B, in every channel pair
//!
//! VERSION 2 OF THE POTENTIAL (the argument 2):  V2 = -G_1 [S_+^2 + P_+^2 + S_-^2 + P_-^2] - 2 G_x [S_+ S_- - P_+ P_-]
//!   with a negligible G_x (set to 0 for the forces) and G_1 = G = 1/(4 I(m_star)).  The term with G_1 is invariant
//!   also under the axial rotation of both members by the same angle (psi_pm -> exp(i beta gammaCh) psi_pm), which
//!   G_x breaks; the forces between (+) and (-) then come from the bosons alone, and like members feel the contact
//!   -2 G_1 [<beta>_1 <beta>_2 + <beta i gammaCh>_1 <beta i gammaCh>_2] (its exchange relation is part of check C6).
//! BUILD AND RUN (from the folder code/rust/model2_bound):  timeout -k 10 360 cargo run --release [-- 2]
//! OUTPUT (version 1; version 2 writes the same files into reports/model2v2/):
//!   reports/model2/bound_rust.tsv (quantity, value), reports/model2/bound_table_rust.tsv (the lowest
//!   eigenvalue of every block for every parameter set and both forms) and reports/model2/bound_n24_rust.tsv (the two
//!   lowest eigenvalues of every block with N = 24 momenta for m_star = 0.3, g_A = 0.5 and 2, g_V = 0 and 1, both
//!   forms, for the comparison with the Python program code/python/model2_bound.py).  Rust standard library only.


use std::fs;
use std::time::Instant;

include!("kernel.rs");

// ------------------------------------------------------------------------------------------------
// main
// ------------------------------------------------------------------------------------------------
const FORM_NAME: [&str; 2] = ["A", "B"];
fn main() {
    // VERSION OF THE POTENTIAL (command-line argument; none = 1):
    //   1:  V2' = -2 G [S_+ S_- - P_+ P_-]                      (cross coupling G_x = G, coupling within a member G_1 = 0)
    //   2:  V2 = -G_1 [S_+^2 + P_+^2 + S_-^2 + P_-^2] - 2 G_x [S_+ S_- - P_+ P_-], with G_x negligible for the forces
    //       (G_x = 0 here; G_1 = G); both members get the mass from 1 = 4 (G_1 + G_x) I(m), so G = G_1 + G_x is fixed by
    //       m_star as before.  The contact within one member acts between like members:
    //       -2 G_1 [<beta>_1 <beta>_2 + <beta i gammaCh>_1 <beta i gammaCh>_2] (check C4 tests it at rest).
    let version: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(1);
    assert!(version == 1 || version == 2, "version must be 1 or 2");
    let (fx, f1) = if version == 1 { (1.0, 0.0) } else { (0.0, 1.0) }; // G_x = fx G, G_1 = f1 G
    let outdir = if version == 1 { "../../../reports/model2" } else { "../../../reports/model2v2" };
    println!("VERSION {} OF THE POTENTIAL", version);
    let clock = Instant::now();
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut checks: Vec<(String, String, bool)> = Vec::new();
    let put = |rows: &mut Vec<(String, String)>, name: String, x: f64| {
        rows.push((name, format!("{:.12e}", x)));
    };

    // ---------------- part 1: the first breaking ----------------
    let m_list = [0.1, 0.2, 0.3, 0.5];
    let ga_list = [0.25, 0.5, 1.0, 2.0, 4.0];
    let gv_list = [0.0, 0.5, 1.0, 2.0];
    println!("PART 1. THE FIRST BREAKING (units k_max = 1)");
    let gc = 1.0 / (4.0 * i_closed(0.0));
    let mut b1: f64 = (gc - PI * PI).abs() / (PI * PI);
    let mut b2_ok = true;
    let mut fs = Vec::new();
    let mut gs = Vec::new();
    let (gx, gw) = gauss_legendre(200);
    for &m in &m_list {
        let iq = radial(&|k: f64| 1.0 / (k * k + m * m).sqrt());
        let jq = radial(&|k: f64| 1.0 / (k * k + m * m).powf(1.5));
        b1 = b1.max((iq - i_closed(m)).abs() / i_closed(m)).max((jq - j_closed(m)).abs() / j_closed(m));
        let g = 1.0 / (4.0 * i_closed(m));
        let f = m * j_closed(m).sqrt();
        // B2: the minimum of E(m) along m_+ = m_- by a scan of 2000 points on (0, 1.5)
        let mut best = (0.0, f64::INFINITY);
        for s in 1..=2000 {
            let mm = 1.5 * s as f64 / 2000.0;
            let en = energy(mm, g, &gx, &gw);
            if en < best.1 {
                best = (mm, en);
            }
        }
        b2_ok &= (best.0 - m).abs() <= 1.5 / 2000.0;
        println!("m_star = {:<5} G = {:.6} (G/G_c = {:.6})  f = {:.6}  1/(4 f^2) = {:.4}  minimum of E(m) found by the scan at m = {:.4}", m, g, g / (PI * PI), f, 0.25 / (f * f), best.0);
        put(&mut rows, format!("m_star = {}: G", m), g);
        put(&mut rows, format!("m_star = {}: G/G_c", m), g / (PI * PI));
        put(&mut rows, format!("m_star = {}: f", m), f);
        put(&mut rows, format!("m_star = {}: 1/(4 f^2)", m), 0.25 / (f * f));
        put(&mut rows, format!("m_star = {}: minimum of E(m) by the scan", m), best.0);
        fs.push(f);
        gs.push(g);
    }
    put(&mut rows, "G_c".into(), gc);
    checks.push(("B1".into(), format!("I(m), J(m) by quadrature against the closed forms, and G_c = pi^2: largest relative deviation {:.2e}", b1), b1 < 1e-10));
    checks.push(("B2".into(), "the minimum of E(m) along m_+ = m_- lies at the m_star of the gap equation (scan step 7.5e-4), for every m_star".into(), b2_ok));

    let d = dirac();
    let v = vertices(&d);
    let st = spin_states();
    // B3
    let mut b3: f64 = 0.0;
    for &m in &m_list {
        for kk in [[0.3, -0.2, 0.5], [0.0, 0.0, 0.9], [0.7, 0.1, 0.0]] {
            let eps2 = dot3(kk, kk) + m * m;
            let mut sa = 0.0;
            let mut sv = 0.0;
            for s1 in 0..2 {
                for s2 in 0..2 {
                    let u = spinor(&d, kk, s1, m);
                    let w = spinor_neg(&d, kk, s2, m);
                    sa += sandwich(&u, &d.gch, &w).abs().powi(2);
                    sv += sandwich(&u, &d.one, &w).abs().powi(2);
                }
            }
            b3 = b3.max((sa - 2.0 * m * m / eps2).abs()).max(sv);
        }
    }
    checks.push(("B3".into(), format!("sum |u^dagger gammaCh v|^2 = 2 m^2/eps^2 and sum |u^dagger v|^2 = 0 from explicit spinors (4 masses, 3 momenta): largest deviation {:.2e}", b3), b3 < 1e-14));

    // ---------------- part 2: checks of the method ----------------
    let (cxs, bws, fws) = chebyshev();
    let t = Tools { d, v, st, five: five_matrices(), cx: cxs, bw: bws, fw: fws, gy: gauss_legendre(48) };

    // C1: orthonormality of the functions of the direction
    let mut c1: f64 = 0.0;
    {
        let (xs, ws) = gauss_legendre(24);
        for j in 0..NJ {
            for ca in 0..NCH[j] {
                for cb in 0..NCH[j] {
                    for ma in 0..MULT[j] {
                        for mb in 0..MULT[j] {
                            let mut s = 0.0;
                            for (x, w) in xs.iter().zip(ws.iter()) {
                                for a in 0..64 {
                                    let ph = 2.0 * PI * (a as f64 + 0.5) / 64.0;
                                    let sx = (1.0 - x * x).sqrt();
                                    let n = [sx * ph.cos(), sx * ph.sin(), *x];
                                    let ya = yfun(j, ca, ma, n, &t.five);
                                    let yb = yfun(j, cb, mb, n, &t.five);
                                    s += w * (2.0 * PI / 64.0) * (0..4).map(|r| ya[r] * yb[r]).sum::<f64>();
                                }
                            }
                            let want = if ca == cb && ma == mb { 1.0 } else { 0.0 };
                            c1 = c1.max((s - want).abs());
                        }
                    }
                }
            }
        }
    }
    checks.push(("C1".into(), format!("the functions of the direction are orthonormal: largest deviation {:.2e}", c1), c1 < 1e-12));

    // C2: interpolation in x
    let mut c2: f64 = 0.0;
    {
        let m = 0.3;
        for &(q, k) in &[(0.2, 0.7), (0.9, 0.35), (0.05, 0.6)] {
            let (n, _) = numerators(&t, m, q, k, None, -0.25, true, false);
            for &x in &[-0.83_f64, -0.2, 0.41, 0.97] {
                let sinx = (1.0 - x * x).sqrt();
                let fac = factors(&t.d, &t.v, &t.st, [0.0, 0.0, k], [q * sinx, 0.0, q * x], m, -0.25, true, false);
                let (c, _) = contract(&t, q, k, x, &fac, false);
                let mut big: f64 = 1e-30;
                for cp in 0..NCP {
                    for e in 0..NQ {
                        big = big.max(c[cp][e].abs());
                    }
                }
                for cp in 0..NCP {
                    for e in 0..NQ {
                        c2 = c2.max((interpolate(x, &t.cx, &t.bw, &n[cp][e]) - c[cp][e]).abs() / big);
                    }
                }
            }
        }
    }
    checks.push(("C2".into(), format!("numerators interpolated from 12 points in x against direct values (3 pairs of momenta, 4 values of x): largest relative deviation {:.2e}", c2), c2 < 1e-11));

    // C3, C5: symmetry and the absence of couplings between parities and spins (m = 0.3, a few momenta)
    let mut c3: f64 = 0.0;
    let mut c3i: f64 = 0.0;
    let mut c5: f64 = 0.0;
    {
        let m = 0.3;
        let masses = [0.07, 0.2];
        for &(q, k) in &[(0.2, 0.7), (0.9, 0.35), (0.05, 0.6), (0.5, 0.51)] {
            let (a, ia) = pair_kernel(&t, m, q, k, None, &masses, false);
            let (b, ib) = pair_kernel(&t, m, k, q, None, &masses, false);
            c3i = c3i.max(ia).max(ib);
            for j in 0..NJ {
                for cb in 0..NCH[j] {
                    for ck in 0..NCH[j] {
                        let x = OFF[j] + cb * NCH[j] + ck;
                        let y = OFF[j] + ck * NCH[j] + cb;
                        let mut vals_a = vec![a.contact[x], a.vecr[x]];
                        let mut vals_b = vec![b.contact[y], b.vecr[y]];
                        for ig in 0..2 {
                            for fm in 0..2 {
                                vals_a.push(a.heavy[ig][fm][x]);
                                vals_b.push(b.heavy[ig][fm][y]);
                            }
                        }
                        let scale = 1.0 + vals_a.iter().map(|z| z.abs()).fold(0.0, f64::max);
                        for (za, zb) in vals_a.iter().zip(vals_b.iter()) {
                            c3 = c3.max((za - zb).abs() / scale);
                        }
                        let same = (CH_L[j][cb] % 2 == CH_L[j][ck] % 2) && CH_S[j][cb] == CH_S[j][ck];
                        if !same {
                            for za in &vals_a {
                                c5 = c5.max(za.abs());
                            }
                        }
                    }
                }
            }
        }
    }
    checks.push(("C3".into(), format!("U_cc'(q,k) = U_c'c(k,q) for every piece of the kernel, both forms (largest relative deviation {:.2e}); imaginary parts at most {:.2e}", c3, c3i), c3 < 1e-12 && c3i < 1e-13));
    checks.push(("C5".into(), format!("no element connects channels of different parity or spin (both forms): largest such element {:.2e}", c5), c5 < 1e-12));

    // C4: slow particles, closed forms for 1S0 and 3S1 (divided by 4 pi), form A
    let mut c4: f64 = 0.0;
    {
        let m = 0.3;
        let g = 1.0 / (4.0 * i_closed(m));
        let f = m * j_closed(m).sqrt();
        let ga = 1.3;
        let mm = ga * f;
        let gv = 0.7;
        let restf = factors(&t.d, &t.v, &t.st, [0.0; 3], [0.0; 3], m, -0.25, true, false);
        for &(q, k) in &[(0.2, 0.7), (0.9, 0.35), (0.05, 0.6)] {
            let (pk, _) = pair_kernel(&t, m, q, k, Some(&restf), &[mm], false);
            let a = |mass: f64| {
                let dd = q * q + k * k + mass * mass;
                ((dd + 2.0 * q * k) / (dd - 2.0 * q * k)).ln() / (4.0 * q * k)
            };
            let (gx, gl) = (fx * g, f1 * g);
            let u1s0 = (gx * pk.contact[0] + ga * ga * pk.heavy[0][0][0] + gv * gv * pk.vecr[0]) / (4.0 * PI);
            let w1s0 = -2.0 * gx - 0.25 / (f * f) - 0.5 * ga * ga * a(mm) - 0.25 * gv * gv * a(0.0);
            let cp = OFF[1] + NCH[1] + 1; // (3S1, 3S1)
            let u3s1 = (gx * pk.contact[cp] + ga * ga * pk.heavy[0][0][cp] + gv * gv * pk.vecr[cp]) / (4.0 * PI);
            let w3s1 = -2.0 * gx + 1.0 / (12.0 * f * f) + ga * ga * a(mm) / 6.0 - 0.25 * gv * gv * a(0.0);
            // like pair 1S0: the boson forces with the opposite sign and the contact within one member
            let l1s0 = (gl * pk.contact_l[0] - ga * ga * pk.heavy[0][0][0] - gv * gv * pk.vecr[0]) / (4.0 * PI);
            let wl1s0 = -2.0 * gl + 0.25 / (f * f) + 0.5 * ga * ga * a(mm) + 0.25 * gv * gv * a(0.0);
            c4 = c4.max((u1s0 - w1s0).abs() / w1s0.abs()).max((u3s1 - w3s1).abs() / w3s1.abs()).max((l1s0 - wl1s0).abs() / wl1s0.abs());
        }
    }
    checks.push(("C4".into(), format!("slow-particle kernels of 1S0 and 3S1 of (+)(-) and of 1S0 of like pairs (form A) against their closed forms: largest relative deviation {:.2e}", c4), c4 < 1e-10));

    // C6: like pairs, exchange kernel = (-1)^(L+S+1) times the direct kernel
    let mut c6: f64 = 0.0;
    {
        let m = 0.3;
        let mm: f64 = 0.15;
        for &(q, k) in &[(0.2, 0.7), (0.9, 0.35), (0.45, 0.5)] {
            let (nd, _) = numerators(&t, m, q, k, None, 0.25, false, false);
            let (ne, _) = numerators(&t, m, q, k, None, 0.25, false, true);
            for j in 0..NJ {
                for cb in 0..NCH[j] {
                    for ck in 0..NCH[j] {
                        let same = (CH_L[j][cb] % 2 == CH_L[j][ck] % 2) && CH_S[j][cb] == CH_S[j][ck];
                        if !same {
                            continue;
                        }
                        let cp = OFF[j] + cb * NCH[j] + ck;
                        let sign = if (CH_L[j][cb] + CH_S[j][cb]) % 2 == 0 { -1.0 } else { 1.0 };
                        let dd = q * q + k * k;
                        let pieces: [(usize, usize, f64); 3] = [(0, 1, mm), (0, 4, mm), (3, 3, 0.0)];
                        for &(e1, e2, mass) in &pieces {
                            let (da, db) = (nd[cp][e1], nd[cp][e2]);
                            let (ea, eb) = (ne[cp][e1], ne[cp][e2]);
                            let w2 = if e1 == 3 { 0.0 } else { 1.0 / (mm * mm) };
                            let dir_v = ang(&t, &|x: f64| interpolate(x, &t.cx, &t.bw, &da) - w2 * interpolate(x, &t.cx, &t.bw, &db), dd + mass * mass, 2.0 * q * k);
                            let exc_v = ang(&t, &|x: f64| interpolate(-x, &t.cx, &t.bw, &ea) - w2 * interpolate(-x, &t.cx, &t.bw, &eb), dd + mass * mass, 2.0 * q * k);
                            c6 = c6.max((exc_v - sign * dir_v).abs() / (1e-3 + dir_v.abs()));
                        }
                        // the contact within one member (version 2): no denominator, Fejer's quadrature
                        let dl = nd[cp][6];
                        let el = ne[cp][6];
                        let dir_c: f64 = (0..MX).map(|s| t.fw[s] * dl[s]).sum();
                        let exc_c: f64 = (0..MX).map(|s| t.fw[s] * interpolate(-t.cx[s], &t.cx, &t.bw, &el)).sum();
                        c6 = c6.max((exc_c - sign * dir_c).abs() / (1e-3 + dir_c.abs()));
                    }
                }
            }
        }
    }
    checks.push(("C6".into(), format!("like pairs: exchange kernel = (-1)^(L+S+1) x direct kernel in every block, for the axial boson of both forms, the vector boson and the contact within one member (3 pairs of momenta): largest relative deviation {:.2e}", c6), c6 < 1e-10));

    // C9: the subtraction integral
    let mut c9: f64 = 0.0;
    {
        let (xs, ws) = gauss_legendre(400);
        for &q in &[0.003, 0.1, 0.5, 0.9, 0.999] {
            // Int_0^q and Int_q^1 of (k/q) L(q,k), with k = q (1 - s^2) and k = q + (1 - q) s^2 (s in (0,1))
            let mut s1 = 0.0;
            let mut s2 = 0.0;
            for (x, w) in xs.iter().zip(ws.iter()) {
                let s = 0.5 * (x + 1.0);
                let k1 = q * (1.0 - s * s);
                if k1 > 0.0 {
                    s1 += 0.5 * w * (k1 / q) * lfun(q, k1) * (2.0 * q * s);
                }
                let k2 = q + (1.0 - q) * s * s;
                s2 += 0.5 * w * (k2 / q) * lfun(q, k2) * (2.0 * (1.0 - q) * s);
            }
            let want = sub_integral(q);
            c9 = c9.max((s1 + s2 - want).abs() / want);
        }
    }
    checks.push(("C9".into(), format!("Int_0^1 (k/q) L(q,k) dk by quadrature against 1 + ((1-q^2)/(2q)) ln((1+q)/(1-q)) (5 values of q): largest relative deviation {:.2e}", c9), c9 < 1e-6));

    // C12: the on-shell identity between the two forms
    let mut c12: f64 = 0.0;
    {
        for &m in &[0.1, 0.3] {
            for &qk in &[0.05, 0.4, 0.95] {
                let (n, _) = numerators(&t, m, qk, qk, None, -0.25, true, false);
                // scale: the largest |p_i p_j S_ij| of all channel pairs and angles at this momentum
                let big = (0..NCP).map(|cp| n[cp][1].iter().map(|z| z.abs()).fold(0.0, f64::max)).fold(1e-300, f64::max);
                for cp in 0..NCP {
                    for s in 0..MX {
                        c12 = c12.max((n[cp][1][s] - 4.0 * m * m * n[cp][4][s]).abs() / big);
                    }
                }
            }
        }
    }
    checks.push(("C12".into(), format!("on the mass shell (|q| = |k|, 2 masses, 3 momenta, 12 angles) p_i p_j S_ij = 4 m_star^2 c <beta i gammaCh>_1 <beta i gammaCh>_2 in every channel pair: largest deviation relative to the largest |p_i p_j S_ij| {:.2e}", c12), c12 < 1e-12));

    // C7: hydrogen test
    let mut c7: f64 = 0.0;
    let mut c8: f64 = 0.0;
    {
        let m = 0.3;
        let gv: f64 = 1.0;
        let ery = m * gv.powi(4) / (1024.0 * PI * PI);
        let pb = m * gv * gv / (32.0 * PI);
        let restf = factors(&t.d, &t.v, &t.st, [0.0; 3], [0.0; 3], m, -0.25, true, false);
        let gr = make_grid(&t, m, 96, pb, Some(&restf), &[1.0]);
        let mut line = String::new();
        for (b, want_n) in [(0usize, 1.0f64), (2, 2.0), (5, 3.0)] {
            let (h, size) = matrix(&gr, b, false, 0.0, 0.0, 0.0, 0, 0, gv * gv, m, true);
            let ev = eigenvalues(&h, size);
            let e0 = ev[0] - 2.0 * m;
            let want = -ery / (want_n * want_n);
            c7 = c7.max((e0 - want).abs() / want.abs());
            line += &format!("  {}: {:.6e} (want {:.6e})", SB_NAME[b], e0, want);
            if b == 0 {
                let e1 = ev[1] - 2.0 * m;
                c7 = c7.max((e1 + ery / 4.0).abs() / (ery / 4.0));
                line += &format!("  2S: {:.6e} (want {:.6e})", e1, -ery / 4.0);
                let eb = lowest_by_bisection(&h, size);
                c8 = c8.max((eb - ev[0]).abs());
            }
        }
        println!("C7 hydrogen test (E_Ry = {:.6e}):{}", ery, line);
        put(&mut rows, "hydrogen test: E_Ry".into(), ery);
    }
    checks.push(("C7".into(), format!("hydrogen test with the subtraction of the singularity: largest relative deviation {:.2e}", c7), c7 < 2e-3));
    println!("checks of the method done ({:.1} s)", clock.elapsed().as_secs_f64());
    for (id, what, ok) in &checks {
        println!("{:<5}{:<10}{}", id, if *ok { "verified" } else { "FAILS" }, what);
    }

    // ---------------- the table of the parameters ----------------
    println!();
    println!("PART 2. THE LOWEST EIGENVALUE MINUS 2 m_star OF EVERY BLOCK (negative: a bound state); N = 96 momenta");
    let mut table = String::from("form\tm_star\tg_A\tg_V\tpair\tblock\tlowest eigenvalue minus 2 m_star (N=96)\tthe same (N=128)\tnumber below 2 m_star (N=96)\n");
    let mut c10: f64 = 0.0;
    let mut c10_where = String::new();
    let mut c11: f64 = 0.0;
    let mut c11_where = String::new();
    let mut imag_all: f64 = 0.0;
    let mut verdicts: Vec<String> = Vec::new();
    let mut count = [[0usize; 4]; 2]; // per form: [1S0 bound and lowest, nothing bound, another block lowest, like pair bound]
    for (im_, &m) in m_list.iter().enumerate() {
        let g = gs[im_];
        let f = fs[im_];
        let masses: Vec<f64> = ga_list.iter().map(|ga| ga * f).collect();
        for &gv in &gv_list {
            let pb = m * gv * gv / (32.0 * PI);
            let p0 = if gv > 0.0 { pb.min(0.05) } else { 0.05 };
            let g96 = make_grid(&t, m, 96, p0, None, &masses);
            let g64 = make_grid(&t, m, 128, p0, None, &masses); // the finer grid of check C10
            imag_all = imag_all.max(g96.imag).max(g64.imag);
            for form in 0..2 {
                for (ig, &ga) in ga_list.iter().enumerate() {
                    let mut best: (f64, String) = (f64::INFINITY, String::new());
                    let mut e1s0 = f64::INFINITY;
                    let mut second: (f64, String) = (f64::INFINITY, String::new());
                    let mut like_bound = false;
                    let mut rms1s0 = 0.0;
                    let mut line = format!("{} m_star {:<4} g_A {:<5} g_V {:<4}|", FORM_NAME[form], m, ga, gv);
                    for like in [false, true] {
                        for b in 0..NSB {
                            if like && sb_ls(b) % 2 == 1 {
                                continue;
                            }
                            let (h, size) = matrix(&g96, b, like, fx * g, f1 * g, ga * ga, ig, form, gv * gv, m, false);
                            let ev = eigenvalues(&h, size);
                            let (h64, s64) = matrix(&g64, b, like, fx * g, f1 * g, ga * ga, ig, form, gv * gv, m, false);
                            let ev64 = eigenvalues(&h64, s64);
                            let e0 = ev[0] - 2.0 * m;
                            let e064 = ev64[0] - 2.0 * m;
                            let nb = ev.iter().filter(|&&x| x < 2.0 * m).count();
                            let pname = if like { "like" } else { "(+)(-)" };
                            if e0 < 0.0 || e064 < 0.0 {
                                let dev = (e0 - e064).abs();
                                if dev > 1e-9 && dev > 1e-3 * e0.abs() && dev / (1e-12 + e0.abs()) > c10 {
                                    c10 = dev / (1e-12 + e0.abs());
                                    c10_where = format!("form {} m_star {} g_A {} g_V {} {} {}: {:.6e} against {:.6e}", FORM_NAME[form], m, ga, gv, pname, SB_NAME[b], e0, e064);
                                }
                            }
                            if e0 < 0.0 {
                                let x = eigenvector(&h, size, ev[0]);
                                let nch = SB_CH[b].len();
                                let w0: f64 = (0..nch).map(|c| x[c] * x[c]).sum();
                                if w0 > c11 {
                                    c11 = w0;
                                    c11_where = format!("form {} m_star {} g_A {} g_V {} {} {}", FORM_NAME[form], m, ga, gv, pname, SB_NAME[b]);
                                }
                                if !like && b == 0 {
                                    let mut k2 = 0.0;
                                    for i in 0..g96.n {
                                        k2 += x[i] * x[i] * g96.ks[i] * g96.ks[i];
                                    }
                                    rms1s0 = k2.sqrt();
                                }
                            }
                            table += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{:.10e}\t{:.10e}\t{}\n", FORM_NAME[form], m, ga, gv, pname, SB_NAME[b], e0, e064, nb);
                            let tag = format!("{}{}", if like { "L:" } else { "" }, SB_NAME[b]);
                            line += &format!(" {} {:.3e}", tag, e0);
                            if like && e0 < 0.0 {
                                like_bound = true;
                            }
                            if !like && b == 0 {
                                e1s0 = e0;
                            } else if e0 < second.0 {
                                second = (e0, format!("{} {}", pname, SB_NAME[b]));
                            }
                            if e0 < best.0 {
                                best = (e0, format!("{} {}", pname, SB_NAME[b]));
                            }
                        }
                    }
                    let kind = if e1s0 < 0.0 && e1s0 < second.0 {
                        0
                    } else if best.0 >= 0.0 {
                        1
                    } else {
                        2
                    };
                    count[form][kind] += 1;
                    if like_bound {
                        count[form][3] += 1;
                    }
                    println!("{}", line);
                    let what = match kind {
                        0 => format!("1S0 of (+)(-) is bound and the lowest state; binding energy {:.6e} = {:.4} m_star, root mean square momentum {:.4} k_max; next lowest {} at {:.6e}", -e1s0, -e1s0 / m, rms1s0, second.1, second.0),
                        1 => "no block has a bound state".to_string(),
                        _ => format!("the lowest state is {} at {:.6e}, not 1S0 of (+)(-) ({:.6e})", best.1, best.0, e1s0),
                    };
                    verdicts.push(format!("form {} m_star {} g_A {} g_V {}: {}", FORM_NAME[form], m, ga, gv, what));
                    let tag = format!("form {}, m_star = {}, g_A = {}, g_V = {}", FORM_NAME[form], m, ga, gv);
                    put(&mut rows, format!("{}: 1S0 of (+)(-), lowest eigenvalue minus 2 m_star", tag), e1s0);
                    put(&mut rows, format!("{}: lowest eigenvalue minus 2 m_star of all other blocks of both pairs", tag), second.0);
                    rows.push((format!("{}: outcome (0 = 1S0 of (+)(-) bound and lowest, 1 = nothing bound, 2 = another block lowest)", tag), format!("{}", kind)));
                    if kind == 0 {
                        put(&mut rows, format!("{}: 1S0 of (+)(-), root mean square momentum of the bound state", tag), rms1s0);
                    }
                }
            }
        }
        println!("  (m_star = {} done, {:.1} s)", m, clock.elapsed().as_secs_f64());
    }

    // ---------------- 24 momenta, for the comparison with the Python program code/python/model2_bound.py ----------------
    let mut n24 = String::from("form\tm_star\tg_A\tg_V\tpair\tblock\tlowest eigenvalue minus 2 m_star (N=24)\tsecond eigenvalue minus 2 m_star (N=24)\n");
    {
        let im_ = 2;
        let m = m_list[im_];
        let g = gs[im_];
        let f = fs[im_];
        let gas = [0.5, 2.0];
        let masses: Vec<f64> = gas.iter().map(|ga| ga * f).collect();
        for &gv in &[0.0, 1.0] {
            let pb = m * gv * gv / (32.0 * PI);
            let p0 = if gv > 0.0 { pb.min(0.05) } else { 0.05 };
            let g24 = make_grid(&t, m, 24, p0, None, &masses);
            for form in 0..2 {
                for (ig, &ga) in gas.iter().enumerate() {
                    for like in [false, true] {
                        for b in 0..NSB {
                            if like && sb_ls(b) % 2 == 1 {
                                continue;
                            }
                            let (h, size) = matrix(&g24, b, like, fx * g, f1 * g, ga * ga, ig, form, gv * gv, m, false);
                            let ev = eigenvalues(&h, size);
                            n24 += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{:.15e}\t{:.15e}\n", FORM_NAME[form], m, ga, gv, if like { "like" } else { "(+)(-)" }, SB_NAME[b], ev[0] - 2.0 * m, ev[1] - 2.0 * m);
                        }
                    }
                }
            }
        }
    }
    // C8 also on realistic matrices
    {
        let m = 0.3;
        let f = fs[2];
        let g = gs[2];
        let masses = [f];
        let gr = make_grid(&t, m, 48, 0.05, None, &masses);
        for form in 0..2 {
            for b in 0..NSB {
                let (h, size) = matrix(&gr, b, false, fx * g, f1 * g, 1.0, 0, form, 0.0, m, false);
                let ev = eigenvalues(&h, size);
                let eb = lowest_by_bisection(&h, size);
                c8 = c8.max((eb - ev[0]).abs());
            }
        }
    }
    checks.push(("C8".into(), format!("lowest eigenvalue by the QL algorithm against bisection (hydrogen matrix and eight blocks of both forms with g_A = 1): largest difference {:.2e}", c8), c8 < 1e-9));
    checks.push(("C10".into(), if c10 == 0.0 { "wherever a block has an eigenvalue below the threshold, N = 96 and N = 128 agree to a relative 1e-3 or an absolute 1e-9 (both forms, all parameter sets)".to_string() } else { format!("N = 96 and N = 128 differ by a relative {:.2e} at {}", c10, c10_where) }, c10 == 0.0));
    checks.push(("C11".into(), format!("largest part of the norm of a state counted as bound at the smallest grid momentum: {:.2e} ({})", c11, c11_where), c11 < 0.01));
    checks.push(("C3b".into(), format!("imaginary parts of all numerators on all grids at most {:.2e}", imag_all), imag_all < 1e-12));

    println!();
    println!("VERDICTS");
    for vline in &verdicts {
        println!("{}", vline);
    }
    println!();
    for form in 0..2 {
        let line = format!("form {}: of {} parameter sets, 1S0 of (+)(-) bound and lowest in {}, nothing bound in {}, another block lowest in {}; like pairs bound in {}", FORM_NAME[form], count[form].iter().take(3).sum::<usize>(), count[form][0], count[form][1], count[form][2], count[form][3]);
        println!("{}", line);
        rows.push((format!("form {}: parameter sets with 1S0 of (+)(-) bound and lowest", FORM_NAME[form]), format!("{}", count[form][0])));
        rows.push((format!("form {}: parameter sets with no bound state", FORM_NAME[form]), format!("{}", count[form][1])));
        rows.push((format!("form {}: parameter sets with another block lowest", FORM_NAME[form]), format!("{}", count[form][2])));
        rows.push((format!("form {}: parameter sets with a bound like pair", FORM_NAME[form]), format!("{}", count[form][3])));
    }
    println!();
    println!("CHECKS");
    let mut all_ok = true;
    for (id, what, ok) in &checks {
        println!("{:<5}{:<10}{}", id, if *ok { "verified" } else { "FAILS" }, what);
        all_ok &= *ok;
        rows.push((format!("check {}", id), format!("{} -- {}", if *ok { "verified" } else { "FAILS" }, what)));
    }
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECKS FAIL" });
    println!("time {:.1} s", clock.elapsed().as_secs_f64());
    let mut out = String::from("quantity\tvalue\n");
    for (a, b) in &rows {
        out += &format!("{}\t{}\n", a, b);
    }
    fs::create_dir_all(outdir).expect("folder");
    fs::write(format!("{}/bound_rust.tsv", outdir), out).expect("write");
    fs::write(format!("{}/bound_table_rust.tsv", outdir), table).expect("write");
    fs::write(format!("{}/bound_n24_rust.tsv", outdir), n24).expect("write");
}
