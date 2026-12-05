(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_lord_dictionary.wls  --  PROJECT gq, item [7](iv)

   The dictionary between (A) Lord's group of the changes of representation
   of the Pauli algebra, made local, and (B) the SL(2,C) of PROJECT gq: the
   unit bi-quaternions g, acting on the space-time M31, on Dirac spinors and
   on the spinor charges of the Lorentz super-loop.  The program checks, in
   exact arithmetic, every statement of the dictionary:

   D1  M_LL is a homomorphism: M(g h) = M(g) M(h); g -> g~ (complex conjugate)
       is an automorphism of the unit bi-quaternions; so g -> S := M(g~) is an
       isomorphism of groups onto SL(2,C) (Lord's group of the S).
   D2  Lord's 4x4 matrix diag(S, (S^dag)^-1) of (1.22),(4.1) equals the gq
       spinor matrix S_LL(g) = diag(M(g~), M(g)).
   D3  Lord's change of representation sigma^mu -> S sigma^mu S^dag is the
       turning of the canonical frame of M31 by g~:  f_mu -> g~ f_mu g~^dag,
       M(f_mu) = sigma_mu  (context M31, Definition 7.11).
   D4  Lord's partner sigmabar^mu = -eps sigma^mu^T eps is the matrix of the
       conjugate point, and transforms as (S^dag)^-1 sigmabar S^-1.
   D5  Lord's gamma^mu (1.9) equal gq's gamma^mu_LL; Lord's gamma^5 = -gamma^ch_LL.
   D6  Lord's Lorentz matrix Lambda of (1.8) for L = M(g~), in terms of gq's
       L_LL (the relation is found by the program and printed).
   D7  On the spinor charges b e4 of the super-loop, the automorphism with
       (g, v = e0) acts on the Weyl isodoublet psi'_LL(b) = E^-1 M(b)^T by M(g):
       the lower (right-handed) block of S_LL(g), which is Lord's (S^dag)^-1.

   Conventions of gq (context M31): M(e0) = sigma0, M(ej) = -i sigma_j;
   a bi-quaternion b = sum xi_p e_p <-> M(b) = xi0 sigma0 - i xi_j sigma_j.
   Exact unit bi-quaternions are built as products of elements
   ((1-z^2)/(1+z^2)) e0 + (2z/(1+z^2)) ej with complex rational z.
   OUTPUT: standard output and reports/lord/dictionary_wolfram.tsv
   RUN:    code/scripts/wolfram_run.sh code/wolfram/check_lord_dictionary.wls   (from the top folder of the repository)
   =========================================================================== *)

SeedRandom[20261205];
results = {};
record[id_, what_, verdict_, detail_] := (AppendTo[results, {id, what, verdict, detail}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 12], what, "  | ", detail]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};
rq[] := RandomInteger[{-5, 5}]/RandomInteger[{1, 4}];
rc[] := rq[] + I rq[];
dag[m_] := ConjugateTranspose[m];
s0 = IdentityMatrix[2]; sP = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
sStd = Prepend[sP, s0];
eps = {{0, 1}, {-1, 0}};
eta = DiagonalMatrix[{1, -1, -1, -1}];

(* bi-quaternions as coefficient lists {xi0, xi1, xi2, xi3}; product from e_j e_k = -delta_jk e0 + sgn(j,k,l) e_l *)
qmul[{a0_, a1_, a2_, a3_}, {b0_, b1_, b2_, b3_}] := {a0 b0 - a1 b1 - a2 b2 - a3 b3,
   a0 b1 + a1 b0 + a2 b3 - a3 b2, a0 b2 - a1 b3 + a2 b0 + a3 b1, a0 b3 + a1 b2 - a2 b1 + a3 b0};
Mll[{x0_, x1_, x2_, x3_}] := x0 s0 - I (x1 sP[[1]] + x2 sP[[2]] + x3 sP[[3]]);
qbar[{x0_, x1_, x2_, x3_}] := {x0, -x1, -x2, -x3};          (* conjugate *)
qstar[x_] := Conjugate[x];                                   (* complex conjugate: g~ = g* *)
qdag[x_] := Conjugate[qbar[x]];                              (* Hermitian conjugate *)
norm[x_] := Total[x^2];
unit1[z_, axis_] := Module[{v = {(1 - z^2)/(1 + z^2), 0, 0, 0}}, v[[axis + 1]] = 2 z/(1 + z^2); v];
randUnitExact[] := Fold[qmul, {unit1[rc[], 1], unit1[rc[], 2], unit1[rc[], 3], unit1[rc[], 1]}];
blk[a_, b_] := ArrayFlatten[{{a, 0}, {0, b}}];
Sll[g_] := blk[Mll[qstar[g]], Mll[g]];                       (* gq spinor matrix S_LL(g) *)
gammaLL = Table[ArrayFlatten[{{0, sStd[[m]]}, {If[m == 1, s0, -sStd[[m]]], 0}}], {m, 4}];
gammaCh = I gammaLL[[1]] . gammaLL[[2]] . gammaLL[[3]] . gammaLL[[4]];
sbar[m_] := -eps . Transpose[m] . eps;
LordGamma = Table[ArrayFlatten[{{0, sStd[[m]]}, {sbar[sStd[[m]]], 0}}], {m, 4}];
LordG5 = DiagonalMatrix[{1, 1, -1, -1}];
LllC[g_] := Table[(1/2) Tr[sStd[[m]] . Mll[g] . sStd[[n]] . dag[Mll[g]]], {m, 4}, {n, 4}];   (* [L_LL(g)]_{mu nu} *)
lambdaOf[L_] := Module[{K}, K = Table[(1/2) Tr[L . sStd[[n]] . dag[L] . Sum[eta[[r, k]] sbar[sStd[[k]]], {k, 4}]], {n, 4}, {r, 4}];
   Transpose[Inverse[K]]];                                    (* Lambda[[nu, mu]] = Lambda_nu^mu of (1.8) *)

Module[{g = randUnitExact[], h = randUnitExact[], S},
  record["D0", "the random elements are unit bi-quaternions", If[norm[g] == 1 && norm[h] == 1, "verified", "FAILS"], "exact rational coefficients"];
  record["D1", "M(gh) = M(g)M(h); (gh)~ = g~ h~; det M(g~) = 1",
   If[zeroQ[Mll[qmul[g, h]] - Mll[g] . Mll[h]] && zeroQ[qstar[qmul[g, h]] - qmul[qstar[g], qstar[h]]] && Det[Mll[qstar[g]]] == 1, "verified", "FAILS"],
   "so g -> S = M(g~) is a group isomorphism onto SL(2,C)"];
  S = Mll[qstar[g]];
  record["D2", "Lord's diag(S, (S^dag)^-1) = S_LL(g)", If[zeroQ[blk[S, Inverse[dag[S]]] - Sll[g]], "verified", "FAILS"], "with S = M(g~)"];
  Module[{f = {{1, 0, 0, 0}, {0, I, 0, 0}, {0, 0, I, 0}, {0, 0, 0, I}}, turned},
   turned = Table[Mll[qmul[qmul[qstar[g], f[[m]]], qdag[qstar[g]]]], {m, 4}];
   record["D3", "Lord's sigma^mu -> S sigma^mu S^dag is the turning of the canonical frame by g~",
    If[zeroQ[Table[Mll[f[[m]]] - sStd[[m]], {m, 4}]] && zeroQ[turned - Table[S . sStd[[m]] . dag[S], {m, 4}]], "verified", "FAILS"], "M(f_mu) = sigma_mu checked too"];
   record["D4", "sigmabar^mu = M(conjugate of f_mu); it transforms as (S^dag)^-1 sigmabar S^-1",
    If[zeroQ[Table[Mll[qbar[f[[m]]]] - sbar[sStd[[m]]], {m, 4}]] &&
       zeroQ[Table[sbar[S . sStd[[m]] . dag[S]] - Inverse[dag[S]] . sbar[sStd[[m]]] . Inverse[S], {m, 4}]], "verified", "FAILS"], "exact"]];
  record["D5", "Lord's gamma^mu = gq gamma^mu_LL; Lord's gamma^5 = -gamma^ch_LL",
   If[zeroQ[LordGamma - gammaLL] && zeroQ[LordG5 + gammaCh], "verified", "FAILS"], "exact"];
  Module[{Lam = lambdaOf[Mll[qstar[g]]], LL = LllC[g], LLt = LllC[qstar[g]], cands},
   cands = <|"Lambda_nu^mu = [L_LL(g~)]_{mu nu}" -> zeroQ[Lam - Transpose[LLt]],
     "Lambda_nu^mu = [L_LL(g~)]_{nu mu}" -> zeroQ[Lam - LLt],
     "Lambda_nu^mu = [L_LL(g~)^-1]_{mu nu}" -> zeroQ[Lam - Transpose[Inverse[LLt]]],
     "Lambda_nu^mu = [L_LL(g~)^-1]_{nu mu}" -> zeroQ[Lam - Inverse[LLt]],
     "Lambda_nu^mu = [L_LL(g)]_{mu nu}" -> zeroQ[Lam - Transpose[LL]],
     "Lambda_nu^mu = [L_LL(g)^-1]_{nu mu}" -> zeroQ[Lam - Inverse[LL]]|>;
   record["D6", "Lord's Lambda (1.8) for L = M(g~), in terms of gq's L_LL",
    If[Or @@ Values[cands], "found", "FAILS"], "relations that hold: " <> StringRiffle[Keys[Select[cands, TrueQ]], "; "]]];
  Module[{b = {rc[], rc[], rc[], rc[]}, Ell = I PauliMatrix[2], psi},
   psi[x_] := Inverse[Ell] . Transpose[Mll[x]];
   record["D7", "spinor charges: psi'(b gbar) = M(g) psi'(b), the right-handed block of S_LL(g) = Lord's (S^dag)^-1",
    If[zeroQ[psi[qmul[b, qbar[g]]] - Mll[g] . psi[b]] && zeroQ[Mll[g] - Inverse[dag[S]]], "verified", "FAILS"], "exact, random b"]]];

Export["reports/lord/dictionary_wolfram.tsv", Prepend[results, {"id", "what", "verdict", "detail"}], "TSV"];
Print["written reports/lord/dictionary_wolfram.tsv"];
