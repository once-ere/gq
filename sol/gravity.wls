If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

metricFlat = DiagonalMatrix[{1, -1, -1, -1}];
sig = Prepend[Table[PauliMatrix[j], {j, 3}], IdentityMatrix[2]];
adj[m_] := {{m[[2, 2]], -m[[1, 2]]}, {-m[[2, 1]], m[[1, 1]]}};
z2 = ConstantArray[0, {2, 2}];
z4 = ConstantArray[0, {4, 4}];
i4 = IdentityMatrix[4];
blocks[a_, b_] := ArrayFlatten[{{a, z2}, {z2, b}}];
dirac[m_] := ArrayFlatten[{{z2, m}, {adj[m], z2}}];
gamma = dirac /@ sig;
gammaDown = metricFlat.gamma;
bivDown = Table[(gammaDown[[a]].gammaDown[[b]] - gammaDown[[b]].gammaDown[[a]])/2, {a, 4}, {b, 4}];
bracket[a_, b_] := a.b - b.a;
simplify[x_] := FullSimplify[x, Element[{t, q0, q1, q2, q3, r, theta, ms}, Reals]];
allzero[x_] := And @@ (TrueQ[# == 0] & /@ Flatten[{simplify[x]}]);

(* A polynomial determinant-one frame from two elementary shears, including
 complex entries, makes the local inhomogeneous term nonzero. *)
g2 = {{1, t + I t^2}, {0, 1}}.{{1, 0}, {2 t, 1}};
dag[x_] := simplify[ConjugateTranspose[x]];
ls2 = simplify[Inverse[dag[g2]]];
spin = blocks[ls2, g2];
sigPrime = simplify[(ls2.#.dag[ls2] &) /@ sig];
gammaPrime = simplify[(spin.#.Inverse[spin] &) /@ gamma];
xmatrix = {q0, q1, q2, q3}.sig;
lorentz = simplify[Table[Tr[sig[[a]].g2.sig[[b]].dag[g2]]/2, {a, 4}, {b, 4}]];
check["SR-G1", simplify[Det[g2]] == 1 &&
 allzero[Det[xmatrix] - ({q0, q1, q2, q3}.metricFlat.{q0, q1, q2, q3})] &&
 allzero[Transpose[lorentz].metricFlat.lorentz - metricFlat] &&
 allzero[gammaPrime - (dirac /@ sigPrime)],
 "M31 determinant interval and Lorentz action; Lord 4.1-4.5 chiral congruence and similarity agree on a determinant-one frame"];
wrong = dirac[2 sig[[1]]];
check["SR-G2", wrong.wrong == 4 i4 && wrong.wrong =!= i4 &&
 MatrixRank[Flatten /@ ReplacePart[sig, 1 -> 2 sig[[1]]]] == 4,
 "The independent Hermitian frame with doubled time basis fails the fixed-metric Clifford relation in Lord 4.2"];

(* A connection acting as d-Gamma picks up +(dS).S^-1, tested without
 calculating a transformed connection by rearranging the desired test. *)
conn = bivDown[[2, 3]] + t bivDown[[1, 4]];
proper = simplify[spin.conn.Inverse[spin] + D[spin, t].Inverse[spin]];
printed = simplify[spin.conn.Inverse[spin] + spin.D[Inverse[spin], t]];
psi = {1+t, t^2, 2-t, 1-t^3};
residual[c_] := simplify[D[spin.psi, t] - c.spin.psi - spin.(D[psi, t] - conn.psi)];
check["SR-G3", allzero[residual[proper]] && !allzero[residual[printed]],
 "For Lord 4.30-4.31 the derivative with d-Gamma transforms covariantly with +(dS)S^-1; the printed sign leaves a residual"];

(* Projection on the Clifford vector basis gives a factor 1/4, not 1/2. *)
coupling = 3/2;
pot = {{0, 2, -1, 0}, {-2, 0, 1, 3}, {1, -1, 0, -2}, {0, -3, 2, 0}};
gammaUpBiv = Table[metricFlat[[a, a]] metricFlat[[b, b]] bivDown[[a, b]], {a, 4}, {b, 4}];
ga = (coupling/2) Sum[pot[[a, b]] gammaUpBiv[[a, b]], {a, 4}, {b, 4}];
variableDown = metricFlat.gammaPrime;
thetaTerm = Table[Tr[D[variableDown[[b]], t].gammaPrime[[e]]], {b, 4}, {e, 4}];
lift = simplify[spin.ga.Inverse[spin]];
compat = Table[Tr[(D[variableDown[[b]], t] - bracket[lift, variableDown[[b]]]).gammaPrime[[e]]]/4,
 {b, 4}, {e, 4}];
raised = pot.metricFlat;
good = 2 coupling raised + thetaTerm/4;
bad = coupling raised + thetaTerm/2;
traceMetric = Table[Tr[variableDown[[b]].gammaPrime[[e]]], {b,4}, {e,4}];
check["SR-G4", allzero[traceMetric - 4 i4] && allzero[compat - good] && !allzero[compat - bad] &&
 allzero[Table[D[variableDown[[b]], t] - bracket[lift, variableDown[[b]]] -
 Sum[compat[[b, e]] variableDown[[e]], {e, 4}], {b, 4}]],
 "The mixed Clifford trace is four times identity; Lord 4.19-4.20 gives 2 g a_ab^e plus one quarter of the derivative trace, unlike the printed coefficients"];

derivativeTerm = simplify[D[spin, t].Inverse[spin]];
deltaPot = Table[-Tr[(spin.bivDown[[b, c]].Inverse[spin]).derivativeTerm]/(4 coupling), {b, 4}, {c, 4}];
recovered = (coupling/2) Sum[deltaPot[[b, c]] spin.gammaUpBiv[[b, c]].Inverse[spin], {b, 4}, {c, 4}];
check["SR-G5", allzero[recovered - derivativeTerm] && !allzero[-4 recovered - derivativeTerm],
 "Lord 4.32 inhomogeneity uses -Tr(gamma'_bc (dS)S^-1)/(4g); the printed coefficient and derivative order fail"];

(* The normal translations act affinely on Hermitian matrices. *)
affine[{g_, a_}, x_] := g.x.dag[g] + a;
compose[{g_, a_}, {h_, b_}] := {g.h, affine[{g, a}, b]};
elem = {g2, sig[[1]] + sig[[3]]};
next = {{{1, 1}, {0, 1}}, 2 sig[[2]]};
check["SR-G6", allzero[affine[compose[elem, next], xmatrix] - affine[elem, affine[next, xmatrix]]] &&
 allzero[affine[elem, affine[{IdentityMatrix[2], next[[2]]}, xmatrix]] -
 affine[{IdentityMatrix[2], g2.next[[2]].dag[g2]}, affine[elem, xmatrix]]],
 "Affine action composes with translated second factor; conjugating translations rotates them and stays in the translation subgroup"];

curvature[flatMetric_, x_, assumptions_] := Module[
 {gi = Simplify[Inverse[flatMetric], assumptions], ch, ri, sc, gn},
 ch = Simplify[Table[Sum[gi[[a, d]] (D[flatMetric[[d, c]], x[[b]]] +
   D[flatMetric[[d, b]], x[[c]]] - D[flatMetric[[b, c]], x[[d]]])/2, {d, 4}],
   {a, 4}, {b, 4}, {c, 4}], assumptions];
 ri = Simplify[Table[Sum[
   D[ch[[a, b, c]], x[[a]]] - D[ch[[a, b, a]], x[[c]]] +
   Sum[ch[[a, e, a]] ch[[e, b, c]] - ch[[a, e, c]] ch[[e, b, a]], {e, 4}],
   {a, 4}], {b, 4}, {c, 4}], assumptions];
 sc = Simplify[Tr[gi.ri], assumptions];
 gn = Simplify[ri - flatMetric sc/2, assumptions];
 {ri, sc, gn}];

flrw = DiagonalMatrix[{1, -scale[t]^2, -scale[t]^2, -scale[t]^2}];
flrwE = curvature[flrw, {t, xx, yy, zz}, scale[t] > 0][[3]];
hubble = scale'[t]/scale[t];
spatial = -(2 scale[t] scale''[t] + scale'[t]^2);
check["SR-G7", allzero[flrwE - DiagonalMatrix[{3 hubble^2, spatial, spatial, spatial}]],
 "The torsion-free flat FLRW Einstein tensor is diagonal with G00=3H^2 and spatial entries -(2 a a'' + (a')^2)"];
f = 1 - 2 ms/r;
schw = DiagonalMatrix[{f, -1/f, -r^2, -r^2 Sin[theta]^2}];
schwData = curvature[schw, {t, r, theta, az}, r > 2 ms > 0 && 0 < theta < Pi];
check["SR-G8", allzero[schwData[[1]]] && allzero[schwData[[3]]],
 "Schwarzschild exterior has zero Ricci and Einstein tensors for the supplied metric"];

(* Contract an algebraic Riemann tensor of constant sectional curvature
 with four Dirac matrices in the sign convention used by curvature[]. *)
curv[a_, b_, c_, d_] := kk (metricFlat[[a, c]] metricFlat[[b, d]] - metricFlat[[a, d]] metricFlat[[b, c]]);
scalarTest = Sum[metricFlat[[a, a]] metricFlat[[b, b]] curv[a, b, a, b], {a, 4}, {b, 4}];
spinTest = Sum[curv[a, b, c, d] gamma[[c]].gamma[[d]].gamma[[a]].gamma[[b]]/8,
 {a, 4}, {b, 4}, {c, 4}, {d, 4}];
check["SR-G9", allzero[spinTest + (scalarTest/4) i4] && scalarTest == 12 kk,
 "Constant-curvature Clifford contraction in slash-D squared equals minus one quarter of the Ricci scalar"];
Exit[0];
