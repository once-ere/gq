(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   gravity.wls -- PROJECT gq, item [7](v): third, independent computation of the
   superfluid of pairs of dark spinors in the flat FLRW universe and in a static
   ball, and the three figures of this part of the project.

   THE MATTER (units c = hbar = 1, k_max = 1).  eps(k) = Sqrt[k^2 + mstar^2];
   xi-+ = eps -+ mu;  E-+ = Sqrt[xi-+^2 + Delta^2];  I[f] = (1/(2 Pi^2)) Int_0^1 k^2 f dk;
     gap equation  1/gpair = I[1/E- + 1/E+]                              -> Delta_0(mu)
     pressure      P = 4 I[theta(kF - k)(mu - eps)] - VHS(Delta_0),
                   VHS = Delta^2/gpair - 2 I[(E- - |xi-|) + (E+ - xi+)]
     density       n = 2 I[(1 - xi-/E-) - (1 - xi+/E+)];   energy density rho = mu n - P.
   The integrals are taken with NIntegrate.  Each is split into a part that is concentrated near the Fermi
   momentum kF, taken in the variable tau with k = kF -+ (Delta/vF) Sinh[tau], vF = kF/mu, on the two sides of
   kF (in this variable the integrand is smooth and bounded for any gap), and a smooth remainder taken in k.
   xi- = eps(k) - mu is computed without loss of digits from (k - kF)(k + kF)/(eps(k) + mu).
   (This arrangement differs from the Rust and Python programs, which integrate the whole integrand in tau.)
   (A) FLRW: a = (n_ref/n)^(1/3), a = 1 at mu = 0.6; time between two values of mu
       t = Int (dn/dmu)/(3 n) / Sqrt[rho/3] dmu   (unit 1/(Sqrt[kappa] k_max^2)).
   (B) The static ball (units r: 1/(Sqrt[G] k_max^2), m: 1/(G^(3/2) k_max^2)), with the independent variable s,
       mu(s) = mstar + (muc - mstar)(1 - s^2)^2, and the unknowns x = r^2, y = m/r^3:
       dx/dmu = -2 (1 - 2 x y)/(mu (y + 4 Pi P)),  dy/dmu = -(4 Pi rho - 3 y)(1 - 2 x y)/(mu x (y + 4 Pi P)).
       METHOD: NDSolve with Method -> "IDA", the variable-order, variable-step backward differentiation
       solver of the SUNDIALS library.  The integration starts at s = 0.002 with the series at the centre
       (x = x1 dmu, y = yc + y1 dmu; x1 = -2/(muc (yc + 4 Pi Pc)), yc = (4 Pi/3) rhoc, y1 = (4 Pi/5) muc dn/dmu).
   THE EQUATION OF STATE is tabulated by this program itself (61 points, uniform in u = Sqrt[mu - mstar]) and
   interpolated; nothing is taken from the other programs except, at the end, their results for the comparison
   and their tables for the curves of the figures.
   OUTPUT: reports/gravity/results_wolfram.tsv; figures/fig_flrw_superfluid.pdf (.png),
           figures/fig_mass_radius.pdf (.png), figures/fig_ball_profile.pdf (.png)
   RUN (after the Rust program, whose tables it reads for the curves):
        code/scripts/wolfram_run.sh code/wolfram/gravity.wls   (from the top folder of the repository)
   =========================================================================== *)
mstar = 0.428345287865; gpair = 12.; muMax = 0.9; muRef = 0.6;
eps[k_] := Sqrt[k^2 + mstar^2]; en[x_, d_] := Sqrt[x^2 + d^2];
kF[mu_] := Sqrt[mu^2 - mstar^2];
(* Each integral is split into a part that varies near the Fermi momentum and a smooth remainder.
   intTau[f, mu, d]: (1/(2 Pi^2)) Int_0^1 k^2 f[k, xi-] dk for an integrand that is concentrated near kF, taken in the
   variable tau with k = kF -+ w Sinh[tau], w = d/vF, on the two sides of kF (xi- from the identity given above);
   intK[f]: (1/(2 Pi^2)) Int_0^1 k^2 f[k] dk for a smooth integrand, taken in k. *)
intTau[f_, mu_, d_] := Module[{kf = kF[mu], w, side},
   w = d mu/kf;
   side[len_, sgn_] := NIntegrate[With[{dk = sgn w Sinh[tau]}, With[{k = kf + dk}, k^2 f[k, dk (k + kf)/(eps[k] + mu)] w Cosh[tau]]], {tau, 0, ArcSinh[len/w]},
      PrecisionGoal -> 11, AccuracyGoal -> Infinity, MaxRecursion -> 30, Method -> {"GlobalAdaptive", Method -> "GaussKronrodRule", "SymbolicProcessing" -> 0}];
   (side[kf, -1] + side[1 - kf, 1])/(2 Pi^2)];
intK[f_] := NIntegrate[k^2 f[k], {k, 0, 1}, PrecisionGoal -> 12, AccuracyGoal -> Infinity, Method -> {"GlobalAdaptive", "SymbolicProcessing" -> 0}]/(2 Pi^2);
(* gap equation: 1/E- is concentrated near kF, 1/E+ is smooth *)
gapRhs[d_?NumericQ, mu_] := intTau[Function[{k, xm}, 1/en[xm, d]], mu, d] + intK[Function[k, 1/en[eps[k] + mu, d]]];
(* the root is searched in the logarithm of the gap, because the gap spans many orders of magnitude *)
gapOf[mu_] := Module[{ld}, If[gapRhs[10.^-14, mu] < 1/gpair, 0.,
    Exp[ld /. FindRoot[gapRhs[Exp[ld], mu] == 1/gpair, {ld, Log[10.^-14], Log[2.]}, Method -> "Brent", AccuracyGoal -> 9, PrecisionGoal -> 12]]]];
pFree[mu_] := With[{kf = kF[mu]}, 4 NIntegrate[k^2 (mu - eps[k]), {k, 0, kf}, PrecisionGoal -> 13]/(2 Pi^2)];
micro[mu_] := Module[{d, p, n},
   If[mu <= mstar, Return[{0., 0., 0.}]];
   d = gapOf[mu];
   If[d > 0.,
    (* VHS = d^2/g - 2 I[(E- - |xi-|) + (E+ - xi+)]: the first term is concentrated near kF, the second is smooth *)
    (* E - |xi| is written as d^2/(E + |xi|), which is the same number without the loss of digits of a difference *)
    p = pFree[mu] - (d^2/gpair - 2 (intTau[Function[{k, xm}, d^2/(en[xm, d] + Abs[xm])], mu, d] + intK[Function[k, d^2/(en[eps[k] + mu, d] + eps[k] + mu)]]));
    (* n = 2 I[(1 - xi-/E-) - (1 - xi+/E+)] = 2 kF^3/(3 Pi^2) + 2 I[(1 - xi-/E-) - 2 theta(kF - k)] - 2 I[1 - xi+/E+] *)
    (* (1 - xi/E) - 2 theta(-xi) = sign(xi) (1 - |xi|/E) = sign(xi) d^2/(E (E + |xi|));  1 - xi+/E+ = d^2/(E+ (E+ + xi+)).
       (A first version of this line had the opposite sign; the comparison with the Rust program showed it at once.) *)
    n = 2 kF[mu]^3/(3 Pi^2) + 2 intTau[Function[{k, xm}, Sign[xm] d^2/(en[xm, d] (en[xm, d] + Abs[xm]))], mu, d] -
       2 intK[Function[k, With[{xp = eps[k] + mu}, d^2/(en[xp, d] (en[xp, d] + xp))]]],
    p = pFree[mu]; n = 2 kF[mu]^3/(3 Pi^2)];
   {d, p, n}];

(* ---- the table of the equation of state and its interpolation ---- *)
nT = 60; uMax = Sqrt[muMax - mstar];
tabEos = Table[With[{u = uMax i/nT}, Prepend[micro[mstar + u^2], u]], {i, 0, nT}];          (* {u, gap, P, n} *)
pInt = Interpolation[tabEos[[All, {1, 3}]], InterpolationOrder -> 5];
nInt = Interpolation[tabEos[[All, {1, 4}]], InterpolationOrder -> 5];
dInt = Interpolation[tabEos[[All, {1, 2}]], InterpolationOrder -> 3];
uOf[mu_] := Sqrt[Max[mu - mstar, 0.]];
pOf[mu_] := pInt[uOf[mu]]; nOf[mu_] := nInt[uOf[mu]]; dndmuOf[mu_] := nInt'[uOf[mu]]/(2 uOf[mu]);
rhoOf[mu_] := mu nOf[mu] - pOf[mu];
Print["equation of state tabulated: ", Length[tabEos], " points"];

(* ---- the results of the Rust program, for the comparison ---- *)
rust = Association[Rule @@@ Rest[Import["reports/gravity/results_rust.tsv", "TSV"]]];
rows = {}; worst = 0.;
compare[name_, value_, rustName_, tol_] := Module[{rel = Abs[value/rust[rustName] - 1]},
   worst = Max[worst, rel/tol]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": relative difference from the Rust program", rel}];
   Print[StringPadRight[name, 46], StringPadRight[ToString[value, InputForm], 22], " relative difference from the Rust program: ", ToString[rel, InputForm]]];

(* ---- (A) FLRW ---- *)
{dRef, pRef, nRef} = micro[muRef];
Do[Module[{d, p, n}, {d, p, n} = micro[mu];
   compare["FLRW: scale factor a at mu_N = " <> ToString[mu], (nRef/n)^(1/3), "FLRW: scale factor a at mu_N = " <> ToString[mu], 10.^-7];
   compare["FLRW: w_E at mu_N = " <> ToString[mu], p/(mu n - p), "FLRW: w_E at mu_N = " <> ToString[mu], 10.^-6]], {mu, {0.9, 0.8, 0.7, 0.5, 0.45, 0.435}}];
timeBetween[muA_, muB_] := NIntegrate[(dndmuOf[mu]/(3 nOf[mu]))/Sqrt[rhoOf[mu]/3], {mu, muB, muA}, PrecisionGoal -> 9];
compare["FLRW: time from mu_N = 0.8 to 0.6", timeBetween[0.8, 0.6], "FLRW: time from mu_N = 0.8 to 0.6 (unit 1/(sqrt(kappa) k_max^2))", 10.^-5];
compare["FLRW: time from mu_N = 0.6 to 0.5", timeBetween[0.6, 0.5], "FLRW: time from mu_N = 0.6 to 0.5", 10.^-5];
compare["FLRW: time from mu_N = 0.5 to 0.45", timeBetween[0.5, 0.45], "FLRW: time from mu_N = 0.5 to 0.45", 10.^-5];

(* ---- (B) the static ball with IDA ---- *)
ball[muc_?NumericQ] := Module[{pc = pOf[muc], nc = nOf[muc], dnc = dndmuOf[muc], rhoc, yc, x1, y1, s0 = 0.002, dmu0, muS, dmuS, sol, xx, yy, s, fx, fy},
   rhoc = muc nc - pc; yc = 4 Pi rhoc/3; x1 = -2/(muc (yc + 4 Pi pc)); y1 = (4 Pi/5) muc dnc;
   muS[sv_] := mstar + (muc - mstar) (1 - sv^2)^2; dmuS[sv_] := -4 (muc - mstar) sv (1 - sv^2);
   dmu0 = muS[s0] - muc;
   fx[sv_?NumericQ, xv_?NumericQ, yv_?NumericQ] := With[{mu = muS[sv]}, -2 (1 - 2 xv yv)/(mu (yv + 4 Pi pOf[mu])) dmuS[sv]];
   fy[sv_?NumericQ, xv_?NumericQ, yv_?NumericQ] := With[{mu = muS[sv]}, -(4 Pi rhoOf[mu] - 3 yv) (1 - 2 xv yv)/(mu xv (yv + 4 Pi pOf[mu])) dmuS[sv]];
   sol = NDSolve[{xx'[s] == fx[s, xx[s], yy[s]], yy'[s] == fy[s, xx[s], yy[s]], xx[s0] == x1 dmu0, yy[s0] == yc + y1 dmu0}, {xx, yy}, {s, s0, 1},
      Method -> "IDA", AccuracyGoal -> 12, PrecisionGoal -> 11, MaxSteps -> 200000];
   {Sqrt[xx[1.] /. First[sol]], (yy[1.] (xx[1.])^(3/2)) /. First[sol]}];
Do[Module[{r, m}, {r, m} = ball[muc];
   compare["ball, mu_c = " <> ToString[muc] <> ": radius R", r, "ball, paired, mu_c = " <> ToString[muc] <> ": radius R (unit 1/(sqrt(G) k_max^2))", 10.^-6];
   compare["ball, mu_c = " <> ToString[muc] <> ": mass M", m, "ball, paired, mu_c = " <> ToString[muc] <> ": mass M (unit 1/(G^(3/2) k_max^2))", 10.^-6]], {muc, {0.5, 0.6, 0.7}}];
massOf[muc_?NumericQ] := ball[muc][[2]];
Module[{mumax, mmax, muc},
  {mmax, mumax} = {#[[1]], muc /. #[[2]]} &[FindMaximum[massOf[muc], {muc, 0.51, 0.55}, AccuracyGoal -> 7, PrecisionGoal -> 7]];
  compare["maximum mass, paired: M_max", mmax, "maximum mass, paired: M_max", 10.^-6];
  AppendTo[rows, {"maximum mass, paired: central mu_c", mumax}];
  Print["maximum mass at mu_c = ", mumax]];
ok = worst <= 1.;
Print["AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/gravity/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"agrees with the Rust values within the stated tolerances (1 = yes)", If[ok, 1, 0]}}], "TSV"];

(* ---- the figures ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451];   (* colours that colour-blind readers can tell apart *)
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
(* figure 1: the equation of state along the expansion *)
flrw = numeric[Import["reports/gravity/flrw_superfluid_rust.tsv", "TSV"]];              (* mu, a, t, Delta, rho, P, w, cs2, ... *)
own = Table[Module[{d, p, n}, {d, p, n} = micro[mu]; {(nRef/n)^(1/3), p/(mu n - p)}], {mu, {0.9, 0.8, 0.7, 0.6, 0.5, 0.45, 0.435}}];
fig1 = Show[
   ListLogLinearPlot[{flrw[[All, {2, 7}]], flrw[[All, {2, 8}]]}, Joined -> True,
    PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed]},
    Frame -> True, PlotRange -> {{0.55, 12}, {0, 0.38}},
    FrameLabel -> {lab[Row[{"scale factor ", Subscript[it["a"], "FL"], "  (", Subscript[it["a"], "FL"], " = 1 at ", Subscript["\[Mu]", "N"], " = 0.6 ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], ")"}]], lab["equation of state and squared speed of sound"]},
    PlotLegends -> Placed[LineLegend[{lab[Row[{"equation of state ", Subscript[it["w"], "E"], " = ", Subscript[it["P"], "E"], "/", Subscript["\[Rho]", "E"]}]],
        lab[Row[{"squared speed of sound ", Subscript[it["c"], "s"]^2}]]}], {0.67, 0.8}], LabelStyle -> Directive[Black, 12], ImageSize -> 520],
   ListLogLinearPlot[own, PlotStyle -> Directive[Black, PointSize[0.018]], PlotMarkers -> {Automatic, 9}]];
Export["figures/fig_flrw_superfluid.pdf", fig1]; Export["figures/fig_flrw_superfluid.png", fig1, ImageResolution -> 200];
(* figure 2: mass and radius of the static balls *)
seq = numeric[Import["reports/gravity/tov_sequence_rust.tsv", "TSV"]];                  (* mu_c, rho_c, R, M, 2M/R, e^Phi_c, R_unp, M_unp, ... *)
ownBalls = Table[ball[muc], {muc, {0.5, 0.6, 0.7}}];
fig2 = Show[
   ListLinePlot[{seq[[All, {3, 4}]], seq[[All, {7, 8}]]}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed]},
    Frame -> True, PlotRange -> {{5, 30}, {0, 1.6}},
    FrameLabel -> {lab[Row[{"radius ", Subscript[it["R"], "ball"], "  [ ", Subscript[it["M"], "Pl"], "/", Subscript[Style["k", FontFamily -> "Helvetica"], "max"]^2, " ]"}]],
      lab[Row[{"mass ", Subscript[it["M"], "ball"], "  [ ", Subscript[it["M"], "Pl"]^3, "/", Subscript[Style["k", FontFamily -> "Helvetica"], "max"]^2, " ]"}]]},
    PlotLegends -> Placed[LineLegend[{lab["superfluid (paired)"], lab["unpaired gas of the same particles"]}], {0.42, 0.22}], LabelStyle -> Directive[Black, 12], ImageSize -> 520],
   ListPlot[ownBalls, PlotStyle -> Directive[Black, PointSize[0.018]]],
   (* the two maxima: open circles, each with its value *)
   Graphics[{Black, AbsoluteThickness[1.5], Circle[{rust["maximum mass, paired: radius"], rust["maximum mass, paired: M_max"]}, {0.32, 0.02}],
     Circle[{rust["maximum mass, unpaired: radius"], rust["maximum mass, unpaired: M_max"]}, {0.32, 0.02}],
     Text[lab["maximum " <> ToString[NumberForm[rust["maximum mass, paired: M_max"], {4, 3}]]], {rust["maximum mass, paired: radius"], rust["maximum mass, paired: M_max"] - 0.09}],
     Text[lab["maximum " <> ToString[NumberForm[rust["maximum mass, unpaired: M_max"], {4, 3}]]], {rust["maximum mass, unpaired: radius"], rust["maximum mass, unpaired: M_max"] + 0.075}]}]];
Export["figures/fig_mass_radius.pdf", fig2]; Export["figures/fig_mass_radius.png", fig2, ImageResolution -> 200];
(* figure 3: the inside of the benchmark ball (mu_c = 0.6) *)
prof = numeric[Import["reports/gravity/tov_profile_rust.tsv", "TSV"]];                  (* s, r, m, mu, Delta, P, rho *)
rB = prof[[-1, 2]]; mB = prof[[-1, 3]];
fig3 = ListLinePlot[{Transpose[{prof[[All, 2]]/rB, prof[[All, 5]]/prof[[1, 5]]}], Transpose[{prof[[All, 2]]/rB, prof[[All, 7]]/prof[[1, 7]]}], Transpose[{prof[[All, 2]]/rB, prof[[All, 3]]/mB}]},
   PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed]},
   Frame -> True, PlotRange -> {{0, 1}, {0, 1.05}},
   FrameLabel -> {lab[Row[{"radius ", it["r"], " / ", Subscript[it["R"], "ball"]}]], lab["fraction of the central (or total) value"]},
   PlotLegends -> Placed[LineLegend[{lab[Row[{"gap ", Subscript["\[CapitalDelta]", "0"], "(", it["r"], ") / ", Subscript["\[CapitalDelta]", "0"], "(0)"}]],
       lab[Row[{"energy density ", Subscript["\[Rho]", "E"], "(", it["r"], ") / ", Subscript["\[Rho]", "E"], "(0)"}]],
       lab[Row[{"enclosed mass ", Subscript[it["m"], "gr"], "(", it["r"], ") / ", Subscript[it["M"], "ball"]}]]}], {0.74, 0.5}], LabelStyle -> Directive[Black, 12], ImageSize -> 520];
Export["figures/fig_ball_profile.pdf", fig3]; Export["figures/fig_ball_profile.png", fig3, ImageResolution -> 200];
Print["written figures/fig_flrw_superfluid, fig_mass_radius, fig_ball_profile (.pdf and .png)"];
