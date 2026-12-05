(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_dark_sector.wls  --  PROJECT gq, items [1]-[3]: exact algebra of the
   dark spinor, of its spin-zero pairs and of the first symmetry breaking.

   SYMBOLS (registry of the MASTER provenance):
     gamma^mu_LL  chiral Dirac matrices; gammaCh = i g0 g1 g2 g3 = diag(-1,-1,1,1)
     C_LL = i gamma^2 gamma^0;  Sing = C_LL gammaCh  (pairing matrix, 4x4)
     E = {{0,1},{-1,0}};  tau_iota  Pauli matrices on dark isospin
     the dark spinor Psi_ds: 8 components, Dirac index slower, isospin faster
     S_LL(g) = diag(M(g~), M(g))  Lorentz action on Dirac spinors
     T^iota_I = 1_4 (x) tau_iota/2  dark isospin;  N_f = 1  dark fermion number
     first breaking: mass matrix  Mop = m_ds 1_8 + i upsilon (gammaCh (x) tau_3)
   CHECKS
     P1  pair matrices Sing(x)E tau_iota are antisymmetric (a pair of
         anticommuting fields survives) and Lorentz invariant; Sing(x)E is
         symmetric (its pair vanishes identically).
     P2  the iota = 3 pair has T3 charge 0 and fermion number 2; the pairs
         iota = 1, 2 are moved by T3 (the three pairs form an isovector).
     P3  the exchange of one gauge boson of SU(2)_I between two members of the
         doublet has, in the two-particle isospin space C^2 (x) C^2, the
         operator  sum_a (tau_a/2)(x)(tau_a/2)  (its sign is the sign of the
         potential energy: + repels, - attracts).  Its value is +1/4 on the
         three symmetric (isovector) states and -3/4 on the antisymmetric
         (isosinglet) state.  The zeugon alone, (tau_3/2)(x)(tau_3/2), has the
         value -1/4 on both states made of one member (+) and one member (-),
         and +1/4 on (+)(+) and (-)(-); the two bosons Y^1, Y^2 that become
         massive contribute +1/2 on the symmetric (+)(-) state.  So a spin-zero
         pair (necessarily an isovector, check P1) is repelled when SU(2)_I is
         unbroken and attracted by the zeugon, at distances beyond the range of
         Y^1 and Y^2, when SU(2)_I is broken to U(1)_cust.
     B1  det(gamma.k - Mop) = (k^2 - m^2 - upsilon^2)^4: both isospin members
         have the mass sqrt(m^2 + upsilon^2).
     B2  [T^3, gammaCh(x)tau3] = 0, [T^1, .] != 0, [T^2, .] != 0:
         SU(2)_I -> U(1)_cust.
     B3  the axial rotation R = exp(i theta gammaCh tau3 /2), tan theta =
         upsilon/m, turns Mop into sqrt(m^2+upsilon^2) 1_8; it turns T^1 into a
         mixture cos(theta) T^1 +- sin(theta) gammaCh(x)tau2/2 of a vector and
         an axial generator (used for the mass of Y^1, Y^2).
     B4  the iota = 3 pair is invariant under this axial rotation.
     P4  the spin of the pair.  For two slow particles, psi = (phi, phi)/sqrt 2 with two-component phi (the
         form of a Dirac spinor at rest in the chiral basis), psi_+^T Sing psi_- = - phi_+^T E phi_-
         = -(phi_+up phi_-down - phi_+down phi_-up): the pair is antisymmetric in the two spins.  The
         antisymmetric spin state (up down - down up) has total spin 0 (sigma_1.sigma_2 = -3, (S_1 + S_2)^2 = 0);
         the symmetric state (up down + down up) has total spin 1 (sigma_1.sigma_2 = +1, (S_1 + S_2)^2 = 2).
         So the pair operator contains the two spin orders with OPPOSITE signs: it is the spin singlet.
     G1  the structure of the gauge group, and the factor that the task calls XXX.  An element of
         G_gq = [SU(2)_I x U(1)_N] x ISL(2,C) is a triple (M, a, U): M a complex 2x2 matrix of determinant 1,
         a a translation (four real numbers), U a unitary 2x2 matrix (an SU(2) matrix times a phase), with
         the product (M1, a1, U1)(M2, a2, U2) = (M1 M2, L(M1) a2 + a1, U1 U2), L(M) the Lorentz matrix of M.
         The task defines XXX by  cg x| ncg = SL(2,C) x| XXX  (x| : semidirect product).  Checked with exact numbers:
         (a) the triples (1, a, U) form a subgroup that is NORMAL (g n g^-1 is again of this form for every g);
             it is the group R^{3,1} x SU(2)_I x U(1)_N of the translations and the compact group;
         (b) every element is, in exactly one way, the product (1, a, U)(M, 0, 1) of an element of that subgroup
             and an element of SL(2,C);
         (c) SL(2,C) acts on the subgroup by (M,0,1)(1,a,U)(M,0,1)^-1 = (1, L(M) a, U): it Lorentz-transforms
             the translations and leaves the compact part alone;
         (d) SL(2,C) itself is NOT normal: (1,a,1)(M,0,1)(1,a,1)^-1 = (M, a - L(M) a, 1) contains a translation.
         So G_gq = SL(2,C) x| XXX with XXX = R^{3,1} x SU(2)_I x U(1)_N, and each coset g SL(2,C) contains exactly
         one element of XXX: this is the sense of "XXX = (cg x| ncg)/SL(2,C)" for this gauge group.
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_dark_sector.wls   (from the top folder of the repository)
   OUTPUT: reports/dark/algebra_wolfram.tsv  (columns: id, what, verdict)
   =========================================================================== *)

results = {};
record[id_, what_, verdict_] := (AppendTo[results, {id, what, verdict}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]);
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
blk[a_, b_] := ArrayFlatten[{{a, 0}, {0, b}}];
g = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];
gCh = I g[[1]] . g[[2]] . g[[3]] . g[[4]];
CLL = I g[[3]] . g[[1]];
Sing = CLL . gCh;
E2 = {{0, 1}, {-1, 0}};
id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8];
kp = KroneckerProduct;
T[i_] := kp[id4, s[[i]]/2];

SeedRandom[5];
rq[] := RandomInteger[{-4, 4}]/RandomInteger[{1, 3}];
M2 = Module[{a = 2 + I, b = rq[] + I rq[], c = rq[] + I rq[]}, {{a, b}, {c, (1 + b c)/a}}];   (* an exact element of SL(2,C) *)
SL = blk[Inverse[ConjugateTranspose[M2]], M2];                                               (* S_LL *)
record["P0", "gammaCh = diag(-1,-1,1,1); Sing = -diag(E,E)",
  If[zeroQ[gCh - DiagonalMatrix[{-1, -1, 1, 1}]] && zeroQ[Sing + blk[E2, E2]], "verified", "FAILS"]];
Module[{pairs = Table[kp[Sing, E2 . s[[i]]], {i, 3}], singlet = kp[Sing, E2], q3, qN},
  record["P1", "Sing(x)E tau_i antisymmetric and Lorentz invariant; Sing(x)E symmetric (its pair of anticommuting fields vanishes)",
   If[AllTrue[pairs, zeroQ[# + Transpose[#]] &] && AllTrue[pairs, zeroQ[Transpose[kp[SL, s0]] . # . kp[SL, s0] - #] &] &&
      zeroQ[singlet - Transpose[singlet]], "verified", "FAILS"]];
  (* charge of a pair matrix P under a generator X: X^T P + P X *)
  q3 = Transpose[T[3]] . pairs[[3]] + pairs[[3]] . T[3];
  qN = 2 pairs[[3]];
  record["P2", "the iota=3 pair has T3 charge 0 and fermion number 2; the iota=1 pair is moved by T3 (isovector)",
   If[zeroQ[q3] && zeroQ[Transpose[id8] . pairs[[3]] + pairs[[3]] . id8 - qN] &&
      ! zeroQ[Transpose[T[3]] . pairs[[1]] + pairs[[1]] . T[3]], "verified", "FAILS"]]];

Module[{tt = Sum[kp[s[[a]]/2, s[[a]]/2], {a, 3}], t33 = kp[s[[3]]/2, s[[3]]/2],
   sym0 = {0, 1, 1, 0}, anti0 = {0, 1, -1, 0}, pp = {1, 0, 0, 0}, mm = {0, 0, 0, 1}},
  (* basis of C^2 (x) C^2: (+)(+), (+)(-), (-)(+), (-)(-);  sym0 and anti0 are the two states with T3 = 0 *)
  record["P3", "one-boson exchange in isospin space: all three bosons +1/4 (isovector), -3/4 (isosinglet); zeugon alone -1/4 on (+)(-), +1/4 on (+)(+) and (-)(-); Y1 and Y2 give +1/2 on the symmetric (+)(-) state",
   If[tt . sym0 == sym0/4 && tt . pp == pp/4 && tt . mm == mm/4 && tt . anti0 == -3 anti0/4 &&
      t33 . sym0 == -sym0/4 && t33 . anti0 == -anti0/4 && t33 . pp == pp/4 && t33 . mm == mm/4 &&
      (tt - t33) . sym0 == sym0/2, "verified", "FAILS"]]];

Module[{pp = {pu, pd}, qq = {qu, qd}, up, um, ss, stot2, anti = {0, 1, -1, 0}, symm = {0, 1, 1, 0}},
  up = Join[pp, pp]/Sqrt[2]; um = Join[qq, qq]/Sqrt[2];                      (* slow particles of the members (+) and (-) *)
  ss = Sum[kp[s[[j]], s[[j]]], {j, 3}];                                        (* sigma_1 . sigma_2 on the two spins *)
  stot2 = Sum[MatrixPower[(kp[s[[j]], s0] + kp[s0, s[[j]]])/2, 2], {j, 3}];    (* the square of the total spin *)
  record["P4", "slow particles: psi_+^T Sing psi_- = -(phi_+up phi_-down - phi_+down phi_-up); the antisymmetric spin state has total spin 0, the symmetric one total spin 1: the pair is the spin singlet",
   If[zeroQ[up . Sing . um + (pu qd - pd qu)] && zeroQ[ss . anti + 3 anti] && zeroQ[stot2 . anti] &&
      zeroQ[ss . symm - symm] && zeroQ[stot2 . symm - 2 symm], "verified", "FAILS"]]];

Module[{m, u, k0, k1, k2, k3, Mop, Dk, det, A, th, R, newM, t1, P, Msq},
  A = kp[gCh, s[[3]]];
  Mop = m id8 + I u A;
  Dk = Sum[{1, -1, -1, -1}[[mu]] {k0, k1, k2, k3}[[mu]] kp[g[[mu]], s0], {mu, 4}] - Mop;
  det = Factor[Det[Dk]];
  record["B1", "det(gamma.k - Mop) = (k^2 - m^2 - upsilon^2)^4: both isospin members have mass sqrt(m^2+upsilon^2)",
   If[zeroQ[det - (k0^2 - k1^2 - k2^2 - k3^2 - m^2 - u^2)^4], "verified", "FAILS"]];
  record["B2", "[T3, gammaCh(x)tau3] = 0, [T1, .] != 0, [T2, .] != 0  (SU(2)_I -> U(1)_cust)",
   If[zeroQ[T[3] . A - A . T[3]] && ! zeroQ[T[1] . A - A . T[1]] && ! zeroQ[T[2] . A - A . T[2]], "verified", "FAILS"]];
  (* psi = R psi'; psibar Mop psi = psibar' (R Mop R) psi' because A anticommutes with gamma^0 *)
  R = MatrixExp[I th A/2];
  newM = Simplify[R . Mop . R /. {m -> Msq Cos[th], u -> Msq Sin[th]}];
  record["B3", "an axial rotation exp(+-i theta gammaCh tau3/2), tan theta = upsilon/m, turns Mop into sqrt(m^2+upsilon^2) 1_8",
   If[zeroQ[Simplify[newM - Msq id8]] || zeroQ[Simplify[(newM /. th -> -th) /. {Sin[-th] -> -Sin[th]}] - Msq id8] ||
      zeroQ[Simplify[MatrixExp[-I th A/2] . (Msq Cos[th] id8 + I Msq Sin[th] A) . MatrixExp[-I th A/2] - Msq id8]], "verified", "FAILS"]];
  t1 = Simplify[MatrixExp[-I th A/2] . T[1] . MatrixExp[I th A/2]];
  record["B3b", "the rotated T1 is cos(theta) T1 +- sin(theta) gammaCh(x)tau2/2: a vector-axial mixture",
   If[zeroQ[Simplify[t1 - (Cos[th] T[1] + Sin[th] kp[gCh, s[[2]]]/2)]] || zeroQ[Simplify[t1 - (Cos[th] T[1] - Sin[th] kp[gCh, s[[2]]]/2)]], "verified", "FAILS"]];
  P = kp[Sing, E2 . s[[3]]];
  record["B4", "the iota=3 pair is invariant under the axial rotation (pairing compatible with the first breaking)",
   If[zeroQ[Simplify[Transpose[R] . P . R - P]], "verified", "FAILS"]]];

(* ---- G1: the gauge group as SL(2,C) x| XXX ---- *)
Module[{sig = Join[{s0}, s], eta = DiagonalMatrix[{1, -1, -1, -1}], lor, elem, slc, uni, m1, m2, a1, a2, u1, u2, g1, g2, nn, hh, conj, l1},
  lor[m_] := Table[(1/2) Tr[sig[[mu]] . m . sig[[nu]] . ConjugateTranspose[m]], {mu, 4}, {nu, 4}];       (* the Lorentz matrix of M *)
  (* the triple (M, a, U) as a 9x9 matrix: the 5x5 matrix of x -> L(M) x + a, then M, then U *)
  elem[m_, a_, u_] := ArrayFlatten[{{ArrayFlatten[{{lor[m], Transpose[{a}]}, {{{0, 0, 0, 0}}, {{1}}}}], 0, 0}, {0, m, 0}, {0, 0, u}}];
  slc[a_, b_, c_] := {{a, b}, {c, (1 + b c)/a}};                                                       (* an exact element of SL(2,C) *)
  uni[v_, ph_] := Module[{h = v[[1]] s[[1]] + v[[2]] s[[2]] + v[[3]] s[[3]]}, ph (s0 + I h) . Inverse[s0 - I h]];   (* an SU(2) matrix times a phase *)
  m1 = slc[2 + I, 1/2 - I/3, -1 + 2 I]; m2 = slc[1 - I/2, 3/4 + I, 1/3];
  a1 = {1/2, -2/3, 3/4, 1}; a2 = {-1, 1/3, 2, -1/5};
  u1 = uni[{1/2, -2/3, 1/4}, (3 + 4 I)/5]; u2 = uni[{-1/3, 1/5, 2}, (5 - 12 I)/13];
  g1 = elem[m1, a1, u1]; g2 = elem[m2, a2, u2]; l1 = lor[m1];
  nn = elem[s0, a2, u2]; hh = elem[m1, {0, 0, 0, 0}, s0];
  conj = g1 . nn . Inverse[g1];
  record["G1", "gauge group: (1,a,U) is a normal subgroup (translations and compact group = the task's XXX); every element is uniquely (1,a,U)(M,0,1); SL(2,C) Lorentz-transforms the translations; SL(2,C) is not normal: G_gq = SL(2,C) x| XXX",
   If[zeroQ[Det[m1] - 1] && zeroQ[Det[m2] - 1] && zeroQ[ConjugateTranspose[u1] . u1 - s0] && zeroQ[ConjugateTranspose[u2] . u2 - s0] &&
      zeroQ[Im[l1]] && zeroQ[Transpose[l1] . eta . l1 - eta] &&                                        (* L(M) is a real Lorentz matrix *)
      zeroQ[g1 . g2 - elem[m1 . m2, l1 . a2 + a1, u1 . u2]] &&                                         (* the product law *)
      zeroQ[conj - elem[s0, l1 . a2, u1 . u2 . Inverse[u1]]] &&                                        (* (a): normal *)
      zeroQ[g1 - elem[s0, a1, u1] . elem[m1, {0, 0, 0, 0}, s0]] &&                                     (* (b): the factorization *)
      zeroQ[hh . elem[s0, a2, u2] . Inverse[hh] - elem[s0, l1 . a2, u2]] &&                            (* (c): the action *)
      zeroQ[elem[s0, a2, s0] . hh . Inverse[elem[s0, a2, s0]] - elem[m1, a2 - l1 . a2, s0]] &&         (* (d) *)
      ! zeroQ[a2 - l1 . a2], "verified", "FAILS"]]];

Export["reports/dark/algebra_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/dark/algebra_wolfram.tsv"];
