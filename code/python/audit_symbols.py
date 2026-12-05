#!/usr/bin/env python3
"""
audit_symbols.py  --  PROJECT gq, symbol audit of the author's input files.

PURPOSE
    HARD RULE 8 of project gq says that the author's input files often use the
    SAME symbol for DIFFERENT objects.  This program finds, in every input file,
    every occurrence of each symbol that project gq uses, and records the line
    on which it stands, so that a person can decide what the symbol means in
    that file.  The decisions themselves (which object a symbol denotes in each
    file, and which unique symbol project gq gives that object) are written by
    hand in the MASTER provenance; this program only gathers the evidence.

INPUT  (plain text, made by the extraction step described in the MASTER
        provenance; these files are not committed because they contain text of
        copyrighted papers):
    build/text/<name>.txt     text of each PDF (pdftotext, or tesseract OCR
                              for the four scanned PDFs)
    build/nbtext/<name>.txt   text of the input, text and heading cells of
                              each Mathematica notebook (no output cells)

OUTPUT
    build/symbol_audit/occurrences.tsv   columns: file, symbol_key, line, context
    build/symbol_audit/counts.tsv        columns: file, symbol_key, count
    and, on standard output, one line per file listing the symbols it uses
    with their numbers of occurrences.

USE
    python3 code/python/audit_symbols.py
    (Python 3.10 or later, standard library only; run from the top folder of
     the repository.)

METHOD
    Each "symbol key" below names one written symbol, with the spellings under
    which it can appear in the extracted text: the Unicode character (as in
    the notebooks and in good PDF text), the Mathematica long name
    (\\[Lambda]), and the LaTeX command (\\Lambda).  Spellings are matched
    case-sensitively, because a capital and a small Greek letter are different
    symbols (Lambda and lambda must never be merged).  A spelling written as
    "word:<text>" is an English word, matched as a whole word and without
    regard to case.  Single Latin letters (e, g, A, ...) are far too common in
    ordinary text to be searched mechanically; they are audited by reading,
    as the MASTER provenance explains, and are not in this list.
"""

from __future__ import annotations

import csv
import re
import sys
from pathlib import Path

# ---------------------------------------------------------------------------
# The symbols of project gq that can collide with the input files.
# key -> list of spellings.  "word:<w>" = whole English word, any case;
# every other spelling is matched literally and case-sensitively.
# ---------------------------------------------------------------------------
SYMBOLS: dict[str, list[str]] = {
    "Lambda (capital)": ["\u039b", r"\[CapitalLambda]", r"\Lambda"],
    "lambda (small)":   ["\u03bb", r"\[Lambda]", r"\lambda"],
    "Delta (capital)":  ["\u0394", r"\[CapitalDelta]", r"\Delta"],
    "delta (small)":    ["\u03b4", r"\[Delta]", r"\delta"],
    "Gamma (capital)":  ["\u0393", r"\[CapitalGamma]", r"\Gamma"],
    "gamma (small)":    ["\u03b3", r"\[Gamma]", r"\gamma"],
    "omega (small)":    ["\u03c9", r"\[Omega]", r"\omega"],
    "Omega (capital)":  ["\u03a9", r"\[CapitalOmega]", r"\Omega"],
    "psi (small)":      ["\u03c8", r"\[Psi]", r"\psi"],
    "Psi (capital)":    ["\u03a8", r"\[CapitalPsi]", r"\Psi"],
    "phi (small)":      ["\u03c6", "\u03d5", r"\[Phi]", r"\phi", r"\varphi"],
    "Phi (capital)":    ["\u03a6", r"\[CapitalPhi]", r"\Phi"],
    "chi":              ["\u03c7", r"\[Chi]", r"\chi"],
    "sigma (small)":    ["\u03c3", r"\[Sigma]", r"\sigma"],
    "Sigma (capital)":  ["\u03a3", r"\[CapitalSigma]", r"\Sigma"],
    "eta":              ["\u03b7", r"\[Eta]", r"\eta"],
    "kappa":            ["\u03ba", r"\[Kappa]", r"\kappa"],
    "mu":               ["\u03bc", r"\[Mu]", r"\mu"],
    "tau":              ["\u03c4", r"\[Tau]", r"\tau"],
    "theta":            ["\u03b8", "\u03d1", r"\[Theta]", r"\theta", r"\vartheta"],
    "xi":               ["\u03be", r"\[Xi]", r"\xi"],
    "zeta":             ["\u03b6", r"\[Zeta]", r"\zeta"],
    "epsilon":          ["\u03b5", "\u03f5", r"\[Epsilon]", r"\epsilon", r"\varepsilon"],
    "rho":              ["\u03c1", r"\[Rho]", r"\rho"],
    "beta":             ["\u03b2", r"\[Beta]", r"\beta"],
    "alpha":            ["\u03b1", r"\[Alpha]", r"\alpha"],
    "nabla":            ["\u2207", r"\nabla"],
    "hbar":             ["\u210f", r"\hbar"],
    "Riemann/Ricci":    ["word:Riemann", "word:Ricci", "word:RiemannCD"],
    "tetrad":           ["word:vierbein", "word:tetrad", "word:coframe", "word:vielbein"],
    "torsion":          ["word:torsion"],
    "connection":       ["word:connexion", "word:connection"],
    "cosmological":     ["word:cosmological"],
    "spinor":           ["word:spinor", "word:spinors"],
    "isospin":          ["word:isospin", "word:isodoublet", "word:isovector"],
    "gauge":            ["word:gauge"],
}


def compile_patterns() -> dict[str, re.Pattern[str]]:
    """Turn each list of spellings into one regular expression."""
    out: dict[str, re.Pattern[str]] = {}
    for key, spellings in SYMBOLS.items():
        parts = []
        for s in spellings:
            if s.startswith("word:"):
                parts.append(r"(?i:\b" + re.escape(s[5:]) + r"\b)")
            else:
                parts.append(re.escape(s))
        out[key] = re.compile("|".join(parts))
    return out


def main() -> int:
    root = Path.cwd()
    sources = sorted((root / "build" / "text").glob("*.txt")) + sorted(
        p for p in (root / "build" / "nbtext").glob("*.txt") if not p.name.startswith("_"))
    if not sources:
        print("no extracted text found under build/; run the extraction step first", file=sys.stderr)
        return 1

    patterns = compile_patterns()
    outdir = root / "build" / "symbol_audit"
    outdir.mkdir(parents=True, exist_ok=True)

    counts: dict[tuple[str, str], int] = {}
    with open(outdir / "occurrences.tsv", "w", newline="", encoding="utf-8") as occ:
        w = csv.writer(occ, delimiter="\t")
        w.writerow(["file", "symbol_key", "line", "context"])
        for src in sources:
            label = f"{src.parent.name}/{src.name}"
            text = src.read_text(encoding="utf-8", errors="replace")
            for lineno, line in enumerate(text.splitlines(), start=1):
                for key, pat in patterns.items():
                    hits = pat.findall(line)
                    if hits:
                        counts[(label, key)] = counts.get((label, key), 0) + len(hits)
                        w.writerow([label, key, lineno, " ".join(line.split())[:200]])

    with open(outdir / "counts.tsv", "w", newline="", encoding="utf-8") as cf:
        w = csv.writer(cf, delimiter="\t")
        w.writerow(["file", "symbol_key", "count"])
        for (label, key), n in sorted(counts.items()):
            w.writerow([label, key, n])

    for src in sources:
        label = f"{src.parent.name}/{src.name}"
        used = [f"{k}={counts[(label, k)]}" for k in SYMBOLS if (label, k) in counts]
        print(f"{label}: " + ", ".join(used))
    return 0


if __name__ == "__main__":
    sys.exit(main())
