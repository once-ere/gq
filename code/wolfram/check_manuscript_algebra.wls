(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_manuscript_algebra.wls -- PROJECT gq, item [8]: exact checks of the algebra of Section II and of
   the worked examples of Appendix C of the manuscript "Toward Quantum Gravity" (checks E1 to E13).

   The same thirteen checks are made, independently and also in exact arithmetic, by the Rust program
   algebra_check.  Here the statements that are polynomial identities are verified with SYMBOLS (they then
   hold for all values), the others with exact rational numbers drawn at random with a fixed seed.

   CONVENTIONS (those of the manuscript)
     a bi-quaternion is the list {xi0, xi1, xi2, xi3} of its complex coefficients;
       e_j e_k = -delta_jk e0 + sgn(j,k,l) e_l
     bar: signs of xi1..xi3 changed;  star: every coefficient conjugated;  dagger = star of bar;
     norm N = xi0^2 + xi1^2 + xi2^2 + xi3^2 (squares, not moduli)
     M(b) = xi0 s0 - I (xi1 s1 + xi2 s2 + xi3 s3)           (s: Pauli matrices)
     a bi-octonion is the pair {a, b} of bi-quaternions, a + b e4, with the rule of Cayley and Dickson
       {a, b} {c, d} = {a c - bar(d) b, d a + b bar(c)};   e4 = {0, e0}, e5 = {0, e1}, e6 = {0, e2}, e7 = {0, e3}
     automorphism phi[g, v][{a, b}] = {g a bar(g), v b bar(g)}
     matrix of a spinor charge psi'(b) = Inverse[E] . Transpose[M(b)],  E = {{0, 1}, {-1, 0}}
     Lorentz matrix L(g)[[mu, nu]] = (1/2) Tr[s_mu . M(g) . s_nu . ConjugateTranspose[M(g)]]
     Dirac matrices: gamma^0 = {{0, 1}, {1, 0}} (blocks), gamma^j = {{0, s_j}, {-s_j, 0}};  S(g) = diag(M(star g), M(g))

   OUTPUT: reports/manuscript/algebra_wolfram.tsv (id, what, verdict)
   RUN:    code/scripts/wolfram_run.sh code/wolfram/check_manuscript_algebra.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
SetAttributes[record, HoldAll];
record[id_, what_, okExpr_] := Module[{ok = TimeConstrained[okExpr, 200, "late"], verdict},
   verdict = Which[ok === "late", "NOT FINISHED in 200 s", TrueQ[ok], "verified", True, "FAILS"];
   AppendTo[results, {id, what, verdict}]; Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]];
zeroQ[x_] := Union[Flatten[{Expand[x]}]] === {0};
SeedRandom[20261205];

(* ---- bi-quaternions ---- *)
qmul[a_, b_] := {a[[1]] b[[1]] - a[[2]] b[[2]] - a[[3]] b[[3]] - a[[4]] b[[4]],
   a[[1]] b[[2]] + a[[2]] b[[1]] + a[[3]] b[[4]] - a[[4]] b[[3]],
   a[[1]] b[[3]] - a[[2]] b[[4]] + a[[3]] b[[1]] + a[[4]] b[[2]],
   a[[1]] b[[4]] + a[[2]] b[[3]] - a[[3]] b[[2]] + a[[4]] b[[1]]};
qbar[a_] := {a[[1]], -a[[2]], -a[[3]], -a[[4]]};
qstar[a_] := Conjugate[a];
qdag[a_] := qstar[qbar[a]];
qnorm[a_] := a . a;
qinv[a_] := qbar[a]/qnorm[a];
qe[p_] := UnitVector[4, p + 1];
mLL[b_] := {{b[[1]] - I b[[4]], -I b[[2]] - b[[3]]}, {-I b[[2]] + b[[3]], b[[1]] + I b[[4]]}};
sig[0] = IdentityMatrix[2]; sig[k_] := PauliMatrix[k];
eLL = {{0, 1}, {-1, 0}};
psiPrime[b_] := Inverse[eLL] . Transpose[mLL[b]];
etaM = DiagonalMatrix[{1, -1, -1, -1}];
lor[g_] := Table[Tr[sig[mu] . mLL[g] . sig[nu] . ConjugateTranspose[mLL[g]]]/2, {mu, 0, 3}, {nu, 0, 3}];
pointOf[x_] := {x[[1]], I x[[2]], I x[[3]], I x[[4]]};
(* ---- bi-octonions ---- *)
omul[{a_, b_}, {c_, d_}] := {qmul[a, c] - qmul[qbar[d], b], qmul[d, a] + qmul[b, qbar[c]]};
obar[{a_, b_}] := {qbar[a], -b};
onorm[{a_, b_}] := qnorm[a] + qnorm[b];
zeroH = {0, 0, 0, 0};
oe[p_] := If[p < 4, {qe[p], zeroH}, {zeroH, qe[p - 4]}];
ocomm[x_, y_] := omul[x, y] - omul[y, x];
ojac[x_, y_, z_] := ocomm[ocomm[x, y], z] + ocomm[ocomm[y, z], x] + ocomm[ocomm[z, x], y];
phi[g_, v_][{a_, b_}] := {qmul[qmul[g, a], qbar[g]], qmul[qmul[v, b], qbar[g]]};
(* ---- Dirac matrices ---- *)
gam[0] = ArrayFlatten[{{0, sig[0]}, {sig[0], 0}}]; gam[k_] := ArrayFlatten[{{0, sig[k]}, {-sig[k], 0}}];
sLL[g_] := ArrayFlatten[{{mLL[qstar[g]], 0}, {0, mLL[g]}}];
gch = I gam[0] . gam[1] . gam[2] . gam[3];
cLL = I gam[2] . gam[0];
sing = cLL . gch;
(* ---- random exact elements ---- *)
rg[] := RandomInteger[{-2, 2}] + I RandomInteger[{-2, 2}];
rH[] := Table[rg[], 4];
rO[] := {rH[], rH[]};
rf[] := (RandomInteger[{-1, 1}] + I RandomInteger[{-1, 1}])/RandomInteger[{2, 3}];
unitH[] := Module[{u = {0, rf[], rf[], rf[]}}, While[qnorm[qe[0] - u] === 0, u = {0, rf[], rf[], rf[]}]; qmul[qe[0] + u, qinv[qe[0] - u]]];
unitQ[] := Module[{u = {0, RandomInteger[{-2, 2}]/RandomInteger[{2, 3}], RandomInteger[{-2, 2}]/RandomInteger[{2, 3}], RandomInteger[{-2, 2}]/RandomInteger[{2, 3}]}},
   qmul[qe[0] + u, qinv[qe[0] - u]]];
unitO[] := Module[{u, den},
   u = {{0, rf[], 0, rf[]}, {rf[], 0, rf[], 0}};
   While[onorm[oe[0] - u] === 0, u = {{0, rf[], 0, rf[]}, {rf[], 0, rf[], 0}}];
   den = oe[0] - u; omul[oe[0] + u, obar[den]/onorm[den]]];
(* the two elements of the worked examples *)
gEx = {5/4, 0, 0, 3 I/4};       (* the boost *)
vEx = {3/5, 0, 4/5, 0};         (* the isospin rotation *)
(* symbolic elements *)
symH[s_] := Table[Symbol[s <> ToString[k]], {k, 0, 3}];
symO[s_] := {symH[s <> "a"], symH[s <> "b"]};

(* ---- E1 ---- *)
record["E1", "quaternion units obey e_j e_k = -delta e0 + sgn e_l; M is multiplicative; det M(b) = N(b); M(b^dagger) = M(b)^dagger; b bar(b) = N(b) e0; associativity (the polynomial identities with symbols)",
  Module[{b = symH["b"], c = symH["c"], d = symH["d"], r = rH[]},
   And @@ Flatten[Table[qmul[qe[j], qe[k]] === If[j == k, -qe[0], Signature[{j, k, 6 - j - k}] qe[6 - j - k]], {j, 3}, {k, 3}]] &&
    zeroQ[mLL[qmul[b, c]] - mLL[b] . mLL[c]] && zeroQ[Det[mLL[b]] - qnorm[b]] &&
    zeroQ[qmul[b, qbar[b]] - qnorm[b] qe[0]] && zeroQ[qmul[qmul[b, c], d] - qmul[b, qmul[c, d]]] &&
    mLL[qdag[r]] === ConjugateTranspose[mLL[r]]]];

(* ---- E2 ---- *)
record["E2", "unit bi-quaternions: N = 1, inverse = conjugate, det M = 1, M(g~) = (M(g)^dagger)^-1; real ones are unitary; example g = 5/4 e0 + 3/4 i e3 has M(g) = diag(2, 1/2), M(g~) = diag(1/2, 2)",
  qnorm[gEx] === 1 && mLL[gEx] === DiagonalMatrix[{2, 1/2}] && mLL[qstar[gEx]] === DiagonalMatrix[{1/2, 2}] &&
   And @@ Table[Module[{u = unitH[], w = unitQ[]},
      qnorm[u] === 1 && qmul[u, qbar[u]] === qe[0] && Det[mLL[u]] === 1 &&
       mLL[qstar[u]] === Inverse[ConjugateTranspose[mLL[u]]] &&
       qnorm[w] === 1 && Im[w] === {0, 0, 0, 0} && mLL[w] . ConjugateTranspose[mLL[w]] === IdentityMatrix[2]], {5}]];

(* ---- E3 ---- *)
record["E3", "M31: N(x) = interval = det M(x); x -> g x g^dagger keeps M31 and the interval and is the matrix L(g); L^T eta L = eta; L(gh) = L(g)L(h); L(-g) = L(g); example boost with 17/8, 15/8 maps (5,1,2,2) to (115/8,1,2,109/8), interval 16; frames stay frames",
  Module[{x = symH["x"], frame, turned, u, pol},
   zeroQ[qnorm[pointOf[x]] - x . etaM . x] && zeroQ[Det[mLL[pointOf[x]]] - x . etaM . x] &&
    And @@ Table[Module[{g = unitH[], h = unitH[], xr = Table[RandomInteger[{-5, 5}]/RandomInteger[{1, 3}], 4], img, l},
       img = qmul[qmul[g, pointOf[xr]], qdag[g]]; l = lor[g];
       qdag[img] === img && qnorm[img] === qnorm[pointOf[xr]] && Im[Flatten[l]] === ConstantArray[0, 16] &&
        {img[[1]], -I img[[2]], -I img[[3]], -I img[[4]]} === l . xr &&
        Transpose[l] . etaM . l === etaM && lor[qmul[g, h]] === l . lor[h] && lor[-g] === l], {5}] &&
    lor[gEx] === {{17/8, 0, 0, 15/8}, {0, 1, 0, 0}, {0, 0, 1, 0}, {15/8, 0, 0, 17/8}} &&
    qmul[qmul[gEx, pointOf[{5, 1, 2, 2}]], qdag[gEx]] === pointOf[{115/8, 1, 2, 109/8}] &&
    {5, 1, 2, 2} . etaM . {5, 1, 2, 2} === 16 && {115/8, 1, 2, 109/8} . etaM . {115/8, 1, 2, 109/8} === 16 &&
    (frame = Table[If[mu == 0, qe[0], I qe[mu]], {mu, 0, 3}]; u = unitH[];
     turned = Table[qmul[qmul[qstar[u], f], qdag[qstar[u]]], {f, frame}];
     pol[fr_] := Table[(qnorm[fr[[m]] + fr[[n]]] - qnorm[fr[[m]]] - qnorm[fr[[n]]])/2, {m, 4}, {n, 4}];
     Table[mLL[frame[[m + 1]]], {m, 0, 3}] === Table[sig[m], {m, 0, 3}] && pol[frame] === etaM && pol[turned] === etaM)]];

(* ---- E4 ---- *)
record["E4", "octonions by the rule of Cayley and Dickson: the seven triples; (e1 e2) e4 = e7, e1 (e2 e4) = -e7; exactly 168 of the 512 triples of units do not associate; alternativity, the three Moufang identities and N(xy) = N(x)N(y) (alternativity and the norm with symbols, the Moufang identities for random bi-octonions)",
  Module[{x = symO["x"], y = symO["y"], triples = {{1, 2, 3}, {1, 4, 5}, {2, 4, 6}, {3, 4, 7}, {1, 7, 6}, {2, 5, 7}, {3, 6, 5}}, count},
   count = Count[Flatten[Table[omul[omul[oe[p], oe[q]], oe[r]] =!= omul[oe[p], omul[oe[q], oe[r]]], {p, 0, 7}, {q, 0, 7}, {r, 0, 7}]], True];
   And @@ (omul[oe[#[[1]]], oe[#[[2]]]] === oe[#[[3]]] && omul[oe[#[[2]]], oe[#[[3]]]] === oe[#[[1]]] && omul[oe[#[[3]]], oe[#[[1]]]] === oe[#[[2]]] & /@ triples) &&
    And @@ Table[omul[oe[p], oe[p]] === -oe[0], {p, 1, 7}] &&
    And @@ Flatten[Table[If[p == q, True, omul[oe[p], oe[q]] === -omul[oe[q], oe[p]]], {p, 1, 7}, {q, 1, 7}]] &&
    omul[omul[oe[1], oe[2]], oe[4]] === oe[7] && omul[oe[1], omul[oe[2], oe[4]]] === -oe[7] && count === 168 &&
    zeroQ[omul[omul[x, x], y] - omul[x, omul[x, y]]] && zeroQ[omul[omul[x, y], y] - omul[x, omul[y, y]]] &&
    zeroQ[onorm[omul[x, y]] - onorm[x] onorm[y]] && zeroQ[omul[x, obar[x]] - onorm[x] oe[0]] &&
    And @@ Table[Module[{a = rO[], b = rO[], c = rO[]},
       omul[c, omul[a, omul[c, b]]] === omul[omul[omul[c, a], c], b] && omul[omul[omul[b, c], a], c] === omul[b, omul[c, omul[a, c]]] &&
        omul[omul[c, a], omul[b, c]] === omul[omul[c, omul[a, b]], c]], {4}]]];

(* ---- E5 ---- *)
record["E5", "the sixteen octonions +-e_p are closed under the product, every row and column of their table is a permutation, and the three Moufang identities hold on all 16^3 triples; unit bi-octonions: products have norm 1, inverse = conjugate, the two divisions; example w = 3/5 e0 + 4/5 e4",
  Module[{six = Flatten[Table[{oe[p], -oe[p]}, {p, 0, 7}], 1], w, x, gw, wg},
   And @@ Table[Sort[Table[omul[a, b], {b, six}]] === Sort[six] && Sort[Table[omul[b, a], {b, six}]] === Sort[six], {a, six}] &&
    And @@ Flatten[Table[
       omul[c, omul[a, omul[c, b]]] === omul[omul[omul[c, a], c], b] && omul[omul[omul[b, c], a], c] === omul[b, omul[c, omul[a, c]]] &&
        omul[omul[c, a], omul[b, c]] === omul[omul[c, omul[a, b]], c], {a, six}, {b, six}, {c, six}]] &&
    omul[oe[1], oe[4]] === oe[5] && omul[oe[2], oe[5]] === oe[7] && omul[oe[1], oe[7]] === oe[6] && omul[oe[1], oe[2]] === oe[3] &&
    omul[oe[3], oe[1]] === oe[2] && omul[oe[2], oe[4]] === oe[6] && omul[oe[3], oe[4]] === oe[7] && omul[oe[1], oe[6]] === -oe[7] &&
    omul[oe[4], oe[5]] === oe[1] && omul[oe[4], oe[1]] === -oe[5] &&
    And @@ Table[Module[{w1 = unitO[], w2 = unitO[], y = rO[]},
       onorm[w1] === 1 && onorm[omul[w1, w2]] === 1 && omul[w1, obar[w1]] === oe[0] &&
        omul[obar[w1], omul[w1, y]] === y && omul[omul[y, w1], obar[w1]] === y], {3}] &&
    (w = 3/5 oe[0] + 4/5 oe[4]; x = omul[obar[w], oe[1]]; gw = omul[{gEx, zeroH}, w]; wg = omul[w, {gEx, zeroH}];
     onorm[w] === 1 && x === 3/5 oe[1] + 4/5 oe[5] && omul[w, x] === oe[1] &&
      gw === {3/5 gEx, 4/5 gEx} && wg === {3/5 gEx, 4/5 qbar[gEx]} && gw =!= wg)]];

(* ---- E6 ---- *)
record["E6", "tangent algebra: [u, b e4] = 2 (b u) e4; [b e4, b' e4] = bar(b) b' - bar(b') b, an imaginary bi-quaternion (both with symbols); [e4, e5] = 2 e1; the Jacobi sum of (e1, e2, e4) is 12 e7, of (e4, e5, e6) is -12 e7; the Jacobi sums of all triples of units span all 7 imaginary directions",
  Module[{b = symH["b"], c = symH["c"], u = {0, uu1, uu2, uu3}, br, rk},
   br = qmul[qbar[b], c] - qmul[qbar[c], b];
   rk = MatrixRank[Flatten[Table[Flatten[ojac[oe[p], oe[q], oe[r]]], {p, 1, 7}, {q, 1, 7}, {r, 1, 7}], 2]];
   zeroQ[ocomm[{u, zeroH}, {zeroH, b}] - {zeroH, 2 qmul[b, u]}] &&
    zeroQ[ocomm[{zeroH, b}, {zeroH, c}] - {br, zeroH}] && zeroQ[br[[1]]] &&
    ocomm[oe[4], oe[5]] === 2 oe[1] && ojac[oe[1], oe[2], oe[4]] === 12 oe[7] && ojac[oe[4], oe[5], oe[6]] === -12 oe[7] && rk === 7]];

(* ---- E7 ---- *)
record["E7", "phi_{g,v}(a + b e4) = g a bar(g) + (v b bar(g)) e4 respects the product and the norm; phi_{g,v} phi_{h,v'} = phi_{gh,vv'}; on unit bi-quaternions it is h -> g h g^-1; the rotation by 2 pi is +1 on bi-quaternions and -1 on spinor charges; g (b e4) bar(g) = (b g g) e4",
  And @@ Table[Module[{g = unitH[], v = unitQ[], h = unitH[], vp = unitQ[], x = rO[], y = rO[], b = rH[]},
     phi[g, v][omul[x, y]] === omul[phi[g, v][x], phi[g, v][y]] && onorm[phi[g, v][x]] === onorm[x] &&
      phi[g, v][phi[h, vp][x]] === phi[qmul[g, h], qmul[v, vp]][x] &&
      phi[g, qe[0]][{h, zeroH}] === {qmul[qmul[g, h], qinv[g]], zeroH} &&
      phi[-qe[0], qe[0]][x] === {x[[1]], -x[[2]]} &&
      omul[omul[{g, zeroH}, {zeroH, b}], {qbar[g], zeroH}] === {zeroH, qmul[qmul[b, g], g]} &&
      omul[{g, zeroH}, omul[{zeroH, b}, {qbar[g], zeroH}]] === {zeroH, qmul[qmul[b, g], g]}], {4}]];

(* ---- E8 ---- *)
record["E8", "spinor charges: psi'(b bar(g)) = M(g) psi'(b) and psi'(v b) = psi'(b) M(v)^T; examples: psi'(e0) = [[0,-1],[1,0]], the boost sends e4 to 5/4 e4 - 3/4 i e7 with psi' = [[0,-2],[1/2,0]], psi'(v) = [[4/5,-3/5],[3/5,4/5]]",
  And @@ Table[Module[{b = rH[], g = unitH[], v = unitQ[]},
      psiPrime[qmul[b, qbar[g]]] === mLL[g] . psiPrime[b] && psiPrime[qmul[v, b]] === psiPrime[b] . Transpose[mLL[v]]], {5}] &&
   psiPrime[qe[0]] === {{0, -1}, {1, 0}} && {zeroH, qmul[qe[0], qbar[gEx]]} === 5/4 oe[4] - 3 I/4 oe[7] &&
   psiPrime[qbar[gEx]] === {{0, -2}, {1/2, 0}} && psiPrime[qbar[gEx]] === mLL[gEx] . psiPrime[qe[0]] &&
   mLL[vEx] === {{3/5, -4/5}, {4/5, 3/5}} && psiPrime[vEx] === {{4/5, -3/5}, {3/5, 4/5}}];

(* ---- E9 ---- *)
record["E9", "Dirac matrices: Clifford relation; gamma^ch = diag(-1,-1,1,1); S(g)^-1 gamma^mu S(g) = L(g)_{mu nu} gamma^nu; C = diag(E,-E); Sing = -diag(E,E) is antisymmetric and S^T Sing S = Sing; example: S(g) = diag(1/2,2,2,1/2) turns (1,0,1,0) into (1/2,0,2,0), which solves the Dirac equation with k = m (17/8,0,0,15/8)",
  And @@ Flatten[Table[gam[m] . gam[n] + gam[n] . gam[m] === 2 etaM[[m + 1, n + 1]] IdentityMatrix[4], {m, 0, 3}, {n, 0, 3}]] &&
   gch === DiagonalMatrix[{-1, -1, 1, 1}] && cLL === ArrayFlatten[{{eLL, 0}, {0, -eLL}}] && sing === -ArrayFlatten[{{eLL, 0}, {0, eLL}}] &&
   Transpose[sing] === -sing &&
   And @@ Table[Module[{g = unitH[], s, l}, s = sLL[g]; l = lor[g];
      And @@ Table[Inverse[s] . gam[m] . s === Sum[l[[m + 1, n + 1]] gam[n], {n, 0, 3}], {m, 0, 3}] && Transpose[s] . sing . s === sing], {4}] &&
   sLL[gEx] === DiagonalMatrix[{1/2, 2, 2, 1/2}] && gam[0] . {1, 0, 1, 0} === {1, 0, 1, 0} && sLL[gEx] . {1, 0, 1, 0} === {1/2, 0, 2, 0} &&
   (17/8 gam[0] - 15/8 gam[3]) . {1/2, 0, 2, 0} === {1/2, 0, 2, 0}];

(* ---- E10 ---- *)
record["E10", "isospin: M(v) for v = 3/5 e0 + 4/5 e2 is [[3/5,-4/5],[4/5,3/5]], a rotation about the second axis with cos = -7/25, sin = 24/25; E tau_iota symmetric, Sing x E tau_iota antisymmetric, Sing x E symmetric; U^T (E tau_iota) U = R_{iota iota'} E tau_iota'; the exchange operator is +1/4 on the triplet and -3/4 on the singlet, its third term -1/4 on the pair (+)(-)",
  Module[{uu = mLL[vEx], rot, ex},
   rot[w_] := Table[Tr[sig[a] . w . sig[b] . ConjugateTranspose[w]]/2, {a, 3}, {b, 3}];
   ex = Sum[KroneckerProduct[sig[a], sig[a]]/4, {a, 3}];
   uu . ConjugateTranspose[uu] === IdentityMatrix[2] && Det[uu] === 1 &&
    rot[uu] === {{-7/25, 0, 24/25}, {0, 1, 0}, {-24/25, 0, -7/25}} && rot[uu] . {0, 0, 1} === {24/25, 0, -7/25} && uu . {1, 0} === {3/5, 4/5} &&
    Transpose[eLL] === -eLL && And @@ Table[Transpose[eLL . sig[a]] === eLL . sig[a], {a, 3}] &&
    And @@ Table[Transpose[KroneckerProduct[sing, eLL . sig[a]]] === -KroneckerProduct[sing, eLL . sig[a]], {a, 3}] &&
    Transpose[KroneckerProduct[sing, eLL]] === KroneckerProduct[sing, eLL] &&
    And @@ Table[Module[{w = mLL[unitQ[]], r}, r = rot[w];
       And @@ Table[Transpose[w] . eLL . sig[a] . w === Sum[r[[a, b]] eLL . sig[b], {b, 3}], {a, 3}]], {4}] &&
    ex . {1, 0, 0, 0} === {1, 0, 0, 0}/4 && ex . {0, 1, 1, 0} === {0, 1, 1, 0}/4 && ex . {0, 0, 0, 1} === {0, 0, 0, 1}/4 &&
    ex . {0, 1, -1, 0} === -3 {0, 1, -1, 0}/4 && KroneckerProduct[sig[3], sig[3]] . {0, 1, 1, 0}/4 === -{0, 1, 1, 0}/4]];

(* ---- E11 ---- *)
record["E11", "gauge group, elements (M, a, U): boost conjugates the translation (1,0,0,0) into (17/8,0,0,15/8) (the translations with the compact group are a normal subgroup); the translation conjugates the boost into (M, (-9/8,0,0,-15/8), 1) (SL(2,C) is not normal); unique factorization (1,a,U)(M,0,1)",
  Module[{lorM, prod, inverse, m = DiagonalMatrix[{2, 1/2}], a = {1, 0, 0, 0}, uu = mLL[vEx], one = IdentityMatrix[2], zero = {0, 0, 0, 0}, general, x},
   lorM[mm_] := Table[Tr[sig[mu] . mm . sig[nu] . ConjugateTranspose[mm]]/2, {mu, 0, 3}, {nu, 0, 3}];
   prod[{m1_, a1_, u1_}, {m2_, a2_, u2_}] := {m1 . m2, lorM[m1] . a2 + a1, u1 . u2};
   inverse[{m1_, a1_, u1_}] := {Inverse[m1], -lorM[Inverse[m1]] . a1, Inverse[u1]};
   general = {m, {3, -1/2, 2/3, 1}, uu}; x = {mLL[unitH[]], {1/2, 1, 0, -2}, mLL[unitQ[]]};
   prod[prod[{m, zero, one}, {one, a, uu}], inverse[{m, zero, one}]] === {one, {17/8, 0, 0, 15/8}, uu} &&
    prod[prod[{one, a, one}, {m, zero, one}], inverse[{one, a, one}]] === {m, {-9/8, 0, 0, -15/8}, one} &&
    prod[{one, general[[2]], uu}, {m, zero, one}] === general &&
    prod[prod[general, x], {m, zero, one}] === prod[general, prod[x, {m, zero, one}]] && prod[x, inverse[x]] === {one, zero, one}]];

(* ---- E12 ---- *)
record["E12", "one pair state: the matrix [[0,-Delta],[-Delta,2 xi]] has the eigenvalues xi -+ E, E^2 = xi^2 + Delta^2; in the lower state the occupation is (1/2)(1 - xi/E) and the pair amplitude Delta/(2E) (with symbols, and three rational examples, among them xi = 3, Delta = 4, E = 5)",
  Module[{xi, dl, ee, h, vec, occ, amp, ex},
   h = {{0, -dl}, {-dl, 2 xi}}; ee = Sqrt[xi^2 + dl^2];
   vec = {dl, ee - xi};                                  (* eigenvector of the lower eigenvalue xi - ee *)
   occ = vec[[2]]^2/(vec . vec); amp = vec[[1]] vec[[2]]/(vec . vec);
   ex[x0_, d0_, e0_] := x0^2 + d0^2 == e0^2 && Sort[Eigenvalues[{{0, -d0}, {-d0, 2 x0}}]] === {x0 - e0, x0 + e0} &&
     (occ /. {xi -> x0, dl -> d0}) === (e0 - x0)/(2 e0) && (amp /. {xi -> x0, dl -> d0}) === d0/(2 e0);
   Simplify[h . vec - (xi - ee) vec, {dl > 0, xi \[Element] Reals}] === {0, 0} &&
    Simplify[occ - (1 - xi/ee)/2, {dl > 0, xi \[Element] Reals}] === 0 && Simplify[amp - dl/(2 ee), {dl > 0, xi \[Element] Reals}] === 0 &&
    Simplify[Tr[h] - 2 xi] === 0 && Simplify[Det[h] - (xi - ee) (xi + ee)] === 0 &&
    ex[3, 4, 5] && ex[-5, 12, 13] && ex[0, 7, 7]]];

(* ---- E13 ---- *)
(* a super-loop with a compact group (worked example "A super-loop" of Appendix C): the octonions of norm 1 with
   real coefficients.  Its group is the group of the quaternions of norm 1; e4..e7 turn under it as spin one-half. *)
record["E13", "a super-loop with a compact group: the octonions of norm 1 with real coefficients are closed under the product, the inverse is the conjugate, they contain the quaternions of norm 1 (matrices in SU(2)); the map a + b e4 -> g a bar(g) + (b bar(g)) e4 of such a quaternion keeps them and respects the product; e4..e7 turn as spin one-half (psi' multiplied by M(g); a full turn gives -1); example g = 3/5 e0 + 4/5 e3: e1 -> -7/25 e1 + 24/25 e2, e2 -> -24/25 e1 - 7/25 e2, e3 -> e3, e4 -> 3/5 e4 - 4/5 e7, e5 -> 3/5 e5 + 4/5 e6, e6 -> -4/5 e5 + 3/5 e6, e7 -> 4/5 e4 + 3/5 e7",
  Module[{realQ, rr, unitRO, phiR, gr = {3/5, 0, 0, 4/5}, w = 3/5 oe[0] + 4/5 oe[4]},
   realQ[x_] := AllTrue[Flatten[x], Im[#] === 0 &];
   rr[] := RandomInteger[{-2, 2}]/RandomInteger[{2, 3}];
   (* an octonion of norm 1 with real coefficients: the Cayley transform of a real imaginary octonion *)
   unitRO[] := Module[{u = {{0, rr[], rr[], rr[]}, {rr[], rr[], rr[], rr[]}}, den}, den = oe[0] - u; omul[oe[0] + u, obar[den]/onorm[den]]];
   phiR[g_][x_] := phi[g, qe[0]][x];
   (And @@ Table[Module[{x = unitRO[], y = unitRO[], g1 = unitQ[], g2 = unitQ[], b = Table[RandomInteger[{-3, 3}]/RandomInteger[{1, 3}], 4]},
        realQ[x] && onorm[x] === 1 && realQ[omul[x, y]] && onorm[omul[x, y]] === 1 &&
         omul[x, obar[x]] === oe[0] && omul[x, omul[obar[x], y]] === y &&
         realQ[g1] && qnorm[qmul[g1, g2]] === 1 && mLL[g1] . ConjugateTranspose[mLL[g1]] === IdentityMatrix[2] && Det[mLL[g1]] === 1 &&
         realQ[phiR[g1][x]] && phiR[g1][omul[x, y]] === omul[phiR[g1][x], phiR[g1][y]] &&
         psiPrime[qmul[b, qbar[g1]]] === mLL[g1] . psiPrime[b]], {4}]) &&
    phiR[-qe[0]][w] === 3/5 oe[0] - 4/5 oe[4] && qnorm[gr] === 1 &&
    phiR[gr][oe[1]] === -7/25 oe[1] + 24/25 oe[2] && phiR[gr][oe[2]] === -24/25 oe[1] - 7/25 oe[2] && phiR[gr][oe[3]] === oe[3] &&
    phiR[gr][oe[4]] === 3/5 oe[4] - 4/5 oe[7] && phiR[gr][oe[5]] === 3/5 oe[5] + 4/5 oe[6] &&
    phiR[gr][oe[6]] === -4/5 oe[5] + 3/5 oe[6] && phiR[gr][oe[7]] === 4/5 oe[4] + 3/5 oe[7] &&
    mLL[gr] === {{3/5 - 4 I/5, 0}, {0, 3/5 + 4 I/5}}]];

ok = AllTrue[results, #[[3]] === "verified" &];
Print["ALL CHECKS VERIFIED: ", ok];
If[!DirectoryQ["reports/manuscript"], CreateDirectory["reports/manuscript"]];
Export["reports/manuscript/algebra_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
If[!ok, Exit[1]];
