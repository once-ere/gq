(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   modes.wls -- PROJECT gq, item [5]: the collective modes of the superfluid of pairs of
   dark spinors: the algebra checked exactly, the motion in time computed a third time
   with the solver IDA, and the three figures of this part of the project.

   THE MODEL (units kmax = 1).  For every node of the momentum integral a pair of particles (xi = eps - muN)
   and a pair of antiparticles (xi = -(eps + muN); the sign is explained in the Rust program modes), each with
   a pseudospin s = {sx, sy, sz} with
       s' = s x b,   b = {2 d1, -2 d2, -2 xi},   d1 = G Sum W sx,   d2 = -G Sum W sy
   (d1 + I d2 is the pair field; W = 2 w k^2/(2 Pi^2)).  Ground state: s0 = {d/(2E), 0, -xi/(2E)},
   E = Sqrt[xi^2 + d^2], with the gap equation 1/G = Sum W/(2E).

   THE EXACT CHECKS (L1 to L10)
     L1  s0 x b0 = 0 (the ground state does not move); the length of every pseudospin and Sum W sz are conserved
         for arbitrary s (s.(s x b) = 0; the z-component of Sum W (s x b) vanishes because the transverse part of
         b is proportional to Sum W s).
     L2  the implicit step: s = (c - beta b x c + beta^2 (b.c) b)/(1 + beta^2 b.b) solves s + beta b x s = c.
     L3  linear response at the frequency om (time dependence Exp[-I om t]): for small changes D1, D2 of d1, d2
         the linearized equations give
             dsx = (2 xi^2 D1 + I om xi D2)/(E (4 E^2 - om^2)),   dsy = (2 E D2 - I om (xi/E) D1)/(om^2 - 4 E^2).
     L4  with the gap equation, the two conditions D1 = G Sum W dsx, D2 = -G Sum W dsy become
             K11 D1 + K12 D2 = 0,  K21 D1 + K22 D2 = 0,  with (per mode, before the sum over W)
             K11: (4 d^2 - om^2)/(2 E (4 E^2 - om^2)),  K22: -om^2/(2 E (4 E^2 - om^2)),
             K12: -I om xi/(E (4 E^2 - om^2)) = -K21.
     L5  expansion of the amplitude kernel: (4 d^2 - om^2)/(2 E (4 E^2 - om^2)) = d^2/(2 E^3) - om^2 xi^2/(8 E^5) + O(om^4).
     L6  the curvature of the effective potential V = d^2/G - 2 Sum' (E - |xi|) (Sum' = Sum W/2, so that
         dV/dd = 0 is the gap equation): (1/2) V'' = d^2 Sum W/(2 E^3) = K11 at om = 0.
     L7  the weak-coupling limit (a constant density of states, the sum replaced by an integral over xi):
         Int d^2/(2 E^3) dxi = 1 and Int xi^2/(4 E^5) dxi = 1/(6 d^2), so V''/Zamp = 12 d^2: the local Lagrangian
         puts the amplitude mode at Sqrt[12] d = 3.46 d, the exact zero of K11 is at 2 d.
     L8  the average of 1/(q^2 + m^2) over the Fermi surface, q^2 = 2 kF^2 (1 - c), c from -1 to 1:
         Log[1 + 4 kF^2/m^2]/(4 kF^2);  and its limit for large m^2: 1/m^2.
     L9  the masses of the gauge boson B: with the phase ph of the pair field and the Lagrangian
         (1/2) chi (ph_t/2 - gN B0)^2 - (rho_s/2) (grad ph/2 - gN B)^2 (chi = dn/dmu, rho_s = n/mu) the terms
         quadratic in the gauge field in the gauge ph = 0 are (1/2) gN^2 chi B0^2 - (1/2) gN^2 rho_s B^2.
     L10 the Lagrangian of slow changes.  With x = |Delta| - Delta_0 and y = Delta_0 phi the Lagrangian
             (1/2) Z x'^2 - (1/2) V2 x^2 + J y'^2 - 2 X x y'
         has the Euler-Lagrange equations  Z x'' + V2 x + 2 X y' = 0  and  2 J y'' - 2 X x' = 0;  for the time dependence
         Exp[-I om t] these are twice the two linear equations with the low-frequency kernels
         K11 = V2/2 - Z om^2/2, K22 = -om^2 J, K12 = -I om X.  Eliminating x at low frequency leaves the coefficient
         J + 2 X^2/V2 of y'^2, which with V2 = 8 Delta_0^2 J is J + X^2/(4 Delta_0^2 J).
   NUMERICAL PART.  The small system of the Rust program (20 + 20 Gauss-Legendre nodes, coupling changed from
   11.8 to 12) is integrated with NDSolve, Method -> "IDA", and |Delta| is compared at t = 0, 5, ..., 40.
   OUTPUT: reports/modes/checks_wolfram.tsv, reports/modes/results_wolfram.tsv;
           figures/fig_amplitude_kernel, fig_gap_oscillation, fig_zeugon_pairing (each .pdf and .png)
   RUN (after the Rust program, whose tables it reads):
        code/scripts/wolfram_run.sh code/wolfram/modes.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
SetAttributes[record, HoldAll];
record[id_, what_, okExpr_] := Module[{ok = TimeConstrained[okExpr, 100, "late"], verdict},
   verdict = Which[ok === "late", "NOT FINISHED in 100 s", TrueQ[ok], "verified", True, "FAILS"];
   AppendTo[results, {id, what, verdict}]; Print[StringPadRight[id, 4], StringPadRight[verdict, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};

(* ---- L1, L2 ---- *)
Module[{d, xi, ee, s0, b0, sv, bv, cv, beta, sol, s1x, s1y, s1z, s2x, s2y, s2z, w1, w2, gg, x1, x2, tot, b1, b2, b3, c1, c2, c3},
  ee = Sqrt[xi^2 + d^2]; s0 = {d/(2 ee), 0, -xi/(2 ee)}; b0 = {2 d, 0, -2 xi};
  sv = {s1x, s1y, s1z};
  (* two modes with weights w1, w2 and energies x1, x2: the z-component of the total torque *)
  tot = Module[{sa = {s1x, s1y, s1z}, sb = {s2x, s2y, s2z}, dd1, dd2, ba, bb},
    dd1 = gg (w1 s1x + w2 s2x); dd2 = -gg (w1 s1y + w2 s2y);
    ba = {2 dd1, -2 dd2, -2 x1}; bb = {2 dd1, -2 dd2, -2 x2};
    w1 Cross[sa, ba][[3]] + w2 Cross[sb, bb][[3]]];
  record["L1", "the ground state is stationary; the length of each pseudospin and Sum W sz are conserved",
   zeroQ[Cross[s0, b0]] && zeroQ[sv . Cross[sv, {b1, b2, b3}]] && zeroQ[Expand[tot]]];
  bv = {b1, b2, b3}; cv = {c1, c2, c3};
  sol = (cv - beta Cross[bv, cv] + beta^2 (bv . cv) bv)/(1 + beta^2 bv . bv);
  record["L2", "s = (c - beta b x c + beta^2 (b.c) b)/(1 + beta^2 b.b) solves s + beta b x s = c",
   zeroQ[Together[sol + beta Cross[bv, sol] - cv]]]];

(* ---- L3, L4, L5 ---- *)
Module[{d, xi, ee, om, D1, D2, dsx, dsy, dsz, s0, b0, db, eqs, sol, k11, k12, k21, k22, rules},
  ee = Sqrt[xi^2 + d^2]; s0 = {d/(2 ee), 0, -xi/(2 ee)}; b0 = {2 d, 0, -2 xi}; db = {2 D1, -2 D2, 0};
  (* -I om ds = ds x b0 + s0 x db *)
  eqs = Thread[-I om {dsx, dsy, dsz} == Cross[{dsx, dsy, dsz}, b0] + Cross[s0, db]];
  sol = First[Solve[eqs, {dsx, dsy, dsz}]];
  record["L3", "linear response: dsx = (2 xi^2 D1 + I om xi D2)/(E (4 E^2 - om^2)), dsy = (2 E D2 - I om (xi/E) D1)/(om^2 - 4 E^2)",
   zeroQ[(dsx /. sol) - (2 xi^2 D1 + I om xi D2)/(ee (4 ee^2 - om^2))] &&
   zeroQ[(dsy /. sol) - (2 ee D2 - I om (xi/ee) D1)/(om^2 - 4 ee^2)]];
  (* per mode: D1/(2E) - dsx  and  D2/(2E) + dsy  (the gap equation replaces 1/G by Sum W/(2E)) *)
  k11 = Coefficient[Expand[D1/(2 ee) - (dsx /. sol)], D1]; k12 = Coefficient[Expand[D1/(2 ee) - (dsx /. sol)], D2];
  k21 = Coefficient[Expand[D2/(2 ee) + (dsy /. sol)], D1]; k22 = Coefficient[Expand[D2/(2 ee) + (dsy /. sol)], D2];
  record["L4", "kernels per mode: K11 = (4 d^2 - om^2)/(2E(4E^2 - om^2)), K22 = -om^2/(2E(4E^2 - om^2)), K12 = -I om xi/(E(4E^2 - om^2)) = -K21",
   zeroQ[k11 - (4 d^2 - om^2)/(2 ee (4 ee^2 - om^2))] && zeroQ[k22 + om^2/(2 ee (4 ee^2 - om^2))] &&
   zeroQ[k12 + I om xi/(ee (4 ee^2 - om^2))] && zeroQ[k12 + k21]];
  record["L5", "(4 d^2 - om^2)/(2E(4E^2 - om^2)) = d^2/(2 E^3) - om^2 xi^2/(8 E^5) + O(om^4)",
   zeroQ[Normal[Series[(4 d^2 - om^2)/(2 ee (4 ee^2 - om^2)), {om, 0, 3}]] - (d^2/(2 ee^3) - om^2 xi^2/(8 ee^5))]]];

(* ---- L6, L7, L8, L9 ---- *)
Module[{d, xi, v2, kF, m, c, avg, chi, rhos, gN, pht, phx, B0, B1, lag},
  (* one mode of weight 1 in Sum': -2 (E - |xi|) -> second derivative with respect to d; the term d^2/G gives 2/G = 2 Sum' 1/E *)
  v2 = Simplify[D[-2 (Sqrt[xi^2 + d^2]), {d, 2}] + 2/Sqrt[xi^2 + d^2], {d > 0, xi \[Element] Reals}];
  record["L6", "per mode of Sum' = Sum W/2: V'' = 2 d^2/E^3, so (1/2) V'' = d^2 Sum W/(2 E^3) = K11 at om = 0",
   zeroQ[v2 - 2 d^2/(xi^2 + d^2)^(3/2)]];
  record["L7", "constant density of states: Int d^2/(2E^3) dxi = 1, Int xi^2/(4E^5) dxi = 1/(6 d^2), so V''/Zamp = 12 d^2",
   zeroQ[Integrate[d^2/(2 (xi^2 + d^2)^(3/2)), {xi, -Infinity, Infinity}, Assumptions -> d > 0] - 1] &&
   zeroQ[Integrate[xi^2/(4 (xi^2 + d^2)^(5/2)), {xi, -Infinity, Infinity}, Assumptions -> d > 0] - 1/(6 d^2)]];
  avg = Integrate[1/(2 kF^2 (1 - c) + m^2), {c, -1, 1}, Assumptions -> {kF > 0, m > 0}]/2;
  record["L8", "Fermi-surface average of 1/(q^2 + m^2) = Log[1 + 4 kF^2/m^2]/(4 kF^2); for large m it tends to 1/m^2",
   zeroQ[FullSimplify[avg - Log[1 + 4 kF^2/m^2]/(4 kF^2), {kF > 0, m > 0}]] &&
   Limit[m^2 Log[1 + 4 kF^2/m^2]/(4 kF^2), m -> Infinity, Assumptions -> kF > 0] === 1];
  lag = (1/2) chi (pht/2 - gN B0)^2 - (rhos/2) (phx/2 - gN B1)^2;
  record["L9", "gauge boson B in the superfluid: mass terms (1/2) gN^2 chi B0^2 - (1/2) gN^2 rho_s B^2 (electric mass^2 gN^2 dn/dmu, magnetic mass^2 gN^2 n/mu)",
   zeroQ[(lag /. {pht -> 0, phx -> 0}) - ((1/2) gN^2 chi B0^2 - (1/2) gN^2 rhos B1^2)]]];
(* ---- L10 ---- *)
Module[{x, y, t, zz, v2, jj, xx, lag, el1, el2, om, a1, a2, k11, k22, k12, d0},
  lag = (1/2) zz x'[t]^2 - (1/2) v2 x[t]^2 + jj y'[t]^2 - 2 xx x[t] y'[t];
  el1 = D[D[lag, x'[t]], t] - D[lag, x[t]];      (* = Z x'' + V2 x + 2 X y' *)
  el2 = D[D[lag, y'[t]], t] - D[lag, y[t]];      (* = 2 J y'' - 2 X x' *)
  k11 = v2/2 - zz om^2/2; k22 = -om^2 jj; k12 = -I om xx;
  record["L10", "the Lagrangian (1/2) Z x'^2 - (1/2) V2 x^2 + J y'^2 - 2 X x y' gives twice the two linear equations with the low-frequency kernels; without x the coefficient of y'^2 is J + 2 X^2/V2",
   zeroQ[el1 - (zz x''[t] + v2 x[t] + 2 xx y'[t])] && zeroQ[el2 - (2 jj y''[t] - 2 xx x'[t])] &&
   zeroQ[((el1 /. {x -> (a1 Exp[-I om #] &), y -> (a2 Exp[-I om #] &)})/Exp[-I om t]) - 2 (k11 a1 + k12 a2)] &&
   zeroQ[((el2 /. {x -> (a1 Exp[-I om #] &), y -> (a2 Exp[-I om #] &)})/Exp[-I om t]) - 2 (-k12 a1 + k22 a2)] &&
   zeroQ[(jj y'[t]^2 + ((-(1/2) v2 x[t]^2 - 2 xx x[t] y'[t]) /. x[t] -> -2 xx y'[t]/v2)) - (jj + 2 xx^2/v2) y'[t]^2] &&
   zeroQ[((jj + 2 xx^2/v2) /. v2 -> 8 d0^2 jj) - (jj + xx^2/(4 d0^2 jj))]]];
Export["reports/modes/checks_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];

(* ---- the small system with the solver IDA ---- *)
mStar = 0.428345287865; muN = 0.6; kF = Sqrt[muN^2 - mStar^2];
rows = {}; worst = 0.;
compare[name_, value_, reference_, tol_] := Module[{rel = Abs[value/reference - 1]},
   worst = Max[worst, rel/tol]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": relative difference from the Rust program", rel}];
   Print[StringPadRight[name, 44], StringPadRight[ToString[value, InputForm], 24], " relative difference from the Rust program: ", ToString[rel, InputForm]]];
rust = Association[Rule @@@ Select[Rest[Import["reports/modes/results_rust.tsv", "TSV"]], Length[#] == 2 &]];
glNodes[n_, a_, b_] := Module[{x, w}, {x, w} = Transpose[NIntegrate`GaussRuleData[n, 30][[{1, 2}]] // Transpose // N[#, 30] &];
   {a + (b - a) x, (b - a) w}];
modesOf[n_] := Module[{xi = {}, wt = {}, ks, ws, eps, weight},
   Do[{ks, ws} = glNodes[n, seg[[1]], seg[[2]]];
    Do[eps = Sqrt[ks[[i]]^2 + mStar^2]; weight = 2 ws[[i]] ks[[i]]^2/(2 Pi^2);
     xi = Join[xi, {eps - muN, -(eps + muN)}]; wt = Join[wt, {weight, weight}], {i, n}], {seg, {{0, kF}, {kF, 1}}}];
   {N[xi], N[wt]}];
{xiS, wS} = modesOf[20]; nS = Length[xiS];
gapOf[g_] := Module[{dd}, dd /. FindRoot[Total[wS/(2 Sqrt[xiS^2 + dd^2])] == 1/g, {dd, 0.09}, AccuracyGoal -> 14, PrecisionGoal -> 14]];
dI = gapOf[11.8]; gF = 12.;
compare["II. small system: gap for G_i = 11.8", N[dI], rust["II. small system (20 + 20 nodes): gap for G_i = 11.8"], 10.^-9];
xiM = N[xiS]; wM = N[wS];
sx0 = N[dI/(2 Sqrt[xiS^2 + dI^2])]; sz0 = N[-xiS/(2 Sqrt[xiS^2 + dI^2])];
sol = Module[{sx, sy, sz, t, d1, d2},
   d1[t_] := gF wM . sx[t]; d2[t_] := -gF wM . sy[t];
   NDSolve[{sx'[t] == -2 xiM sy[t] + 2 d2[t] sz[t],
      sy'[t] == 2 d1[t] sz[t] + 2 xiM sx[t],
      sz'[t] == -2 d2[t] sx[t] - 2 d1[t] sy[t],
      sx[0] == sx0, sy[0] == ConstantArray[0., nS], sz[0] == sz0}, {sx, sy, sz}, {t, 0, 40},
     Method -> "IDA", AccuracyGoal -> 12, PrecisionGoal -> 12, MaxSteps -> 10^7]];
absDelta[t_] := Module[{sxv = (sol[[1, 1, 2]])[t], syv = (sol[[1, 2, 2]])[t]}, gF Sqrt[(wM . sxv)^2 + (wM . syv)^2]];
Do[compare["II. small system: |Delta| at t = " <> ToString[tt], absDelta[N[tt]], rust["II. small system: |Delta| at t = " <> ToString[tt]], 2.*10^-7], {tt, 0, 40, 5}];
ok = worst <= 1. && AllTrue[results, #[[3]] === "verified" &];
Print["ALL EXACT CHECKS VERIFIED AND AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/modes/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"all exact checks verified and agreement with the Rust values (1 = yes)", If[ok, 1, 0]}}], "TSV"];

(* ---- the figures ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451];
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
common = Sequence[Frame -> True, LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}];
(* figure 1: the amplitude kernel *)
kern = numeric[Import["reports/modes/kernel_rust.tsv", "TSV"]];       (* omega/(2 Delta_0), K11/K11(0), local approximation, mixing *)
fig1 = Show[
   ListLinePlot[{kern[[All, {1, 2}]], Select[kern[[All, {1, 3}]], #[[2]] > -0.05 &]}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed]},
    PlotRange -> {{0, 1.85}, {-0.05, 1.08}},
    FrameLabel -> {lab[Row[{"frequency  ", Subscript["\[Omega]", "osc"], " / (2 ", Subscript["\[CapitalDelta]", "0"], ")"}]], lab[Row[{"amplitude kernel  ", Subscript[Style["K", FontFamily -> "Helvetica"], "11"], "(", Subscript["\[Omega]", "osc"], ") / ", Subscript[Style["K", FontFamily -> "Helvetica"], "11"], "(0)"}]]},
    PlotLegends -> Placed[LineLegend[{lab["exact"], lab["local Lagrangian"]}], {0.25, 0.2}], common],
   Plot[1 - (rust["I. Z_amp = Sum W xi^2/(4 E^5): coefficient of the kinetic term of the amplitude"] (2 rust["I. gap Delta_0 (benchmark), from the gap equation on the fine set of modes"] x)^2)/(2 rust["I. (1/2) V'' = Delta_0^2 Sum W/(2 E^3): curvature of the effective potential at the minimum"]), {x, 0.97, 1.75},
    PlotStyle -> Directive[verm, AbsoluteThickness[2], Dashed]],
   Graphics[{Black, PointSize[0.018], Point[{1, 0}], GrayLevel[0.4], Dashed, Line[{{0, 0}, {1.85, 0}}]}]];
Export["figures/fig_amplitude_kernel.pdf", fig1]; Export["figures/fig_amplitude_kernel.png", fig1, ImageResolution -> 200];
(* figure 2: the gap after a small change of the coupling *)
q = numeric[Import["reports/modes/quench_rust.tsv", "TSV"]];
dInf = rust["II. large system: late-time mean of |Delta|, Delta_inf (100 <= t <= 800)"]; d0 = rust["II. large system: gap for G_f = 12"];
(* the envelope a/Sqrt[t]: a from the extrema after t = 100 *)
late = Select[q, #[[1]] >= 100 &];
aFit = Mean[Table[Abs[late[[i, 2]] - dInf] Sqrt[late[[i, 1]]], {i, Select[Range[2, Length[late] - 1], (late[[#, 2]] - late[[# - 1, 2]]) (late[[#, 2]] - late[[# + 1, 2]]) >= 0 &]}]];
fig2 = Show[
   ListLinePlot[q, PlotStyle -> Directive[blue, AbsoluteThickness[1.2]], PlotRange -> {{0, 500}, {0.0885, 0.0955}},
    FrameLabel -> {lab[Row[{"time  ", it["t"], "  (units 1/", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], ")"}]], lab[Row[{"size of the pair field  |", "\[CapitalDelta]", "(", it["t"], ")|  (units ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], ")"}]]}, common],
   Plot[{dInf + aFit/Sqrt[t], dInf - aFit/Sqrt[t]}, {t, 8, 500}, PlotStyle -> Directive[verm, AbsoluteThickness[1.5], Dashed], PlotRange -> All],
   Graphics[{GrayLevel[0.35], Dotted, Line[{{0, d0}, {500, d0}}], Black,
     Text[lab["gap of the final coupling"], {360, d0 + 0.00035}], Text[lab[Row[{"dashed: late-time mean \[PlusMinus] const \[Times] ", Superscript[it["t"], "\[Minus]1/2"]}]], {310, 0.0898}]}]];
Export["figures/fig_gap_oscillation.pdf", fig2]; Export["figures/fig_gap_oscillation.png", fig2, ImageResolution -> 200];
(* figure 3: the gap from the exchange of zeugons *)
zt = numeric[Import["reports/modes/zeugon_rust.tsv", "TSV"]];       (* g_I, alpha_Z, m_D, G_zeugon, gap, log10(gap) *)
fig3 = Show[
   ListLinePlot[{zt[[All, {1, 6}]], {{0, Log10[d0]}, {8.5, Log10[d0]}}}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[1.5], Dashed]},
    PlotMarkers -> {{Automatic, 8}, None}, PlotRange -> {{0, 8.5}, {-75, 3}},
    FrameLabel -> {lab[Row[{"gauge coupling of dark isospin  ", Subscript[it["g"], "I"]}]], lab[Row[{Subscript["log", "10"], " of the gap  (gap in units of ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], ")"}]]},
    PlotLegends -> Placed[LineLegend[{lab["gap from the exchange of one zeugon"], lab["benchmark gap of the project (pairing coupling 12)"]}], {0.6, 0.45}], common]];
Export["figures/fig_zeugon_pairing.pdf", fig3]; Export["figures/fig_zeugon_pairing.png", fig3, ImageResolution -> 200];
Print["written figures/fig_amplitude_kernel, fig_gap_oscillation, fig_zeugon_pairing (.pdf and .png)"];
