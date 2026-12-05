"""Write only the restart document rows into the repository's existing claims ledger."""

import csv
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "code/python"))

from claims_gate import COLUMNS, LEDGER, examined_text, sha16, spans_of


EVIDENCE = "39150b2a9afd835a76e791f5e4d68a6d3b21c16e"
OUTPUT = {
    "M": "model_wolfram", "G": "gravity_wolfram", "L": "lord_torsion_wolfram", "I": "independent_python",
    "P": "pairing_python", "R": "pairing_rust", "C": "condensation_python",
    "E": "effective_python", "W": "condensate_wolfram",
    "A": "axial_wolfram",
}
DOCS = {
    "sol/sol_restart_report.md": {
        "GROUP": ("G1 G6", ()), "HIGGS": ("M4 M5 M9", ()),
        "CUST": ("M5 M6 M12", ()), "DRESS": ("M7 M10 M11", ()),
        "REST": ("M1 M2 M8 I5", ()), "FORCE": ("M3 M1", ()),
        "ANG": ("P6", ()), "BIND": ("P1 P2 P5 P7 R1 R2 R4", (("binding", "0.01627", "%.5f"),)),
        "ABLAT": ("P1 P2 P3 R1 R2 R3", ()),
        "THERM": ("P4 P5 R3 R4", (("critical_temperature", "0.01893", "%.5f"),)),
        "SADDLE": ("C1 C2 R5 W1", ()),
        "EXC": ("C3 R5 W1 W2 E6", (
            ("minimum_sampled_gap", "0.0157", "%.4f"),
            ("sampled_pair_breaking_threshold", "0.0330", "%.4f"),
        )),
        "LOCAL": ("E1 E2 E3 E6 W2 W3 R6", (("canonical_quartic", "1.779", "%.3f"),)),
        "EOS": ("E4 R6 W3", ()),
        "SPLIT": ("A1 E5", ()),
        "AXION": ("A2 A4", (
            ("w_today", "-0.99724", "%.5f"),
            ("scalar_fraction_today", "0.70400", "%.5f"),
        )),
    },
    "sol/sol_lord_study.md": {
        "LFRAME": ("G1", ()), "LCLIFF": ("G2 I1", ()), "LSIGN": ("G3 I2", ()),
        "LPROJ": ("G4 I3", ()), "LPOT": ("G5 I4", ()), "LHESS": ("L1 L3", ()),
        "LBIANCHI": ("L2 I7", ()), "LSPIN": ("L6 I8 G9", ()), "LFRAMEOPS": ("L4 L5", ()),
        "LFRW": ("G7", ()), "LSTATIC": ("G8 I6", ()),
    },
}


def checked_evidence(short):
    name = "axial_python" if short == "A4" else OUTPUT[short[0]]
    path = f"sol/results/{name}.tsv"
    full_id = "SR-" + short
    contents = subprocess.check_output(["git", "show", f"{EVIDENCE}:{path}"], text=True)
    row, = [line.split("\t", 2) for line in contents.splitlines() if line.startswith(full_id + "\t")]
    if row[1] != "verified":
        raise ValueError(f"{path} {full_id} is not verified at {EVIDENCE}")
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
    for document, mapping in DOCS.items():
        text, where = examined_text(Path(document).read_text().split("\n"))
        claims = [span for span in spans_of(text, where, document) if span["kind"] == "c"]
        if {span["id"] for span in claims} != {"SRD-" + key for key in mapping}:
            raise ValueError(f"Claim map does not match {document}")
        for span in claims:
            identifier = span["id"]
            if identifier in known:
                raise ValueError(f"Duplicate claim: {identifier}")
            known.add(identifier)
            ids, numbers = mapping[identifier.removeprefix("SRD-")]
            keys, details = zip(*(checked_evidence(short) for short in ids.split()))
            numeric = [f"num|{printed}|{fmt}|sol/results/scalars.tsv|{key}|" for key, printed, fmt in numbers]
            pending.append((identifier, document, "COMPUTED", " ;; ".join([*keys, *numeric]), EVIDENCE,
                            sha16(span["text"]), span["text"], " / ".join(details)))
    with LEDGER.open("w", encoding="utf-8", newline="") as stream:
        stream.writelines([lines[0], *preserved])
        if preserved and not preserved[-1].endswith("\n"):
            stream.write("\n")
        csv.writer(stream, delimiter="\t", quoting=csv.QUOTE_NONE, lineterminator="\n").writerows(pending)
    print(f"Wrote {len(pending)} restart rows; preserved {len(preserved)} existing ledger rows")


if __name__ == "__main__":
    main()
