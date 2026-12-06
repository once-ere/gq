If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail], Print[id, "\tFAILED\t", detail]; Exit[1]];

(* Here the shooting variables are the fractional displacement x and the
 Lagrangian pressure perturbation divided by 6 times the central pressure. *)
r0 = 10^-6;
sf = 10^-6;
tov[r_, y_, m_] := -(1 + 2 y) (m + 4 Pi r^3 y^2)/(2 r (r - 2 m));
pGrad[r_, y_, m_] := 2 y tov[r, y, m];
ent[y_] := y (1 + 2 y);
gInv[r_, m_] := 1/(1 - 2 m/r);

shoot[central_?NumericQ, beta_?NumericQ] := Module[{sol, rr, yy, mm, xi, dp, pr, radius},
 pr = pGrad[rr, yy[rr], mm[rr]];
 sol = NDSolveValue[{
    yy'[rr] == tov[rr, yy[rr], mm[rr]],
    mm'[rr] == 4 Pi rr^2 (yy[rr] + yy[rr]^2),
    xi'[rr] == -(3 xi[rr] + 3 central^2 dp[rr]/yy[rr]^2)/rr -
       pr xi[rr]/ent[yy[rr]],
    dp'[rr] == xi[rr]/(6 central^2) (
       beta (1 + 2 yy[rr])^2 gInv[rr, mm[rr]] ent[yy[rr]] rr - 4 pr +
       rr pr^2/ent[yy[rr]] - 8 Pi gInv[rr, mm[rr]] ent[yy[rr]] yy[rr]^2 rr) +
       dp[rr] (pr/ent[yy[rr]] - 4 Pi rr gInv[rr, mm[rr]] ent[yy[rr]]),
    yy[r0] == central, mm[r0] == (4 Pi/3) (central + central^2) r0^3,
    xi[r0] == 1, dp[r0] == -1,
    WhenEvent[yy[rr] < sf central, "StopIntegration"]},
   {yy, mm, xi, dp}, {rr, r0, 3}, Method -> {"TimeIntegration" -> "IDA"},
   AccuracyGoal -> 11, PrecisionGoal -> 11, MaxSteps -> 100000];
 If[!MatchQ[sol, {_InterpolatingFunction ..}],
  Print["IDA returned no radial profile"]; Exit[1]];
 radius = sol[[1]]["Domain"][[1, 2]];
 If[radius >= 3 || Abs[sol[[1]][radius]/(sf central) - 1] > 10^-3,
  Print["IDA did not reach the stellar surface threshold"]; Exit[1]];
 {-sol[[4]][radius], radius, sol[[2]][radius], sol[[3]]}];

bracket[f_, a_, b_] := Module[{lo = a, hi = b, mid, sign = Sign[f[a]]},
 If[sign Sign[f[b]] >= 0, Print["Unbracketed IDA shooting root"]; Exit[1]];
 Do[mid = (lo + hi)/2;
  If[Sign[f[mid]] == sign, lo = mid, hi = mid], {23}];
 (lo + hi)/2];

mode[central_, a_, b_] := Module[{fun, beta, end, signs, nodes},
 fun[x_?NumericQ] := First[shoot[central, x]];
 beta = bracket[fun, a, b];
 end = shoot[central, beta];
 signs = Sign[ end[[4]] /@ Subdivide[r0, 0.999 end[[2]], 200]];
 nodes = Count[Times @@@ Partition[signs, 2, 1], -1];
 {beta (1 - 2 end[[3]]/end[[2]]), nodes}];

cases = {{0.2, 0., 0.5}, {0.45, -0.5, 0.}, {0.2, 2., 4.}, {0.45, 4., 5.}};
modes = mode @@@ cases;
frequency = modes[[All, 1]];
zeroAt[c_?NumericQ] := First[shoot[c, 0.]];
critical = bracket[zeroAt, 0.28, 0.36];
reference = Association[Rule @@@ Rest[Import["sol/results/radial_values.tsv", "TSV"]]];
names = {"fundamental_low", "fundamental_high", "overtone_low", "overtone_high", "critical_density"};
discrepancy = Max[Abs[Append[frequency, critical]/Lookup[reference, names] - 1]];
check["SR2-Ir1", modes[[All, 2]] == {0, 0, 1, 1} &&
  frequency[[1]] > 0 > frequency[[2]] && And @@ Thread[frequency[[3 ;; 4]] > 0],
 StringJoin["IDA pressure-displacement shooting gives squared frequencies ",
  ToString[frequency, InputForm], " with sampled node counts 0, 0, 1, 1"]];
check["SR2-Ir2", discrepancy < 10^-4,
 StringJoin["IDA and CVODE frequencies and critical density agree to ",
  ToString[discrepancy, InputForm], " relative; IDA critical density ",
  ToString[critical, InputForm]]];
Exit[0];
