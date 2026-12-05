(* ::Package:: *)
(* Hard rule A4 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by
   the wolframscript of /Applications/WolframScript.app.  Start it ONLY with:
       code/scripts/wolfram_run.sh code/wolfram/model2_dark_figures.wls
   Never start it with the bare command "wolframscript".  (No "#!" first line, so that it cannot be started as a
   command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   model2_dark_figures.wls  --  PROJECT gq, second model, version 2 of the potential: a third computation of the
   light axial mode as dark energy (Wolfram, solver IDA), and the six figures of the dark-matter and dark-energy
   analysis.

   THE MODEL.  The dark spinor has two members (+) and (-), each a four-component Dirac field; gauge group
   U(1)_V x U(1)_A; potential V2 = -G_1 [S+^2 + P+^2 + S-^2 + P-^2] - 2 G_x [S+ S- - P+ P-] (S, P the scalar and
   pseudoscalar bilinears of one member).  Units of the momentum cutoff kmax = 1.  The vacuum gives both members the
   mass mstar, 1 = 4 G_1 I(mstar), I(m) = (Sqrt[1+m^2] - m^2 ArcSinh[1/m])/(4 Pi^2); J(m) = (ArcSinh[1/m] -
   1/Sqrt[1+m^2])/(2 Pi^2); f = mstar Sqrt[J(mstar)].  The axial mode Phi has the decay constant f/2 and the
   potential V_0 (1 - Cos[Phi]), V_0 = G_x mstar^2/(2 G_1^2); to second order in eps = G_x/G_1,
   V/V_0 = 1 - Cos[Phi] + eps (I/f^2) Sin[Phi]^2.
   THE EXPANDING UNIVERSE (l = Log[a], th = Phi - Pi the angle from the top, F = (f/2)/Mbar, y = F th', h = H/H0,
   v = (v0/2)(1 + Cos[th]), Omat = 0.315):
       h^2 = (Omat Exp[-3 l] + v)/(1 - y^2/6),  th' = y/F,  y' = -(3 + dlnh) y + (3 v0/(2 F)) Sin[th]/h^2,
       dlnh = -(1/2)(3 Omat Exp[-3 l]/h^2 + y^2),  w = (h^2 y^2/6 - v)/(h^2 y^2/6 + v);
   start at redshift 99 with th = delta, y = (v0/(3F)) Sin[delta]/h^2.
   THIRD COMPUTATION (check MF1): NDSolve with Method -> "IDA" (the backward-differentiation solver of the SUNDIALS
   library; no Runge-Kutta method), for the five values of F with the delta and v0 that the Rust program found for
   a present w of -0.82 (read from reports/model2v2/dark_rust.tsv with twelve digits; the F of the Planck cutoff,
   (f/2) Sqrt[8 Pi], computed here from the closed forms): w today = -0.82 and h^2 today = 1 within 2e-6.
   (AccuracyGoal 22 makes the error test relative: for the smallest F the angle starts near 1e-7.)
   CHECK MF2: f from the closed form here equals the value of the Rust program (reports/model2v2/dark_mstar_rust.tsv,
   printed with ten decimals of the mantissa) within 1e-10.  (The first run asked 1e-12, finer than the printed
   precision, and found 5.4e-12.)
   FIGURES (figures/, each .pdf and .png):
     m2_axial_potential   V(Phi)/V_0: computed points of the Rust program (mstar = 0.3, eps = 1e-2), the curve
                          1 - Cos[Phi], and the curve with the second-order term
     m2_dark_energy_w     w(z) of the axial mode for five F (lines: Rust; dots: the IDA solution of this program)
     m2_w0_wa             the fitted (w0, wa) of the axial mode for five F and four present w, with the
                          observations of DES Collaboration, arXiv:2605.27221 (2026), abstract: w0 = -0.84
                          (+0.06/-0.07), wa = -0.53 (+0.33/-0.28) (DES with DESI DR2 BAO) and w0 = -0.82 +- 0.05,
                          wa = -0.63 (+0.21/-0.18) (with the primary CMB)
     m2_axial_start       the starting displacement delta from the top against the cutoff kmax/M_Pl
     m2_dark_ball         the mass-radius curve of the dark balls (degenerate dark spinors, four modes, free gas),
                          units M_Pl^3/m^2 and M_Pl/m^2 (Python program)
     m2_dark_map          the ranges of the cutoff in which each identification is possible (numbers from the
                          Rust and Python programs)
   PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence model) for Patrick Lee Nash, Ph.D.,
   5 December 2026.  RUN (after the Rust and Python programs, whose tables it reads):
       code/scripts/wolfram_run.sh code/wolfram/model2_dark_figures.wls   (from the folder of the repository)
   =========================================================================== *)
omat = 0.315; zStart = 99.;
(* The tables of the Rust and Python programs write numbers as 7.07e-1 or 1.2e+19; the TSV import of the Wolfram
   Language keeps such fields as strings.  importNum converts every field that is a number in this notation.  (The
   first run of this program, not committed, used the strings; NDSolve refused them and the checks MF1 and MF2
   reported failure.) *)
toNum[x_String] := If[StringMatchQ[x, NumberString ~~ ("e" | "E") ~~ ("+" | "-" | "") ~~ DigitCharacter ..] || StringMatchQ[x, NumberString],
    ToExpression[StringReplace[x, {"e+" -> "*^", "E+" -> "*^", "e" -> "*^", "E" -> "*^"}]], x];
toNum[x_] := x;
importNum[file_] := Map[toNum, Import[file, "TSV"], {2}];
rows = {}; worst = 0.;
compare[name_, value_, reference_, tol_] := Module[{rel = Abs[value/reference - 1]},
   worst = Max[worst, rel/tol]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": relative difference from the Rust program", rel}];
   Print[StringPadRight[name, 70], StringPadRight[ToString[value, InputForm], 26], " relative difference: ", ToString[rel, InputForm]]];
iI[m_] := (Sqrt[1 + m^2] - m^2 ArcSinh[1/m])/(4 Pi^2);
jJ[m_] := (ArcSinh[1/m] - 1/Sqrt[1 + m^2])/(2 Pi^2);
mstar = 3/10;
fW = N[mstar Sqrt[jJ[mstar]], 30];
fPl = N[(fW/2) Sqrt[8 Pi], 30];
g1 = N[1/(4 iI[mstar]), 30];

(* MF2 *)
mtab = Select[Rest[importNum["reports/model2v2/dark_mstar_rust.tsv"]], Length[#] >= 10 &];
fRust = SelectFirst[mtab, Abs[#[[1]] - 0.3] < 10^-12 &][[3]];
dev2 = Abs[fW/fRust - 1];
Print["MF2 f = ", N[fW, 15], " (Rust ", fRust, "), F of the Planck cutoff = ", N[fPl, 15], ", relative difference of f ", dev2];
AppendTo[rows, {"f = mstar Sqrt[J(mstar)], mstar = 0.3", N[fW, 15]}]; AppendTo[rows, {"F of the Planck cutoff (f/2) Sqrt[8 Pi]", N[fPl, 15]}];
ok2 = dev2 < 10^-10;

(* MF1: the IDA solver *)
rustRows = Select[importNum["reports/model2v2/dark_rust.tsv"], Length[#] == 2 && StringQ[#[[1]]] && StringStartsQ[#[[1]], "B F = "] && StringContainsQ[#[[1]], ", w today -0.82: "] &];
valueOf[fs_, what_] := Module[{r = SelectFirst[rustRows, StringStartsQ[#[[1]], "B F = " <> fs <> ", w today -0.82: " <> what] &]}, r[[2]]];
fStrings = {"0.050000", "0.100000", "0.165930", "0.340000", "1.000000"};
fValues = {0.05, 0.1, fPl, 0.34, 1.0};
h2of[ff_, v0_, l_, th_, y_] := (omat Exp[-3 l] + (v0/2) (1 + Cos[th]))/(1 - y^2/6);
wOf[ff_, v0_, l_, th_, y_] := With[{kin = h2of[ff, v0, l, th, y] y^2/6, pot = (v0/2) (1 + Cos[th])}, (kin - pot)/(kin + pot)];
solve[ff_, v0_, delta_] := Module[{l0 = -Log[1 + zStart], th, y, l, sol},
   sol = NDSolve[{th'[l] == y[l]/ff,
      y'[l] == -(3 - (1/2) (3 omat Exp[-3 l]/h2of[ff, v0, l, th[l], y[l]] + y[l]^2)) y[l] + (3 v0/(2 ff)) Sin[th[l]]/h2of[ff, v0, l, th[l], y[l]],
      th[l0] == delta, y[l0] == v0/(3 ff) Sin[delta]/(omat Exp[-3 l0])}, {th, y}, {l, l0, 0},
     Method -> "IDA", AccuracyGoal -> 22, PrecisionGoal -> 11, MaxSteps -> 10^6];
   {th /. First[sol], y /. First[sol]}];
curvesOwn = {};
Do[Module[{ff = fValues[[ii]], dl = valueOf[fStrings[[ii]], "delta"], v0 = valueOf[fStrings[[ii]], "v0"], th, y},
   {th, y} = solve[ff, v0, dl];
   compare["MF1 F = " <> fStrings[[ii]] <> ": w today", wOf[ff, v0, 0., th[0.], y[0.]], -0.82, 2.*10^-6];
   compare["MF1 F = " <> fStrings[[ii]] <> ": h^2 today", h2of[ff, v0, 0., th[0.], y[0.]], 1., 2.*10^-6];
   AppendTo[curvesOwn, Table[{zz, wOf[ff, v0, -Log[1 + zz], th[-Log[1 + zz]], y[-Log[1 + zz]]]}, {zz, {0., 0.5, 1., 1.5, 2., 2.5}}]]], {ii, 5}];
ok1 = worst <= 1.;
Print["MF1 ", If[ok1, "verified", "FAILS"], " -- the IDA solution agrees with the Rust program (w today, h^2 today) within 2e-6"];
Print["MF2 ", If[ok2, "verified", "FAILS"], " -- f from the closed form equals the Rust value within 1e-10 (the printed precision)"];

(* ---- the figures ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451]; purple = RGBColor[0.8, 0.475, 0.655];
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
kmaxS = Subscript[Style["k", FontFamily -> "Helvetica"], "max"];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
styles = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed],
   Directive[purple, AbsoluteThickness[2], Dotted], Directive[Black, AbsoluteThickness[1.3]]};
fLabels = {"0.05", "0.10", "0.1659", "0.34", "1.0"};

(* figure 1: the potential of the axial mode *)
vc = numeric[importNum["reports/model2v2/dark_vphi_rust.tsv"]];       (* mstar, eps, Phi, V, V0 (1 - Cos Phi) *)
pts = Select[vc, Abs[#[[1]] - 0.3] < 10^-9 && Abs[#[[2]] - 0.01] < 10^-12 &];
v0pt = 0.01 g1 mstar^2/(2 g1^2);
coef = N[iI[mstar]/fW^2];
fig1 = Show[
   Plot[{1 - Cos[x], 1 - Cos[x] + 0.01 coef Sin[x]^2}, {x, 0, Pi}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[1.6], Dashed]},
    Frame -> True, PlotRange -> {{0, Pi}, {-0.05, 2.1}},
    FrameTicks -> {{Automatic, None}, {{{0, "0"}, {Pi/4, "\[Pi]/4"}, {Pi/2, "\[Pi]/2"}, {3 Pi/4, "3\[Pi]/4"}, {Pi, "\[Pi]"}}, None}},
    FrameLabel -> {lab[Row[{"axial angle  ", "\[CapitalPhi]", " = ", Subscript["\[CurlyPhi]", "+"], " + ", Subscript["\[CurlyPhi]", "-"]}]],
      lab[Row[{"potential  ", it["V"], "(\[CapitalPhi]) / ", Subscript[it["V"], "0"]}]]},
    PlotLegends -> Placed[LineLegend[{lab["1 - cos \[CapitalPhi]  (first order)"], lab["with the second-order term, \[Epsilon] = 0.01"]}], {0.32, 0.85}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{70, 14}, {58, 10}}],
   ListPlot[Transpose[{pts[[All, 3]], pts[[All, 4]]/v0pt}], PlotStyle -> Directive[Black, PointSize[0.014]]],
   Graphics[{Black, Text[lab[Row[{"dots: minimum over the mass, ", Subscript[it["m"], "\[Star]"], " = 0.3, ", Subscript[it["G"], "x"], " = 0.01 ", Subscript[it["G"], "1"]}]], {2.15, 0.33}]}]];
Export["figures/m2_axial_potential.pdf", fig1]; Export["figures/m2_axial_potential.png", fig1, ImageResolution -> 200];

(* figure 2: w(z) *)
wz = numeric[importNum["reports/model2v2/dark_wz_rust.tsv"]];        (* F, z, w, theta *)
fsRust = Union[Round[wz[[All, 1]], 10^-6]];
fig2 = Show[
   ListLinePlot[Table[SortBy[Select[wz, Abs[#[[1]] - ff] < 10^-5 &][[All, {2, 3}]], First], {ff, fsRust}], PlotStyle -> styles, Frame -> True,
    PlotRange -> {{0, 3}, {-1.01, -0.8}},
    FrameLabel -> {lab[Row[{"redshift ", it["z"]}]], lab[Row[{"equation of state of the axial mode  ", it["w"]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{it["F"], " = ", fLabels[[ii]], "   (", kmaxS, " = ", ToString[NumberForm[fValues[[ii]]/fPl, {3, 2}]], " ", Subscript[it["M"], "Pl"], ")"}]], {ii, 5}]], {0.7, 0.68}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{70, 14}, {58, 10}}],
   ListPlot[Flatten[curvesOwn, 1], PlotStyle -> Directive[Black, PointSize[0.014]]]];
Export["figures/m2_dark_energy_w.pdf", fig2]; Export["figures/m2_dark_energy_w.png", fig2, ImageResolution -> 200];

(* figure 3: (w0, wa) *)
qt = Select[Rest[importNum["reports/model2v2/dark_quintessence_rust.tsv"]], Length[#] >= 10 && NumericQ[#[[4]]] &];   (* F, kmax/MPl, target, delta, v0, w, w0fit, wafit, theta, m5/H0, Gx *)
tracks = Table[SortBy[Select[qt, Abs[#[[1]] - ff] < 10^-5 &][[All, {7, 8}]], First], {ff, fsRust}];
obs = {{-0.84, -0.53, 0.07, 0.06, 0.28, 0.33}, {-0.82, -0.63, 0.05, 0.05, 0.18, 0.21}};
cross[{w0_, wa_, m0_, p0_, ma_, pa_}, style_] := {style, Line[{{w0 - m0, wa}, {w0 + p0, wa}}], Line[{{w0, wa - ma}, {w0, wa + pa}}], PointSize[0.016], Point[{w0, wa}]};
fig3 = Show[
   ListLinePlot[tracks, PlotStyle -> styles, PlotMarkers -> {Automatic, 7}, Frame -> True, PlotRange -> {{-1.02, -0.56}, {-0.95, 0.08}},
    FrameLabel -> {lab[Row[{"fitted  ", Subscript[it["w"], "0"]}]], lab[Row[{"fitted  ", Subscript[it["w"], it["a"]]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{it["F"], " = ", fLabels[[ii]]}]], {ii, 5}]], {0.86, 0.77}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{70, 14}, {58, 10}}],
   Graphics[{cross[obs[[1]], Directive[GrayLevel[0.45], AbsoluteThickness[1.5]]], cross[obs[[2]], Directive[Black, AbsoluteThickness[1.5]]],
     Black, Text[lab["DES + DESI"], {-0.925, -0.50}], Text[lab["DES + DESI + CMB"], {-0.742, -0.69}],
     PointSize[0.02], Point[{-1, 0}], Text[lab["cosmological constant"], {-0.925, 0.035}]}]];
Export["figures/m2_w0_wa.pdf", fig3]; Export["figures/m2_w0_wa.png", fig3, ImageResolution -> 200];

(* figure 4: the starting displacement against the cutoff *)
targets = {-0.95, -0.9, -0.82, -0.7};
startTracks = Table[SortBy[Map[{#[[2]], #[[4]]} &, Select[qt, Abs[#[[3]] - ww] < 10^-9 &]], First], {ww, targets}];
fig4 = ListLogLogPlot[startTracks, Joined -> True, PlotStyle -> Take[styles, 4], PlotMarkers -> {Automatic, 7}, Frame -> True,
   PlotRange -> {{0.2, 8}, {10^-8, 5}},
   FrameLabel -> {lab[Row[{"cutoff  ", kmaxS, " / ", Subscript[it["M"], "Pl"], "   (", Subscript[it["m"], "\[Star]"], " = 0.3 ", kmaxS, ")"}]],
     lab[Row[{"starting displacement  \[Delta]  from the top (radian)"}]]},
   PlotLegends -> Placed[LineLegend[Table[lab[Row[{"present ", it["w"], " = ", ToString[NumberForm[targets[[ii]], {3, 2}]]}]], {ii, 4}]], {0.74, 0.3}],
   GridLines -> {{1.}, None}, GridLinesStyle -> Directive[GrayLevel[0.6], Dashed],
   LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}];
Export["figures/m2_axial_start.pdf", fig4]; Export["figures/m2_axial_start.png", fig4, ImageResolution -> 200];

(* figure 5: the mass-radius curve of the dark balls *)
bc = numeric[importNum["reports/model2v2/dark_ball_curve_python.tsv"]];   (* h_c, x_c, M, R *)
imax = Ordering[bc[[All, 3]], -1][[1]];
fig5 = Show[
   ListLinePlot[bc[[All, {4, 3}]], PlotStyle -> Directive[blue, AbsoluteThickness[2]], Frame -> True, PlotRange -> {{0, 8}, {0, 0.3}},
    FrameLabel -> {lab[Row[{"radius  ", it["R"], "  (units ", Subscript[it["M"], "Pl"], "/", Superscript[it["m"], "2"], ")"}]],
      lab[Row[{"mass  ", it["M"], "  (units ", Superscript[Subscript[it["M"], "Pl"], "3"], "/", Superscript[it["m"], "2"], ")"}]]},
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{70, 14}, {58, 10}}],
   Graphics[{Black, PointSize[0.018], Point[bc[[imax, {4, 3}]]],
     Text[lab[Row[{"largest mass ", ToString[NumberForm[bc[[imax, 3]], {4, 3}]], " (scan)"}]], bc[[imax, {4, 3}]] + {1.6, 0.012}],
     Text[lab["dilute balls (low central density)"], {6.2, 0.165}], Text[lab["unstable branch"], {0.75, 0.2}]}]];
Export["figures/m2_dark_ball.pdf", fig5]; Export["figures/m2_dark_ball.png", fig5, ImageResolution -> 200];

(* figure 6: the map of the identifications against the cutoff *)
py = Association[Rule @@@ Select[Rest[importNum["reports/model2v2/dark_python.tsv"]], Length[#] == 2 &]];
mplGeV = py["Q6 Planck mass M_Pl (GeV)"];
deLow = 0.05/fPl mplGeV; deHigh = mplGeV;      (* F from 0.05 up to the Planck cutoff *)
fuzzyHigh = py["Q6 F: m_5 = 2e-20 eV: cutoff for theta_i = 1, k_max / M_Pl"] mplGeV;
fuzzyLow = py["Q6 F: m_5 = 1e-17 eV: cutoff for theta_i = 1, k_max / M_Pl"] mplGeV;
spinorLow = 0.13*^-6/mstar;                    (* Alvey et al. 2021: m >= 0.13 keV (95% CL); m = 0.3 kmax *)
ballLow = Sqrt[py["Q6 dark ball, k_max = 1.0e+00 GeV: largest mass (solar masses)"]/10^-11];   (* all balls below 1e-11 solar masses *)
bands = {{"axial mode as dark energy (Picture P)", deLow, deHigh, blue},
   {"axial mode as fuzzy dark matter, starting angle 1 (Picture F)", fuzzyLow, fuzzyHigh, green},
   {"cold gas of dark spinors as dark matter (Picture L)", spinorLow, mplGeV, verm},
   {"dark balls all below 1e-11 solar masses", ballLow, mplGeV, purple}};
fig6 = Graphics[{Table[{bands[[i, 4]], Opacity[0.75], Rectangle[{Log10[bands[[i, 2]]], -i - 0.22}, {Log10[bands[[i, 3]]], -i + 0.22}],
      Black, Opacity[1], Text[lab[bands[[i, 1]]], {-7.6, -i + 0.42}, {-1, 0}]}, {i, 4}],
    GrayLevel[0.4], Dashed, Line[{{Log10[mplGeV], -4.7}, {Log10[mplGeV], -0.25}}], Black, Text[lab["Planck mass"], {Log10[mplGeV] - 0.3, -0.12}, {1, 0}]},
   Frame -> True, FrameTicks -> {{None, None}, {Table[{k, Superscript[10, k]}, {k, -8, 20, 2}], None}},
   PlotRange -> {{-8, 20.6}, {-4.6, 0.1}}, AspectRatio -> 0.5, ImageSize -> 720,
   FrameLabel -> {lab[Row[{"cutoff  ", kmaxS, "  (GeV)   [benchmark ", Subscript[it["m"], "\[Star]"], " = 0.3 ", kmaxS, "]"}]], None}, LabelStyle -> Directive[Black, 12]];
Export["figures/m2_dark_map.pdf", fig6]; Export["figures/m2_dark_map.png", fig6, ImageResolution -> 200];
AppendTo[rows, {"map: lowest cutoff of the dark-energy band (GeV)", deLow}]; AppendTo[rows, {"map: fuzzy band (GeV), low and high", {fuzzyLow, fuzzyHigh}}];
AppendTo[rows, {"map: lowest cutoff for dark spinors as dark matter (GeV)", spinorLow}]; AppendTo[rows, {"map: lowest cutoff with all dark balls below 1e-11 solar masses (GeV)", ballLow}];
Print["map values: dark energy from ", deLow, " GeV; fuzzy ", fuzzyLow, " to ", fuzzyHigh, " GeV; dark spinors from ", spinorLow, " GeV; balls from ", ballLow, " GeV"];

Export["reports/model2v2/dark_figures_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"MF1 the IDA solution agrees with the Rust program (1 = yes)", If[ok1, 1, 0]}, {"MF2 f agrees (1 = yes)", If[ok2, 1, 0]}}], "TSV"];
Print["written figures/m2_axial_potential, m2_dark_energy_w, m2_w0_wa, m2_axial_start, m2_dark_ball, m2_dark_map (.pdf and .png)"];
Print[If[ok1 && ok2, "ALL CHECKS VERIFIED", "SOME CHECKS FAIL"]];
