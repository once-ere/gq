If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail], Print[id, "\tFAILED\t", detail]; Exit[1]];
allZero[a_] := And @@ (TrueQ[Simplify[#] == 0] & /@ Flatten[{a}]);

(* Exact FLRW test in the chiral representation, with a distinct gauge field
 and rational sample from the Python calculation. Gauge coupling is in C_mu. *)
id2 = IdentityMatrix[2]; z2 = ConstantArray[0, {2, 2}];
sigma = Table[PauliMatrix[i], {i, 3}];
flat = Prepend[ArrayFlatten[{{z2, #}, {-#, z2}}] & /@ sigma,
 ArrayFlatten[{{z2, id2}, {id2, z2}}]];
coords = {t, x, y, z};
a = 1 + t + t^2/2;
alpha = D[a, t]/a;
gamma = KroneckerProduct[#, id2] & /@ MapThread[Times, {{1, 1/a, 1/a, 1/a}, flat}];
c = (-I/2) {x sigma[[1]], (1+t) sigma[[2]], (1+y z) sigma[[3]], t x sigma[[1]]};
spin = Prepend[(D[a, t]/2) flat[[1]].# & /@ Rest[flat], ConstantArray[0, {4, 4}]];
conn = MapThread[KroneckerProduct[#1, id2] + KroneckerProduct[IdentityMatrix[4], #2] &, {spin, c}];
cov[i_, s_] := D[s, coords[[i]]] + conn[[i]].s;
slashed[s_] := Sum[gamma[[i]].cov[i, s], {i, 4}];
psi = Table[(j + I x)(1 + t y) + j z^2 + t, {j, 8}];
evaluate = {t -> 1/3, x -> 1/4, y -> -1/3, z -> 1/2};
lhs = slashed[slashed[psi]] /. evaluate;
lap = (cov[1, cov[1, psi]] - Sum[cov[i, cov[i, psi]], {i, 2, 4}]/a^2 + 3 alpha cov[1, psi]) /. evaluate;
ricci = -6 (D[a, {t, 2}]/a + alpha^2);
curv[i_, j_] := D[c[[j]], coords[[i]]] - D[c[[i]], coords[[j]]] + c[[i]].c[[j]] - c[[j]].c[[i]];
twist = Sum[gamma[[i]].gamma[[j]].KroneckerProduct[IdentityMatrix[4], curv[i, j]].psi,
 {i, 1, 3}, {j, i + 1, 4}] /. evaluate;
check["SR2-H1s", allZero[lhs - lap + (ricci psi/4 /. evaluate) - twist] && !allZero[twist],
 "Exact FLRW sample of the twisted Dirac square gives the covariant Laplacian minus R/4 plus gauge curvature, and the gauge term is nonzero"];

invMetric = {{aa, vv, 0, 0}, {vv, -bb, 0, 0}, {0, 0, -cc, 0}, {0, 0, 0, -dd}};
phase = {q0, q1, q2, q3};
volume = 1/Sqrt[-Det[invMetric]];
chemical = Sqrt[phase.invMetric.phase];
pressure = (chemical - mass)^2/(4 lam);
number = (chemical - mass)/(2 lam);
stress = number Outer[Times, phase, phase]/chemical - pressure Inverse[invMetric];
parameters = {aa, bb, cc, dd, vv};
metricDerivative = Table[volume Total[Flatten[stress D[invMetric, u]]]/2, {u, parameters}];
testPoint = {aa -> 2, bb -> 3, cc -> 4, dd -> 2, vv -> 1/2,
 q0 -> 3, q1 -> 1/4, q2 -> 1/6, q3 -> 1/5, lam -> 2/3, mass -> 2};
check["SR2-H2s",
 allZero[((D[volume pressure, #] & /@ parameters) - metricDerivative) /. testPoint] &&
 allZero[chemical number - pressure - mass number - lam number^2],
 "Independent exact action differentiation verifies the perfect-fluid stress for a mixed metric and the barotropic Legendre identity"];
Exit[0];
