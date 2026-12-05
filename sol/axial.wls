If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

(* New dark potential parameter: an independent gauge-singlet angular
 direction with its radial mode held at the symmetry-breaking minimum.
 All cosmological numbers are benchmark inputs/outputs, not fitted data. *)
kinetic = (v1^2 (p1 + z)^2 + v2^2 (p2 + z)^2)/2;
eliminated = Simplify[kinetic /. First[Solve[D[kinetic, z] == 0, z]]];
check["SR-A1", Simplify[eliminated == v1^2 v2^2 (p1-p2)^2/(2 (v1^2+v2^2)),
 v1 > 0 && v2 > 0] && Expand[(v1^2 + v2^2)^2 - 4 v1^2 v2^2] == Expand[(v1^2-v2^2)^2],
 "Eliminating the shared gauge phase for two doublets gives the relative angular coefficient bounded by one quarter of the squared Higgs norm"];

pressure[qq_, vv_] := qq^2/2 - vv;
density[qq_, vv_] := qq^2/2 + vv;
potential[x_, height_] := height (1-Cos[x]);
expansion[x_?NumericQ, q_?NumericQ, efold_?NumericQ, height_?NumericQ] :=
 Sqrt[(0.9 Exp[-3 efold] + density[q, potential[x, height]])/3];
start = Log[0.03];
history[height_, tol_] := NDSolveValue[
 {angle'[nf] == speed[nf]/expansion[angle[nf], speed[nf], nf, height],
  speed'[nf] == -3 speed[nf] - height Sin[angle[nf]]/expansion[angle[nf], speed[nf], nf, height],
  angle[start] == 2.9, speed[start] == 0},
 {angle, speed}, {nf, start, 0.002}, Method -> {"TimeIntegration" -> "IDA"},
 AccuracyGoal -> tol, PrecisionGoal -> tol, MaxSteps -> 20000];
height = 1.09;
track = history[height, 9];
refined = history[height, 11];
sample[n_?NumericQ] := Module[{ph = refined[[1]][n], vel = refined[[2]][n], vv, rho, pr, rm},
 vv = potential[ph, height]; rho = density[vel, vv]; pr = pressure[vel, vv]; rm = 0.9 Exp[-3 n];
 {Exp[n], pr/rho, rho/(rho+rm), (rho+rm+3 pr)/(rho+rm)}];
today = sample[0];
variation = Max[Abs[(#[0] & /@ track) - (#[0] & /@ refined)]];
check["SR-A2", variation < 10^-7 && 0.65 < today[[3]] < 0.75 && today[[2]] < -0.9 && today[[4]] < 0,
 "A flat matter-plus-frozen-radial scalar benchmark accelerates at unit scale factor and the IDA solution is stable under tolerance refinement"];
check["SR-A3", And @@ Table[sample[n][[2]] >= -1-10^-12, {n, start, 0, -start/100}],
 "The canonical scalar benchmark respects w >= -1 throughout the sampled interval"];
Print["benchmark\t", StringRiffle[ToString[#, InputForm] & /@ today, "\t"]];
curve = Table[sample[n], {n, start, 0, -start/100}];
If[Export["sol/results/axial_curve.tsv", Prepend[curve, {"scale_factor", "w_scalar", "scalar_fraction", "acceleration_test"}], "TSV"] === $Failed, Exit[1]];
Exit[0];
