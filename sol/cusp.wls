If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

(* Independent IDA verification that the gravitational mass and the proper
 rest-mass count of the pair-fluid spheres peak at the same central density.
 Units K = G = 1; y = Sqrt[P] = rhoM keeps the surface regular. *)
star[rhoC_?NumericQ] := Module[{sol, radius},
 sol = NDSolveValue[{
   ys'[r] == -(1 + 2 ys[r]) (mr[r] + 4 Pi r^3 ys[r]^2)/(2 r (r - 2 mr[r])),
   mr'[r] == 4 Pi (ys[r] + ys[r]^2) r^2,
   nr'[r] == 4 Pi ys[r] r^2/Sqrt[1 - 2 mr[r]/r],
   ys[10^-8] == rhoC, mr[10^-8] == 0, nr[10^-8] == 0,
   WhenEvent[ys[r] < 10^-6 rhoC, "StopIntegration"]},
  {ys, mr, nr}, {r, 10^-8, 10}, Method -> {"TimeIntegration" -> "IDA"},
  AccuracyGoal -> 12, PrecisionGoal -> 12];
 radius = sol[[1]]["Domain"][[1, 2]];
 {sol[[2]][radius], sol[[3]][radius]}];
Off[FindMaximum::lstol];
massOf[rc_?NumericQ] := star[rc][[1]];
numberOf[rc_?NumericQ] := star[rc][[2]];
massPeak = rc /. Last[FindMaximum[massOf[rc], {rc, 0.3, 0.25, 0.4},
 AccuracyGoal -> 7, PrecisionGoal -> 7]];
numberPeak = rc /. Last[FindMaximum[numberOf[rc], {rc, 0.3, 0.25, 0.4},
 AccuracyGoal -> 7, PrecisionGoal -> 7]];
separation = Abs[massPeak - numberPeak]/massPeak;
check["SR2-O1", separation < 10^-6,
 StringJoin["IDA mass and rest-mass-count peaks sit at ",
  ToString[massPeak, InputForm], " and ", ToString[numberPeak, InputForm],
  ": coincident within ", ToString[separation, InputForm]]];
{mAt, nAt} = star[3/10];
check["SR2-O2", mAt < nAt,
 StringJoin["At central density 0.3 the configuration is bound: mass ",
  ToString[mAt, InputForm], " below the rest-mass count ",
  ToString[nAt, InputForm]]];
Exit[0];
