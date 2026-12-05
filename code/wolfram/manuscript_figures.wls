(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   manuscript_figures.wls -- PROJECT gq, item [8]: the thirteen figures of the manuscript "Toward Quantum
   Gravity", at the width of one column of Physical Review D (246 points), with lettering of 8 points.

   THIS PROGRAM COMPUTES NOTHING NEW.  Every curve and every point is read from a result table that another
   program of the repository has written (folder reports/); the two observational results of the figure of
   the dark energy plane are read from the registry of the numbers of the manuscript
   (reports/manuscript/numbers_registry.tsv, written by code/python/manuscript_numbers.py).

   DESIGN.  Each figure has labelled axes with units; curves are told apart by the kind of line (solid,
   dashed, dash-dotted, dotted) and by markers, so that the figure can be read in black and white; the
   colours are those of the palette of Okabe and Ito, which colour-blind readers can tell apart.

   figure file                       prediction shown                                  tables read
   ms_first_breaking                 the first symmetry breaking                       reports/dark/potential_rust.tsv, first_breaking_rust.tsv
   ms_pair_spin                      the bound pairs of spin zero and of spin one      reports/pair/bound_core_scan_rust.tsv, bound_rust.tsv
   ms_pair_orbital                   all nine kinds of state of two dark spinors       reports/pair/bound_orbital_scan_rust.tsv, bound_rust.tsv
   ms_superfluid_potentials          the superfluid by three methods                   reports/superfluid/potentials_rust.tsv, results_rust.tsv
   ms_amplitude_kernel               the amplitude mode at twice the gap               reports/modes/kernel_rust.tsv, results_rust.tsv
   ms_gap_oscillation                the motion after a small disturbance              reports/modes/quench_rust.tsv, results_rust.tsv
   ms_zeugon_pairing                 the gap from zeugon exchange                      reports/modes/zeugon_rust.tsv, results_rust.tsv
   ms_flrw_superfluid                the superfluid in the expanding universe          reports/gravity/flrw_superfluid_rust.tsv, results_wolfram.tsv
   ms_mass_radius                    balls and their largest mass                      reports/gravity/tov_sequence_rust.tsv, results_rust.tsv, results_wolfram.tsv
   ms_ball_profile                   the gap inside a ball                             reports/gravity/tov_profile_rust.tsv
   ms_dark_energy_w                  the axial mode as thawing dark energy             reports/darkenergy/wz_curves_rust.tsv, wz_points_wolfram.tsv
   ms_w0_wa                          the axial mode against the surveys                reports/darkenergy/quintessence_rust.tsv, the registry
   ms_axial_start                    the starting angle against the cutoff             reports/darkenergy/quintessence_rust.tsv, results_rust.tsv

   OUTPUT: figures/ms_*.pdf (for the manuscript) and figures/ms_*.png (for its Markdown version)
   RUN (after run_all.sh has run the other programs, and after manuscript_numbers.py):
        code/scripts/wolfram_run.sh code/wolfram/manuscript_figures.wls   (from the top folder of the repository)
   =========================================================================== *)
(* ---- reading tables ---- *)
val[x_] := If[StringQ[x], ToExpression[StringReplace[x, {"*^" -> "*10^", "e+" -> "*10^", "e-" -> "*10^-"}]], x];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
table[file_] := numeric[Import[file, "TSV"]];
quantities[file_] := Association[(#[[1]] -> val[#[[2]]]) & /@ Select[Rest[Import[file, "TSV"]], Length[#] == 2 &]];
(* ---- style ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451];
purple = RGBColor[0.8, 0.475, 0.655]; thick = AbsoluteThickness[1.3];
solid = Directive[blue, thick]; dashed = Directive[verm, thick, AbsoluteDashing[{5, 3}]];
dotdash = Directive[green, thick, AbsoluteDashing[{6, 2, 1.5, 2}]]; dotted = Directive[purple, thick, AbsoluteDashing[{1.5, 2.5}]];
thin = Directive[Black, AbsoluteThickness[0.9]];
lab[s_] := Style[s, 8.5, Black, FontFamily -> "Helvetica", ScriptSizeMultipliers -> 0.72, ScriptMinSize -> 4];
small[s_] := Style[s, 7.5, Black, FontFamily -> "Helvetica", ScriptSizeMultipliers -> 0.72, ScriptMinSize -> 4];
smallc[s_, c_] := Style[s, 7.5, c, FontFamily -> "Helvetica", ScriptSizeMultipliers -> 0.72, ScriptMinSize -> 4];   (* the same in another grey *)
fnum[f_] := If[f == Round[f], ToString[Round[f]], ToString[f]];        (* 1. is written 1 *)
it[s_] := Style[s, Italic];
kmaxS = Subscript[Style["k", FontFamily -> "Helvetica"], "max"];
common = Sequence[Frame -> True, FrameStyle -> Directive[Black, AbsoluteThickness[0.6]], Axes -> False,
   LabelStyle -> Directive[Black, 8, FontFamily -> "Helvetica"], ImageSize -> 246, AspectRatio -> 0.74,
   ImagePadding -> {{46, 12}, {34, 6}}];
legend[styles_, labels_, pos_] := Placed[LineLegend[styles, small /@ labels, LegendMarkerSize -> {22, 9}, LegendLayout -> {"Column", 1},
    Spacings -> {0.25, 0.15}], pos];
save[name_, fig_] := (Export["figures/" <> name <> ".pdf", fig]; Export["figures/" <> name <> ".png", fig, ImageResolution -> 300];
   Print["written figures/", name, ".pdf and .png"]);

(* ---- 1. the first symmetry breaking ---- *)
pot = table["reports/dark/potential_rust.tsv"];                                   (* upsilon, V below, V above *)
fb = quantities["reports/dark/first_breaking_rust.tsv"];
fig = Show[
   ListLinePlot[{Transpose[{pot[[All, 1]], 10^4 pot[[All, 2]]}], Transpose[{pot[[All, 1]], 10^4 pot[[All, 3]]}]},
    PlotStyle -> {solid, dashed}, PlotRange -> {{0, 0.6}, {-8, 12}},
    FrameLabel -> {lab[Row[{"order parameter  ", "\[Upsilon]", " / ", kmaxS}]], lab[Row[{Superscript["10", "4"], " [", it["V"], "(", "\[Upsilon]", ") \[Minus] ", it["V"], "(0)] / ", Superscript[kmaxS, "4"]}]]},
    PlotLegends -> legend[{solid, dashed}, {"coupling below critical", "benchmark (above critical)"}, {0.675, 0.50}], common],
   Graphics[{Black, PointSize[0.022], Point[{fb["upsilon_star"], 10^4 fb["V(upsilon_star) - V(0)"]}]}]];
save["ms_first_breaking", fig];

(* ---- 2. the three effective potentials of the pair field ---- *)
sp = table["reports/superfluid/potentials_rust.tsv"];                             (* Delta, V_HS, V_CJT, V_KS *)
sf = quantities["reports/superfluid/results_rust.tsv"];
fig = Show[
   ListLinePlot[Table[Transpose[{sp[[All, 1]], 10^4 sp[[All, c]]}], {c, 2, 4}], PlotStyle -> {solid, dashed, dotdash},
    PlotRange -> {{0, 0.3}, {-2.5, 6}},
    FrameLabel -> {lab[Row[{"pair field  |", "\[CapitalDelta]", "| / ", kmaxS}]], lab[Row[{Superscript["10", "4"], " ", Subscript[it["V"], "eff"], "(|", "\[CapitalDelta]", "|) / ", Superscript[kmaxS, "4"]}]]},
    PlotLegends -> legend[{solid, dashed, dotdash}, {"Hubbard-Stratonovich", "Cornwall-Jackiw-Tomboulis", "Kohn-Sham (fixed density)"}, {0.36, 0.82}], common],
   Graphics[{Black, PointSize[0.022], Point[{sf["Delta_0 (HS, gap equation)"], 10^4 sf["ground state: V_HS(Delta_0) (condensation energy density)"]}]}]];
save["ms_superfluid_potentials", fig];

(* ---- 3. the kernel of the amplitude channel ---- *)
kern = table["reports/modes/kernel_rust.tsv"];                                    (* omega/(2 Delta_0), K11/K11(0), local approximation, mixing *)
mo = quantities["reports/modes/results_rust.tsv"];
zamp = mo["I. Z_amp = Sum W xi^2/(4 E^5): coefficient of the kinetic term of the amplitude"];
gap0 = mo["I. gap Delta_0 (benchmark), from the gap equation on the fine set of modes"];
halfV = mo["I. (1/2) V'' = Delta_0^2 Sum W/(2 E^3): curvature of the effective potential at the minimum"];
fig = Show[
   ListLinePlot[{kern[[All, {1, 2}]], Select[kern[[All, {1, 3}]], #[[2]] > -0.05 &]}, PlotStyle -> {solid, dashed}, PlotRange -> {{0, 1.85}, {-0.05, 1.08}},
    FrameLabel -> {lab[Row[{"frequency  ", Subscript["\[Omega]", "osc"], " / (2", Subscript["\[CapitalDelta]", "0"], ")"}]],
      lab[Row[{"kernel  ", Subscript[Style["K", FontFamily -> "Helvetica"], "11"], "(", Subscript["\[Omega]", "osc"], ") / ", Subscript[Style["K", FontFamily -> "Helvetica"], "11"], "(0)"}]]},
    PlotLegends -> legend[{solid, dashed}, {"exact", "local Lagrangian"}, {0.3, 0.25}], common],
   Plot[1 - zamp (2 gap0 x)^2/(2 halfV), {x, 0.97, 1.75}, PlotStyle -> dashed],
   Graphics[{Black, PointSize[0.022], Point[{1, 0}], GrayLevel[0.4], AbsoluteThickness[0.5], Line[{{0, 0}, {1.85, 0}}]}]];
save["ms_amplitude_kernel", fig];

(* ---- 4. the gap after a small change of the coupling ---- *)
qu = table["reports/modes/quench_rust.tsv"];                                      (* t, |Delta| *)
dInf = mo["II. large system: late-time mean of |Delta|, Delta_inf (100 <= t <= 800)"]; dFinal = mo["II. large system: gap for G_f = 12"];
late = Select[qu, #[[1]] >= 100 &];
aFit = Mean[Table[Abs[late[[i, 2]] - dInf] Sqrt[late[[i, 1]]], {i, Select[Range[2, Length[late] - 1], (late[[#, 2]] - late[[# - 1, 2]]) (late[[#, 2]] - late[[# + 1, 2]]) >= 0 &]}]];
fig = Show[
   ListLinePlot[Select[qu, #[[1]] <= 500 &], PlotStyle -> Directive[blue, AbsoluteThickness[0.8]], PlotRange -> {{0, 500}, {0.0885, 0.0955}},
    FrameLabel -> {lab[Row[{"time  ", it["t"], "  (units 1/", kmaxS, ")"}]], lab[Row[{"pair field  |", "\[CapitalDelta]", "(", it["t"], ")| / ", kmaxS}]]}, common,
    ImagePadding -> {{50, 12}, {34, 6}}],
   Plot[{dInf + aFit/Sqrt[t], dInf - aFit/Sqrt[t]}, {t, 8, 500}, PlotStyle -> dashed, PlotRange -> All],
   Graphics[{GrayLevel[0.3], AbsoluteThickness[0.9], AbsoluteDashing[{1.5, 2.5}], Line[{{0, dFinal}, {500, dFinal}}], Black,
     Text[small["gap of the new coupling"], {350, dFinal + 0.00045}],
     Text[small[Row[{"dashed: mean \[PlusMinus] const \[Times] ", Superscript[it["t"], "\[Minus]1/2"]}]], {330, 0.0897}]}]];
save["ms_gap_oscillation", fig];

(* ---- 5. the gap from the exchange of zeugons ---- *)
zt = table["reports/modes/zeugon_rust.tsv"];                                      (* g_I, alpha_Z, m_D, G_zeugon, gap, log10(gap) *)
fig = Show[
   ListLinePlot[{zt[[All, {1, 6}]], {{0, Log10[gap0]}, {8.5, Log10[gap0]}}}, PlotStyle -> {solid, dashed}, PlotMarkers -> {{"\[FilledCircle]", 6}, None},
    PlotRange -> {{0, 8.5}, {-75, 6}},
    FrameLabel -> {lab[Row[{"gauge coupling of dark isospin  ", Subscript[it["g"], "I"]}]], lab[Row[{Subscript["log", "10"], " (gap / ", kmaxS, ")"}]]},
    PlotLegends -> legend[{solid, dashed}, {"exchange of one zeugon", "benchmark gap"}, {0.63, 0.3}], common]];
save["ms_zeugon_pairing", fig];

(* ---- 6. the superfluid in the expanding universe ---- *)
fl = table["reports/gravity/flrw_superfluid_rust.tsv"];                           (* mu_N, a, t, Delta_0, rho, P, w, cs2, ... *)
gw = quantities["reports/gravity/results_wolfram.tsv"];
own = Table[{gw["FLRW: scale factor a at mu_N = " <> m], gw["FLRW: w_E at mu_N = " <> m]}, {m, {"0.9", "0.8", "0.7", "0.5", "0.45", "0.435"}}];
fig = Show[
   ListLogLinearPlot[{fl[[All, {2, 7}]], fl[[All, {2, 8}]]}, Joined -> True, PlotStyle -> {solid, dashed}, PlotRange -> {{0.55, 12}, {0, 0.38}},
    FrameLabel -> {lab[Row[{"scale factor  ", Subscript[it["a"], "FL"]}]], lab[Row[{Subscript[it["w"], "E"], "  and  ", Superscript[Subscript[it["c"], "s"], "2"]}]]},
    PlotLegends -> legend[{solid, dashed}, {Row[{"equation of state  ", Subscript[it["w"], "E"]}], Row[{"squared speed of sound  ", Superscript[Subscript[it["c"], "s"], "2"]}]}, {0.66, 0.82}], common],
   ListLogLinearPlot[own, PlotStyle -> Black, PlotMarkers -> {"\[FilledCircle]", 5}]];
save["ms_flrw_superfluid", fig];

(* ---- 7. mass and radius of the balls ---- *)
seq = table["reports/gravity/tov_sequence_rust.tsv"];                             (* mu_c, rho_c, R, M, 2M/R, exp(Phi_c), R unpaired, M unpaired, ... *)
gr = quantities["reports/gravity/results_rust.tsv"];
ring = {0.5, 0.5 (1.7/25)/0.74};      (* half-axes of a mark that is a circle on paper: plot range 25 by 1.7, aspect ratio 0.74 *)
ownBalls = Table[{gw["ball, mu_c = " <> m <> ": radius R"], gw["ball, mu_c = " <> m <> ": mass M"]}, {m, {"0.5", "0.6", "0.7"}}];
fig = Show[
   ListLinePlot[{seq[[All, {3, 4}]], seq[[All, {7, 8}]]}, PlotStyle -> {solid, dashed}, PlotRange -> {{5, 30}, {0, 1.7}},
    FrameLabel -> {lab[Row[{"radius  ", Subscript[it["R"], "ball"], "  (units ", Subscript[it["M"], "Pl"], "/", Superscript[kmaxS, "2"], ")"}]],
      lab[Row[{"mass  ", Subscript[it["M"], "ball"], "  (units ", Superscript[Subscript[it["M"], "Pl"], "3"], "/", Superscript[kmaxS, "2"], ")"}]]},
    PlotLegends -> legend[{solid, dashed}, {"superfluid of pairs", "unpaired gas"}, {0.62, 0.25}], common],
   ListPlot[ownBalls, PlotStyle -> Black, PlotMarkers -> {"\[FilledCircle]", 5}],
   Graphics[{Black, AbsoluteThickness[0.9], Circle[{gr["maximum mass, paired: radius"], gr["maximum mass, paired: M_max"]}, ring],
     Circle[{gr["maximum mass, unpaired: radius"], gr["maximum mass, unpaired: M_max"]}, ring]}]];
save["ms_mass_radius", fig];

(* ---- 8. the inside of a ball ---- *)
prof = table["reports/gravity/tov_profile_rust.tsv"];                             (* s, r, m, mu_N, Delta_0, P, rho *)
rB = prof[[-1, 2]]; mB = prof[[-1, 3]];
fig = ListLinePlot[{Transpose[{prof[[All, 2]]/rB, prof[[All, 5]]/prof[[1, 5]]}], Transpose[{prof[[All, 2]]/rB, prof[[All, 7]]/prof[[1, 7]]}], Transpose[{prof[[All, 2]]/rB, prof[[All, 3]]/mB}]},
   PlotStyle -> {solid, dashed, dotdash}, PlotRange -> {{0, 1}, {0, 1.05}},
   FrameLabel -> {lab[Row[{"radius  ", it["r"], " / ", Subscript[it["R"], "ball"]}]], lab["fraction of the central or total value"]},
   PlotLegends -> legend[{solid, dashed, dotdash}, {"gap", "energy density", "mass enclosed"}, {0.77, 0.5}], common];
save["ms_ball_profile", fig];

(* ---- 9. the equation of state of the axial mode ---- *)
wz = table["reports/darkenergy/wz_curves_rust.tsv"];                              (* F, z, w_de, theta *)
pts = (val /@ # &) /@ Select[Rest[Import["reports/darkenergy/wz_points_wolfram.tsv", "TSV"]], Length[#] == 3 &];
de = quantities["reports/darkenergy/results_rust.tsv"];
kmaxPerF = de["I.4 cutoff in Planck masses per unit of F: k_max/(F M_Pl) = 1/(sqrt(8 pi) f_A)"];
fvals = Union[wz[[All, 1]]];
fiveStyles = {solid, dashed, dotdash, dotted, thin};
fLabel[f_] := Row[{Subscript[it["F"], "A"], " = ", fnum[f], "  (", kmaxS, " = ", ToString[NumberForm[f kmaxPerF, {3, 2}]], " ", Subscript[it["M"], "Pl"], ")"}];
fig = Show[
   ListLinePlot[Table[SortBy[Select[wz, Abs[#[[1]] - ff] < 10^-9 &][[All, {2, 3}]], First], {ff, fvals}], PlotStyle -> fiveStyles, PlotRange -> {{0, 3}, {-1.01, -0.8}},
    FrameLabel -> {lab[Row[{"redshift  ", it["z"]}]], lab[Row[{"equation of state  ", Subscript[it["w"], "de"]}]]},
    PlotLegends -> legend[fiveStyles, fLabel /@ fvals, {0.62, 0.68}], common],
   ListPlot[pts[[All, {2, 3}]], PlotStyle -> Black, PlotMarkers -> {"\[FilledCircle]", 4.5}]];
save["ms_dark_energy_w", fig];

(* ---- 10. the plane of the two numbers of the surveys ---- *)
qt = Select[Rest[Import["reports/darkenergy/quintessence_rust.tsv", "TSV"]], Length[#] >= 9 &];   (* F, w0 target, delta, v0, w0, w0 fit, wa fit, theta, m_A/H0 *)
reg = Association[(#[[1]] -> val[#[[2]]]) & /@ Rest[Import["reports/manuscript/numbers_registry.tsv", "TSV"]]];
tracks = Table[SortBy[Select[qt, Abs[#[[1]] - ff] < 10^-9 &][[All, {6, 7}]], -First[#] &], {ff, fvals}];
cross[w0_, wa_, m0_, p0_, ma_, pa_, style_] := {style, Line[{{w0 - m0, wa}, {w0 + p0, wa}}], Line[{{w0, wa - ma}, {w0, wa + pa}}], PointSize[0.02], Point[{w0, wa}]};
fig = Show[
   ListLinePlot[tracks, PlotStyle -> fiveStyles, PlotMarkers -> {Automatic, 5}, PlotRange -> {{-1.02, -0.56}, {-0.95, 0.1}},
    FrameLabel -> {lab[Row[{"fitted  ", Subscript[it["w"], "0"]}]], lab[Row[{"fitted  ", Subscript[it["w"], it["a"]]}]]},
    PlotLegends -> legend[fiveStyles, (Row[{Subscript[it["F"], "A"], " = ", fnum[#]}] &) /@ fvals, {0.785, 0.77}], common],
   Graphics[{cross[reg["obsAwz"], reg["obsAwa"], reg["obsAwzdown"], reg["obsAwzup"], reg["obsAwadown"], reg["obsAwaup"], Directive[GrayLevel[0.45], AbsoluteThickness[1]]],
     cross[reg["obsBwz"], reg["obsBwa"], reg["obsBwzerr"], reg["obsBwzerr"], reg["obsBwadown"], reg["obsBwaup"], Directive[Black, AbsoluteThickness[1]]],
     Text[smallc["DES + DESI", GrayLevel[0.35]], {-0.955, -0.63}], Black, Text[small["DES + DESI + CMB"], {-0.762, -0.72}, {-1, 0}],
     PointSize[0.026], Point[{-1, 0}], Text[small["cosmological constant"], {-0.9, 0.05}]}]];
save["ms_w0_wa", fig];

(* ---- 11. how close to the top the angle must start ---- *)
targets = Union[qt[[All, 2]]];
startTracks = Table[SortBy[Map[{#[[1]] kmaxPerF, #[[3]]} &, Select[qt, Abs[#[[2]] - ww] < 10^-9 &]], First], {ww, Reverse[targets]}];
fourStyles = {solid, dashed, dotdash, thin};
fig = ListLogLogPlot[startTracks, Joined -> True, PlotStyle -> fourStyles, PlotMarkers -> {Automatic, 5}, PlotRange -> {{0.2, 8}, {10^-8, 5}},
   FrameLabel -> {lab[Row[{"cutoff  ", kmaxS, " / ", Subscript[it["M"], "Pl"]}]], lab[Row[{"starting displacement  ", Subscript["\[Delta]", "A"], "  (radian)"}]]},
   PlotLegends -> legend[fourStyles, (Row[{"present ", Subscript[it["w"], "de"], " = ", ToString[NumberForm[#, {3, 2}]]}] &) /@ Reverse[targets], {0.7, 0.3}],
   GridLines -> {{1.}, None}, GridLinesStyle -> Directive[GrayLevel[0.5], AbsoluteDashing[{3, 3}]], common];
save["ms_axial_start", fig];

(* ---- 12. the bound pairs of two slow dark spinors: spin zero and spin one ---- *)
cs = table["reports/pair/bound_core_scan_rust.tsv"];        (* g_I, radius of the hard core, E_b/E_Ry: spin zero, spin one central, spin one with the tensor force *)
pb = quantities["reports/pair/bound_rust.tsv"];
csOne = Select[cs, Abs[#[[1]] - 1] < 10^-9 &];
rcrit = pb["g_I = 1: spin one: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)"];
fig = Show[
   ListLinePlot[{csOne[[All, {2, 3}]], csOne[[All, {2, 4}]], csOne[[All, {2, 5}]]}, PlotStyle -> {solid, dashed, dotdash}, PlotRange -> {{0.8, 4.05}, {0.8, 1.7}},
    FrameLabel -> {lab[Row[{"radius of the hard core  (units 1/", kmaxS, ")"}]], lab[Row[{"binding energy  ", Subscript[it["E"], "b"], " / ", Subscript[it["E"], "Ry"]}]]},
    PlotLegends -> legend[{solid, dashed, dotdash}, {"spin zero", "spin one, central force only", "spin one, with the tensor force"}, {0.62, 0.74}], common],
   Graphics[{GrayLevel[0.3], AbsoluteThickness[0.9], AbsoluteDashing[{1.5, 2.5}], Line[{{rcrit, 0.8}, {rcrit, 1.7}}]}]];
save["ms_pair_spin", fig];

(* ---- 13. the nine kinds of state of a member (+) and a member (-) against the radius of the hard core ---- *)
(* names of the states: number 2 x spin + 1, letter of the orbital angular momentum (S, P, D, F, G for 0 to 4), total angular momentum *)
os = table["reports/pair/bound_orbital_scan_rust.tsv"];     (* g_I, radius of the hard core, E_b/E_Ry of 1S0, 3S1-3D1, 1P1, 3P0, 3P1, 3P2-3F2, 1D2, 3D2, 3D3-3G3 *)
osOne = Select[os, Abs[#[[1]] - 1] < 10^-9 &];
term[a_, b_, c_] := Row[{Superscript["", a], Subscript[b, c]}];
tenth = 0.1 pb["m_star"]/pb["Rydberg energy divided by g_I^4: m_star/(1024 pi^2)"];     (* a tenth of the mass, in Rydberg energies, for g_I = 1 *)
grayLine = Directive[GrayLevel[0.35], AbsoluteThickness[0.9]]; grayDots = Directive[GrayLevel[0.35], AbsoluteThickness[0.9], AbsoluteDashing[{1, 2}]];
fig = Show[
   ListLogPlot[{osOne[[All, {2, 3}]], osOne[[All, {2, 4}]], osOne[[All, {2, 6}]], osOne[[All, {2, 8}]], osOne[[All, {2, 5}]], osOne[[All, {2, 9}]]},
    Joined -> True, PlotStyle -> {solid, dashed, dotdash, dotted, grayLine, grayDots}, PlotRange -> {{0.5, 4.05}, {0.02, 2. 10^6}},
    FrameLabel -> {lab[Row[{"radius of the hard core  (units 1/", kmaxS, ")"}]], lab[Row[{"binding energy  ", Subscript[it["E"], "b"], " / ", Subscript[it["E"], "Ry"]}]]},
    PlotLegends -> legend[{solid, dashed, dotdash, dotted}, {term[1, "S", 0], Row[{term[3, "S", 1], "\[Dash]", term[3, "D", 1]}], term[3, "P", 0],
       Row[{term[3, "P", 2], "\[Dash]", term[3, "F", 2]}]}, {0.76, 0.8}], common],
   Graphics[{GrayLevel[0.3], AbsoluteThickness[0.7], AbsoluteDashing[{3, 2}], Line[{{0.5, Log[tenth]}, {4.05, Log[tenth]}}],
     Text[small[Row[{Subscript[it["E"], "b"], " = ", Subscript[it["m"], "\[FivePointedStar]"], " / 10"}]], {3.95, Log[tenth]}, {1, 1.5}],
     Text[small[Row[{term[1, "P", 1], ", ", term[3, "P", 1]}]], {3.95, Log[0.48]}, {1, 0}],
     Text[small[Row[{term[1, "D", 2], ", ", term[3, "D", 2], ", ", term[3, "D", 3], "\[Dash]", term[3, "G", 3]}]], {3.95, Log[0.048]}, {1, 0}]}]];
save["ms_pair_orbital", fig];
Print["ALL THIRTEEN FIGURES WRITTEN"];
