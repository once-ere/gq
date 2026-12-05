If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

tau = Table[PauliMatrix[j], {j, 1, 3}];
t = tau/2;
unit = IdentityMatrix[2];
delta = IdentityMatrix[4];
likeUp = {1, 0, 0, 0};
likeDown = {0, 0, 0, 1};
plus = {0, 1, 1, 0}/Sqrt[2];
minus = {0, 1, -1, 0}/Sqrt[2];
basis = Transpose[{likeUp, plus, likeDown, minus}];
scalarSpin = Sum[KroneckerProduct[tau[[j]], tau[[j]]], {j, 3}];
spinLift = Transpose[basis].scalarSpin.basis;
triplet = (3 delta + scalarSpin)/4;
swap = {{1, 0, 0, 0}, {0, 0, 1, 0}, {0, 1, 0, 0}, {0, 0, 0, 1}};
check["SR-M1", spinLift == DiagonalMatrix[{1, 1, 1, -3}] &&
 triplet.triplet == triplet && triplet.minus == ConstantArray[0, 4],
 "Normal-ordered rest contact (3 + sigma1.sigma2)/4 is the triplet projector and annihilates the spin singlet"];
check["SR-M2", Transpose[basis].swap.basis == DiagonalMatrix[{1, 1, 1, -1}] &&
 (KroneckerProduct[swap, swap]).Flatten[Outer[Times, minus, plus]] == -Flatten[Outer[Times, minus, plus]] &&
 (KroneckerProduct[swap, swap]).Flatten[Outer[Times, minus, minus]] == Flatten[Outer[Times, minus, minus]],
 "Even wave: spin singlet needs symmetric flavor; a singlet in both indices is excluded by exchange"];

neutral = KroneckerProduct[t[[3]], t[[3]]];
charged = Sum[KroneckerProduct[t[[j]], t[[j]]], {j, 2}];
check["SR-M3", Transpose[basis].neutral.basis == DiagonalMatrix[{1, -1, 1, -1}]/4 &&
 Transpose[basis].charged.basis == DiagonalMatrix[{0, 1, 0, -1}]/2,
 "Tree group factors in ordered flavor basis ++, symmetric opposite, --, antisymmetric opposite"];

(* The energy terms are squares of the covariant variations of a doublet and a real adjoint. *)
assume = Element[{vH, vA, g, aa, ab, ac}, Reals] && vH > 0 && vA > 0 && g > 0;
hVac = {0, vH/Sqrt[2]};
aVac = vA t[[3]];
directions = {aa, ab, ac};
connection = Sum[directions[[j]] t[[j]], {j, 3}];
dh = g connection.hVac;
da = I g (connection.aVac - aVac.connection);
kinetic = FullSimplify[Conjugate[dh].dh + Tr[da.da], assume];
mass2 = Table[D[kinetic, directions[[i]], directions[[j]]], {i, 3}, {j, 3}];
check["SR-M4", FullSimplify[mass2 == g^2 DiagonalMatrix[{vH^2/4 + vA^2, vH^2/4 + vA^2, vH^2/4}], assume],
 "Canonical doublet and adjoint Higgs kinetic Hessian yields the two charged and one neutral vector squared masses"];

(* Combine a global H rephasing with a gauge rotation to keep the chosen vacuum. *)
u = DiagonalMatrix[{Exp[I theta/2], Exp[-I theta/2]}];
aligned = (aVac + vA unit/2).hVac;
check["SR-M5", Simplify[Exp[I theta/2] u.hVac == hVac && u.aVac.Inverse[u] == aVac] &&
 aligned == {0, 0} && hVac.hVac == vH^2/2 && 2 Tr[aVac.aVac] == vA^2,
 "All three positive potential terms attain zero at the aligned vacuum, which retains the combined global U(1)"];
check["SR-M6", Simplify[u.t[[3]].Inverse[u] == t[[3]] &&
 u.(t[[1]] + I t[[2]]).Inverse[u] == Exp[I theta] (t[[1]] + I t[[2]]) &&
 u.(t[[1]] - I t[[2]]).Inverse[u] == Exp[-I theta] (t[[1]] - I t[[2]])] &&
 Simplify[(mass2[[3, 3]] /. vH -> 2 vH) == 4 mass2[[3, 3]]] &&
 Simplify[Exp[I theta/2] u.(2 hVac) == 2 hVac],
 "Custodial charges distinguish the neutral vector from charged vectors, but preserve the vacuum symmetry when its neutral mass is varied"];
cust = KroneckerProduct[t[[3]], unit] + KroneckerProduct[unit, t[[3]]];
check["SR-M7", cust.plus == ConstantArray[0, 4] && cust.likeUp == likeUp && cust.likeDown == -likeDown,
 "The symmetric opposite pair has zero residual global custodial charge"];

(* Local SU(2) acts on the summed internal index, leaving singlet scalar and
 axial currents invariant; check also the spinor axial matrix at rest. *)
zero = ConstantArray[0, {2, 2}];
gamma0 = ArrayFlatten[{{zero, unit}, {unit, zero}}];
gamma = Prepend[Table[ArrayFlatten[{{zero, tau[[j]]}, {-tau[[j]], zero}}], {j, 3}], gamma0];
chir = I (Dot @@ gamma);
rest = Join[unit, unit]/Sqrt[2];
axial = Table[Transpose[rest].gamma0.gamma[[j]].chir.rest, {j, 4}];
check["SR-M8", axial == Prepend[tau, zero] && Transpose[rest].gamma0.rest == unit,
 "On positive energy rest spinors the scalar bilinear is the identity and the axial current is (0,sigma)"];

(* The vacuum orientation penalty uses H^T E Phi H so it is invariant under
 congruence by SU(2), including rotations that do not commute with Phi. *)
eps = I tau[[2]];
rot = (3 unit - 4 I tau[[1]])/5;
check["SR-M9", Transpose[rot].eps.rot == eps &&
 hVac.eps.aVac.hVac == 0 && ConjugateTranspose[rot].rot == unit,
 "The alignment square is zero at the aligned vacuum and the tested off-axis rotation preserves the alternating tensor"];
symbolicU = {{uu, uv}, {uw, (1 + uv uw)/uu}};
phi = {{pp, pr}, {ps, -pp}};
pairInternal = eps.phi;
check["SR-M10", Simplify[Transpose[symbolicU].eps.(symbolicU.phi.Inverse[symbolicU]).symbolicU == pairInternal,
 uu != 0] && Transpose[pairInternal] == pairInternal &&
 (eps.aVac == -vA tau[[1]]/2),
 "Adjoint dressing produces a gauge-invariant antisymmetric Grassmann bilinear with the symmetric opposite-flavor matrix at the aligned vacuum"];
pairSpin = I gamma[[3]].gamma0.chir;
check["SR-M11", Transpose[rest].pairSpin.rest == -eps &&
 And @@ Table[(KroneckerProduct[t[[j]], unit] + KroneckerProduct[unit, t[[j]]]).minus == ConstantArray[0,4], {j,3}],
 "The relativistic spin factor reduces at rest to the alternating two-spin form whose pair vector is annihilated by total spin"];
su = {{ar + I ai, br + I bi}, {-br + I bi, ar - I ai}};
constraints = ComplexExpand[Flatten[{Re[su.hVac-hVac], Im[su.hVac-hVac]}]];
check["SR-M12", Simplify[Solve[Thread[constraints == 0], {ar, ai, br, bi}, Reals] ==
 {{ar -> 1, ai -> 0, br -> 0, bi -> 0}}, vH > 0],
 "The fundamental Higgs vacuum has the identity as its local SU(2) stabilizer"];
Exit[0];
