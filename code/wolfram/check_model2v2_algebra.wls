(* ::Package:: *)
(* Hard rule A4 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by
   the wolframscript of /Applications/WolframScript.app.  Start it ONLY with:
       code/scripts/wolfram_run.sh code/wolfram/check_model2v2_algebra.wls
   Never start it with the bare command "wolframscript".  (No "#!" first line, so that it cannot be started as a
   command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_model2v2_algebra.wls  --  PROJECT gq, second model, VERSION 2 OF THE POTENTIAL.

   WHY.  Version 1 of the potential of the second model, V2' = -2 G [S+ S- - P+ P-], leaves no light field: the only
   continuous symmetry that its vacuum breaks is the gauged U(1)_A, whose would-be Goldstone boson the zeugon (the
   boson of U(1)_A) absorbs.  So version 1 has no candidate for dark energy, and the task prescribes a change of the
   potential.  Version 2 is
       V2 = -G_1 [ S+^2 + P+^2 + S-^2 + P-^2 ] - 2 G_x [ S+ S- - P+ P- ],
   S+- = Psibar Pi+- Psi, P+- = Psibar i gammaCh Pi+- Psi (Pi+- the projectors on the members (+) and (-)), G_1 > 0,
   G_x > 0 very small.  The term with G_1 is invariant under a second axial rotation, U(1)_5: Psi -> Exp[i b gammaCh
   (x) 1_2] Psi (both members by the same angle); the term with G_x is not.  So the vacuum breaks U(1)_5 as well, and
   its would-be Goldstone boson, the axial mode, has a mass that vanishes with G_x: the candidate for dark energy.
   This program tests the algebra of version 2 exactly.

   CONVENTIONS: those of check_model2_algebra.wls and check_model2_pair.wls (chiral basis, gammaCh = diag(-1,-1,1,1),
   Psibar = Psi^dagger gamma^0 (x) 1_2, a bilinear Psibar M Psi written by its 8x8 matrix M, the transformed
   bilinear matrix Ub.M.U with Ub = g0 U^dagger g0).

   CHECKS (each prints "verified" or "FAILS"; the table reports/model2v2/algebra_wolfram.tsv records them)
     MV1  under U(1)_5 with the angle b both pairs (S+, P+) and (S-, P-) turn by the angle 2b in the same sense:
              S -> Cos[2b] S + Sin[2b] P,  P -> -Sin[2b] S + Cos[2b] P;
          hence S+^2 + P+^2 + S-^2 + P-^2 is invariant under U(1)_5 (and, by check MA9 of check_model2_algebra.wls,
          under U(1)_A and U(1)_V), while S+ S- - P+ P- turns into Cos[4b] (S+ S- - P+ P-) + Sin[4b] (S+ P- + P+ S-):
          not invariant (for b = Pi/8 it becomes S+ P- + P+ S-); the mass term (S+ + S-) is not invariant either.
     MV2  the identity  (Psibar Psi)^2 + (Psibar tau_3 Psi)^2 + (Psibar i gammaCh Psi)^2 + (Psibar i gammaCh tau_3 Psi)^2
          = 2 (S+^2 + S-^2 + P+^2 + P-^2)  as quadratic forms in the bilinears; so the first term of V2 is
          -(G_1/2) times the left side.
     MV3  on the vacuum manifold S+- = v Cos[th+-], P+- = v Sin[th+-]:  V2 = -2 G_1 v^2 - 2 G_x v^2 Cos[th+ + th-];
          U(1)_A shifts (th+, th-) by (a, -a) and leaves th+ + th- alone (the direction the zeugon absorbs); U(1)_5
          shifts both by 2b, so th+ + th- by 4b: the potential of the axial mode is -2 G_x v^2 Cos[th+ + th-], with its
          minimum at th+ + th- = 0 for G_x > 0 and a mass that vanishes with G_x.
     MV4  the contact between two dark spinors at rest (pair states of check_model2_pair.wls; matrix element of
          V2 between two-particle states = -G_1 sum_n (dir - exc) over the four bilinears of the first term, plus
          -G_x sum_n eps_n (dir - exc) over those of the second, eps = (1, -1, 1, -1)):
            (+)(+) spin zero: -4 G_1 (both orderings of the identical particles counted; direct part alone -2 G_1);
            (+)(+) spin one, no orbital angular momentum: 0 (the state of two identical fermions vanishes);
            (+)(-): the first term gives 0 in all four spin states; the second gives -2 G_x delta (as check MP5).
   =========================================================================== *)

results = {};
record[id_, what_, ok_] := Module[{v = If[TrueQ[ok], "verified", "FAILS"]},
   AppendTo[results, {id, what, v}]; Print[StringPadRight[id, 5], StringPadRight[v, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
kd[a_, b_] := KroneckerDelta[a, b];
kp[a_, b_] := KroneckerProduct[a, b];
s0 = IdentityMatrix[2]; sg = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]}; z2 = ConstantArray[0, {2, 2}];
g0 = ArrayFlatten[{{z2, s0}, {s0, z2}}];
gs = Table[ArrayFlatten[{{z2, sg[[j]]}, {-sg[[j]], z2}}], {j, 3}];
gCh = I g0 . gs[[1]] . gs[[2]] . gs[[3]];
i4 = IdentityMatrix[4]; i8 = IdentityMatrix[8];
G0 = kp[g0, s0];
uOf[t_, a_] := MatrixExp[I a t];
bar[u_] := G0 . ConjugateTranspose[u] . G0;
bil[m_, u_] := ComplexExpand[bar[u] . m . u];
pp = kp[i4, {{1, 0}, {0, 0}}]; pmn = kp[i4, {{0, 0}, {0, 1}}];
sP = pp; sMm = pmn; pP = I kp[gCh, s0] . pp; pMm = I kp[gCh, s0] . pmn;
t5 = kp[gCh, s0]; tA = kp[gCh, sg[[3]]/2]; tV = kp[i4, sg[[3]]/2];

(* MV1 *)
Module[{u5 = uOf[t5, b], rot, okRot, okQ1, okQx, okMass},
  rot[sx_, px_] := zeroQ[bil[sx, u5] - (Cos[2 b] sx + Sin[2 b] px)] && zeroQ[bil[px, u5] - (-Sin[2 b] sx + Cos[2 b] px)];
  okRot = rot[sP, pP] && rot[sMm, pMm];
  (* transformed values of (S+, S-, P+, P-) = (u1, u2, u3, u4) *)
  With[{t1 = Cos[2 b] u1 + Sin[2 b] u3, t2 = Cos[2 b] u2 + Sin[2 b] u4, t3 = -Sin[2 b] u1 + Cos[2 b] u3, t4 = -Sin[2 b] u2 + Cos[2 b] u4},
   okQ1 = Simplify[t1^2 + t2^2 + t3^2 + t4^2 - (u1^2 + u2^2 + u3^2 + u4^2)] === 0;
   okQx = Simplify[TrigExpand[(t1 t2 - t3 t4) - (Cos[4 b] (u1 u2 - u3 u4) + Sin[4 b] (u1 u4 + u3 u2))]] === 0 &&
     Simplify[((t1 t2 - t3 t4) /. b -> Pi/8) - (u1 u4 + u3 u2)] === 0];
  okMass = ! zeroQ[(bil[sP + sMm, u5] - (sP + sMm)) /. b -> Pi/4];
  record["MV1", "U(1)_5 (generator gammaCh(x)1): (S+,P+) and (S-,P-) turn by 2b in the same sense; S+^2+P+^2+S-^2+P-^2 invariant; S+S- - P+P- -> Cos[4b](S+S- - P+P-) + Sin[4b](S+P- + P+S-), for b = Pi/8 equal to S+P- + P+S-; the mass term not invariant",
   okRot && okQ1 && okQx && okMass]];

(* MV2 *)
Module[{xs = {sP, sMm, pP, pMm}, quad, x},
  quad[m_] := Module[{c = Table[cc[j], {j, 4}], sol}, sol = Solve[Thread[Flatten[Sum[c[[j]] xs[[j]], {j, 4}] - m] == 0], c];
     If[sol === {}, $Failed, c /. First[sol]]];
  x = {quad[kp[i4, s0]], quad[kp[i4, sg[[3]]]], quad[kp[I gCh, s0]], quad[kp[I gCh, sg[[3]]]]};
  record["MV2", "(Psibar Psi)^2 + (Psibar tau3 Psi)^2 + (Psibar i gCh Psi)^2 + (Psibar i gCh tau3 Psi)^2 = 2 (S+^2 + S-^2 + P+^2 + P-^2)",
   FreeQ[x, $Failed] && Expand[Total[(# . {u1, u2, u3, u4})^2 & /@ x] - 2 (u1^2 + u2^2 + u3^2 + u4^2)] === 0]];

(* MV3 *)
Module[{v2, sub},
  v2 = -g1 (u1^2 + u3^2 + u2^2 + u4^2) - 2 gx (u1 u2 - u3 u4);
  sub = {u1 -> v Cos[thp], u3 -> v Sin[thp], u2 -> v Cos[thm], u4 -> v Sin[thm]};
  record["MV3", "on the vacuum manifold: V2 = -2 G_1 v^2 - 2 G_x v^2 Cos[th+ + th-]; U(1)_A: (th+, th-) -> (th+ + a, th- - a) leaves it; U(1)_5: both + 2b changes th+ + th- by 4b",
   Simplify[TrigReduce[(v2 /. sub) - (-2 g1 v^2 - 2 gx v^2 Cos[thp + thm])]] === 0 &&
    Simplify[(Cos[thp + thm] /. {thp -> thp + a, thm -> thm - a}) - Cos[thp + thm]] === 0 &&
    Simplify[(Cos[thp + thm] /. {thp -> thp + 2 bb, thm -> thm + 2 bb}) - Cos[thp + thm + 4 bb]] === 0]];

(* MV4: the pair states of check_model2_pair.wls *)
cLL = I gs[[2]] . g0; sing = cLL . gCh;
al = Table[g0 . gs[[j]], {j, 3}]; be = g0;
sig = Table[gCh . al[[a]], {a, 3}];
ct[w_] := ConjugateTranspose[w];
h[kk_, m_] := Sum[kk[[j]] al[[j]], {j, 3}] + m be;
lam[kk_, m_] := (i4 + h[kk, m]/Sqrt[kk . kk + m^2])/2;
phi0[kk_, m_] := lam[kk, m] . sing/Sqrt[2];
phi1[kk_, m_, a_] := Module[{e = Sqrt[kk . kk + m^2]}, (2 e/(e + m)) lam[kk, m] . (lam[{0, 0, 0}, m] . sig[[a]] . sing/Sqrt[2]) . Transpose[lam[-kk, m]]];
chiP = {1, 0}; chiM = {0, 1};
pairW[phi_, c1_, c2_] := kp[phi, Outer[Times, c1, c2]];
dirC[wq_, wk_, o_, op_] := Tr[ct[wq] . o . wk . Transpose[op]];
excC[wq_, wk_, o_, op_] := Tr[ct[wq] . o . Transpose[wk] . Transpose[op]];
b8 = kp[g0, s0];
v1v = {b8 . kp[i4, s0], b8 . kp[i4, sg[[3]]], b8 . kp[I gCh, s0], b8 . kp[I gCh, sg[[3]]]};
vxv = {b8 . kp[i4, s0], b8 . kp[i4, sg[[3]]], b8 . kp[I gCh, sg[[3]]], b8 . kp[I gCh, s0]}; vxe = {1, -1, 1, -1};
mV1[wq_, wk_] := -g1 Sum[dirC[wq, wk, v1v[[n]], v1v[[n]]] - excC[wq, wk, v1v[[n]], v1v[[n]]], {n, 4}];
mV1dir[wq_, wk_] := -g1 Sum[dirC[wq, wk, v1v[[n]], v1v[[n]]], {n, 4}];
mVx[wq_, wk_] := -gx Sum[vxe[[n]] (dirC[wq, wk, vxv[[n]], vxv[[n]]] - excC[wq, wk, vxv[[n]], vxv[[n]]]), {n, 4}];
assumR = m > 0;
zq[x_] := Union[Flatten[{Simplify[x, assumR]}]] === {0};
Module[{w0 = pairW[phi0[{0, 0, 0}, m], chiP, chiM], w1 = Table[pairW[phi1[{0, 0, 0}, m, a], chiP, chiM], {a, 3}],
    w0pp = pairW[phi0[{0, 0, 0}, m], chiP, chiP], w1pp = Table[pairW[phi1[{0, 0, 0}, m, a], chiP, chiP], {a, 3}], okA, okB, okC, okD},
  okA = zq[mV1[w0pp, w0pp] + 4 g1] && zq[mV1dir[w0pp, w0pp] + 2 g1];
  okB = And @@ Flatten[Table[zq[mV1[w1pp[[bb]], w1pp[[a]]]], {a, 3}, {bb, 3}]];
  okC = zq[mV1[w0, w0]] && And @@ Flatten[Table[zq[mV1[w1[[bb]], w1[[a]]]] && zq[mV1[w0, w1[[a]]]], {a, 3}, {bb, 3}]];
  okD = zq[mVx[w0, w0] + 2 gx] && And @@ Flatten[Table[zq[mVx[w1[[bb]], w1[[a]]] + 2 gx kd[a, bb]], {a, 3}, {bb, 3}]] && zq[mVx[w0pp, w0pp]];
  record["MV4", "contact at rest: (+)(+) spin 0: -4 G_1 (direct part -2 G_1); (+)(+) spin 1 (L = 0): 0; (+)(-): the term with G_1 gives 0 in all spin states, the term with G_x gives -2 G_x delta (and 0 for (+)(+))",
   okA && okB && okC && okD]];

Quiet[CreateDirectory["reports/model2v2"]];
Export["reports/model2v2/algebra_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print[If[AllTrue[results, #[[3]] === "verified" &], "ALL CHECKS VERIFIED", "SOME CHECKS FAIL"]];
