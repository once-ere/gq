#!/usr/bin/env python3
"""
audit_parts.py  --  PROJECT gq: cut a document into parts for the separate reviewers of hard rule E5.

WHY THIS PROGRAM EXISTS
    Hard rule E5 of the project: after each document a separate reviewer, who has no access to the reasoning
    of the author, reads only the text and the claims ledger and tries to find any statement without a check.
    Hard rule A5: no agent may run longer than 360 seconds.  A reviewer cannot read a long document and
    compare every claim with its evidence in that time.  This program therefore writes, for one document,
      - the printed text in parts, each small enough for one reviewer, and
      - for each part the rows of the claims ledger for the claims that the part contains or names,
    so that each reviewer gets exactly two files.
    What it leaves out of the text for the reviewers: the records that the document prints unchanged (the texts
    of the owner, listings of files, outputs of programs) when they are longer than six lines, and the rows of
    tables that are pure inventories (lists of files and of programs).  For each thing left out the copy says so,
    with the number of lines.  Records are not statements of the document; they are compared with their sources
    by programs.

WHAT IT READS
    DOCUMENT.md                    the Markdown master of the document (after the blocks have been filled)
    SPEC                           a text file: each line that begins with "PART " gives the beginning of the
                                   line of the document at which a new part starts; each line that begins with
                                   "INVENTORY " gives the beginning of the head row of a table whose rows are
                                   left out; other lines are comments
    claims/LEDGER.tsv              through the program claims_gate.py (which also writes the printed text, in
                                   which each claim is followed by its name and its checks)

USE (from the top folder of the repository)
    python3 code/python/audit_parts.py DOCUMENT.md SPEC OUTPUT_FOLDER
    It writes OUTPUT_FOLDER/NAME.part1.txt, NAME.part1.ledger.txt, NAME.part2.txt, ... and prints one line for
    each part.  Python 3.10 or later, standard library only; the program git must be installed (claims_gate.py
    uses it).
"""
import csv, io, re, subprocess, sys
from pathlib import Path

doc, spec, outdir = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
name = doc.stem
starts, inventories = [], []
for ln in spec.read_text(encoding="utf-8").split("\n"):
    if ln.startswith("PART "):
        starts.append(ln[5:])
    elif ln.startswith("INVENTORY "):
        inventories.append(ln[10:])

# the printed text and the rows of the ledger, both from the build gate
rendered = Path("build/claims") / doc
r = subprocess.run([sys.executable, "code/python/claims_gate.py", str(doc), "--render", str(rendered)], capture_output=True, text=True)
if r.returncode != 0:
    sys.exit("audit_parts: the build gate fails for %s:\n%s%s" % (doc, r.stdout, r.stderr))
r = subprocess.run([sys.executable, "code/python/claims_gate.py", str(doc), "--rows"], capture_output=True, text=True, check=True)
rows = list(csv.DictReader(io.StringIO(r.stdout), delimiter="\t", quoting=csv.QUOTE_NONE))
ids = [row["claim"] for row in rows]

lines = rendered.read_text(encoding="utf-8").split("\n")

# ---- cut into parts: the start lines must be found exactly once, outside listings, in order
cut, fenced = [], None
for n, ln in enumerate(lines):
    st = ln.strip()
    if fenced is None and (st == "~~~~" or st.startswith("```")):
        fenced = "~~~~" if st == "~~~~" else "```"; continue
    if fenced is not None:
        if (fenced == "~~~~" and st == "~~~~") or (fenced == "```" and st.startswith("```")):
            fenced = None
        continue
    for k, s in enumerate(starts):
        if ln.startswith(s):
            cut.append((k, n))
if [k for k, _ in cut] != list(range(len(starts))):
    sys.exit("audit_parts: the start lines of the parts were not each found once, in order: %s" % cut)
bounds = [n for _, n in cut] + [len(lines)]

def shorten(part):
    """Leave out long records and the rows of inventory tables; say so in the copy."""
    out, i = [], 0
    while i < len(part):
        ln = part[i]; st = ln.strip()
        if st == "~~~~" or st.startswith("```"):
            fence = "~~~~" if st == "~~~~" else "```"
            j = i + 1
            while j < len(part) and not ((fence == "~~~~" and part[j].strip() == "~~~~") or (fence == "```" and part[j].strip().startswith("```"))):
                j += 1
            body = part[i + 1:j]
            if len(body) > 6:
                out.append("[LEFT OUT OF THIS COPY: a record of %d lines that the document prints here unchanged (a text of the owner, a "
                           "file of the repository or the output of a program). A record is not a statement of the document.]" % len(body))
            else:
                out += part[i:j + 1]
            i = j + 1; continue
        if ln.startswith("|") and any(ln.startswith(h) for h in inventories):
            j = i
            while j < len(part) and part[j].startswith("|"):
                j += 1
            out += part[i:i + 2]
            out.append("[LEFT OUT OF THIS COPY: the %d rows of this table, which is a list of files or of programs.]" % (j - i - 2))
            i = j; continue
        out.append(ln); i += 1
    return out

def expand(text):
    """The names of the claims of this document that the text contains or names (a range 'X-3 to X-7' is expanded)."""
    found = {i for i in ids if re.search(r"(?<![\w-])" + re.escape(i) + r"(?![\w-])", text)}
    for m in re.finditer(r"([A-Za-z]+)-(\d+) to ([A-Za-z]+)-(\d+)", text):
        if m.group(1) == m.group(3):
            for k in range(int(m.group(2)), int(m.group(4)) + 1):
                cand = "%s-%02d" % (m.group(1), k)
                if cand in ids:
                    found.add(cand)
    return [i for i in ids if i in found]

outdir.mkdir(parents=True, exist_ok=True)
N = len(starts)
for k in range(N):
    part = shorten(lines[bounds[k]:bounds[k + 1]])
    text = "\n".join(part).strip("\n")
    head = ["PART %d OF %d of the document %s, as it is printed (for the separate reviewers of hard rule E5 of PROJECT gq)." % (k + 1, N, doc),
            "Written by code/python/audit_parts.py. Long records and the rows of inventory tables are left out; each such place is marked.",
            "=" * 110, ""]
    (outdir / ("%s.part%d.txt" % (name, k + 1))).write_text("\n".join(head) + text + "\n", encoding="utf-8")
    named = expand(text)
    led = ["The rows of the claims ledger (claims/LEDGER.tsv) for the claims that part %d of %d of the document %s contains or names: %d claims."
           % (k + 1, N, doc, len(named)),
           "Each claim: its name, its status, its text as it stands in the document, its evidence, the commit that holds the evidence,",
           "and what each cited check tests, in the words of the program that made the check.", ""]
    for row in rows:
        if row["claim"] not in named:
            continue
        led += ["-" * 100, "claim    " + row["claim"], "status   " + row["status"], "commit   " + row["commit"], "text     " + row["text"]]
        led += ["evidence " + e for e in row["evidence"].split(" ;; ") if e.strip()]
        led += ["says     " + e for e in row["checks_say"].split(" // ") if e.strip()]
        led.append("")
    if not named:
        led.append("This part contains and names no claim of the ledger.")
    (outdir / ("%s.part%d.ledger.txt" % (name, k + 1))).write_text("\n".join(led) + "\n", encoding="utf-8")
    print("audit_parts: %s part %d of %d: %d lines of text, %d claims in the ledger extract" % (name, k + 1, N, len(part), len(named)))
