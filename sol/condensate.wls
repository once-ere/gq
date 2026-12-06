If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

(* Direct built-in eigensystem for cutoff discretization, separate from the
 Perron/Collatz solvers. The energy scale is k_max^2 divided by fermion mass. *)
n = 128;
grid = N[Table[(j - 1/2)/n, {j, n}]];
radial = grid^2/n;
avg[a_, b_, mm_] := mm^2 Log[(mm^2 + (a+b)^2)/(mm^2 + (a-b)^2)]/(4 a b);
kernel = Outer[(1.6 avg[#1, #2, 8.] - (3.2/9) avg[#1, #2, 24.]) &, grid, grid];
symmetric[b_?NumericQ] := Module[{rw = Sqrt[radial/(grid^2+b)]}, Outer[Times, rw, rw] kernel];
ev[b_?NumericQ] := Max[Eigenvalues[symmetric[b], 2]];
b = x /. FindRoot[ev[x] == 1, {x, 0.015, 0.018}, AccuracyGoal -> 11, PrecisionGoal -> 11];
xi = grid^2/2 + b/4;
start = ConstantArray[0.1, n];
iterate[fn_] := FixedPoint[kernel.(radial fn[#]) &, start, 1000,
 SameTest -> (Max[Abs[#1-#2]] < 10^-13 &)];
hs = iterate[(#/ (2 Sqrt[xi^2+#^2])) &];
cjt = iterate[(Sin[ArcTan[xi, #]]/2) &];
ks = iterate[(With[{ratio = #/(Sqrt[xi^2+#^2]+xi)}, ratio/(1+ratio^2)]) &];
quasi = Sqrt[xi^2+hs^2];
grand = 2 Total[radial (hs^2/(2 quasi)+xi-quasi)];
check["SR-W1", b > 0 && Min[hs] > 0.01 && Max[Abs[hs-cjt]] < 10^-9 &&
 Max[Abs[hs-ks]] < 10^-9 && grand < 0,
 "Cutoff eigensystem and three static quasifree stationarity routes give a positive singlet gap and lower paired grand potential"];
Print["values\t", ToString[{b, Min[hs], 2 Min[quasi], grand}, InputForm]];

eigenvector = First[Eigenvectors[symmetric[b], 1]];
slopeWeight = Sqrt[radial/(grid^2+b)];
wave = eigenvector/slopeWeight;
wave = wave/Max[Abs[wave]];
residue = 2 Total[radial wave^2/(grid^2+b)^2];
quartic = 2 Total[radial wave^4/(grid^2+b)^3]/residue^2;
generator = {{ep + 2 lam nn, 2 lam nn}, {-2 lam nn, -ep-2 lam nn}};
check["SR-W2", residue > 0 && quartic > 0 &&
 Expand[Det[omega IdentityMatrix[2]-generator]] == Expand[omega^2 - ep (ep + 4 lam nn)],
 "Positive projected pair pole weight and quartic; phase-density linearization yields the stated sound dispersion"];
Print["pole\t", ToString[{residue, quartic}, InputForm]];
staticOrder = -chem nn + lam nn^2;
restEnergy = pairMass nn + lam nn^2;
check["SR-W3", Simplify[D[staticOrder, nn] /. nn -> chem/(2 lam), lam > 0] == 0 &&
 Expand[nn D[restEnergy, nn] - restEnergy] == lam nn^2,
 "The uniform projected-action saddle satisfies 2 lambda n=chemical shift; n times the EOS energy derivative minus the energy is the quartic pressure"];

(* Compare the projected quadratic actions in a common pole normalization. *)
den = grid^2 + b;
p0 = Total[radial wave^2/den];
forms[s_?NumericQ] := Module[{cost = den - s, bubble, constrained},
 bubble = Total[radial wave^2/cost];
 constrained = p0 wave/(bubble cost);
 2 {p0 - bubble, p0^2/bubble - p0, Total[radial cost constrained^2] - p0}];
step = b/10000;
slopes = (forms[-step] - forms[step])/(2 step residue);
gradients = forms[-step]/(4 step residue);
check["SR-W4a", Max[Abs[slopes - 1]] < 10^-6 && Max[Abs[gradients - 1/4]] < 10^-4,
 StringJoin["Projected HS, CJT and constrained KS time/space coefficients agree after normalization; ",
  "max errors ", ToString[Max[Abs[slopes - 1]], InputForm], " relative in pole slope and ",
  ToString[Max[Abs[gradients - 1/4]], InputForm], " absolute in gradient coefficient"]];

energy[data_?NumericQ] := Sqrt[(den/2)^2 + data^2 wave^2];
loop[data_?NumericQ] := Total[radial data^2 wave^2/(energy[data] + den/2)];
anomalous[data_?NumericQ] := Total[radial data wave^2/(2 energy[data])];
potentials[amp_?NumericQ] := Module[{target = p0 amp, src, v},
 src = source /. FindRoot[anomalous[source] == target, {source, amp, amp 1.001},
   AccuracyGoal -> 14, PrecisionGoal -> 14];
 v = src wave/(energy[src] + den/2);
 2 {p0 amp^2 - loop[amp], 2 src target - loop[src] - target^2/p0,
     Total[radial den v^2/(1 + v^2)] - target^2/p0}/(quartic (residue amp^2)^2)];
differences = (Max[Abs[potentials[b #] - 1]] &) /@ {0.005, 0.01, 0.02};
check["SR-W5a", Max[differences] < 2 10^-3 && First[differences] < Last[differences]/8,
 StringJoin["Three projected static potentials converge to the same canonical quartic: fractional errors ",
  ToString[differences, InputForm]]];
Exit[0];
