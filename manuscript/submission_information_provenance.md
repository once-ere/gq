# Provenance of the submission information for the manuscript "Toward Quantum Gravity"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 6

## 0. What this file is

This is the provenance file of one document of PROJECT gq: the file of submission information that the author of the
manuscript "Toward Quantum Gravity" has at hand when he submits it to the journal Physical Review D. Its three
versions are the files `manuscript/submission_information.md`, `manuscript/submission_information.tex` and
`manuscript/submission_information.pdf`. A *provenance file* is the record of how a document came to be: who wrote it,
when, from which inputs and with which tools; where each of its statements comes from; the source code of every
program it relies on, with the output; and what went wrong on the way. This file is complete in itself. It uses one
mathematical symbol, which Section 4 defines.

## 1. The document

| item | value |
|:--|:--|
| title | Submission information for the manuscript "Toward Quantum Gravity" |
| what it is | the title and the abstract in the form of a submission form; suggested subject headings; the list of the files to upload; the two statements that the journal asks for; what remains for the author to do |
| what it answers | the part of item [8] of the task of PROJECT gq that asks for "a short file of submission information for the author (title, abstract, PhySH concepts that you suggest, the files to upload)" |
| version described here | version 6, of 5 December 2026 (version 6 closes the open point of version 5: the eleven references of the document on the bound pairs are in the reference list of the manuscript, and the paragraph below the table of the Supplemental Material says so; the counts changed with the manuscript; version 5 adds to the item on the pair that condenses what was found in the states with orbital angular momentum, names the document on the bound pairs with its new title, and records an open point about the references of that document; the abstract and the counts, which a program copies in, changed with the manuscript; version 4 rewrites the item on the pair that condenses in the list of what remains for the author, and adds one document to the suggested Supplemental Material; version 3 had added that item; the abstract and the counts, which a program copies in, changed with the manuscript each time; see Section 8 of this file) |
| writer | the assistant of PROJECT gq, an artificial-intelligence model (Claude, made by Anthropic), working on the author's computer at his request |
| how the three versions are made | the Markdown file is written by hand, except three blocks that a program copies into it from files written by the programs of the manuscript; the LaTeX file is made from it by the program `md2tex.py`; the PDF file is made from the LaTeX file by pdfLaTeX, run by `latexmk` |

The files of the document and the three files that are copied into it, as they were when this provenance was made
(SHA-256 is a fingerprint of the content of a file). The table of the files to upload changes whenever the figures are
drawn again, because each figure file carries the time at which it was made.

<!-- GQ:HASH manuscript/submission_information.md manuscript/submission_information.tex reports/manuscript/abstract.txt reports/manuscript/build_summary.tsv reports/manuscript/submission_files.tsv -->
```
manuscript/submission_information.md   (19347 bytes)
    sha256 71018a0bb64af66b4efdab03141a70af156546492e25f9d24ea8a5bdac494c38
manuscript/submission_information.tex   (22879 bytes)
    sha256 e46d3c5ea715d2671c05542e2b4061fb5a797a5a4c44c3754aa17be5f21fd530
reports/manuscript/abstract.txt   (2716 bytes)
    sha256 f4ac9fea8e11cb9477f2205d743b68314a30b8fcfaf86b6235fd6adf7d84f614
reports/manuscript/build_summary.tsv   (589 bytes)
    sha256 44b888c59dc6304c327d6282e326b82d114c5b78878696a9c9ee236018460125
reports/manuscript/submission_files.tsv   (1832 bytes)
    sha256 9c9dcd4c9d0e4c048f2d8811c9b1b2db53fa84dd49c171a2393a787d58a184d7
```
<!-- GQ:END -->

The command that makes the `.tex` and the `.pdf` from the `.md` (given from the top folder of the repository):

```
code/scripts/build_doc.sh manuscript/submission_information.md
```

## 2. What was asked

In the words of this file: a short file for the author with the title, the abstract, subject headings of the list
PhySH that the assistant suggests, and the files to upload. The assistant must not log in to the server of the
journal and must not submit anything. The postal address and the e-mail address of the author must not be written
anywhere.

## 3. Inputs

| input | what it was used for |
|:--|:--|
| the manuscript as built on 5 December 2026 | title, abstract, counts, the files to upload |
| the public site of the list of subject headings PhySH, read by the assistant in the browser on 5 December 2026: the pages of the headings "Gravitation", "Cosmology", "Quantum field theory", "Superfluidity" and "Hypothetical particle physics models", each with the headings below it | Section 4 of the document. Every suggested heading was seen on one of these pages, at the place that the document names |
| summaries, given by a search tool on 5 December 2026, of pages of the journal on Supplemental Material, on data availability statements and on the use of AI tools, and of the announcement of the American Physical Society of 17 June 2026 | Sections 5 and 6 of the document. The pages themselves could not be opened by the assistant (the site answers automated access with a check, which the assistant did not try to pass) |
| a test of the address of the repository without a login, on 5 December 2026 | the statement that the repository is public |
| the task of PROJECT gq | what is asked; the rule about the addresses; the rule about the submission |

## 4. Symbols used in this file

| symbol | meaning |
|:--|:--|
| $G_{\rm XXX}$ | the name that the manuscript gives to the part of its gauge group that the task of the author calls XXX: the translations together with the compact group |

## 5. Every statement of the document and the evidence for it

| statement | evidence |
|:--|:--|
| journal, kind of article, title, author, form | the task of the author and the first lines of the LaTeX file of the manuscript |
| the abstract | copied by a program from the manuscript (Section 6.1 of this file) |
| the counts | written by a program at the build of the manuscript (Section 6.1) |
| the nine suggested subject headings and the two disciplines exist in the list, at the places named | read on the pages of the list named in Section 3. That they fit the paper is the assistant's judgement |
| the table of the files to upload | written by the program that makes the folder (Section 6.2); the folder was compiled by itself, and the number of its pages was compared with that of the manuscript, by the script that builds the manuscript |
| the eight files suggested as Supplemental Material | they are the seven documents of the project with derivations and the MASTER provenance. That these eight are the right choice is a suggestion |
| the statement that the six earlier documents use the letters of the manuscript | for each of them a program of the project (`manuscript_symbols.py`) listed every letter of its mathematics, the list was read, and the letters that stood for a second thing were changed; each document has a note of its new version, and the MASTER provenance of the project, version 8, records the whole |
| the Data Availability statement of the manuscript; that the repository is public | the text of the manuscript; the test named in Section 3 |
| what the policy of the journal asks about AI tools | summaries given by a search tool (Section 3). **Not read on the pages of the journal** |
| the list of what remains for the author | each item is a place where the manuscript or the letter carries a placeholder, or a decision that the task reserves for the author |
| what the assistant did not do | a statement about the assistant's own actions in this work |

## 6. The programs

### 6.1 The abstract and the counts

The program that makes the Markdown form of the manuscript writes both files. The abstract is the text between
`\begin{abstract}` and `\end{abstract}` of the LaTeX file, with the abbreviations of the preamble written out.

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

The two files it wrote at the last build of the manuscript:

<!-- GQ:FILE reports/manuscript/abstract.txt -->
File `reports/manuscript/abstract.txt`:

```
lines    25
bytes    2716
sha256   f4ac9fea8e11cb9477f2205d743b68314a30b8fcfaf86b6235fd6adf7d84f614
```

~~~~
We ask how far a quantized fermion field, the gauge principle and the condensates of that field carry toward a quantum
theory that contains gravitation, in a setting small enough for every statement to be checked by a computer program.
Flat space-time is the space M31 of the Hermitian bi-quaternions. Its Lorentz group $\mathrm{SL}(2,\mathbb{C})$ is the
group of the unit bi-quaternions, which lies inside the Moufang loop of the unit bi-octonions, the Lorentz super-loop;
the eight remaining directions of that loop turn as an isospin doublet of spinors. The hypothesis that these
directions are realized as an isodoublet of anticommuting Dirac fields defines the dark spinor, a field without
charges of the Standard Model. Its gauge group is
$\mathrm{SL}(2,\mathbb{C})\ltimes[\mathbb{R}^{3,1}\times\mathrm{SU}(2)_{\mathrm{I}}\times\mathrm{U}(1)_{\mathrm{N}}]$.
Making $\mathrm{SL}(2,\mathbb{C})$ local reproduces E. A. Lord's gauge derivation of general relativity; ten of its
printed relations are corrected here by exact computer algebra. With a Lagrangian the theory is that of Einstein and
Cartan, and torsion leaves the contact term
$+\tfrac{3}{16}\kappa_{\mathrm{E}}\,\mathcal{J}_{\mathrm{ax}}^{I}\,\mathcal{J}_{\mathrm{ax}\,I}$. A quartic
self-interaction breaks $\mathrm{SU}(2)_{\mathrm{I}}$ to a custodial $\mathrm{U}(1)$ whose massless gauge boson, the
zeugon, attracts the two members of the doublet and binds them. The condensation of their pairs of spin zero into a
superfluid is treated, in a model with one pairing coupling, by the methods of Hubbard and Stratonovich, of Cornwall,
Jackiw and Tomboulis, and of Kohn and Sham, which agree. The forces of the model between two dark spinors are
computed. They do not select the pair of spin zero: for slow particles a pair of spin one is bound more strongly, at
short distance a tensor force of the heavy gauge bosons makes the lowest state depend on the cutoff, and at the
density of our benchmark the self-interaction favours pairs of like members. That the pair of spin zero condenses is
an assumption. We compute the motion of the pair field, the masses given to the gauge bosons, the expanding universe
filled with the superfluid, and static balls with the largest mass $1.24\,M_{\mathrm{Pl}}^3/\mathsf{k}_{\max}^2$
($\mathsf{k}_{\max}$: the momentum cutoff). All vacuum energies of the first potential are negative. A second
potential has a light axial mode of twice the mass parameter of the dark spinor; for a cutoff near the Planck mass it
acts as thawing dark energy, compatible with the surveys of 2026 at stated costs. The gravitational field itself is
not quantized here; what is classical and what is quantum is stated for every result.
~~~~
<!-- GQ:END -->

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

### 6.2 The folder of the files to upload

<!-- GQ:FILE code/python/manuscript_submission.py -->
File `code/python/manuscript_submission.py`:

```
lines    106
bytes    5095
sha256   2a4d3b1d776b05c6b33cd5374ca52266334b920409163543f3cf2bb421eac5a0
```

~~~~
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
~~~~
<!-- GQ:END -->

The table it wrote at the last build:

<!-- GQ:FILE reports/manuscript/submission_files.txt -->
File `reports/manuscript/submission_files.txt`:

```
lines    42
bytes    2252
sha256   404fce70265024b08e593cbcecc2429e6a694165247c7a9fc5e01021e56d7f0f
```

~~~~
toward_quantum_gravity.tex
    made from: manuscript/toward_quantum_gravity.tex, with the list of references of manuscript/toward_quantum_gravity.bbl put in
    283010 bytes, sha256 97246729ca3cf9ecb3751c61c98b05c56d2be5a2c51f9bd5537a88ec6bb7a211
fig01.pdf
    made from: figures/ms_first_breaking.pdf (Figure 1)
    24701 bytes, sha256 9b2fc669cf27891ffc24bebb9166ad020b9d24e2e0f720010bc053ddbe02c0bc
fig02.pdf
    made from: figures/ms_pair_spin.pdf (Figure 2)
    21612 bytes, sha256 f0d8f428e2f5011d3e061c0212bee952d85b8b1cb080e04f8f2d16bf0a63ea38
fig03.pdf
    made from: figures/ms_pair_orbital.pdf (Figure 3)
    26860 bytes, sha256 0b46a7bbd876e1311d7455ca6d3ba4f98563b26fff52862be6720c4c47d6096e
fig04.pdf
    made from: figures/ms_superfluid_potentials.pdf (Figure 4)
    30245 bytes, sha256 b5f8ffdd2c3f15ffdb749ef37259c1d3b6f91888ce5f5e7ea69e81705d78681d
fig05.pdf
    made from: figures/ms_amplitude_kernel.pdf (Figure 5)
    20791 bytes, sha256 db4ac4c9d00f3435012d54dcdf643c36aa82b67a3ce97fdac8ee657ac80948ec
fig06.pdf
    made from: figures/ms_gap_oscillation.pdf (Figure 6)
    41341 bytes, sha256 3b438de36b8c6d64371b0e404564a9b2b40df7cda5a01794c510947e4da6604b
fig07.pdf
    made from: figures/ms_zeugon_pairing.pdf (Figure 7)
    22870 bytes, sha256 1eff4178a5d3be75eb0538df45a7b84c6a7bdd350cccafc7fb2099b785abfb3a
fig08.pdf
    made from: figures/ms_flrw_superfluid.pdf (Figure 8)
    19732 bytes, sha256 034141f61adf4d942b600b33aaa009b92357e2da29c577ea805633cc890bc6e1
fig09.pdf
    made from: figures/ms_mass_radius.pdf (Figure 9)
    27742 bytes, sha256 7971de15e87c2e8cb002f5a3fb624b680ea65903eff6c6b6fd3d75ba9f03cf65
fig10.pdf
    made from: figures/ms_ball_profile.pdf (Figure 10)
    21249 bytes, sha256 35573dd8abe3c3ed96206b2aa11239120f59494edcb8c9eeaafbee07584fa829
fig11.pdf
    made from: figures/ms_dark_energy_w.pdf (Figure 11)
    25665 bytes, sha256 29813c2ca5731eba50e9a41fa0780f5a2622ed346e546d75c10c27651ebc5a30
fig12.pdf
    made from: figures/ms_w0_wa.pdf (Figure 12)
    27014 bytes, sha256 9854e2bfe8b77ff7bc6777558f5cc070ab0eea2474b095c99be47ebb3b139d53
fig13.pdf
    made from: figures/ms_axial_start.pdf (Figure 13)
    24943 bytes, sha256 3d346db20b790d189a8310b541983c43355bbd8cc4f6a26a975d0d833dc439b1
~~~~
<!-- GQ:END -->

The script that runs both programs, compiles the manuscript, and compiles the folder by itself as a test:

<!-- GQ:FILE code/scripts/build_manuscript.sh -->
File `code/scripts/build_manuscript.sh`:

```
lines    103
bytes    4993
sha256   58c08a23b7a527c87f3e4f450a93125d1d3b4522ea48d17c423f512f8202921c
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# build_manuscript.sh -- PROJECT gq, item [8]: make the manuscript
# "Toward Quantum Gravity" (REVTeX 4.2, for Physical Review D) in its three
# forms .tex, .pdf and .md, and the folder of the files to upload.
#
# USE (from any folder, after code/scripts/run_all.sh):
#     code/scripts/build_manuscript.sh
#
# WHAT IT DOES
#   1. python3 code/python/manuscript_numbers.py
#        reads every number of the manuscript from the result tables of the
#        programs and writes reports/manuscript/numbers_registry.tsv;
#   2. python3 code/python/manuscript_make.py
#        joins the source parts manuscript/src/part*.tex, puts the numbers in,
#        refuses any decimal number typed by hand, and writes
#        manuscript/toward_quantum_gravity.tex and
#        reports/manuscript/numbers_used.tsv;
#   3. latexmk (pdflatex and BibTeX, style apsrev4-2) in
#        build/latex/toward_quantum_gravity/, with a time limit of 360 seconds
#        (HARD RULE 0 of the project); the PDF and the list of references
#        (.bbl) are copied next to the .tex;
#   4. checks the LaTeX log: it fails if there is an error, an undefined
#        reference or citation, or an undefined control sequence, and reports
#        the number of pages and of overfull-box warnings;
#   5. python3 code/python/tex2md.py
#        writes manuscript/toward_quantum_gravity.md, the Markdown form of the
#        same text (numbers of sections, equations, tables, figures and
#        references are taken from the files that LaTeX wrote, so they are the
#        numbers of the PDF);
#   6. python3 code/python/manuscript_submission.py
#        makes the folder manuscript/submission/: the files that the author
#        uploads to the journal, with simple names (the .tex with the list of
#        references put in, fig01.pdf ... fig11.pdf); the script then compiles
#        that folder once by itself, as a test that nothing is missing, and
#        compares the number of pages.  Nothing is uploaded: the author
#        submits himself.
#
# REQUIREMENTS: python3 (3.10 or later), a TeX Live with latexmk, pdflatex,
# bibtex and REVTeX 4.2, and the program timeout.
# -----------------------------------------------------------------------------
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
name=toward_quantum_gravity
out="build/latex/$name"
mkdir -p "$out"

python3 code/python/manuscript_numbers.py > "$out/manuscript_numbers.stdout"
tail -1 "$out/manuscript_numbers.stdout"
python3 code/python/manuscript_make.py

compile() {   # compile() DIRECTORY-OF-THE-TEX OUTPUT-DIRECTORY
  local src="$1" dst="$2"
  TEXINPUTS="$root:$root/$src:" BIBINPUTS="$root/$dst:$root/$src:" \
    timeout -k 10 360 latexmk -pdf -bibtex -interaction=nonstopmode -halt-on-error \
    -output-directory="$dst" "$src/$name.tex" > "$dst/latexmk.stdout" 2>&1
}
check_log() { # check_log LOGFILE WHAT
  local log="$1" what="$2"
  if grep -q -E "undefined references|Undefined control sequence|Reference .* undefined|Citation .* undefined|multiply defined" "$log"; then
    echo "build_manuscript: undefined or multiply defined references or commands in $what:" >&2
    grep -E "undefined|Undefined|multiply" "$log" | sort | uniq | head -30 >&2
    return 1
  fi
}

if ! compile manuscript "$out"; then
  echo "build_manuscript: LaTeX FAILED (log: $out/$name.log)" >&2
  grep -n -A6 "^!" "$out/$name.log" | head -60 >&2 || true
  exit 1
fi
cp "$out/$name.pdf" "manuscript/$name.pdf"
cp "$out/$name.bbl" "manuscript/$name.bbl"
check_log "$out/$name.log" "the manuscript"
pages="$(pdfinfo "manuscript/$name.pdf" 2>/dev/null | awk '/^Pages/{print $2}')"
over="$(grep -c "Overfull" "$out/$name.log" || true)"
echo "build_manuscript: manuscript/$name.pdf ($pages pages, $over overfull-box warnings)"

python3 code/python/tex2md.py

# ---- the folder of the files to upload ----------------------------------------
sub="manuscript/submission"
mkdir -p "$sub"
rm -f "$sub"/fig??.pdf "$sub/$name.tex"
python3 code/python/manuscript_submission.py "$sub"
subout="build/latex/${name}_submission"
rm -rf "$subout"
mkdir -p "$subout"
if ! ( cd "$sub" && TEXINPUTS=".:" timeout -k 10 360 latexmk -pdf -interaction=nonstopmode -halt-on-error \
        -output-directory="$root/$subout" "$name.tex" > "$root/$subout/latexmk.stdout" 2>&1 ); then
  echo "build_manuscript: the folder $sub does NOT compile by itself (log: $subout/$name.log)" >&2
  grep -n -A6 "^!" "$subout/$name.log" | head -40 >&2 || true
  exit 1
fi
check_log "$subout/$name.log" "the folder $sub"
subpages="$(pdfinfo "$subout/$name.pdf" 2>/dev/null | awk '/^Pages/{print $2}')"
if [ "$subpages" != "$pages" ]; then
  echo "build_manuscript: the folder $sub gives $subpages pages, the manuscript $pages" >&2
  exit 1
fi
echo "build_manuscript: $sub compiles by itself ($subpages pages, the same as the manuscript); files:"
ls "$sub" | sed 's/^/    /'
~~~~
<!-- GQ:END -->

Its output at the last build:

<!-- GQ:FILE reports/manuscript/build_manuscript.out.txt -->
File `reports/manuscript/build_manuscript.out.txt`:

```
lines    36
bytes    1746
sha256   512d361c32b11dca271e00d9508abed25c4caf141fe043e7f64aa087148e0f0c
```

~~~~
766 aliases; table: reports/manuscript/numbers_registry.tsv
manuscript_make: wrote manuscript/toward_quantum_gravity.tex from 6 source parts
manuscript_make: 658 numbers put in (569 different aliases); no decimal number is typed by hand
manuscript_make: table of the numbers: reports/manuscript/numbers_used.tsv
build_manuscript: manuscript/toward_quantum_gravity.pdf (43 pages, 0 overfull-box warnings)
tex2md: wrote manuscript/toward_quantum_gravity.md: 13 sections, 4 appendices, 136 displayed equations, 13 figures, 13 tables, 63 references; all 122 labels have the numbers that LaTeX gave them
manuscript_submission: wrote manuscript/submission/toward_quantum_gravity.tex (list of references put in) and 13 figures:
    fig01.pdf  <-  figures/ms_first_breaking.pdf
    fig02.pdf  <-  figures/ms_pair_spin.pdf
    fig03.pdf  <-  figures/ms_pair_orbital.pdf
    fig04.pdf  <-  figures/ms_superfluid_potentials.pdf
    fig05.pdf  <-  figures/ms_amplitude_kernel.pdf
    fig06.pdf  <-  figures/ms_gap_oscillation.pdf
    fig07.pdf  <-  figures/ms_zeugon_pairing.pdf
    fig08.pdf  <-  figures/ms_flrw_superfluid.pdf
    fig09.pdf  <-  figures/ms_mass_radius.pdf
    fig10.pdf  <-  figures/ms_ball_profile.pdf
    fig11.pdf  <-  figures/ms_dark_energy_w.pdf
    fig12.pdf  <-  figures/ms_w0_wa.pdf
    fig13.pdf  <-  figures/ms_axial_start.pdf
manuscript_submission: table of the files: reports/manuscript/submission_files.tsv
build_manuscript: manuscript/submission compiles by itself (43 pages, the same as the manuscript); files:
    fig01.pdf
    fig02.pdf
    fig03.pdf
    fig04.pdf
    fig05.pdf
    fig06.pdf
    fig07.pdf
    fig08.pdf
    fig09.pdf
    fig10.pdf
    fig11.pdf
    fig12.pdf
    fig13.pdf
    toward_quantum_gravity.tex
~~~~
<!-- GQ:END -->

### 6.3 The programs that make the three versions of the document and of this file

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

1. What the submission form of the journal asks for, and in which form, was not seen by the assistant. The document
   is written from the task of the author and from summaries of the journal's pages.
2. The policies of the journal (Supplemental Material, data availability, AI tools) are known to the assistant only
   from summaries given by a search tool.
3. That the suggested subject headings are the best ones is a judgement, not a result.
4. Whether the journal accepts the seven suggested files as Supplemental Material, in their length and form, was not
   looked up.

## 8. Corrections and incidents

| what happened | what was done |
|:--|:--|
| A first draft of the document gave the numbers of pages of the six records of the earlier documents, typed by hand from a build log | Removed before the first build: the numbers change when those files are built again, and the document does not need them |
| The address that the assistant first tried for a search of the list of subject headings does not exist on its site | The headings were then read on the pages of the list itself |
| Version 1 of the document said that the six earlier documents still used some old letters, and listed among the things that remain for the author the decision whether they should be brought into line | That work was done a few hours later, on 5 December 2026, under rule 8 of the task. Version 2 says so in its Section 5, and item 8 of its Section 7 is no longer a decision. Nothing else in the document changed |
| Version 3 (5 December 2026): the manuscript was corrected after the assistant found a false sentence in it about the forces between two dark spinors (the account is in the provenance file of the manuscript). The abstract changed with it, and the counts (40 pages, 12 tables, 603 numbers, 143 exact checks) | The abstract and the counts of this document are copied in by a program, so they changed by themselves. One item was added by hand to the list of what remains for the author: the decision about the pair that condenses, which the correction leaves to him |
| Version 4 (5 December 2026): that item of version 3 said that the pair of the paper "is what the forces of the model produce at low density". The sentence was false: it had been written after a comparison of the pairs of spin zero only, and a pair of spin one of the same two members is bound more strongly (the account is in the provenance file of the manuscript). The manuscript was corrected again; the abstract changed with it, and the counts (41 pages, 12 figures, 13 tables, 641 numbers, 161 exact checks) | The abstract and the counts are copied in by a program. The item was rewritten by hand; the document on the bound pairs, written on the same day, was added to the suggested Supplemental Material |
| Version 5 (5 December 2026): the states of two slow dark spinors with orbital angular momentum were computed, and the manuscript received a paragraph and a figure on them; the abstract changed with it, and the counts (43 pages, 13 figures, 13 tables, 658 numbers, 164 exact checks). While this version was prepared the assistant saw that the eleven references of the document on the bound pairs, which version 4 had added to the suggested Supplemental Material, are not in the reference list of the manuscript, although the journal asks for that | The abstract and the counts are copied in by a program. By hand: the title of the document on the bound pairs in the table of the Supplemental Material; a paragraph "One point is open here" below that table, which says what is missing and that it is the next thing the assistant does; and four sentences added to the item on the pair that condenses in the list of what remains for the author |
| Version 6 (5 December 2026): the eleven references of the document on the bound pairs were compared with records, added to the bibliography of the manuscript and cited in it (the account is in the provenance file of the manuscript); the manuscript has 63 references | The counts of this document are copied in by a program. By hand: the paragraph below the table of the Supplemental Material, which had named the open point, now says that it is closed, and names the one entry that the search confirmed only through a citation |

## 9. How the document meets the rules of the project

| rule (in brief) | how it is met, or where it is not |
|:--|:--|
| 1: a provenance file | this file |
| 2: nothing invented | the abstract, the counts and the table of the files are copied by a program; every suggested heading was seen in the list; what was read only in summaries is marked |
| 3: Markdown, LaTeX and PDF versions | the document and this file each exist as `.md`, `.tex` and `.pdf` |
| 4 and 10: complete in itself | the document can be read alone. By its nature it names the files that the author uploads |
| 5: pushed at once | committed and pushed to the repository of the project when made |
| 8: unique symbols | one symbol, with its meaning in the registry of the project |
| 9: source code, executed, with provenance | Section 6 |
| the task: no postal address, no e-mail address; no login, no submission | none is written; the assistant did not log in and did not submit |
