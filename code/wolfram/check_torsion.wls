(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_torsion.wls -- PROJECT gq, item [7](vi): the role of torsion.

   QUESTION.  In a gauge theory of the Poincare group with a Lagrangian (the Einstein-Cartan theory) the spin
   connection omega is varied independently of the tetrad.  Matter with spin then produces torsion; the equation
   for the torsion contains no derivative of it, so the torsion can be eliminated, and what remains is a contact
   interaction of four fermion fields (Hehl and Datta 1971).  Its sign decides (a) whether torsion helps or opposes
   the pairing of dark spinors and (b) the sign of the energy that it adds to the vacuum.  A sign taken from memory
   is not acceptable here; this program derives the coefficient and the sign from the definitions of gq.

   CONVENTIONS OF gq (all fixed by the checks T0)
     signature (+,-,-,-); frame indices I,J,K,L,M = 0..3, moved with eta = diag(1,-1,-1,-1)
     tetrad e^I_mu, inverse e_I^mu; spin connection omega^I_{J mu};  D_mu v^I = d_mu v^I + omega^I_{J mu} v^J
     curvature R^I_{J mu nu} = d_mu omega^I_{J nu} - d_nu omega^I_{J mu} + omega^I_{K mu} omega^K_{J nu} - omega^I_{K nu} omega^K_{J mu}
     scalar curvature R = e_I^mu e_J^nu R^{IJ}_{mu nu}   (it is -6 (a''/a + a'^2/a^2) in the flat FLRW universe, check T0a)
     action  S = Integral |e| ( -R/(2 kappa) + L_matter ),  kappa = kappa_E = 8 pi G_Newton  (it gives 3 H^2 = kappa rho, check T0b)
     Dirac Lagrangian  L_D = (i/2)( psibar gamma^mu D_mu psi - (D_mu psibar) gamma^mu psi ) - m psibar psi,
       D_mu psi = d_mu psi + Omega_mu psi,  Omega_mu = (1/4) omega_{IJ mu} gamma^I gamma^J,  psibar = psi^dagger gamma^0
     chirality matrix gammaCh = i gamma^0 gamma^1 gamma^2 gamma^3; Levi-Civita symbol eps^{0123} = +1 (upper indices)
     axial current J5^L = psibar gamma^L gammaCh psi  (a real vector)
     contortion K_{IJM}: the difference between the spin connection and the torsion-free (Levi-Civita) one,
       omega_{IJ mu} = omegaLC_{IJ mu} + K_{IJM} e^M_mu,  K_{IJM} = -K_{JIM}  (24 components)
     torsion  T^I_{MN} = K^I_{MN} - K^I_{NM}  (from T^rho_{mu nu} = Gamma^rho_{mu nu} - Gamma^rho_{nu mu} with the
       tetrad postulate  d_nu e^I_mu + omega^I_{J nu} e^J_mu - Gamma^rho_{mu nu} e^I_rho = 0)

   THE CHECKS
     T0a the curvature function of this program gives R = -6 (a''/(a N^2) - a' N'/(a N^3) + a'^2/(a^2 N^2)) for
         ds^2 = N(t)^2 dt^2 - a(t)^2 dx^2 (for N = 1 the value quoted above).
     T0b the action -(1/(2 kappa)) |e| R - |e| rho(a), varied with respect to the lapse N, gives 3 H^2 = kappa rho:
         the sign of the gravitational action is the physical one.
     T1  gamma^M gamma^I gamma^J + gamma^I gamma^J gamma^M = 2 gamma^{MIJ} for I != J (gamma^{MIJ}: the antisymmetrized
         product), and gamma^{MIJ} = i eps^{MIJL} gamma_L gammaCh.
     T2  gamma^0 Omega_mu^dagger gamma^0 = -Omega_mu for a real omega (so D_mu psibar = d_mu psibar - psibar Omega_mu), and
         the part of L_D that contains omega is  -(1/4) eps^{IJML} omega_{IJM} J5_L:  a Dirac field feels only the
         totally antisymmetric part of the spin connection, through its axial current.
     T3  for a constant contortion on the flat tetrad, R = K^I_{LI} K^{LJ}_J - K^I_{LJ} K^{LJ}_I; for a totally
         antisymmetric K this is  - K_{IJM} K^{IJM}.
     T4  the 24 equations dL/dK_{IJM} = 0 for L = -(1/(2 kappa)) R(K) - (1/4) eps^{IJML} K_{IJM} J5_L have the
         unique solution K_{IJM} = (kappa/4) eps_{IJML} J5^L: the torsion is totally antisymmetric and proportional
         to the axial current.  The program prints the coefficient that it finds.
     T5  putting the solution back: L = LAMBDA4 J5^L J5_L, and the program prints LAMBDA4/kappa.  (Expected from the
         derivation in the gq document: +3/16.)
     T6  the vacuum after the first breaking: with the mass matrix M = m 1_8 + i upsilon gammaCh (x) tau_3 and
         Mt = m 1_8 - i upsilon gammaCh (x) tau_3,  (kslash - M)(kslash + Mt) = (k^2 - m^2 - upsilon^2) 1_8, so the
         propagator at equal points is I1 Mt with I1 = Integral d^4k/(2 pi)^4 1/(k^2 + m^2 + upsilon^2) (Euclidean k).
         Wick's theorem then gives <J5^L J5_L> = (tr[G_L I1 Mt])(tr[G^L I1 Mt]) - tr[G_L I1 Mt G^L I1 Mt] with
         G_L = gamma_L gammaCh (x) 1_2; the program evaluates the two traces: the first is 0, the second is
         -32 (m^2 + upsilon^2) I1^2.
     T7  two particles at rest: psibar gamma^0 gammaCh psi = 0 and psibar gamma^j gammaCh psi = phi^dagger sigma_j phi for
         psi = (phi, phi)/sqrt 2, so J5^L J5_L -> -(spin vector)^2, and between two different particles the contact
         term is the two-body potential 2 LAMBDA4 (sigma_1 . sigma_2) delta^3(r); sigma_1 . sigma_2 has the value -3
         on the spin singlet (the antisymmetric spin state, the one of the pairing matrix) and +1 on the triplet.
   OUTPUT: reports/gravity/torsion_wolfram.tsv (id, what, verdict, value found)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_torsion.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
record[id_, what_, ok_, val_: ""] := (AppendTo[results, {id, what, If[TrueQ[ok], "verified", "FAILS"], val}];
   Print[StringPadRight[id, 5], If[TrueQ[ok], "verified  ", "FAILS     "], what, If[val === "", "", "  | found: " <> val]]);
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];   (* gamma^I *)
gamL = Table[Sum[eta[[I, J]] gam[[J]], {J, 4}], {I, 4}];                                                   (* gamma_I *)
gCh = I gam[[1]] . gam[[2]] . gam[[3]] . gam[[4]];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;
epsU = LeviCivitaTensor[4, List];                               (* eps^{IJKL}, eps^{0123} = +1 *)
epsL = Table[eta[[I, I]] eta[[J, J]] eta[[K, K]] eta[[L, L]] epsU[[I, J, K, L]], {I, 4}, {J, 4}, {K, 4}, {L, 4}];   (* eps_{IJKL} *)

(* the scalar curvature of a spin connection om[[I,J,mu]] = omega^I_{J mu} with inverse tetrad einv[[mu,I]] = e_I^mu *)
curvScalar[om_, einv_, X_] := Module[{Rm},
  Rm = Table[D[om[[I, J, n]], X[[m]]] - D[om[[I, J, m]], X[[n]]] + Sum[om[[I, K, m]] om[[K, J, n]] - om[[I, K, n]] om[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}];
  Sum[einv[[m, I]] einv[[n, J]] Sum[eta[[J, L]] Rm[[I, L, m, n]], {L, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}]];

(* ---- T0: the conventions, anchored on the flat FLRW universe with a lapse function ---- *)
Module[{X = {t, x1, x2, x3}, e, ei, g, gi, chr, om, R, L, eqN, kap, rho},
  e = DiagonalMatrix[{nn[t], a[t], a[t], a[t]}]; ei = Inverse[e];                 (* e^I_mu; ds^2 = N^2 dt^2 - a^2 dx^2 *)
  g = Transpose[e] . eta . e; gi = Inverse[g];
  chr = Table[(1/2) Sum[gi[[l, r]] (D[g[[r, m]], X[[n]]] + D[g[[r, n]], X[[m]]] - D[g[[m, n]], X[[r]]]), {r, 4}], {l, 4}, {m, 4}, {n, 4}];
  om = Table[-Sum[ei[[n, J]] (D[e[[I, n]], X[[m]]] - Sum[chr[[l, n, m]] e[[I, l]], {l, 4}]), {n, 4}], {I, 4}, {J, 4}, {m, 4}];   (* tetrad postulate, zero torsion *)
  R = Simplify[curvScalar[om, ei, X]];
  record["T0a", "R = -6 (a''/(a N^2) - a' N'/(a N^3) + a'^2/(a^2 N^2)) for ds^2 = N^2 dt^2 - a^2 dx^2",
   zeroQ[R + 6 (a''[t]/(a[t] nn[t]^2) - a'[t] nn'[t]/(a[t] nn[t]^3) + a'[t]^2/(a[t]^2 nn[t]^2))], ToString[R /. nn -> (1 &), InputForm]];
  L = -(1/(2 kap)) nn[t] a[t]^3 R - nn[t] a[t]^3 rho;                             (* |e| = N a^3; matter: minus its energy *)
  eqN = Simplify[(D[L, nn[t]] - D[D[L, nn'[t]], t]) /. {nn''[t] -> 0, nn'[t] -> 0, nn[t] -> 1}];
  record["T0b", "varying the lapse in -(1/(2 kappa)) |e| R - |e| rho gives 3 H^2 = kappa rho",
   zeroQ[eqN - a[t]^3 (3 a'[t]^2/(kap a[t]^2) - rho)], ToString[eqN, InputForm]]];

(* ---- T1 ---- *)
asym3[m_, i_, j_] := (1/6) Sum[Signature[p] gam[[{m, i, j}[[p[[1]]]]]] . gam[[{m, i, j}[[p[[2]]]]]] . gam[[{m, i, j}[[p[[3]]]]]], {p, Permutations[{1, 2, 3}]}];
record["T1", "gamma^M gamma^I gamma^J + gamma^I gamma^J gamma^M = 2 gamma^{MIJ} (I != J);  gamma^{MIJ} = i eps^{MIJL} gamma_L gammaCh",
  zeroQ[Table[If[i != j, gam[[m]] . gam[[i]] . gam[[j]] + gam[[i]] . gam[[j]] . gam[[m]] - 2 asym3[m, i, j], 0 id4], {m, 4}, {i, 4}, {j, 4}]] &&
  zeroQ[Table[asym3[m, i, j] - I Sum[epsU[[m, i, j, l]] gamL[[l]] . gCh, {l, 4}], {m, 4}, {i, 4}, {j, 4}]]];

(* ---- T2: the part of the Dirac Lagrangian that contains the spin connection ---- *)
wsym = Table[0, {4}, {4}, {4}];
Do[If[i < j, wsym[[i, j, m]] = w[i, j, m]; wsym[[j, i, m]] = -w[i, j, m]], {i, 4}, {j, 4}, {m, 4}];        (* omega_{IJM}: real symbols *)
OmF = Table[(1/4) Sum[wsym[[i, j, m]] gam[[i]] . gam[[j]], {i, 4}, {j, 4}], {m, 4}];                        (* Omega_M (frame component) *)
record["T2a", "gamma^0 Omega^dagger gamma^0 = -Omega for a real spin connection",
  zeroQ[Table[gam[[1]] . ConjugateTranspose[OmF[[m]] /. w[__] -> 1] . gam[[1]] + (OmF[[m]] /. w[__] -> 1), {m, 4}]] &&
  zeroQ[Table[gam[[1]] . (ConjugateTranspose[OmF[[m]]] /. Conjugate[w[q__]] :> w[q]) . gam[[1]] + OmF[[m]], {m, 4}]]];
(* L_D contains (i/2)( psibar gamma^M Omega_M psi + psibar Omega_M gamma^M psi ) = psibar [ (i/2) {gamma^M, Omega_M} ] psi *)
omegaPart = (I/2) Sum[gam[[m]] . OmF[[m]] + OmF[[m]] . gam[[m]], {m, 4}];
record["T2", "(i/2) {gamma^M, Omega_M} = -(1/4) eps^{IJML} omega_{IJM} gamma_L gammaCh  (so L_D contains -(1/4) eps^{IJML} omega_{IJM} J5_L)",
  zeroQ[omegaPart + (1/4) Sum[epsU[[i, j, m, l]] wsym[[i, j, m]] gamL[[l]] . gCh, {i, 4}, {j, 4}, {m, 4}, {l, 4}]]];

(* ---- T3: the scalar curvature of a constant contortion on the flat tetrad ---- *)
ksym = Table[0, {4}, {4}, {4}];
Do[If[i < j, ksym[[i, j, m]] = k[i, j, m]; ksym[[j, i, m]] = -k[i, j, m]], {i, 4}, {j, 4}, {m, 4}];        (* K_{IJM} *)
kUD = Table[Sum[eta[[i, p]] ksym[[p, j, m]], {p, 4}], {i, 4}, {j, 4}, {m, 4}];                              (* K^I_{J M} *)
Rquad = Expand[curvScalar[kUD, id4, {y0, y1, y2, y3}]];
kUUD = Table[Sum[eta[[j, p]] kUD[[i, p, m]], {p, 4}], {i, 4}, {j, 4}, {m, 4}];                              (* K^{IJ}_M *)
record["T3a", "constant contortion: R = K^I_{LI} K^{LJ}_J - K^I_{LJ} K^{LJ}_I",
  zeroQ[Rquad - (Sum[kUD[[i, l, i]] kUUD[[l, j, j]], {i, 4}, {j, 4}, {l, 4}] - Sum[kUD[[i, l, j]] kUUD[[l, j, i]], {i, 4}, {j, 4}, {l, 4}])]];
Module[{av = {a0, a1, a2, a3}, kA, kAUD, RA, kk},
  kA = Table[Sum[epsL[[i, j, m, l]] eta[[l, l]] av[[l]], {l, 4}], {i, 4}, {j, 4}, {m, 4}];                  (* K_{IJM} = eps_{IJML} A^L, with A_L = av *)
  kAUD = Table[Sum[eta[[i, p]] kA[[p, j, m]], {p, 4}], {i, 4}, {j, 4}, {m, 4}];
  RA = Expand[curvScalar[kAUD, id4, {y0, y1, y2, y3}]];
  kk = Sum[kA[[i, j, m]] eta[[i, i]] eta[[j, j]] eta[[m, m]] kA[[i, j, m]], {i, 4}, {j, 4}, {m, 4}];        (* K_{IJM} K^{IJM} *)
  record["T3b", "totally antisymmetric contortion K_{IJM} = eps_{IJML} A^L: R = - K_{IJM} K^{IJM} = 6 A^L A_L",
   zeroQ[RA + kk] && zeroQ[RA - 6 Sum[eta[[l, l]] av[[l]]^2, {l, 4}]], ToString[RA, InputForm]]];

(* ---- T4, T5: eliminate the contortion ---- *)
j5L = {j0, j1, j2, j3};                                         (* J5_L, lower index; J5^L = eta^{LL} J5_L *)
LK = -(1/(2 kappa)) Rquad - (1/4) Sum[epsU[[i, j, m, l]] ksym[[i, j, m]] j5L[[l]], {i, 4}, {j, 4}, {m, 4}, {l, 4}];
vars = Flatten[Table[If[i < j, k[i, j, m], Nothing], {i, 4}, {j, 4}, {m, 4}]];
sol = Solve[Thread[D[LK, {vars}] == 0], vars];
kStar = ksym /. First[sol];
ratio = Module[{target = Table[Sum[epsL[[i, j, m, l]] eta[[l, l]] j5L[[l]], {l, 4}], {i, 4}, {j, 4}, {m, 4}], pos},
   pos = First[Position[target, _?(# =!= 0 &), {3}, 1, Heads -> False]]; Simplify[Extract[kStar, pos]/Extract[target, pos]]];
(* (Heads -> False: the first version of this line let Position find the head "List" of a row, so that the
   ratio came out as List/List = 1 and check T4 reported a failure that was an error of the checker.) *)
record["T4", "the 24 equations for the contortion have one solution, K_{IJM} = c kappa eps_{IJML} J5^L (totally antisymmetric, proportional to the axial current); expected c = 1/4",
  Length[sol] == 1 && Length[vars] == 24 &&
   zeroQ[kStar - ratio Table[Sum[epsL[[i, j, m, l]] eta[[l, l]] j5L[[l]], {l, 4}], {i, 4}, {j, 4}, {m, 4}]] && zeroQ[ratio - kappa/4],
  "c = " <> ToString[ratio/kappa, InputForm]];
Lstar = Simplify[LK /. First[sol]];
j5sq = Sum[eta[[l, l]] j5L[[l]]^2, {l, 4}];                     (* J5^L J5_L *)
lam4 = Simplify[Lstar/j5sq];
record["T5", "after the elimination L = LAMBDA4 J5^L J5_L with LAMBDA4 = + (3/16) kappa",
  zeroQ[Lstar - lam4 j5sq] && FreeQ[lam4, j0 | j1 | j2 | j3] && zeroQ[lam4 - 3 kappa/16], "LAMBDA4/kappa = " <> ToString[lam4/kappa, InputForm]];
(* the torsion that belongs to the solution: T_{IMN} = K_{IMN} - K_{INM} *)
record["T5b", "the torsion of the solution is totally antisymmetric: T_{IMN} = K_{IMN} - K_{INM} = (kappa/2) eps_{IMNL} J5^L",
  zeroQ[Table[kStar[[i, m, n]] - kStar[[i, n, m]] - (kappa/2) Sum[epsL[[i, m, n, l]] eta[[l, l]] j5L[[l]], {l, 4}], {i, 4}, {m, 4}, {n, 4}]]];

(* ---- T6: the expectation value of J5.J5 in the vacuum after the first breaking ---- *)
Module[{m, u, kv = {k0, k1, k2, k3}, A, Mm, Mt, ks, G, GU, hartree, fock},
  A = kp[gCh, s[[3]]]; Mm = m id8 + I u A; Mt = m id8 - I u A;
  ks = Sum[eta[[l, l]] kv[[l]] kp[gam[[l]], id2], {l, 4}];                                                   (* kslash = k_mu gamma^mu *)
  G = Table[kp[gamL[[l]] . gCh, id2], {l, 4}]; GU = Table[kp[gam[[l]] . gCh, id2], {l, 4}];                    (* G_L and G^L *)
  hartree = Table[Tr[G[[l]] . Mt], {l, 4}];
  fock = Simplify[Sum[Tr[G[[l]] . Mt . GU[[l]] . Mt], {l, 4}]];
  record["T6a", "(kslash - M)(kslash + Mt) = (k^2 - m^2 - upsilon^2) 1_8: the propagator at equal points is I1 Mt",
   zeroQ[(ks - Mm) . (ks + Mt) - (k0^2 - k1^2 - k2^2 - k3^2 - m^2 - u^2) id8]];
  record["T6", "tr[G_L Mt] = 0 and tr[G_L Mt G^L Mt] = -32 (m^2 + upsilon^2), so <J5.J5> = +32 (m^2 + upsilon^2) I1^2 > 0",
   zeroQ[hartree] && zeroQ[fock + 32 (m^2 + u^2)], "tr[G_L Mt G^L Mt] = " <> ToString[fock, InputForm]]];

(* ---- T7: two particles at rest ---- *)
Module[{phi = {p1, p2}, psi, bar, j50, j5j, ss, sing = {0, 1, -1, 0}, trip = {{1, 0, 0, 0}, {0, 1, 1, 0}, {0, 0, 0, 1}}},
  psi = Join[phi, phi]/Sqrt[2]; bar = Conjugate[psi] . gam[[1]];
  j50 = Simplify[bar . gam[[1]] . gCh . psi];
  j5j = Table[Simplify[bar . gam[[j + 1]] . gCh . psi - Conjugate[phi] . s[[j]] . phi], {j, 3}];
  ss = Sum[kp[s[[j]], s[[j]]], {j, 3}];
  record["T7", "at rest: psibar gamma^0 gammaCh psi = 0, psibar gamma^j gammaCh psi = phi^dagger sigma_j phi; sigma_1.sigma_2 = -3 on the spin singlet, +1 on the triplet",
   zeroQ[j50] && zeroQ[j5j] && zeroQ[ss . sing + 3 sing] && zeroQ[Table[ss . v - v, {v, trip}]]]];

Export["reports/gravity/torsion_wolfram.tsv", Prepend[results, {"id", "what", "verdict", "value found"}], "TSV"];
Print["written reports/gravity/torsion_wolfram.tsv"];
