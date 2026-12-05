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
