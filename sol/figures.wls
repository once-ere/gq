If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];

curve[path_, columns_] := Module[{data = Rest[Import[path, "TSV"]]},
 If[!MatrixQ[data, NumericQ], Print["Invalid numeric plot data: ", path]; Exit[1]];
 data[[All, columns]]];
store[name_, plot_] := If[Export["sol/figures/" <> name <> ".pdf", plot] === $Failed, Exit[1]];
gap = curve["sol/results/condensate_curve.tsv", {1, 2}];
qp = curve["sol/results/condensate_curve.tsv", {1, 3}];
store["quasiparticle_spectrum", ListLinePlot[{gap, qp}, PlotStyle -> {{Black, Thick}, {Black, Dashed}},
 Frame -> True, FrameLabel -> {"Relative momentum / cutoff", "Energy / (cutoff squared / fermion mass)"},
 PlotLegends -> {"Stationary pair field", "Two-quasiparticle energy"}, PlotRange -> All, ImageSize -> 440]];
state = curve["sol/results/axial_curve.tsv", {1, 2}];
baseline = ({#[[1]], -1} &) /@ state;
store["scalar_expansion", ListLinePlot[{state, baseline}, PlotStyle -> {{Black, Thick}, {GrayLevel[0.4], Dashed}},
 Frame -> True, FrameLabel -> {"Scale factor (unit today)", "Scalar pressure / energy density"},
 PlotLegends -> {"Scalar benchmark", "Vacuum reference"}, PlotRange -> All, ImageSize -> 440]];
quartics = Table[({#[[1]], 10^6 (#[[2]] - 1)} &) /@
  curve["sol/results/projected_actions.tsv", {1, method}], {method, 2, 4}];
store["projected_actions", ListLogLinearPlot[quartics, Joined -> True, PlotMarkers -> Automatic,
 Frame -> True, FrameLabel -> {"Canonical pair density", "Deviation from leading quartic (parts per million)"},
 PlotLegends -> {"HS loop", "CJT anomalous density", "KS orbitals"},
 PlotRange -> All, ImageSize -> 440]];
Exit[0];
