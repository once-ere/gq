If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];

check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail],
 Print[id, "\tFAILED\t", detail]; Exit[1]];

(* Independent twin of the collective-response scan. The saddle is recomputed
 with the built-in eigensystem machinery of the committed condensate program:
 cutoff grid, singlet kernel, gap iteration, then the two-level responses
 chi11 = (xi/E)^2 2E/(4E^2-w^2), chi22 = 2E/(4E^2-w^2),
 chi12 = -chi21 = (xi/E) w/(4E^2-w^2) in the real form of the block operator. *)
n = 96;
grid = N[Table[(j - 1/2)/n, {j, n}]];
radial = grid^2/n;
avg[a_, b_, mm_] := mm^2 Log[(mm^2 + (a + b)^2)/(mm^2 + (a - b)^2)]/(4 a b);
kernel = Outer[(1.6 avg[#1, #2, 8.] - (3.2/9) avg[#1, #2, 24.]) &, grid, grid];
symmetric[b_?NumericQ] := Module[{rw = Sqrt[radial/(grid^2 + b)]},
 Outer[Times, rw, rw] kernel];
ev[b_?NumericQ] := Max[Eigenvalues[symmetric[b], 2]];
binding = x /. FindRoot[ev[x] == 1, {x, 0.015, 0.018},
 AccuracyGoal -> 11, PrecisionGoal -> 11];
xi = grid^2/2 + binding/4;
gap = FixedPoint[kernel.(radial (#/(2 Sqrt[xi^2 + #^2]))) &,
 ConstantArray[0.1, n], 1000, SameTest -> (Max[Abs[#1 - #2]] < 10^-13 &)];
energy = Sqrt[xi^2 + gap^2];
threshold = 2 Min[energy];

measure = radial;
coupled[w_?NumericQ] := Module[{den = 4 energy^2 - w^2, c11, c22, c12, kc},
 c11 = (xi/energy)^2 2 energy/den; c22 = 2 energy/den;
 c12 = (xi/energy) w/den;
 kc = kernel Table[measure[[j]], {i, n}, {j, n}];
 (* Real symmetric form: conjugating the phase block by the imaginary unit
  carries the cross block with the SAME sign to both off-diagonal positions. *)
 ArrayFlatten[{{IdentityMatrix[n] - kc Table[c11[[j]], {i, n}, {j, n}],
    -kc Table[c12[[j]], {i, n}, {j, n}]},
   {-kc Table[c12[[j]], {i, n}, {j, n}],
    IdentityMatrix[n] - kc Table[c22[[j]], {i, n}, {j, n}]}}]];
phaseOp[w_?NumericQ] := Module[{den = 4 energy^2 - w^2, c22},
 c22 = 2 energy/den;
 IdentityMatrix[n] - kernel Table[measure[[j]] c22[[j]], {i, n}, {j, n}]];

nullSize = Min[SingularValueList[phaseOp[0.], Tolerance -> 0]];
regular = Min[SingularValueList[phaseOp[0.3 threshold], Tolerance -> 0]];
check["SR2-W4", nullSize < 10^-7 && regular > 1000 nullSize,
 StringJoin["Goldstone null direction at zero frequency (smallest singular value ",
  ToString[nullSize, InputForm], "), regular at 0.3 threshold (",
  ToString[regular, InputForm], ")"]];

dets = Table[Det[coupled[threshold (0.02 + 0.9775 (s - 1)/47)]], {s, 48}];
check["SR2-W5", Length[Union[Sign[dets]]] == 1 && Min[Abs[dets]] > 10^-8,
 StringJoin["The coupled determinant keeps one sign at the 48 sampled sub-threshold frequencies with magnitude at least ",
  ToString[Min[Abs[dets]], InputForm],
  ": no sign-crossing collective zero beyond the Goldstone on the sampled window"]];

ampBlock[w_?NumericQ] := Module[{den = 4 energy^2 - w^2, c11},
 c11 = (xi/energy)^2 2 energy/den;
 IdentityMatrix[n] - kernel Table[measure[[j]] c11[[j]], {i, n}, {j, n}]];
(* FindRoot evaluates the determinant at its own zero, where the matrix is
 singular by construction; the conditioning message is expected and harmless. *)
Off[Det::luc];
ampSigns = Table[{threshold (0.02 + 0.9775 (s - 1)/47),
  Sign[Det[ampBlock[threshold (0.02 + 0.9775 (s - 1)/47)]]]}, {s, 48}];
flips = Select[Partition[ampSigns, 2, 1], #[[1, 2]] #[[2, 2]] < 0 &];
crossing = If[flips === {}, Indeterminate,
 w /. FindRoot[Det[ampBlock[w]] == 0,
  {w, flips[[1, 1, 1]], flips[[1, 2, 1]]}, AccuracyGoal -> 10]];
check["SR2-W6", Length[flips] == 1 && NumericQ[crossing] &&
  Abs[crossing/threshold - 0.9685] < 0.01,
 StringJoin["The decoupled amplitude block alone crosses once below threshold, at ",
  ToString[crossing, InputForm], " = ",
  ToString[crossing/threshold, InputForm], " of threshold"]];
Exit[0];
