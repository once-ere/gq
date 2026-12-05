If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];
zero[x_] := And @@ (TrueQ[# == 0] & /@ Flatten[{x}]);

(* Lord's remaining Section 4 identities, in the conventions of the committed
 study: the first lower index of the coordinate connection labels the vector
 and the second the derivative; his curvature is
 R^L_{mu nu rho}{}^sigma = d_nu Gamma_{rho mu}{}^sigma - d_mu Gamma_{rho nu}{}^sigma
  + Gamma_{lam nu}{}^sigma Gamma_{rho mu}{}^lam - Gamma_{lam mu}{}^sigma Gamma_{rho nu}{}^lam,
 and his torsion T^L_{mu nu}{}^sigma = Gamma_{mu nu}{}^sigma - Gamma_{nu mu}{}^sigma. *)
x = {tt, xx, yy, zz};
eta = DiagonalMatrix[{1, -1, -1, -1}];
e[i_, j_] := Table[KroneckerDelta[a, i] KroneckerDelta[b, j], {a, 4}, {b, 4}];
lor[i_, j_] := e[i, j].eta - e[j, i].eta;
conn = {tt lor[1, 2] + lor[3, 4], (xx + 1) lor[2, 3] + lor[1, 4],
 yy lor[1, 3] + lor[1, 2], zz lor[2, 4] + lor[1, 3]};
gam[i_, j_, k_] := conn[[j, k, i]];
tor[i_, j_, k_] := gam[i, j, k] - gam[j, i, k];
cur[i_, j_] := D[conn[[i]], x[[j]]] - D[conn[[j]], x[[i]]] +
 conn[[j]].conn[[i]] - conn[[i]].conn[[j]];
curT[m_, n_, r_, s_] := cur[m, n][[s, r]];
covCur[l_, m_, n_, r_, s_] := D[curT[m, n, r, s], x[[l]]] +
 Sum[gam[b, l, s] curT[m, n, r, b] - gam[m, l, b] curT[b, n, r, s] -
  gam[n, l, b] curT[m, b, r, s] - gam[r, l, b] curT[m, n, b, s], {b, 4}];
cyc[f_, a_, b_, c_] := f[a, b, c] + f[b, c, a] + f[c, a, b];
point = {tt -> 3/7, xx -> -2/5, yy -> 1/3, zz -> 5/11};

lhs = Table[cyc[Function[{a, b, c}, covCur[a, b, c, r, s]], l, m, n] /. point,
 {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];
rhs = Table[cyc[Function[{a, b, c},
   Sum[tor[a, b, al] curT[c, al, r, s], {al, 4}]], l, m, n] /. point,
 {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];
check["SR2-L7", zero[lhs + rhs] && ! zero[lhs - rhs],
 "Lord 4.50 holds as printed in these conventions: the cyclic covariant derivative of his curvature equals minus the cyclic torsion contraction, at an exact rational point of the polynomial family; the opposite sign fails"];

(* The finite Lorentz transformation 4.16 of the potentials. Position-dependent
 Clifford frame gamma(x) = S(x) gamma_std S(x)^-1 from a determinant-one shear;
 a constant Lorentz rotation Lambda with standard spinor matrix Lstd acts by the
 position-dependent L(x) = S(x) Lstd S(x)^-1, which keeps the frame invariant.
 The connection transforms by the corrected 4.14, with the transformed
 derivation; projecting the transformed connection back onto the bivector
 basis yields the corrected 4.16 and rejects the printed coefficient. *)
sig = Prepend[Table[PauliMatrix[j], {j, 3}], IdentityMatrix[2]];
adj[m_] := {{m[[2, 2]], -m[[1, 2]]}, {-m[[2, 1]], m[[1, 1]]}};
z2 = ConstantArray[0, {2, 2}];
blocks[a_, b_] := ArrayFlatten[{{a, z2}, {z2, b}}];
dirac[m_] := ArrayFlatten[{{z2, m}, {adj[m], z2}}];
gstd = dirac /@ sig;
shear2 = {{1, tt + I tt^2}, {0, 1}}.{{1, 0}, {2 tt, 1}};
dag[m_] := ConjugateTranspose[ComplexExpand[m]];
Sfour[g2_] := blocks[Simplify[Inverse[dag[g2]]], g2];
SS = Sfour[shear2];
gamma = Table[Simplify[SS.gstd[[a]].Inverse[SS]], {a, 4}];
gammaDown = eta.gamma;
biv = Table[Simplify[(gammaDown[[a]].gammaDown[[b]] -
  gammaDown[[b]].gammaDown[[a]])/2], {a, 4}, {b, 4}];
bivUp = Table[eta[[a, a]] eta[[b, b]] biv[[a, b]], {a, 4}, {b, 4}];
project[g_] := Table[-Tr[biv[[b, c]].g]/4, {b, 4}, {c, 4}];
(* Internal normalization test: reconstruct a connection from its projection. *)
aIn = {{0, 1, -2, 0}, {-1, 0, 3, 1}, {2, -3, 0, -1}, {0, -1, 1, 0}};
gL = 3;
gammaConn = (gL/2) Sum[aIn[[b, c]] bivUp[[b, c]], {b, 4}, {c, 4}];
aBack = Simplify[project[gammaConn]/gL];
check["SR2-L8", zero[Simplify[aBack - aIn]],
 "The bivector projection with the fixed Clifford normalization reconstructs the potentials exactly on the position-dependent frame"];

(* A boost along the third axis with rapidity ln 2 composed with a quarter-turn
 about the first axis: the Lorentz matrix is then non-symmetric, so the two
 index-contraction candidates differ and the calibration can discriminate. *)
LstdTwo = {{Sqrt[2], 0}, {0, 1/Sqrt[2]}}.({{1, -I}, {-I, 1}}/Sqrt[2]);
Lstd = blocks[Simplify[Inverse[dag[LstdTwo]]], LstdTwo];
Lambda = Simplify[Table[Tr[sig[[a]].LstdTwo.sig[[b]].dag[LstdTwo]]/2, {a, 4}, {b, 4}]];
check["SR2-L9", zero[Simplify[Transpose[Lambda].eta.Lambda - eta]] &&
 zero[Simplify[Table[Sum[Lambda[[a, b]] Lstd.gstd[[b]].Inverse[Lstd], {b, 4}] -
   gstd[[a]], {a, 4}]]],
 "The rational boost satisfies Lord 4.22 exactly: the frame is invariant under the combined Lorentz and spinor action"];

LX = Simplify[SS.Lstd.Inverse[SS]];
invLambda = Simplify[Inverse[Lambda]];
(* Potentials with dependence on every index: a_{abc} = w_a A_{bc}. The
 connection transforms by the corrected 4.14 with the transformed derivation. *)
weights = {1, 2, -1, 3};
base = (gL/2) Sum[aIn[[c, d]] bivUp[[c, d]], {c, 4}, {d, 4}];
primeConn[a_] := Simplify[
  Sum[invLambda[[a, b]] weights[[b]], {b, 4}] (LX.base.Inverse[LX]) +
  (Sum[invLambda[[a, b]] D[LX, x[[b]]], {b, 4}]).Inverse[LX]];
aPrime = Table[Simplify[project[primeConn[a]]/gL], {a, 4}];

(* Calibrate the transcription of Lord's lower-index Lorentz action: the
 projection of the conjugated tensor part must equal exactly one of the two
 candidate index contractions of A by the inverse Lorentz matrix. *)
rotated = FullSimplify[project[LX.base.Inverse[LX]]/gL];
candidateOne = Simplify[invLambda.aIn.Transpose[invLambda]];
candidateTwo = Simplify[Transpose[invLambda].aIn.invLambda];
matchOne = zero[FullSimplify[rotated - candidateOne]];
matchTwo = zero[FullSimplify[rotated - candidateTwo]];
check["SR2-L9b", Xor[matchOne, matchTwo],
 "Exactly one lower-index contraction convention reproduces the projected conjugated tensor part, fixing the transcription of Lord's Lorentz factors"];
tensor[a_, b2_, c2_] := Sum[invLambda[[a, ee]] weights[[ee]], {ee, 4}] *
 If[matchOne, candidateOne, candidateTwo][[b2, c2]];

corrected = Table[Simplify[tensor[a, b2, c2] -
  (1/(4 gL)) Sum[invLambda[[a, ee]]
    Tr[biv[[b2, c2]].D[LX, x[[ee]]].Inverse[LX]], {ee, 4}]],
  {a, 4}, {b2, 4}, {c2, 4}];
printed = Table[Simplify[tensor[a, b2, c2] -
  (1/gL) Tr[biv[[b2, c2]].LX.D[Inverse[LX], x[[a]]]]],
  {a, 4}, {b2, 4}, {c2, 4}];
measured = Table[aPrime[[a, b2, c2]], {a, 4}, {b2, 4}, {c2, 4}];
diffCorrected = FullSimplify[(measured - corrected) /. point];
diffPrinted = FullSimplify[(measured - printed) /. point];
check["SR2-L10", zero[diffCorrected] && ! zero[diffPrinted],
 "Lord 4.16 holds in the corrected form, with the inverse Lorentz factors, the coefficient -1/(4g) and the transformed derivation acting on L; the printed coefficient and derivative order fail at the exact rational point"];
Exit[0];
