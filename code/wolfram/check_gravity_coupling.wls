(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_gravity_coupling.wls -- PROJECT gq, item [7](v): the full covariant
   derivative of the dark spinor, checked in exact arithmetic.

   THE OBJECTS (symbols of the registry of gq)
     x^mu, mu = 0..3            coordinates;  d_mu = partial derivative
     I, J, K, L = 0..3          frame indices, moved with eta = diag(1,-1,-1,-1)
     gamma^I                    the chiral Dirac matrices gamma^mu_LL of gq (constant 4x4 matrices)
     omega_{IJ mu} = -omega_{JI mu}   the spin connection (gauge field of SL(2,C)); here an ARBITRARY field,
                                so that every result holds with or without torsion
     Omega_mu = (1/4) omega_{IJ mu} gamma^I gamma^J     the spinor connection
     tau_iota (iota = 1,2,3)    Pauli matrices on dark isospin;  T^iota = tau_iota/2
     Y^iota_mu, B_mu            gauge fields of SU(2)_I and of U(1)_N;  g_I, g_N their couplings
     Psi                        the dark spinor: 8 components = 4 (Dirac) x 2 (dark isospin), Dirac index slower
     DD_mu Psi = ( d_mu + Omega_mu (x) 1_2 - i g_I Y^iota_mu 1_4 (x) T^iota - i g_N B_mu ) Psi
                                the full covariant derivative
     S(x)                       a local Lorentz transformation of spinors, S = S_0 (1 + x^mu s_mu + ...), s_mu in
                                the span of the gamma^I gamma^J;  Lam(x) its Lorentz matrix, defined by
                                S^-1 gamma^I S = Lam^I_J gamma^J
     U(x)                       a local transformation of SU(2)_I x U(1)_N (2x2 unitary matrix field)

   THE CHECKS
     C0  Lord's connection.  With Lord's D_a psi = d_a psi - Gamma_a psi and Gamma_a = (1/2) g a_{abc} gamma^{bc},
         gamma^{bc} = (1/2)[gamma^b, gamma^c] (his (4.13), (4.15)), the identification
         a_{mu IJ} = - omega_{IJ mu} / (2 g)  gives  Gamma_mu = - Omega_mu:  gq's derivative d_mu + Omega_mu IS Lord's D_mu.
     C1  [Omega_mu, gamma^K] = - omega^K_{J mu} gamma^J  for an arbitrary antisymmetric omega: the Dirac matrices
         are covariantly constant, and Omega acts on spinors as omega acts on vectors.
     C2  Local Lorentz covariance of the connection: if omega' = Lam omega Lam^-1 - (d Lam) Lam^-1 (the law of
         a connection on vectors v' = Lam v), then Omega' = S Omega S^-1 - (d_mu S) S^-1.
     C3  Covariance of the full derivative under a simultaneous local transformation of SL(2,C), SU(2)_I and U(1)_N:
         with Psi' = (S (x) U) Psi, omega' as in C2, and A' = U A U^-1 - i (d U) U^-1 for the matrix
         A_mu = g_I Y^iota_mu T^iota + g_N B_mu 1_2,   DD'_mu Psi' = (S (x) U) DD_mu Psi.
     C4  The commutator: [DD_mu, DD_nu] Psi = ( (1/4) R_{IJ mu nu} gamma^I gamma^J (x) 1_2
                                               - i g_I Y^iota_{mu nu} 1_4 (x) T^iota - i g_N B_{mu nu} ) Psi,
         R^I_{J mu nu} = d_mu omega^I_{J nu} - d_nu omega^I_{J mu} + omega^I_{K mu} omega^K_{J nu} - omega^I_{K nu} omega^K_{J mu},
         Y^iota_{mu nu} = d_mu Y^iota_nu - d_nu Y^iota_mu + g_I sgn(iota,kappa,lambda) Y^kappa_mu Y^lambda_nu,
         B_{mu nu} = d_mu B_nu - d_nu B_mu.
     C5  The algebraic identity behind the square of the Dirac operator: for ANY tensor R_{abcd} with the
         symmetries of a Riemann tensor (antisymmetric in ab and in cd, symmetric under ab <-> cd, cyclic identity),
         gamma^a gamma^b gamma^c gamma^d R_{abcd} = -2 R 1_4,  R = eta^{ac} eta^{bd} R_{abcd}.
         With C4 (for zero torsion) it gives  (gamma^mu DD_mu)^2 = DD^mu DD_mu - R/4 - (i/2) gamma^mu gamma^nu (g_I Y_{mu nu} + g_N B_{mu nu}).
     C6  The tetrad as a gauge field of the translations.  With a field X^I(x) of frame vectors (the Cartan field
         of gq) and the gauge field b^I_mu of the translations, the tetrad is e^I_mu = d_mu X^I + omega^I_{J mu} X^J + b^I_mu.
         (a) It does not change under a local translation X -> X + a(x), b_mu -> b_mu - (d_mu a + omega_mu a).
         (b) Under a local Lorentz transformation (X -> Lam X, b -> Lam b, omega -> omega' as in C2) it turns as a
             frame vector, e' = Lam e.
         (c) Its covariant curl, the torsion T^I_{mu nu} = D_mu e^I_nu - D_nu e^I_mu, equals
             R^I_{J mu nu} X^J + D_mu b^I_nu - D_nu b^I_mu:  curvature acting on X plus the curl of b.
         In the gauge X = 0 the tetrad is the translation field itself, e = b.
     C7  The structure of the gauge group, and the factor that the task calls XXX.  An element of
         G_gq = [SU(2)_I x U(1)_N] x ISL(2,C) is a triple (M, a, U) (M in SL(2,C), a a translation, U unitary 2x2) with
         the product (M1, a1, U1)(M2, a2, U2) = (M1 M2, L(M1) a2 + a1, U1 U2).  The task defines XXX by
         cg x| ncg = SL(2,C) x| XXX  (x| : semidirect product).  With exact numbers: (a) the triples (1, a, U) form a
         NORMAL subgroup, the group R^{3,1} x SU(2)_I x U(1)_N of the translations and the compact group; (b) every
         element is in exactly one way a product (1, a, U)(M, 0, 1); (c) SL(2,C) acts on that subgroup by
         (1, a, U) -> (1, L(M) a, U); (d) SL(2,C) itself is not normal.  So G_gq = SL(2,C) x| XXX with
         XXX = R^{3,1} x SU(2)_I x U(1)_N: THE GAUGE FIELDS OF XXX ARE b^I_mu (translations), Y^iota_mu AND B_mu.
     C8  The full covariant derivative with ALL gauge fields: omega (SL(2,C); Lord's connection), b (translations),
         Y and B (compact group).  The derivative with a frame index is  DD_I Psi = e_I^mu DD_mu Psi,  where e_I^mu is
         the inverse of the tetrad e^I_mu = d_mu X^I + omega^I_{J mu} X^J + b^I_mu of check C6; the gauge field of the
         translations enters through the tetrad.  (a) DD_I Psi does not change under a local translation.
         (b) Under a simultaneous local transformation of SL(2,C), SU(2)_I and U(1)_N it transforms as a spinor,
         an isospinor and a frame covector:  DD'_I Psi' = (Lam^-1)^J_I (S (x) U) DD_J Psi.
         (c) The Dirac operator is covariant:  gamma^I DD'_I Psi' = (S (x) U) gamma^I DD_I Psi.
   METHOD: all fields are polynomials in x with random rational coefficients (fixed seed); derivatives are exact;
   every identity is evaluated at x = 0, where the values and first derivatives of the fields are arbitrary.
   OUTPUT: reports/gravity/coupling_wolfram.tsv (id, what, verdict)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_gravity_coupling.wls   (from the top folder of the repository)
   =========================================================================== *)
SeedRandom[20261205];
results = {};
record[id_, what_, ok_] := (AppendTo[results, {id, what, If[TrueQ[ok], "verified", "FAILS"]}];
   Print[StringPadRight[id, 4], If[TrueQ[ok], "verified  ", "FAILS     "], what]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};
X = {x0, x1, x2, x3}; at0[e_] := e /. Thread[X -> 0];
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];   (* gamma^I *)
gamL = Table[Sum[eta[[I, J]] gam[[J]], {J, 4}], {I, 4}];                                                   (* gamma_I *)
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;
comm[a_, b_] := a . b - b . a;
rq[] := RandomInteger[{-4, 4}]/RandomInteger[{1, 3}];
poly[deg_] := Sum[rq[] Times @@ (X^e), {e, Select[Tuples[Range[0, deg], 4], Total[#] <= deg &]}];           (* a random polynomial *)

(* ---- the fields ---- *)
omL = Module[{o = Table[0, {4}, {4}, {4}]}, Do[If[I < J, o[[I, J, m]] = poly[2]; o[[J, I, m]] = -o[[I, J, m]]], {I, 4}, {J, 4}, {m, 4}]; o];  (* omega_{IJ mu} *)
om = Table[Sum[eta[[I, K]] omL[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}];                                 (* omega^I_{J mu} *)
Om = Table[(1/4) Sum[omL[[I, J, m]] gam[[I]] . gam[[J]], {I, 4}, {J, 4}], {m, 4}];                           (* Omega_mu *)
Y = Table[poly[2], {i, 3}, {m, 4}]; B = Table[poly[2], {m, 4}];                                              (* Y^iota_mu, B_mu *)
gI = 7/5; gN = 3/10;                                                                                         (* any non-zero numbers *)
A = Table[gI Sum[Y[[i, m]] s[[i]]/2, {i, 3}] + gN B[[m]] id2, {m, 4}];                                       (* A_mu, 2x2 *)
Psi = Table[poly[2] + I poly[2], {8}];
DD[m_, f_] := D[f, X[[m]]] + kp[Om[[m]], id2] . f - I kp[id4, A[[m]]] . f;                                   (* the full covariant derivative *)

(* ---- C0, C1 ---- *)
Module[{g = 13/10, aL, GamLord},
  aL = Table[-omL[[I, J, m]]/(2 g), {m, 4}, {I, 4}, {J, 4}];                                         (* a_{mu IJ}: frame indices lower *)
  GamLord = Table[(1/2) g Sum[aL[[m, I, J]] comm[gam[[I]], gam[[J]]]/2, {I, 4}, {J, 4}], {m, 4}];    (* (1/2) g a_{mu IJ} gamma^{IJ} *)
  record["C0", "Lord's Gamma_mu = (1/2) g a_{mu IJ} gamma^{IJ} with a_{mu IJ} = -omega_{IJ mu}/(2g) equals -Omega_mu (gq's derivative is Lord's D_mu)",
   zeroQ[GamLord + Om]]];
record["C1", "[Omega_mu, gamma^K] = - omega^K_{J mu} gamma^J for an arbitrary antisymmetric omega (Dirac matrices covariantly constant)",
  zeroQ[Table[comm[Om[[m]], gam[[K]]] + Sum[om[[K, J, m]] gam[[J]], {J, 4}], {m, 4}, {K, 4}]]];

(* ---- the local transformations ---- *)
(* S_0: an exact element of the spinor group, S_LL(g) = diag(M(g~), M(g)) for an exact unit bi-quaternion g *)
qmul[{a0_, a1_, a2_, a3_}, {b0_, b1_, b2_, b3_}] := {a0 b0 - a1 b1 - a2 b2 - a3 b3, a0 b1 + a1 b0 + a2 b3 - a3 b2, a0 b2 - a1 b3 + a2 b0 + a3 b1, a0 b3 + a1 b2 - a2 b1 + a3 b0};
Mll[{y0_, y1_, y2_, y3_}] := y0 s0 - I (y1 s[[1]] + y2 s[[2]] + y3 s[[3]]);
unit1[z_, axis_] := Module[{v = {(1 - z^2)/(1 + z^2), 0, 0, 0}}, v[[axis + 1]] = 2 z/(1 + z^2); v];
g0 = Fold[qmul, {unit1[1/2 + I/3, 1], unit1[2/3 - I/4, 2], unit1[-1/3 + I/2, 3]}];
S0 = ArrayFlatten[{{Mll[Conjugate[g0]], 0}, {0, Mll[g0]}}];
gen = Table[Sum[If[I < J, rq[] gam[[I]] . gam[[J]]/2, 0], {I, 4}, {J, 4}], {m, 4}];        (* s_mu: real combinations of gamma^I gamma^J *)
SS = S0 . (id4 + Sum[X[[m]] gen[[m]], {m, 4}]);                                             (* S(x) to first order *)
SSi = (id4 - Sum[X[[m]] gen[[m]], {m, 4}]) . Inverse[S0];                                   (* its inverse to first order *)
Lam = Table[(1/4) Tr[SSi . gam[[I]] . SS . gamL[[J]]], {I, 4}, {J, 4}];                     (* Lam^I_J from S^-1 gamma^I S = Lam^I_J gamma^J *)
Lami = Table[(1/4) Tr[SS . gam[[I]] . SSi . gamL[[J]]], {I, 4}, {J, 4}];                    (* the Lorentz matrix of S^-1 *)
record["C2a", "S_0 is an exact element of the spinor group: S_0^-1 gamma^I S_0 = Lam^I_J gamma^J with Lam a Lorentz matrix",
  zeroQ[Table[at0[SSi] . gam[[I]] . at0[SS] - Sum[at0[Lam][[I, J]] gam[[J]], {J, 4}], {I, 4}]] &&
  zeroQ[Transpose[at0[Lam]] . eta . at0[Lam] - eta] && zeroQ[at0[Lam . Lami] - id4]];
(* omega'^I_{J mu} = Lam^I_K omega^K_{L mu} (Lam^-1)^L_J - (d_mu Lam^I_K)(Lam^-1)^K_J, evaluated at x = 0 *)
omP = Table[at0[Sum[Lam[[I, K]] om[[K, L, m]] Lami[[L, J]], {K, 4}, {L, 4}] - Sum[D[Lam[[I, K]], X[[m]]] Lami[[K, J]], {K, 4}]], {I, 4}, {J, 4}, {m, 4}];
omPL = Table[Sum[eta[[I, K]] omP[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}];
OmP = Table[(1/4) Sum[omPL[[I, J, m]] gam[[I]] . gam[[J]], {I, 4}, {J, 4}], {m, 4}];
record["C2", "omega' = Lam omega Lam^-1 - (d Lam) Lam^-1 is antisymmetric and gives Omega' = S Omega S^-1 - (d_mu S) S^-1",
  zeroQ[omPL + Transpose[omPL, {2, 1, 3}]] &&
  zeroQ[Table[OmP[[m]] - at0[SS . Om[[m]] . SSi - D[SS, X[[m]]] . SSi], {m, 4}]]];
(* U(x): U_0 exact in SU(2) (a Cayley transform) times a first-order SU(2) x U(1) factor *)
U0 = Module[{a = (1/2) s[[1]] - (2/3) s[[2]] + (1/4) s[[3]]}, (id2 + I a) . Inverse[id2 - I a]];
uGen = Table[I (Sum[rq[] s[[i]]/2, {i, 3}] + rq[] id2), {m, 4}];                            (* anti-Hermitian: i (theta.tau/2 + alpha) *)
UU = U0 . (id2 + Sum[X[[m]] uGen[[m]], {m, 4}]); UUi = (id2 - Sum[X[[m]] uGen[[m]], {m, 4}]) . Inverse[U0];
AP = Table[at0[UU . A[[m]] . UUi - I D[UU, X[[m]]] . UUi], {m, 4}];                           (* A'_mu at x = 0 *)
record["C3a", "U_0 is unitary with determinant 1, and A' = U A U^-1 - i (dU) U^-1 is Hermitian",
  zeroQ[ConjugateTranspose[U0] . U0 - id2] && Det[U0] == 1 && zeroQ[AP - (ConjugateTranspose /@ AP)]];
Module[{PsiP = kp[SS, UU] . Psi, lhs, rhs},
  lhs = Table[at0[D[PsiP, X[[m]]]] + kp[OmP[[m]], id2] . at0[PsiP] - I kp[id4, AP[[m]]] . at0[PsiP], {m, 4}];
  rhs = Table[kp[at0[SS], at0[UU]] . at0[DD[m, Psi]], {m, 4}];
  record["C3", "full covariance: DD'_mu Psi' = (S (x) U) DD_mu Psi under simultaneous local SL(2,C), SU(2)_I and U(1)_N", zeroQ[lhs - rhs]]];

(* ---- C4: the commutator ---- *)
Rm = Table[D[om[[I, J, n]], X[[m]]] - D[om[[I, J, m]], X[[n]]] + Sum[om[[I, K, m]] om[[K, J, n]] - om[[I, K, n]] om[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}];  (* R^I_{J mu nu} *)
RmL = Table[Sum[eta[[I, K]] Rm[[K, J, m, n]], {K, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}];                                                                         (* R_{IJ mu nu} *)
Ymn = Table[D[Y[[i, n]], X[[m]]] - D[Y[[i, m]], X[[n]]] + gI Sum[Signature[{i, k, l}] Y[[k, m]] Y[[l, n]], {k, 3}, {l, 3}], {i, 3}, {m, 4}, {n, 4}];
Bmn = Table[D[B[[n]], X[[m]]] - D[B[[m]], X[[n]]], {m, 4}, {n, 4}];
record["C4", "[DD_mu, DD_nu] Psi = ((1/4) R_{IJ mu nu} gamma^I gamma^J - i g_I Y^iota_{mu nu} T^iota - i g_N B_{mu nu}) Psi",
  zeroQ[Table[at0[DD[m, DD[n, Psi]] - DD[n, DD[m, Psi]]
      - (kp[(1/4) Sum[RmL[[I, J, m, n]] gam[[I]] . gam[[J]], {I, 4}, {J, 4}], id2]
         - I gI kp[id4, Sum[Ymn[[i, m, n]] s[[i]]/2, {i, 3}]] - I gN Bmn[[m, n]] id8) . Psi], {m, 4}, {n, 4}]]];

(* ---- C5: the algebraic identity for a tensor with the symmetries of a Riemann tensor ---- *)
Module[{sym, kn, Rt, scal, lhs},
  sym[] := Module[{m = Table[rq[], {4}, {4}]}, m + Transpose[m]];
  kn[h_, k_] := Table[h[[a, c]] k[[b, d]] + h[[b, d]] k[[a, c]] - h[[a, d]] k[[b, c]] - h[[b, c]] k[[a, d]], {a, 4}, {b, 4}, {c, 4}, {d, 4}];
  Rt = Sum[kn[sym[], sym[]], {5}];                              (* R_{abcd}: a sum of Kulkarni-Nomizu products, lower indices *)
  scal = Sum[eta[[a, c]] eta[[b, d]] Rt[[a, b, c, d]], {a, 4}, {b, 4}, {c, 4}, {d, 4}];
  lhs = Sum[Rt[[a, b, c, d]] gam[[a]] . gam[[b]] . gam[[c]] . gam[[d]], {a, 4}, {b, 4}, {c, 4}, {d, 4}];
  record["C5", "gamma^a gamma^b gamma^c gamma^d R_{abcd} = -2 R 1_4 for a random tensor with the symmetries of a Riemann tensor (R = eta^{ac} eta^{bd} R_{abcd})",
   zeroQ[Table[Rt[[a, b, c, d]] + Rt[[a, c, d, b]] + Rt[[a, d, b, c]], {a, 4}, {b, 4}, {c, 4}, {d, 4}]] && zeroQ[lhs + 2 scal id4] && scal =!= 0]];

(* ---- C6: the tetrad from the gauge fields of the translations ---- *)
Module[{Xc, bf, av, tet, tetOf, DX, eA, eB, XcP, bfP, tetP, tors, curlb, rhs},
  Xc = Table[poly[2], {I, 4}]; bf = Table[poly[2], {I, 4}, {m, 4}]; av = Table[poly[2], {I, 4}];        (* X^I, b^I_mu, a^I *)
  DX[v_] := Table[D[v[[I]], X[[m]]] + Sum[om[[I, J, m]] v[[J]], {J, 4}], {I, 4}, {m, 4}];                (* D_mu v^I *)
  tetOf[xv_, bv_] := DX[xv] + bv;
  tet = tetOf[Xc, bf];
  eA = tetOf[Xc + av, bf - DX[av]];                                                                     (* after a local translation *)
  (* after a local Lorentz transformation, evaluated at x = 0 with the transformed connection omP of check C2 *)
  XcP = Lam . Xc; bfP = Lam . bf;
  tetP = Table[at0[D[XcP[[I]], X[[m]]]] + Sum[omP[[I, J, m]] at0[XcP[[J]]], {J, 4}] + at0[bfP[[I, m]]], {I, 4}, {m, 4}];
  tors = Table[D[tet[[I, n]], X[[m]]] - D[tet[[I, m]], X[[n]]] + Sum[om[[I, J, m]] tet[[J, n]] - om[[I, J, n]] tet[[J, m]], {J, 4}], {I, 4}, {m, 4}, {n, 4}];
  curlb = Table[D[bf[[I, n]], X[[m]]] - D[bf[[I, m]], X[[n]]] + Sum[om[[I, J, m]] bf[[J, n]] - om[[I, J, n]] bf[[J, m]], {J, 4}], {I, 4}, {m, 4}, {n, 4}];
  rhs = Table[Sum[Rm[[I, J, m, n]] Xc[[J]], {J, 4}] + curlb[[I, m, n]], {I, 4}, {m, 4}, {n, 4}];
  record["C6", "tetrad e = D X + b: unchanged by local translations; e' = Lam e under local Lorentz transformations; its covariant curl (torsion) = R X + D b - D b",
   zeroQ[eA - tet] && zeroQ[tetP - at0[Lam] . at0[tet]] && zeroQ[tors - rhs]];
  (* ---- C8: the full covariant derivative with the gauge fields of SL(2,C) and of XXX (translations, compact group) ---- *)
  Module[{e0 = at0[tet], einv, einvA, einvP, PsiP = kp[SS, UU] . Psi, dPsi0, dPsiP0, frameD, frameDA, frameDP, lami0 = at0[Lami], su = kp[at0[SS], at0[UU]]},
   dPsi0 = Table[at0[DD[m, Psi]], {m, 4}];                                                             (* DD_mu Psi at x = 0 *)
   dPsiP0 = Table[at0[D[PsiP, X[[m]]]] + kp[OmP[[m]], id2] . at0[PsiP] - I kp[id4, AP[[m]]] . at0[PsiP], {m, 4}];   (* DD'_mu Psi' at x = 0 *)
   einv = Inverse[e0]; einvA = Inverse[at0[eA]]; einvP = Inverse[tetP];                                (* [[mu, I]] = e_I^mu *)
   frameD = Table[Sum[einv[[m, I]] dPsi0[[m]], {m, 4}], {I, 4}];                                       (* DD_I Psi *)
   frameDA = Table[Sum[einvA[[m, I]] dPsi0[[m]], {m, 4}], {I, 4}];                                     (* after a local translation *)
   frameDP = Table[Sum[einvP[[m, I]] dPsiP0[[m]], {m, 4}], {I, 4}];                                    (* after local Lorentz and compact transformations *)
   record["C8", "full derivative with all gauge fields, DD_I = e_I^mu DD_mu with e = D X + b: unchanged by local translations; DD'_I Psi' = (Lam^-1)^J_I (S (x) U) DD_J Psi; Dirac operator gamma^I DD'_I Psi' = (S (x) U) gamma^I DD_I Psi",
    Det[e0] =!= 0 && zeroQ[frameDA - frameD] &&
    zeroQ[Table[frameDP[[I]] - Sum[lami0[[J, I]] su . frameD[[J]], {J, 4}], {I, 4}]] &&
    zeroQ[Sum[kp[gam[[I]], id2] . frameDP[[I]], {I, 4}] - su . Sum[kp[gam[[I]], id2] . frameD[[I]], {I, 4}]]]]];

(* ---- C7: the gauge group as SL(2,C) x| XXX ---- *)
Module[{sig = Join[{s0}, s], lor, elem, slc, uni, m1, m2, a1, a2, u1, u2, g1, g2, nn, hh, conj, l1},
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
  record["C7", "gauge group: (1,a,U) is a normal subgroup (translations and compact group = the task's XXX); every element is uniquely (1,a,U)(M,0,1); SL(2,C) Lorentz-transforms the translations; SL(2,C) is not normal: G_gq = SL(2,C) x| XXX",
   zeroQ[Det[m1] - 1] && zeroQ[Det[m2] - 1] && zeroQ[ConjugateTranspose[u1] . u1 - s0] && zeroQ[ConjugateTranspose[u2] . u2 - s0] &&
   zeroQ[Im[l1]] && zeroQ[Transpose[l1] . eta . l1 - eta] &&                                           (* L(M) is a real Lorentz matrix *)
   zeroQ[g1 . g2 - elem[m1 . m2, l1 . a2 + a1, u1 . u2]] &&                                            (* the product law *)
   zeroQ[conj - elem[s0, l1 . a2, u1 . u2 . Inverse[u1]]] &&                                           (* (a): normal *)
   zeroQ[g1 - elem[s0, a1, u1] . elem[m1, {0, 0, 0, 0}, s0]] &&                                        (* (b): the factorization *)
   zeroQ[hh . elem[s0, a2, u2] . Inverse[hh] - elem[s0, l1 . a2, u2]] &&                               (* (c): the action *)
   zeroQ[elem[s0, a2, s0] . hh . Inverse[elem[s0, a2, s0]] - elem[m1, a2 - l1 . a2, s0]] &&            (* (d) *)
   ! zeroQ[a2 - l1 . a2]]];

Export["reports/gravity/coupling_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/gravity/coupling_wolfram.tsv"];
