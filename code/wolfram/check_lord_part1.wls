(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_lord_part1.wls  --  PROJECT gq, item [7](ii)

   Checks of E. A. Lord, "General relativity from gauge invariance",
   Proc. Camb. Phil. Soc. 69, 423 (1971): the definitions of his Section 1
   that Section 4 uses, and the equations of Section 4 that involve only
   first derivatives at one point, namely (4.2)-(4.5), (4.8)-(4.16),
   (4.19)-(4.25), (4.30)-(4.32).  (The equations with second derivatives,
   (4.7a), (4.36)-(4.51), are checked in check_lord_part2.wls.)

   METHOD.  Every check is made in EXACT arithmetic (rational and complex
   rational numbers): no rounding enters.  A first derivative at a point,
   d_a F, is a matrix that is independent of F itself; a field is therefore
   represented at the point by its value and by the four matrices d_a F,
   chosen at random (with a fixed seed, so that the run is reproducible)
   inside the set that Lord's definitions allow.  Each check is run on
   NTRIALS independent random draws.

   LORD'S CONVENTIONS, used here exactly as printed (his symbol -> name in
   this program):
     eta = diag(1,-1,-1,-1)                         (1.1)        eta
     sigma^mu = (1, Pauli), upper index              (1.1)        sStd
     sigmabar^mu = -epsilon sigma^mu^T epsilon       (1.2)        sbar[]
     epsilon = {{0,1},{-1,0}}                        (1.22),(4.3) eps
     gamma^mu = {{0,sigma^mu},{sigmabar^mu,0}}       (1.9)        gamU[]
     gamma^5 = diag(1,1,-1,-1)                       (1.9)        g5
     C = diag(epsilon, -epsilon)                     (1.14)       Cc
     gamma^{mu nu} = (gamma^mu gamma^nu - gamma^nu gamma^mu)/2   (1.15)
     sigma^{mu nu} = (sigma^mu sigmabar^nu - sigma^nu sigmabar^mu)/2 (1.4)
     e_{mu nu rho sigma} totally skew, e_{0123} = +1 (lower)      (1.6)
     L (2x2, unimodular), L4 = diag(L, (L^dagger)^-1)             (1.16),(4.10)
     S (2x2, unimodular), S4 = diag(S, (S^dagger)^-1)             (1.21),(4.1)
     D_a psi = d_a psi - Gamma_a psi                              (4.13)
     Gamma_a = (1/2) g a_{abc} gamma^{bc}                         (4.15)
   Indices of arrays run 1..4 for Lord's 0..3.

   NAMES IN PROJECT gq (MASTER provenance, Section 5.1): Lord's g is
   g_Lord; his C_{ba}^e is C^Lord; his Gamma_a is Gamma^Lord_I; his a_{abc}
   is a^Lord_{IJK}; his Lambda is a Lorentz matrix (gq: L_LL(g)).

   OUTPUT: one line per check on standard output and the table
   reports/lord/checks_part1_wolfram.tsv
   columns: id, Lord equation, what is checked, verdict, detail

   RUN (from the top folder of the repository):
       code/scripts/wolfram_run.sh code/wolfram/check_lord_part1.wls   (from the top folder of the repository)
   =========================================================================== *)

SeedRandom[20261204];
NTRIALS = 3;
results = {};
record[id_, eq_, what_, verdict_, detail_] := (
   AppendTo[results, {id, eq, what, verdict, detail}];
   Print[StringPadRight[id, 6], StringPadRight[eq, 14], StringPadRight[verdict, 44], what]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};
allTrials[f_] := AllTrue[Table[f[], {NTRIALS}], TrueQ];

(* ---------- exact random numbers and matrices ---------- *)
rq[] := RandomInteger[{-5, 5}]/RandomInteger[{1, 4}];
rc[] := rq[] + I rq[];
nonzero[f_] := Module[{v = f[]}, While[v === 0, v = f[]]; v];
randSL2[] := Module[{a = nonzero[rc], b = rc[], c = rc[]}, {{a, b}, {c, (1 + b c)/a}}];
randsl2[] := Module[{p = rc[], q = rc[], r = rc[]}, {{p, q}, {r, -p}}];
randHerm2[] := Module[{a = rq[], d = rq[], b = rc[]}, {{a, b}, {Conjugate[b], d}}];
dag[m_] := ConjugateTranspose[m];
blk[a_, b_] := ArrayFlatten[{{a, 0}, {0, b}}];
four[L_] := blk[L, Inverse[dag[L]]];                     (* L4 of (1.16), S4 of (4.1) *)
dfour[L4_] := Module[{Z = randsl2[]}, L4 . blk[Z, -dag[Z]]];   (* a derivative d L4 allowed by L4 = diag(L,(L^dag)^-1) *)

(* ---------- Lord's conventions ---------- *)
eta = DiagonalMatrix[{1, -1, -1, -1}];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4];
sStd = {id2, PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};     (* sigma^mu, upper *)
eps = {{0, 1}, {-1, 0}};
sbar[m_] := -eps . Transpose[m] . eps;                              (* (1.2), (4.3) *)
gamU[sig_] := Table[ArrayFlatten[{{0, sig[[a]]}, {sbar[sig[[a]]], 0}}], {a, 4}];  (* (1.9), (4.5) *)
lowerV[list_] := Table[Sum[eta[[a, b]] list[[b]], {b, 4}], {a, 4}];
g5 = DiagonalMatrix[{1, 1, -1, -1}];
Cc = blk[eps, -eps];
pairG[gU_] := Table[(gU[[a]] . gU[[b]] - gU[[b]] . gU[[a]])/2, {a, 4}, {b, 4}];   (* gamma^{ab} *)
pairS[sU_] := Table[(sU[[a]] . sbar[sU[[b]]] - sU[[b]] . sbar[sU[[a]]])/2, {a, 4}, {b, 4}]; (* (1.4) *)
eL = LeviCivitaTensor[4];          (* e_{mu nu rho sigma}, lower indices, e_{0123} = +1 as Lord (1.6) *)
lowerT2[t_] := Table[Sum[eta[[a, c]] eta[[b, d]] t[[c, d]], {c, 4}, {d, 4}], {a, 4}, {b, 4}];
dualL[tUp_] := Table[(I/2) Sum[eL[[m, n, r, s]] tUp[[r, s]], {r, 4}, {s, 4}], {m, 4}, {n, 4}]; (* (1.6) *)
randA[] := Module[{a = Table[0, {4}, {4}, {4}]},          (* a_{abc}, antisymmetric in b,c *)
   Do[a[[i, b, c]] = rc[]; a[[i, c, b]] = -a[[i, b, c]], {i, 4}, {b, 1, 3}, {c, b + 1, 4}]; a];
GammaOf[a_, gU_, gcoup_] := Table[(1/2) gcoup Sum[a[[i, b, c]] pairG[gU][[b, c]], {b, 4}, {c, 4}], {i, 4}];  (* (4.15) *)
pairL[gL_, b_, c_] := (gL[[b]] . gL[[c]] - gL[[c]] . gL[[b]])/2;      (* gamma_{bc}, lower *)

(* Lorentz matrix Lambda_nu^mu (array [nu, mu]) defined by (1.8):
   Lambda_nu^mu L sigma^nu L^dagger = sigma^mu *)
lambdaOf[L_, sig_] := Module[{K, sb = sbar /@ sig},
   K = Table[(1/2) Tr[L . sig[[n]] . dag[L] . Sum[eta[[r, k]] sb[[k]], {k, 4}]], {n, 4}, {r, 4}];
   Transpose[Inverse[K]]];

(* =========================== SECTION 1 =========================== *)
record["S1-1", "(1.2)", "sigmabar^mu = (1,-Pauli) for the standard sigma^mu",
  If[zeroQ[(sbar /@ sStd) - {id2, -PauliMatrix[1], -PauliMatrix[2], -PauliMatrix[3]}], "holds as printed", "FAILS"], "exact"];

record["S1-2", "(1.3)", "(sigma^mu sigmabar^nu + sigma^nu sigmabar^mu)/2 = eta^{mu nu}",
  If[zeroQ[Table[(sStd[[m]] . sbar[sStd[[n]]] + sStd[[n]] . sbar[sStd[[m]]])/2 - eta[[m, n]] id2, {m, 4}, {n, 4}]],
   "holds as printed", "FAILS"], "exact"];

With[{sp = pairS[sStd]},
 record["S1-3", "(1.5)", "[s^{mu nu}, s^{rho sig}] = 2(eta^{nu sig}s^{rho mu} - eta^{mu sig}s^{rho nu} + eta^{mu rho}s^{sig nu} - eta^{nu rho}s^{sig mu})",
  If[zeroQ[Table[sp[[m, n]] . sp[[r, s]] - sp[[r, s]] . sp[[m, n]] -
       2 (eta[[n, s]] sp[[r, m]] - eta[[m, s]] sp[[r, n]] + eta[[m, r]] sp[[s, n]] - eta[[n, r]] sp[[s, m]]),
       {m, 4}, {n, 4}, {r, 4}, {s, 4}]], "holds as printed", "FAILS"], "all 256 index values, exact"];
 record["S1-4", "(1.6),(1.7)", "sigma_{mu nu} is self-dual: sigma_{mu nu} = (i/2) e_{mu nu rho sigma} sigma^{rho sigma}, e_{0123}=+1",
  If[zeroQ[lowerT2[sp] - dualL[sp]], "holds as printed",
   If[zeroQ[lowerT2[sp] + dualL[sp]], "FAILS: anti-self-dual with e_{0123}=+1", "FAILS"]], "exact"]];

record["S1-5", "(1.8)", "first order: L = 1 + (1/4) lambda_{mu nu} sigma^{mu nu}, Lambda_mu^nu = delta + eta^{nu rho} lambda_{rho mu}",
  If[allTrials[Function[{},
      Module[{lam, t, L, Lam, res},
       lam = Module[{m = Table[rq[], {4}, {4}]}, m - Transpose[m]];
       L = id2 + t (1/4) Sum[lam[[m, n]] pairS[sStd][[m, n]], {m, 4}, {n, 4}];
       Lam = Table[KroneckerDelta[m, n] + t Sum[eta[[n, r]] lam[[r, m]], {r, 4}], {m, 4}, {n, 4}];
       res = Table[Sum[Lam[[n, m]] L . sStd[[n]] . (ConjugateTranspose[L] /. Conjugate[t] -> t), {n, 4}] - sStd[[m]], {m, 4}];
       zeroQ[Coefficient[Expand[res], t, 1]]]]],
   "holds as printed", "FAILS"], "coefficient of the first order in t (t real), " <> ToString[NTRIALS] <> " random lambda"];

With[{gU = gamU[sStd]},
 record["S1-6", "(1.10)-(1.12)", "Clifford relation; gamma^mu gamma^5 = -gamma^5 gamma^mu; (gamma^5)^2 = 1",
  If[zeroQ[Table[(gU[[m]] . gU[[n]] + gU[[n]] . gU[[m]])/2 - eta[[m, n]] id4, {m, 4}, {n, 4}]] &&
     zeroQ[Table[gU[[m]] . g5 + g5 . gU[[m]], {m, 4}]] && zeroQ[g5 . g5 - id4], "holds as printed", "FAILS"], "exact"];
 record["S1-7", "(1.13)", "gamma^5 = -i gamma^0 gamma^1 gamma^2 gamma^3 = -(i/24) e_{mu nu rho sigma} gamma^mu gamma^nu gamma^rho gamma^sigma",
  Module[{a = zeroQ[g5 + I gU[[1]] . gU[[2]] . gU[[3]] . gU[[4]]],
          b = zeroQ[g5 + (I/24) Sum[eL[[m, n, r, s]] gU[[m]] . gU[[n]] . gU[[r]] . gU[[s]], {m, 4}, {n, 4}, {r, 4}, {s, 4}]]},
    Which[a && b, "holds as printed", a && ! b, "FAILS in its second equality", True, "FAILS"]], "exact"];
 record["S1-8", "(1.14)", "C gamma^mu C^-1 = -gamma^mu^T with C = diag(epsilon, -epsilon)",
  If[zeroQ[Table[Cc . gU[[m]] . Inverse[Cc] + Transpose[gU[[m]]], {m, 4}]], "holds as printed", "FAILS"], "exact"];
 record["S1-9", "(1.15)", "gamma^{mu nu} = diag(sigma^{mu nu}, -sigma^{mu nu dagger})",
  If[zeroQ[pairG[gU] - Table[blk[pairS[sStd][[m, n]], -dag[pairS[sStd][[m, n]]]], {m, 4}, {n, 4}]],
   "holds as printed", "FAILS"], "exact"];
 record["S1-10", "(1.16)", "Lambda_nu^mu L4 gamma^nu L4^-1 = gamma^mu, Lambda from (1.8), L unimodular",
  If[allTrials[Function[{}, Module[{L = randSL2[], Lam},
      Lam = lambdaOf[L, sStd];
      zeroQ[Table[Sum[Lam[[n, m]] four[L] . gU[[n]] . Inverse[four[L]], {n, 4}] - gU[[m]], {m, 4}]]]]],
   "holds as printed", "FAILS"], ToString[NTRIALS] <> " random unimodular L, exact"];
 record["S1-11", "(1.17)", "gamma5 gamma_{mu nu} = gamma_{mu nu} gamma5 = dual of gamma_{mu nu}",
  Module[{gl = lowerT2[pairG[gU]], du = dualL[pairG[gU]]},
    Which[zeroQ[Table[g5 . gl[[m, n]] - gl[[m, n]] . g5, {m, 4}, {n, 4}]] && zeroQ[Table[g5 . gl[[m, n]], {m, 4}, {n, 4}] - du],
      "holds as printed",
      zeroQ[Table[g5 . gl[[m, n]], {m, 4}, {n, 4}] + du], "FAILS: holds with the opposite sign of the dual",
      True, "FAILS"]], "dual as in (1.6), exact"]];

record["S1-12", "(1.22),(1.23)", "epsilon S = (S^T)^-1 epsilon; sigmabar -> (S^dag)^-1 sigmabar S^-1 when sigma -> S sigma S^dag",
  If[allTrials[Function[{}, Module[{S = randSL2[], sig},
      sig = Table[S . sStd[[m]] . dag[S], {m, 4}];
      zeroQ[eps . S - Inverse[Transpose[S]] . eps] &&
      zeroQ[Table[sbar[sig[[m]]] - Inverse[dag[S]] . sbar[sStd[[m]]] . Inverse[S], {m, 4}]]]]],
   "holds as printed", "FAILS"], ToString[NTRIALS] <> " random unimodular S, exact"];

(* =========================== SECTION 4 =========================== *)
record["S4-1", "(4.2)-(4.5)", "under sigma^a -> S sigma^a S^dag: sigmabar^a -> (S^dag)^-1 sigmabar^a S^-1 and gamma^a -> S4 gamma^a S4^-1",
  If[allTrials[Function[{}, Module[{S = randSL2[], S0 = randSL2[], sig, sig2},
      sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}];
      sig2 = Table[S . sig[[m]] . dag[S], {m, 4}];
      zeroQ[Table[sbar[sig2[[m]]] - Inverse[dag[S]] . sbar[sig[[m]]] . Inverse[S], {m, 4}]] &&
      zeroQ[gamU[sig2] - Table[four[S] . gamU[sig][[m]] . Inverse[four[S]], {m, 4}]]]]],
   "holds as printed", "FAILS"], "S and the starting representation random, exact"];

Module[{sig, ok, okS},
  sig = Table[randHerm2[], {4}];
  ok = zeroQ[Table[(gamU[sig][[m]] . gamU[sig][[n]] + gamU[sig][[n]] . gamU[sig][[m]])/2 - eta[[m, n]] id4, {m, 4}, {n, 4}]];
  okS = allTrials[Function[{}, Module[{S = randSL2[], sg},
     sg = Table[S . sStd[[m]] . dag[S], {m, 4}];
     zeroQ[Table[(gamU[sg][[m]] . gamU[sg][[n]] + gamU[sg][[n]] . gamU[sg][[m]])/2 - eta[[m, n]] id4, {m, 4}, {n, 4}]]]]];
  record["S4-2", "(4.2) text", "claim: sigma^a(x) may be ANY linearly independent Hermitian set; is (1.10) with constant eta kept?",
   If[! ok && okS, "FAILS as stated; holds after restriction",
    If[ok, "holds as printed", "FAILS"]],
   "random Hermitian set: Clifford relation with eta fails; for sigma^a = S sigma^a_std S^dag (S unimodular) it holds. Needed restriction: (sigma^a sigmabar^b + sigma^b sigmabar^a)/2 = eta^{ab}"]];

record["S4-3", "(4.8)", "Lambda^a_b L(x) sigma^b(x) L^dag(x) = sigma^a(x) with CONSTANT Lambda, L(x) = S L0 S^-1, sigma(x) = S sigma_std S^dag",
  If[allTrials[Function[{}, Module[{S = randSL2[], L0 = randSL2[], Lam, sig, Lx},
      Lam = lambdaOf[L0, sStd]; sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; Lx = S . L0 . Inverse[S];
      zeroQ[Table[Sum[Lam[[n, m]] Lx . sig[[n]] . dag[Lx], {n, 4}] - sig[[m]], {m, 4}]]]]],
   "holds as printed", "FAILS"], "Lambda^a_b of (4.8) read as Lambda_b^a of (1.8); exact"];

record["S4-4", "(4.9)", "generators (1/2) sigma^{ab}(x) = (sigma^a sigmabar^b - sigma^b sigmabar^a)/4 of L(x), first order",
  If[allTrials[Function[{}, Module[{S = randSL2[], sig, lam, t, L, Lam, res},
      sig = Table[S . sStd[[m]] . dag[S], {m, 4}];
      lam = Module[{m = Table[rq[], {4}, {4}]}, m - Transpose[m]];
      L = id2 + t (1/4) Sum[lam[[m, n]] pairS[sig][[m, n]], {m, 4}, {n, 4}];
      Lam = Table[KroneckerDelta[m, n] + t Sum[eta[[n, r]] lam[[r, m]], {r, 4}], {m, 4}, {n, 4}];
      res = Table[Sum[Lam[[n, m]] L . sig[[n]] . (ConjugateTranspose[L] /. Conjugate[t] -> t), {n, 4}] - sig[[m]], {m, 4}];
      zeroQ[Coefficient[Expand[res], t, 1]]]]],
   "holds as printed", "FAILS"], "non-standard sigma(x), exact"];

record["S4-5", "(4.11),(4.12)", "under (4.12) the operator gamma^a d_a acquires the extra term gamma^a (Lambda^-1)^b_a (d_b L4) psi",
  Module[{S = randSL2[], L0 = randSL2[], sig, gU, Lam, Lx, dL, psi, extra},
    sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig];
    Lam = lambdaOf[L0, sStd]; Lx = four[S . L0 . Inverse[S]];
    dL = Table[dfour[Lx], {4}];
    psi = Table[rc[], {4}];
    extra = Sum[Inverse[Lam][[a, b]] gU[[a]] . dL[[b]] . psi, {a, 4}, {b, 4}];
    If[! zeroQ[extra], "holds as printed (NOT invariant)", "FAILS"]],
  "the extra term is non-zero for random d_a L, as Lord states"];

(* (4.13),(4.14): covariance of D_a psi = d_a psi - Gamma_a psi under (4.12):
   required D'_a psi' = (Lambda^-1)^b_a L4 D_b psi.  Four candidate laws are tested. *)
Module[{test, v},
 test[variant_] := allTrials[Function[{}, Module[{S = randSL2[], L0 = randSL2[], sig, gU, Lam, Li, L4, dL4, psi, dpsi, Gam, Gp, lhs, rhs, dpsiP},
     sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig];
     Lam = lambdaOf[L0, sStd]; Li = Inverse[Lam];
     L4 = four[S . L0 . Inverse[S]];
     dL4 = Table[dfour[L4], {4}];
     psi = Table[rc[], {4}]; dpsi = Table[Table[rc[], {4}], {4}];
     Gam = Table[Sum[rc[] pairG[gU][[b, c]], {b, 4}, {c, 4}], {4}];
     (* transformed derivative d'_a = sum_b Li[[a,b]] d_b *)
     dpsiP = Table[Sum[Li[[a, b]] (dL4[[b]] . psi + L4 . dpsi[[b]]), {b, 4}], {a, 4}];
     Gp = Switch[variant,
       "printed, old d_a",
         Table[Sum[Li[[a, b]] L4 . Gam[[b]] . Inverse[L4], {b, 4}] + L4 . (-Inverse[L4] . dL4[[a]] . Inverse[L4]), {a, 4}],
       "printed, d_a read as new d'_a",
         Table[Sum[Li[[a, b]] (L4 . Gam[[b]] . Inverse[L4] + L4 . (-Inverse[L4] . dL4[[b]] . Inverse[L4])), {b, 4}], {a, 4}],
       "corrected: + (d'_a L) L^-1",
         Table[Sum[Li[[a, b]] (L4 . Gam[[b]] . Inverse[L4] + dL4[[b]] . Inverse[L4]), {b, 4}], {a, 4}],
       "corrected sign, old d_a",
         Table[Sum[Li[[a, b]] L4 . Gam[[b]] . Inverse[L4], {b, 4}] + dL4[[a]] . Inverse[L4], {a, 4}]];
     lhs = Table[dpsiP[[a]] - Gp[[a]] . (L4 . psi), {a, 4}];
     rhs = Table[Sum[Li[[a, b]] L4 . (dpsi[[b]] - Gam[[b]] . psi), {b, 4}], {a, 4}];
     zeroQ[lhs - rhs]]]];
 v = AssociationMap[test, {"printed, old d_a", "printed, d_a read as new d'_a", "corrected: + (d'_a L) L^-1", "corrected sign, old d_a"}];
 record["S4-6", "(4.14)", "transformation law of Gamma_a that makes D_a psi covariant",
   Which[v["printed, old d_a"] || v["printed, d_a read as new d'_a"], "holds as printed",
     v["corrected: + (d'_a L) L^-1"], "FAILS as printed; holds after correction", True, "FAILS"],
   "variants: " <> StringRiffle[KeyValueMap[#1 <> " -> " <> ToString[#2] &, v], "; "] <>
   ". L (d_a L^-1) = -(d_a L) L^-1: the printed term has the opposite sign and must use the transformed d'_a"]];

record["S4-7", "(4.15)", "(d_a L4) L4^-1 lies in the span of the gamma^{bc}, so Gamma_a = (1/2) g a_{abc} gamma^{bc} is consistent",
  If[allTrials[Function[{}, Module[{S = randSL2[], sig, gU, basis, L4, M, cs, sol},
      sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig];
      basis = Flatten[Table[pairG[gU][[b, c]], {b, 1, 3}, {c, b + 1, 4}], 1];
      L4 = four[randSL2[]]; M = dfour[L4] . Inverse[L4];
      cs = Array[cc, 6];
      sol = Solve[Flatten[Sum[cs[[k]] basis[[k]], {k, 6}] - M] == 0, cs];
      sol =!= {}]]], "holds as printed", "FAILS"], "linear system solved exactly; six complex coefficients"];

Module[{gU, gL, pr, ok},
  gU = gamU[sStd]; gL = lowerV[gU];
  pr = Table[Tr[pairL[gL, d, e] . pairG[gU][[b, c]]], {d, 4}, {e, 4}, {b, 4}, {c, 4}];
  ok = zeroQ[pr - Table[-4 (KroneckerDelta[d, b] KroneckerDelta[e, c] - KroneckerDelta[d, c] KroneckerDelta[e, b]), {d, 4}, {e, 4}, {b, 4}, {c, 4}]];
  record["S4-8", "(4.15) inv.", "tr(gamma_{de} gamma^{bc}) = -4(delta_d^b delta_e^c - delta_d^c delta_e^b); hence a_{ade} = -(1/(4g)) tr(gamma_{de} Gamma_a)",
   If[ok, "holds (derived here)", "FAILS"], "for a antisymmetric in its last two indices; exact"]];

Module[{S = randSL2[], L0 = randSL2[], sig, gU, gL, Lam, Li, L4, dL4, gcoup = 3/2, aOld, Gam, Gp, aNew, aPrinted, aCorr, okP, okC},
  sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
  Lam = lambdaOf[L0, sStd]; Li = Inverse[Lam];
  L4 = four[S . L0 . Inverse[S]]; dL4 = Table[dfour[L4], {4}];
  aOld = randA[];
  Gam = GammaOf[aOld, gU, gcoup];
  Gp = Table[Sum[Li[[a, b]] (L4 . Gam[[b]] . Inverse[L4] + dL4[[b]] . Inverse[L4]), {b, 4}], {a, 4}];   (* corrected (4.14) *)
  aNew = Table[-(1/(4 gcoup)) Tr[pairL[gL, b, c] . Gp[[a]]], {a, 4}, {b, 4}, {c, 4}];
  aCorr = Table[Sum[Li[[a, e]] Li[[b, f]] Li[[c, h]] aOld[[e, f, h]], {e, 4}, {f, 4}, {h, 4}]
           - (1/(4 gcoup)) Sum[Li[[a, e]] Tr[pairL[gL, b, c] . dL4[[e]] . Inverse[L4]], {e, 4}], {a, 4}, {b, 4}, {c, 4}];
  okC = zeroQ[aNew - aCorr];
  aPrinted = Table[Sum[Li[[a, e]] Li[[b, f]] Li[[c, h]] aOld[[e, f, h]], {e, 4}, {f, 4}, {h, 4}]
           - (1/gcoup) Tr[pairL[gL, b, c] . (L4 . (-Inverse[L4] . dL4[[a]] . Inverse[L4]))], {a, 4}, {b, 4}, {c, 4}];
  okP = zeroQ[aNew - aPrinted];
  record["S4-9", "(4.16)", "transformation law of a_{abc} under the Lorentz rotation (4.12)",
   Which[okP, "holds as printed (given a third Lambda^-1)", okC, "FAILS as printed; holds after correction", True, "FAILS"],
   "printed: two factors Lambda^-1 for three indices (c on the left, g on the right), coefficient -1/g, term L d_a L^-1. Correct: a_abc -> (L^-1)_a^e (L^-1)_b^f (L^-1)_c^h a_efh - (1/(4g)) (L^-1)_a^e tr[gamma_bc (d_e L) L^-1]"]];

Module[{run, rs},
 run[] := Module[{S = randSL2[], sig, gU, gL, gcoup = 5/3, a, Gam, Y, dgL, Csol, Cprinted, Ccorr, ok1, skew, Z},
   sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
   a = randA[]; Gam = GammaOf[a, gU, gcoup];
   (* d_a gamma_b = [Y_a, gamma_b], Y_a = (d_a S4) S4^-1, for a representation sigma(x) = S(x) sigma_std S(x)^dag *)
   Y = Table[Z = randsl2[]; four[S] . blk[Z, -dag[Z]] . Inverse[four[S]], {4}];
   dgL = Table[Y[[i]] . gL[[b]] - gL[[b]] . Y[[i]], {i, 4}, {b, 4}];
   Csol = Table[(1/4) Tr[(dgL[[i, b]] - (Gam[[i]] . gL[[b]] - gL[[b]] . Gam[[i]])) . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];  (* C[[b,a,e]] = C_ba^e *)
   ok1 = zeroQ[Table[dgL[[i, b]] - (Gam[[i]] . gL[[b]] - gL[[b]] . Gam[[i]]) - Sum[Csol[[b, i, e]] gL[[e]], {e, 4}], {i, 4}, {b, 4}]];
   Cprinted = Table[gcoup Sum[a[[i, b, f]] eta[[f, e]], {f, 4}] + (1/2) Tr[dgL[[i, b]] . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];
   Ccorr = Table[2 gcoup Sum[a[[i, b, f]] eta[[f, e]], {f, 4}] + (1/4) Tr[dgL[[i, b]] . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];
   skew = zeroQ[Table[Sum[Csol[[b, i, f]] eta[[f, e]], {f, 4}] + Sum[Csol[[e, i, f]] eta[[f, b]], {f, 4}], {b, 4}, {i, 4}, {e, 4}]];
   {ok1, zeroQ[Csol - Cprinted], zeroQ[Csol - Ccorr], skew}];
 rs = Table[run[], {NTRIALS}];
 record["S4-10", "(4.19)", "C_ba^e can be chosen so that D_a gamma_b = 0 (d_a gamma_b - [Gamma_a,gamma_b] lies in span gamma_e)",
   If[AllTrue[rs[[All, 1]], TrueQ], "holds as printed", "FAILS"], "exact"];
 record["S4-11", "(4.20)", "C_ba^e = g a_ab^e + (1/2) tr[(d_a gamma_b) gamma^e]",
   Which[AllTrue[rs[[All, 2]], TrueQ], "holds as printed",
     AllTrue[rs[[All, 3]], TrueQ], "FAILS as printed; holds after correction", True, "FAILS"],
   "correct, from (4.15) and (4.19): C_ba^e = 2 g a_ab^e + (1/4) tr[(d_a gamma_b) gamma^e] (each printed term is off by a factor 2)"];
 record["S4-12", "(4.24)", "C_{bae} = -C_{eab} (skew in b and e)",
   If[AllTrue[rs[[All, 4]], TrueQ], "holds as printed", "FAILS"], "for the C solved from (4.19), exact"]];

Module[{S = randSL2[], L0 = randSL2[], sig, gU, gL, Lam, Li, L4, dL4, gUe, extraExact, extraPrinted, okE, okP},
  sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
  Lam = lambdaOf[L0, sStd]; Li = Inverse[Lam];
  L4 = four[S . L0 . Inverse[S]]; dL4 = Table[dfour[L4], {4}];
  gUe = Table[(gL[[b]] . gU[[e]] - gU[[e]] . gL[[b]])/2, {b, 4}, {e, 4}];     (* gamma_b^e *)
  (* the part of (1/2)(Lambda^-1)_a^f tr[(d_f gamma_b) gamma^e] that comes from d_f L in gamma = Lambda L gamma L^-1 *)
  extraExact = Table[(1/2) Sum[Li[[a, f]] Tr[(dL4[[f]] . Inverse[L4] . gL[[b]] - gL[[b]] . dL4[[f]] . Inverse[L4]) . gU[[e]]], {f, 4}], {a, 4}, {b, 4}, {e, 4}];
  okE = zeroQ[extraExact - Table[Sum[Li[[a, f]] Tr[gUe[[b, e]] . dL4[[f]] . Inverse[L4]], {f, 4}], {a, 4}, {b, 4}, {e, 4}]];
  extraPrinted = Table[(1/2) Tr[gUe[[b, e]] . (L4 . (-Inverse[L4] . dL4[[a]] . Inverse[L4]))], {a, 4}, {b, 4}, {e, 4}];
  okP = zeroQ[extraExact - extraPrinted];
  record["S4-13", "(4.21)-(4.23)", "the extra (non-tensor) term of (1/2) tr[(d_a gamma_b) gamma^e] under the Lorentz rotation",
   Which[okP, "holds as printed", okE, "FAILS as printed; holds after correction", True, "FAILS"],
   "exact extra term: (Lambda^-1)_a^f tr[gamma_b^e (d_f L) L^-1]; printed +(1/2) tr[gamma_b^e L d_a L^-1] = -(1/2) tr[gamma_b^e (d_a L) L^-1] has the factor -1/2 and the old d_a"]];

Module[{Cm, Cu, lhs17, ok17, okTr},
  Cm = Table[0, {4}, {4}, {4}];
  Do[Cm[[a, e, f]] = rc[]; Cm[[f, e, a]] = -Cm[[a, e, f]], {e, 4}, {a, 1, 3}, {f, a + 1, 4}];
  Cu = Table[Sum[Cm[[a, e, h]] eta[[h, f]], {h, 4}], {a, 4}, {e, 4}, {f, 4}];
  lhs17 = Table[-Sum[Cu[[a, e, f]] eL[[f, b, c, d]] + Cu[[b, e, f]] eL[[a, f, c, d]] + Cu[[c, e, f]] eL[[a, b, f, d]] + Cu[[d, e, f]] eL[[a, b, c, f]], {f, 4}], {e, 4}, {a, 4}, {b, 4}, {c, 4}, {d, 4}];
  okTr = zeroQ[Table[Sum[Cu[[f, e, f]], {f, 4}], {e, 4}]];
  ok17 = zeroQ[lhs17];
  record["S4-14", "(4.25)", "D_e e_abcd = 0 for C skew in its first and third index; C_fe^f = 0",
   If[ok17 && okTr, "holds (sign slip in the printed first line)", "FAILS"],
   "printed first line has + signs; D of a covariant tensor from (4.17) gives - signs; the sum is C_fe^f e_abcd = 0 either way"]];

Module[{test, res},
 test[variant_] := allTrials[Function[{}, Module[{S0 = randSL2[], sig, gU, S4, dS4, psi, dpsi, Gam, Gp, lhs, rhs},
     sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}]; gU = gamU[sig];
     S4 = four[randSL2[]]; dS4 = Table[dfour[S4], {4}];
     psi = Table[rc[], {4}]; dpsi = Table[Table[rc[], {4}], {4}];
     Gam = Table[Sum[rc[] pairG[gU][[b, c]], {b, 4}, {c, 4}], {4}];
     Gp = Switch[variant,
       "printed: + S d_a S^-1", Table[S4 . Gam[[a]] . Inverse[S4] + S4 . (-Inverse[S4] . dS4[[a]] . Inverse[S4]), {a, 4}],
       "corrected: + (d_a S) S^-1", Table[S4 . Gam[[a]] . Inverse[S4] + dS4[[a]] . Inverse[S4], {a, 4}]];
     lhs = Table[(dS4[[a]] . psi + S4 . dpsi[[a]]) - Gp[[a]] . (S4 . psi), {a, 4}];
     rhs = Table[S4 . (dpsi[[a]] - Gam[[a]] . psi), {a, 4}];
     zeroQ[lhs - rhs]]]];
 res = AssociationMap[test, {"printed: + S d_a S^-1", "corrected: + (d_a S) S^-1"}];
 record["S4-15", "(4.30),(4.31)", "gauge (change-of-representation) covariance: D'_a psi' = S D_a psi",
  Which[res["printed: + S d_a S^-1"], "holds as printed", res["corrected: + (d_a S) S^-1"], "FAILS as printed; holds after correction", True, "FAILS"],
  "variants: " <> StringRiffle[KeyValueMap[#1 <> " -> " <> ToString[#2] &, res], "; "]]];

Module[{S0 = randSL2[], sig, gU, gL, gcoup = 7/4, S4, dS4, a, Gam, Gp, aNew, aPr, aCo, gLn},
  sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}];
  S4 = four[randSL2[]]; dS4 = Table[dfour[S4], {4}];
  gU = gamU[sig]; gL = lowerV[gU];
  a = randA[]; Gam = GammaOf[a, gU, gcoup];
  Gp = Table[S4 . Gam[[i]] . Inverse[S4] + dS4[[i]] . Inverse[S4], {i, 4}];      (* corrected (4.31) *)
  gLn = Table[S4 . gL[[b]] . Inverse[S4], {b, 4}];
  aNew = Table[-(1/(4 gcoup)) Tr[pairL[gLn, b, c] . Gp[[i]]], {i, 4}, {b, 4}, {c, 4}];
  aCo = Table[a[[i, b, c]] - (1/(4 gcoup)) Tr[pairL[gLn, b, c] . dS4[[i]] . Inverse[S4]], {i, 4}, {b, 4}, {c, 4}];
  aPr = Table[a[[i, b, c]] - (1/gcoup) Tr[pairL[gLn, b, c] . (S4 . (-Inverse[S4] . dS4[[i]] . Inverse[S4]))], {i, 4}, {b, 4}, {c, 4}];
  record["S4-16", "(4.32)", "a_abc -> a_abc - (1/g) tr[gamma_bc S d_a S^-1]",
   Which[zeroQ[aNew - aPr], "holds as printed", zeroQ[aNew - aCo], "FAILS as printed; holds after correction", True, "FAILS"],
   "correct: a_abc -> a_abc - (1/(4g)) tr[gamma_bc (d_a S) S^-1] (transformed gamma_bc); printed has 1/g and S d_a S^-1 = -(d_a S) S^-1"]];

Module[{S0 = randSL2[], sig, gU, gL, gcoup = 2, S4, dS4, Y, a, Gam, Csol, gU2, gL2, Gp, dgL2, Csol2, Z},
  sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
  S4 = four[randSL2[]]; dS4 = Table[dfour[S4], {4}];
  Y = Table[Z = randsl2[]; four[S0] . blk[Z, -dag[Z]] . Inverse[four[S0]], {4}];
  a = randA[]; Gam = GammaOf[a, gU, gcoup];
  Csol = Table[(1/4) Tr[((Y[[i]] . gL[[b]] - gL[[b]] . Y[[i]]) - (Gam[[i]] . gL[[b]] - gL[[b]] . Gam[[i]])) . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];
  gL2 = Table[S4 . gL[[b]] . Inverse[S4], {b, 4}]; gU2 = Table[S4 . gU[[b]] . Inverse[S4], {b, 4}];
  Gp = Table[S4 . Gam[[i]] . Inverse[S4] + dS4[[i]] . Inverse[S4], {i, 4}];
  dgL2 = Table[(dS4[[i]] . Inverse[S4]) . gL2[[b]] - gL2[[b]] . (dS4[[i]] . Inverse[S4]) + S4 . (Y[[i]] . gL[[b]] - gL[[b]] . Y[[i]]) . Inverse[S4], {i, 4}, {b, 4}];
  Csol2 = Table[(1/4) Tr[(dgL2[[i, b]] - (Gp[[i]] . gL2[[b]] - gL2[[b]] . Gp[[i]])) . gU2[[e]]], {b, 4}, {i, 4}, {e, 4}];
  record["S4-17", "(4.32) text", "the C_abc are invariant under the group (4.30)",
   If[zeroQ[Csol2 - Csol], "holds (with the corrected (4.31))", "FAILS"], "exact"]];

Export["reports/lord/checks_part1_wolfram.tsv", Prepend[results, {"id", "equation", "what", "verdict", "detail"}], "TSV"];
Print["written reports/lord/checks_part1_wolfram.tsv with ", Length[results], " checks"];
