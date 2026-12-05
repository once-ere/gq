(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   darkenergy.wls -- PROJECT gq, items [3] and [6]: third, independent computation
   of the axial mode of the second potential of the dark spinor and of its
   evolution as dark energy, and the three figures of this part of the project.

   PART I (units kmax = 1).  Parallel order parameters of length u at the angle al; mass parameter m:
     V(u, al) = u^2/(2 gP) - (1/(4 Pi^2)) Sum_{+-} Int_0^1 k^3 Log[(k^2 + Mpm^2)/(k^2 + m^2)] dk,
     Mpm^2 = m^2 + u^2 +- 2 m u |Cos[al]|.
   Computed here with NIntegrate and FindMinimum: the minimum ustar for m = 0, the barrier
   V(al = 0) - V(al = Pi/2) for m = 0.005, the decay constant fA = ustar Sqrt[I2] of the angle th = 2 al
   (the kinetic term of the mode is (fA^2/2)(d th)^2; then the potential is (V0/2)(1 + Cos[th]) with
   V0 = 8 fA^2 m^2 and the mass of the mode is 2 m: exact algebra in check_axial.wls, checks A6 to A8).
   (CORRECTION, 5 December 2026: the first version of this program used fA = 2 ustar Sqrt[I2], twice the
   true value, and so its figures showed half the true cutoff.)
   PART II.  The axial mode in the expanding universe; l = Log[a]; th the angle from the top of its potential;
   F = fA/(reduced Planck mass); y = F th'; h = H/H0; v = (v0/2)(1 + Cos[th]); Omat the present matter fraction:
     h^2 = (Omat Exp[-3 l] + v)/(1 - y^2/6),   th' = y/F,
     y' = -(3 + dlnh) y + (3 v0/(2 F)) Sin[th]/h^2,   dlnh = -(1/2)(3 Omat Exp[-3 l]/h^2 + y^2).
   METHOD: NDSolve with Method -> "IDA" (the backward differentiation solver of the SUNDIALS library), from
   redshift 99 to today, for the displacement and the height that the Rust program found for a present equation
   of state -0.82; the present equation of state and the present Hubble rate are compared with the Rust program.
   OUTPUT: reports/darkenergy/results_wolfram.tsv; reports/darkenergy/wz_points_wolfram.tsv (the points of the
           curves of the equation of state: F, z, w_de); figures/fig_axial_potential, fig_dark_energy_w,
           fig_w0_wa, fig_axial_start (each .pdf and .png)
   RUN (after the Rust program, whose tables it reads):
        code/scripts/wolfram_run.sh code/wolfram/darkenergy.wls   (from the top folder of the repository)
   =========================================================================== *)
gP = 30.; omat = 0.315; zStart = 99.;
rows = {}; worst = 0.;
compare[name_, value_, reference_, tol_] := Module[{rel = Abs[value/reference - 1]},
   worst = Max[worst, rel/tol]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": relative difference from the Rust program", rel}];
   Print[StringPadRight[name, 62], StringPadRight[ToString[value, InputForm], 24], " relative difference from the Rust program: ", ToString[rel, InputForm]]];
rust = Association[Rule @@@ Select[Rest[Import["reports/darkenergy/results_rust.tsv", "TSV"]], Length[#] == 2 &]];

(* ---- Part I ---- *)
int4[f_] := NIntegrate[k^3 f[k], {k, 0, 1}, PrecisionGoal -> 12, AccuracyGoal -> Infinity, Method -> {"GlobalAdaptive", "SymbolicProcessing" -> 0}]/(8 Pi^2);
veff[u_?NumericQ, al_?NumericQ, m_] := Module[{b = 2 m u Abs[Cos[al]], mp, mm},
   mp = m^2 + u^2 + b; mm = Max[m^2 + u^2 - b, 0.];
   u^2/(2 gP) - 2 int4[Function[k, Log[(k^2 + mp)/(k^2 + m^2)] + Log[(k^2 + mm)/(k^2 + m^2)]]]];
valpha[al_, m_] := Module[{uu, r}, r = FindMinimum[veff[uu, al, m], {uu, 0.4, 0.3, 0.6}, AccuracyGoal -> 7, PrecisionGoal -> 7]; {r[[1]], uu /. r[[2]]}];
i2[m_] := (Log[1 + 1/m^2] - 1/(1 + m^2))/(16 Pi^2);
{vmin0, ustar} = valpha[Pi/2., 0.];
compare["I. m_ds = 0: upsilon_star", ustar, rust["I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)"], 10.^-6];
fA = ustar Sqrt[i2[ustar]];
compare["I. decay constant f_A", fA, rust["I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha"], 10.^-6];
kmaxPerF = 1/(Sqrt[8 Pi] fA);        (* the cutoff in Planck masses for F = 1: kmax = F Mbar/(fA/kmax), M_Pl = Sqrt[8 Pi] Mbar *)
compare["I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)", valpha[0., 0.005][[1]] - valpha[Pi/2., 0.005][[1]], rust["I.3 m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2), exact"], 10.^-5];

(* ---- Part II: the IDA solver ---- *)
table = Select[Rest[Import["reports/darkenergy/quintessence_rust.tsv", "TSV"]], Length[#] >= 9 &];     (* F, w0 target, delta, v0, w0, w0fit, wafit, theta, mA/H0 *)
h2of[ff_, v0_, l_, th_, y_] := (omat Exp[-3 l] + (v0/2) (1 + Cos[th]))/(1 - y^2/6);
wOf[ff_, v0_, l_, th_, y_] := With[{kin = h2of[ff, v0, l, th, y] y^2/6, pot = (v0/2) (1 + Cos[th])}, (kin - pot)/(kin + pot)];
solve[ff_, v0_, delta_] := Module[{l0 = -Log[1 + zStart], th, y, l, sol},
   sol = NDSolve[{th'[l] == y[l]/ff,
      y'[l] == -(3 - (1/2) (3 omat Exp[-3 l]/h2of[ff, v0, l, th[l], y[l]] + y[l]^2)) y[l] + (3 v0/(2 ff)) Sin[th[l]]/h2of[ff, v0, l, th[l], y[l]],
      th[l0] == delta, y[l0] == v0/(3 ff) Sin[delta]/(omat Exp[-3 l0])}, {th, y}, {l, l0, 0},
     Method -> "IDA", AccuracyGoal -> 22, PrecisionGoal -> 11, MaxSteps -> 10^6];
   (* AccuracyGoal 22: the error test must be a RELATIVE one, because for a small F the angle starts at 1e-7
      and grows by a factor of several millions; with an absolute tolerance of 1e-13 the first part of the
      path would be computed to six digits only *)
   {th /. First[sol], y /. First[sol]}];
fs = Union[table[[All, 1]]];        (* the values of F of the Rust table *)
fsLabel = Map[If[# == Round[#], ToString[Round[#]] <> ".0", ToString[#]] &, fs];
curvesOwn = {};
Do[Module[{c = SelectFirst[table, Abs[#[[1]] - ff] < 10^-9 && Abs[#[[2]] + 0.82] < 10^-9 &], th, y},
   {th, y} = solve[ff, c[[4]], c[[3]]];
   compare["II. F = " <> ToString[ff] <> ": w_0", wOf[ff, c[[4]], 0., th[0.], y[0.]], c[[5]], 2.*10^-6];
   compare["II. F = " <> ToString[ff] <> ": h^2 today", h2of[ff, c[[4]], 0., th[0.], y[0.]], 1., 2.*10^-6];
   AppendTo[curvesOwn, Table[{zz, wOf[ff, c[[4]], -Log[1 + zz], th[-Log[1 + zz]], y[-Log[1 + zz]]]}, {zz, {0., 0.5, 1., 2.}}]]], {ff, fs}];
(* the points of the curves, for the figures (also read by the figure program of the manuscript) *)
Export["reports/darkenergy/wz_points_wolfram.tsv", Join[{{"F", "z", "w_de"}},
   Flatten[Table[{fs[[ii]], pt[[1]], ToString[pt[[2]], InputForm]}, {ii, Length[fs]}, {pt, curvesOwn[[ii]]}], 1]], "TSV"];
ok = worst <= 1.;
Print["AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/darkenergy/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"agrees with the Rust values within the stated tolerances (1 = yes)", If[ok, 1, 0]}}], "TSV"];

(* ---- the figures ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451]; purple = RGBColor[0.8, 0.475, 0.655]; sky = RGBColor[0.337, 0.706, 0.914];
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
(* figure 1: the potential of the axial angle *)
ac = numeric[Import["reports/darkenergy/alpha_curve_rust.tsv", "TSV"]];               (* alpha, exact(0.05), formula(0.05), exact(0.005), formula(0.005) *)
top = ac[[1, 3]];
fig1 = Show[
   Plot[Cos[x]^2, {x, 0, Pi}, PlotStyle -> Directive[blue, AbsoluteThickness[2]], Frame -> True, PlotRange -> {{0, Pi}, {-0.05, 1.08}},
    FrameTicks -> {{Automatic, None}, {{{0, "0"}, {Pi/4, "\[Pi]/4"}, {Pi/2, "\[Pi]/2"}, {3 Pi/4, "3\[Pi]/4"}, {Pi, "\[Pi]"}}, None}},
    FrameLabel -> {lab[Row[{"angle ", Subscript["\[Alpha]", "A"], " between the scalar and the pseudoscalar order parameter"}]],
      lab[Row[{"potential of the angle / (8 ", Subscript[it["f"], "A"]^2, " ", Subscript[it["m"], "ds"]^2, ")"}]]},
    PlotLegends -> Placed[LineLegend[{lab[Row[{"leading formula  ", Superscript["cos", "2"], Subscript["\[Alpha]", "A"]}]]}], {0.5, 0.88}], LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}],
   ListPlot[Transpose[{ac[[All, 1]], ac[[All, 2]]/top}], PlotStyle -> Directive[Black, PointSize[0.014]]],
   Graphics[{Black, Text[lab[Row[{"dots: exact one-loop potential, ", Subscript[it["m"], "ds"], " = 0.05 ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"]}]], {Pi/2, 0.76}]}]];
Export["figures/fig_axial_potential.pdf", fig1]; Export["figures/fig_axial_potential.png", fig1, ImageResolution -> 200];
(* figure 2: the equation of state of the axial mode against redshift *)
wz = numeric[Import["reports/darkenergy/wz_curves_rust.tsv", "TSV"]];                 (* F, z, w, theta *)
styles = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed],
   Directive[purple, AbsoluteThickness[2], Dotted], Directive[Black, AbsoluteThickness[1.3]]};
fig2 = Show[
   ListLinePlot[Table[SortBy[Select[wz, Abs[#[[1]] - ff] < 10^-9 &][[All, {2, 3}]], First], {ff, fs}], PlotStyle -> styles, Frame -> True,
    PlotRange -> {{0, 3}, {-1.01, -0.8}},
    FrameLabel -> {lab[Row[{"redshift ", it["z"]}]], lab[Row[{"equation of state of the axial mode  ", Subscript[it["w"], "de"]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{Subscript[it["f"], "A"], " = ", fsLabel[[ii]], " ", Subscript[OverBar[it["M"]], "Pl"], "  (", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], " = ", ToString[NumberForm[fs[[ii]] kmaxPerF, {3, 2}]], " ", Subscript[it["M"], "Pl"], ")"}]], {ii, Length[fs]}]], {0.68, 0.7}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}],
   ListPlot[Flatten[curvesOwn, 1], PlotStyle -> Directive[Black, PointSize[0.014]]]];
Export["figures/fig_dark_energy_w.pdf", fig2]; Export["figures/fig_dark_energy_w.png", fig2, ImageResolution -> 200];
(* figure 3: the plane of the two fitted parameters; observational values from the abstract of DES Collaboration, arXiv:2605.27221 (2026) *)
tracks = Table[SortBy[Select[table, Abs[#[[1]] - ff] < 10^-9 &][[All, {6, 7}]], First], {ff, fs}];
obs = {{-0.84, -0.53, 0.07, 0.06, 0.28, 0.33}, {-0.82, -0.63, 0.05, 0.05, 0.18, 0.21}};   (* w0, wa, minus and plus errors of w0, minus and plus errors of wa *)
cross[{w0_, wa_, m0_, p0_, ma_, pa_}, style_] := {style, Line[{{w0 - m0, wa}, {w0 + p0, wa}}], Line[{{w0, wa - ma}, {w0, wa + pa}}], PointSize[0.016], Point[{w0, wa}]};
fig3 = Show[
   ListLinePlot[tracks, PlotStyle -> styles, PlotMarkers -> {Automatic, 7}, Frame -> True, PlotRange -> {{-1.02, -0.56}, {-0.95, 0.08}},
    FrameLabel -> {lab[Row[{"fitted  ", Subscript[it["w"], "0"]}]], lab[Row[{"fitted  ", Subscript[it["w"], it["a"]]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{Subscript[it["f"], "A"], " = ", fsLabel[[ii]], " ", Subscript[OverBar[it["M"]], "Pl"]}]], {ii, Length[fs]}]], {0.825, 0.77}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}],
   Graphics[{cross[obs[[1]], Directive[GrayLevel[0.45], AbsoluteThickness[1.5]]], cross[obs[[2]], Directive[Black, AbsoluteThickness[1.5]]],
     Black, Text[lab["DES + DESI"], {-0.925, -0.50}], Text[lab["DES + DESI + CMB"], {-0.742, -0.69}],
     PointSize[0.02], Point[{-1, 0}], Text[lab["cosmological constant"], {-0.925, 0.035}]}]];
Export["figures/fig_w0_wa.pdf", fig3]; Export["figures/fig_w0_wa.png", fig3, ImageResolution -> 200];
(* figure 4: how close to the top of its potential the angle must start, against the cutoff *)
targets = {-0.95, -0.9, -0.82, -0.7};
startTracks = Table[SortBy[Map[{#[[1]] kmaxPerF, #[[3]]} &, Select[table, Abs[#[[2]] - ww] < 10^-9 &]], First], {ww, targets}];
styles4 = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed],
   Directive[Black, AbsoluteThickness[1.3]]};
fig4 = ListLogLogPlot[startTracks, Joined -> True, PlotStyle -> styles4, PlotMarkers -> {Automatic, 7}, Frame -> True,
   PlotRange -> {{0.2, 8}, {10^-8, 5}},
   FrameLabel -> {lab[Row[{"cutoff  ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], " / ", Subscript[it["M"], "Pl"]}]],
     lab[Row[{"starting displacement  ", Subscript["\[Delta]", "A"], "  from the top (radian)"}]]},
   PlotLegends -> Placed[LineLegend[Table[lab[Row[{"present ", Subscript[it["w"], "de"], " = ", ToString[NumberForm[targets[[ii]], {3, 2}]]}]], {ii, 4}]], {0.72, 0.3}],
   GridLines -> {{1.}, None}, GridLinesStyle -> Directive[GrayLevel[0.6], Dashed],
   LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}];
Export["figures/fig_axial_start.pdf", fig4]; Export["figures/fig_axial_start.png", fig4, ImageResolution -> 200];
Print["written figures/fig_axial_potential, fig_dark_energy_w, fig_w0_wa, fig_axial_start (.pdf and .png)"];
