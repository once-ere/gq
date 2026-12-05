(* ::Package:: *)
(* Hard rule A4 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by
   the wolframscript of /Applications/WolframScript.app.  Start it ONLY with:
       code/scripts/wolfram_run.sh code/wolfram/check_model2_pair.wls
   Never start it with the bare command "wolframscript".  (No "#!" first line.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_model2_pair.wls  --  PROJECT gq, second model: the forces between two dark spinors in all spin states,
   exact algebra.  The candidate (see check_model2_algebra.wls): the eight-component dark spinor with the members
   (+) and (-); the gauge bosons of U(1)_V (the zeugon; generator 1 (x) tau3/2; coupling gV; it stays without mass
   when the axial symmetry is broken) and of U(1)_A (the axial boson; generator gammaCh (x) tau3/2; coupling gA;
   mass MA after the first breaking); the potential
       V2' = -(G/2) [ (Psibar Psi)^2 - (Psibar tau3 Psi)^2 + (Psibar i gammaCh tau3 Psi)^2 - (Psibar i gammaCh Psi)^2 ];
   after the first breaking the dark spinor has the mass m (the condensate of Psibar Psi; no rotation of the field
   is needed, because the condensate points along Psibar Psi).

   THE PAIR STATES AND THE MATRIX ELEMENTS are those of the programs of the first model (check_pair_spin1.wls):
     Lam(k) = (1 + h(k)/ek)/2 with h(k) = al.k + be m, be = gamma^0, al_j = gamma^0 gamma^j, ek = sqrt(k^2 + m^2);
     Sing = C gCh with C = i gamma^2 gamma^0; Sig_a = gCh al_a (twice the spin matrix);
     the states of two particles at rest: spin zero  Phi0 = Lam(0).Sing/sqrt2,  spin one  Phi1_a = Lam(0).Sig_a.Sing/sqrt2;
     moving: Phi(k) = (2 ek/(ek+m)) Lam(k).Phi.Lam(-k)^T;
     the wave function of the pair  W = Phi (x) (chi_1 chi_2^T)  with the member chi_1 of particle 1 (momentum k)
     and chi_2 of particle 2 (momentum -k): (+)(-) with chi_1 = (1,0), chi_2 = (0,1); (+)(+) with both (1,0);
     for a force (coupling) x (O)_1 (O')_2 x D(transfer):
        M = coupling x ( D(q-k) dir - D(q+k) exc ),  dir = Tr[ W(q)^dagger . O . W(k) . O'^T ],  exc = Tr[ W(q)^dagger . O . W(k)^T . O'^T ].
     The vertices include the gamma^0 of Psibar: a bilinear Psibar Gamma Psi has the vertex g0.Gamma.
   THE FORCES
     zeugon:      vertices  1 (x) tau3/2  (time component)  and  al_j (x) tau3/2  (space components);
     axial boson: vertices  gCh (x) tau3/2 (time) and  Sig_j (x) tau3/2 = al_j gCh (x) tau3/2 (space);
     the static force of a vector boson of mass M with the time factor T and the space factors S_ij:
        V(p) = g^2 [ T - S_ii - p_i p_j S_ij / M^2 ] / (p^2 + M^2)        (M = 0: no last term; the zeugon);
     V2': M = -G Sum_n eps_n (dir_n - exc_n) with the vertices g0.Gamma_n, Gamma = (1, tau3, i gCh tau3, i gCh),
          eps = (+1, -1, +1, -1).
   CHECKS
     MP1  the four states of two particles at rest are orthonormal; for moving particles (three pairs of
          rational momenta) the four states are orthonormal and Phi0(k) = Lam(k).Sing/sqrt2.
     MP2  the zeugon between two particles at rest: for (+)(-) the density factor is -1/4 in the state of spin
          zero and -1/4 delta_ab in the states of spin one, the space factors vanish, and there is no exchange
          term; for (+)(+) in the state of spin zero the density factor is +1/4 and the exchange factor -1/4.
     MP3  the axial boson between two particles at rest, (+)(-): the time factor vanishes; the space factors are
          S_ij = +(1/4) delta_ij for spin zero and S_ij,ab = -(1/4)(delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai)
          for spin one; no exchange term; between spin zero and spin one the time factor vanishes and the space
          factors are antisymmetric in i, j (no element in the static force, which contains delta_ij and p_i p_j).
     MP4  the static force of the axial boson, (+)(-):
             spin zero: -(gA^2/4)(3 + p^2/MA^2)/(p^2 + MA^2) = -(gA^2/4)[2/(p^2 + MA^2) + 1/MA^2];
             spin one:  (gA^2/4)[delta_ab (1 + p^2/(3 MA^2)) - 2 (p_a p_b - p^2 delta_ab/3)/MA^2]/(p^2 + MA^2);
          and the zeugon gives -(gV^2/4)/p^2 in all four states (static, from MP2).
     MP5  V2' between two particles at rest: M = -2 G in each of the four states of (+)(-) (no element between spin
          zero and spin one); M = 0 for (+)(+) in the state of spin zero.
     MP6  moving particles (three pairs of rational momenta, m = 3/7): for (+)(+) every matrix element of V2'
          vanishes (the potential has no term with two bilinears of the same member); for (+)(-) neither the
          zeugon nor the axial boson has an exchange term.
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_model2_pair.wls   (from the top folder of the repository)
   OUTPUT: reports/model2/pair_checks_wolfram.tsv  (columns: id, what, verdict)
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
gCh = DiagonalMatrix[{-1, -1, 1, 1}];
i4 = IdentityMatrix[4];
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
t3h = sg[[3]]/2;
zT = kp[i4, t3h]; zS = Table[kp[al[[j]], t3h], {j, 3}];          (* zeugon vertices *)
aT = kp[gCh, t3h]; aS = Table[kp[sig[[j]], t3h], {j, 3}];        (* axial boson vertices: g0.(gamma^0 gCh) = gCh; g0.(gamma^j gCh) = al_j gCh = Sig_j *)
b8 = kp[g0, s0];
v2v = {b8 . kp[i4, s0], b8 . kp[i4, sg[[3]]], b8 . kp[I gCh, sg[[3]]], b8 . kp[I gCh, s0]};
v2e = {1, -1, 1, -1};
mV2[wq_, wk_] := -gG Sum[v2e[[n]] (dirC[wq, wk, v2v[[n]], v2v[[n]]] - excC[wq, wk, v2v[[n]], v2v[[n]]]), {n, 4}];

(* the states at rest; m > 0 symbolic *)
assumR = m > 0;
w0 = pairW[phi0[{0, 0, 0}, m], chiP, chiM];
w1 = Table[pairW[phi1[{0, 0, 0}, m, a], chiP, chiM], {a, 3}];
w0pp = pairW[phi0[{0, 0, 0}, m], chiP, chiP];
zq[x_] := Union[Flatten[{Simplify[x, assumR]}]] === {0};

(* MP1 *)
Module[{all = Prepend[w1, w0], ok1, ok2, ks},
  ok1 = And @@ Flatten[Table[zq[Tr[ct[all[[i]]] . all[[j]]] - kd[i, j]], {i, 4}, {j, 4}]];
  ks = {{1/3, 1/5, -1/7}, {2/5, -1/3, 1/4}, {-3/4, 1/2, 2/3}};
  ok2 = And @@ Table[Module[{mm = 3/7, st},
       st = Prepend[Table[phi1[kk, mm, a], {a, 3}], phi0[kk, mm]];
       And @@ Flatten[Table[zeroQ[Tr[ct[st[[i]]] . st[[j]]] - kd[i, j]], {i, 4}, {j, 4}]] &&
        zeroQ[phi0[kk, mm] - lam[kk, mm] . sing/Sqrt[2]]], {kk, ks}];
  record["MP1", "the four pair states at rest are orthonormal; moving (three rational momenta, m = 3/7) they stay orthonormal", ok1 && ok2]];

(* MP2 *)
Module[{okA, okB, okC, okD},
  okA = zq[dirC[w0, w0, zT, zT] + 1/4] && And @@ Flatten[Table[zq[dirC[w1[[b]], w1[[a]], zT, zT] + kd[a, b]/4], {a, 3}, {b, 3}]];
  okB = And @@ Flatten[Table[zq[dirC[w, w, zS[[i]], zS[[j]]]], {w, Prepend[w1, w0]}, {i, 3}, {j, 3}]];
  okC = And @@ Flatten[Table[zq[excC[w, w, o1, o2]], {w, Prepend[w1, w0]}, {o1, Prepend[zS, zT]}, {o2, Prepend[zS, zT]}]];
  okD = zq[dirC[w0pp, w0pp, zT, zT] - 1/4] && zq[excC[w0pp, w0pp, zT, zT] + 1/4];
  record["MP2", "zeugon at rest: (+)(-) density -1/4 (spin 0) and -1/4 delta_ab (spin 1), space factors 0, no exchange; (+)(+) spin 0: density +1/4, exchange -1/4",
   okA && okB && okC && okD]];

(* MP3 *)
ss0 = Table[dirC[w0, w0, aS[[i]], aS[[j]]], {i, 3}, {j, 3}];
ss1 = Table[dirC[w1[[b]], w1[[a]], aS[[i]], aS[[j]]], {b, 3}, {a, 3}, {i, 3}, {j, 3}];
Module[{okA, okB, okC, okD},
  okA = zq[dirC[w0, w0, aT, aT]] && And @@ Flatten[Table[zq[dirC[w1[[b]], w1[[a]], aT, aT]], {a, 3}, {b, 3}]];
  okB = And @@ Flatten[Table[zq[ss0[[i, j]] - kd[i, j]/4], {i, 3}, {j, 3}]] &&
        And @@ Flatten[Table[zq[ss1[[b, a, i, j]] + (kd[a, b] kd[i, j] - kd[b, i] kd[a, j] - kd[b, j] kd[a, i])/4], {a, 3}, {b, 3}, {i, 3}, {j, 3}]];
  okC = And @@ Flatten[Table[zq[excC[w, w, o1, o2]], {w, Prepend[w1, w0]}, {o1, Prepend[aS, aT]}, {o2, Prepend[aS, aT]}]];
  okD = And @@ Flatten[Table[zq[dirC[w0, w1[[a]], aT, aT]] && zq[dirC[w0, w1[[a]], aS[[i]], aS[[j]]] + dirC[w0, w1[[a]], aS[[j]], aS[[i]]]], {a, 3}, {i, 3}, {j, 3}]];
  record["MP3", "axial boson at rest, (+)(-): time factor 0; space factors +(1/4) delta_ij (spin 0) and -(1/4)(delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai) (spin 1); no exchange; spin 0 - spin 1: time 0, space antisymmetric",
   okA && okB && okC && okD]];

(* MP4 *)
Module[{pv = {p1, p2, p3}, p2s, f0, f1, ok0, ok1},
  p2s = pv . pv;
  f0 = gA^2 (0 - Sum[ss0[[i, i]], {i, 3}] - Sum[pv[[i]] pv[[j]] ss0[[i, j]], {i, 3}, {j, 3}]/mA^2)/(p2s + mA^2);
  f1 = Table[gA^2 (0 - Sum[ss1[[b, a, i, i]], {i, 3}] - Sum[pv[[i]] pv[[j]] ss1[[b, a, i, j]], {i, 3}, {j, 3}]/mA^2)/(p2s + mA^2), {b, 3}, {a, 3}];
  ok0 = zq[f0 + (gA^2/4) (2/(p2s + mA^2) + 1/mA^2)];
  ok1 = zq[f1 - Table[(gA^2/4) (kd[a, b] (1 + p2s/(3 mA^2)) - 2 (pv[[a]] pv[[b]] - p2s kd[a, b]/3)/mA^2)/(p2s + mA^2), {b, 3}, {a, 3}]];
  record["MP4", "static force of the axial boson, (+)(-): spin 0  -(gA^2/4)[2/(p^2+MA^2) + 1/MA^2]; spin 1  (gA^2/4)[delta_ab(1 + p^2/(3MA^2)) - 2(p_a p_b - p^2 delta_ab/3)/MA^2]/(p^2+MA^2)",
   ok0 && ok1]];

(* MP5 *)
Module[{okA, okB, okC},
  okA = zq[mV2[w0, w0] + 2 gG] && And @@ Flatten[Table[zq[mV2[w1[[b]], w1[[a]]] + 2 gG kd[a, b]], {a, 3}, {b, 3}]];
  okB = And @@ Table[zq[mV2[w0, w1[[a]]]] && zq[mV2[w1[[a]], w0]], {a, 3}];
  okC = zq[mV2[w0pp, w0pp]];
  record["MP5", "V2' at rest: M = -2G in each of the four states of (+)(-), no element between spin 0 and spin 1; M = 0 for (+)(+) spin 0",
   okA && okB && okC]];

(* MP6 *)
Module[{ks = {{{1/3, 1/5, -1/7}, {2/5, -1/3, 1/4}}, {{-3/4, 1/2, 2/3}, {1/6, 0, -1/2}}, {{0, 0, 1/2}, {1/2, 0, 0}}}, mm = 3/7, ok = True},
  Do[Module[{k = pr[[1]], q = pr[[2]], sk, sq},
     sk = Prepend[Table[phi1[k, mm, a], {a, 3}], phi0[k, mm]];
     sq = Prepend[Table[phi1[q, mm, a], {a, 3}], phi0[q, mm]];
     (* (+)(+): only the state of spin zero is antisymmetric with symmetric isospin when L = 0; test all spin states *)
     ok = ok && And @@ Flatten[Table[zeroQ[mV2[pairW[sq[[i]], chiP, chiP], pairW[sk[[j]], chiP, chiP]] /. gG -> 1], {i, 4}, {j, 4}]];
     ok = ok && And @@ Flatten[Table[zeroQ[excC[pairW[sq[[i]], chiP, chiM], pairW[sk[[j]], chiP, chiM], o1, o2]],
         {i, 4}, {j, 4}, {o1, Join[{zT, aT}, zS, aS]}, {o2, Join[{zT, aT}, zS, aS]}]]], {pr, ks}];
  record["MP6", "moving particles (three pairs of rational momenta, m = 3/7): every matrix element of V2' between (+)(+) states vanishes; for (+)(-) the zeugon and the axial boson have no exchange term", ok]];

Export["reports/model2/pair_checks_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print[If[AllTrue[results, #[[3]] === "verified" &], "ALL CHECKS VERIFIED", "SOME CHECKS FAIL"]];
