If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

(* Independent IDA integration of the pair-fluid TOV mass curve, in the regular
 variable y = Sqrt[P] = rhoM, units K = G = 1, as in the committed sphere stage. *)
tov[rhoC_?NumericQ] := Module[{sol, radius},
 sol = NDSolveValue[{
   ys'[r] == -(1 + 2 ys[r]) (mr[r] + 4 Pi r^3 ys[r]^2)/(2 r (r - 2 mr[r])),
   mr'[r] == 4 Pi (ys[r] + ys[r]^2) r^2,
   ys[10^-8] == rhoC, mr[10^-8] == 0,
   WhenEvent[ys[r] < 10^-6 rhoC, "StopIntegration"]},
  {ys, mr}, {r, 10^-8, 10}, Method -> {"TimeIntegration" -> "IDA"},
  AccuracyGoal -> 12, PrecisionGoal -> 12];
 radius = sol[[1]]["Domain"][[1, 2]];
 {radius, sol[[2]][radius]}];
massOf[rhoC_?NumericQ] := tov[rhoC][[2]];

(* The line-search tolerance note at machine precision is expected at a
 flat quadratic peak and does not affect the verified agreement checks. *)
Off[FindMaximum::lstol];
peak = FindMaximum[massOf[rc], {rc, 0.3, 0.2, 0.5},
 AccuracyGoal -> 7, PrecisionGoal -> 7];
{radiusPeak, massPeak} = tov[rc /. peak[[2]]];
check["SR2-Z1", Abs[massPeak/0.163728 - 1] < 10^-4 &&
  Abs[(rc /. peak[[2]])/0.318203 - 1] < 10^-3 &&
  Abs[radiusPeak/0.763541 - 1] < 10^-3,
 StringJoin["IDA mass curve peaks at mass ", ToString[massPeak, InputForm],
  ", central density ", ToString[rc /. peak[[2]], InputForm], ", radius ",
  ToString[radiusPeak, InputForm],
  ": consistent with the reference values; compare with CVODE via summarize2.py"]];
check["SR2-Z2", massOf[0.1] < massPeak && massOf[0.9] < massPeak,
 StringJoin["The mass falls on both sides of the peak: ",
  ToString[massOf[0.1], InputForm], " and ", ToString[massOf[0.9], InputForm],
  " against ", ToString[massPeak, InputForm],
  ": an interior turning point of the static family"]];
Exit[0];
