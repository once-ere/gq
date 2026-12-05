If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];
check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];
zero[x_] := And @@ (TrueQ[# == 0] & /@ Flatten[{Simplify[x]}]);

x = {tt, xx, yy, zz};
eta = DiagonalMatrix[{1, -1, -1, -1}];
sign = Diagonal[eta];
e[i_, j_] := Table[KroneckerDelta[a, i] KroneckerDelta[b, j], {a, 4}, {b, 4}];
lor[i_, j_] := e[i, j].eta - e[j, i].eta;
(* Lord's first lower index labels the vector, the second the derivative.
 These metric connections are deliberately not Levi-Civita. *)
conn = {tt lor[1, 2]+lor[3, 4], (xx+1) lor[2, 3]+lor[1, 4],
 yy lor[1, 3] + lor[1, 2], zz lor[2, 4]+lor[1, 3]};
gam[i_, j_, k_] := conn[[j, k, i]];
tor[i_, j_, k_] := gam[i, j, k] - gam[j, i, k];
cur[i_, j_] := D[conn[[i]], x[[j]]] - D[conn[[j]], x[[i]]] +
 conn[[j]].conn[[i]] - conn[[i]].conn[[j]];
cyclic[fn_, a_, b_, c_] := fn[a, b, c] + fn[b, c, a] + fn[c, a, b];

check["SR-L1", zero[Table[Transpose[conn[[i]]].eta + eta.conn[[i]], {i, 4}]] &&
 zero[Table[(gam[i, j, k] + gam[j, i, k]) sign[[k]] -
   (sign[[i]] tor[j, k, i] + sign[[j]] tor[i, k, j]), {i, 4}, {j, 4}, {k, 4}]],
 "For the constant metric and polynomial metric connections, Lord 4.43 reconstructs the symmetric part from lowered torsion"];

covT[a_, b_, c_, i_] := D[tor[b,c,i], x[[a]]] + Sum[
 gam[j,a,i] tor[b,c,j] - gam[b,a,j] tor[j,c,i] - gam[c,a,j] tor[b,j,i], {j,4}];
lhs = Table[cyclic[Function[{a,b,c}, cur[a,b][[i,c]]], u,v,w],
 {u,4},{v,4},{w,4},{i,4}];
rhs = Table[cyclic[Function[{a,b,c}, covT[a,b,c,i] + Sum[tor[a,b,j] tor[c,j,i], {j,4}]], u,v,w],
 {u,4},{v,4},{w,4},{i,4}];
check["SR-L2", zero[lhs-rhs] && !zero[lhs+rhs],
 "Lord 4.51: the cyclic torsion identity holds with plus signs on the right in the sampled connection family, not the printed signs"];

cov[v_, a_] := D[v, x[[a]]] - Transpose[conn[[a]]].v;
covH[v_, a_, b_] := cov[cov[v,b],a] - Sum[gam[b,a,j] cov[v,j], {j,4}];
vector = {tt+xx^2, yy zz, 1+tt xx, zz^3};
check["SR-L3", zero[Table[covH[vector,a,b] - covH[vector,b,a] -
 Transpose[cur[a,b]].vector - Sum[tor[a,b,j] cov[vector,j], {j,4}], {a,4},{b,4}]],
 "Lord 4.45-4.46 covector Hessian commutator has both the transposed curvature and the stated torsion derivative"];

id = IdentityMatrix[4];
uv = {tt, xx+tt^2, yy, zz};
jac = Table[D[uv[[a]], x[[b]]], {a,4},{b,4}];
inv = Inverse[jac];
dx = {qtime, qone-qtime^2, qtwo, qthree};
check["SR-L4", Det[jac] == 1 && zero[Table[D[jac[[i,j]], x[[k]]] - D[jac[[i,k]], x[[j]]],
 {i,4},{j,4},{k,4}]] && inv[[All,1]] == {1,-2 tt,0,0} &&
 D[dx[[2]], {qtime,2}] == -2,
 "An integrable unit-determinant coordinate shear has the expected affine inhomogeneity of Lord 4.41-4.42"];

frame = DiagonalMatrix[{1, 1+tt, 1+xx, 1}];
deriv[v_, a_] := Sum[frame[[a,b]] D[v,x[[b]]], {b,4}];
comm[v_, a_, b_] := deriv[deriv[v,b],a]-deriv[deriv[v,a],b];
structure = Table[Table[comm[x[[k]],a,b], {k,4}].Inverse[frame], {a,4},{b,4}];
probe = tt xx yy + zz^4;
check["SR-L5", zero[Table[comm[probe,a,b]-Sum[structure[[a,b,j]] deriv[probe,j],{j,4}],{a,4},{b,4}]] &&
 zero[cyclic[Function[{a,b,c}, deriv[comm[probe,b,c], a] - comm[deriv[probe,a],b,c]], 1,2,3]],
 "Lord 4.6-4.7a and 4.49: explicit non-coordinate derivations have the computed frame brackets and operator Jacobi identity"];

id2 = IdentityMatrix[2];
nul = ConstantArray[0,{2,2}];
gmat = Prepend[Table[ArrayFlatten[{{nul,PauliMatrix[j]},{-PauliMatrix[j],nul}}],{j,3}],
 ArrayFlatten[{{nul,id2},{id2,nul}}]];
lift[m_] := Sum[(eta.m)[[a,b]] gmat[[a]].gmat[[b]]/4,{a,4},{b,4}];
spinconn = lift /@ conn;
spinCurv[a_,b_] := D[spinconn[[b]],x[[a]]] - D[spinconn[[a]],x[[b]]] +
 spinconn[[a]].spinconn[[b]] - spinconn[[b]].spinconn[[a]];
check["SR-L6", zero[Table[spinCurv[a,b]-lift[-cur[a,b]],{a,4},{b,4}]] &&
 !zero[Table[spinCurv[a,b]-2 lift[-cur[a,b]],{a,4},{b,4}]],
 "Lord 4.48 requires one quarter of the curvature-bivector contraction in the tested spin lift after the connection normalization is corrected"];
Exit[0];
