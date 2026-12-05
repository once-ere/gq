#!/usr/bin/env python3
"""
manuscript_submission.py -- PROJECT gq, item [8]: the folder of the files that the
author uploads to the journal for the manuscript "Toward Quantum Gravity".

WHY
    The journal wants one LaTeX file and the figure files next to it, with simple
    names.  In the repository the figures lie in the folder figures/ and the list of
    references is made by BibTeX.  This program makes a folder that is complete in
    itself:
        toward_quantum_gravity.tex   the manuscript, with the list of references put
                                     in (the content of the .bbl file) and with the
                                     figures called fig01.pdf, fig02.pdf, ...
        fig01.pdf ... fig11.pdf      the figures, in the order in which they appear.
    It also writes reports/manuscript/submission_files.tsv: each file of the folder,
    what it is made from, its size and its SHA-256 fingerprint; and the same table as
    submission_files.txt, without tab characters, for printing in a document.
    Nothing else is changed: the text, the equations and the numbers are those of
    manuscript/toward_quantum_gravity.tex.  The script build_manuscript.sh compiles
    the folder by itself afterwards and compares the number of pages.

    The program uploads nothing and contacts no server.  The author submits himself.

USE
    python3 code/python/manuscript_submission.py [FOLDER]
    (default FOLDER: manuscript/submission; standard library only; run after
     manuscript/toward_quantum_gravity.bbl has been made by build_manuscript.sh)
"""
from __future__ import annotations

import hashlib
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAME = "toward_quantum_gravity"
TEX = ROOT / "manuscript" / f"{NAME}.tex"
BBL = ROOT / "manuscript" / f"{NAME}.bbl"
GRAPHICS = re.compile(r"(\\includegraphics(?:\[[^\]]*\])?)\{(figures/[A-Za-z0-9_]+\.pdf)\}")
BIBLIOGRAPHY = "\\bibliography{" + NAME + "}"
TABLE = ROOT / "reports" / "manuscript" / "submission_files.tsv"


def main() -> int:
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "manuscript" / "submission"
    if not folder.is_absolute():
        folder = ROOT / folder
    for path in (TEX, BBL):
        if not path.exists():
            print(f"manuscript_submission: {path.relative_to(ROOT)} does not exist; run code/scripts/build_manuscript.sh",
                  file=sys.stderr)
            return 1
    text = TEX.read_text(encoding="utf-8")
    # the comment lines at the top describe how the file of the repository is made; the copy
    # for the journal gets one line instead
    lines = text.split("\n")
    while lines and lines[0].startswith("%"):
        lines.pop(0)
    text = "% Toward Quantum Gravity -- manuscript for Physical Review D (REVTeX 4.2).\n" + "\n".join(lines)

    folder.mkdir(parents=True, exist_ok=True)
    figures: list[tuple[str, str]] = []

    def rename(m: re.Match) -> str:
        source = m.group(2)
        if not (ROOT / source).exists():
            raise SystemExit(f"manuscript_submission: the figure {source} does not exist")
        target = f"fig{len(figures) + 1:02d}.pdf"
        figures.append((target, source))
        return f"{m.group(1)}{{{target}}}"

    text = GRAPHICS.sub(rename, text)
    if "\\includegraphics" in text and len(figures) != text.count("\\includegraphics"):
        print("manuscript_submission: a figure of the manuscript is not in the folder figures/", file=sys.stderr)
        return 1
    if text.count(BIBLIOGRAPHY) != 1:
        print(f"manuscript_submission: the line {BIBLIOGRAPHY} was not found exactly once", file=sys.stderr)
        return 1
    text = text.replace(BIBLIOGRAPHY, BBL.read_text(encoding="utf-8").rstrip("\n"))
    (folder / f"{NAME}.tex").write_text(text, encoding="utf-8")
    for target, source in figures:
        shutil.copyfile(ROOT / source, folder / target)
    print(f"manuscript_submission: wrote {folder.relative_to(ROOT)}/{NAME}.tex (list of references put in) "
          f"and {len(figures)} figures:")
    for target, source in figures:
        print(f"    {target}  <-  {source}")
    rows = [(f"{NAME}.tex", f"manuscript/{NAME}.tex, with the list of references of manuscript/{NAME}.bbl put in")]
    rows += [(target, f"{source} (Figure {n})") for n, (target, source) in enumerate(figures, start=1)]
    TABLE.parent.mkdir(parents=True, exist_ok=True)
    lines = []
    with TABLE.open("w", encoding="utf-8") as fh:
        fh.write("file of the folder\tmade from\tbytes\tsha256\n")
        for name, origin in rows:
            data = (folder / name).read_bytes()
            digest = hashlib.sha256(data).hexdigest()
            fh.write(f"{name}\t{origin}\t{len(data)}\t{digest}\n")
            lines.append(f"{name}\n    made from: {origin}\n    {len(data)} bytes, sha256 {digest}\n")
    TABLE.with_suffix(".txt").write_text("".join(lines), encoding="utf-8")
    print(f"manuscript_submission: table of the files: {TABLE.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
