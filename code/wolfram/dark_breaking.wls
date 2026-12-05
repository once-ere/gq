(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   dark_breaking.wls -- PROJECT gq, items [1]-[3]: the first symmetry breaking
   of the dark spinor; third, independent computation (after Rust and Python)
   and the figure.

   MODEL.  V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gammaCh tau_iota Psi)^2;
   order parameter upsilon; Euclidean cutoff k_max = 1 (unit of mass):
     V(upsilon) = upsilon^2/(2 G_P) - (1/(2 Pi^2)) Integrate[k^3 Log[1 + upsilon^2/(k^2 + m_ds^2)], {k,0,1}].
   METHOD.  The integral is done symbolically by Integrate (exact closed form);
   the stationary point is found with FindRoot on dV/dupsilon; the critical
   coupling from the exact curvature of V at upsilon = 0.
   OUTPUT.  reports/dark/first_breaking_wolfram.tsv (quantity, value);
            figures/fig_first_breaking.pdf and .png: V(upsilon) - V(0) for G_P
            below and above G_crit (solid and dashed lines, readable in black
            and white; the colours are from a colour-blind-safe palette).
   RUN:  code/scripts/wolfram_run.sh code/wolfram/dark_breaking.wls   (from the top folder of the repository)
   =========================================================================== *)
mds = 1/20; gAbove = 30; gBelow = 15;
loop[u_, m_] = Integrate[k^3 Log[1 + u^2/(k^2 + m^2)], {k, 0, 1}, Assumptions -> u > 0 && m > 0];
V[u_, m_, gp_] := u^2/(2 gp) - loop[u, m]/(2 Pi^2);
V0[m_, gp_] := Limit[V[u, m, gp], u -> 0, Direction -> "FromAbove"];
(* curvature at 0: V''(0) = 1/G - (1/Pi^2) Int k^3/(k^2+m^2) dk *)
gcrit = 1/(Integrate[k^3/(k^2 + mds^2), {k, 0, 1}]/Pi^2);
ups = u /. FindRoot[D[V[u, mds, gAbove], u] == 0, {u, 2/5}, WorkingPrecision -> 30];
mstar = Sqrt[mds^2 + ups^2];
depth = V[ups, mds, gAbove] - V0[mds, gAbove];
f = Sqrt[mstar^2/(4 Pi^2) (Log[1 + 1/mstar^2] - 1/(1 + mstar^2))];
gapRes = 1/gAbove - (1 - mstar^2 Log[1 + 1/mstar^2])/(2 Pi^2);
rows = {{"m_ds", N[mds, 12]}, {"G_crit(m_ds)", N[gcrit, 12]}, {"G_P (broken benchmark)", N[gAbove, 12]},
   {"upsilon_star", N[ups, 12]}, {"m_star", N[mstar, 12]}, {"V(upsilon_star) - V(0)", N[depth, 12]},
   {"f(m_star)", N[f, 12]}, {"m_Y / g_I", N[ups/mstar f, 12]}, {"check: residual of the gap equation", N[gapRes, 6]}};
Scan[Print[StringPadRight[#[[1]], 45], ToString[N[#[[2]], 12], InputForm]] &, rows];
ok = Abs[gapRes] < 10^-12 && depth < 0;
Print["ALL CHECKS PASS: ", ok];
Export["reports/dark/first_breaking_wolfram.tsv",
  Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[N[#[[2]], 12], InputForm]} &, rows], {{"all checks pass (1 = yes)", If[ok, 1, 0]}}], "TSV"];
(* figure *)
(* the constants V(0) are computed BEFORE the plot: inside Plot the variable u is a number *)
v0Below = V0[mds, gBelow]; v0Above = V0[mds, gAbove];
(* the labels of the figure are typeset with the symbols of the project: k_max in sans-serif, italic letters with roman labels *)
it[s_] := Style[s, Italic]; kmaxS = Subscript[Style["k", FontFamily -> "Helvetica"], "max"];
fig = Plot[{10^4 (V[u, mds, gBelow] - v0Below), 10^4 (V[u, mds, gAbove] - v0Above)}, {u, 0.001, 0.6},
   PlotStyle -> {Directive[RGBColor[0, 0.447, 0.698], AbsoluteThickness[2]], Directive[RGBColor[0.835, 0.369, 0], AbsoluteThickness[2], Dashed]},
   Frame -> True, FrameLabel -> {Row[{"order parameter  ", "\[Upsilon]", " / ", kmaxS}], Row[{Superscript["10", "4"], " [", it["V"], "(", "\[Upsilon]", ") \[Minus] ", it["V"], "(0)] / ", Superscript[kmaxS, "4"]}]},
   PlotRange -> {{0, 0.6}, {-8, 12}}, LabelStyle -> Directive[Black, 13], ImageSize -> 520,
   PlotLegends -> Placed[LineLegend[{Row[{Subscript[it["G"], "P"], " = ", ToString[gBelow], " / ", Superscript[kmaxS, "2"], ": symmetric"}],
      Row[{Subscript[it["G"], "P"], " = ", ToString[gAbove], " / ", Superscript[kmaxS, "2"], ": broken"}]}, LabelStyle -> 11], {0.78, 0.66}],
   Epilog -> {Black, PointSize[0.018], Point[{N[ups], 10^4 N[depth]}], Text[Style[Row[{"minimum ", Subscript["\[Upsilon]", "\[Star]"], " = ", ToString[NumberForm[N[ups], {3, 3}]], " ", kmaxS}], 11], {N[ups], 10^4 N[depth] - 1.3}],
     Text[Style[Row[{"critical coupling ", Subscript[it["G"], "crit"], " = ", ToString[NumberForm[N[gcrit], {4, 2}]], " / ", Superscript[kmaxS, "2"]}], 11], {0.468, 2.4}]},
   PlotLabel -> Style[Row[{"First breaking: ", Subscript["SU(2)", "I"], " \[Rule] ", Subscript["U(1)", "cust"], "   (", Subscript[it["m"], "ds"], " = ", ToString[N[mds]], " ", kmaxS, ")"}], 13, Black]];
Export["figures/fig_first_breaking.pdf", fig];
Export["figures/fig_first_breaking.png", fig, ImageResolution -> 200];
Print["written figures/fig_first_breaking.pdf and .png"];
