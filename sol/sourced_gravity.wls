If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

(* Flat FLRW sourced by the dilute pair fluid: energy density rho = mB n + lam n^2
 and pressure P = lam n^2, with the pair number conserved (n ~ a^-3). Exact
 continuity and acceleration identities, and the closed-form scale factor
 u = a^3 = (3 A/4)(t+c)^2 - B/A with A = mB n0, B = lam n0^2, against the IDA
 integration. Reduced Planck units: H^2 = rho/3. *)
nn[t_] := n0 ascale[t]^-3;
rho[t_] := mB nn[t] + lam nn[t]^2;
press[t_] := lam nn[t]^2;
hubble[t_] := ascale'[t]/ascale[t];
continuity = Simplify[rho'[t] + 3 hubble[t] (rho[t] + press[t])];
acceleration = Simplify[
 D[hubble[t]^2 - rho[t]/3, t] /. ascale''[t] -> accel ascale[t]];
accelSolved = Simplify[accel /. First[Solve[acceleration == 0, accel]]
 /. ascale'[t] -> Sqrt[rho[t]/3] ascale[t]];
check["SR2-G1", continuity === 0 &&
 Simplify[accelSolved + (rho[t] + 3 press[t])/6] === 0,
 "Pair-number conservation gives exact continuity, and the acceleration equation a''/a = -(rho+3P)/6 follows from the Friedmann constraint"];

(* Fix the constant by a(0) = 1: (3A/4) c^2 - B/A = 1 -> c = 2 Sqrt[(1 + B/A)/(3 A)]. *)
cConst[A_, B_] := 2 Sqrt[(1 + B/A)/(3 A)];
aClosed[t_, A_, B_] := ((3 A/4) (t + cConst[A, B])^2 - B/A)^(1/3);
numeric = NDSolveValue[{a1'[t] == Sqrt[(1/a1[t]^3 + 1/a1[t]^6)/3] a1[t],
  a1[0] == 1}, a1, {t, 0, 20}, Method -> {"TimeIntegration" -> "IDA"},
 AccuracyGoal -> 12, PrecisionGoal -> 12];
flrwError = Max[Table[Abs[numeric[t] - aClosed[t, 1, 1]], {t, 0, 20, 1/2}]];
check["SR2-G2", flrwError < 10^-9,
 StringJoin["IDA integration of the sourced flat FLRW matches the closed form a^3 = (3A/4)(t+c)^2 - B/A: maximum absolute scale-factor error ",
   ToString[flrwError, InputForm], " at unit A and B, sampled every half time unit from 0 through 20"]];
wExact[a_] := 1/(a^3 + 1);
check["SR2-G3", Abs[press[t]/rho[t] /. {n0 -> 1, mB -> 1, lam -> 1,
   ascale[t] -> 2}] == wExact[2] && N[wExact[1/2]] > 8/10 && N[wExact[10]] < 10^-2,
 StringJoin["The pair-fluid w = B/(A a^3 + B) equals exactly one ninth at twice the unit scale, is ",
  ToString[N[wExact[1/2]], InputForm], " at half the unit scale (above 0.8), and is ",
  ToString[N[wExact[10]], InputForm], " at ten times it (below 0.01)"]];

(* Static sphere of the same fluid. With P = K rhoM^2 and rho = rhoM + P the
 Newtonian limit is the index-one Lane-Emden polytrope: radius sqrt(pi K/(2 G))
 independent of the central density, mass 4 pi^2 rhoC/aLE^3. Units K = G = 1.
 The integration variable y = Sqrt[P] = rhoM keeps the surface regular:
 2 y y' = P' turns TOV into y' = -(1 + 2 y)(m + 4 pi r^3 y^2)/(2 r (r - 2 m)). *)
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
leRadius = Sqrt[Pi/2];
{rWeak, mWeak} = tov[10^-4];
leMass = 4 Pi^2 10^-4/(2 Pi)^(3/2);
check["SR2-G4", Abs[rWeak/leRadius - 1] < 10^-3 && Abs[mWeak/leMass - 1] < 10^-3,
 StringJoin["Weak-field TOV sphere of the pair fluid matches the exact index-one Lane-Emden radius Sqrt[pi/2] and mass: radius ratio ",
  ToString[rWeak/leRadius, InputForm], ", mass ratio ", ToString[mWeak/leMass, InputForm]]];
{rStrong, mStrong} = tov[1/100];
check["SR2-G5", Abs[rStrong/leRadius - 1] > 3/1000 && rStrong > 2 mStrong,
 StringJoin["At one hundred times the weak central density the TOV radius ",
  ToString[rStrong, InputForm], " deviates measurably from the Newtonian value while staying outside its own horizon (mass ",
  ToString[mStrong, InputForm], ")"]];
Print["values\t", ToString[{rWeak, mWeak, rStrong, mStrong}, InputForm]];
Exit[0];
