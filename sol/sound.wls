If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

(* Independent twin of the finite-momentum Goldstone-branch measurement.
 Saddle machinery as in the committed condensate program; quasiparticle-pair
 responses at total momentum Q averaged over the angle between k and Q; the
 coupled operator in the real symmetric form, whose determinant zero below the
 continuum is the branch. *)
n = 96;
grid = N[Table[(j - 1/2)/n, {j, n}]];
radial = grid^2/n;
avg[a_, b_, mm_] := mm^2 Log[(mm^2 + (a + b)^2)/(mm^2 + (a - b)^2)]/(4 a b);
kernelOf[x_, k_] := 1.6 avg[x, k, 8.] - (3.2/9) avg[x, k, 24.];
kernel = Outer[kernelOf, grid, grid];
symmetric[b_?NumericQ] := Module[{rw = Sqrt[radial/(grid^2 + b)]},
 Outer[Times, rw, rw] kernel];
ev[b_?NumericQ] := Max[Eigenvalues[symmetric[b], 2]];
binding = x /. FindRoot[ev[x] == 1,
 {x, 0.015, 0.018}, AccuracyGoal -> 11, PrecisionGoal -> 11];
mu = -binding/4;
xi = grid^2/2 - mu;
gap = FixedPoint[kernel.(radial (#/(2 Sqrt[xi^2 + #^2]))) &,
 ConstantArray[0.1, n], 1000, SameTest -> (Max[Abs[#1 - #2]] < 10^-13 &)];
anomalous = gap/(2 Sqrt[xi^2 + gap^2]);
gapAt[x_?NumericQ] := Sum[kernelOf[x, grid[[j]]] radial[[j]] anomalous[[j]], {j, n}];

angularNodes = 12;
gaussData = Most[NIntegrate`GaussRuleData[angularNodes, MachinePrecision]];
cosines = 2 gaussData[[1]] - 1;
aweights = gaussData[[2]];
coherence[q_?NumericQ] := Table[Module[
  {k = grid[[j]], k1, k2, quasi},
  Table[
   k1 = Sqrt[k^2 + q^2/4 + k q cosines[[a]]];
   k2 = Sqrt[k^2 + q^2/4 - k q cosines[[a]]];
   quasi = Table[Module[{xx = kk^2/2 - mu, dd = gapAt[kk], ee},
     ee = Sqrt[xx^2 + dd^2];
     {Sqrt[(1 + xx/ee)/2], Sqrt[(1 - xx/ee)/2], ee}], {kk, {k1, k2}}];
   {aweights[[a]],
    quasi[[1, 1]] quasi[[2, 1]] - quasi[[1, 2]] quasi[[2, 2]],
    quasi[[1, 1]] quasi[[2, 1]] + quasi[[1, 2]] quasi[[2, 2]],
    quasi[[1, 3]] + quasi[[2, 3]]}, {a, angularNodes}]], {j, n}];
responses[table_, w_?NumericQ] := Table[Module[{rows = table[[j]], den},
  den = rows[[All, 4]]^2 - w^2;
  {Total[rows[[All, 1]] rows[[All, 2]]^2 rows[[All, 4]]/den],
   Total[rows[[All, 1]] rows[[All, 3]]^2 rows[[All, 4]]/den],
   Total[rows[[All, 1]] rows[[All, 2]] rows[[All, 3]] w/den]}], {j, n}];
operator[table_, w_?NumericQ] := Module[{r = responses[table, w], kc},
 kc = kernel Table[radial[[j]], {i, n}, {j, n}];
 ArrayFlatten[{{IdentityMatrix[n] - kc Table[r[[j, 1]], {i, n}, {j, n}],
    -kc Table[r[[j, 3]], {i, n}, {j, n}]},
   {-kc Table[r[[j, 3]], {i, n}, {j, n}],
    IdentityMatrix[n] - kc Table[r[[j, 2]], {i, n}, {j, n}]}}]];
(* The bisection evaluates the determinant at its own zero, where the matrix is
 singular by construction; the conditioning message is expected and harmless. *)
Off[Det::luc];
branch[q_?NumericQ] := Module[{table = coherence[q], cont, lo, hi, s0},
 cont = Min[Table[Min[table[[j, All, 4]]], {j, n}]];
 s0 = Sign[Det[operator[table, 0.002 cont]]];
 {lo, hi} = {0.002 cont, 0.002 cont};
 Do[hi = cont (0.002 + 0.995 (s - 1)/24);
  If[Sign[Det[operator[table, hi]]] =!= s0, Break[]];
  lo = hi, {s, 2, 25}];
 Do[Module[{mid = (lo + hi)/2},
   If[Sign[Det[operator[table, mid]]] === s0, lo = mid, hi = mid]], {40}];
 {(lo + hi)/2, cont}];

{w1, c1} = branch[0.002];
{w2, c2} = branch[0.004];
speed = (w1/0.002) + ((w1/0.002) - (w2/0.004))/3;
check["SR2-Y1", 0 < w1 < c1 && 0 < w2 < c2,
 StringJoin["Goldstone branch below the continuum at Q=0.002 and 0.004: omega = ",
  ToString[w1, InputForm], ", ", ToString[w2, InputForm]]];
check["SR2-Y2", Abs[speed/0.061884251 - 1] < 10^-3,
 StringJoin["Extrapolated sound speed ", ToString[speed, InputForm],
  " agrees with the independent Python measurement 0.061884 to better than one part in a thousand"]];
check["SR2-Y3", Abs[speed/Sqrt[(binding + 2 mu)/2] - 1] < 0.05,
 StringJoin["The measured speed differs from the leading projected-action prediction ",
  ToString[Sqrt[(binding + 2 mu)/2], InputForm], " by ",
  ToString[Abs[speed/Sqrt[(binding + 2 mu)/2] - 1], InputForm]]];
Exit[0];
