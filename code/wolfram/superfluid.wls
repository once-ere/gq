(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   superfluid.wls -- PROJECT gq, items [4],[5]: third, independent computation
   of the spin-zero superfluid of pairs of dark spinors, and the figure of the
   three effective potentials V_HS, V_CJT, V_KS.

   MODEL (units k_max = 1): eps(k) = Sqrt[k^2 + mstar^2]; xi-+ = eps -+ mu;
   E-+ = Sqrt[xi-+^2 + Delta^2];  I[f] = (1/(2 Pi^2)) Int_0^1 k^2 f dk;
     gap equation  1/G = I[1/E- + 1/E+];
     V_HS(Delta) = Delta^2/G - 2 I[(E- - |xi-|) + (E+ - xi+)];
     V_CJT(Delta) = 2 I[xi-(1 - xi-/E-) - (xi- - |xi-|) + xi+(1 - xi+/E+)] - G chi^2,
     chi = I[Delta/E- + Delta/E+];   n = 2 I[(1 - xi-/E-) - (1 - xi+/E+)].
   METHOD: NIntegrate with the Fermi momentum given as a break point; FindRoot
   on the gap equation; FindMinimum on V_CJT (an independent route to Delta_0).
   The KS curve of the figure is read from the table written by the Rust
   program (reports/superfluid/potentials_rust.tsv); the HS and CJT curves are
   computed here and compared with that table.
   RUN: code/scripts/wolfram_run.sh code/wolfram/superfluid.wls   (from the top folder of the repository)
   OUTPUT: reports/superfluid/results_wolfram.tsv; figures/fig_superfluid_potentials.pdf, .png
   =========================================================================== *)
mstar = 0.428345287865; mu = 0.6; g = 12.; kF = Sqrt[mu^2 - mstar^2];
eps[k_] := Sqrt[k^2 + mstar^2];
int[f_] := NIntegrate[k^2 f[k], {k, 0, kF, 1}, PrecisionGoal -> 11, AccuracyGoal -> 14, MaxRecursion -> 30]/(2 Pi^2);
En[x_, d_] := Sqrt[x^2 + d^2];
gapRhs[d_?NumericQ] := int[Function[k, 1/En[eps[k] - mu, d] + 1/En[eps[k] + mu, d]]];
vHS[d_?NumericQ] := d^2/g - 2 int[Function[k, (En[eps[k] - mu, d] - Abs[eps[k] - mu]) + (En[eps[k] + mu, d] - (eps[k] + mu))]];
chi[d_?NumericQ] := int[Function[k, d/En[eps[k] - mu, d] + d/En[eps[k] + mu, d]]];
vCJT[d_?NumericQ] := 2 int[Function[k, With[{xm = eps[k] - mu, xp = eps[k] + mu},
      xm (1 - xm/En[xm, d]) - (xm - Abs[xm]) + xp (1 - xp/En[xp, d])]]] - g chi[d]^2;
dens[d_?NumericQ] := 2 int[Function[k, (1 - (eps[k] - mu)/En[eps[k] - mu, d]) - (1 - (eps[k] + mu)/En[eps[k] + mu, d])]];
d0 = dd /. FindRoot[gapRhs[dd] == 1/g, {dd, 0.08, 0.12}];
d0cjt = dd /. Last[FindMinimum[vCJT[dd], {dd, 0.08, 0.05, 0.15}]];
rows = {{"Delta_0 (gap equation)", d0}, {"Delta_0 (minimum of V_CJT)", d0cjt}, {"V_HS(Delta_0)", vHS[d0]}, {"V_CJT(Delta_0)", vCJT[d0]},
   {"first excited state 2 Delta_0", 2 d0}, {"density n_N", dens[d0]}};
Scan[Print[StringPadRight[#[[1]], 34], ToString[#[[2]], InputForm]] &, rows];
tab = Select[Import["reports/superfluid/potentials_rust.tsv", "TSV"], Length[#] == 4 && VectorQ[#, NumericQ] &];   (* numeric rows only *)
maxDiff = Max[Table[Max[Abs[vHS[t[[1]]] - t[[2]]], Abs[If[t[[1]] > 0, vCJT[t[[1]]], 0] - t[[3]]]], {t, tab[[1 ;; ;; 6]]}]];
Print["largest difference from the Rust table of V_HS and V_CJT: ", ToString[maxDiff, InputForm]];
ok = Abs[d0 - 0.0943713398] < 10^-7 && Abs[d0cjt - d0] < 10^-5 && Abs[vHS[d0] + 1.153706*^-4] < 10^-9 && maxDiff < 10^-8;
Print["AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/superfluid/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"largest difference from the Rust table", ToString[maxDiff, InputForm]}, {"agrees with the Rust values (1 = yes)", If[ok, 1, 0]}}], "TSV"];
(* the labels of the figure are typeset with the symbols of the project: k_max in sans-serif, italic letters with roman labels *)
it[s_] := Style[s, Italic]; kmaxS = Subscript[Style["k", FontFamily -> "Helvetica"], "max"];
fig = ListLinePlot[{Transpose[{tab[[All, 1]], 10^4 tab[[All, 2]]}], Transpose[{tab[[All, 1]], 10^4 tab[[All, 3]]}], Transpose[{tab[[All, 1]], 10^4 tab[[All, 4]]}]},
   PlotStyle -> {Directive[RGBColor[0, 0.447, 0.698], AbsoluteThickness[2]], Directive[RGBColor[0.835, 0.369, 0], AbsoluteThickness[2], Dashed],
     Directive[RGBColor[0, 0.62, 0.451], AbsoluteThickness[2], DotDashed]},
   Frame -> True, FrameLabel -> {Row[{"pair field  |", "\[CapitalDelta]", "| / ", kmaxS}], Row[{Superscript["10", "4"], " ", Subscript[it["V"], "eff"], "(|", "\[CapitalDelta]", "|) / ", Superscript[kmaxS, "4"]}]},
   PlotRange -> {{0, 0.3}, {-2.5, 6}}, LabelStyle -> Directive[Black, 13], ImageSize -> 520,
   PlotLegends -> Placed[LineLegend[{Row[{"HS (fixed ", Subscript["\[Mu]", "N"], ")"}], Row[{"CJT (fixed ", Subscript["\[Mu]", "N"], ")"}], Row[{"KS (fixed density ", Subscript[it["n"], "N"], ")"}]}, LabelStyle -> 12], {0.3, 0.8}],
   Epilog -> {Black, PointSize[0.016], Point[{d0, 10^4 vHS[d0]}], Text[Style[Row[{"HS and CJT stationary point |", "\[CapitalDelta]", "| = ", ToString[NumberForm[d0, {3, 4}]], " ", kmaxS}], 11], {0.19, -2.1}]},
   PlotLabel -> Style[Row[{"Effective potentials of the pair field (", Subscript[it["G"], "pair"], " = 12/", Superscript[kmaxS, "2"], ", ", Subscript["\[Mu]", "N"], " = 0.6 ", kmaxS, ")"}], 12, Black]];
Export["figures/fig_superfluid_potentials.pdf", fig];
Export["figures/fig_superfluid_potentials.png", fig, ImageResolution -> 200];
Print["written figures/fig_superfluid_potentials.pdf and .png"];
