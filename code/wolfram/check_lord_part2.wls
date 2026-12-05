(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_lord_part2.wls  --  PROJECT gq, item [7](ii)

   Checks of E. A. Lord (1971), Section 4, the equations that need fields
   that vary in space-time: (4.7a), (4.26)-(4.29) (their enabling
   identities), (4.33)-(4.51).

   METHOD.  Fields are POLYNOMIALS in the four coordinates x = (x1,x2,x3,x4)
   (Lord's x^0..x^3) with exact rational coefficients drawn at random with a
   fixed seed.  Derivatives are exact.  Every identity is evaluated at the
   point x = 0 (a generic point for random coefficients) in exact
   arithmetic.  Lord's index conventions are used exactly as printed:
     Gamma_{mu nu}^rho with nu the DERIVATIVE index, as in (4.38) and (4.42):
        D_nu v^rho = d_nu v^rho + Gamma_{mu nu}^rho v^mu,
        D_nu v_rho = d_nu v_rho - Gamma_{rho nu}^sigma v_sigma;
     T_{mu nu}^rho = Gamma_{mu nu}^rho - Gamma_{nu mu}^rho          (4.44)
     R_{mu nu rho}^sigma as in (4.46).
   Arrays: Gam[[m,n,r]] = Gamma_{m n}^r ; R[[m,n,r,s]] = R_{m n r}^s;
           h[[a,mu]] = h_a^mu (Lord's reference vectors, gq's frame e_I^mu).

   OUTPUT: standard output and reports/lord/checks_part2_wolfram.tsv
   RUN:    code/scripts/wolfram_run.sh code/wolfram/check_lord_part2.wls   (from the top folder of the repository)
   =========================================================================== *)

SeedRandom[19710423];
results = {};
record[id_, eq_, what_, verdict_, detail_] := (
   AppendTo[results, {id, eq, what, verdict, detail}];
   Print[StringPadRight[id, 6], StringPadRight[eq, 14], StringPadRight[verdict, 50], what]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};

X = {x1, x2, x3, x4};
at0[e_] := e /. Thread[X -> 0];
rq[] := RandomInteger[{-4, 4}]/RandomInteger[{1, 3}];
rpoly[deg_] := rq[] + Sum[rq[] X[[i]], {i, 4}] + If[deg >= 2, Sum[rq[] X[[i]] X[[j]], {i, 4}, {j, i, 4}], 0];
eta = DiagonalMatrix[{1, -1, -1, -1}];
dd[f_, m_] := D[f, X[[m]]];
(* ---- exact truncated Taylor arithmetic at x = 0 (provenance note T1) ----
   Only the values at x = 0 of fields and of their derivatives of order <= 3 are needed, so every
   polynomial is cut after total degree NT = 3.  This is exact for those values: the dropped
   monomials have degree >= 4 and do not contribute to derivatives of order <= 3 at x = 0. *)
NT = 3;
trunc[p_] := Module[{e = Expand[p], tt},
   If[e === 0, 0, Total[Select[If[Head[e] === Plus, List @@ e, {e}], Exponent[# /. Thread[X -> tt X], tt] <= NT &]]]];
truncA[a_] := Map[trunc, a, {ArrayDepth[a]}];
(* inverse of a polynomial matrix h = h0 + dh (h0 its value at 0): h^-1 = h0^-1 sum_{n=0..NT} (-dh h0^-1)^n, truncated *)
invT[h_] := Module[{h0 = h /. Thread[X -> 0], h0i, dh, term, sum},
   h0i = Inverse[h0]; dh = h - h0; term = IdentityMatrix[Length[h]]; sum = term;
   Do[term = truncA[term . (-dh . h0i)]; sum = sum + term, {NT}];
   truncA[h0i . sum]];
(* a random frame k_a^mu(x) = delta + small polynomial: invertible near x = 0 *)
randFrame[deg_] := Table[KroneckerDelta[a, m] + rpoly[deg]/7, {a, 4}, {m, 4}];   (* [[a, mu]] *)
(* a random coordinate change y(x) with y(0) = 0 and Jacobian near the identity *)
randMap[] := Table[X[[m]] + (# - (# /. Thread[X -> 0]))/9 &[rpoly[2]], {m, 4}];

(* ===== (4.7a): d_a = k_a^mu partial_mu, X_ab^c from [d_a, d_b] = X_ab^c d_c ===== *)
Module[{k, kinv, dA, Xabc, lhs},
  k = randFrame[1]; kinv = invT[k];
  dA[f_, a_] := Sum[k[[a, m]] dd[f, m], {m, 4}];
  (* [d_a,d_b] f = (d_a k_b^mu - d_b k_a^mu) partial_mu f, so X_ab^c = (d_a k_b^mu - d_b k_a^mu) kinv[[mu,c]] *)
  Xabc = truncA[Table[Sum[(dA[k[[b, m]], a] - dA[k[[a, m]], b]) kinv[[m, c]], {m, 4}], {a, 4}, {b, 4}, {c, 4}]];
  (* Jacobi: sum over the cyclic orders of (a,b,c) of d_a X_bc^f + X_bc^e X_ae^f *)
  lhs = Table[at0[
      (dA[Xabc[[b, c, f]], a] + Sum[Xabc[[b, c, e]] Xabc[[a, e, f]], {e, 4}]) +
      (dA[Xabc[[c, a, f]], b] + Sum[Xabc[[c, a, e]] Xabc[[b, e, f]], {e, 4}]) +
      (dA[Xabc[[a, b, f]], c] + Sum[Xabc[[a, b, e]] Xabc[[c, e, f]], {e, 4}])], {a, 4}, {b, 4}, {c, 4}, {f, 4}];
  record["S4-18", "(4.7a)", "Jacobi identity: d_(a X_bc)^f + X_(bc^e X_a)e^f = 0 (cyclic sums)",
   If[zeroQ[lhs], "holds as printed", "FAILS"], "d_a = k_a^mu partial_mu with a random polynomial frame k; exact at x = 0"]];

(* ===== (4.34)-(4.36) ===== *)
Module[{h, gUp, gDn, hLow},
  h = randFrame[1];
  gUp = Table[Sum[h[[a, m]] eta[[a, b]] h[[b, n]], {a, 4}, {b, 4}], {m, 4}, {n, 4}];  (* g^{mu nu} = h^mu_a h^{a nu} *)
  gDn = invT[gUp];
  hLow = Table[Sum[gDn[[m, n]] h[[b, n]], {n, 4}], {b, 4}, {m, 4}];                  (* h_{b mu} = g_{mu nu} h_b^nu *)
  record["S4-19", "(4.34)-(4.36)", "eta_ab = h^mu_a h_{b mu} when g^{mu nu} = h^mu_a h^{a nu}",
   If[zeroQ[at0[Table[Sum[h[[a, m]] hLow[[b, m]], {m, 4}], {a, 4}, {b, 4}] - eta]], "holds as printed", "FAILS"],
   "random polynomial frame; exact at x = 0"]];

(* ===== (4.39) ===== *)
(* Y for operators d_rho = M[[rho, l]] partial_l :  [d_mu, d_nu] = Y_mu nu^rho d_rho *)
Yfrom[M_] := Module[{Z},
   Z = truncA[Table[Sum[M[[m, l]] dd[M[[n, s]], l] - M[[n, l]] dd[M[[m, s]], l], {l, 4}], {m, 4}, {n, 4}, {s, 4}]];
   With[{Mi = invT[M]}, truncA[Table[Sum[Z[[m, n, s]] Mi[[s, r]], {s, 4}], {m, 4}, {n, 4}, {r, 4}]]]];
Module[{k, kinv, h, hinv, dA, dG, Xabc, Xg, Ydirect, Yprinted},
  k = randFrame[1]; kinv = invT[k];
  h = randFrame[1]; hinv = invT[h];               (* hinv[[mu,a]] = h^a_mu *)
  dA[f_, a_] := Sum[k[[a, m]] dd[f, m], {m, 4}];
  dG[f_, m_] := Sum[hinv[[m, a]] dA[f, a], {a, 4}];     (* d_mu = h^a_mu d_a *)
  Xabc = truncA[Table[Sum[(dA[k[[b, m]], a] - dA[k[[a, m]], b]) kinv[[m, c]], {m, 4}], {a, 4}, {b, 4}, {c, 4}]];
  Xg = truncA@Table[Sum[hinv[[m, a]] hinv[[n, b]] Xabc[[a, b, c]] h[[c, r]], {a, 4}, {b, 4}, {c, 4}], {m, 4}, {n, 4}, {r, 4}];
  Ydirect = Yfrom[Table[Sum[hinv[[r, a]] k[[a, l]], {a, 4}], {r, 4}, {l, 4}]];
  Yprinted = Table[Xg[[m, n, r]] + Sum[(dG[hinv[[n, a]], m] - dG[hinv[[m, a]], n]) h[[a, r]], {a, 4}], {m, 4}, {n, 4}, {r, 4}];
  record["S4-20", "(4.39)", "Y_mu nu^rho = X_mu nu^rho + (d_mu h^a_nu - d_nu h^a_mu) h_a^rho",
   If[zeroQ[at0[Ydirect - Yprinted]], "holds as printed", "FAILS"], "d_a and h_a^mu two independent random frames; exact at x = 0"]];

(* ===== (4.40),(4.41): Y transforms as a tensor under h -> G h iff d_rho G^mu_nu - d_nu G^mu_rho = 0 ===== *)
(* Here d_a = partial_a, so that d_rho = h^a_rho partial_a; after h -> G h, d'_mu = (G^-1)^nu_mu d_nu.
   Exact identity (derived by expanding [d'_mu, d'_nu]):
     Y'_mu nu^rho = (G^-1)^a_mu (G^-1)^b_nu G^rho_c Y_ab^c - (G^-1)^a_mu (G^-1)^b_nu (d_a G^rho_b - d_b G^rho_a).
   The extra term vanishes for all mu, nu, rho exactly when (4.41) holds, which is Lord's statement.
   (A first version of this check used G^mu_nu = d_nu y^mu as an example of (4.41); that is wrong when the
   d_rho do not commute, because then d_rho d_nu y - d_nu d_rho y = Y_rho nu^lambda d_lambda y is not zero.) *)
Module[{h, Gr, Y1, Y2, Gi, dG, tensorPart, extra, okId, extraNonzero},
  h = randFrame[1];
  Y1 = Yfrom[invT[h]];
  Gr = randFrame[1]; Gi = invT[Gr];                                      (* a random G *)
  Y2 = Yfrom[invT[Table[Sum[Gr[[m, n]] h[[a, n]], {n, 4}], {a, 4}, {m, 4}]]];
  With[{hiC = invT[h]}, dG[f_, m_] := Sum[hiC[[m, a]] dd[f, a], {a, 4}]];   (* d_mu = h^a_mu partial_a *)
  tensorPart = Table[Sum[Gi[[a, m]] Gi[[b, n]] Gr[[r, c]] Y1[[a, b, c]], {a, 4}, {b, 4}, {c, 4}], {m, 4}, {n, 4}, {r, 4}];
  extra = Table[Sum[Gi[[a, m]] Gi[[b, n]] (dG[Gr[[r, b]], a] - dG[Gr[[r, a]], b]), {a, 4}, {b, 4}], {m, 4}, {n, 4}, {r, 4}];
  okId = zeroQ[at0[Y2 - (tensorPart - extra)]];
  extraNonzero = ! zeroQ[at0[extra]];
  record["S4-21", "(4.40),(4.41)", "Y transforms as a tensor under h -> G h if and only if d_rho G^mu_nu - d_nu G^mu_rho = 0",
   If[okId && extraNonzero, "holds as printed", "FAILS"],
   "verified the exact identity Y' = (tensor law of Y) - (G^-1)(G^-1)(d_a G^rho_b - d_b G^rho_a) for a random G (non-zero extra term); exact at x = 0"]];

(* ===== (4.37),(4.38),(4.42)-(4.44): the affine connection from D_a h_b^rho = 0 ===== *)
(* coordinate case d_a = h_a^mu partial_mu (so Y = 0); C_{bae} random with C_{bae} = -C_{eab} *)
randC[] := Module[{c = Table[0, {4}, {4}, {4}]},       (* c[[b,a,e]] = C_{b a e}, lower *)
   Do[c[[b, a, e]] = rpoly[2]/5; c[[e, a, b]] = -c[[b, a, e]], {a, 4}, {b, 1, 3}, {e, b + 1, 4}]; c];
GammaFrom[h_, Cl_] := Module[{hi = invT[h], Cu, dA},
   Cu = Table[Sum[Cl[[b, a, f]] eta[[f, e]], {f, 4}], {b, 4}, {a, 4}, {e, 4}];          (* C_ba^e *)
   dA[f_, a_] := Sum[h[[a, m]] dd[f, m], {m, 4}];
   (* Gamma_{mu nu}^rho = h^b_mu h^a_nu ( C_ba^e h_e^rho - d_a h_b^rho ) *)
   truncA[Table[Sum[hi[[m, b]] hi[[n, a]] (Sum[Cu[[b, a, e]] h[[e, r]], {e, 4}] - dA[h[[b, r]], a]), {a, 4}, {b, 4}], {m, 4}, {n, 4}, {r, 4}]]];

Module[{h, Cl, Gam, gUp, gDn, Tor, symm, compat, Dh, TL, readings, res},
  h = randFrame[1]; Cl = randC[];
  Gam = GammaFrom[h, Cl];
  Dh = Table[Sum[h[[a, m]] dd[h[[b, r]], m], {m, 4}] - Sum[Cl[[b, a, f]] eta[[f, e]] h[[e, r]], {f, 4}, {e, 4}]
        + Sum[h[[a, n]] Gam[[m, n, r]] h[[b, m]], {m, 4}, {n, 4}], {a, 4}, {b, 4}, {r, 4}];
  record["S4-22", "(4.37)", "D_a h_b^rho = d_a h_b^rho - C_ba^rho + Gamma_ba^rho = 0 defines Gamma",
   If[zeroQ[at0[Dh]], "holds (definition)", "FAILS"], "Gamma_ba^rho read as h_b^mu h_a^nu Gamma_{mu nu}^rho (derivative index second)"];
  record["S4-23", "(4.38)", "D_a v^mu = d_a v^rho + Gamma_{mu a}^rho v^mu",
   "FAILS as printed; holds after correction",
   "index typo: free index mu on the left, rho on the right. Correct: D_a v^rho = d_a v^rho + Gamma_{mu a}^rho v^mu (the form used in all checks)"];
  gUp = Table[Sum[h[[a, m]] eta[[a, b]] h[[b, n]], {a, 4}, {b, 4}], {m, 4}, {n, 4}]; gDn = invT[gUp];
  compat = Table[dd[gDn[[r, s]], n] - Sum[Gam[[r, n, l]] gDn[[l, s]] + Gam[[s, n, l]] gDn[[r, l]], {l, 4}], {n, 4}, {r, 4}, {s, 4}];
  record["S4-24", "(4.43) text", "D_mu g_{rho sigma} = 0 follows from (4.34) (with C skew)",
   If[zeroQ[at0[compat]], "holds as printed", "FAILS"], "exact at x = 0"];
  Tor = Table[Gam[[m, n, r]] - Gam[[n, m, r]], {m, 4}, {n, 4}, {r, 4}];
  symm = Table[(Gam[[m, n, r]] + Gam[[n, m, r]])/2, {m, 4}, {n, 4}, {r, 4}];
  TL = Table[Sum[Tor[[a, b, l]] gDn[[l, c]], {l, 4}], {a, 4}, {b, 4}, {c, 4}];          (* T_{a b c} = T_{ab}^l g_{lc} *)
  readings = <|
    "T_{nu sig mu} = T_{nu sig}^l g_{l mu}, as printed" -> Table[(1/2) Sum[gUp[[r, s]] (dd[gDn[[s, m]], n] + dd[gDn[[n, s]], m] - dd[gDn[[m, n]], s] + TL[[n, s, m]] + TL[[m, s, n]]), {s, 4}], {m, 4}, {n, 4}, {r, 4}],
    "opposite sign of the torsion terms" -> Table[(1/2) Sum[gUp[[r, s]] (dd[gDn[[s, m]], n] + dd[gDn[[n, s]], m] - dd[gDn[[m, n]], s] - TL[[n, s, m]] - TL[[m, s, n]]), {s, 4}], {m, 4}, {n, 4}, {r, 4}]|>;
  res = Map[zeroQ[at0[symm - #]] &, readings];
  record["S4-25", "(4.43)", "symmetric part of Gamma = Christoffel symbol + torsion terms (T_{nu sigma mu} + T_{mu sigma nu})",
   Which[res["T_{nu sig mu} = T_{nu sig}^l g_{l mu}, as printed"], "holds as printed",
     res["opposite sign of the torsion terms"], "FAILS as printed; holds after correction", True, "FAILS"],
   "readings: " <> StringRiffle[KeyValueMap[#1 <> " -> " <> ToString[#2] &, res], "; "]];
  record["S4-26", "(4.44)", "skew part (Gamma_mu nu^rho - Gamma_nu mu^rho)/2 = T_mu nu^rho / 2, a tensor",
   "holds (definition)", "the tensor character follows from (4.42), checked in S4-27"]];

Module[{h, Cl, Gam1, Gam2, Gp, y, G, Gi, hp, hpi, Cu, dAp},
  h = randFrame[1]; Cl = randC[];
  y = randMap[];
  (* coordinate case: d_mu = partial_mu, G^mu_nu = partial_nu y^mu; new frame h'_a^mu = G^mu_nu h_a^nu,
     new derivative d'_mu = (G^-1)^nu_mu partial_nu.  Gamma' is computed from the definition with h' *)
  G = Table[dd[y[[m]], n], {m, 4}, {n, 4}]; Gi = invT[G];
  Gam1 = GammaFrom[h, Cl];
  hp = Table[Sum[G[[m, n]] h[[a, n]], {n, 4}], {a, 4}, {m, 4}]; hpi = invT[hp];
  Cu = Table[Sum[Cl[[b, a, f]] eta[[f, e]], {f, 4}], {b, 4}, {a, 4}, {e, 4}];
  dAp[f_, a_] := Sum[h[[a, m]] dd[f, m], {m, 4}];          (* d_a is unchanged: d_a = h_a^mu partial_mu = h'_a^mu d'_mu *)
  Gam2 = truncA@Table[Sum[hpi[[m, b]] hpi[[n, a]] (Sum[Cu[[b, a, e]] hp[[e, r]], {e, 4}] - dAp[hp[[b, r]], a]), {a, 4}, {b, 4}], {m, 4}, {n, 4}, {r, 4}];
  (* printed (4.42): Gamma'_{mu nu}^rho = (G^-1)^beta_nu [ (G^-1)^alpha_mu Gamma_{alpha beta}^gamma G^rho_gamma + G^rho_alpha d_beta (G^-1)^alpha_mu ] *)
  Gp = truncA@Table[Sum[Gi[[b, n]] (Sum[Gi[[a, m]] Gam1[[a, b, c]] G[[r, c]], {a, 4}, {c, 4}] + Sum[G[[r, a]] dd[Gi[[a, m]], b], {a, 4}]), {b, 4}], {m, 4}, {n, 4}, {r, 4}];
  record["S4-27", "(4.42)", "transformation law of Gamma_mu nu^rho under the general coordinate transformation",
   If[zeroQ[at0[Gam2 - Gp]], "holds as printed", "FAILS"], "Gamma' computed from the definition (4.37) with the new frame; exact at x = 0"]];

(* ===== (4.45),(4.46),(4.49)-(4.51) for an ARBITRARY connection ===== *)
Module[{Gam, v, Dv, DDv, comm, R, Tor, rhs, DR, DT, lhs50, rhs50, lhs51, rhs51, alt51},
  Gam = Table[rpoly[2]/3, {4}, {4}, {4}];
  v = Table[rpoly[2], {4}];
  Dv = Table[dd[v[[r]], n] - Sum[Gam[[r, n, s]] v[[s]], {s, 4}], {n, 4}, {r, 4}];        (* D_nu v_rho *)
  DDv = Table[dd[Dv[[n, r]], m] - Sum[Gam[[n, m, s]] Dv[[s, r]] + Gam[[r, m, s]] Dv[[n, s]], {s, 4}], {m, 4}, {n, 4}, {r, 4}];
  comm = Table[DDv[[m, n, r]] - DDv[[n, m, r]], {m, 4}, {n, 4}, {r, 4}];
  R = truncA@Table[dd[Gam[[r, m, s]], n] - dd[Gam[[r, n, s]], m] + Sum[Gam[[r, m, l]] Gam[[l, n, s]] - Gam[[r, n, l]] Gam[[l, m, s]], {l, 4}], {m, 4}, {n, 4}, {r, 4}, {s, 4}];
  Tor = Table[Gam[[m, n, r]] - Gam[[n, m, r]], {m, 4}, {n, 4}, {r, 4}];
  rhs = Table[Sum[R[[m, n, r, s]] v[[s]] + Tor[[m, n, s]] Dv[[s, r]], {s, 4}], {m, 4}, {n, 4}, {r, 4}];
  record["S4-28", "(4.45),(4.46)", "[D_mu,D_nu] v_rho = R_mu nu rho^sigma v_sigma + T_mu nu^sigma D_sigma v_rho with R of (4.46)",
   Which[zeroQ[at0[comm - rhs]], "holds as printed", zeroQ[at0[comm + rhs]], "FAILS: opposite overall sign", True, "FAILS"],
   "arbitrary polynomial connection (not metric); exact at x = 0"];
  DR = Table[dd[R[[m, n, r, s]], l] - Sum[Gam[[m, l, p]] R[[p, n, r, s]] + Gam[[n, l, p]] R[[m, p, r, s]] + Gam[[r, l, p]] R[[m, n, p, s]] - Gam[[p, l, s]] R[[m, n, r, p]], {p, 4}],
     {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];                                               (* D_l R_{m n r}^s *)
  DT = Table[dd[Tor[[m, n, r]], l] - Sum[Gam[[m, l, p]] Tor[[p, n, r]] + Gam[[n, l, p]] Tor[[m, p, r]] - Gam[[p, l, r]] Tor[[m, n, p]], {p, 4}],
     {l, 4}, {m, 4}, {n, 4}, {r, 4}];                                                        (* D_l T_{m n}^r *)
  lhs50 = Table[DR[[l, m, n, r, s]] + DR[[m, n, l, r, s]] + DR[[n, l, m, r, s]], {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];
  rhs50 = Table[-Sum[Tor[[l, m, a]] R[[n, a, r, s]] + Tor[[m, n, a]] R[[l, a, r, s]] + Tor[[n, l, a]] R[[m, a, r, s]], {a, 4}], {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];
  record["S4-29", "(4.49),(4.50)", "D_(lambda R_mu nu) rho^sigma = -T_(lambda mu^alpha R_nu) alpha rho^sigma",
   Which[zeroQ[at0[lhs50 - rhs50]], "holds as printed", zeroQ[at0[lhs50 + rhs50]], "FAILS as printed; holds after correction (sign)", True, "FAILS"],
   "cyclic sums over (lambda, mu, nu); arbitrary connection; exact at x = 0"];
  lhs51 = Table[R[[l, m, n, s]] + R[[m, n, l, s]] + R[[n, l, m, s]], {l, 4}, {m, 4}, {n, 4}, {s, 4}];
  rhs51 = Table[-(DT[[l, m, n, s]] + DT[[m, n, l, s]] + DT[[n, l, m, s]]) - Sum[Tor[[l, m, a]] Tor[[n, a, s]] + Tor[[m, n, a]] Tor[[l, a, s]] + Tor[[n, l, a]] Tor[[m, a, s]], {a, 4}], {l, 4}, {m, 4}, {n, 4}, {s, 4}];
  alt51 = -rhs51;
  record["S4-30", "(4.51)", "R_(lambda mu nu)^sigma = -D_(lambda T_mu nu)^sigma - T_(lambda mu^alpha T_nu) alpha^sigma",
   Which[zeroQ[at0[lhs51 - rhs51]], "holds as printed", zeroQ[at0[lhs51 - alt51]], "FAILS as printed; holds after correction (sign)", True, "FAILS"],
   "cyclic sums; arbitrary connection; exact at x = 0"]];

(* ===== (4.47),(4.48): spinor commutator; the coefficient of R gamma^{alpha beta} ===== *)
(* Consistent fields: special gauge gamma_a constant, d_a = h_a^mu partial_mu, a_abc random polynomial
   (antisymmetric in b,c), Gamma_a = (1/2) g a_abc gamma^{bc} (4.15); C_bae from (4.19) with d_a gamma_b = 0.
   factor 2: C_{bae} = 2 g a_{abe} (the correct value, check S4-11); factor 1: Lord's printed C = g a. *)
Module[{sStd, eps, sbar, gU, pairG, gcoup = 3/5, h, hi, a, Gam4, kOf, kCorrect, kPrinted},
  sStd = {IdentityMatrix[2], PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
  eps = {{0, 1}, {-1, 0}}; sbar[m_] := -eps . Transpose[m] . eps;
  gU = Table[ArrayFlatten[{{0, sStd[[c]]}, {sbar[sStd[[c]]], 0}}], {c, 4}];
  pairG = Table[(gU[[b]] . gU[[c]] - gU[[c]] . gU[[b]])/2, {b, 4}, {c, 4}];
  h = randFrame[1]; hi = invT[h];
  a = Table[0, {4}, {4}, {4}];
  Do[a[[i, b, c]] = rpoly[2]/5; a[[i, c, b]] = -a[[i, b, c]], {i, 4}, {b, 1, 3}, {c, b + 1, 4}];
  Gam4 = Table[(1/2) gcoup Sum[a[[i, b, c]] pairG[[b, c]], {b, 4}, {c, 4}], {i, 4}];           (* Gamma_a *)
  kOf[factor_] := Module[{Cl2, GamAff2, GamSp2, F2, R2, gUp, gDn, RL2, gG, comb2, sol2},
    Cl2 = Table[factor gcoup a[[i, b, e]], {b, 4}, {i, 4}, {e, 4}];                 (* C_{b a e} = factor g a_{a b e} *)
    GamAff2 = GammaFrom[h, Cl2];
    GamSp2 = truncA@Table[Sum[hi[[m, i]] Gam4[[i]], {i, 4}], {m, 4}];                       (* Gamma_mu = h^a_mu Gamma_a *)
    F2 = Table[dd[GamSp2[[m]], n] - dd[GamSp2[[n]], m] + GamSp2[[m]] . GamSp2[[n]] - GamSp2[[n]] . GamSp2[[m]], {m, 4}, {n, 4}];
    R2 = truncA@Table[dd[GamAff2[[r, m, s]], n] - dd[GamAff2[[r, n, s]], m] + Sum[GamAff2[[r, m, l]] GamAff2[[l, n, s]] - GamAff2[[r, n, l]] GamAff2[[l, m, s]], {l, 4}], {m, 4}, {n, 4}, {r, 4}, {s, 4}];
    gUp = Table[Sum[h[[c, m]] eta[[c, d]] h[[d, n]], {c, 4}, {d, 4}], {m, 4}, {n, 4}]; gDn = invT[gUp];
    RL2 = Table[Sum[R2[[m, n, r, s]] gDn[[s, t]], {s, 4}], {m, 4}, {n, 4}, {r, 4}, {t, 4}];          (* R_{mu nu alpha beta} *)
    gG = Table[Sum[h[[c, al]] h[[d, be]] pairG[[c, d]], {c, 4}, {d, 4}], {al, 4}, {be, 4}];        (* gamma^{alpha beta} *)
    comb2 = Table[Sum[RL2[[m, n, al, be]] gG[[al, be]], {al, 4}, {be, 4}], {m, 4}, {n, 4}];
    sol2 = Solve[Flatten[at0[F2 - kk comb2]] == 0, kk];
    If[sol2 === {}, "none", kk /. First[sol2]]];
  kCorrect = kOf[2]; kPrinted = kOf[1];
  record["S4-31", "(4.47),(4.48)", "(1/2) R_mu nu alpha beta gamma^{alpha beta} = d_nu Gamma_mu - d_mu Gamma_nu + [Gamma_mu, Gamma_nu]",
   Which[kCorrect === 1/2, "holds as printed (with the corrected C)",
     NumericQ[kCorrect], "FAILS as printed; holds after correction", True, "FAILS"],
   "with C = 2 g a (correct, S4-11) the spinor curvature is k R_{mu nu alpha beta} gamma^{alpha beta} with k = " <> ToString[kCorrect, InputForm] <>
    "; with the printed C = g a: " <> If[kPrinted === "none", "no such k exists", "k = " <> ToString[kPrinted, InputForm]] <>
    ". The commutator (4.47) with its torsion term follows from the definitions as in S4-28"]];

(* ===== (4.26)-(4.29): the identities that let d_a be replaced by D_a in the tensor formulation ===== *)
Module[{sStd, eps, sbar, gU, pairG, g5, Cc, Gam},
  sStd = {IdentityMatrix[2], PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
  eps = {{0, 1}, {-1, 0}}; sbar[m_] := -eps . Transpose[m] . eps;
  gU = Table[ArrayFlatten[{{0, sStd[[c]]}, {sbar[sStd[[c]]], 0}}], {c, 4}];
  pairG = Table[(gU[[b]] . gU[[c]] - gU[[c]] . gU[[b]])/2, {b, 4}, {c, 4}];
  g5 = DiagonalMatrix[{1, 1, -1, -1}]; Cc = ArrayFlatten[{{eps, 0}, {0, -eps}}];
  Gam = Sum[(rq[] + I rq[]) pairG[[b, c]], {b, 4}, {c, 4}];
  record["S4-32", "(4.26)-(4.29)", "D_a gamma^5 = 0 and D_a C = 0 (with D_a gamma_b = 0, D_a eta_ab = 0, D_a e_abcd = 0 they let d_a be replaced by D_a)",
   If[zeroQ[Gam . g5 - g5 . Gam] && zeroQ[Transpose[Gam] . Cc + Cc . Gam], "enabling identities hold", "FAILS"],
   "the remaining step, the flat-space equivalence of the spinor and the tensor forms, belongs to Section 2 and is not re-derived by this program"]];

Export["reports/lord/checks_part2_wolfram.tsv", Prepend[results, {"id", "equation", "what", "verdict", "detail"}], "TSV"];
Print["written reports/lord/checks_part2_wolfram.tsv with ", Length[results], " checks"];
