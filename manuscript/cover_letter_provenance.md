# Provenance of the cover letter for the manuscript "Toward Quantum Gravity"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 6

## 0. What this file is

This is the provenance file of one document of PROJECT gq: the draft of the cover letter that goes with the manuscript
"Toward Quantum Gravity" to the journal Physical Review D. Its three versions are the files
`manuscript/cover_letter.md`, `manuscript/cover_letter.tex` and `manuscript/cover_letter.pdf`. A *provenance file* is
the record of how a document came to be: who wrote it, when, from which inputs and with which tools; where each of its
statements comes from; the source code of every program it relies on, with the output; and what went wrong on the way.
This file is complete in itself and uses no mathematical symbols.

## 1. The document

| item | value |
|:--|:--|
| title | Cover letter for the manuscript "Toward Quantum Gravity" |
| what it is | a draft of a letter to the editors of Physical Review D, with a list of the sentences that only the author can confirm and a note on where its three numbers come from |
| what it answers | the part of item [8] of the task of PROJECT gq that asks for a cover letter in Markdown, LaTeX and PDF |
| version described here | version 6, of 5 December 2026 (version 6 changes nothing in the letter itself: the line of the build that Section 3 of the letter file quotes now says 63 references, because eleven references were added to the manuscript; version 5 adds a clause to the third of the five results and changes three numbers; version 4 had changed that result and three numbers; version 3 had changed it and two numbers; see Section 8 of this file) |
| who signs and sends the letter | the author of the manuscript, Patrick Lee Nash, Ph.D., after he has completed and changed it. The assistant sends nothing |
| writer of the draft | the assistant of PROJECT gq, an artificial-intelligence model (Claude, made by Anthropic), working on the author's computer at his request |
| how the three versions are made | the Markdown file is written by hand; the LaTeX file is made from it by the program `md2tex.py` of the project; the PDF file is made from the LaTeX file by pdfLaTeX, run by `latexmk` |

The files of the document, as they were when this provenance was made (SHA-256 is a fingerprint of the content of a
file):

<!-- GQ:HASH manuscript/cover_letter.md manuscript/cover_letter.tex -->
```
manuscript/cover_letter.md   (8634 bytes)
    sha256 71e140a94bf9db8a69423e30c126e8e410050e047d0d74842872d774bc43b7ab
manuscript/cover_letter.tex   (10312 bytes)
    sha256 08e94d2e8031b13541d4523b07bbd0e923dd9a75e82e079359af4bc4f81bd22d
```
<!-- GQ:END -->

The command that makes the `.tex` and the `.pdf` from the `.md` (given from the top folder of the repository):

```
code/scripts/build_doc.sh manuscript/cover_letter.md
```

## 2. What was asked

In the words of this file: a cover letter for the submission of the manuscript, in the three forms Markdown, LaTeX
and PDF. The postal address and the e-mail address of the author must not be written anywhere. The assistant must not
log in to the server of the journal and must not submit anything; the author does that himself.

## 3. Inputs

| input | what it was used for |
|:--|:--|
| the manuscript "Toward Quantum Gravity" as built on 5 December 2026 | the paragraph of the letter that says what the paper does |
| the counts that the build of the manuscript writes (printed in Section 6.1 of this file) | the three numbers of the letter |
| summaries, given by a search tool on 5 December 2026, of the announcement of the American Physical Society of 17 June 2026 on the use of AI tools and of the journals' page on that subject | the paragraph of the letter on the use of an AI tool. The pages themselves could not be opened by the assistant (the site answers automated access with a check, which the assistant did not try to pass) |
| the task of PROJECT gq | what is asked; the rule about the addresses |

## 4. Symbols used in this file

None.

## 5. Every statement of the letter and the evidence for it

| statement of the letter | evidence |
|:--|:--|
| the paragraph "What the paper does", with its five results | a summary of the manuscript, written by the assistant. Each of the five results is a section of the manuscript, and the provenance file of the manuscript gives the evidence for each. The letter adds no claim of its own |
| 164 checks | the count "exact checks named in the manuscript" of the table printed in Section 6.1 |
| 43 pages; 13 figures | the counts "pages of the PDF" and "figures" of the same table |
| "every number was computed by at least two programs written independently ..., wherever that was possible" | the manuscript states which results rest on one program only (the long run of one figure; the conversions to units of the laboratory). The words "wherever that was possible" carry that exception |
| "The programs, the records of their executions and their complete outputs are public" | the repository of the project is public; its address answered without a login when the assistant tested it on 5 December 2026 |
| the paragraph on the Supplemental Material: seven documents with the derivations, an eighth that lists every symbol, each with a record of how it was made | the seven documents of the project on the dark sector, the superfluid, its motion, dark matter and dark energy, Lord's paper, gravity, and the bound pairs of two slow dark spinors, each with its provenance file; and the MASTER provenance of the project, which carries its own record |
| the paragraph on the use of an AI tool | true as a description of how the manuscript was made. The sentences "I have reviewed the manuscript" and "I am responsible for its content" are the author's to make true |
| "It has not been published, and it is not under consideration by another journal"; "no conflict of interest"; "its only author" | **not known to the assistant.** They are standard sentences of such a letter. Section 2 of the letter lists them as sentences that only the author can confirm |

## 6. The programs

### 6.1 The counts of the manuscript

The table from which the three numbers of the letter were taken. It is written by the program of Section 6.2 each
time the manuscript is built, and a program copies it into this file each time this file is built. If the numbers of
the letter differ from this table, the letter is out of date.

<!-- GQ:FILE reports/manuscript/build_summary.txt -->
File `reports/manuscript/build_summary.txt`:

```
lines    10
bytes    850
sha256   1ca939c97d8d69cffc3c3e9c000f9a65e0e69a234ca077c366d99f0871022949
```

~~~~
pages of the PDF                              43   (the line 'Output written on' of the LaTeX log)
sections                                      13   (counted by tex2md.py)
appendices                                     4   (counted by tex2md.py)
displayed equations                          136   (counted by tex2md.py)
figures                                       13   (counted by tex2md.py)
tables                                        13   (counted by tex2md.py)
references                                    63   (the entries \bibcite of the .aux file)
labels compared with the numbers of LaTeX    122   (tex2md.py; all agree, or nothing is written)
numbers put into the text by a program       658   (the rows of reports/manuscript/numbers_used.tsv)
exact checks named in the manuscript         164   (the alias nckexact of numbers_used.tsv)
~~~~
<!-- GQ:END -->

### 6.2 The program that writes the counts

The program that makes the Markdown form of the manuscript also writes the table of Section 6.1: the number of pages
from the record that LaTeX writes, the numbers of sections, equations, figures and tables from its own counting, the
number of references from the file in which LaTeX records them, and the number of exact checks from the table of the
numbers of the manuscript.

<!-- GQ:FILE code/python/tex2md.py -->
File `code/python/tex2md.py`:

```
lines    654
bytes    28272
sha256   a59c18a9a0fc3e0129fa303643a50a66b6710674fe6ecd00979e208c8578d5c3
```

~~~~
#!/usr/bin/env python3
"""
tex2md.py -- PROJECT gq, item [8]: the Markdown form of the manuscript
"Toward Quantum Gravity".

WHAT IT DOES
    It reads
        manuscript/toward_quantum_gravity.tex    the LaTeX file of the manuscript
                                                 (made by manuscript_make.py),
        build/latex/toward_quantum_gravity/toward_quantum_gravity.aux
                                                 the numbers of the labels and of the
                                                 references, as LaTeX wrote them,
        manuscript/toward_quantum_gravity.bib    the bibliography,
    and writes
        manuscript/toward_quantum_gravity.md     the same text in Markdown, with the
                                                 mathematics in LaTeX notation
                                                 ($...$ in a line, $$...$$ displayed),
        reports/manuscript/abstract.txt          the abstract alone, in the same notation
                                                 (for the submission form of the journal),
        reports/manuscript/build_summary.tsv     the counts of the build: pages of the
                                                 PDF, sections, equations, figures,
                                                 tables, references, numbers put in by
                                                 a program, exact checks; and the same
                                                 as build_summary.txt, without tab
                                                 characters, for printing in a document.

HOW THE NUMBERS ARE KEPT EQUAL TO THOSE OF THE PDF
    The program counts sections, equations, tables and figures itself, by the rules of
    REVTeX (sections I, II, ...; subsections A, B, ...; in the appendices equations are
    numbered (A1), (B1), ...).  Every label of the manuscript is then compared with the
    number that LaTeX wrote into the .aux file; one difference stops the program.  The
    numbers of the references are read from the .aux file.

WHAT IT REFUSES
    The program knows the LaTeX constructs that the manuscript uses and no others.  If,
    after the conversion, a LaTeX command or a brace is left outside the mathematics,
    it writes nothing and ends with an error that names what was left.

USE
    python3 code/python/tex2md.py
    (standard library only; run from any folder, after the manuscript has been compiled;
     the script code/scripts/build_manuscript.sh does both)
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAME = "toward_quantum_gravity"
TEX = ROOT / "manuscript" / f"{NAME}.tex"
AUX = ROOT / "build" / "latex" / NAME / f"{NAME}.aux"
BIB = ROOT / "manuscript" / f"{NAME}.bib"
OUT = ROOT / "manuscript" / f"{NAME}.md"
LOG = ROOT / "build" / "latex" / NAME / f"{NAME}.log"
USED = ROOT / "reports" / "manuscript" / "numbers_used.tsv"
ABSTRACT = ROOT / "reports" / "manuscript" / "abstract.txt"
SUMMARY = ROOT / "reports" / "manuscript" / "build_summary.tsv"
WIDTH = 118

ROMAN = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV",
         "XVI", "XVII", "XVIII", "XIX", "XX"]
LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"


class ConversionError(Exception):
    """A construct that the program does not know, or a number that differs from LaTeX's."""


# ----------------------------------------------------------------------------- small tools
def strip_comments(text: str) -> str:
    """Remove LaTeX comments; a line that is only a comment disappears entirely."""
    out = []
    for line in text.split("\n"):
        if line.lstrip().startswith("%"):
            continue
        m = re.search(r"(?<!\\)%", line)
        out.append(line[: m.start()] if m else line)
    return "\n".join(out)


def match_brace(s: str, i: int) -> int:
    """s[i] is '{'; return the index of the matching '}'."""
    if s[i] != "{":
        raise ConversionError(f"a brace was expected near: {s[max(0, i - 30): i + 30]!r}")
    depth = 0
    j = i
    while j < len(s):
        c = s[j]
        if c == "\\":
            j += 2
            continue
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return j
        j += 1
    raise ConversionError(f"a brace is not closed near: {s[i: i + 60]!r}")


def read_macros(preamble: str) -> dict[str, str]:
    """The \\newcommand definitions without arguments of the preamble."""
    macros = {}
    for m in re.finditer(r"\\newcommand\{\\([A-Za-z]+)\}", preamble):
        i = m.end()
        if preamble[i] != "{":
            raise ConversionError(f"the macro \\{m.group(1)} has arguments; the program knows only macros without")
        j = match_brace(preamble, i)
        macros[m.group(1)] = preamble[i + 1: j]
    return macros


def expand_macros(text: str, macros: dict[str, str]) -> str:
    """Replace the macros of the preamble by their definitions (repeatedly: they may nest)."""
    if not macros:
        return text
    pattern = re.compile(r"\\(" + "|".join(sorted(macros, key=len, reverse=True)) + r")(?![A-Za-z])")
    for _ in range(12):
        new = pattern.sub(lambda m: macros[m.group(1)], text)
        if new == text:
            return new
        text = new
    raise ConversionError("the macros of the preamble do not stop expanding")


def read_aux(path: Path) -> tuple[dict[str, str], dict[str, int]]:
    """The numbers of the labels and of the references, as LaTeX wrote them."""
    labels: dict[str, str] = {}
    cites: dict[str, int] = {}
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        for kind, store in (("newlabel", labels), ("bibcite", cites)):
            head = "\\" + kind + "{"
            if not line.startswith(head):
                continue
            k = line.index("}", len(head))
            key = line[len(head): k]
            outer = k + 1                       # the '{' of the second argument
            inner = outer + 1                   # the '{' of its first group: the number
            if line[outer] != "{" or line[inner] != "{":
                continue
            number = line[inner + 1: match_brace(line, inner)]
            number = number.replace("\\,", " ").strip()
            if kind == "bibcite":
                cites[key] = int(number)
            else:
                labels[key] = number
    return labels, cites


def split_outside_math(s: str, sep: str) -> list[str]:
    """Split s at sep, but not inside $...$ and not inside braces."""
    parts, depth, math, i, last = [], 0, False, 0, 0
    while i < len(s):
        c = s[i]
        if c == "\\" and not s.startswith(sep, i):
            i += 2
            continue
        if c == "$":
            math = not math
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
        if not math and depth == 0 and s.startswith(sep, i):
            parts.append(s[last:i])
            i += len(sep)
            last = i
            continue
        i += 1
    parts.append(s[last:])
    return parts


# ----------------------------------------------------------------------------- the converter
class Converter:
    def __init__(self) -> None:
        raw = strip_comments(TEX.read_text(encoding="utf-8"))
        pre, _, rest = raw.partition("\\begin{document}")
        self.macros = read_macros(pre)
        self.labels, self.cites = read_aux(AUX)
        self.used_labels: set[str] = set()
        front, _, body = rest.partition("\\maketitle")
        body = body.split("\\end{document}")[0]
        self.front = front
        self.body = body.replace("\\tableofcontents", "")
        # counters
        self.sec = 0
        self.sub = 0
        self.nmain = 0                        # number of sections before the appendices
        self.neq = 0                          # number of displayed equations in all
        self.eq = 0
        self.fig = 0
        self.tab = 0
        self.appendix = False
        self.where = ""                       # the number that \ref gives for the present heading
        self.toc: list[tuple[int, str]] = []  # (level, text)
        self.blocks: list[str] = []

    # ---- numbers ----
    def check(self, key: str, number: str, what: str) -> None:
        if key not in self.labels:
            raise ConversionError(f"the label {key} is not in the .aux file (compile the manuscript first)")
        if self.labels[key] != number:
            raise ConversionError(f"{what} {key}: the program counts {number}, LaTeX wrote {self.labels[key]}")
        self.used_labels.add(key)

    def ref(self, key: str) -> str:
        if key not in self.labels:
            raise ConversionError(f"reference to the unknown label {key}")
        return self.labels[key]

    def cite(self, keys: str) -> str:
        numbers = []
        for key in (k.strip() for k in keys.split(",")):
            if key not in self.cites:
                raise ConversionError(f"citation of the unknown key {key}")
            numbers.append(self.cites[key])
        numbers.sort()
        # ranges of three or more are written a-b, as the journal style does
        out, i = [], 0
        while i < len(numbers):
            j = i
            while j + 1 < len(numbers) and numbers[j + 1] == numbers[j] + 1:
                j += 1
            out.append(f"{numbers[i]}-{numbers[j]}" if j - i >= 2 else ", ".join(str(n) for n in numbers[i: j + 1]))
            i = j + 1
        return "[" + ", ".join(out) + "]"

    # ---- mathematics ----
    def math(self, s: str, table: bool = False) -> str:
        s = expand_macros(s, self.macros)
        s = re.sub(r"\s+", " ", s).strip()
        s = s.replace("<", "\\lt ").replace(">", "\\gt ")
        if table:
            s = s.replace("\\|", "\\Vert ").replace("|", "\\vert ")
        return s

    # ---- text in a line ----
    def command(self, s: str, name: str, fn) -> str:
        """Replace every \\name{...} of s by fn(content)."""
        head = "\\" + name + "{"
        out, i = [], 0
        while True:
            j = s.find(head, i)
            if j < 0:
                out.append(s[i:])
                return "".join(out)
            k = match_brace(s, j + len(head) - 1)
            out.append(s[i:j])
            out.append(fn(s[j + len(head): k]))
            i = k + 1

    def emph(self, inner: str) -> str:
        inner = self.command(inner, "emph", lambda x: x)          # italics inside italics: upright
        inner = inner.strip()
        if not inner:
            return ""
        return f"<em>{inner}</em>" if "*" in inner else f"*{inner}*"

    def inline(self, s: str, table: bool = False) -> str:
        s = self.command(s, "label", lambda x: "")
        s = self.command(s, "emph", self.emph)
        s = self.command(s, "textbf", lambda x: f"**{x.strip()}**")
        s = self.command(s, "texttt", lambda x: f"`{x}`")
        s = self.command(s, "mbox", lambda x: x)
        s = self.command(s, "url", lambda x: f"<{x}>")
        s = self.command(s, "cite", self.cite)
        s = self.command(s, "eqref", lambda x: f"({self.ref(x)})")
        s = self.command(s, "ref", self.ref)
        pieces = s.split("$")
        if len(pieces) % 2 == 0:
            raise ConversionError(f"an odd number of $ signs near: {s[:80]!r}")
        out = []
        for n, piece in enumerate(pieces):
            if n % 2:
                out.append("$" + self.math(piece, table) + "$")
                continue
            t = piece
            t = t.replace("\\^{\\i}", "\u00ee").replace("\\'e", "\u00e9")
            t = t.replace("\\noindent", "")
            t = t.replace("\\dots", "...")
            t = t.replace("~", " ").replace("\\,", " ").replace("\\ ", " ")
            t = t.replace("\\%", "%").replace("\\&", "&")
            t = t.replace("``", '"').replace("''", '"')
            t = t.replace("--", "-")
            t = re.sub(r"\{(\[[^{}]*\])\}", r"\1", t)                # {[4.14]} at the start of a table cell
            if table:
                t = t.replace("|", "\\|")
            out.append(t)
        return "".join(out)

    # ---- blocks ----
    def wrap(self, text: str) -> str:
        """Break a paragraph into lines; never inside $...$, never so that a line starts like a list."""
        text = re.sub(r"\s+", " ", text).strip()
        tokens, i, cur, math = [], 0, "", False
        while i < len(text):
            c = text[i]
            if c == "$":
                math = not math
            if c == " " and not math:
                tokens.append(cur)
                cur = ""
            else:
                cur += c
            i += 1
        tokens.append(cur)
        lines, line = [], ""
        for tok in tokens:
            if not line:
                line = tok
            elif len(line) + 1 + len(tok) <= WIDTH or re.fullmatch(r"[-+*]|#+|=+|\d+[.)]", tok) or tok.startswith(">"):
                line += " " + tok
            else:
                lines.append(line)
                line = tok
        lines.append(line)
        return "\n".join(lines)

    def paragraphs(self, text: str) -> None:
        for para in re.split(r"\n\s*\n", text):
            para = para.strip()
            if not para:
                continue
            # a heading label: compare with the number that LaTeX gives
            for m in re.finditer(r"\\label\{([^}]*)\}", para):
                self.check(m.group(1), self.where, "section label")
            para = re.sub(r"\\label\{[^}]*\}", "", para).strip()
            if not para:
                continue
            items = [x.strip() for x in split_outside_math(para, "\\\\")]
            items = [x for x in items if x and x != "\\noindent"]
            if len(items) > 1:                                     # lines ended by \\: a list
                self.blocks.append("\n".join("- " + self.wrap(self.inline(x)).replace("\n", "\n  ") for x in items))
            else:
                self.blocks.append(self.wrap(self.inline(para)))

    def heading(self, kind: str, title: str) -> None:
        title = self.inline(title)
        if kind == "section*":
            self.blocks.append(f"## {title}")
            self.toc.append((1, title))
            self.where = ""
            return
        if kind == "section":
            self.sec += 1
            self.sub = 0
            if self.appendix:
                letter = LETTERS[self.sec - 1]
                self.eq = 0
                self.where = letter
                text = f"Appendix {letter}: {title}"
            else:
                self.where = ROMAN[self.sec]
                text = f"{ROMAN[self.sec]}. {title}"
            self.blocks.append(f"## {text}")
            self.toc.append((1, text))
        else:
            self.sub += 1
            if self.appendix:
                self.where = f"{LETTERS[self.sec - 1]} {self.sub}"
                text = f"{self.sub}. {title}"
            else:
                self.where = f"{ROMAN[self.sec]} {LETTERS[self.sub - 1]}"
                text = f"{LETTERS[self.sub - 1]}. {title}"
            self.blocks.append(f"### {text}")
            self.toc.append((2, text))

    def equation(self, content: str) -> None:
        self.eq += 1
        self.neq += 1
        number = (LETTERS[self.sec - 1] if self.appendix else "") + str(self.eq)
        for m in re.finditer(r"\\label\{([^}]*)\}", content):
            self.check(m.group(1), number, "equation")
        content = re.sub(r"\\label\{[^}]*\}", "", content)
        self.blocks.append("$$" + self.math(content) + f" \\tag{{{number}}}$$")

    def caption(self, env: str, what: str, number: str) -> str:
        i = env.find("\\caption{")
        if i < 0:
            raise ConversionError(f"a {what} without caption")
        k = match_brace(env, i + len("\\caption"))
        text = env[i + len("\\caption{"): k]
        for m in re.finditer(r"\\label\{([^}]*)\}", text):
            self.check(m.group(1), number, what)
        return self.inline(text).strip()

    def figure(self, env: str) -> None:
        self.fig += 1
        m = re.search(r"\\includegraphics(?:\[[^\]]*\])?\{([^}]*)\}", env)
        if not m:
            raise ConversionError("a figure without \\includegraphics")
        png = re.sub(r"\.pdf$", ".png", m.group(1))
        if not (ROOT / png).exists():
            raise ConversionError(f"the picture {png} does not exist")
        cap = self.caption(env, "figure", str(self.fig))
        self.blocks.append(f"![Figure {self.fig}](../{png})")
        self.blocks.append(self.wrap(f"**Figure {self.fig}.** {cap}"))

    def table(self, env: str) -> None:
        self.tab += 1
        number = ROMAN[self.tab]
        cap = self.caption(env, "table", number)
        m = re.search(r"\\begin\{tabular\}", env)
        if not m:
            raise ConversionError("a table without tabular")
        k = match_brace(env, m.end())
        body = env[k + 1: env.index("\\end{tabular}")]
        body = body.replace("\\hline", "")
        rows = []
        for row in split_outside_math(body, "\\\\"):
            if not row.strip():
                continue
            cells = [re.sub(r"\s+", " ", self.inline(c, table=True)).strip() for c in split_outside_math(row, "&")]
            rows.append(cells)
        width = max(len(r) for r in rows)
        if any(len(r) != width for r in rows):
            raise ConversionError(f"table {number}: rows with different numbers of cells")
        lines = ["| " + " | ".join(rows[0]) + " |", "|" + "---|" * width]
        lines += ["| " + " | ".join(r) + " |" for r in rows[1:]]
        self.blocks.append(self.wrap(f"**Table {number}.** {cap}"))
        self.blocks.append("\n".join(lines))

    # ---- the whole text ----
    def run(self) -> str:
        body = self.body
        pattern = re.compile(r"\\(section\*|section|subsection|appendix(?![A-Za-z])|bibliography|"
                             r"begin\{(?:equation|figure|table\*|table|center)\})")
        pos = 0
        while True:
            m = pattern.search(body, pos)
            if not m:
                self.paragraphs(body[pos:])
                break
            self.paragraphs(body[pos: m.start()])
            what = m.group(1)
            if what in ("section*", "section", "subsection"):
                k = match_brace(body, m.end())
                self.heading(what, body[m.end() + 1: k])
                pos = k + 1
            elif what == "appendix":
                self.appendix = True
                self.nmain = self.sec
                self.sec = 0
                pos = m.end()
            elif what == "bibliography":
                k = match_brace(body, m.end())
                self.references()
                pos = k + 1
            else:
                env = what[len("begin{"): -1]
                end = "\\end{" + env + "}"
                k = body.index(end, m.end())
                content = body[m.end(): k]
                if env == "equation":
                    self.equation(content)
                elif env == "figure":
                    self.figure(content)
                elif env == "center":
                    self.blocks.append(self.wrap(self.inline(content)))
                else:
                    self.table(content)
                pos = k + len(end)
        own = ("FirstPage", "LastPage", "LastBibItem")          # labels that REVTeX makes itself
        missing = sorted(k for k in self.labels if k not in self.used_labels and not k.startswith(own))
        if missing:
            raise ConversionError("labels of the .aux file that the program did not meet: " + ", ".join(missing))
        return self.assemble()

    def front_matter(self) -> list[str]:
        f = self.front

        def arg(name: str) -> str:
            i = f.find("\\" + name + "{")
            if i < 0:
                raise ConversionError(f"\\{name} is missing")
            k = match_brace(f, i + len(name) + 1)
            return self.inline(f[i + len(name) + 2: k]).strip()

        i = f.index("\\begin{abstract}") + len("\\begin{abstract}")
        abstract = f[i: f.index("\\end{abstract}")]
        self.abstract = self.wrap(self.inline(abstract))
        return [f"# {arg('title')}", arg("author"), arg("affiliation"), f"(Dated: {arg('date')})",
                "## Abstract", self.abstract]

    def assemble(self) -> str:
        toc = ["## Contents", "\n".join(("- " if level == 1 else "  - ") + text for level, text in self.toc)]
        head = "<!-- made by code/python/tex2md.py from the LaTeX file of the manuscript; do not edit by hand -->"
        text = "\n\n".join([head] + self.front_matter() + toc + self.blocks) + "\n"
        self.audit(text)
        return text

    @staticmethod
    def audit(text: str) -> None:
        """Outside the mathematics no LaTeX command and no brace may be left."""
        problems = []
        for lineno, line in enumerate(text.split("\n"), start=1):
            if line.startswith("$$"):
                continue
            outside = "".join(p for n, p in enumerate(line.split("$")) if n % 2 == 0)
            outside = outside.replace("\\|", "")
            for m in re.finditer(r"\\[A-Za-z]+|[{}]|\\.", outside):
                problems.append(f"line {lineno}: {m.group(0)!r} left in: {line[:100]}")
        if problems:
            raise ConversionError("LaTeX left outside the mathematics:\n  " + "\n  ".join(problems[:40]))

    # ---- the references ----
    def references(self) -> None:
        entries = read_bib(BIB)
        self.blocks.append("## References")
        self.toc.append((1, "References"))
        for key, number in sorted(self.cites.items(), key=lambda kv: kv[1]):
            if key not in entries:
                raise ConversionError(f"the reference {key} is not in the bibliography file")
            self.blocks.append(self.wrap(f"[{number}] " + format_entry(*entries[key])))


# ----------------------------------------------------------------------------- the bibliography
def read_bib(path: Path) -> dict[str, tuple[str, dict[str, str]]]:
    text = "\n".join(l for l in path.read_text(encoding="utf-8").split("\n") if not l.lstrip().startswith("%"))
    entries = {}
    for m in re.finditer(r"@(\w+)\{([^,\s]+),", text):
        i = text.index("{", m.start())
        k = match_brace(text, i)
        body = text[m.end(): k]
        fields, pos = {}, 0
        while True:
            fm = re.compile(r"\s*([A-Za-z]+)\s*=\s*").match(body, pos)
            if not fm:
                break
            j = fm.end()
            e = match_brace(body, j)
            fields[fm.group(1).lower()] = re.sub(r"\s+", " ", body[j + 1: e]).strip()
            pos = e + 1
            while pos < len(body) and body[pos] in ", \n\t":
                pos += 1
        entries[m.group(2)] = (m.group(1).lower(), fields)
    return entries


def clean(value: str) -> str:
    """A field of the bibliography as plain Markdown text."""
    value = re.sub(r"\\textbf\{([^{}]*)\}", r"**\1**", value)
    value = re.sub(r"\\url\{([^{}]*)\}", r"<\1>", value)
    value = value.replace("\\relax ", "")
    value = value.replace("``", '"').replace("''", '"').replace("--", "-").replace("~", " ")
    value = value.replace("{", "").replace("}", "")
    if "\\" in value:
        raise ConversionError(f"a LaTeX command is left in a field of the bibliography: {value}")
    return value


def format_authors(field: str, collaboration: str | None) -> str:
    names, et_al = [], False
    for a in re.split(r"\s+and\s+", field):
        if a.strip() == "others":
            et_al = True
            continue
        a = clean(a)
        if "," in a:
            last, first = (x.strip() for x in a.split(",", 1))
            a = f"{first} {last}"
        names.append(a)
    if et_al:
        text = ", ".join(names) + " *et al.*"
    elif len(names) > 2:
        text = ", ".join(names[:-1]) + ", and " + names[-1]
    else:
        text = " and ".join(names)
    if collaboration:
        text += f" ({clean(collaboration)})"
    return text


def format_entry(kind: str, f: dict[str, str]) -> str:
    """One reference in the form of Physical Review (titles included)."""
    if "author" not in f:                                   # the sentence on the Supplemental Material
        return clean(f["note"]) + "."
    who = format_authors(f["author"], f.get("collaboration"))
    title = clean(f["title"])
    year = f["year"]
    if kind == "article":
        first_page = clean(f["pages"]).split("-")[0]
        ref = f"{clean(f['journal'])} **{clean(f['volume'])}**"
        ref += f" ({f['number']}), {first_page}" if "number" in f else f", {first_page} ({year})"
        text = f"{who}, {title}, {ref}"
        if "note" in f:
            text += ", " + clean(f["note"])
        return text + "."
    if kind == "book":
        edition = f", {f['edition']} ed." if "edition" in f else ""
        return f"{who}, *{title}*{edition} ({clean(f['publisher'])}, {clean(f['address'])}, {year})."
    if kind == "incollection":
        return (f"{who}, {title}, in *{clean(f['booktitle'])}* ({clean(f['publisher'])}, {clean(f['address'])}, {year}) "
                f"pp. {clean(f['pages'])}.")
    if "eprint" in f:
        return f"{who}, {title} ({year}), arXiv:{f['eprint']}."
    if "howpublished" in f:
        return f"{who}, {title}, {clean(f['howpublished'])} ({year})."
    raise ConversionError(f"a kind of reference that the program does not know: {kind} {sorted(f)}")


def write_summary(conv: Converter) -> None:
    """The counts of the build, each from the file that a program wrote."""
    pages = re.search(r"Output written on .*?\((\d+) pages", LOG.read_text(encoding="utf-8", errors="replace"), flags=re.S)
    used = USED.read_text(encoding="utf-8").strip().split("\n")[1:] if USED.exists() else []
    checks = [r.split("\t")[4] for r in used if r.split("\t")[2] == "nckexact"]
    rows = [
        ("pages of the PDF", pages.group(1) if pages else "not found", "the line 'Output written on' of the LaTeX log"),
        ("sections", str(conv.nmain), "counted by tex2md.py"),
        ("appendices", str(conv.sec), "counted by tex2md.py"),
        ("displayed equations", str(conv.neq), "counted by tex2md.py"),
        ("figures", str(conv.fig), "counted by tex2md.py"),
        ("tables", str(conv.tab), "counted by tex2md.py"),
        ("references", str(len(conv.cites)), "the entries \\bibcite of the .aux file"),
        ("labels compared with the numbers of LaTeX", str(len(conv.used_labels)), "tex2md.py; all agree, or nothing is written"),
        ("numbers put into the text by a program", str(len(used)), "the rows of reports/manuscript/numbers_used.tsv"),
        ("exact checks named in the manuscript", checks[0] if checks else "not found", "the alias nckexact of numbers_used.tsv"),
    ]
    with SUMMARY.open("w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\twhere it comes from\n")
        for row in rows:
            fh.write("\t".join(row) + "\n")
    width = max(len(row[0]) for row in rows)
    SUMMARY.with_suffix(".txt").write_text(
        "".join(f"{row[0]:<{width}}  {row[1]:>5}   ({row[2]})\n" for row in rows), encoding="utf-8")


def main() -> int:
    for path in (TEX, AUX, BIB):
        if not path.exists():
            print(f"tex2md: {path.relative_to(ROOT)} does not exist; run code/scripts/build_manuscript.sh", file=sys.stderr)
            return 1
    try:
        conv = Converter()
        text = conv.run()
    except ConversionError as error:
        print(f"tex2md: {error}\ntex2md: nothing was written", file=sys.stderr)
        return 1
    OUT.write_text(text, encoding="utf-8")
    ABSTRACT.parent.mkdir(parents=True, exist_ok=True)
    ABSTRACT.write_text(conv.abstract + "\n", encoding="utf-8")
    write_summary(conv)
    print(f"tex2md: wrote {OUT.relative_to(ROOT)}: {conv.nmain} sections, {conv.sec} appendices, {conv.neq} displayed "
          f"equations, {conv.fig} figures, {conv.tab} tables, {len(conv.cites)} references; "
          f"all {len(conv.used_labels)} labels have the numbers that LaTeX gave them")
    return 0


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

### 6.3 The programs that make the three versions of the letter and of this file

<!-- GQ:FILE code/scripts/build_doc.sh -->
File `code/scripts/build_doc.sh`:

```
lines    59
bytes    2717
sha256   61601594989a8359dd02a4f6b8beac912a67114b20b7a5145ea3ae258d64acab
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# build_doc.sh  --  PROJECT gq: make the .tex and the .pdf of a gq document.
#
# USE (from the top folder of the repository):
#     code/scripts/build_doc.sh docs/NAME.md [docs/OTHER.md ...]
#
# WHAT IT DOES, for each NAME.md:
#   0. python3 code/python/fill_blocks.py NAME.md        (the program listings,
#      outputs and execution records printed inside NAME.md are made identical
#      to the files of the repository);
#   1. python3 code/python/md2tex.py NAME.md NAME.tex   (Markdown -> LaTeX)
#   2. latexmk -pdf in build/latex/NAME/ (auxiliary files stay out of docs/),
#      with a time limit of 360 seconds (HARD RULE 0 of the project);
#   3. copies the PDF next to NAME.md, as NAME.pdf;
#   4. checks the LaTeX log: it fails if there is an error, an undefined
#      reference, or an undefined control sequence, and reports the number of
#      overfull-box warnings so that a person can look at them.
# A file that is already a .tex master (a REVTeX manuscript) is compiled the
# same way without step 1.
#
# REQUIREMENTS: python3 (3.10 or later), a TeX Live with latexmk and pdflatex.
# -----------------------------------------------------------------------------
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"

status=0
for src in "$@"; do
  case "$src" in
    *.md)  base="${src%.md}"
           python3 code/python/fill_blocks.py "$src" || { status=1; continue; }
           python3 code/python/md2tex.py "$src" "$base.tex" || { status=1; continue; } ;;
    *.tex) base="${src%.tex}" ;;
    *) echo "build_doc: not a .md or .tex file: $src" >&2; status=1; continue ;;
  esac
  name="$(basename "$base")"
  dir="$(dirname "$base")"
  out="build/latex/$name"
  mkdir -p "$out"
  if ! TEXINPUTS="$root:$root/$dir:" timeout 360 latexmk -pdf -interaction=nonstopmode -halt-on-error \
        -output-directory="$out" "$base.tex" > "$out/latexmk.stdout" 2>&1; then
    echo "build_doc: LaTeX FAILED for $src (log: $out/$name.log)" >&2
    grep -n -A3 "^!" "$out/$name.log" | head -40 >&2 || true
    status=1
    continue
  fi
  cp "$out/$name.pdf" "$base.pdf"
  if grep -q -E "undefined references|Undefined control sequence|Reference .* undefined|Citation .* undefined" "$out/$name.log"; then
    echo "build_doc: undefined references or commands in $src:" >&2
    grep -E "undefined|Undefined" "$out/$name.log" | head -20 >&2
    status=1
  fi
  pages="$(pdfinfo "$base.pdf" 2>/dev/null | awk '/^Pages/{print $2}')"
  over="$(grep -c "Overfull" "$out/$name.log" || true)"
  echo "build_doc: $src -> $base.pdf ($pages pages, $over overfull-box warnings)"
done
exit $status
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/python/fill_blocks.py -->
File `code/python/fill_blocks.py`:

```
lines    239
bytes    9373
sha256   e2dda0ceb4c383aaf0001c855064231b8323391720f4abf5072e253eb479bfbe
```

~~~~
#!/usr/bin/env python3
"""
fill_blocks.py  --  PROJECT gq: keep the program listings, the program outputs,
the execution records and the file hashes that are printed INSIDE a gq
document identical to the files of the repository.

WHY THIS PROGRAM EXISTS
    Every document of project gq must be complete in itself: the source code
    of every program whose result it quotes, the command that runs the
    program, the complete output and the record of the execution are printed
    in the document.  Text copied by hand would silently go out of date when a
    program is changed.  So the documents carry marked blocks, and this
    program rewrites the inside of every block from the files of the
    repository.  Running it twice changes nothing the second time.

THE BLOCKS (the two marker lines are Markdown comments, each alone on a line)
    <!-- GQ:FILE path -->                 the complete text of the file `path`
    ...                                   (name, number of lines and SHA-256,
    <!-- GQ:END -->                       then the text in a ~~~~ listing)

    <!-- GQ:RUN name -->                  the execution record of the program
    ...                                   `name` (from reports/runs/RUNS.tsv)
    <!-- GQ:END -->                       and its complete output
                                          (reports/runs/<name>.out.txt)

    <!-- GQ:HASH path [path ...] -->      a table: SHA-256, size in bytes and
    ...                                   name of each file (a path may contain
    <!-- GQ:END -->                       the wildcard *)

    <!-- GQ:TOOLS -->                     the table of the tools (compilers,
    ...                                   interpreters) and their versions,
    <!-- GQ:END -->                       from reports/runs/TOOLS.tsv

    Everything between a marker and the next "<!-- GQ:END -->" is replaced.

SAFETY CHECKS (the program stops with a message, and writes nothing, if)
    - a named file or program record does not exist;
    - the output file of a program does not have the SHA-256 that was recorded
      when the program ran (the record and the output do not belong together);
    - a file to be listed contains a tab, a non-ASCII character, a line that
      is exactly the fence "~~~~", or a line that is exactly a block marker
      (the listing could not be printed, or the block could not be found again).

USE (from the top folder of the repository)
    python3 code/python/fill_blocks.py FILE.md [FILE.md ...]     rewrite the blocks
    python3 code/python/fill_blocks.py --check FILE.md [...]     write nothing; exit
                                          code 1 if a file is not up to date
    Python 3.10 or later, standard library only.
    (code/scripts/build_doc.sh calls this program before it makes the .tex.)
"""

from __future__ import annotations

import csv
import glob
import hashlib
import re
import sys
from pathlib import Path

FENCE = "~~~~"
RUNS = Path("reports/runs/RUNS.tsv")
TOOLS = Path("reports/runs/TOOLS.tsv")
TIME_LIMIT_S = 360          # rule 0 of the project: no stage may run longer


class BlockError(Exception):
    """A block cannot be filled; the message says why."""


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def read_listable(path: Path) -> tuple[list[str], bytes]:
    """The lines of a text file that can be printed in a listing, and its bytes."""
    if not path.is_file():
        raise BlockError(f"file not found: {path}")
    data = path.read_bytes()
    try:
        text = data.decode("ascii")
    except UnicodeDecodeError as e:
        raise BlockError(f"{path}: non-ASCII byte at offset {e.start}; a listing must be plain ASCII") from e
    lines = text.splitlines()
    for n, line in enumerate(lines, start=1):
        if "\t" in line:
            raise BlockError(f"{path}:{n}: tab character; a listing must not contain tabs")
        if line.strip() == FENCE:
            raise BlockError(f"{path}:{n}: the line is the listing fence itself")
        if line.strip() == END or MARK.fullmatch(line.strip()):
            raise BlockError(f"{path}:{n}: the line is a block marker of this program")
    return lines, data


def block_file(arg: str) -> list[str]:
    path = Path(arg.strip())
    lines, data = read_listable(path)
    return [f"File `{path}`:", "",
            "```",
            f"lines    {len(lines)}",
            f"bytes    {len(data)}",
            f"sha256   {sha256(data)}",
            "```", "",
            FENCE, *lines, FENCE]


def load_runs() -> dict[str, dict[str, str]]:
    if not RUNS.is_file():
        raise BlockError(f"{RUNS} not found; run code/scripts/run_all.sh first")
    with open(RUNS, newline="", encoding="ascii") as f:
        return {row["name"]: row for row in csv.DictReader(f, delimiter="\t")}


def block_run(arg: str) -> list[str]:
    name = arg.strip()
    runs = load_runs()
    if name not in runs:
        raise BlockError(f"no execution record for the program {name!r} in {RUNS}")
    r = runs[name]
    out_path = RUNS.parent / f"{name}.out.txt"
    lines, data = read_listable(out_path)
    if sha256(data) != r["sha256_stdout"]:
        raise BlockError(f"{out_path} does not have the SHA-256 recorded in {RUNS}; run code/scripts/run_all.sh again")
    return [f"Execution record of the program `{name}`:", "",
            "```",
            f"program         {name}",
            f"language        {r['language']}",
            f"command         {r['command']}",
            f"started (UTC)   {r['started_utc']}",
            f"run time        {r['seconds']} s   (limit of the project: {TIME_LIMIT_S} s)",
            f"exit code       {r['exit_code']}   (0 = the program ended without error)",
            f"output lines    {len(lines)}",
            f"output sha256   {r['sha256_stdout']}",
            "```", "",
            f"Complete output of this execution (standard output and error output):", "",
            FENCE, *lines, FENCE]


def block_hash(arg: str) -> list[str]:
    paths: list[Path] = []
    for pattern in arg.split():
        found = sorted(glob.glob(pattern))
        if not found:
            raise BlockError(f"no file matches {pattern!r}")
        paths.extend(Path(p) for p in found)
    rows = []
    for p in paths:
        if not p.is_file():
            raise BlockError(f"file not found: {p}")
        data = p.read_bytes()
        rows.append(f"{p}   ({len(data)} bytes)")
        rows.append(f"    sha256 {sha256(data)}")
    return ["```", *rows, "```"]


def block_tools(arg: str) -> list[str]:
    if arg.strip():
        raise BlockError("GQ:TOOLS takes no argument")
    if not TOOLS.is_file():
        raise BlockError(f"{TOOLS} not found; run code/scripts/run_all.sh first")
    with open(TOOLS, newline="", encoding="ascii") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    out = ["```"]
    for r in rows:
        out.append(f"{r['tool']}")
        out.append(f"    version  {r['version']}")
        out.append(f"    path     {r['path']}")
    out.append("```")
    return out


BLOCKS = {"FILE": block_file, "RUN": block_run, "HASH": block_hash, "TOOLS": block_tools}
MARK = re.compile(r"<!-- GQ:(FILE|RUN|HASH|TOOLS)(.*?)-->")
END = "<!-- GQ:END -->"


def fill(text: str, name: str) -> str:
    """Return the text of a document with the inside of every block rewritten."""
    lines = text.split("\n")
    out: list[str] = []
    i = 0
    while i < len(lines):
        m = MARK.fullmatch(lines[i].strip())
        if not m:
            if lines[i].strip().startswith("<!-- GQ:") and lines[i].strip() != END:
                raise BlockError(f"{name}:{i + 1}: marker not understood: {lines[i].strip()}")
            if lines[i].strip() == END:
                raise BlockError(f"{name}:{i + 1}: GQ:END without a block before it")
            out.append(lines[i])
            i += 1
            continue
        j = i + 1
        while j < len(lines) and lines[j].strip() != END:
            if MARK.fullmatch(lines[j].strip()):
                raise BlockError(f"{name}:{i + 1}: block not closed before the next block at line {j + 1}")
            j += 1
        if j == len(lines):
            raise BlockError(f"{name}:{i + 1}: block not closed by {END}")
        try:
            content = BLOCKS[m.group(1)](m.group(2))
        except BlockError as e:
            raise BlockError(f"{name}:{i + 1}: {e}") from e
        out.append(lines[i].strip())
        out.extend(content)
        out.append(END)
        i = j + 1
    return "\n".join(out)


def main() -> int:
    args = sys.argv[1:]
    check = bool(args) and args[0] == "--check"
    if check:
        args = args[1:]
    if not args:
        print(__doc__)
        return 2
    status = 0
    for a in args:
        path = Path(a)
        old = path.read_text(encoding="utf-8")
        try:
            new = fill(old, path.name)
        except BlockError as e:
            print(f"fill_blocks: {e}", file=sys.stderr)
            status = 1
            continue
        if new != old:
            if check:
                print(f"fill_blocks: NOT up to date: {path}")
                status = 1
            else:
                path.write_text(new, encoding="utf-8")
                print(f"fill_blocks: updated {path}")
    return status


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/python/md2tex.py -->
File `code/python/md2tex.py`:

```
lines    484
bytes    21866
sha256   ea54a98dbfa1b8e7992e734fcfd41439ab519225a42f142af241d107d478b18e
```

~~~~
#!/usr/bin/env python3
"""
md2tex.py  --  PROJECT gq: convert the Markdown of a gq document into LaTeX.

WHY THIS PROGRAM EXISTS
    Every document of project gq exists in three versions: Markdown (.md, the
    source that is written by hand), LaTeX (.tex) and PDF (.pdf, compiled from
    the .tex).  The converter pandoc is not installed on the project computer,
    so this small program does the conversion for the restricted Markdown that
    the gq documents use.  It uses the Python standard library only.

THE MARKDOWN THAT IS UNDERSTOOD (everything else is an error or plain text)
    line 1                 "# Title"                    -> the title
    lines "Author: ..."    and "Date: ..." right after  -> \\author, \\date
    "## ", "### ", "#### ", "##### "                    -> \\section ... \\paragraph
    a blank line                                        -> new paragraph
    $...$                  inline mathematics            (copied unchanged)
    $$ ... $$              displayed mathematics         -> \\[ ... \\]
                           (may span several lines; "$$" must start a line)
    \\begin{...} ... \\end{...} on lines of their own     (copied unchanged:
                           used for numbered or aligned equations)
    **bold**, *italic*, `code`   (a bold passage may contain $mathematics$ and `code`)
    "- " or "* " items     -> itemize (two-space indent = next level)
    "1. " items            -> enumerate
    pipe tables            | a | b |  with the line |---|---| under the header
                                                         -> longtable
    ``` fenced code ```    -> verbatim (short commands and outputs)
    ~~~~ fenced listing ~~~~  (four tildes, alone on the line, to open and to
                           close) -> a listing in small type with numbered
                           lines; lines that are too long are broken, and the
                           continuation is marked.  Used for the complete
                           source code of the programs and for their outputs.
    <!-- a comment -->     on a line of its own: left out (the program
                           fill_blocks.py uses such lines as markers)
    > quoted text          -> quote environment
    [text](url)            -> "text (url)"

    In ordinary text the characters  & % # _ { } ~ ^ \\  are escaped; inside
    mathematics nothing is changed.  Non-ASCII characters are allowed only if
    they are in the table UNICODE below, which maps them to LaTeX; any other
    non-ASCII character stops the conversion with an error message, so that
    nothing is silently lost.

USE
    python3 code/python/md2tex.py  input.md  output.tex
    Then compile with:  latexmk -pdf -interaction=nonstopmode output.tex
    (code/scripts/build_doc.sh does both and checks the log.)
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

PREAMBLE = r"""\documentclass[11pt,a4paper]{article}
\usepackage[T1]{fontenc}
\usepackage[utf8]{inputenc}
\usepackage{lmodern}
\usepackage[margin=2.2cm]{geometry}
\usepackage{amsmath,amssymb,amsfonts,mathrsfs,bm}
\usepackage{longtable,booktabs,array}
\usepackage{graphicx}
\usepackage{caption}
\usepackage{xcolor}
\usepackage[colorlinks=true,linkcolor=blue!50!black,urlcolor=blue!50!black]{hyperref}
\usepackage{fancyvrb}
\usepackage{fvextra}
\DefineVerbatimEnvironment{GQListing}{Verbatim}{fontsize=\footnotesize,frame=single,numbers=left,numbersep=4pt,xleftmargin=7mm,breaklines=true,breakanywhere=true}
\setlength{\parskip}{0.5ex}
\setlength{\parindent}{0pt}
\setlength{\emergencystretch}{3em}
\setcounter{tocdepth}{2}
\renewcommand{\arraystretch}{1.25}
"""

# Non-ASCII characters that may appear in ordinary text, and their LaTeX.
UNICODE = {
    "\u2014": "---", "\u2013": "--", "\u2019": "'", "\u2018": "`", "\u201c": "``", "\u201d": "''",
    "\u00d7": r"$\times$", "\u2192": r"$\to$", "\u2264": r"$\le$", "\u2265": r"$\ge$", "\u2248": r"$\approx$",
    "\u2026": r"\ldots{}", "\u00e9": r"\'e", "\u00e8": r"\`e", "\u00f6": r"\"o", "\u00fc": r"\"u", "\u00e4": r"\"a",
    "\u0141": r"\L{}", "\u0142": r"\l{}", "\u0144": r"\'n", "\u00f3": r"\'o", "\u00b0": r"$^\circ$", "\u00b1": r"$\pm$",
}

TEXT_ESCAPES = {
    "\\": r"\textbackslash{}", "&": r"\&", "%": r"\%", "#": r"\#", "_": r"\_",
    "{": r"\{", "}": r"\}", "~": r"\textasciitilde{}", "^": r"\textasciicircum{}",
}


class ConversionError(Exception):
    """Raised for Markdown that this converter does not understand."""


def escape_text(s: str, where: str) -> str:
    """Escape LaTeX specials in ordinary text and translate allowed Unicode."""
    out = []
    for ch in s:
        if ch in TEXT_ESCAPES:
            out.append(TEXT_ESCAPES[ch])
        elif ord(ch) < 128:
            out.append(ch)
        elif ch in UNICODE:
            out.append(UNICODE[ch])
        else:
            raise ConversionError(f"non-ASCII character {ch!r} (U+{ord(ch):04X}) in text at {where}; "
                                  "write it in LaTeX or add it to UNICODE")
    return "".join(out)


def inline(s: str, where: str) -> str:
    """Convert inline Markdown to LaTeX.

    The text is cut into pieces: inline mathematics $...$ and code `...` are
    copied (code is escaped and put in \\texttt); the rest is ordinary text in
    which **bold**, *italic* and [text](url) are translated and specials are
    escaped.
    """
    # A displayed formula $$...$$ that stands inside an item of a list reaches this function as part of the
    # text of the item.  It must be taken as one piece: if only $...$ were looked for, the second dollar sign
    # of its opening would be paired with the first of its closing, and every formula after it in the same
    # item would be taken for text and escaped (this happened in one item of one document until 5 December 2026).
    pieces = re.split(r"(\$\$.+?\$\$|\$[^$]+\$|`[^`]+`)", s)
    out = []
    bold = False        # ** ... ** may enclose mathematics and code, so the state is kept across the pieces
    for p in pieces:
        if not p:
            continue
        if p.startswith("$") and p.endswith("$") and len(p) >= 2:
            out.append(p)                                   # mathematics: unchanged
        elif p.startswith("`") and p.endswith("`"):
            # code (file names, commands): allow a line break after "_" and "/"
            # inside code a dollar sign is a literal character (as in "$InstallationDirectory"), never mathematics;
            # two hyphens stay two hyphens (as in "--release") and are not joined into a dash
            code = (escape_text(p[1:-1], where).replace("$", r"\$").replace("--", "-{}-")
                    .replace(r"\_", r"\_\allowbreak{}").replace("/", r"/\allowbreak{}"))
            out.append(r"\texttt{" + code + "}")
        else:
            for i, seg in enumerate(p.split("**")):
                if i > 0:
                    out.append("}" if bold else r"\textbf{")
                    bold = not bold
                out.append(text_markup(seg, where))
    if bold:
        raise ConversionError(f"a bold passage is opened with ** and not closed at {where}: {s[:80]}")
    return "".join(out)


def text_markup(p: str, where: str) -> str:
    """Bold, italic and links in a piece of text that has no math or code."""
    parts = re.split(r"(\[[^\]]+\]\([^)]+\))", p)
    out = []
    for q in parts:
        m = re.fullmatch(r"\[([^\]]+)\]\(([^)]+)\)", q)
        # a link only if the target looks like an address (as "https://..." or "docs/x.pdf");
        # text such as "item [7](iv)" is not a link
        if m and not re.search(r"://|/|\.[A-Za-z]{2,4}$", m.group(2)):
            m = None
        if m:
            out.append(text_markup(m.group(1), where) + r" (\url{" + m.group(2) + "})")
            continue
        # mark ** ** and * * with private characters, then escape and expand them
        q = re.sub(r"\*\*(.+?)\*\*", lambda mm: "\x01" + mm.group(1) + "\x02", q)
        q = re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", lambda mm: "\x03" + mm.group(1) + "\x04", q)
        out.append(escape_marked(q, where))
    return "".join(out)


def escape_marked(q: str, where: str) -> str:
    """Escape text that contains the private markers \\x01..\\x04 for bold/italic."""
    out = []
    for ch in q:
        if ch == "\x01":
            out.append(r"\textbf{")
        elif ch == "\x03":
            out.append(r"\emph{")
        elif ch in ("\x02", "\x04"):
            out.append("}")
        else:
            out.append(escape_text(ch, where))
    return "".join(out)


def table_to_latex(rows: list[str], where: str) -> str:
    """A pipe table (header, rule, body rows) -> a longtable with wrapped columns."""
    cells = [split_row(r) for r in rows]
    header, body = cells[0], cells[2:]
    n = len(header)
    for r in body:
        if len(r) != n:
            raise ConversionError(f"table row with {len(r)} cells instead of {n} at {where}: {r}")
    # Column widths: each column gets at least the width of its longest word
    # that cannot be broken (about 105 characters fill a line in \small type),
    # and the rest of the line is shared in proportion to the amount of text.
    def math_width(m: str) -> str:
        # an estimate of the printed width of a formula, as a word of x's:
        # font commands print nothing, other commands print about one glyph,
        # braces, ^ and _ print nothing, sub- and superscripts are small
        v = re.sub(r"\\(rm|mathbf|mathsf|mathcal|mathfrak|mathbb|mathrm|bm|left|right|begin\{pmatrix\}|end\{pmatrix\})", "", m)
        v = re.sub(r"\\[a-zA-Z]+", "x", v)
        v = re.sub(r"[{}^_\\&]", "", v)
        return "x" * max(1, int(0.85 * len(v)))

    def plain(c: str) -> str:
        return re.sub(r"\$([^$]*)\$", lambda mm: math_width(mm.group(1)), c)
    lengths = [max([len(plain(header[j]))] + [len(plain(r[j])) for r in body]) for j in range(n)]
    def words(c: str) -> list[str]:
        # the pieces between which LaTeX may break the line: spaces always; in a
        # cell without mathematics also hyphens and underscores (see cell() below)
        sep = r"\s+" if "$" in c else r"[\s\-_]+"
        return [w for w in re.split(sep, plain(c)) if w] or [""]
    longest = [max(len(w) for c in [header[j]] + [r[j] for r in body] for w in words(c)) for j in range(n)]
    # about 90 characters fill a line in \small type; 0.03 of the line is the column padding
    min_frac = [min(0.45, (w + 1) / 90.0 + 0.03) for w in longest]
    total = sum(lengths) or 1
    spare = 1.0 - sum(min_frac)
    if spare > 0:
        # every column gets its minimum; the rest of the line is shared in
        # proportion to the amount of text in each column
        widths = [min_frac[j] + spare * lengths[j] / total for j in range(n)]
    else:
        widths = list(min_frac)          # too many wide words: shrink all alike
    scale = 1.0 / sum(widths)
    # each column: its share of the line, minus the space LaTeX puts on both sides of it,
    # so that the table is exactly as wide as the line
    spec = "".join(r">{\raggedright\arraybackslash}p{\dimexpr " + f"{w * scale:.3f}"
                   + r"\linewidth-2\tabcolsep\relax}" for w in widths)

    def cell(c: str) -> str:
        # allow a line break after an underscore in long file names, and after a
        # hyphen in cells without mathematics (in mathematics "-" is a minus sign)
        out = inline(c, where).replace(r"\_", r"\_\allowbreak{}")
        if "$" not in c:
            out = out.replace("-", r"-\allowbreak{}")
        return out

    lines = [r"{\small", r"\begin{longtable}{" + spec + "}", r"\toprule"]
    lines.append(" & ".join(r"\textbf{" + cell(h) + "}" for h in header) + r" \\")
    lines.append(r"\midrule\endhead")
    for r in body:
        # "{}" in front of every row: a row that began with "[" would otherwise be
        # read by LaTeX as the optional argument of the "\\" that ends the row before
        lines.append("{}" + " & ".join(cell(c) for c in r) + r" \\")
    lines.append(r"\bottomrule")
    lines.append(r"\end{longtable}}")
    return "\n".join(lines)


def split_row(r: str) -> list[str]:
    """Split a table row at the bars that are not inside $...$ mathematics."""
    r = r.strip()
    if r.startswith("|"):
        r = r[1:]
    if r.endswith("|"):
        r = r[:-1]
    cells, cur, in_math = [], [], False
    for ch in r:
        if ch == "$":
            in_math = not in_math
        if ch == "|" and not in_math:
            cells.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    cells.append("".join(cur).strip())
    return cells


def convert(md: str, name: str) -> str:
    lines = md.splitlines()
    if not lines or not lines[0].startswith("# "):
        raise ConversionError(f"{name}: the first line must be '# Title'")
    title = lines[0][2:].strip()
    author, date = "", ""
    i = 1
    while i < len(lines) and (not lines[i].strip() or lines[i].startswith(("Author:", "Date:"))):
        if lines[i].startswith("Author:"):
            author = lines[i][7:].strip()
        elif lines[i].startswith("Date:"):
            date = lines[i][5:].strip()
        i += 1

    body: list[str] = []
    para: list[str] = []
    list_stack: list[str] = []

    def flush_para(where: str) -> None:
        if para:
            body.append(inline(" ".join(para), where) + "\n")
            para.clear()

    def close_lists(level: int = 0) -> None:
        while len(list_stack) > level:
            body.append(r"\end{" + list_stack.pop() + "}")

    sect = {"## ": "section", "### ": "subsection", "#### ": "subsubsection", "##### ": "paragraph"}

    while i < len(lines):
        line = lines[i]
        where = f"{name}:{i + 1}"
        stripped = line.strip()

        if re.fullmatch(r"<!--.*-->", stripped):                        # a comment line (marker): left out
            flush_para(where); close_lists()
            i += 1
            continue

        if re.fullmatch(r"~~~~+", stripped):                            # fenced listing (programs, outputs)
            flush_para(where); close_lists()
            j = i + 1
            code = []
            while j < len(lines) and lines[j].strip() != stripped:
                code.append(lines[j])
                j += 1
            if j == len(lines):
                raise ConversionError(f"unclosed listing at {where}")
            # The listing environment GQListing (defined in the preamble) numbers the lines;
            # a line that is too long is broken and continued after an arrow.  The words that
            # close the environment are put together from two pieces here, so that this program
            # can itself be printed in a listing; a listing must not contain them.
            closing = "\\end{" + "GQListing}"
            for c in code:
                if any(ord(ch) >= 128 for ch in c) or "\t" in c:
                    raise ConversionError(f"non-ASCII character or tab in listing at {where}: {c!r}")
                if closing in c:
                    raise ConversionError(f"a listing must not contain the words that close it, at {where}")
            body.append("\\begin{" + "GQListing}")
            body.extend(code)
            body.append(closing)
            i = j + 1
            continue

        if stripped.startswith("```"):                                  # fenced code
            flush_para(where); close_lists()
            j = i + 1
            code = []
            while j < len(lines) and not lines[j].strip().startswith("```"):
                code.append(lines[j])
                j += 1
            if j == len(lines):
                raise ConversionError(f"unclosed code block at {where}")
            for c in code:
                if any(ord(ch) >= 128 for ch in c):
                    raise ConversionError(f"non-ASCII character in code block at {where}: {c!r}")
                if "\\end{" + "Verbatim}" in c:
                    raise ConversionError(f"a code block must not contain the words that close it, at {where}")
            body.append("\\begin{" + "Verbatim}" + r"[fontsize=\small,frame=single,breaklines=true,breakanywhere=true]")
            body.extend(code)
            body.append("\\end{" + "Verbatim}")
            i = j + 1
            continue

        if stripped.startswith("$$"):                                   # displayed math
            flush_para(where); close_lists()
            content = stripped[2:]
            if content.endswith("$$") and len(content) >= 2:
                math, j = content[:-2], i
            else:
                buf = [content]
                j = i + 1
                while j < len(lines) and not lines[j].strip().endswith("$$"):
                    buf.append(lines[j])
                    j += 1
                if j == len(lines):
                    raise ConversionError(f"unclosed $$ at {where}")
                buf.append(lines[j].strip()[:-2])
                math = "\n".join(buf)
            body.append(r"\[" + math.strip() + r"\]")
            i = j + 1
            continue

        m = re.fullmatch(r"!\[(.*)\]\(([^)]+)\)", stripped)             # a figure: ![caption](path)
        if m:
            flush_para(where); close_lists()
            body.append(r"\begin{figure}[htbp]\centering")
            body.append(r"\includegraphics[width=0.82\linewidth]{" + m.group(2) + "}")
            body.append(r"\caption*{" + inline(m.group(1), where) + "}")
            body.append(r"\end{figure}")
            i += 1
            continue

        m = re.match(r"\\begin\{([a-zA-Z*]+)\}", stripped)              # raw LaTeX environment
        if m:
            flush_para(where); close_lists()
            env = m.group(1)
            j = i
            while j < len(lines) and not lines[j].strip().startswith(r"\end{" + env + "}"):
                body.append(lines[j])
                j += 1
            if j == len(lines):
                raise ConversionError(f"unclosed environment {env} at {where}")
            body.append(lines[j])
            i = j + 1
            continue

        mark = next((mk for mk in ("##### ", "#### ", "### ", "## ") if line.startswith(mk)), None)
        if mark:                                                        # headings
            # The gq documents number their sections by hand ("## 3. The input
            # files"), and the text refers to these numbers; so LaTeX must not
            # number them again: a starred section, entered in the contents by hand.
            flush_para(where); close_lists()
            head_tex = inline(line[len(mark):].strip(), where)
            body.append("\\" + sect[mark] + "*{" + head_tex + "}")
            if sect[mark] in ("section", "subsection"):
                body.append(r"\addcontentsline{toc}{" + sect[mark] + "}{" + head_tex + "}")
            i += 1
            continue
        if line.startswith("# "):
            raise ConversionError(f"a second '# ' title at {where}; use '## ' for sections")

        if stripped.startswith("|") and i + 1 < len(lines) and re.match(r"^\s*\|[\s:|-]+\|\s*$", lines[i + 1]):
            flush_para(where); close_lists()                            # tables
            j = i
            rows = []
            while j < len(lines) and lines[j].strip().startswith("|"):
                rows.append(lines[j])
                j += 1
            body.append(table_to_latex(rows, where))
            i = j
            continue

        if stripped.startswith("> "):                                   # quotes
            flush_para(where); close_lists()
            j = i
            q = []
            while j < len(lines) and lines[j].strip().startswith("> "):
                q.append(lines[j].strip()[2:])
                j += 1
            body.append(r"\begin{quote}" + inline(" ".join(q), where) + r"\end{quote}")
            i = j
            continue

        m = re.match(r"^( *)([-*]|\d+\.) (.*)$", line)                 # list items
        if m:
            flush_para(where)
            level = len(m.group(1)) // 2 + 1
            kind = "enumerate" if m.group(2)[0].isdigit() else "itemize"
            while len(list_stack) > level:
                body.append(r"\end{" + list_stack.pop() + "}")
            if len(list_stack) == level and list_stack[-1] != kind:
                body.append(r"\end{" + list_stack.pop() + "}")
            while len(list_stack) < level:
                body.append(r"\begin{" + kind + "}")
                list_stack.append(kind)
            text = [m.group(3)]
            j = i + 1
            while j < len(lines) and lines[j].startswith(" " * (2 * level)) and lines[j].strip() \
                    and not re.match(r"^ *([-*]|\d+\.) ", lines[j]):
                text.append(lines[j].strip())
                j += 1
            body.append(r"\item " + inline(" ".join(text), where))
            i = j
            continue

        if not stripped:
            flush_para(where); close_lists()
            i += 1
            continue

        para.append(stripped)
        i += 1

    flush_para(f"{name}:end"); close_lists()
    head = PREAMBLE + r"\title{" + inline(title, name + ":1") + "}\n"
    head += r"\author{" + inline(author, name) + "}\n" + r"\date{" + inline(date, name) + "}\n"
    return head + "\\begin{document}\n\\maketitle\n\\tableofcontents\n\\bigskip\n\n" + "\n".join(body) + "\n\\end{document}\n"


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    try:
        tex = convert(src.read_text(encoding="utf-8"), src.name)
    except ConversionError as e:
        print(f"md2tex: {e}", file=sys.stderr)
        return 1
    dst.write_text(tex, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

The tools, with their versions:

<!-- GQ:TOOLS -->
```
operating system
    version  macOS 27.2.1, Darwin 27.2.0, arm64
    path     -
WolframScript
    version  WolframScript 1.14.0 for Mac OS X ARM (64-bit)
    path     /Applications/WolframScript.app/Contents/MacOS/wolframscript
Wolfram kernel
    version  15.0.1 for Mac OS X ARM (64-bit) (July 2, 2026)
    path     /Applications/Wolfram.app/Contents/MacOS/WolframKernel
Rust compiler
    version  rustc 1.100.1 (20ddd0171 2026-11-25)
    path     /Users/nsh/.cargo/bin/rustc
Cargo
    version  cargo 1.100.1 (3acc79c0c 2026-11-05)
    path     /Users/nsh/.cargo/bin/cargo
Python
    version  Python 3.15.2
    path     /opt/homebrew/bin/python3
pdfTeX
    version  pdfTeX 3.141592653-2.6-1.40.29 (TeX Live 2026)
    path     /Library/TeX/texbin/pdflatex
latexmk
    version  Latexmk, John Collins, 9 March 2026. Version 4.88
    path     /Library/TeX/texbin/latexmk
timeout
    version  timeout (GNU coreutils) 9.12
    path     /opt/homebrew/opt/coreutils/libexec/gnubin/timeout
```
<!-- GQ:END -->

## 7. What is not verified, said plainly

1. The sentences of the letter about the author (that he has reviewed the manuscript, that it is not submitted
   elsewhere, that he has no conflict of interest, that he is the only author) are not known to the assistant.
2. What the policy of the journal on AI tools requires is known to the assistant only from summaries given by a search
   tool, not from the pages of the journal.
3. Whether the journal wants a cover letter of this form and length was not looked up.
4. The paragraph "What the paper does" is the assistant's summary and its choice of emphasis.

## 8. Corrections and incidents

One. Version 1 of the letter gave the number of exact checks as 134. On 5 December 2026 the manuscript received one
more worked example, required by the task (an example of a super-loop), with one more exact check; the number is now
135, and version 2 of the letter says so. (The need for the paragraph on the use of an AI tool was found while this
letter was prepared; the manuscript then received its section "AI use disclosure". That is recorded in the provenance
file of the manuscript.)

Two. Versions 1 and 2 of the letter said, as the third result of the paper, that the massless gauge boson "attracts
the two members of the doublet into pairs of spin zero, which condense into a superfluid". On 5 December 2026 the
assistant found that a sentence of the manuscript about the forces in the pair channel had been written without a
computation and was false (the potential of the dark spinor does act there), and that the forces of the model
select the pair of the two unlike members for slow particles only. The manuscript was corrected; version 3 of the
letter states the third result as the manuscript now does, and gives the new counts (143 exact checks, of which
eight are new; 40 pages). The account of the fault is in the provenance file of the manuscript.

Three. Version 3 of the letter said, as part of the third result, that the massless gauge boson "attracts the two
members of the doublet and, for slow particles, selects their pair of spin zero". That sentence was false. It had
been written after a comparison of the pairs of spin zero only; later on 5 December 2026 the assistant computed the
forces in the pair of spin one of the same two members, and that pair is bound more strongly. The manuscript was
corrected; version 4 of the letter states the third result as the manuscript now does, and gives the new counts (161
exact checks, of which eighteen are new; 41 pages; 12 figures; seven documents of Supplemental Material and the
registry of symbols). The account of the fault is in the provenance file of the manuscript.

Four (not a fault, an addition). Later on 5 December 2026 the states of two slow dark spinors with orbital angular
momentum were computed. For a hard core below about 1.4 cutoff lengths one of them lies below the pair of spin one,
so that the lowest state depends on how the model is cut off at short distance. The manuscript received a paragraph
and a figure; version 5 of the letter adds the clause "which state of two slow dark spinors is the lowest depends on
how the model is cut off at short distance" to the third result and gives the new counts (164 exact checks, of
which three are new; 43 pages; 13 figures).

## 9. How the document meets the rules of the project

| rule (in brief) | how it is met, or where it is not |
|:--|:--|
| 1: a provenance file | this file |
| 2: nothing invented | the three numbers of the letter are outputs of a program; the sentences that the assistant cannot know are marked as the author's to confirm |
| 3: Markdown, LaTeX and PDF versions | the letter and this file each exist as `.md`, `.tex` and `.pdf` |
| 4 and 10: complete in itself | the letter needs no other file to be read. By its nature it speaks of the manuscript that it accompanies |
| 5: pushed at once | committed and pushed to the repository of the project when made |
| 8: unique symbols | the letter and this file use no mathematical symbols |
| 9: source code, executed, with provenance | Section 6 |
| the task: no postal address, no e-mail address; no login, no submission | none is written; the assistant did not log in and did not submit |
