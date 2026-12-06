If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

(* Exact-algebra twin of the relic stage. At threshold the two fermions are at
 rest, the exchange propagators are angle-independent, and sigma v has the
 closed value k_out Total / (256 pi m^3) with Total the angular integral of the
 spin-averaged squared amplitude. Everything is exact until the final N[]. *)
m = 1;
eta = DiagonalMatrix[{1, -1, -1, -1}];
sig = Prepend[Table[PauliMatrix[j], {j, 3}], IdentityMatrix[2]];
z2 = ConstantArray[0, {2, 2}];
gam = Join[{ArrayFlatten[{{IdentityMatrix[2], z2}, {z2, -IdentityMatrix[2]}}]},
 Table[ArrayFlatten[{{z2, sig[[j + 1]]}, {-sig[[j + 1]], z2}}], {j, 3}]];
slash[p_] := Sum[eta[[mu, mu]] p[[mu]] gam[[mu]], {mu, 4}];
uRest[s_] := Sqrt[2 m] Join[If[s == 1, {1, 0}, {0, 1}], {0, 0}];
vRest[s_] := Sqrt[2 m] Join[{0, 0}, If[s == 1, {1, 0}, {0, 1}]];

sigmaV[r_] := Module[{bigM = r m, kOut, total, p1},
 kOut = m Sqrt[1 - r^2];
 p1 = {m, 0, 0, 0};
 total = Integrate[Module[{st = Sqrt[1 - c^2], k1, k2, pols1, pols2},
   k1 = {m, kOut st, 0, kOut c};
   k2 = {m, -kOut st, 0, -kOut c};
   (* Explicit polarizations for momenta in the x-z plane: two transverse
    directions and the longitudinal one for each final vector. *)
   pols1 = {{0, c, 0, -st}, {0, 0, 1, 0}, {kOut/bigM, (m/bigM) st, 0, (m/bigM) c}};
   pols2 = {{0, c, 0, -st}, {0, 0, 1, 0}, {kOut/bigM, -(m/bigM) st, 0, -(m/bigM) c}};
   Sum[Module[{e1v = pols1[[a]], e2v = pols2[[b]], q, amp, re, im},
     q = p1 - k1;
     amp = vRest[s2].slash[e2v].(slash[q] + m IdentityMatrix[4]).slash[e1v].
       uRest[s1]/(q.eta.q - m^2);
     q = p1 - k2;
     amp += vRest[s2].slash[e1v].(slash[q] + m IdentityMatrix[4]).slash[e2v].
       uRest[s1]/(q.eta.q - m^2);
     re = ComplexExpand[Re[amp]]; im = ComplexExpand[Im[amp]];
     re^2 + im^2],
    {s1, 2}, {s2, 2}, {a, 3}, {b, 3}]/4],
  {c, -1, 1}, Assumptions -> -1 < c < 1];
 Simplify[kOut total/(256 Pi m^3)]];

gsq = (8/5) 8 Pi^2 64/10^6;
vertex4 = (gsq/4)^2;
benchmarkExact = vertex4 sigmaV[8/10^6];
benchmark = N[benchmarkExact, 10];
heavy = N[vertex4 sigmaV[3/10], 10];
pythonValues = Association[Rule @@@ Rest[Import["sol/results/relic_values.tsv", "TSV"]]];
check["SR2-B1r", Abs[benchmark/pythonValues["sigma_v_threshold_coefficient"] - 1] < 10^-6 &&
  Abs[heavy/pythonValues["sigma_v_heavy_ratio_point"] - 1] < 10^-6,
 StringJoin["Exact threshold sigma v agrees with the independent Python ",
  "construction at both mass ratios: ", ToString[benchmark, InputForm], " and ",
  ToString[heavy, InputForm], " per squared fermion mass"]];

(* Integrate Log[Y] to resolve the late yield with machine-arithmetic IDA. *)
gStar = 247/4; gChi = 4; planck = 1221 10^16;
mStar = Rationalize[pythonValues["viable_mass_gev"], 0];
sv = benchmarkExact/mStar^2;
lam = Sqrt[Pi/45] planck mStar sv Sqrt[gStar];
aeq = (145/1000) gChi/gStar;
yeq[x_] := aeq x^(3/2) Exp[-x];
sol = NDSolveValue[{logY'[x] == -(lam/x^2) (Exp[logY[x]] - yeq[x]) (1 + yeq[x] Exp[-logY[x]]),
  logY[1] == Log[yeq[1]]}, logY, {x, 1, 1000},
 Method -> {"TimeIntegration" -> "IDA"},
 AccuracyGoal -> 11, PrecisionGoal -> 11, StartingStepSize -> 10^-10, MaxSteps -> 10^6];
If[!MatchQ[sol, _InterpolatingFunction] || sol["Domain"][[1, 2]] < 1000,
 Print["IDA did not reach the freeze-out endpoint"]; Exit[1]];
omega = 2744 10^5 mStar Exp[sol[1000]];
check["SR2-B2r", Abs[omega/(12/100) - 1] < 10^-6,
 StringJoin["IDA freeze-out at the CVODE solution mass gives Omega h^2 = ",
  ToString[N[omega], InputForm],
  ", matching the target within one part per million"]];
Exit[0];
