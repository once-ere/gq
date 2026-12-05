#!/usr/bin/env python3
"""
manuscript_symbols.py -- PROJECT gq, item [8] and rule 8: list every letter of the
mathematics of the manuscript "Toward Quantum Gravity" with all its decorations.

WHY
    Rule 8 of the project: no symbol may stand for two different objects.  A person
    cannot find every such place by reading 37 pages; but a program can list, for each
    letter, every form in which the manuscript uses it (the letter with its font, its
    accents and its subscripts and superscripts) and how often.  A person then reads
    that list letter by letter: a letter whose forms belong to two different objects is
    a collision.  The list made by this program is the evidence for the paragraph
    "collisions found and removed in version 7" of the MASTER provenance.

WHAT IT DOES
    1. reads manuscript/toward_quantum_gravity.tex, removes the comments, and replaces
       the macros of the preamble by their definitions;
    2. collects the mathematics: the displayed equations and the text between $ signs;
       roman words inside the mathematics (\\mathrm{...}, \\text{...}, \\operatorname{...})
       are labels, not symbols, and are written @ in the forms;
    3. lists (a) every Greek letter, (b) every single letter in a special font (bold,
       sans-serif, calligraphic, fraktur, blackboard), (c) every single italic Latin
       letter that is not inside a subscript or superscript, each with the accents in
       front of it (bar, hat, tilde, dot, vec, delta) and the subscripts, superscripts
       and primes behind it;
    4. writes reports/manuscript/symbols_used.tsv with the columns
           kind, letter, form, count
       sorted by kind and letter, and prints a summary.

WHAT IT DOES NOT DO
    It does not decide what is a collision; that needs the meaning of each form, which
    only a reader of the text knows.  It also does not see the letters inside the
    figures (they were read on the figures themselves).

USE
    python3 code/python/manuscript_symbols.py
    (standard library only; run from any folder, after manuscript_make.py)
"""
from __future__ import annotations

import collections
import csv
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TEX = ROOT / "manuscript" / "toward_quantum_gravity.tex"
OUT = ROOT / "reports" / "manuscript" / "symbols_used.tsv"

GREEK = ("alpha beta gamma delta epsilon varepsilon zeta eta theta vartheta iota kappa lambda mu nu xi pi varpi rho "
         "varrho sigma varsigma tau upsilon phi varphi chi psi omega Gamma Delta Theta Lambda Xi Pi Sigma Upsilon Phi "
         "Psi Omega ell").split()
FONTS = ("mathbf", "mathsf", "mathcal", "mathfrak", "mathbb")
ACCENTS = r"(\\(?:bar|hat|tilde|dot|ddot|vec|delta|partial)\s*\{?\s*)+$"


def decoration(s: str, i: int) -> str:
    """The primes, subscripts and superscripts that follow position i."""
    out = ""
    while i < len(s) and s[i] in "_^'":
        if s[i] == "'":
            out += "'"
            i += 1
            continue
        out += s[i]
        i += 1
        if i < len(s) and s[i] == "{":
            depth, j = 0, i
            while True:
                if s[j] == "{":
                    depth += 1
                elif s[j] == "}":
                    depth -= 1
                    if depth == 0:
                        break
                j += 1
            out += s[i: j + 1]
            i = j + 1
        elif i < len(s) and s[i] == "\\":
            m = re.match(r"\\[A-Za-z]+", s[i:])
            out += m.group(0)
            i += len(m.group(0))
        elif i < len(s):
            out += s[i]
            i += 1
    return out


def mathematics() -> str:
    """All the mathematics of the manuscript, as one string."""
    tex = "\n".join(l for l in TEX.read_text(encoding="utf-8").split("\n") if not l.lstrip().startswith("%"))
    tex = re.sub(r"(?<!\\)%.*", "", tex)
    preamble, body = tex.split("\\begin{document}")
    macros = dict(re.findall(r"\\newcommand\{\\([A-Za-z]+)\}\{(.*)\}\s*$", preamble, flags=re.M))
    pattern = re.compile(r"\\(" + "|".join(sorted(macros, key=len, reverse=True)) + r")(?![A-Za-z])")
    for _ in range(8):
        body = pattern.sub(lambda m: macros[m.group(1)], body)
    pieces = [m.group(1) for m in re.finditer(r"\\begin\{equation\}(.*?)\\end\{equation\}", body, flags=re.S)]
    rest = re.sub(r"\\begin\{equation\}.*?\\end\{equation\}", " ", body, flags=re.S)
    pieces += rest.split("$")[1::2]
    text = "  ;;  ".join(pieces)
    text = re.sub(r"\\label\{[^}]*\}", "", text)
    text = re.sub(r"\\(?:mathrm|text|operatorname)\{[^{}]*\}", "@", text)
    text = re.sub(r"\\(?:begin|end)\{[a-z*]*\}", " ", text)
    return text


def survey(text: str) -> dict[tuple[str, str], collections.Counter]:
    forms: dict[tuple[str, str], collections.Counter] = collections.defaultdict(collections.Counter)
    # (a) Greek letters
    for name in GREEK:
        for m in re.finditer(r"\\" + name + r"(?![A-Za-z])", text):
            before = text[max(0, m.start() - 24): m.start()]
            acc = re.search(ACCENTS, before)
            font = re.search(r"\\(mathsf|mathbf|mathcal)\{$", before)
            prefix = (acc.group(0) if acc else "") + (font.group(0) if font else "")
            forms[("Greek", name)][prefix + "\\" + name + decoration(text, m.end())] += 1
    # (b) single letters in a special font
    for m in re.finditer(r"\\(" + "|".join(FONTS) + r")\{([A-Za-z])\}", text):
        before = text[max(0, m.start() - 24): m.start()]
        acc = re.search(ACCENTS, before)
        forms[(m.group(1), m.group(2))][(acc.group(0) if acc else "") + "\\" + m.group(1) + "{" + m.group(2) + "}"
                                        + decoration(text, m.end())] += 1
    # (c) single italic letters outside subscripts and superscripts
    plain = re.sub(r"\\(" + "|".join(FONTS) + r")\{[A-Za-z]+\}", "#", text)
    for m in re.finditer(r"(?<![A-Za-z\\])([A-Za-z])(?![A-Za-z])", plain):
        i = m.start()
        before = plain[max(0, i - 28): i]
        if re.search(r"[_^]\{[^{}]*$", before) or (before and before[-1] in "_^"):
            continue
        acc = re.search(ACCENTS, before)
        forms[("italic", m.group(1))][(acc.group(0) if acc else "") + m.group(1) + decoration(plain, m.end())] += 1
    return forms


def main() -> int:
    if not TEX.exists():
        print(f"manuscript_symbols: {TEX.relative_to(ROOT)} does not exist; run manuscript_make.py first", file=sys.stderr)
        return 1
    forms = survey(mathematics())
    OUT.parent.mkdir(parents=True, exist_ok=True)
    rows = 0
    with OUT.open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, delimiter="\t", lineterminator="\n")
        w.writerow(["kind", "letter", "form", "count"])
        for (kind, letter) in sorted(forms):
            for form, count in sorted(forms[(kind, letter)].items(), key=lambda kv: (-kv[1], kv[0])):
                w.writerow([kind, letter, re.sub(r"\s+", " ", form), count])
                rows += 1
    kinds = collections.Counter(kind for kind, _ in forms)
    print(f"manuscript_symbols: {len(forms)} letters in {rows} forms: "
          + ", ".join(f"{kinds[k]} {k}" for k in sorted(kinds)))
    print(f"manuscript_symbols: table: {OUT.relative_to(ROOT)}")
    for (kind, letter) in sorted(forms):
        print(f"{kind:9s} {letter:11s} " + " | ".join(f"{re.sub(r'[ ]+', ' ', f)} ({c})"
              for f, c in forms[(kind, letter)].most_common(8))[:150])
    return 0


if __name__ == "__main__":
    sys.exit(main())
