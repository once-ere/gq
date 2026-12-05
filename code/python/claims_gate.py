#!/usr/bin/env python3
"""
claims_gate.py  --  PROJECT gq: the build gate of the hard rules E1 to E6.

THE RULES THAT THIS PROGRAM ENFORCES (words of the owner of the project, 5 December 2026; in his first
list of that day they had the numbers 11 to 16)
    E1. No claim without a check ID.  Every physics statement in a document (a formula, a sign,
        "X does not act in channel Y", a number) must cite the ID of a program check that tests
        exactly that statement.  If no check exists, the sentence is written as "NOT COMPUTED" or
        left out.
    E2. A claims ledger.  One file lists every claim with its status: computed (with check ID and
        commit), cited (with reference and page), or assumed (stated as an assumption in the text).
        No other status is allowed.
    E3. A build gate.  A script runs before every build and fails the build if any claim in the
        .tex has no ledger entry.
    E4. Negative claims get special treatment: each one needs an explicit computation showing the
        zero, in two independent languages.
    E6. Checks come before text.  The order is always program, then verified output, then sentence.
    (Rule E5, the audit by separate reviewers, is not a program; the reviewers receive the text and
    the rows of the ledger that this program prints with the option --rows.)

WHAT THIS PROGRAM CAN AND CANNOT DO
    It tests the form: that every claim has a row, that the cited checks exist with their verdicts
    in an older commit, that every number is the entry of the table that the row names, that a claim
    with a negation has evidence in two languages, that a text quoted from a check or from a table
    stands there word for word.  It cannot test whether the words of a claim say exactly what the
    cited check tests.  That comparison is the work of the separate reviewers of rule E5; in their
    first reading of the handoff of this project they found it wanting for more than half of the
    claims, although this gate had passed.  A passing gate is necessary and far from sufficient.

HOW A DOCUMENT IS WRITTEN (the Markdown master of a document)
    [[c:ID]] a statement of physics or mathematics [[/c]]      a CLAIM; ID is its name in the ledger
    [[d]] a definition of a symbol or of a term [[/d]]          a DEFINITION (it asserts nothing)
    [[n]] ... NOT COMPUTED ... [[/n]]                           a statement that no check supports;
                                                                it must contain the words NOT COMPUTED
    <!-- DEFINITIONS -->  ...  <!-- END DEFINITIONS -->                    a region of definitions (for example
                                                                the table of the symbols)
    A span must lie inside one paragraph, one item of a list or one row of a table.

THE LEDGER (claims/LEDGER.tsv; one file for the whole project; columns separated by tabs)
    claim      the ID of the claim (unique in the project)
    document   the Markdown file that contains it
    status     COMPUTED, CITED or ASSUMED
    evidence   items separated by " ;; ":
                 chk|ID|FILE                  the check ID is recorded as "verified" in FILE (a table of
                                              checks with the columns id and verdict, or the saved
                                              output of a program)
                 chk|ID|FILE|VERDICT          the same with another verdict than "verified" (for example
                                              "holds as printed" in the tables of the checks of Lord's
                                              paper, or "true" for the last line "ALL CHECKS PASS: true"
                                              of a program)
                 num|PRINTED|FORMAT|FILE|ROW|COLUMN
                                              the number PRINTED in the claim is the entry of the result
                                              table FILE in the row whose first column is ROW (COLUMN is
                                              empty for a table "quantity, value"), written with FORMAT
                                              (%.4f and the like, or sciN for a mantissa with N decimals
                                              times a power of ten, written m\\times10^{e}; the prefix
                                              abs: takes the size of the number, when the text gives
                                              the sign in words)
                 ari|PRINTED|FORMAT|EXPRESSION a number that follows by the arithmetic EXPRESSION
                 par|PRINTED|WHY              a number that is a chosen parameter, not a result
                 cite|REFERENCE|PAGE          for the status CITED
               A vertical bar inside a cell is written {bar}.
    commit     the commit of the repository in which FILE holds the evidence
    sha        the first 16 hexadecimal digits of the SHA-256 of the text of the claim
    text       the text of the claim (for the reader of the ledger)
    checks_say for the reader of the ledger: what each cited check tests, in the words in which the
               program that made the check records it: all cells of its row in the table of checks
               except its name and its verdict, or the rest of its line in a saved output
               (filled in by this program with --rows)

WHAT THE GATE TESTS, FOR ONE DOCUMENT (it prints every failure and ends with the exit code 1)
    G1  every claim of the document has exactly one row in the ledger, and the ledger has no row
        for a claim that the document does not contain;
    G2  the status is one of the three; COMPUTED has at least one item chk or num; CITED has an item
        cite with a reference and a page; the text of an ASSUMED claim contains "assum";
    G3  the text of the claim is the text for which the row was written (the sha agrees);
    G4  rule E6: the commit of the row is an ancestor of the present commit, and at that commit every
        cited check stands in its file with the verdict "verified";
    G5  every number with a decimal point or a power of ten in a claim is covered by an item num,
        ari or par, and the items num and ari reproduce the printed number from the table;
    G6  rule E4: a claim whose text contains a negation (not, no, never, neither, nothing, cannot,
        vanishes, is zero, massless, negligible, unbound) has evidence from two different languages:
        verified checks, or the same number in the result tables of two programs;
    G7  outside the spans the text contains no formula with a relation sign, no number with a
        decimal point and none of the wordings "does not act", "vanishes", "is zero", "negligible",
        "massless", "no force", "not bound": such text is a claim without a ledger entry;
    G8  a span [[n]] contains the words NOT COMPUTED;
    G9  a text in code font inside a claim (between two grave accents) is a quotation: it must stand
        word for word in the evidence of the claim, as the name of a row or of a column of a cited
        table, as the name of a cited file, or inside what a cited check records about itself.

USE (from the top folder of the repository)
    python3 code/python/claims_gate.py DOCUMENT.md                    the gate alone
    python3 code/python/claims_gate.py DOCUMENT.md --render OUT.md    also writes the printed text
    python3 code/python/claims_gate.py DOCUMENT.md --rows             prints the ledger rows of the document
    Python 3.10 or later, standard library only; the program git must be installed.
    Listings, code, quotations (lines that begin with ">") and headings are not examined: a
    listing is a record that the document prints, not a statement that it makes.

USE (from the top folder of the repository)
    python3 code/python/claims_gate.py FILE.md                 test; exit code 1 if the gate fails
    python3 code/python/claims_gate.py FILE.md --render OUT.md also write the text for the converter:
                                                               each claim followed by [ID: its checks]
    python3 code/python/claims_gate.py FILE.md --rows          print a ledger row for every claim
                                                               (sha and text filled in; the evidence
                                                               of rows that exist is kept)
    Python 3.10 or later, standard library only; the program git must be installed.
"""
from __future__ import annotations

import csv
import hashlib
import math
import re
import subprocess
import sys
from pathlib import Path

LEDGER = Path("claims/LEDGER.tsv")
COLUMNS = ["claim", "document", "status", "evidence", "commit", "sha", "text", "checks_say"]
SEP = " ;; "
FENCE = "~~~~"

RELATION = re.compile(r"=|<|>|\\approx|\\simeq|\\sim\b|\\to\b|\\propto|\\leq?\b|\\geq?\b|\\neq?\b|\\equiv|\\ll\b|\\gg\b")
DECIMAL = re.compile(r"(?<![\w.,:/\\-])-?\d+\.\d+(?:\\times10\^\{-?\d+\})?(?![\w:/]|\.\d)|(?<![\w.])-?\d+\\times10\^\{-?\d+\}")
# Negative statements.  OUTSIDE the spans only wordings that are statements of physics by themselves are
# searched for (the text of a document also tells of people and of work, with ordinary negations).  INSIDE a
# claim every negation counts: a claim that denies something needs checks in two languages (rule E4).
NEGATIVE_OUTSIDE = re.compile(
    r"\b(does not act|do not act|vanish\w*|is zero|are zero|equals zero|equal to zero|negligible|massless|"
    r"no (?:force|term|element|effect|contribution|coupling|charge|candidate|direct term|exchange term|bound state)|"
    r"not bound|unbound)\b", re.IGNORECASE)
NEGATIVE_INSIDE = re.compile(
    r"\b(not|no|never|neither|nor|none|nothing|cannot|vanish\w*|is zero|are zero|equals zero|equal to zero|"
    r"negligible|massless|unbound)\b", re.IGNORECASE)
NAMES_WITH_NUMBERS = re.compile(
    r"(GPT|REVTeX|[Ff]able|Python|WolframScript|Mathematica|macOS|Darwin|rustc|cargo|pdfTeX|latexmk|Latexmk|version|Version)[ -]?\d+(?:\.\d+)*"
    r"|(?:Sections?|Definitions?|Theorems?|Lemmas?|Tables?|Figures?) \d+(?:\.\d+)*(?:(?:,| and| to|, and)(?: its)?(?: Theorem| Definition)? \d+(?:\.\d+)*)*|\b\d{1,2}:\d\d(?::\d\d(?:\.\d+)?)?\b|\b[0-9a-f]{7,40}\b")


class GateError(Exception):
    pass


def cells_of(item: str) -> list[str]:
    """The cells of one item of evidence.  A vertical bar inside a cell (some names of table rows contain
    one) is written {bar} in the ledger."""
    return [c.replace("{bar}", "|") for c in item.split("|")]


def sha16(text: str) -> str:
    return hashlib.sha256(" ".join(text.split()).encode("utf-8")).hexdigest()[:16]


def git(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], capture_output=True, text=True)


def file_at(commit: str, path: str) -> str | None:
    out = git("show", f"{commit}:{path}")
    return out.stdout if out.returncode == 0 else None


def language_of(path: str) -> str:
    name = path.lower()
    for key, lang in (("wolfram", "Wolfram"), ("rust", "Rust"), ("python", "Python")):
        if key in name:
            return lang
    return "unknown"


def check_verified(content: str, check_id: str, verdict: str = "verified") -> bool:
    """True if the check stands in the content with the verdict (by default 'verified'; the tables of the
    checks of Lord's paper use verdicts such as 'holds as printed', and some programs end with a line such
    as 'ALL CHECKS PASS: true', which is cited as the check 'ALL CHECKS PASS' with the verdict 'true')."""
    for line in content.split("\n"):
        cells = [c.strip().strip('"') for c in line.split("\t")]
        if len(cells) >= 2 and cells[0] == check_id and any(c == verdict for c in cells[1:]):
            return True
        if verdict == "verified":
            if re.match(rf"\s*(?:check\s+)?{re.escape(check_id)}\b[:\s].*\bverified\b", line) and "FAILS" not in line:
                return True
        elif re.match(rf"\s*{re.escape(check_id)}\s*:?\s*{re.escape(verdict)}\s*$", line):
            return True
    return False


def check_description(content: str, check_id: str) -> str:
    """What the program records about the check: the cell 'what' of a table of checks, or the rest of the
    line of a saved output."""
    for line in content.split("\n"):
        cells = [c.strip().strip('"').replace('""', '"') for c in line.split("\t")]
        if len(cells) >= 2 and cells[0] == check_id:
            verdicts = ("verified", "found", "true", "True")
            keep = [c for c in cells[1:] if c and c not in verdicts and not c.startswith(("FAILS as", "holds as"))
                    and not re.fullmatch(r"[-+0-9.eE]+", c)]
            return "; ".join(keep)
        m = re.match(rf"\s*(?:check\s+)?{re.escape(check_id)}\b[:\s]+(.*)", line)
        if m:
            return " ".join(m.group(1).split())
    return ""


def table_entry(content: str, row: str, column: str) -> float:
    rows = [ln.split("\t") for ln in content.split("\n") if ln.strip()]
    rows = [[c.strip().strip('"').replace('""', '"') for c in r] for r in rows]
    hits = [r for r in rows[1:] if r and r[0] == row]
    if len(hits) != 1:
        raise GateError(f"{len(hits)} rows with the first column {row!r}")
    if not column:
        return float(hits[0][1])
    return float(hits[0][rows[0].index(column)])


def fmt_number(value: float, fmt: str) -> str:
    if fmt.startswith("abs:"):                       # the size of a number whose sign the text gives in words
        return fmt_number(abs(value), fmt[4:])
    if fmt.startswith("sci"):
        digits = int(fmt[3:] or 0)
        mant, expo = f"{value:.{digits}e}".split("e")
        return f"{mant}\\times10^{{{int(expo)}}}"
    return fmt % value


def read_ledger() -> list[dict[str, str]]:
    if not LEDGER.exists():
        return []
    with open(LEDGER, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def examined_text(lines: list[str]) -> tuple[str, list[int]]:
    """The text that the gate examines, as one string, and for every character its line number.
    Lines of listings, code, quotations, headings, markers and regions of definitions are replaced
    by empty lines (so that no span can run across them)."""
    out, where = [], []
    fence = code = define = False
    for no, line in enumerate(lines, 1):
        stripped = line.strip()
        keep = True
        if stripped == FENCE:
            fence = not fence; keep = False
        elif stripped.startswith("```"):
            code = not code; keep = False
        elif stripped == "<!-- DEFINITIONS -->":
            define = True; keep = False
        elif stripped == "<!-- END DEFINITIONS -->":
            define = False; keep = False
        elif fence or code or define:
            keep = False
        elif stripped.startswith(">") or stripped.startswith("#") or re.fullmatch(r"<!--.*-->", stripped):
            keep = False
        elif no <= 3 and (stripped.startswith("Author:") or stripped.startswith("Date:")):
            keep = False
        elif re.fullmatch(r"\|[:\-| ]+\|", stripped):
            keep = False
        text = line if keep else ""
        out.append(text + "\n")
        where.extend([no] * (len(text) + 1))
    return "".join(out), where


SPAN = re.compile(r"\[\[(c:[A-Za-z0-9_.-]+|d|n)\]\](.*?)\[\[/(c|d|n)\]\]", re.S)


def spans_of(text: str, where: list[int], name: str) -> list[dict]:
    spans = []
    for m in SPAN.finditer(text):
        kind = m.group(1)[0]
        if kind != m.group(3):
            raise GateError(f"{name}:{where[m.start()]}: a span [[{m.group(1)}]] is closed by [[/{m.group(3)}]]")
        body = m.group(2)
        if "\n\n" in body or "[[" in body:
            raise GateError(f"{name}:{where[m.start()]}: a span runs across the end of a paragraph, or contains another span")
        spans.append({"kind": kind, "id": m.group(1)[2:] if kind == "c" else "", "text": " ".join(body.split()),
                      "start": m.start(), "end": m.end(), "line": where[m.start()]})
    rest = SPAN.sub(lambda m: " " * (m.end() - m.start()), text)
    stray = re.search(r"\[\[/?(c:[^\]]*|c|d|n)\]\]", rest)
    if stray:
        raise GateError(f"{name}:{where[stray.start()]}: a span mark without its partner: {stray.group(0)}")
    return spans


def numbers_in(text: str) -> list[str]:
    cleaned = re.sub(r"`[^`]*`", " ", text)
    cleaned = NAMES_WITH_NUMBERS.sub(" ", cleaned)
    cleaned = re.sub(r"[\[(]\d+\.\d+[a-z]?[\])]", " ", cleaned)        # labels of equations such as (4.14)
    return [m.group(0) for m in DECIMAL.finditer(cleaned)]


def gate(doc: Path) -> tuple[list[str], list[dict], dict[str, dict[str, str]]]:
    """Returns the list of failures, the spans, and the ledger rows of the document by claim."""
    name = str(doc)
    lines = doc.read_text(encoding="utf-8").split("\n")
    text, where = examined_text(lines)
    spans = spans_of(text, where, name)
    failures: list[str] = []
    ledger = [r for r in read_ledger() if r["document"] == name]
    rows: dict[str, dict[str, str]] = {}
    for r in ledger:
        if r["claim"] in rows:
            failures.append(f"G1 the ledger has two rows for the claim {r['claim']}")
        rows[r["claim"]] = r
    all_ids = [r["claim"] for r in read_ledger()]
    for cid in {c for c in all_ids if all_ids.count(c) > 1}:
        failures.append(f"G1 the claim ID {cid} occurs more than once in the ledger")
    claims = [s for s in spans if s["kind"] == "c"]
    seen: set[str] = set()
    for s in claims:
        cid = s["id"]
        if cid in seen:
            failures.append(f"G1 {name}:{s['line']}: the claim ID {cid} is used twice in the document")
        seen.add(cid)
        row = rows.get(cid)
        if row is None:
            failures.append(f"G1 {name}:{s['line']}: the claim {cid} has no row in the ledger")
            continue
        status = row["status"]
        items = [cells_of(i) for i in row["evidence"].split(SEP) if i.strip()]
        kinds = [i[0] for i in items]
        if status not in ("COMPUTED", "CITED", "ASSUMED"):
            failures.append(f"G2 claim {cid}: the status {status!r} is not allowed")
        if status == "COMPUTED" and not ({"chk", "num"} & set(kinds)):
            failures.append(f"G2 claim {cid}: COMPUTED without a check or a number from a result table")
        if status == "CITED" and not any(i[0] == "cite" and len(i) == 3 and i[1].strip() and i[2].strip() for i in items):
            failures.append(f"G2 claim {cid}: CITED without a reference and a page")
        if status == "ASSUMED" and "assum" not in s["text"].lower():
            failures.append(f"G2 claim {cid}: ASSUMED, but its text does not say that it is an assumption")
        if row["sha"] != sha16(s["text"]):
            failures.append(f"G3 claim {cid} ({name}:{s['line']}): the text of the claim is not the text of the ledger row "
                            f"(sha {sha16(s['text'])} against {row['sha']})")
        commit = row["commit"].strip()
        needs_commit = any(k in ("chk", "num") for k in kinds)
        if needs_commit:
            if not commit or git("cat-file", "-e", commit + "^{commit}").returncode != 0:
                failures.append(f"G4 claim {cid}: the commit {commit!r} does not exist")
                continue
            if git("merge-base", "--is-ancestor", commit, "HEAD").returncode != 0:
                failures.append(f"G4 claim {cid}: the commit {commit} of the evidence is not an ancestor of the present commit")
        languages: set[str] = set()
        covered: set[str] = set()
        quotable: list[str] = []
        for item in items:
            try:
                if item[0] == "chk":
                    check_id, path = item[1], item[2]
                    verdict = item[3] if len(item) > 3 else "verified"
                    content = file_at(commit, path)
                    if content is None:
                        failures.append(f"G4 claim {cid}: {path} does not exist at the commit {commit}")
                    elif not check_verified(content, check_id, verdict):
                        failures.append(f"G4 claim {cid}: the check {check_id} is not recorded as {verdict!r} in {path} at {commit}")
                    else:
                        languages.add(language_of(path))
                        quotable.append(check_description(content, check_id))
                        quotable.append(Path(path).name)
                elif item[0] == "num":
                    _, printed, fmt, path, rowkey, column = item
                    content = file_at(commit, path)
                    if content is None:
                        failures.append(f"G5 claim {cid}: {path} does not exist at the commit {commit}")
                        continue
                    shown = fmt_number(table_entry(content, rowkey, column), fmt)
                    if shown != printed:
                        failures.append(f"G5 claim {cid}: the table gives {shown}, the ledger says {printed} ({path}, row {rowkey!r})")
                    if printed not in s["text"]:
                        failures.append(f"G5 claim {cid}: the number {printed} of the ledger row is not in the text of the claim")
                    covered.add(printed.lstrip("-"))
                    languages.add(language_of(path))
                    quotable += [rowkey, column, Path(path).name]
                elif item[0] == "ari":
                    _, printed, fmt, expr = item
                    value = eval(expr, {"__builtins__": {}}, {"sqrt": math.sqrt, "pi": math.pi})
                    if fmt_number(value, fmt) != printed:
                        failures.append(f"G5 claim {cid}: the arithmetic {expr} gives {fmt_number(value, fmt)}, the ledger says {printed}")
                    if printed not in s["text"]:
                        failures.append(f"G5 claim {cid}: the number {printed} of the ledger row is not in the text of the claim")
                    covered.add(printed.lstrip("-"))
                elif item[0] == "par":
                    covered.add(item[1].lstrip("-"))
                elif item[0] == "cite":
                    pass
                else:
                    failures.append(f"G2 claim {cid}: unknown kind of evidence {item[0]!r}")
            except (ValueError, IndexError, GateError, SyntaxError, NameError, ZeroDivisionError) as err:
                failures.append(f"G5 claim {cid}: the evidence {'|'.join(item)[:80]} cannot be read ({err})")
        for number in numbers_in(s["text"]):
            if number.lstrip("-") not in covered:
                failures.append(f"G5 claim {cid} ({name}:{s['line']}): the number {number} is covered by no item of the evidence")
        if NEGATIVE_INSIDE.search(re.sub(r"\$[^$]*\$|`[^`]*`", " ", s["text"])) and status == "COMPUTED":
            known = languages - {"unknown"}
            if len(known) < 2:
                failures.append(f"G6 claim {cid} ({name}:{s['line']}): a negative statement needs evidence in two languages "
                                f"(found: {sorted(known) or 'none'})")
        for quoted in re.findall(r"`([^`]+)`", s["text"]):
            q = " ".join(quoted.split())
            if not any(q == " ".join(t.split()) or (len(q) > 3 and q in " ".join(t.split())) for t in quotable if t):
                failures.append(f"G9 claim {cid} ({name}:{s['line']}): the quoted text `{quoted[:60]}` stands nowhere in the evidence of the claim")
    for cid in rows:
        if cid not in seen:
            failures.append(f"G1 the ledger has a row for the claim {cid}, which {name} does not contain")
    for s in spans:
        if s["kind"] == "n" and "NOT COMPUTED" not in s["text"]:
            failures.append(f"G8 {name}:{s['line']}: a span [[n]] without the words NOT COMPUTED")
    # G7: what stands outside the spans
    outside = list(text)
    for s in spans:
        for i in range(s["start"], s["end"]):
            if outside[i] != "\n":
                outside[i] = " "
    outside_text = "".join(outside)
    outside_text = re.sub(r"`[^`\n]*`", lambda m: " " * len(m.group(0)), outside_text)
    for m in re.finditer(r"\$[^$\n]*(?:\n[^$\n]*)?\$", outside_text):
        body = m.group(0)
        if RELATION.search(body) or DECIMAL.search(body):
            failures.append(f"G7 {name}:{where[m.start()]}: a formula outside every span: {body[:70]}")
    plain = re.sub(r"\$[^$\n]*(?:\n[^$\n]*)?\$", lambda m: " " * len(m.group(0)), outside_text)
    plain = NAMES_WITH_NUMBERS.sub(lambda m: " " * len(m.group(0)), plain)
    plain = re.sub(r"\*\*\d+\.\d+ ", lambda m: " " * len(m.group(0)), plain)
    plain = re.sub(r"[\[(]\d+\.\d+[a-z]?[\])]", lambda m: " " * len(m.group(0)), plain)
    for m in DECIMAL.finditer(plain):
        failures.append(f"G7 {name}:{where[m.start()]}: a number outside every span: {m.group(0)}")
    for m in NEGATIVE_OUTSIDE.finditer(plain):
        failures.append(f"G7 {name}:{where[m.start()]}: a negative statement outside every span: "
                        f"...{plain[max(0, m.start() - 40):m.end() + 30].strip()}...")
    return failures, spans, rows


def tag_of(span: dict, row: dict[str, str]) -> str:
    items = [cells_of(i) for i in row["evidence"].split(SEP) if i.strip()]
    checks = []
    for i in items:
        if i[0] != "chk":
            continue
        # a check with a name of its own is cited by that name; the last line of a program (such as
        # "ALL CHECKS PASS") is cited with the name of the program whose output holds it
        name = i[1] if re.fullmatch(r"[A-Za-z]{1,3}\d[\w-]*", i[1]) else f'"{i[1]}" of {Path(i[2]).name.replace(".out.txt", "")}'
        if name not in checks:
            checks.append(name)
    tables = sorted({Path(i[3]).name for i in items if i[0] == "num"})
    parts = []
    if row["status"] == "COMPUTED":
        if checks:
            parts.append(("check " if len(checks) == 1 else "checks ") + ", ".join(checks))
        if tables:
            parts.append("numbers from " + ", ".join(tables))
        langs = sorted({language_of(i[2]) for i in items if i[0] == "chk"} | {language_of(i[3]) for i in items if i[0] == "num"})
        langs = [x for x in langs if x != "unknown"]
        if langs:
            parts.append("in " + ", ".join(langs))
    elif row["status"] == "CITED":
        parts.append("cited: " + "; ".join(f"{i[1]}, page {i[2]}" for i in items if i[0] == "cite"))
    else:
        parts.append("assumed")
    return f" [{span['id']}: {'; '.join(parts)}]"


def render(doc: Path, spans: list[dict], rows: dict[str, dict[str, str]]) -> str:
    lines = doc.read_text(encoding="utf-8").split("\n")
    text, _ = examined_text(lines)
    full = "\n".join(lines) + "\n"
    # the examined text and the full text have the same length where lines are kept; work on the full text by
    # replacing the span marks, which occur only in examined lines
    def repl(m: re.Match) -> str:
        kind = m.group(1)[0]
        body = m.group(2)
        if kind != "c":
            return body.strip()
        return body.strip() + tag_of({"id": m.group(1)[2:]}, rows[m.group(1)[2:]])
    # replace the marks outside listings and code only: a listing may print a program whose text contains the
    # marks themselves (as the listing of this program does)
    out, block, fenced = [], [], None
    for line in full.split("\n"):
        st = line.strip()
        opening = fenced is None and (st == FENCE or st.startswith("```"))
        closing = fenced is not None and ((fenced == FENCE and st == FENCE) or (fenced == "```" and st.startswith("```")))
        if opening:
            out.append(SPAN.sub(repl, "\n".join(block))) if block else None
            block = []
            fenced = FENCE if st == FENCE else "```"
            out.append(line)
        elif closing:
            out.extend(block); block = []
            fenced = None
            out.append(line)
        else:
            block.append(line)
    if block:
        out.append(SPAN.sub(repl, "\n".join(block)) if fenced is None else "\n".join(block))
    return "\n".join(out)


def main() -> int:
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return 2
    doc = Path(args[0])
    if args[0] in ("-h", "--help") or not doc.is_file():
        print(__doc__ if args[0] in ("-h", "--help") else f"claims_gate: no such file: {doc}", file=sys.stderr)
        return 2
    try:
        failures, spans, rows = gate(doc)
    except GateError as err:
        print(f"claims_gate: {err}", file=sys.stderr)
        return 1
    claims = [s for s in spans if s["kind"] == "c"]
    if "--rows" in args:
        out = csv.writer(sys.stdout, delimiter="\t", quoting=csv.QUOTE_NONE, escapechar=None, quotechar=None)
        out.writerow(COLUMNS)
        for s in claims:
            row = rows.get(s["id"], {})
            says = []
            for item in [cells_of(i) for i in row.get("evidence", "").split(SEP) if i.strip()]:
                if item[0] == "chk" and row.get("commit"):
                    content = file_at(row["commit"].strip(), item[2]) or ""
                    says.append(f"{item[1]} ({Path(item[2]).name}, {language_of(item[2])}): {check_description(content, item[1])}")
                elif item[0] == "num":
                    says.append(f"number {item[1]}: row '{item[4]}'" + (f", column '{item[5]}'" if item[5] else "") + f" of {Path(item[3]).name}")
                elif item[0] == "ari":
                    says.append(f"number {item[1]}: arithmetic {item[3]}")
                elif item[0] == "par":
                    says.append(f"number {item[1]}: {item[2]}")
            out.writerow([s["id"], str(doc), row.get("status", "?"), row.get("evidence", "?"), row.get("commit", "?"),
                          sha16(s["text"]), s["text"], " // ".join(says).replace("\t", " ")])
        return 0
    counts = {k: sum(1 for s in claims if rows.get(s["id"], {}).get("status") == k) for k in ("COMPUTED", "CITED", "ASSUMED")}
    print(f"claims_gate: {doc}: {len(claims)} claims ({counts['COMPUTED']} computed, {counts['CITED']} cited, "
          f"{counts['ASSUMED']} assumed), {sum(1 for s in spans if s['kind'] == 'd')} definitions, "
          f"{sum(1 for s in spans if s['kind'] == 'n')} statements marked NOT COMPUTED")
    if failures:
        for f in failures:
            print("  FAILS  " + f)
        print(f"claims_gate: THE GATE FAILS for {doc}: {len(failures)} failures; nothing is built")
        return 1
    print(f"claims_gate: the gate passes for {doc}")
    if "--render" in args:
        target = Path(args[args.index("--render") + 1])
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(render(doc, spans, rows), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
