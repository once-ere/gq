#!/usr/bin/env python3
"""
manuscript_make.py -- PROJECT gq, item [8]: make the LaTeX file of the manuscript
"Toward Quantum Gravity" from its source parts, putting in every number.

WHAT IT DOES
    1. reads the source parts manuscript/src/part*.tex in the order of their names;
    2. replaces every line  \\gqtable{NAME}  by the rows of that table (registry
       TABLES of manuscript_numbers.py), and every  \\gqnum{ALIAS}{FORMAT}  by the
       number that the registry of manuscript_numbers.py reads from a result table
       of the repository;
    3. AUDITS the source parts: outside the placeholders no decimal number may be
       typed by hand (equation numbers of the paper of Lord such as [4.13], widths
       of table columns and the names of files are not numbers of the text).  If the
       audit finds one, nothing is written and the program ends with an error;
    4. writes manuscript/toward_quantum_gravity.tex, a single file in the form that
       the journal asks for;
    5. writes reports/manuscript/numbers_used.tsv: every number of the manuscript,
       in the order in which it appears, with its alias, its format, the text that
       was put in, the unrounded value, and the place it comes from; and the same
       table as reports/manuscript/numbers_used.txt, with " | " between the columns
       instead of tab characters, for printing in a document.

USE
    python3 code/python/manuscript_make.py
    (standard library only; run from the top folder of the repository, after
     code/scripts/run_all.sh; the script code/scripts/build_manuscript.sh runs it
     and then compiles the file)
"""
from __future__ import annotations

import csv
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import manuscript_numbers as reg  # noqa: E402  (the registry of the numbers)

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "manuscript" / "src"
OUT = ROOT / "manuscript" / "toward_quantum_gravity.tex"
USED = ROOT / "reports" / "manuscript" / "numbers_used.tsv"
USED_TXT = ROOT / "reports" / "manuscript" / "numbers_used.txt"
HEAD = ["number", "source part", "alias", "format", "text in the manuscript", "value", "where it comes from"]

NUM = re.compile(r"\\gqnum\{([A-Za-z]+)\}\{(\+?a?[a-z][0-9]+)\}")
TAB = re.compile(r"^[ \t]*\\gqtable\{([A-Za-z]+)\}[ \t]*$", re.M)

HEADER = (
    "% Toward Quantum Gravity -- manuscript for Physical Review D (REVTeX 4.2).\n"
    "% This file is made by a program from its source parts; every number in it is\n"
    "% read by that program from the output of a program.  To change the text, change\n"
    "% a source part and make the file again.\n"
)


def strip_leading_comments(text: str) -> str:
    """Remove the block of comment lines at the top of a source part."""
    lines = text.split("\n")
    i = 0
    while i < len(lines) and (lines[i].startswith("%") or not lines[i].strip()):
        i += 1
    return "\n".join(lines[i:])


def without_comments(line: str) -> str:
    """The part of a line before an unescaped per-cent sign."""
    m = re.search(r"(?<!\\)%", line)
    return line[: m.start()] if m else line


# things that look like decimal numbers and are not numbers of the text
NOT_NUMBERS = [
    re.compile(r"\\gqnum\{[A-Za-z]+\}\{[^}]*\}"),
    re.compile(r"\\gqtable\{[A-Za-z]+\}"),
    re.compile(r"\\includegraphics(\[[^\]]*\])?\{[^}]*\}"),
    re.compile(r"\\(label|ref|eqref|cite|bibliography)\{[^}]*\}"),
    re.compile(r"[0-9]+\.[0-9]+\\(textwidth|columnwidth)"),
    re.compile(r"\[[0-9]\.[0-9]+a?\]"),            # an equation number of the paper of Lord: [4.13]
    re.compile(r"Eq\.~\([0-9]\.[0-9]+\)"),         # the same in the form Eq. (1.8)
    re.compile(r"revtex4-2"),
]
DECIMAL = re.compile(r"[0-9]+\.[0-9]+")


def audit(name: str, text: str) -> list[str]:
    """The decimal numbers typed by hand in a source part (there must be none)."""
    found = []
    for lineno, line in enumerate(text.split("\n"), start=1):
        body = without_comments(line)
        for pattern in NOT_NUMBERS:
            body = pattern.sub(" ", body)
        for m in DECIMAL.finditer(body):
            found.append(f"{name}:{lineno}: the decimal number {m.group(0)} is typed by hand: {line.strip()[:90]}")
    return found


def main() -> int:
    parts = sorted(SRC.glob("part*.tex"))
    if not parts:
        print("manuscript_make: no source parts in manuscript/src", file=sys.stderr)
        return 1
    problems: list[str] = []
    pieces: list[str] = []
    used: list[list[str]] = []
    for part in parts:
        text = part.read_text(encoding="utf-8")
        problems += audit(part.name, text)
        text = strip_leading_comments(text)

        def table(m: re.Match) -> str:
            name = m.group(1)
            if name not in reg.TABLES:
                problems.append(f"{part.name}: unknown table {name}")
                return m.group(0)
            return "\n".join(reg.TABLES[name])

        text = TAB.sub(table, text)

        def number(m: re.Match) -> str:
            alias, code = m.group(1), m.group(2)
            if alias not in reg.REGISTRY:
                problems.append(f"{part.name}: unknown alias {alias}")
                return m.group(0)
            raw = reg.value(alias)
            shown = reg.fmt(raw, code)
            used.append([str(len(used) + 1), part.name, alias, code, shown, f"{raw:.12e}", reg.where(alias)])
            return shown

        text = NUM.sub(number, text)
        if "\\gqnum" in text or "\\gqtable" in text:
            for lineno, line in enumerate(text.split("\n"), start=1):
                if "\\gqnum" in line or "\\gqtable" in line:
                    problems.append(f"{part.name}: a placeholder that could not be read near: {line.strip()[:100]}")
        pieces.append(text.rstrip("\n") + "\n")
    if problems:
        for p in problems:
            print("manuscript_make: " + p, file=sys.stderr)
        print(f"manuscript_make: {len(problems)} problem(s); nothing was written", file=sys.stderr)
        return 1
    OUT.write_text(HEADER + "\n".join(pieces), encoding="utf-8")
    USED.parent.mkdir(parents=True, exist_ok=True)
    with USED.open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, delimiter="\t", lineterminator="\n")
        w.writerow(HEAD)
        w.writerows(used)
    USED_TXT.write_text("\n".join(" | ".join(row) for row in [HEAD] + used) + "\n", encoding="utf-8")
    aliases = {u[2] for u in used}
    print(f"manuscript_make: wrote {OUT.relative_to(ROOT)} from {len(parts)} source parts")
    print(f"manuscript_make: {len(used)} numbers put in ({len(aliases)} different aliases); no decimal number is typed by hand")
    print(f"manuscript_make: table of the numbers: {USED.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
