"""Write only the restart document rows into the repository's existing claims ledger."""

import csv
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "code/python"))

from claims_gate import COLUMNS, LEDGER, examined_text, sha16, spans_of


# Check outputs of the first restart stage (check ids SR-*), pinned at the
# revision that first held the verified records cited by those documents.
EVIDENCE_1 = "39150b2a9afd835a76e791f5e4d68a6d3b21c16e"
OUTPUT_1 = {
    "M": "model_wolfram", "G": "gravity_wolfram", "L": "lord_torsion_wolfram",
    "I": "independent_python", "P": "pairing_python", "R": "pairing_rust",
    "C": "condensation_python", "E": "effective_python", "W": "condensate_wolfram",
    "A": "axial_wolfram",
    "PA1": "effective_python", "PA2": "effective_python",
}
# Check outputs of the continuation stage (check ids SR2-*).
EVIDENCE_2 = "ba06d3b4471b69b1c99120698d08c2cae6cb64b8"
OUTPUT_2 = {
    "V": "relativistic_python", "X": "relativistic_wolfram",
    "S": "screening_python", "R": "screening_rust",
    "M": "modes_python", "W": "modes_wolfram",
    "G": "sourced_gravity_wolfram", "F": "sourced_gravity_python",
    "Q": "sound_python", "Y": "sound_wolfram",
    "T": "maxmass_python", "Z": "maxmass_wolfram",
    "N": "cusp_python", "O": "cusp_wolfram",
    "L": "lord_rest_wolfram", "P": "lord_rest_python",
    "D": "dynamic_python", "E": "dynamic_rust",
    "A": "relic_python", "B": "relic_wolfram",
    "J": "radial_python", "I": "radial_wolfram",
    "K": "pair_frequency_python", "Kr1": "pair_frequency_rust", "Kr2": "pair_frequency_rust",
    "U": "coupled_source_python", "H": "coupled_source_wolfram",
    "La1": "relic_population_python", "La2": "relic_population_python",
    "La3": "relic_population_python", "Ob1": "relic_population_wolfram",
    "Ob2": "relic_population_wolfram",
}

SCALARS_1 = "sol/results/scalars.tsv"
SCALARS_2 = "sol/results/scalars_continuation.tsv"


def num(printed, fmt, table, key):
    return f"num|{printed}|{fmt}|{table}|{key}|"


DOCS = {
    "sol/sol_restart_report.md": ("SRD-", "SR-", EVIDENCE_1, OUTPUT_1, {
        "GROUP": ("G1 G6", []), "HIGGS": ("M4 M5 M9", []),
        "CUST": ("M5 M6 M12", []), "DRESS": ("M7 M10 M11", []),
        "REST": ("M1 M2 M8 I5", []), "FORCE": ("M3 M1", []),
        "ANG": ("P6", []),
        "BIND": ("P1 P2 P5 P7 R1 R2 R4",
                 [num("0.01627", "%.5f", SCALARS_1, "binding")]),
        "ABLAT": ("P1 P2 P3 R1 R2 R3", []),
        "THERM": ("P4 P5 R3 R4",
                  [num("0.01893", "%.5f", SCALARS_1, "critical_temperature")]),
        "SADDLE": ("C1 C2 R5 W1", []),
        "EXC": ("C3 R5 W1 W2 E6",
                [num("0.0157", "%.4f", SCALARS_1, "minimum_sampled_gap"),
                 num("0.0330", "%.4f", SCALARS_1, "sampled_pair_breaking_threshold")]),
        "LOCAL": ("E1 E2 E3 E6 W2 W3 R6",
                  [num("1.779", "%.3f", SCALARS_1, "canonical_quartic")]),
        "ACTIONS": ("PA1 PA2 W4a W5a R7a", []),
        "EOS": ("E4 R6 W3", []),
        "SPLIT": ("A1 E5", []),
        "AXION": ("A2 A4",
                  [num("-0.99724", "%.5f", SCALARS_1, "w_today"),
                   num("0.70400", "%.5f", SCALARS_1, "scalar_fraction_today")]),
    }),
    "sol/sol_lord_study.md": ("SRD-", "SR-", EVIDENCE_1, OUTPUT_1, {
        "LFRAME": ("G1", []), "LCLIFF": ("G2 I1", []), "LSIGN": ("G3 I2", []),
        "LPROJ": ("G4 I3", []), "LPOT": ("G5 I4", []), "LHESS": ("L1 L3", []),
        "LBIANCHI": ("L2 I7", []), "LSPIN": ("L6 I8 G9", []),
        "LFRAMEOPS": ("L4 L5", []), "LFRW": ("G7", []), "LSTATIC": ("G8 I6", []),
        "L450": ("2:L7 P50", []),
        "L416": ("2:L8 L9 L9b L10 P16", []),
        "LCOUP": ("2:U1 H1s", []),
        "LFLUID": ("2:U2 H2s", []),
        "LFREE": ("2:U3", []),
    }),
    "sol/sol_continuation_report.md": ("SRD2-", "SR2-", EVIDENCE_2, OUTPUT_2, {
        "REL": ("V1 V2 V3 V4 V5 V6 X1 X2 X3",
                [num(r"2.2\times10^{-12}", "sci1", SCALARS_2, "relativistic_bound")]),
        "SCRFORM": ("S1 S5", []),
        "SCRTC": ("S2 S4 R1 R3",
                  [num("0.00809", "%.5f", SCALARS_2, "screened_tc"),
                   num("0.0189", "%.4f", SCALARS_1, "critical_temperature")]),
        "SCRORD": ("S3 R2",
                   [num("0.3591", "%.4f", SCALARS_2, "screened_margin")]),
        "GOLD": ("M1 M2 W4", []),
        "NOMODE": ("M3 W5",
                   ["par|0.9975|upper endpoint of the frequency scan window"]),
        "DECOUP": ("M4 W6",
                   [num("0.0320", "%.4f", SCALARS_2, "decoupled_crossing"),
                    num("0.0330", "%.4f", SCALARS_2, "pair_breaking_threshold")]),
        "FLRW": ("G1 G2 F1", []),
        "EOSW": ("G3", []),
        "SPHERE": ("G4 F2",
                   [num("1.2530", "%.4f", SCALARS_2, "weak_sphere_radius")]),
        "STRONG": ("G5 F3",
                   [num("1.2198", "%.4f", SCALARS_2, "strong_sphere_radius")]),
        "SOUND": ("Q1 Q5 Q--0.00406651-0.002 Q--0.00406651-0.004 Q--0.00406651-0.008 "
                  "Q2 Q3 Y1 Y2 Y3",
                  [num("0.0619", "%.4f", SCALARS_2, "sound_speed"),
                   num("0.0638", "%.4f", SCALARS_2, "sound_predicted"),
                   num("0.0296", "%.4f", SCALARS_2, "sound_relative_difference")]),
        "SOUNDTREND": ("Q--0.00650642-0.002 Q--0.00650642-0.004 Q4",
                       [num("0.016", "%.3f", SCALARS_2, "dilute_relative_difference")]),
        "MAXMASS": ("T1 T2 T3 T4 Z1 Z2",
                    [num("0.1637", "%.4f", SCALARS_2, "peak_mass"),
                     num("0.3182", "%.4f", SCALARS_2, "peak_central_density"),
                     num("0.4289", "%.4f", SCALARS_2, "peak_compactness")]),
        "CUSP": ("N1 N2 N3 O1 O2", []),
        "RADIAL": ("J1 J2 J3 Ir1 Ir2",
                   [num("0.31824", "%.5f", "sol/results/radial_values.tsv", "critical_density")]),
        "DYN": ("D1 D2 D3 D4 D5 E1d E2d E3d",
                [num("1.0417", "%.4f", "sol/results/dynamic_values.tsv",
                     "first_matsubara_eigenvalue"),
                 num("0.0417", "%.4f", "sol/results/dynamic_values.tsv",
                     "dynamic_sensitivity")]),
        "FREQUENCY": ("K1 K2 K3 Kr1 Kr2",
                      ["num|0.011|%.3f|sol/results/pair_frequency_values.tsv|0.011|temperature",
                       "num|0.0135|%.4f|sol/results/pair_frequency_values.tsv|0.0135|temperature"]),
        "RELIC": ("A1r A2r A3r B1r B2r",
                  [num("4.72", "%.3g", "sol/results/relic_values.tsv",
                       "viable_mass_gev")]),
        "POPULATION": ("La1 La2 La3 Ob1 Ob2", []),
    }),
}


def checked_evidence(short, check_prefix, evidence, output_map):
    name = ("axial_python" if (check_prefix, short) == ("SR-", "A4")
            else output_map.get(short, output_map[short[0]]))
    path = f"sol/results/{name}.tsv"
    full_id = check_prefix + short
    contents = subprocess.check_output(["git", "show", f"{evidence}:{path}"], text=True)
    row, = [line.split("\t", 2) for line in contents.splitlines()
            if line.startswith(full_id + "\t")]
    if row[1] != "verified":
        raise ValueError(f"{path} {full_id} is not verified at {evidence}")
    return f"chk|{full_id}|{path}", f"{full_id}: {row[2]}"


def main():
    if ROOT != Path.cwd():
        raise SystemExit("Run this command from the restart worktree root")
    lines = LEDGER.read_text(encoding="utf-8").splitlines(keepends=True)
    if not lines or lines[0].strip().split("\t") != COLUMNS:
        raise ValueError("Unexpected claims ledger header")
    preserved = [line for line in lines[1:] if line.split("\t", 2)[1] not in DOCS]
    known = {line.split("\t", 1)[0] for line in preserved}
    pending = []
    for document, (claim_prefix, check_prefix, evidence, output_map, mapping) in DOCS.items():
        text, where = examined_text(Path(document).read_text().split("\n"))
        claims = [span for span in spans_of(text, where, document) if span["kind"] == "c"]
        if {span["id"] for span in claims} != {claim_prefix + key for key in mapping}:
            raise ValueError(f"Claim map does not match {document}")
        for span in claims:
            identifier = span["id"]
            if identifier in known:
                raise ValueError(f"Duplicate claim: {identifier}")
            known.add(identifier)
            ids, extras = mapping[identifier.removeprefix(claim_prefix)]
            # Each ledger row has one evidence revision for all its check IDs.
            if ids.startswith("2:"):
                ids = ids[2:]
                check_set = ("SR2-", EVIDENCE_2, OUTPUT_2)
            elif identifier in {"SRD-AXION", "SRD-ACTIONS"}:
                check_set = (check_prefix, EVIDENCE_2, output_map)
            else:
                check_set = (check_prefix, evidence, output_map)
            keys, details = zip(*(checked_evidence(short, *check_set)
                                  for short in ids.split()))
            pending.append((identifier, document, "COMPUTED",
                            " ;; ".join([*keys, *extras]), check_set[1],
                            sha16(span["text"]), span["text"], " / ".join(details)))
    with LEDGER.open("w", encoding="utf-8", newline="") as stream:
        stream.writelines([lines[0], *preserved])
        if preserved and not preserved[-1].endswith("\n"):
            stream.write("\n")
        csv.writer(stream, delimiter="\t", quoting=csv.QUOTE_NONE,
                   lineterminator="\n").writerows(pending)
    print(f"Wrote {len(pending)} restart rows; preserved {len(preserved)} existing ledger rows")


if __name__ == "__main__":
    main()
