If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
 Print["Unexpected kernel: ", $InstallationDirectory]; Exit[4]];
Print["kernel\t", $InstallationDirectory];
Print["id\tverdict\tdetail"];
check[id_, result_, detail_] := If[TrueQ[result],
 Print[id, "\tverified\t", detail], Print[id, "\tFAILED\t", detail]; Exit[1]];
values[path_] := Association[Rule @@@ Rest[Import["sol/results/" <> path <> ".tsv", "TSV"]]];
mass = Rationalize[values["relic_values"]["viable_mass_gev"], 0];
binding = Rationalize[values["scalars"]["binding"], 0];
cut = mass/10^6;
pair = 2 mass - binding cut^2/mass;
zeugon = 8 cut;
required = Sqrt[((pair + zeugon)/2)^2 - mass^2]/cut;
check["SR2-Ob1", required > 2000 && 2 Sqrt[mass^2 + cut^2] < pair + zeugon,
 StringJoin["Exact threshold: the regulated states cannot emit one real zeugon in ",
  "association, required relative momentum/cutoff ", ToString[N[required], InputForm]]];

hbc = 1973269804/10^23;
benchmark = (4/(6 Pi^2)) (cut/(10 hbc))^3;
massDensity = {12/100 10537/10^9, 3/10};
relativeDensity = massDensity/(mass benchmark);
thermal = pair 10^-6/3;
critical = (2 Pi/pair) ((Last[massDensity] hbc^3/pair)/Zeta[3/2])^(2/3);
relativeTemperature = critical/thermal;
reference = values["relic_population_values"];
names = {"min_zeugon_association_p_over_cutoff", "mean_density_over_onset",
 "halo_density_over_onset", "halo_pair_tc_over_temperature"};
delta = Max[Abs[N[Join[{required}, relativeDensity, {relativeTemperature}]]/Lookup[reference, names] - 1]];
check["SR2-Ob2", Last[relativeDensity] < 10^-20 && relativeTemperature < 10^-19 && delta < 10^-8,
 StringJoin["Both density ratios and the ideal-pair temperature ratio pass the conditional ",
  "dilution tests; Python and Wolfram values agree to ", ToString[delta, InputForm], " relative"]];
Exit[0];
