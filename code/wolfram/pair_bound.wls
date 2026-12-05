(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   pair_bound.wls  --  PROJECT gq: one member (+) and one member (-) of the dark
   spinor as a bound state of two slow particles held together by the zeugon,
   in the state of spin zero (the pair of the project) and in the state of spin one.
     Part 1: exact checks U1 to U10 of the formulas;
     Part 2: the binding energies by a third method (the solver IDA), compared
             with the Rust program pair_bound;
     Part 3: the five figures.

   SYMBOLS (registry of the MASTER provenance; names inside this program in brackets)
     m_star [m]      mass of the dark spinor after the first breaking
     alpha_Z [al]    g_I^2/(16 pi): strength of the zeugon force between a member (+) and a member (-)
     m_Y [mY]        mass of the two heavy gauge bosons of dark isospin;  f: the decay constant, m_Y = g_I sin(theta_star) f
     gamma [gam]     strength of the central force of the heavy bosons in units of the zeugon's attraction:
                     2 (1 + sin^2 theta_star) for spin zero (check F7 of check_pair_forces.wls),
                     (4/3) sin^2 theta_star - 2 cos^2 theta_star for spin one (check W6 of check_pair_spin1.wls)
     r_B [rB]        the Bohr radius of the pair, 2/(alpha_Z m_star)
     E_Ry            the Rydberg energy of the pair, alpha_Z^2 m_star/4 = 1/(m_star r_B^2)
     rho             r/r_B;   u(rho) = rho x (wave function of the relative motion without orbital angular momentum);
                     w(rho): the same for the part with orbital angular momentum two (spin one only)
     eps             E_b/E_Ry, the binding energy in units of the Rydberg energy
     sigma [sig]     m_Y r_B
     V_c [vc]        strength of the contact potential; r_c: its scattering length; rho_c = r_c/r_B
     Ten             the tensor operator 3 (sigma1.n)(sigma2.n) - sigma1.sigma2; V_T(r): the function that multiplies it

   THE EQUATIONS.  -(1/m_star) Laplace psi + V psi = -E_b psi.
     One state (spin zero; or spin one with the central force only):
       V(r) = -(alpha_Z/r)(1 - gamma exp(-m_Y r))     (+ contact terms, replaced by a hard core of radius r_c),
       u''(rho) = [ -(2/rho)(1 - gamma exp(-sigma rho)) + eps ] u(rho),   u(rho_c) = 0,  u -> 0 at infinity.
     Spin one with the tensor force  V_T(r) Ten,
       V_T(r) = -(2/3) sin^2 theta_star (alpha_Z/r)(1 + 3/(m_Y r) + 3/(m_Y r)^2) exp(-m_Y r):
       u'' = [ v_C + eps ] u + sqrt8 v_T w ,     w'' = [ 6/rho^2 + v_C - 2 v_T + eps ] w + sqrt8 v_T u ,
       v_C = -(2/rho)(1 - gamma exp(-sigma rho)),  v_T = -(4/3) sin^2 theta_star (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho).

     States with orbital angular momentum (checks W11, W12 of check_pair_spin1.wls).  The force of the heavy bosons
       exchanges the two particles, so that it has the opposite sign in a state with odd orbital angular momentum; the
       contact terms do not act there.  With L for the orbital angular momentum:
       u'' = [ L(L+1)/rho^2 + v_C + t v_T + eps ] u ,   v_C = -(2/rho)(1 -/+ gamma exp(-sigma rho))  (upper sign: L even),
       where t is the value of the tensor operator in the state, with the opposite sign for odd L: for spin zero t = 0;
       for spin one  -Ten = +4 in the state 3P0,  -Ten = -2 in 3P1,  +Ten = +2 in 3D2;  and two coupled equations with
       the matrix  -{{-2/5, 6 sqrt6/5}, {6 sqrt6/5, -8/5}}  for 3P2-3F2  and  +{{-4/7, 6 sqrt12/7}, {6 sqrt12/7, -10/7}}
       for 3D3-3G3.  Names of the states as in spectroscopy: 2 x (spin) + 1, a letter for the orbital angular momentum
       (S, P, D, F, G for 0 to 4), the total angular momentum.

   CHECKS (exact or with 30 digits)
     U1  the change to the units of the pair gives the equation for one state
     U2  hydrogen (gamma = 0): u = rho exp(-rho) with eps = 1 and mean radius 3/2;
         u = rho (1 - rho/2) exp(-rho/2) with eps = 1/4
     U3  first order in gamma: the shift of eps is -8 gamma/(2 + sigma)^2
     U4  hydrogen with a hard core: the decaying solution is rho exp(-kappa rho) U(1 - 1/kappa, 2, 2 kappa rho)
         (U: the confluent hypergeometric function of the second kind), eps = kappa^2; its zero at rho_c gives
         eps = 1 - 4 rho_c to first order; the exact value for rho_c = 0.001 is compared with the Rust program
     U5  the contact terms: with the momentum integral cut off at k_max the repeated scatterings sum to
         T = V_c/(1 + V_c I),  I = Int d^3q/(2 pi)^3 m/q^2 = m k_max/(2 pi^2), and the scattering length is
         m T/(4 pi); with the kinetic energy 2 (sqrt(q^2+m^2) - m) the integral is
         (1/(4 pi^2)) [ m k_max + (1/2)(k_max sqrt(k_max^2+m^2) + m^2 arcsinh(k_max/m)) ]
     U6  low density: for a small pair field D and xi > 0,  1 - xi/sqrt(xi^2+D^2) = D^2/(2 xi^2) + ...,
         D/sqrt(xi^2+D^2) = D/xi + ..., and the energy of a pair state  2 xi (1 - xi/E)/2 ... = D^2/(2 xi) + ...
     U7  the Fourier transform of V(r) is -4 pi alpha_Z [1/p^2 - gamma/(p^2+m_Y^2)], which is the force
         -(g_I^2/4)/p^2 + (g_I^2/2)(1+sin^2 theta_star)/(p^2+m_Y^2) of check F7
     U8  spin one, from the checks W6, W7 and W8 of check_pair_spin1.wls: the central term of the heavy bosons
         g_I^2 (sin^2/3 - cos^2/2) exp(-m_Y r)/(4 pi r) is gamma_1 (alpha_Z/r) exp(-m_Y r) with
         gamma_1 = (4/3) sin^2 - 2 cos^2; the tensor term is V_T(r) Ten with the V_T above; in the units of the pair
         it is the v_T above; at short distance V_T r^3 -> -[1/(2 f^2)]/(4 pi); the contact term
         g_I^2 sin^2/(6 m_Y^2) is 1/(6 f^2); and gamma_0 - gamma_1 = 2 + (2/3) sin^2 + 2 cos^2 > 0
     U9  spin one, the two radial equations: for a wave function  (u(r)/r) e + (w(r)/r) d  with a constant vector e
         and d = Ten.e/sqrt8:  Laplace[(u/r) e] = (u''/r) e,  Laplace[(w/r) d] = ((w'' - 6 w/r^2)/r) d,
         Ten.e = sqrt8 d,  Ten.d = sqrt8 e - 2 d;  these give the two coupled equations above
     U10 a force that attracts like the inverse cube of the distance, with a centrifugal term and nothing else, at
         zero energy:  u'' = [ L(L+1)/r^2 - b/r^3 ] u  is solved by  u = sqrt(r) J_(2L+1)(2 sqrt(b/r))  (J: the Bessel
         function of the first kind), which falls like r^(-L) far outside, as a state of zero binding energy does;
         it vanishes at a hard core of the radius r_c when 2 sqrt(b/r_c) is a zero of J_(2L+1), for the first time at
         r_c = 4 b/j^2 with the first zero j.  The first zeros of J_3 and J_5 are compared with those of the Rust program.
   RUN (after the Rust program, whose tables it reads):
        code/scripts/wolfram_run.sh code/wolfram/pair_bound.wls   (from the top folder of the repository)
   OUTPUT: reports/pair/bound_checks_wolfram.tsv (id, what, verdict), reports/pair/bound_wolfram.tsv (quantity, value),
           figures/fig_pair_potential, fig_pair_density, fig_pair_binding, fig_pair_spin, fig_pair_orbital (each .pdf and .png)
   =========================================================================== *)

results = {};
record[id_, what_, verdict_] := (AppendTo[results, {id, what, verdict}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]);
ok[b_] := If[TrueQ[b], "verified", "FAILS"];

(* ---- U1: the units of the pair ---- *)
Module[{m, al, mY, gam, eb, rB, eRy, lhs, u, rho, r, eq1, eq2},
  rB = 2/(al m); eRy = al^2 m/4;
  (* the radial equation in r for U(r) = r psi:  -(1/m) U'' - (al/r)(1 - gam Exp[-mY r]) U = -eb U ; put U(r) = u(r/rB) *)
  eq1 = -(1/m) D[u[r/rB], {r, 2}] - (al/r) (1 - gam Exp[-mY r]) u[r/rB] + eb u[r/rB] /. r -> rB rho;
  eq2 = -u''[rho] - (2/rho) (1 - gam Exp[-(mY rB) rho]) u[rho] + (eb/eRy) u[rho];
  record["U1", "units of the pair: with r = r_B rho, r_B = 2/(alpha_Z m_star), E_Ry = alpha_Z^2 m_star/4 the radial equation becomes -u'' - (2/rho)(1 - gamma exp(-sigma rho)) u = -eps u with eps = E_b/E_Ry, sigma = m_Y r_B; and E_Ry = 1/(m_star r_B^2)",
   ok[Simplify[eq1/eRy - eq2] === 0 && Simplify[eRy - 1/(m rB^2)] === 0]]];

(* ---- U2: hydrogen ---- *)
Module[{rho, u1, u2},
  u1 = rho Exp[-rho]; u2 = rho (1 - rho/2) Exp[-rho/2];
  record["U2", "hydrogen: u = rho exp(-rho) solves the equation with eps = 1, its mean radius is 3/2; u = rho (1 - rho/2) exp(-rho/2) solves it with eps = 1/4",
   ok[Simplify[D[u1, {rho, 2}] - (-2/rho + 1) u1] === 0 && Simplify[D[u2, {rho, 2}] - (-2/rho + 1/4) u2] === 0 &&
      Integrate[rho u1^2, {rho, 0, Infinity}]/Integrate[u1^2, {rho, 0, Infinity}] === 3/2]]];

(* ---- U3: first order in gamma ---- *)
Module[{rho, u1, gam, sig, shift},
  u1 = rho Exp[-rho];
  shift = Integrate[(2 gam/rho) Exp[-sig rho] u1^2, {rho, 0, Infinity}, Assumptions -> sig > 0]/Integrate[u1^2, {rho, 0, Infinity}];
  record["U3", "first order in gamma: the heavy-boson term raises the energy of the hydrogen ground state by 8 gamma/(2 + sigma)^2, so eps = 1 - 8 gamma/(2 + sigma)^2",
   ok[Simplify[shift - 8 gam/(2 + sig)^2] === 0]]];

(* ---- U4: hydrogen with a hard core ---- *)
rustB = Association[Rule @@@ Select[Rest[Import["reports/pair/bound_rust.tsv", "TSV"]], Length[#] == 2 &]];
Module[{uu, res, kap, epsOf, e4, e3, rustK4},
  uu[rho_, kappa_] := rho Exp[-kappa rho] HypergeometricU[1 - 1/kappa, 2, 2 kappa rho];
  (* the function solves u'' = (-2/rho + kappa^2) u : residual at a point, with 40 digits *)
  res = With[{k = N[87/100, 60], x = N[137/100, 60]}, ((D[uu[rho, k], {rho, 2}] - (-2/rho + k^2) uu[rho, k]) /. rho -> x)/uu[x, k]];
  epsOf[rc_] := Module[{k}, (k /. FindRoot[HypergeometricU[1 - 1/k, 2, 2 k rc], {k, 1 - 2 rc}, WorkingPrecision -> 40, AccuracyGoal -> 30])^2];
  e4 = epsOf[1/10000]; e3 = epsOf[1/1000];
  (* the Rust check K4 used rho_c = 0.001 *)
  rustK4 = rustB["check K4: hydrogen with a hard core of radius 0.001, eigenvalue"];
  Print["      exact eps for rho_c = 0.0001: ", ToString[NumberForm[N[e4, 20], {16, 14}]], "   for rho_c = 0.001: ", ToString[NumberForm[N[e3, 20], {16, 14}]],
   "   Rust (rho_c = 0.001): ", ToString[NumberForm[rustK4, {14, 12}]], "   difference: ", ToString[N[Abs[e3 - rustK4], 3], InputForm]];
  record["U4", "hydrogen with a hard core: rho exp(-kappa rho) U(1-1/kappa, 2, 2 kappa rho) solves the equation with eps = kappa^2; its zero at rho_c gives eps = 1 - 4 rho_c to first order (rho_c = 0.0001: difference below 10^-6); the exact value for rho_c = 0.001 agrees with the Rust program to 10^-10",
   ok[Abs[res] < 10^-30 && Abs[e4 - (1 - 4/10000)] < 10^-6 && Abs[e3 - rustK4] < 10^-10]]];

(* ---- U5: the scattering length of the contact terms ---- *)
Module[{m, vc, kmax, q, loop, loopRel, tsum, n},
  loop = Integrate[4 Pi q^2/(2 Pi)^3 m/q^2, {q, 0, kmax}];
  loopRel = Integrate[4 Pi q^2/(2 Pi)^3/(2 (Sqrt[q^2 + m^2] - m)), {q, 0, kmax}, Assumptions -> m > 0 && kmax > 0];
  (* T = V - V I T: the geometric series of the repeated scatterings *)
  tsum = Sum[vc (-vc loop)^n, {n, 0, Infinity}];
  record["U5", "contact terms: Int d^3q/(2 pi)^3 m/q^2 up to k_max is m k_max/(2 pi^2); the repeated scatterings sum to V_c/(1 + V_c m k_max/(2 pi^2)); with the kinetic energy 2(sqrt(q^2+m^2) - m) the integral is [m k_max + (k_max sqrt(k_max^2+m^2) + m^2 arcsinh(k_max/m))/2]/(4 pi^2)",
   ok[Simplify[loop - m kmax/(2 Pi^2)] === 0 && Simplify[tsum - vc/(1 + vc loop)] === 0 &&
      FullSimplify[loopRel - (m kmax + (kmax Sqrt[kmax^2 + m^2] + m^2 ArcSinh[kmax/m])/2)/(4 Pi^2), m > 0 && kmax > 0] === 0]]];

(* ---- U6: low density ---- *)
Module[{xi, d, s1, s2, s3},
  s1 = Series[1 - xi/Sqrt[xi^2 + d^2], {d, 0, 3}] // Normal;
  s2 = Series[d/Sqrt[xi^2 + d^2], {d, 0, 2}] // Normal;
  s3 = Series[2 xi (1 - xi/Sqrt[xi^2 + d^2]), {d, 0, 3}] // Normal;
  record["U6", "low density (pair field D small, xi > 0): the occupation 1 - xi/E = D^2/(2 xi^2), the pair amplitude D/E = D/xi, the kinetic term 2 xi (1 - xi/E) = D^2/xi, each up to higher orders in D",
   ok[Simplify[s1 - d^2/(2 xi^2), xi > 0] === 0 && Simplify[s2 - d/xi, xi > 0] === 0 && Simplify[s3 - d^2/xi, xi > 0] === 0]]];

(* ---- U7: the potential in momentum space ---- *)
Module[{al, gam, mY, p, r, gI, s2, ft, yuk},
  (* Int d^3r exp(-i p.r) exp(-M r)/r = 4 pi/(p^2 + M^2) : radial integral  (4 pi/p) Int_0^inf sin(p r) exp(-M r) dr *)
  yuk[mm_] := (4 Pi/p) Integrate[Sin[p r] Exp[-mm r], {r, 0, Infinity}, Assumptions -> p > 0 && mm > 0];
  ft = -al (Limit[yuk[mm], mm -> 0, Direction -> "FromAbove", Assumptions -> p > 0] - gam yuk[mY]);
  record["U7", "the Fourier transform of -(alpha_Z/r)(1 - gamma exp(-m_Y r)) is -4 pi alpha_Z [1/p^2 - gamma/(p^2 + m_Y^2)]; with alpha_Z = g_I^2/(16 pi) and gamma = 2 (1 + sin^2 theta_star) it is the force -(g_I^2/4)/p^2 + (g_I^2/2)(1 + sin^2 theta_star)/(p^2 + m_Y^2) of check F7",
   ok[Simplify[ft - (-4 Pi al (1/p^2 - gam/(p^2 + mY^2))), p > 0 && mY > 0] === 0 &&
      Simplify[(-4 Pi al (1/p^2 - gam/(p^2 + mY^2)) /. {al -> gI^2/(16 Pi), gam -> 2 (1 + s2)}) - (-(gI^2/4)/p^2 + (gI^2/2) (1 + s2)/(p^2 + mY^2))] === 0]]];

(* ---- U8: the forces in the state of spin one, in the units of the pair ---- *)
Module[{gI, s, c2, al, mY, r, f, m, rB, eRy, rho, sig, vT, vTal, ok1, ok2, ok3, ok4, ok5, ok6},
  (* check W7: the tensor term is + gI^2 s^2 (n_a n_b - delta_ab/3)(1 + 3/(mY r) + 3/(mY r)^2) exp(-mY r)/(4 pi r); check W8: n_a n_b - delta_ab/3 = -Ten_ab/6 *)
  vT = -(gI^2 s^2/6) (1 + 3/(mY r) + 3/(mY r)^2) Exp[-mY r]/(4 Pi r);
  vTal = -(2/3) s^2 (al/r) (1 + 3/(mY r) + 3/(mY r)^2) Exp[-mY r];
  ok1 = Simplify[vT - (vTal /. al -> gI^2/(16 Pi))] === 0;
  rB = 2/(al m); eRy = al^2 m/4;
  ok2 = Simplify[(vTal /. r -> rB rho)/eRy - ((-(4/3) s^2 (1/rho) (1 + 3/(sig rho) + 3/(sig rho)^2) Exp[-sig rho]) /. sig -> mY rB)] === 0;
  ok3 = Simplify[gI^2 (s^2/3 - c2/2)/(4 Pi) - ((4/3) s^2 - 2 c2) gI^2/(16 Pi)] === 0;
  ok4 = Simplify[(Limit[vT r^3, r -> 0] /. mY -> gI s f) + (1/(2 f^2))/(4 Pi)] === 0;
  ok5 = Simplify[(gI^2 s^2/(6 mY^2) /. mY -> gI s f) - 1/(6 f^2)] === 0;
  ok6 = Simplify[2 (1 + s^2) - ((4/3) s^2 - 2 c2) - (2 + (2/3) s^2 + 2 c2)] === 0;
  record["U8", "spin one: the central term of the heavy bosons is gamma_1 (alpha_Z/r) exp(-m_Y r) with gamma_1 = (4/3) sin^2 - 2 cos^2; the tensor term is V_T Ten with V_T = -(2/3) sin^2 (alpha_Z/r)(1 + 3/(m_Y r) + 3/(m_Y r)^2) exp(-m_Y r), in the units of the pair -(4/3) sin^2 (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho); V_T r^3 -> -[1/(2 f^2)]/(4 pi) at short distance; contact term g_I^2 sin^2/(6 m_Y^2) = 1/(6 f^2); gamma_0 - gamma_1 = 2 + (2/3) sin^2 + 2 cos^2",
   ok[ok1 && ok2 && ok3 && ok4 && ok5 && ok6]]];

(* ---- U9: the two radial equations of the pair of spin one ---- *)
Module[{xv = {x1, x2, x3}, ev = {e1, e2, e3}, r, ten, dvec, u, w, lapS, lapD, zero, okA, okB, okC},
  r = Sqrt[x1^2 + x2^2 + x3^2];
  ten = Table[2 KroneckerDelta[a, b] - 6 xv[[a]] xv[[b]]/r^2, {a, 3}, {b, 3}];
  dvec = ten . ev/Sqrt[8];
  zero[x_] := Union[Flatten[{Simplify[x, Element[{x1, x2, x3, e1, e2, e3}, Reals]]}]] === {0};
  lapS = Table[Sum[D[(u[r]/r) ev[[a]], {xv[[i]], 2}], {i, 3}], {a, 3}];
  lapD = Table[Sum[D[(w[r]/r) dvec[[a]], {xv[[i]], 2}], {i, 3}], {a, 3}];
  okA = zero[lapS - (u''[r]/r) ev];
  okB = zero[lapD - ((w''[r] - 6 w[r]/r^2)/r) dvec];
  okC = zero[ten . ev - Sqrt[8] dvec] && zero[ten . dvec - (Sqrt[8] ev - 2 dvec)];
  record["U9", "spin one, the radial equations: Laplace[(u/r) e] = (u''/r) e; Laplace[(w/r) d] = ((w'' - 6 w/r^2)/r) d for d = Ten.e/sqrt8; Ten.e = sqrt8 d and Ten.d = sqrt8 e - 2 d; hence -u''/m + V_C u + sqrt8 V_T w = E u and -(w'' - 6 w/r^2)/m + (V_C - 2 V_T) w + sqrt8 V_T u = E w",
   ok[okA && okB && okC]]];

(* ---- U10: the force that attracts like the inverse cube of the distance ---- *)
Module[{u, okA, okB, okC, j3, j5, d3, d5},
  u[ell_, r_] := Sqrt[r] BesselJ[2 ell + 1, 2 Sqrt[b/r]];
  okA = AllTrue[{1, 2, 3}, FullSimplify[D[u[#, r], {r, 2}] - (# (# + 1)/r^2 - b/r^3) u[#, r], r > 0 && b > 0] === 0 &];
  (* far outside: u r^L tends to a constant, b^(L+1/2)/(2L+1)! *)
  okB = AllTrue[{1, 2, 3}, Simplify[Limit[u[#, r] r^#, r -> Infinity, Assumptions -> b > 0] - b^(# + 1/2)/(2 # + 1)!, b > 0] === 0 &];
  j3 = N[BesselJZero[3, 1], 30]; j5 = N[BesselJZero[5, 1], 30];
  d3 = Abs[j3 - rustB["check K8: first zero of the Bessel function of the order 3"]];
  d5 = Abs[j5 - rustB["check K8: first zero of the Bessel function of the order 5"]];
  okC = d3 < 10^-10 && d5 < 10^-10;
  Print["U10: first zeros of J_3 and J_5: ", ToString[NumberForm[j3, 16]], ", ", ToString[NumberForm[j5, 16]], "; differences from the Rust program: ", ToString[N[d3], InputForm], ", ", ToString[N[d5], InputForm]];
  record["U10", "a force -b/r^3 with the centrifugal term L(L+1)/r^2 at zero energy: u = sqrt(r) J_(2L+1)(2 sqrt(b/r)) solves u'' = (L(L+1)/r^2 - b/r^3) u for L = 1, 2, 3 and falls like r^(-L) far outside; it vanishes at a hard core of the radius 4 b/j^2, j the first zero of J_(2L+1); the first zeros of J_3 and J_5 agree with those of the Rust program to 10^-10",
   ok[okA && okB && okC]]];

If[! DirectoryQ["reports/pair"], CreateDirectory["reports/pair"]];
Export["reports/pair/bound_checks_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];

(* =========================== Part 2: the solver IDA =========================== *)
(* For a trial eps the equation is solved outward from the origin (or from the hard core) and inward from far
   outside, both with NDSolve, Method -> "IDA" (the backward differentiation solver of the SUNDIALS library).
   At the radius rhoM the two solutions fit together when  u_out u_in' - u_out' u_in = 0 ; the zeros of this
   function of eps are the eigenvalues.  They are located by a scan in eps and then by Brent's method. *)
gamma0 = rustB["gamma = 2 (1 + sin^2 theta_star): strength of the heavy-boson term"];
sigmaG = rustB["sigma times g_I = 32 pi (m_Y/g_I)/m_star: (mass of the heavy bosons) x (Bohr radius) x g_I"];
vpot[rho_, gam_, sig_] := -(2/rho) (1 - gam Exp[-sig rho]);
(* One call of the solver IDA from the radius ra to the radius rb.  For some trial values of eps the solver stops
   with an "error test failure" at one setting of its tolerances and runs through at another one; so a short list
   of settings is tried in turn, and the first solution that reaches rb is taken.  If none does, the program stops.
   (The accuracy of the eigenvalues does not rest on these settings: every eigenvalue is compared with the Rust program.) *)
idaSettings = {{16, 10}, {14, 9}, {15, 10}, {13, 9}, {12, 8}};          (* {AccuracyGoal, PrecisionGoal} *)
idaSolve[eqs_, vars_, r_, ra_, rb_] := Module[{sol = $Failed, s, k = 1},
   While[sol === $Failed && k <= Length[idaSettings],
    s = Quiet[NDSolve[eqs, vars, {r, ra, rb}, Method -> "IDA", AccuracyGoal -> idaSettings[[k, 1]], PrecisionGoal -> idaSettings[[k, 2]], MaxSteps -> 10^6]];
    If[MatchQ[s, {{__Rule}}] && Abs[(First[vars] /. s[[1]])["Domain"][[1, If[rb > ra, 2, 1]]] - rb] < 10.^-9, sol = s[[1]]];
    k++];
   If[sol === $Failed, Print["STOP: the solver IDA did not reach the radius ", rb, " from ", ra, " with any of its settings"]; Exit[1]];
   sol];
mismatch[eps_?NumericQ, gam_, sig_, core_, rhoM_] := Module[{r0, u0, v0, a2, a3, so, si, kap, r1, uo, vo, ui, vi, u, v, r},
   If[core > 0, r0 = core; u0 = 0.; v0 = 1.,
    r0 = 10.^-6; a2 = gam - 1.; a3 = (2. (gam - 1.) a2 + eps - 2. gam sig)/6.;
    u0 = r0 + a2 r0^2 + a3 r0^3; v0 = 1. + 2. a2 r0 + 3. a3 r0^2];
   so = idaSolve[{u'[r] == v[r], v'[r] == (vpot[r, gam, sig] + eps) u[r], u[r0] == u0, v[r0] == v0}, {u, v}, r, r0, rhoM];
   (* inward: start where the solution has fallen by exp(-22) from its value at rhoM, with the logarithmic
      derivative of the decaying solution of the Coulomb problem, -kappa + 1/(kappa rho) *)
   kap = Sqrt[eps]; r1 = rhoM + 22./kap;
   si = idaSolve[{u'[r] == v[r], v'[r] == (vpot[r, gam, sig] + eps) u[r], u[r1] == 1., v[r1] == -(kap - 1./(kap r1))}, {u, v}, r, r1, rhoM];
   {uo, vo} = {u[rhoM], v[rhoM]} /. so; {ui, vi} = {u[rhoM], v[rhoM]} /. si;
   (uo vi - vo ui)/Sqrt[(uo^2 + vo^2) (ui^2 + vi^2)]];
(* the eigenvalue number level (0: ground state): scan downward from eps = 1.3 for the changes of sign *)
eigen[gam_, sig_, core_, level_] := Module[{rhoM = If[level == 0, 1.2, 5.], grid, vals, pos, e},
   grid = Table[1.3 0.94^j, {j, 0, 40}];
   vals = mismatch[#, gam, sig, core, rhoM] & /@ grid;
   pos = Flatten[Position[Sign[Most[vals]] Sign[Rest[vals]], -1]];
   e /. FindRoot[mismatch[e, gam, sig, core, rhoM], {e, grid[[pos[[level + 1]]]], grid[[pos[[level + 1]] + 1]]}, Method -> "Brent", AccuracyGoal -> 9, PrecisionGoal -> 9]];

rows = {}; worst = 0.; worstOne = 0.;
compare[name_, value_, reference_, tol_] := Module[{diff = Abs[value - reference]},
   worst = Max[worst, diff/tol]; If[tol < 10.^-7, worstOne = Max[worstOne, diff]]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": difference from the Rust program", diff}];
   Print[StringPadRight[name, 82], StringPadRight[ToString[NumberForm[value, {12, 10}]], 16], " difference from the Rust program: ", ToString[diff, InputForm]]];
Print[];
Print["PART 2. The binding energy with the solver IDA (in units of the Rydberg energy)"];
hyd0 = eigen[0., 1., 0., 0]; hyd1 = eigen[0., 1., 0., 1];
Print["hydrogen: ", ToString[NumberForm[hyd0, {12, 10}]], " (exact 1), ", ToString[NumberForm[hyd1, {12, 10}]], " (exact 1/4)"];
AppendTo[rows, {"hydrogen, ground state, error", Abs[hyd0 - 1]}]; AppendTo[rows, {"hydrogen, next state, error", Abs[hyd1 - 1/4]}];
worst = Max[worst, Abs[hyd0 - 1]/(2.*10^-8), Abs[hyd1 - 1/4]/(2.*10^-8)];
Do[Module[{g = gg, sig, tag, core},
   sig = sigmaG/g; tag = "g_I = " <> ToString[g] <> ": ";
   core = rustB[tag <> "hard core of the contact terms: radius in units of r_B"];
   compare[tag <> "ground state: E_b/E_Ry", eigen[gamma0, sig, 0., 0], rustB[tag <> "ground state: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "next state of the same kind: E_b/E_Ry", eigen[gamma0, sig, 0., 1], rustB[tag <> "next state of the same kind: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "ground state with the hard core: E_b/E_Ry", eigen[gamma0, sig, core, 0], rustB[tag <> "ground state with the hard core: E_b/E_Ry"], 2.*10^-8]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}];
(* ---- the pair of spin one ---- *)
gamma1 = rustB["spin one: gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star: strength of the central heavy-boson term"];
tenS = rustB["spin one: strength (4/3) sin^2 theta_star of the tensor force"];
Print[];
Print["Spin one, central force only"];
Do[Module[{g = gg, sig, tag, core},
   sig = sigmaG/g; tag = "g_I = " <> ToString[g] <> ": spin one, central force only: ";
   core = rustB[tag <> "hard core of the contact terms: radius in units of r_B"];
   compare[tag <> "ground state: E_b/E_Ry", eigen[gamma1, sig, 0., 0], rustB[tag <> "ground state: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "next state of the same kind: E_b/E_Ry", eigen[gamma1, sig, 0., 1], rustB[tag <> "next state of the same kind: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "ground state with the hard core: E_b/E_Ry", eigen[gamma1, sig, core, 0], rustB[tag <> "ground state with the hard core: E_b/E_Ry"], 2.*10^-8]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}];
(* Two coupled states.  For a trial eps two independent solutions (u, u', w, w') are followed outward from the hard
   core (where u = w = 0; the slopes are (1, 0) and (0, 1)), and two inward from far outside, where the tensor force
   has died out and the two states are independent (decaying solutions; an error of the starting slope there dies
   out on the way in).  At the radius rhoM the four solutions fit together when their determinant vanishes.
   Near the hard core one of the two outward solutions grows much faster than the other, so that after a long way
   both would point in almost the same direction and the determinant would lose its accuracy.  The way is therefore
   divided into pieces, and after each piece the two solutions are replaced by two orthogonal combinations of
   them (which span the same solutions).  (Without this step the eigenvalues for the smallest hard cores differed
   from those of the Rust program by up to 3 x 10^-4, and the kernel reported a badly conditioned matrix.) *)
vten[rho_, sig_] := -tenS (1/rho) (1 + 3/(sig rho) + 3/(sig rho)^2) Exp[-sig rho];
root8 = Sqrt[8.];
(* the determinant of a 4x4 matrix as the sum over the 24 permutations (at an eigenvalue the matrix is singular, which
   is what is looked for; the built-in function, which eliminates, then reports a badly conditioned matrix) *)
det4[mat_] := Total[(Signature[#] Product[mat[[i, #[[i]]]], {i, 4}]) & /@ Permutations[Range[4]]];
mismatch2[eps_?NumericQ, sig_, core_, rhoM_] := Module[{eqs, piece, follow, kap, r1, outs, ins, u, p, w, q, r},
   eqs = {u'[r] == p[r], p'[r] == (vpot[r, gamma1, sig] + eps) u[r] + root8 vten[r, sig] w[r],
          w'[r] == q[r], q'[r] == (6/r^2 + vpot[r, gamma1, sig] - 2 vten[r, sig] + eps) w[r] + root8 vten[r, sig] u[r]};
   (* one solution over one piece: from the values c = (u, u', w, w') at ra to the values at rb *)
   piece[c_, ra_, rb_] := {u[rb], p[rb], w[rb], q[rb]} /. idaSolve[Join[eqs, {u[ra] == c[[1]], p[ra] == c[[2]], w[ra] == c[[3]], q[ra] == c[[4]]}], {u, p, w, q}, r, ra, rb];
   (* two solutions over n pieces whose end points form a geometric sequence, made orthogonal after each piece *)
   follow[cols_, ra_, rb_, n_] := Fold[Function[{cc, j}, Orthogonalize[piece[#, ra (rb/ra)^((j - 1)/n), ra (rb/ra)^(j/n)] & /@ cc]], cols, Range[n]];
   outs = follow[{{0., 1., 0., 0.}, {0., 0., 0., 1.}}, core, rhoM, 14];
   kap = Sqrt[eps]; r1 = rhoM + 22./kap;
   ins = follow[{{1., -(kap - 1./(kap r1)), 0., 0.}, {0., 0., 1., -kap}}, r1, rhoM, 4];
   det4[Transpose[Join[outs, ins]]]];
eigen2[sig_, core_] := Module[{rhoM = 1.2, grid, vals, pos, e},
   grid = Table[1.9 0.95^j, {j, 0, 24}];          (* from 1.9 down to 0.55: the ground state lies in this range for the cores used here *)
   vals = mismatch2[#, sig, core, rhoM] & /@ grid;
   pos = Flatten[Position[Sign[Most[vals]] Sign[Rest[vals]], -1]];
   e /. FindRoot[mismatch2[e, sig, core, rhoM], {e, grid[[pos[[1]]]], grid[[pos[[1]] + 1]]}, Method -> "Brent", AccuracyGoal -> 9, PrecisionGoal -> 9]];
Print[];
Print["Spin zero and spin one with the same hard core (radius in units of 1/k_max)"];
worst2 = 0.;
Do[Module[{g = gg, rc = rr, sig, tag, core, e0, e1, e2},
   sig = sigmaG/g; tag = "g_I = " <> ToString[g] <> ", hard core " <> ToString[rc] <> "/k_max: ";
   core = rustB[tag <> "radius of the core in units of r_B"];
   compare[tag <> "spin zero: E_b/E_Ry", eigen[gamma0, sig, core, 0], rustB[tag <> "spin zero: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "spin one, central force only: E_b/E_Ry", eigen[gamma1, sig, core, 0], rustB[tag <> "spin one, central force only: E_b/E_Ry"], 2.*10^-8];
   e2 = eigen2[sig, core];
   worst2 = Max[worst2, Abs[e2 - rustB[tag <> "spin one with the tensor force: E_b/E_Ry"]]];
   compare[tag <> "spin one with the tensor force: E_b/E_Ry", e2, rustB[tag <> "spin one with the tensor force: E_b/E_Ry"], 10.^-6]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}, {rr, {1, 1.5, 2, 3}}];
Print["largest difference of a binding energy of the coupled problem from the Rust program: ", ToString[worst2, InputForm]];
Print["largest difference of a binding energy of one state (all cases above that are not coupled) from the Rust program: ", ToString[worstOne, InputForm]];
AppendTo[rows, {"spin one with the tensor force: largest difference of a binding energy from the Rust program", worst2}];
AppendTo[rows, {"one state: largest difference of a binding energy from the Rust program", worstOne}];
(* ---- states with orbital angular momentum ---- *)
(* One state: centrifugal term cen = L(L+1), central strength gam and value tv of the tensor operator, both with
   their sign (see the head of the file).  The radius at which the outward and the inward solution are fitted moves
   with the trial value eps (not farther than 3/sqrt(eps) from the hard core), so that it stays in the small region
   in which a strongly bound state lives.  The eigenvalue is the first change of sign of the mismatch on a list of
   trial values that starts far above every binding energy found, so that the state found is the lowest one. *)
vcen[rho_, gam_, sig_, zeu_] := -(2/rho) (zeu - gam Exp[-sig rho]);
mismatchL[eps_?NumericQ, cen_, gam_, tv_, sig_, core_, rm_] := Module[{kap = Sqrt[eps], rhoM, r1, eqs, so, si, uo, vo, ui, vi, u, v, r},
   rhoM = core + Min[rm, 3./kap]; r1 = rhoM + 22./kap;
   eqs = {u'[r] == v[r], v'[r] == (cen/r^2 + vcen[r, gam, sig, 1] + tv vten[r, sig] + eps) u[r]};
   so = idaSolve[Join[eqs, {u[core] == 0., v[core] == 1.}], {u, v}, r, core, rhoM];
   si = idaSolve[Join[eqs, {u[r1] == 1., v[r1] == -(kap - 1./(kap r1))}], {u, v}, r, r1, rhoM];
   {uo, vo} = {u[rhoM], v[rhoM]} /. so; {ui, vi} = {u[rhoM], v[rhoM]} /. si;
   (uo vi - vo ui)/Sqrt[(uo^2 + vo^2) (ui^2 + vi^2)]];
(* two coupled states: centrifugal terms cen = {c0, c1}, matrix tm = {t0, t1, t2} of the tensor operator with its sign *)
mismatch2g[eps_?NumericQ, cen_, gam_, tm_, sig_, core_, rm_] := Module[{eqs, piece, follow, kap = Sqrt[eps], rhoM, r1, outs, ins, u, p, w, q, r},
   rhoM = core + Min[rm, 3./kap]; r1 = rhoM + 22./kap;
   eqs = {u'[r] == p[r], p'[r] == (cen[[1]]/r^2 + vcen[r, gam, sig, 1] + tm[[1]] vten[r, sig] + eps) u[r] + tm[[2]] vten[r, sig] w[r],
          w'[r] == q[r], q'[r] == (cen[[2]]/r^2 + vcen[r, gam, sig, 1] + tm[[3]] vten[r, sig] + eps) w[r] + tm[[2]] vten[r, sig] u[r]};
   piece[c_, ra_, rb_] := {u[rb], p[rb], w[rb], q[rb]} /. idaSolve[Join[eqs, {u[ra] == c[[1]], p[ra] == c[[2]], w[ra] == c[[3]], q[ra] == c[[4]]}], {u, p, w, q}, r, ra, rb];
   follow[cols_, ra_, rb_, n_] := Fold[Function[{cc, j}, Orthogonalize[piece[#, ra (rb/ra)^((j - 1)/n), ra (rb/ra)^(j/n)] & /@ cc]], cols, Range[n]];
   outs = follow[{{0., 1., 0., 0.}, {0., 0., 0., 1.}}, core, rhoM, 14];
   ins = follow[{{1., -(kap - 1./(kap r1)), 0., 0.}, {0., 0., 1., -kap}}, r1, rhoM, 4];
   det4[Transpose[Join[outs, ins]]]];
firstRoot[fun_, grid_] := Module[{vals = fun /@ grid, pos, e},
   pos = Flatten[Position[Sign[Most[vals]] Sign[Rest[vals]], -1]];
   If[pos === {}, Print["STOP: no eigenvalue in the range scanned"]; Exit[1]];
   e /. FindRoot[fun[e], {e, grid[[pos[[1]]]], grid[[pos[[1]] + 1]]}, Method -> "Brent", AccuracyGoal -> 9, PrecisionGoal -> 10]];
(* the same by plain bisection, for a function that jumps from one sign to the other within a very small interval *)
firstRootBisect[fun_, grid_] := Module[{vals = fun /@ grid, pos, a, b, sa, mid},
   pos = Flatten[Position[Sign[Most[vals]] Sign[Rest[vals]], -1]];
   If[pos === {}, Print["STOP: no change of sign in the range scanned"]; Exit[1]];
   a = grid[[pos[[1]]]]; b = grid[[pos[[1]] + 1]]; sa = Sign[vals[[pos[[1]]]]];
   Do[mid = (a + b)/2; If[Sign[fun[mid]] == sa, a = mid, b = mid], {44}];
   (a + b)/2];
gridP = Table[0.62 0.95^j, {j, 0, 22}];            (* from 0.62 down to 0.2 *)
gridD = Table[0.2 0.95^j, {j, 0, 18}];             (* from 0.2 down to 0.08 *)
gridHigh = Table[10.^6 0.6^j, {j, 0, 27}];         (* from 10^6 down to 1 *)
root6 = Sqrt[6.]; root12 = Sqrt[12.];
(* the lowest state of each kind: {name, function of (sig, core)} *)
kinds = {
   {"1P1", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 2, -gamma0, 0, sig, core, 4.]], Join[{100., 10., 1.5}, gridP]]]},
   {"3P0", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 2, -gamma1, 4, sig, core, 4.]], Join[gridHigh, gridP]]]},
   {"3P1", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 2, -gamma1, -2, sig, core, 4.]], Join[{100., 10., 1.5}, gridP]]]},
   {"3P2-3F2", Function[{sig, core}, firstRoot[Function[e, mismatch2g[e, {2, 12}, -gamma1, {0.4, -1.2 root6, 1.6}, sig, core, 4.]], Join[{30., 3.}, gridP]]]},
   {"1D2", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 6, gamma0, 0, sig, core, 9.]], Join[{100., 10., 1.5, 0.5}, gridD]]]},
   {"3D2", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 6, gamma1, 2, sig, core, 9.]], Join[{100., 10., 1.5, 0.5}, gridD]]]},
   {"3D3-3G3", Function[{sig, core}, firstRoot[Function[e, mismatch2g[e, {6, 20}, gamma1, {-4/7., 6 root12/7, -10/7.}, sig, core, 9.]], Join[{30., 3., 0.5}, gridD]]]}};
Print[];
Print["States with orbital angular momentum, lowest state of each kind, with the same hard cores (the kinds with orbital angular momentum two: for g_I = 1 and 2)"];
worstL1 = 0.; worstL2 = 0.; worstL3 = 0.;
(* which: 1 one radial function, 2 two coupled ones, 3 the state 3P0 below its critical radius *)
compareRel[name_, value_, which_] := Module[{ref = rustB[name], diff},
   diff = Abs[value - ref]/Max[1., Abs[ref]];
   Switch[which, 1, worstL1 = Max[worstL1, diff], 2, worstL2 = Max[worstL2, diff], 3, worstL3 = Max[worstL3, diff]];
   AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": difference from the Rust program, relative to the larger of the value and 1", diff}];
   Print[StringPadRight[name, 62], StringPadRight[ToString[NumberForm[value, {16, 9}]], 22], " relative difference from the Rust program: ", ToString[diff, InputForm]]];
Do[Module[{g = gg, rc = rr, sig, tag, core},
   sig = sigmaG/g; tag = "g_I = " <> ToString[g] <> ", hard core " <> ToString[rc] <> "/k_max: ";
   core = rustB[tag <> "radius of the core in units of r_B"];
   Do[If[k <= 4 || g == 1 || g == 2,
     compareRel[tag <> "state " <> kinds[[k, 1]] <> ": E_b/E_Ry", kinds[[k, 2]][sig, core], If[k == 4 || k == 7, 2, 1]]], {k, 7}]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}, {rr, {1, 1.5, 2, 3}}];
(* the state 3P0 for hard cores below its critical radius: there its binding energy changes very fast with the
   radius of the core (by a factor of ten between 1.4/k_max and 1.3/k_max), and the three programs agree less closely *)
Do[Module[{g = gg, rc = rr, sig, rb},
   sig = sigmaG/g; rb = rustB["Bohr radius times g_I^2: 32 pi/m_star"]/g^2;
   compareRel["g_I = " <> ToString[g] <> ", hard core " <> ToString[rc] <> "/k_max: state 3P0: E_b/E_Ry", kinds[[2, 2]][sig, rc/rb], 3]],
  {gg, {1, 2}}, {rr, {1.4, 1.3, 1.2, 1.1}}];
Print["largest relative difference from the Rust program: one state ", ToString[worstL1, InputForm], ", two coupled states ", ToString[worstL2, InputForm], ", the state 3P0 below its critical radius ", ToString[worstL3, InputForm]];
AppendTo[rows, {"state 3P0 below its critical radius: largest relative difference of a binding energy from the Rust program", worstL3}];
AppendTo[rows, {"states with orbital angular momentum, one radial function: largest relative difference of a binding energy from the Rust program", worstL1}];
AppendTo[rows, {"states with orbital angular momentum, two coupled radial functions: largest relative difference of a binding energy from the Rust program", worstL2}];
(* The radius of the hard core below which the forces of short range alone (zeugon switched off) bind a state with
   one radial function.  At zero energy, beyond the range of the forces, u = A rho^(L+1) + B rho^(-L); the state of
   zero binding energy has A = 0, that is rho u' + L u = 0.  The solution is followed from the hard core to the radius
   60/sigma; the radius of the core is lowered from 3/k_max until this quantity changes its sign for the first time.
   (Divided by its size, the quantity is +1 or -1 except in a very small interval around the radius sought, because
   the growing part exceeds the decaying one by the factor (radius reached/radius of the core)^(2L+1); hence bisection.) *)
growing[core_?NumericQ, ell_, gam_, tv_, sig_] := Module[{far = 60./sig, so, u, v, r},
   so = idaSolve[{u'[r] == v[r], v'[r] == (ell (ell + 1)/r^2 + vcen[r, gam, sig, 0] + tv vten[r, sig]) u[r], u[core] == 0., v[core] == 1.}, {u, v}, r, core, far];
   ((far v[far] + ell u[far])/Sqrt[u[far]^2 + (far v[far])^2]) /. so];
Print[];
Print["The radius of the hard core below which the forces of short range alone bind a state (units of 1/k_max)"];
worstCrit = 0.;
Do[Module[{g = gg, sig, rb, grid, val, name, ref},
   sig = sigmaG/g; rb = rustB["Bohr radius times g_I^2: 32 pi/m_star"]/g^2;
   grid = Table[3. 0.97^j, {j, 0, 80}]/rb;          (* from 3/k_max down to 0.26/k_max *)
   Do[
    val = rb firstRootBisect[Function[c, growing[c, st[[2]], st[[3]], st[[4]], sig]], grid];
    name = "g_I = " <> ToString[g] <> ": state " <> st[[1]] <> ": radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)";
    ref = rustB[name]; worstCrit = Max[worstCrit, Abs[val/ref - 1.]];
    AppendTo[rows, {name, val}];
    Print["g_I = ", g, "   ", st[[1]], "   ", ToString[NumberForm[val, {10, 7}]], "   Rust program ", ToString[NumberForm[ref, {10, 7}]]],
    {st, {{"3P0", 1, -gamma1, 4}, {"3D2", 2, gamma1, 2}}}]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}];
Print["largest relative difference of such a radius from the Rust program: ", ToString[worstCrit, InputForm]];
AppendTo[rows, {"critical radii of the hard core (states 3P0 and 3D2): largest relative difference from the Rust program", worstCrit}];
allok = worst <= 1. && worstL1 <= 2.*10^-8 && worstL2 <= 10.^-6 && worstL3 <= 2.*10^-7 && worstCrit <= 10.^-6 && AllTrue[results, #[[3]] === "verified" &];
Print["ALL EXACT CHECKS VERIFIED AND AGREES WITH THE RUST PROGRAM (one state: to 2 x 10^-8; two coupled states: to 10^-6; the state 3P0 below its critical radius: to 2 x 10^-7; critical radii: to 10^-6): ", allok];
Export["reports/pair/bound_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"all exact checks verified and agreement with the Rust values (1 = yes)", If[allok, 1, 0]}}], "TSV"];

(* =========================== Part 3: the figures =========================== *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451]; gray = GrayLevel[0.45];
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
common = Sequence[Frame -> True, LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}];
gI = Subscript[it["g"], "I"]; rBs = Subscript[it["r"], "B"]; eRys = Subscript[it["E"], "Ry"]; eBs = Subscript[it["E"], "b"];
wave = numeric[Import["reports/pair/bound_wave_rust.tsv", "TSV"]];       (* rho, V_g1, u2_g1, V_g2, u2_g2, V_g3, u2_g3 *)
styles = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed]};
(* figure 1: the potential *)
fig1 = Show[
   ListLogLinearPlot[{wave[[All, {1, 2}]], wave[[All, {1, 4}]], wave[[All, {1, 6}]], Table[{x, -2/x}, {x, wave[[All, 1]]}]},
    Joined -> True, PlotStyle -> Join[styles, {Directive[gray, AbsoluteThickness[1.2], Dotted]}], PlotRange -> {{0.01, 20}, {-9, 9}},
    FrameLabel -> {lab[Row[{"distance  ", it["r"], " / ", rBs}]], lab[Row[{"potential energy  ", Subscript[it["V"], "(+)(\[Minus])"], " / ", eRys}]]},
    PlotLegends -> Placed[LineLegend[{lab[Row[{gI, " = 1"}]], lab[Row[{gI, " = 2"}]], lab[Row[{gI, " = 3"}]], lab["zeugon alone"]}], {0.78, 0.74}], common],
   Graphics[{GrayLevel[0.6], AbsoluteThickness[0.8], Line[{{Log[0.01], 0}, {Log[20], 0}}]}]];
Export["figures/fig_pair_potential.pdf", fig1]; Export["figures/fig_pair_potential.png", fig1, ImageResolution -> 200];
(* figure 2: the probability density of the distance *)
fig2 = ListLinePlot[{wave[[All, {1, 3}]], wave[[All, {1, 5}]], wave[[All, {1, 7}]], Table[{x, 4 x^2 Exp[-2 x]}, {x, 0, 8, 0.02}]},
   PlotStyle -> Join[styles, {Directive[gray, AbsoluteThickness[1.2], Dotted]}], PlotRange -> {{0, 8}, {0, 0.58}},
   FrameLabel -> {lab[Row[{"distance  ", it["r"], " / ", rBs}]], lab[Row[{"probability density of the distance  (per ", rBs, ")"}]]},
   PlotLegends -> Placed[LineLegend[{lab[Row[{gI, " = 1"}]], lab[Row[{gI, " = 2"}]], lab[Row[{gI, " = 3"}]], lab["zeugon alone"]}], {0.76, 0.7}], common];
Export["figures/fig_pair_density.pdf", fig2]; Export["figures/fig_pair_density.png", fig2, ImageResolution -> 200];
(* figure 3: the binding energy as a function of the gauge coupling *)
scan = SortBy[numeric[Import["reports/pair/bound_scan_rust.tsv", "TSV"]], #[[2]] &];       (* sigma, g_I, eps_ground, eps_next *)
tabR = numeric[Import["reports/pair/bound_table_rust.tsv", "TSV"]];                        (* g_I, ..., column 6: eps_ground, 7: eps_next, 11: eps_core *)
fig3 = Show[
   ListLinePlot[{scan[[All, {2, 3}]], scan[[All, {2, 4}]]}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed]},
    PlotRange -> {{0, 8.2}, {0, 1.05}},
    FrameLabel -> {lab[Row[{"gauge coupling of dark isospin  ", gI}]], lab[Row[{"binding energy  ", eBs, " / ", eRys}]]},
    PlotLegends -> Placed[LineLegend[{lab["ground state"], lab["next state"]}], {0.76, 0.78}], common],
   ListPlot[tabR[[All, {1, 11}]], PlotStyle -> Directive[Black, PointSize[0.014]], PlotMarkers -> {Graphics[{Black, Circle[{0, 0}, 1]}], 0.022}],
   Graphics[{GrayLevel[0.6], AbsoluteThickness[0.8], Dashed, Line[{{0, 1}, {8.2, 1}}], Line[{{0, 0.25}, {8.2, 0.25}}]}],
   Graphics[{Text[lab["circles: ground state with the contact terms"], {3.3, 0.42}, {-1, 0}]}]];
Export["figures/fig_pair_binding.pdf", fig3]; Export["figures/fig_pair_binding.png", fig3, ImageResolution -> 200];
(* figure 4: the binding energies of the two spin states as functions of the radius of the hard core *)
cs = numeric[Import["reports/pair/bound_core_scan_rust.tsv", "TSV"]];          (* g_I, core in units of 1/k_max, eps spin zero, eps spin one central, eps spin one tensor *)
(* the two panels stand side by side and are printed at about half their size, so their lettering is larger than in the other figures *)
big[s_] := Style[s, 19, Black, FontFamily -> "Helvetica"];
bigStyles = {Directive[blue, AbsoluteThickness[2.6]], Directive[verm, AbsoluteThickness[2.6], Dashing[{0.03, 0.02}]], Directive[green, AbsoluteThickness[2.6], Dashing[{0.045, 0.015, 0.008, 0.015}]]};
panel[g_, withLegend_] := Module[{d = Select[cs, Abs[#[[1]] - g] < 10^-9 &], rstar, entries},
   rstar = rustB["g_I = " <> ToString[g] <> ": spin one: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)"];
   (* the legend is drawn by hand inside the first panel, so that both panels keep the same size *)
   entries = {{"spin zero", 1.9}, {"spin one, central force", 1.75}, {"spin one, tensor force", 1.6}};
   Show[
    ListLinePlot[{d[[All, {2, 3}]], d[[All, {2, 4}]], d[[All, {2, 5}]]}, PlotStyle -> bigStyles, PlotRange -> {{0.8, 4.05}, {0.7, 2.05}},
     FrameLabel -> {big[Row[{"radius of the core  (units 1/", Subscript[it["k"], "max"], ")"}]], big[Row[{"binding energy  ", eBs, " / ", eRys}]]},
     PlotLabel -> big[Row[{gI, " = ", g}]],
     Frame -> True, FrameStyle -> Directive[Black, AbsoluteThickness[1.1]], LabelStyle -> Directive[Black, 18, FontFamily -> "Helvetica"], ImageSize -> 480,
     ImagePadding -> {{92, 14}, {76, 40}}, AspectRatio -> 0.8],
    Graphics[{GrayLevel[0.4], AbsoluteThickness[1.6], Dotted, Line[{{rstar, 0.7}, {rstar, 2.05}}]}],
    If[withLegend, Graphics[Table[{bigStyles[[j]], Line[{{1.3, entries[[j, 2]]}, {1.75, entries[[j, 2]]}}], Text[big[entries[[j, 1]]], {1.85, entries[[j, 2]]}, {-1, 0}]}, {j, 3}]], Graphics[{}]]]];
fig4 = GraphicsRow[{panel[1, True], panel[2, False]}, ImageSize -> 980, Spacings -> 10];
Export["figures/fig_pair_spin.pdf", fig4]; Export["figures/fig_pair_spin.png", fig4, ImageResolution -> 200];
(* figure 5: the lowest state of every kind as a function of the radius of the hard core, on a logarithmic scale *)
os = numeric[Import["reports/pair/bound_orbital_scan_rust.tsv", "TSV"]];       (* g_I, core, 1S0, 3S1-3D1, 1P1, 3P0, 3P1, 3P2-3F2, 1D2, 3D2, 3D3-3G3 *)
purple = RGBColor[0.8, 0.475, 0.655];
orbStyles = {Directive[blue, AbsoluteThickness[2.6]], Directive[verm, AbsoluteThickness[2.6], Dashing[{0.03, 0.02}]],
   Directive[green, AbsoluteThickness[2.6]], Directive[purple, AbsoluteThickness[2.6], Dashing[{0.045, 0.015, 0.008, 0.015}]],
   Directive[GrayLevel[0.35], AbsoluteThickness[1.8]], Directive[GrayLevel[0.35], AbsoluteThickness[1.8], Dotted]};
mOverRy[g_] := rustB["m_star"]/(rustB["Rydberg energy divided by g_I^4: m_star/(1024 pi^2)"] g^4);       (* the mass in units of the Rydberg energy *)
term[a_, b_, c_] := Row[{Superscript["", a], Subscript[b, c]}];
orbPanel[g_, withLegend_] := Module[{d = Select[os, Abs[#[[1]] - g] < 10^-9 &], limit, entries},
   limit = 0.1 mOverRy[g];
   (* the names of the states: number 2 x spin + 1, letter of the orbital angular momentum, total angular momentum *)
   entries = {{term[1, "S", 0], 1}, {Row[{term[3, "S", 1], "\[Dash]", term[3, "D", 1]}], 2}, {term[3, "P", 0], 3},
      {Row[{term[3, "P", 2], "\[Dash]", term[3, "F", 2]}], 4}, {Row[{term[1, "P", 1], " and ", term[3, "P", 1]}], 5},
      {Row[{term[1, "D", 2], ", ", term[3, "D", 2], ", ", term[3, "D", 3], "\[Dash]", term[3, "G", 3]}], 6}};
   Show[
    ListLogPlot[{d[[All, {2, 3}]], d[[All, {2, 4}]], d[[All, {2, 6}]], d[[All, {2, 8}]], d[[All, {2, 5}]], d[[All, {2, 9}]]},
     Joined -> True, PlotStyle -> orbStyles, PlotRange -> {{0.5, 4.05}, {0.05, 2. 10^6}},
     FrameLabel -> {big[Row[{"radius of the core  (units 1/", Subscript[it["k"], "max"], ")"}]], big[Row[{"binding energy  ", eBs, " / ", eRys}]]},
     PlotLabel -> big[Row[{gI, " = ", g}]],
     Frame -> True, FrameStyle -> Directive[Black, AbsoluteThickness[1.1]], LabelStyle -> Directive[Black, 18, FontFamily -> "Helvetica"], ImageSize -> 480,
     ImagePadding -> {{92, 14}, {76, 40}}, AspectRatio -> 0.95],
    Graphics[{GrayLevel[0.4], AbsoluteThickness[1.4], Dashing[{0.012, 0.012}], Line[{{0.5, Log[limit]}, {4.05, Log[limit]}}],
      Text[big[Row[{eBs, " = ", Subscript[it["m"], "\[FivePointedStar]"], " / 10"}]], {3.95, Log[limit]}, {1, 1.4}]}],
    (* the legend is drawn by hand inside the second panel, where the space above the dashed line is free *)
    If[withLegend, Graphics[Table[{orbStyles[[e[[2]]]], Line[{{1.9, Log[10.^(6.1 - 0.55 e[[2]])]}, {2.35, Log[10.^(6.1 - 0.55 e[[2]])]}}],
        Text[big[e[[1]]], {2.45, Log[10.^(6.1 - 0.55 e[[2]])]}, {-1, 0}]}, {e, entries}]], Graphics[{}]]]];
fig5 = GraphicsRow[{orbPanel[1, False], orbPanel[2, True]}, ImageSize -> 980, Spacings -> 10];
Export["figures/fig_pair_orbital.pdf", fig5]; Export["figures/fig_pair_orbital.png", fig5, ImageResolution -> 200];
Print["written figures/fig_pair_potential, fig_pair_density, fig_pair_binding, fig_pair_spin, fig_pair_orbital (.pdf and .png)"];
If[! allok, Exit[1]];
