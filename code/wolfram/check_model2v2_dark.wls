(* ::Package:: *)
(* Hard rule A4 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by
   the wolframscript of /Applications/WolframScript.app.  Start it ONLY with:
       code/scripts/wolfram_run.sh code/wolfram/check_model2v2_dark.wls
   Never start it with the bare command "wolframscript".  (No "#!" first line, so that it cannot be started as a
   command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_model2v2_dark.wls  --  PROJECT gq, second model, version 2 of the potential: the exact algebra behind the
   light axial mode, the symmetry that keeps the zeugon stable, and the formulas used for dark matter and dark
   energy.

   THE MODEL.  The dark spinor Psi has eight anticommuting components: two members (+) and (-), each a four-component
   Dirac field (Dirac index slower, member index faster).  Gauge group U(1)_V x U(1)_A, generators
   T_V = 1_4 (x) tau_3/2 and T_A = gammaCh (x) tau_3/2.  Bilinears of one member: S_pm = Psibar Pi_pm Psi,
   P_pm = Psibar i gammaCh Pi_pm Psi, with Pi_+ = 1_4 (x) diag(1,0), Pi_- = 1_4 (x) diag(0,1).  Potential (version 2):
       V2 = -G_1 [ S_+^2 + P_+^2 + S_-^2 + P_-^2 ] - 2 G_x [ S_+ S_- - P_+ P_- ].
   CONVENTIONS: chiral basis, gamma^0 = [[0,1],[1,0]] (2x2 blocks), gamma^j = [[0,sigma_j],[-sigma_j,0]],
   gammaCh = i g0 g1 g2 g3 = diag(-1,-1,1,1); alpha_j = gamma^0 gamma^j, beta = gamma^0; Psibar = Psi^dagger gamma^0;
   a bilinear Psibar M Psi is written by its matrix M.  Units of the momentum cutoff k_max = 1.

   CHECKS (each prints "verified" or "FAILS"; the table reports/model2v2/dark_wolfram.tsv records them)
     MD1  the potential as a quadratic form: V2 = -(1/2) X.K.X with X = (S+, P+, S-, P-) and
              K = [[2G1, 0, 2Gx, 0], [0, 2G1, 0, -2Gx], [2Gx, 0, 2G1, 0], [0, -2Gx, 0, 2G1]];
          for the mass fields Y = -m (Cos[f+], Sin[f+], Cos[f-], Sin[f-]) of the Hubbard-Stratonovich transformation
              (1/2) Y.K^-1.Y = m^2 (G1 - Gx Cos[f+ + f-]) / (2 (G1^2 - Gx^2));
          K commutes with the rotation of U(1)_A (the planes (S+,P+) and (S-,P-) turned by opposite angles) and,
          unless Gx = 0, not with that of U(1)_5 (both turned by the same angle); the mass term of a member,
          Y_S S + Y_P P = -m Psibar (Cos[f] + i gammaCh Sin[f]) Psi, is -m Psibar Exp[i f gammaCh] Psi; and the
          spectrum does not depend on the phase: Det[gamma.k - m Exp[i f gammaCh]] = (k^2 - m^2)^2.
     MD2  the chiral chemical potential: the one-particle Hamiltonian h = alpha.k + beta m - mu5 gammaCh has
              Det[E - h] = (E^2 - m^2 - (|k| + mu5)^2) (E^2 - m^2 - (|k| - mu5)^2)
          (k along the third axis and along (2,3,6)/7); and the substitution Psi = U chi, U = Exp[-i phi gammaCh/2]:
          Ubar.(m Exp[i phi gammaCh]).U = m, Ubar.gamma^mu.U = gamma^mu, Ubar.gamma^mu.dU/dphi = -(i/2) gamma^mu gammaCh
          (Ubar = gamma^0 U^dagger gamma^0), so that Psibar (i gamma.d - m Exp[i phi gammaCh]) Psi
          = chibar (i gamma.d - m) chi + (1/2)(d_mu phi) chibar gamma^mu gammaCh chi: a phase turning in time acts
          as the chiral chemical potential mu5 = (d phi/dt)/2.
     MD3  the integrals: chi5 = -d^2 Omega/d mu5^2 at mu5 = 0 for Omega(mu5) = -(1/(2 Pi^2)) Int_0^1 k^2
          [Sqrt[m^2 + (k + mu5)^2] + Sqrt[m^2 + (k - mu5)^2]] dk equals (m^2/Pi^2) (ArcSinh[1/m] - 1/Sqrt[1 + m^2])
          = 2 m^2 J(m); I'(m) = -m J(m) with I(m) = (Sqrt[1+m^2] - m^2 ArcSinh[1/m])/(4 Pi^2) and
          J(m) = (ArcSinh[1/m] - 1/Sqrt[1+m^2])/(2 Pi^2); Int_0^1 k^2 (Sqrt[k^2+m^2] - k) dk
          = ((2+m^2) Sqrt[1+m^2] - m^4 ArcSinh[1/m])/8 - 1/4; the derivative of
          E(m) = m^2/(2G) - (2/Pi^2) (that integral) is m (1/G - 4 I(m)) (the gap equation 1 = 4 G I(m)).
     MD4  the kinetic terms of the phases: (f^2/4)((d f+)^2 + (d f-)^2) = (f^2/8)((d Phi)^2 + (d Phi')^2) with
          Phi = f+ + f-, Phi' = f+ - f-; with the gauge field of U(1)_A, (f^2/4)((d f+ + gA A)^2 + (d f- - gA A)^2)
          contains (1/2) gA^2 f^2 A^2 (the zeugon mass M_A = gA f) and no term A d Phi (the axial mode is not
          absorbed); the second-order term of the potential: with u(Phi) = (G1 - Gx Cos[Phi])/(G1^2 - Gx^2),
          E_min(u) expanded to second order with dE/du = m^2/2 and d^2E/du^2 = m dm/du = -1/(4 J(m)) gives
          V(Phi) - V0 (1 - Cos[Phi]) = eps^2 Sin[Phi]^2/(8 G1^2 J(m)) + O(eps^3), V0 = Gx m^2/(2 G1^2), eps = Gx/G1.
     MD5  the symmetry CX = (charge conjugation) x (exchange of the members): with C = i gamma^2 gamma^0, the matrix
          facts C^T = -C, gamma^0 C^dagger gamma^0 = -C^-1 (gamma^0 is real here), C gamma^mu^T C^-1 = -gamma^mu, from
          which a bilinear Psibar M Psi turns under C into Psibar C M^T C^-1 Psi (for anticommuting fields), with the
          usual table (1 -> 1, i gammaCh -> i gammaCh, gamma^mu -> -gamma^mu, gamma^mu gammaCh -> +gamma^mu gammaCh);
          the exchange X acts on the member index by tau_1.  Then: the vector current Psibar gamma^mu T_V Psi is EVEN
          under CX, the axial current Psibar gamma^mu T_A Psi is ODD; S+ <-> S-, P+ <-> P-; V2 is invariant; the
          kinetic term is invariant (the matrix gamma^mu (x) 1 changes sign, and the integration by parts that moves
          the derivative back gives a second sign); the condensate S+ + S- is even; the light axial mode
          (direction P+ + P-) is even, the direction P+ - P- absorbed by the zeugon is odd.  Hence the gauge field of
          U(1)_V is even, the zeugon is odd, a kinetic mixing V_mu_nu A^mu_nu is odd and forbidden, and the zeugon
          cannot decay into any number of vector bosons of U(1)_V and axial modes (all even).
     MD6  dark matter from the axial mode swinging about its minimum (radiation era, H = 1/(2t)):
          phi(t) = phiI Gamma[5/4] (2/(m t))^(1/4) BesselJ[1/4, m t] solves phi'' + (3/(2t)) phi' + m^2 phi = 0 with
          phi -> phiI and phi' -> 0 at t -> 0; its energy density tends to m^2 phiI^2 Gamma[5/4]^2 (Sqrt[2]/Pi)
          (m t)^(-3/2) (proportional to a^-3, cold matter); and with t = a^2/(2 H0 Sqrt[OmegaRad]) the present
          fraction is OmegaA = (4 Gamma[5/4]^2/(3 Pi)) OmegaRad^(3/4) (m/H0)^(1/2) (phiI/Mbar)^2.
     MD7  dark radiation: a gas of massless vector bosons (two polarization states) at the temperature xi T_gamma
          adds DeltaNeff = (8/7)(11/4)^(4/3) xi^4 = 4.4032... xi^4 to the effective number of neutrino kinds
          (neutrino temperature (4/11)^(1/3) T_gamma).
   PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence model) for Patrick Lee Nash, Ph.D.,
   5 December 2026.  RUN: code/scripts/wolfram_run.sh code/wolfram/check_model2v2_dark.wls (from the folder of the
   repository; about one minute).
   =========================================================================== *)

results = {};
record[id_, what_, ok_] := Module[{v = If[TrueQ[ok], "verified", "FAILS"]},
   AppendTo[results, {id, what, v}]; Print[StringPadRight[id, 5], StringPadRight[v, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
(* zero for every m > 0.  The integrals come back with ArcCoth[Sqrt[1 + m^2]] (and the simplifier writes ArcSinh[1/m]
   as ArcCsch[m]); the simplifier does not identify the two by itself.  The lemma: ArcCoth[Sqrt[1 + m^2]] =
   ArcSinh[1/m] for m > 0, proven exactly by the vanishing derivative of the difference and its limit 0 at m ->
   Infinity.  With the lemma both are replaced by ArcSinh[1/m] and the expression is simplified.  (The first run of
   this program, 5 December 2026, not committed, simplified without the lemma and reported MD3 as failing although
   the two sides agree; the run that followed found which part failed, the integrals of chi5 and of the sea.) *)
lemmaArc = FullSimplify[D[ArcCoth[Sqrt[1 + mm^2]] - ArcSinh[1/mm], mm], mm > 0] === 0 &&
   Limit[ArcCoth[Sqrt[1 + mm^2]] - ArcSinh[1/mm], mm -> Infinity] === 0;
zeroP[x_] := lemmaArc && FullSimplify[x /. {ArcCoth[Sqrt[1 + mm^2]] -> ArcSinh[1/mm], ArcCsch[mm] -> ArcSinh[1/mm]}, mm > 0] === 0;
kp[a_, b_] := KroneckerProduct[a, b];
s0 = IdentityMatrix[2]; sg = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]}; z2 = ConstantArray[0, {2, 2}];
g0 = ArrayFlatten[{{z2, s0}, {s0, z2}}];
gs = Table[ArrayFlatten[{{z2, sg[[j]]}, {-sg[[j]], z2}}], {j, 3}];
gam = Prepend[gs, g0];
gCh = I g0 . gs[[1]] . gs[[2]] . gs[[3]];
i4 = IdentityMatrix[4];
al = Table[g0 . gs[[j]], {j, 3}]; be = g0;

(* MD1 *)
Module[{kk, xx, yy, v2, hs, rot, rA, r5, okQ, okHS, okA, ok5, okMass, okSpec},
  kk = {{2 g1, 0, 2 gx, 0}, {0, 2 g1, 0, -2 gx}, {2 gx, 0, 2 g1, 0}, {0, -2 gx, 0, 2 g1}};
  xx = {sp, pp, sm, pm};
  v2 = -g1 (sp^2 + pp^2 + sm^2 + pm^2) - 2 gx (sp sm - pp pm);
  okQ = Expand[-xx . kk . xx/2 - v2] === 0;
  yy = -mm {Cos[fp], Sin[fp], Cos[fm], Sin[fm]};
  hs = yy . Inverse[kk] . yy/2;
  okHS = Simplify[TrigReduce[Together[hs - mm^2 (g1 - gx Cos[fp + fm])/(2 (g1^2 - gx^2))]]] === 0;
  rot[a_] := {{Cos[a], Sin[a]}, {-Sin[a], Cos[a]}};
  rA = ArrayFlatten[{{rot[a], z2}, {z2, rot[-a]}}];
  r5 = ArrayFlatten[{{rot[a], z2}, {z2, rot[a]}}];
  okA = zeroQ[rA . kk - kk . rA];
  ok5 = (! zeroQ[r5 . kk - kk . r5]) && zeroQ[(r5 . kk - kk . r5) /. gx -> 0];
  okMass = zeroQ[MatrixExp[I fp gCh] - (Cos[fp] i4 + I Sin[fp] gCh)];
  okSpec = zeroQ[Det[k0 g0 - k1 gs[[1]] - k2 gs[[2]] - k3 gs[[3]] - mm MatrixExp[I fp gCh]] - (k0^2 - k1^2 - k2^2 - k3^2 - mm^2)^2];
  record["MD1", "V2 = -(1/2) X.K.X; (1/2) Y.K^-1.Y = m^2 (G1 - Gx Cos[f+ + f-])/(2 (G1^2 - Gx^2)); K commutes with U(1)_A, not with U(1)_5 unless Gx = 0; mass term -m Psibar Exp[i f gCh] Psi; spectrum independent of the phase",
   okQ && okHS && okA && ok5 && okMass && okSpec]];

(* MD2 *)
Module[{h1, h2, kvec, u, ubar, okZ, okG, okSub},
  h1 = kq al[[3]] + mm be - mu gCh;
  okZ = zeroQ[Det[ee i4 - h1] - (ee^2 - mm^2 - (kq + mu)^2) (ee^2 - mm^2 - (kq - mu)^2)];
  kvec = kq {2, 3, 6}/7;
  h2 = Sum[kvec[[j]] al[[j]], {j, 3}] + mm be - mu gCh;
  okG = zeroQ[Det[ee i4 - h2] - (ee^2 - mm^2 - (kq + mu)^2) (ee^2 - mm^2 - (kq - mu)^2)];
  u = MatrixExp[-I ph gCh/2];
  ubar = g0 . ConjugateTranspose[u] . g0;
  okSub = zeroQ[ComplexExpand[ubar . (mm MatrixExp[I ph gCh]) . u] - mm i4] &&
    And @@ Table[zeroQ[ComplexExpand[ubar . gam[[n]] . u] - gam[[n]]], {n, 4}] &&
    And @@ Table[zeroQ[ComplexExpand[ubar . gam[[n]] . D[u, ph]] - (-I/2) gam[[n]] . gCh], {n, 4}];
  record["MD2", "h = alpha.k + beta m - mu5 gCh: Det[E - h] = (E^2 - m^2 - (|k| + mu5)^2)(E^2 - m^2 - (|k| - mu5)^2) (two directions of k); Psi = Exp[-i phi gCh/2] chi removes the phase and gives (1/2)(d phi) chibar gamma gCh chi",
   okZ && okG && okSub]];

(* MD3 *)
Module[{integrand, chiInt, iI, jJ, seaInt, okChi, okI, okSea, okGap},
  integrand = -D[-(1/(2 Pi^2)) k^2 (Sqrt[mm^2 + (k + mu)^2] + Sqrt[mm^2 + (k - mu)^2]), {mu, 2}] /. mu -> 0;
  chiInt = Integrate[integrand, {k, 0, 1}, Assumptions -> mm > 0];
  okChi = zeroP[chiInt - (mm^2/Pi^2) (ArcSinh[1/mm] - 1/Sqrt[1 + mm^2])];
  iI[m_] := (Sqrt[1 + m^2] - m^2 ArcSinh[1/m])/(4 Pi^2);
  jJ[m_] := (ArcSinh[1/m] - 1/Sqrt[1 + m^2])/(2 Pi^2);
  okI = zeroP[D[iI[mm], mm] + mm jJ[mm]];
  seaInt = Integrate[k^2 (Sqrt[k^2 + mm^2] - k), {k, 0, 1}, Assumptions -> mm > 0];
  okSea = zeroP[seaInt - (((2 + mm^2) Sqrt[1 + mm^2] - mm^4 ArcSinh[1/mm])/8 - 1/4)];
  okGap = zeroP[D[mm^2/(2 gg) - (2/Pi^2) (((2 + mm^2) Sqrt[1 + mm^2] - mm^4 ArcSinh[1/mm])/8 - 1/4), mm] - mm (1/gg - 4 iI[mm])];
  Print["      chi5 integral as returned: ", InputForm[FullSimplify[chiInt, mm > 0]]];
  record["MD3", "chi5 = (m^2/Pi^2)(ArcSinh[1/m] - 1/Sqrt[1+m^2]) = 2 m^2 J(m); I'(m) = -m J(m); the sea integral in closed form; dE/dm = m (1/G - 4 I(m))",
   okChi && okI && okSea && okGap]];

(* MD4 *)
Module[{lk, lkA, okKin, okMass, okNoMix, eu, uPhi, e2, dev, okSecond},
  lk = (ff^2/4) (dp^2 + dm^2) /. {dp -> (dPhi + dPhiP)/2, dm -> (dPhi - dPhiP)/2};
  okKin = Expand[lk - (ff^2/8) (dPhi^2 + dPhiP^2)] === 0;
  lkA = Expand[(ff^2/4) ((dp + gA aA)^2 + (dm - gA aA)^2) /. {dp -> (dPhi + dPhiP)/2, dm -> (dPhi - dPhiP)/2}];
  okMass = Expand[Coefficient[lkA, aA, 2] - gA^2 ff^2/2] === 0;
  okNoMix = Expand[Coefficient[Coefficient[lkA, aA, 1], dPhi, 1]] === 0;
  (* second order: E_min(u) = E0 + (m^2/2)(u - u0) + (1/2)(m dm/du)(u - u0)^2, dm/du = -1/(4 m J) *)
  uPhi = (g1 - eps g1 Cos[ph])/(g1^2 - eps^2 g1^2);
  eu[u_] := (mm^2/2) (u - 1/g1) + (1/2) (mm (-1/(4 mm jj))) (u - 1/g1)^2;
  e2 = Normal[Series[eu[uPhi] - eu[uPhi /. ph -> 0], {eps, 0, 2}]];
  dev = Simplify[e2 - (eps g1) mm^2/(2 g1^2) (1 - Cos[ph])];
  okSecond = Simplify[dev - eps^2 Sin[ph]^2/(8 g1^2 jj)] === 0;
  record["MD4", "(f^2/4)(df+^2 + df-^2) = (f^2/8)(dPhi^2 + dPhi'^2); the zeugon mass term (1/2) gA^2 f^2 A^2 and no mixing of A with dPhi; second-order term of V(Phi): eps^2 Sin[Phi]^2/(8 G1^2 J)",
   okKin && okMass && okNoMix && okSecond]];

(* MD5 *)
Module[{cc, cinv, okC, conjM, xM, cx, t1 = sg[[1]], t3 = sg[[3]], okTable, jV, jA, p2, m2, sP, sM, pP, pM, okCur, okSP, v2, okV2, okVac, okModes, okKin},
  cc = I gs[[2]] . g0;
  cinv = Inverse[cc];
  okC = zeroQ[Transpose[cc] + cc] && zeroQ[Conjugate[g0] - g0] && zeroQ[g0 . ConjugateTranspose[cc] . g0 + cinv] &&
    And @@ Table[zeroQ[cc . Transpose[gam[[n]]] . cinv + gam[[n]]], {n, 4}];
  okTable = zeroQ[cc . Transpose[i4] . cinv - i4] && zeroQ[cc . Transpose[I gCh] . cinv - I gCh] &&
    And @@ Table[zeroQ[cc . Transpose[gam[[n]] . gCh] . cinv - gam[[n]] . gCh], {n, 4}];
  conjM[m8_] := kp[cc, s0] . Transpose[m8] . kp[cinv, s0];
  xM[m8_] := kp[i4, t1] . m8 . kp[i4, t1];
  cx[m8_] := xM[conjM[m8]];
  jV = Table[kp[gam[[n]], t3/2], {n, 4}];
  jA = Table[kp[gam[[n]] . gCh, t3/2], {n, 4}];
  p2 = {{1, 0}, {0, 0}}; m2 = {{0, 0}, {0, 1}};
  sP = kp[i4, p2]; sM = kp[i4, m2]; pP = kp[I gCh, p2]; pM = kp[I gCh, m2];
  okCur = And @@ Table[zeroQ[cx[jV[[n]]] - jV[[n]]] && zeroQ[cx[jA[[n]]] + jA[[n]]], {n, 4}];
  okSP = zeroQ[cx[sP] - sM] && zeroQ[cx[sM] - sP] && zeroQ[cx[pP] - pM] && zeroQ[cx[pM] - pP];
  v2 = -g1 (u1^2 + u2^2 + u3^2 + u4^2) - 2 gx (u1 u3 - u2 u4);
  okV2 = Expand[(v2 /. {u1 -> u3, u3 -> u1, u2 -> u4, u4 -> u2}) - v2] === 0;
  okVac = zeroQ[cx[sP + sM] - (sP + sM)];
  okModes = zeroQ[cx[pP + pM] - (pP + pM)] && zeroQ[cx[pP - pM] + (pP - pM)];
  okKin = And @@ Table[zeroQ[cx[kp[gam[[n]], s0]] + kp[gam[[n]], s0]], {n, 4}];
  record["MD5", "CX: C^T = -C, g0 C^dagger g0 = -C^-1, C gamma^T C^-1 = -gamma, the table of C; vector current even, axial current odd; S+ <-> S-, P+ <-> P-; V2 invariant; kinetic matrix odd (even after the integration by parts); condensate even; axial mode even; absorbed direction odd",
   okC && okTable && okCur && okSP && okV2 && okVac && okModes && okKin]];

(* MD6 *)
Module[{phi, x, okEq, okInit, okDer, lead, okAsym, en, okOmega, rho, tOfA, omegaA},
  phi[x_] := phiI Gamma[5/4] (2/x)^(1/4) BesselJ[1/4, x];
  okEq = FullSimplify[D[phi[x], {x, 2}] + 3/(2 x) D[phi[x], x] + phi[x], x > 0] === 0;
  okInit = FullSimplify[Limit[phi[x], x -> 0, Direction -> "FromAbove"] - phiI] === 0 &&
    FullSimplify[Limit[D[phi[x], x], x -> 0, Direction -> "FromAbove"]] === 0;
  okDer = FullSimplify[D[x^(-1/4) BesselJ[1/4, x], x] + x^(-1/4) BesselJ[5/4, x], x > 0] === 0;
  (* energy density in units m = 1: (1/2)(phi'^2 + phi^2) = (1/2) phiI^2 Gamma[5/4]^2 Sqrt[2] x^(-1/2) (J_{5/4}^2 + J_{1/4}^2) *)
  en = (1/2) phiI^2 Gamma[5/4]^2 Sqrt[2] x^(-1/2) (BesselJ[5/4, x]^2 + BesselJ[1/4, x]^2);
  okAsym = FullSimplify[(D[phi[x], x]^2 + phi[x]^2)/2 - en, x > 0] === 0;
  lead = Simplify[Normal[Series[x (BesselJ[1/4, x]^2 + BesselJ[5/4, x]^2), {x, Infinity, 0}]]];
  Print["      leading term of x (J_{1/4}^2 + J_{5/4}^2) at large x: ", InputForm[lead]];
  (* the series contains the leading constant and a term (oscillating) / x; its limit is the constant.  (The first
     run, not committed, compared the series itself with 2/Pi and compared the limit at t -> 0 with phiI without
     simplifying Gamma[1/4]/(4 Gamma[5/4]) = 1; both comparisons failed for these reasons of form, not of content.) *)
  okAsym = okAsym && FullSimplify[Limit[lead, x -> Infinity] - 2/Pi] === 0 &&
    Abs[N[10^6 (BesselJ[1/4, 10^6]^2 + BesselJ[5/4, 10^6]^2) - 2/Pi, 30]] < 10^-5;
  (* late energy density with the mass m restored: m^2 phiI^2 Gamma[5/4]^2 (Sqrt[2]/Pi) (m t)^(-3/2) *)
  rho[t_] := mA^2 phiI^2 Gamma[5/4]^2 (Sqrt[2]/Pi) (mA t)^(-3/2);
  tOfA[a_] := a^2/(2 h0 Sqrt[oR]);
  omegaA = Simplify[rho[tOfA[1]]/(3 h0^2 mb^2), {mA > 0, h0 > 0, oR > 0, mb > 0}];
  okOmega = Simplify[omegaA - (4 Gamma[5/4]^2/(3 Pi)) oR^(3/4) (mA/h0)^(1/2) (phiI/mb)^2, {mA > 0, h0 > 0, oR > 0, mb > 0, phiI > 0}] === 0 &&
    Simplify[rho[tOfA[aa]] aa^3 - rho[tOfA[1]], {mA > 0, h0 > 0, oR > 0, aa > 0}] === 0;
  record["MD6", "radiation era: phi = phiI Gamma[5/4](2/(m t))^(1/4) J_{1/4}(m t) solves the equation, starts at rest at phiI; energy density -> m^2 phiI^2 Gamma[5/4]^2 (Sqrt[2]/Pi)(m t)^(-3/2), proportional to a^-3; OmegaA = (4 Gamma[5/4]^2/(3 Pi)) OmegaRad^(3/4)(m/H0)^(1/2)(phiI/Mbar)^2",
   okEq && okInit && okDer && okAsym && okOmega]];

(* MD7 *)
Module[{rhoV, rhoNu, dn},
  rhoV = 2 (Pi^2/30) (xi tg)^4;
  rhoNu = (7/8) 2 (Pi^2/30) ((4/11)^(1/3) tg)^4;
  dn = Simplify[rhoV/rhoNu];
  Print["      DeltaNeff / xi^4 = ", InputForm[dn/xi^4], " = ", N[dn/xi^4, 12]];
  record["MD7", "DeltaNeff = (8/7)(11/4)^(4/3) xi^4 = 4.4032 xi^4 for a massless vector boson at the temperature xi T_gamma",
   Simplify[dn - (8/7) (11/4)^(4/3) xi^4] === 0 && Abs[N[(8/7) (11/4)^(4/3)] - 4.4032] < 10^-4]];

Quiet[CreateDirectory["reports/model2v2"]];
Export["reports/model2v2/dark_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print[If[AllTrue[results, #[[3]] === "verified" &], "ALL CHECKS VERIFIED", "SOME CHECKS FAIL"]];
