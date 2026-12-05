(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_axial.wls -- PROJECT gq, items [3] and [6]: the second version of the
   potential of the dark spinor and its axial symmetry, checked in exact algebra.

   THE POTENTIAL (version 2).  With the dark spinor Psi (8 components: Dirac index slower, dark isospin faster),
   Psibar = Psi^dagger (gamma^0 (x) 1_2), the Pauli matrices tau_iota on dark isospin and the chirality matrix
   gammaCh = i gamma^0 gamma^1 gamma^2 gamma^3:
       S_iota = Psibar (1_4 (x) tau_iota) Psi          (scalar isovector)
       P_iota = Psibar (i gammaCh (x) tau_iota) Psi    (pseudoscalar isovector)
       V2 = m_ds Psibar Psi - (G_P/2) Sum_iota ( S_iota^2 + P_iota^2 ).
   Version 1 of the project had the P terms only.
   THE AXIAL TRANSFORMATION:  Psi -> R Psi, R = exp(i alpha gammaCh (x) 1_2); then Psibar -> Psibar R (because gammaCh
   anticommutes with gamma^0), and a bilinear Psibar X Psi becomes Psibar (R X R) Psi.
   MEAN FIELD.  Constant order parameters Sigma_iota (for S) and Upsilon_iota (for P) give the mass matrix
       Mop = m 1_8 + Sigma.tau (on isospin) + i gammaCh (x) Upsilon.tau .

   THE CHECKS
     A1  R gamma^mu R = gamma^mu (the kinetic term is invariant);  R (1 (x) tau) R = cos(2 alpha) (1 (x) tau) + sin(2 alpha) (i gammaCh (x) tau);
         R (i gammaCh (x) tau) R = cos(2 alpha) (i gammaCh (x) tau) - sin(2 alpha) (1 (x) tau):  (S, P) turn by the angle
         2 alpha, so S^2 + P^2 and with it the quartic term of V2 are invariant;  R 1_8 R = cos(2 alpha) 1_8 + sin(2 alpha) i gammaCh:
         the mass term m_ds Psibar Psi is NOT invariant.  The axial symmetry is exact for m_ds = 0 and broken by m_ds.
     A2  The mass spectrum.  det(kslash - Mop) = ( (k^2)^2 - 2 a k^2 + a^2 - b2 )^2  with  a = m^2 + Sigma^2 + Upsilon^2 and
         b2 = 4 |m Sigma - Sigma x Upsilon|^2:  two Dirac fermions with the squared masses a + sqrt(b2) and a - sqrt(b2).
     A3  For parallel order parameters, Sigma = upsilon cos(alpha) n, Upsilon = upsilon sin(alpha) n (n a unit vector):
         b2 = 4 m^2 upsilon^2 cos(alpha)^2, so the squared masses are m^2 + upsilon^2 +- 2 m upsilon |cos alpha|;
         for m = 0 both are upsilon^2 for every alpha (the flat direction of the axial symmetry).
         For perpendicular order parameters of equal length and m = 0 the squared masses are 2 upsilon^2... times
         (1 +- 1)/1: upsilon^2 +- upsilon^2, that is 2 upsilon^2 and 0.
     A4  Expansion in the mass: Sum over the two signs of ln(k^2 + upsilon^2 + m^2 +- 2 m upsilon c)
         = 2 ln(k^2 + upsilon^2) + 2 m^2/(k^2 + upsilon^2) - 4 m^2 upsilon^2 c^2/(k^2 + upsilon^2)^2 + O(m^4).
         With the fermion loop  -2 Int d^4k/(2 pi)^4 ln(k^2 + M^2)  per Dirac fermion this gives the potential of the angle,
         V(alpha) = constant + 8 I2 m^2 upsilon^2 cos(alpha)^2,   I2 = Int d^4k/(2 pi)^4 1/(k^2 + upsilon^2)^2.
     A5  I2 with the cutoff |k| <= kmax:  I2 = (1/(16 pi^2)) ( ln(1 + kmax^2/M^2) - kmax^2/(kmax^2 + M^2) ).
     A6  The trace identity behind the decay constant.  For one Dirac fermion of mass M,
         tr[gamma^mu gammaCh (kslash + M) gamma^nu gammaCh (kslash + M)] - tr[gamma^mu (kslash + M) gamma^nu (kslash + M)] = -8 M^2 eta^{mu nu}:
         the correlation function of two axial currents differs from that of two vector currents by a term
         proportional to M^2; in Euclidean form the difference at zero momentum is 8 M^2 I2 eta^{mu nu}.
         For the eight-component dark spinor the same difference with the generator gammaCh (x) 1_2 is twice as large
         (trace -16 M^2 eta^{mu nu}), and with gammaCh (x) tau_3/2 it is half as large (trace -4 M^2 eta^{mu nu}).
     A7  The normalization of the axial mode (corrected on 5 December 2026: the first version of this check took the
         angle between the order parameters for the angle of the spinor and so found half the true mass).
         Let beta be the angle of the axial transformation of the SPINOR, Psi -> exp(i beta gammaCh) Psi.  By A6 its
         kinetic term is (F^2/2)(d beta)^2 with F^2 = 16 M^2 I2.  By A1 the order parameters turn by TWICE that angle:
         the angle alpha between the scalar and the pseudoscalar order parameter is alpha = 2 beta, and the potential of
         A4, 8 I2 m^2 M^2 cos(alpha)^2 = (V0/2)(1 + cos theta), V0 = 8 I2 m^2 M^2, has the period 2 pi in theta = 2 alpha = 4 beta.
         So the canonically normalized field is F beta = (F/4) theta: the decay constant of theta is f_A = F/4 = M Sqrt[I2],
         V0 = 8 f_A^2 m^2, and the mass of the mode, the square root of (d^2V/d beta^2)/F^2 at the minimum, is 2 m:
         THE MASS OF THE AXIAL MODE IS TWICE THE MASS PARAMETER m_ds.
     A8  The same result without an expansion, and the other collective modes.  In the vacuum the mass matrix is
         Mop = m 1_8 + i upsilon gammaCh (x) tau_3, the propagator is (kslash + C)/(k^2 - M^2) with
         C = m 1_8 - i upsilon gammaCh (x) tau_3 and M^2 = m^2 + upsilon^2.  A fluctuation that couples to the spinor
         through the matrix Gam has the one-loop term  (i/2) Int d^4k/(2 pi)^4 tr[Gam (kslash + C) Gam (kslash + pslash + C)]
         / ((k^2 - M^2)((k + p)^2 - M^2)), and the trace is
              tr[...] = 4 [ (k^2 - M^2) + ((k + p)^2 - M^2) ] - 4 (p^2 - mu^2)
         with  mu^2 = 4 m^2        for Gam = 1_4 (x) tau_3            (the axial mode: the scalar order parameter along the condensate),
               mu^2 = 4 upsilon^2  for Gam = i gammaCh (x) tau_3      (the amplitude mode: the length of the condensate),
               mu^2 = 0            for Gam = i gammaCh (x) tau_1, tau_2 (the two Goldstone modes of dark isospin),
               mu^2 = 4 M^2        for Gam = 1_4 (x) tau_1, tau_2      (two heavy scalar modes);
         the first bracket gives a constant that the gap equation cancels, so mu is the mass of the mode.  The mixed
         trace of the axial and the amplitude mode vanishes (they do not mix).
     A9  The axial mode as cold matter (used for the question whether it can be the dark matter).  A homogeneous field
         phi(t) of mass m in a universe filled with radiation (Hubble rate 1/(2 t)) obeys phi'' + (3/(2 t)) phi' + m^2 phi = 0.
         The solution that starts at rest at the value phi_i is  phi = phi_i Gamma(5/4) (2/(m t))^(1/4) J_{1/4}(m t)
         (J: the Bessel function); and at late times its energy density (phi'^2 + m^2 phi^2)/2 tends to
         (1/2) m^2 phi_i^2 Gamma(5/4)^2 Sqrt[2] (2/Pi) (m t)^(-3/2):  it falls like the density of cold matter.
   OUTPUT: reports/darkenergy/axial_wolfram.tsv (id, what, verdict)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_axial.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
SetAttributes[record, HoldAll];
record[id_, what_, okExpr_] := Module[{ok = TimeConstrained[okExpr, 100, "late"], verdict},
   verdict = Which[ok === "late", "NOT FINISHED in 100 s", TrueQ[ok], "verified", True, "FAILS"];
   AppendTo[results, {id, what, verdict}]; Print[StringPadRight[id, 4], StringPadRight[verdict, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[jj]]}, {-s[[jj]], 0}}], {jj, 3}]];
gCh = I gam[[1]] . gam[[2]] . gam[[3]] . gam[[4]];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;

(* ---- A1 ---- *)
Module[{al, R, c2, s2},
  R = Simplify[MatrixExp[I al kp[gCh, id2]]]; c2 = Cos[2 al]; s2 = Sin[2 al];
  record["A1", "axial transformation: kinetic term invariant; (S, P) turn by 2 alpha, so S^2 + P^2 is invariant; the mass term is not invariant",
   (* the rule "Psibar X Psi -> Psibar (R X R) Psi" rests on gamma^0 R^dagger gamma^0 = R (checked at a real value of alpha): *)
   zeroQ[kp[gam[[1]], id2] . ConjugateTranspose[R /. al -> 3/7] . kp[gam[[1]], id2] - (R /. al -> 3/7)] &&
   zeroQ[Table[R . kp[id4, s[[ii]]] . R - (c2 kp[id4, s[[ii]]] + s2 kp[I gCh, s[[ii]]]), {ii, 3}]] &&
   zeroQ[Table[R . kp[I gCh, s[[ii]]] . R - (c2 kp[I gCh, s[[ii]]] - s2 kp[id4, s[[ii]]]), {ii, 3}]] &&
   zeroQ[R . R - (c2 id8 + s2 I kp[gCh, id2])] && zeroQ[Table[R . kp[gam[[mm]], id2] . R - kp[gam[[mm]], id2], {mm, 4}]]]];

(* ---- A2: the spectrum for arbitrary constant order parameters ---- *)
mopOf[m_, sg_, up_] := m id8 + kp[id4, Sum[sg[[ii]] s[[ii]], {ii, 3}]] + I kp[gCh, Sum[up[[ii]] s[[ii]], {ii, 3}]];
kslash[kv_] := Sum[eta[[ll, ll]] kv[[ll]] kp[gam[[ll]], id2], {ll, 4}];
Module[{ok = True, m, sg, up, kv, a, b2, k2, det},
  SeedRandom[7];
  Do[
   m = RandomInteger[{-3, 3}]/RandomInteger[{1, 4}]; sg = Table[RandomInteger[{-3, 3}]/RandomInteger[{1, 4}], {3}];
   up = Table[RandomInteger[{-3, 3}]/RandomInteger[{1, 4}], {3}]; kv = Table[RandomInteger[{-5, 5}]/RandomInteger[{1, 3}], {4}];
   a = m^2 + sg . sg + up . up; b2 = 4 (m sg - Cross[sg, up]) . (m sg - Cross[sg, up]); k2 = kv[[1]]^2 - kv[[2]]^2 - kv[[3]]^2 - kv[[4]]^2;
   det = Det[kslash[kv] - mopOf[m, sg, up]];
   ok = ok && (det == (k2^2 - 2 a k2 + a^2 - b2)^2), {12}];
  record["A2", "det(kslash - Mop) = ((k^2)^2 - 2 a k^2 + a^2 - b2)^2, a = m^2 + Sigma^2 + Upsilon^2, b2 = 4 |m Sigma - Sigma x Upsilon|^2 (12 random rational cases, exact)", ok]];
(* the same identity with symbols, for order parameters in the plane of the axes 1 and 3 *)
Module[{m, s1, s3, u1, u3, k0, k1, k2v, k3, a, b2, K2},
  a = m^2 + s1^2 + s3^2 + u1^2 + u3^2; b2 = 4 (m {s1, 0, s3} - Cross[{s1, 0, s3}, {u1, 0, u3}]) . (m {s1, 0, s3} - Cross[{s1, 0, s3}, {u1, 0, u3}]);
  K2 = k0^2 - k1^2 - k2v^2 - k3^2;
  record["A2s", "the same identity with symbols (order parameters in the plane of the isospin axes 1 and 3)",
   zeroQ[Expand[Det[kslash[{k0, k1, k2v, k3}] - mopOf[m, {s1, 0, s3}, {u1, 0, u3}]] - (K2^2 - 2 a K2 + a^2 - b2)^2]]]];

(* ---- A3 ---- *)
Module[{m, u, al, n = {2/7, 3/7, 6/7}, b2par, b2perp},
  b2par = Simplify[4 (m u Cos[al] n - Cross[u Cos[al] n, u Sin[al] n]) . (m u Cos[al] n - Cross[u Cos[al] n, u Sin[al] n])];
  b2perp = 4 (Cross[{u/Sqrt[2], 0, 0}, {0, u/Sqrt[2], 0}]) . (Cross[{u/Sqrt[2], 0, 0}, {0, u/Sqrt[2], 0}]);
  record["A3", "parallel order parameters: b2 = 4 m^2 upsilon^2 cos(alpha)^2 (masses^2 = m^2 + upsilon^2 +- 2 m upsilon |cos alpha|); perpendicular, equal lengths, m = 0: b2 = upsilon^4 (masses^2 = 2 upsilon^2 and 0)",
   zeroQ[b2par - 4 m^2 u^2 Cos[al]^2] && zeroQ[b2perp - u^4]]];

(* ---- A4, A5 ---- *)
Module[{m, u, c, k, ser, kmax, M, i2},
  ser = Normal[Series[Log[k^2 + u^2 + m^2 + 2 m u c] + Log[k^2 + u^2 + m^2 - 2 m u c], {m, 0, 3}]];
  record["A4", "Sum over +- of ln(k^2 + upsilon^2 + m^2 +- 2 m upsilon c) = 2 ln(k^2 + upsilon^2) + 2 m^2/(k^2 + upsilon^2) - 4 m^2 upsilon^2 c^2/(k^2 + upsilon^2)^2 + O(m^4)",
   zeroQ[ser - (2 Log[k^2 + u^2] + 2 m^2/(k^2 + u^2) - 4 m^2 u^2 c^2/(k^2 + u^2)^2)]];
  (* a function of |k| only: Int d^4k/(2 pi)^4 = (1/(8 pi^2)) Int k^3 dk *)
  i2 = Integrate[k^3/(k^2 + M^2)^2, {k, 0, kmax}, Assumptions -> {M > 0, kmax > 0}]/(8 Pi^2);
  record["A5", "I2 = Int d^4k/(2 pi)^4 (k^2 + M^2)^-2 with cutoff kmax = (1/(16 pi^2)) (ln(1 + kmax^2/M^2) - kmax^2/(kmax^2 + M^2))",
   zeroQ[FullSimplify[i2 - (Log[1 + kmax^2/M^2] - kmax^2/(kmax^2 + M^2))/(16 Pi^2), {M > 0, kmax > 0}]]]];

(* ---- A6: the trace identity ---- *)
Module[{M, kv = {k0, k1, k2v, k3}, ks4, ks8, tr4, tr8a, tr8b},
  ks4 = Sum[eta[[ll, ll]] kv[[ll]] gam[[ll]], {ll, 4}]; ks8 = kslash[kv];
  tr4 = Table[Tr[gam[[mm]] . gCh . (ks4 + M id4) . gam[[nn]] . gCh . (ks4 + M id4)] - Tr[gam[[mm]] . (ks4 + M id4) . gam[[nn]] . (ks4 + M id4)], {mm, 4}, {nn, 4}];
  tr8a = Table[Tr[kp[gam[[mm]] . gCh, id2] . (ks8 + M id8) . kp[gam[[nn]] . gCh, id2] . (ks8 + M id8)] - Tr[kp[gam[[mm]], id2] . (ks8 + M id8) . kp[gam[[nn]], id2] . (ks8 + M id8)], {mm, 4}, {nn, 4}];
  tr8b = Table[Tr[kp[gam[[mm]] . gCh, s[[3]]/2] . (ks8 + M id8) . kp[gam[[nn]] . gCh, s[[3]]/2] . (ks8 + M id8)] - Tr[kp[gam[[mm]], s[[3]]/2] . (ks8 + M id8) . kp[gam[[nn]], s[[3]]/2] . (ks8 + M id8)], {mm, 4}, {nn, 4}];
  record["A6", "axial minus vector trace = -8 M^2 eta^{mu nu} for one Dirac fermion; -16 M^2 eta^{mu nu} for the dark spinor with generator gammaCh (x) 1_2; -4 M^2 eta^{mu nu} with gammaCh (x) tau_3/2",
   zeroQ[tr4 + 8 M^2 eta] && zeroQ[tr8a + 16 M^2 eta] && zeroQ[tr8b + 4 M^2 eta]]];

(* ---- A7 (corrected) ---- *)
Module[{M, m, i2, F2, fA, V0, beta, alphaOf, pot, curv},
  F2 = 16 M^2 i2;                       (* kinetic term (F2/2)(d beta)^2 of the angle beta of the spinor *)
  alphaOf = 2 beta;                     (* the order parameters turn by twice the angle of the spinor (A1) *)
  pot = 8 i2 m^2 M^2 Cos[alphaOf]^2;    (* the potential of A4 *)
  fA = Sqrt[F2]/4; V0 = 8 i2 m^2 M^2;
  curv = D[pot, {beta, 2}] /. beta -> Pi/4;        (* the minimum: alpha = Pi/2 *)
  record["A7", "normalization: kinetic term (F^2/2)(d beta)^2, F^2 = 16 M^2 I2, order parameters turn by alpha = 2 beta; theta = 2 alpha has decay constant f_A = F/4 = M Sqrt[I2]; V0 = 8 I2 m^2 M^2 = 8 f_A^2 m^2; mass of the axial mode = Sqrt[V''(beta)/F^2] = Sqrt[V0/(2 f_A^2)] = 2 m",
   zeroQ[pot - (V0/2) (1 + Cos[4 beta])] && zeroQ[(D[pot, beta] /. beta -> Pi/4)] && zeroQ[V0 - 8 fA^2 m^2] &&
   zeroQ[Simplify[Sqrt[curv/F2] - 2 m, {m > 0, M > 0, i2 > 0}]] && zeroQ[Simplify[Sqrt[V0/(2 fA^2)] - 2 m, {m > 0, M > 0, i2 > 0}]]]];

(* ---- A8: the one-loop traces of the collective modes, without an expansion in m ---- *)
Module[{m, u, kv = {k0, k1, k2v, k3}, pv = {p0, p1, p2v, p3}, M2, mop, cc, K2, KP2, P2, trOf, expect, gS3, gP3, gP1, gP2, gS1, gS2},
  M2 = m^2 + u^2; mop = m id8 + I u kp[gCh, s[[3]]]; cc = m id8 - I u kp[gCh, s[[3]]];
  K2 = kv . eta . kv; KP2 = (kv + pv) . eta . (kv + pv); P2 = pv . eta . pv;
  trOf[g1_, g2_] := Expand[Tr[g1 . (kslash[kv] + cc) . g2 . (kslash[kv + pv] + cc)]];
  expect[mu2_] := Expand[4 ((K2 - M2) + (KP2 - M2)) - 4 (P2 - mu2)];
  gS3 = kp[id4, s[[3]]]; gP3 = kp[I gCh, s[[3]]]; gP1 = kp[I gCh, s[[1]]]; gP2 = kp[I gCh, s[[2]]]; gS1 = kp[id4, s[[1]]]; gS2 = kp[id4, s[[2]]];
  record["A8", "propagator (kslash + C)/(k^2 - M^2); one-loop traces 4[(k^2 - M^2) + ((k+p)^2 - M^2)] - 4(p^2 - mu^2) with mu^2 = 4 m^2 (axial mode), 4 upsilon^2 (amplitude mode), 0 (two Goldstone modes), 4 M^2 (two heavy scalar modes); axial and amplitude mode do not mix",
   zeroQ[(kslash[kv] - mop) . (kslash[kv] + cc) - (K2 - M2) id8] &&
   zeroQ[trOf[gS3, gS3] - expect[4 m^2]] && zeroQ[trOf[gP3, gP3] - expect[4 u^2]] &&
   zeroQ[trOf[gP1, gP1] - expect[0]] && zeroQ[trOf[gP2, gP2] - expect[0]] &&
   zeroQ[trOf[gS1, gS1] - expect[4 M2]] && zeroQ[trOf[gS2, gS2] - expect[4 M2]] &&
   zeroQ[trOf[gS3, gP3]] && zeroQ[trOf[gP3, gS3]]]];

(* ---- A9: the oscillating field in the radiation era ---- *)
Module[{x, phi, eq, lim, energy, late},
  phi = Gamma[5/4] (2/x)^(1/4) BesselJ[1/4, x];                       (* x = m t, phi_i = 1 *)
  eq = FullSimplify[D[phi, {x, 2}] + (3/(2 x)) D[phi, x] + phi, x > 0];
  lim = Limit[phi, x -> 0, Direction -> "FromAbove"];
  energy = (D[phi, x]^2 + phi^2)/2;
  late = N[(energy /. x -> 40000) 40000^(3/2), 30]/N[(1/2) Gamma[5/4]^2 Sqrt[2] (2/Pi), 30];
  record["A9", "phi = phi_i Gamma(5/4) (2/(m t))^(1/4) J_{1/4}(m t) solves phi'' + (3/(2t)) phi' + m^2 phi = 0 and starts at phi_i; at late times its energy density is (1/2) m^2 phi_i^2 Gamma(5/4)^2 Sqrt[2] (2/Pi) (m t)^(-3/2) (checked at m t = 40000 to one part in 10^4)",
   zeroQ[eq] && lim === 1 && Abs[late - 1] < 10^-4]];

Export["reports/darkenergy/axial_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/darkenergy/axial_wolfram.tsv"];
