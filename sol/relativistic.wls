If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

(* Exact-arithmetic twin of the Python relativistic tree comparison. The
 positive-energy Dirac currents are built exactly; the deviation of the
 propagator-scaled current-current amplitude from the static spin-diagonal
 reference is evaluated in exact form and only then converted to a number. *)
sigma = Table[PauliMatrix[j], {j, 3}];
energyOf[p_, m_] := Sqrt[m^2 + p.p];
spinor[p_, s_, m_] := Module[{e = energyOf[p, m], chi, sp},
 chi = If[s == 1, {1, 0}, {0, 1}];
 sp = Sum[p[[j]] sigma[[j]], {j, 3}].chi;
 Join[Sqrt[e + m] chi, sp/Sqrt[e + m]]];
current[pOut_, sOut_, pIn_, sIn_, m_] := Module[
 {uI = spinor[pIn, sIn, m], uO = Conjugate[spinor[pOut, sOut, m]], j0, js},
 j0 = uO.uI;
 js = Table[uO[[1 ;; 2]].sigma[[j]].uI[[3 ;; 4]] +
   uO[[3 ;; 4]].sigma[[j]].uI[[1 ;; 2]], {j, 3}];
 Prepend[js, j0]/Sqrt[4 energyOf[pIn, m] energyOf[pOut, m]]];
deviation[p_, k_, m_, vectorMass_] := Module[
 {q = p - k, q2, m2, q0, worst = 0, j1, j2, contraction, amp, static},
 q2 = q.q; m2 = vectorMass^2; q0 = energyOf[p, m] - energyOf[k, m];
 Do[
  j1 = current[k, s1o, p, s1i, m];
  j2 = current[-k, s2o, -p, s2i, m];
  contraction = j1[[1]] j2[[1]] - Sum[j1[[j + 1]] j2[[j + 1]], {j, 3}];
  amp = contraction (m2 + q2)/(m2 + q2 - q0^2);
  static = If[s1i == s1o && s2i == s2o, 1, 0];
  worst = Max[worst, N[Abs[FullSimplify[amp - static]], 30]],
  {s1i, 2}, {s1o, 2}, {s2i, 2}, {s2o, 2}];
 worst];

(* Perpendicular unit momenta at the benchmark neutral vector mass 8. *)
p = {0, 0, 1}; k = {1, 0, 0};
devBench = deviation[p, k, 10^6, 8];
devScale = deviation[p, k, 10^3, 8];
check["SR2-X1", devBench < 2 10^-12 && devBench > 0,
 StringJoin["Exact benchmark-mass deviation ", ToString[devBench, InputForm],
  " is positive and below 2e-12"]];
check["SR2-X2", Abs[devScale/devBench/10^6 - 1] < 1/100,
 StringJoin["Exact masses 10^3 and 10^6 scale as 1/m^2 within 1 percent: ratio ",
  ToString[N[devScale/devBench/10^6, 10], InputForm]]];
(* A second collinear kinematics, where the energy transfer is nonzero. *)
devRetard = deviation[{0, 0, 1}, {0, 0, 3/10}, 10^6, 8];
check["SR2-X3", devRetard < 2 10^-12,
 StringJoin["Exact unequal-magnitude deviation with retardation ",
  ToString[devRetard, InputForm], " is below 2e-12"]];
Exit[0];
