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
Exit[0];
