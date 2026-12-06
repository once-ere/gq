If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];

curve[path_, columns_] := Module[{data = Rest[Import[path, "TSV"]]},
 If[!MatrixQ[data, NumericQ], Print["Invalid numeric plot data: ", path]; Exit[1]];
 data[[All, columns]]];
store[name_, plot_] := If[Export["sol/figures/" <> name <> ".pdf", plot] === $Failed, Exit[1]];

shift = curve["sol/results/screening_curve.tsv", {1, 2}];
store["screening_shift", ListLinePlot[shift, PlotStyle -> {Black, Thick},
 Frame -> True, FrameLabel -> {"Momentum transfer / cutoff",
  "Squared-mass shift / cutoff squared"},
 PlotLegends -> {"Static RPA shift at the screened onset"},
 PlotRange -> All, ImageSize -> 440]];

numeric = curve["sol/results/sphere_profile.tsv", {1, 2}];
analytic = curve["sol/results/sphere_profile.tsv", {1, 4}];
store["sphere_profile", ListLinePlot[{numeric, analytic},
 PlotStyle -> {{Black, Thick}, {GrayLevel[0.45], Dashed}},
 Frame -> True, FrameLabel -> {"Radius (units of the polytropic length)",
  "Rest-mass density (geometric units)"},
 PlotLegends -> {"TOV integration of the pair fluid",
  "Exact index-one Lane-Emden profile"},
 PlotRange -> All, ImageSize -> 440]];

massCurve = curve["sol/results/maxmass_curve.tsv", {1, 3}];
store["mass_curve", ListLogLinearPlot[massCurve, Joined -> True,
 PlotStyle -> {Black, Thick}, Frame -> True,
 FrameLabel -> {"Central rest-mass density (geometric units)",
  "Gravitational mass (geometric units)"},
 PlotLegends -> {"Mass of static pair-fluid spheres"},
 PlotRange -> All, ImageSize -> 440]];

soundData = Rest[Import["sol/results/sound_values.tsv", "TSV"]];
speeds = Cases[soundData, {name_String, value_} /;
  StringStartsQ[name, "phase_speed_q_"] :>
  {ToExpression[StringDrop[name, StringLength["phase_speed_q_"]]], value}];
predicted = First[Cases[soundData, {"sound_speed_predicted", v_} :> v]];
If[Length[speeds] < 3, Print["Missing sound branch points"]; Exit[1]];
branchPoints = ({#[[1]], #[[1]] #[[2]]} &) /@ speeds;
predictedLine = Table[{q, predicted q}, {q, 0, 1.05 Max[speeds[[All, 1]]], 0.001}];
store["sound_branch", ListLinePlot[{predictedLine, branchPoints},
 Joined -> {True, False}, PlotMarkers -> {None, {Automatic, 11}},
 PlotStyle -> {{GrayLevel[0.45], Dashed}, Black},
 Frame -> True, FrameLabel -> {"Total pair momentum / cutoff",
  "Branch frequency (cutoff squared / fermion mass)"},
 PlotLegends -> {"Leading projected-action slope", "Measured Goldstone branch"},
 PlotRange -> All, ImageSize -> 440]];

radial = Association[Rule @@@ Rest[Import["sol/results/radial_values.tsv", "TSV"]]];
store["radial_modes", ListPlot[{
  {{0.2, radial["fundamental_low"]}, {radial["critical_density"], 0}, {0.45, radial["fundamental_high"]}},
  {{0.2, radial["overtone_low"]}, {0.45, radial["overtone_high"]}}},
 Frame -> True, FrameLabel -> {"Central rest-mass density (geometric units)",
  "Exterior-time squared frequency"},
 GridLines -> {None, {0}}, PlotMarkers -> Automatic,
 PlotLegends -> {"Fundamental and zero-mode test", "First overtone"},
 PlotRange -> All, ImageSize -> 440]];

intervals = curve["sol/results/pair_frequency_values.tsv", {1, 2, 3}];
store["pair_frequency_bounds", ListPlot[{intervals[[All, {1, 2}]], intervals[[All, {1, 3}]]},
 Frame -> True, FrameLabel -> {"Scaled temperature", "Leading even-singlet eigenvalue"},
 GridLines -> {None, {1}}, PlotMarkers -> Automatic, PlotRange -> All,
 PlotLegends -> {"Finite core lower bound", "Infinite-frequency upper bound"},
 Epilog -> {Gray, (Line[{{#[[1]], #[[2]]}, {#[[1]], #[[3]]}}] & /@ intervals)},
 ImageSize -> 440]];

pop = Association[Rule @@@ Rest[Import["sol/results/relic_population_values.tsv", "TSV"]]];
popPoints = {{1, pop["mean_density_over_onset"]}, {2, pop["halo_density_over_onset"]},
 {3, pop["halo_pair_tc_over_temperature"]}};
store["relic_dilution", ListLogPlot[popPoints, Frame -> True, PlotMarkers -> Automatic,
 FrameLabel -> {"Conditional density and temperature tests", "Computed ratio"},
 FrameTicks -> {{Automatic, None}, {{{1, "Mean / onset"}, {2, "Halo / onset"},
   {3, "Bose Tc / halo T"}}, None}},
 PlotRange -> {{0.7, 3.3}, All}, ImageSize -> 440]];
Exit[0];
