# Handoff T3: the stage "audit by separate reviewers" after two reviewers ran longer than 360 seconds
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1

## 1. What this file is, and the state of the stage

Two of the HARD RULES of the owner of PROJECT gq, in his words:

> A5. The 360 second limit. If any agent or stage takes more than 360 seconds to complete, then: (a) stop this
> process; (b) write a provenance note stating the text of the command and why it is important; (c) write a named
> handoff markdown file for possibly continuing the stage; (d) notify the user of this problem; (e) continue other
> stages and do not stop.

> E5. An independent audit pass. After each document, a separate reviewer with no access to the author's reasoning
> reads only the text and the ledger and tries to find any statement without a check. The author does not audit
> their own work.

On 5 December 2026 two reviewers that the assistant had started under rule E5 ran longer than the limit of rule A5
(953 seconds and 789 seconds). The first delivered its report; the second was stopped without one. The provenance
note of rule A5 (b) is the file `T3_reviewers.md` in the same folder as this file. This file is the handoff file of
rule A5 (c): it says how the stage is carried out so that the limit is kept, and how anyone can continue or repeat
it. It is complete in itself.

**Who is who.** *The owner*: Patrick Lee Nash, Ph.D. *The assistant*: Claude, the AI system that does the work of
the project and wrote this file. *An agent*: a fresh session of an AI system that is started for one piece of work
and knows only the written brief that it is given. *A reviewer*: an agent that carries out rule E5. *The ledger*:
the file `claims/LEDGER.tsv` of the repository; it has one row for every statement of physics of the documents of
the project, with the status of the statement, the checks that test it, and the commit that holds those checks.
*The build gate*: the program `code/python/claims_gate.py`, which tests the claims of a document against the ledger
and writes the printed text, in which every claim is followed by its name and its checks in square brackets.
*The record of the session*: the file in which the application that runs the assistant keeps every message, every
start of an agent and every answer of a tool, with the times; it lies outside the repository.

**The state of the stage.**

The stage has no end: rule E5 demands a reading after each document. When this file was written, the form
described here had been used once, for the handoff for GPT 6.2 Sol: ten reviewers, seven for the text against the
ledger and three for the facts about the repository, all within the limit (between 85 and 208 seconds). The
reports of all reviewers are in the folder `reports/audit/` of the repository; what was done about each finding is
recorded in the provenance file of the document that was read. Every later document of the project, and every
later version of a document whose text changes in more than wording, is read in the same way.

## 2. How the stage is carried out

All commands are given from the top folder of the repository, `/Users/nsh/Developer/github/gq`. The programs need
Python 3.10 or later and its standard library, and the program git (the build gate uses it).

**Step 1. Cut the document into parts.** Write a small text file that names the places where the parts begin, and
run the program that cuts:

```
python3 code/python/audit_parts.py DOCUMENT.md reports/audit/NAME.parts.txt reports/audit
```

In the text file a line "PART text" gives the beginning of a line of the printed document (the text that the build
gate writes to the folder `build/claims/`) at which a part starts; lines inside listings are not searched, each
beginning must be found exactly once and in the order of the file, and the program stops otherwise; text before
the first such line belongs to no part. A line "INVENTORY text" gives the beginning of the head row of a table that
is only a list of files or of programs and whose rows are left out. The program first runs the build gate, which
writes the printed document to `build/claims/`; if the gate fails, nothing is written. It then writes for part K the
files `NAME.partK.txt` (the printed text of the part; records of more than six lines, such as
texts of the owner and listings of files, are replaced by a line that says how many lines were left out) and
`NAME.partK.ledger.txt` (the rows of the ledger for the claims that the part contains or names). The assistant keeps a
part below about 300 lines of text and about 20 claims; the program prints both numbers for each part, and tests
neither. As an example, the file that cuts the handoff
for GPT 6.2 Sol into seven parts:

<!-- GQ:FILE reports/audit/HANDOFF_GPT_6_2_Sol.parts.txt -->
File `reports/audit/HANDOFF_GPT_6_2_Sol.parts.txt`:

```
lines    13
bytes    804
sha256   4c0e697f8429b2b56c6a29c6c3fcb3643122e170b3d877225ace8f19f2797313
```

~~~~
The parts of the handoff for the separate reviewers (read by code/python/audit_parts.py).
A line "PART text" gives the beginning of the line at which a part starts.
A line "INVENTORY text" gives the beginning of the head row of a table whose rows are left out.
PART # Handoff of PROJECT gq to GPT 6.2 Sol
PART ## 3. The instructions of the owner, word for word
PART ## 5. The computer, the folder, the repository, the tools, the input files
PART ## 7. The model of 5 December, its results, and where it fails the task
PART **7.8 The forces between two dark spinors of spin zero
PART ## 8. What is verified, and what is not
PART ## 11. What the successor can use, and what it must not trust
INVENTORY | file (each exists as
INVENTORY | # | name of the execution record
INVENTORY | # | file | what it is |
~~~~
<!-- GQ:END -->

**Step 2. Start one reviewer for each part, and a timer.** Each reviewer is started with a message of this form,
with the three names of files of its part filled in:

~~~~
You are a separate reviewer for PROJECT gq. First read the file
/Users/nsh/Developer/github/gq/code/audit/brief_E5.txt and follow it exactly. Your three files:
TEXT = /Users/nsh/Developer/github/gq/reports/audit/NAME.partK.txt
LEDGER = /Users/nsh/Developer/github/gq/reports/audit/NAME.partK.ledger.txt
REPORT = /Users/nsh/Developer/github/gq/reports/audit/NAME.partK.report.txt
You have 360 seconds from now; a timer will stop you without warning. Read nothing but the brief, TEXT and
LEDGER. Write to REPORT early and often, as the brief says.
~~~~

The standing brief that the message names:

<!-- GQ:FILE code/audit/brief_E5.txt -->
File `code/audit/brief_E5.txt`:

```
lines    62
bytes    5077
sha256   c60ac1948c3c0989be8bfce82a9dece1d25398fd9f3495c079f457d857a02a2d
```

~~~~
BRIEF FOR A SEPARATE REVIEWER (hard rule E5 of PROJECT gq): the text of a document against the claims ledger

Who you are. You are an independent reviewer. You have not seen how the document under review was written, and
you must not try to find out. The message that sent you here names three files: a TEXT file (one part of a
document, as it is printed), a LEDGER file (the rows of the project's claims ledger for the claims of that part)
and a REPORT file (yours, empty at the start).

Time. The owner of the project limits every agent to 360 seconds (his rule A5). A timer runs. When it ends you are
stopped without warning, and whatever is not yet in your REPORT file is lost. Therefore:
  - read the TEXT file and the LEDGER file once, completely, and nothing else;
  - write to your REPORT file early and often: a first block as soon as you have read the two files, then one block
    after each section of the text; do not save your findings up for the end;
  - do not deliberate at length; do not count characters or lines by hand; do not propose rewrites.
Write to the REPORT file only with Bash commands of this form (and run no other command of any kind):
    cat >> "REPORT" <<'END_OF_BLOCK'
    ...your lines...
    END_OF_BLOCK
When you have finished, append the single line  END OF REPORT  and answer the message with the one word "done".

Do not read any other file. Do not search or list the folder. Do not edit anything except your REPORT file.

The rules that you audit against (words of the owner of the project):
  E1. No claim without a check ID. Every physics statement in a document (a formula, a sign, "X does not act in
      channel Y", a number) must cite the ID of a program check that tests exactly that statement. If no check
      exists, the sentence is written as "NOT COMPUTED" or left out.
  E2. A claims ledger. One file lists every claim with its status: computed (with check ID and commit), cited
      (with reference and page), or assumed (stated as an assumption in the text). No other status is allowed.
  E4. Negative claims get special treatment. "Does not act", "vanishes" and "is negligible" are the most
      dangerous, because they are the easiest to write from intuition. Each one needs an explicit computation
      showing the zero, in two independent languages.

How the document marks things.
  - A claim is followed by a tag in square brackets, for example [HG-12: check B2] or
    [HG-13: checks ...; numbers from some_table.tsv]. The LEDGER file has one entry for each claim: its text, its
    evidence, and under "says" what each cited check tests, in the words of the program that made the check.
  - A statement that no check supports carries the words NOT COMPUTED.
  - A definition of a symbol or of a term asserts nothing and carries no tag.
  - Where a sentence repeats a claim in short form it names the claim in round brackets, for example
    (claim HG-37, Section 7.9). The claim itself, with its tag, stands in the section named, which may be in another
    part; its text is in your LEDGER file.
  - Records are outside your audit: text between two lines that consist of ~~~~, text between two lines that begin
    with ```, lines that begin with ">", and places marked [LEFT OUT OF THIS COPY ...]. They are texts of the owner
    of the project, files or outputs of programs that the document prints unchanged.
  - Statements about how the document or the repository was made (times, names and numbers of files, commits, what
    a program does, who wrote what) are outside your audit as well: programs and other reviewers check them.

What to look for, in statements of physics or of mathematics only:
  (a) a statement that carries no tag, is not a definition, and is not marked NOT COMPUTED. Look especially at
      statements in plain words ("X attracts Y", "X is bound more strongly than Y", "X is an estimate");
  (b) a tag for which the LEDGER file has no entry, or whose entry does not show evidence that tests exactly that
      statement. Compare each claim, part by part, with what the entry says the cited checks test and with the
      rows named for its numbers; report every part of a claim that the evidence does not cover;
  (c) a negative statement (something is zero, absent, the same, without influence, never the case) whose entry
      does not name checks in two different programming languages;
  (d) a text presented as a definition, or marked NOT COMPUTED, that in fact asserts something as a result;
  (e) a short form with a claim in round brackets that says more than the claim, or something else;
  (f) a place where the text contradicts itself.

The form of your report. For each finding: the section number; the exact sentence or phrase, quoted; the letter of
the category; one or two lines of reason. If a category has no finding, say so in one line. At the end: the names
of the claims that you examined and found fully covered, and the names of those for which you had no time. Be
strict inside the six categories, and do not give the author the benefit of the doubt.
~~~~
<!-- GQ:END -->

In the same step a timer of 345 seconds is started. The assistant starts it as a command that runs in the
background and reports when it ends:

```
python3 -c "import time; time.sleep(345)"
```

**Step 3. When the timer ends, stop every reviewer that is still at work.** What such a reviewer has written to
its REPORT file by then counts as its report. Its part is then cut into two and read again by new reviewers.

**Step 4. Reviewers for the facts about the repository.** What a document says about the repository (names of
files, commits, numbers, what a script does) is outside rule E5 in the narrow sense, and a reviewer of step 2 is
told to leave it aside. It is tested by a program where that is possible. Where the owner orders a check of a
document against the repository, further reviewers are started in the same way, with the same timer, with this
standing brief, which limits them to commands that only read and to the folder of the project:

<!-- GQ:FILE code/audit/brief_facts.txt -->
File `code/audit/brief_facts.txt`:

```
lines    43
bytes    3554
sha256   a518ea7d0a00e220b36a9c41710cd82876d0cc3a736501c3bda52b6ec7338e5f
```

~~~~
BRIEF FOR A SEPARATE REVIEWER (PROJECT gq): what a document says about the repository, against the repository

Who you are. You are an independent reviewer. You have not seen how the document under review was written. The
message that sent you here names a TEXT file (a part of a document, as it is printed), the SECTIONS of it that are
yours, and a REPORT file (yours, empty at the start).

Time. The owner of the project limits every agent to 360 seconds (his rule A5). A timer runs. When it ends you are
stopped without warning, and whatever is not yet in your REPORT file is lost. Therefore: read your sections once;
check the statements in the order of the text; write to your REPORT file after every few checks; do not deliberate
at length. Write to the REPORT file only with Bash commands of this form:
    cat >> "REPORT" <<'END_OF_BLOCK'
    ...your lines...
    END_OF_BLOCK
When you have finished, append the single line  END OF REPORT  and answer the message with the one word "done".

Strict limits on what you may do. The repository is the folder /Users/nsh/Developer/github/gq on the computer of
the owner of the project.
  - Work only inside that folder. Never read, list, search or touch anything outside it.
  - Never run the command wolframscript, never run a file that ends in .wls, and never run code/scripts/run_all.sh,
    code/scripts/build_all.sh, code/scripts/build_doc.sh or cargo. Start no program that computes.
  - Run only commands that read: git log, git show, git ls-files, git ls-tree, git cat-file, git status, ls, cat,
    head, sed -n, grep, wc, shasum, pdfinfo, date; and, if your sections call for it, the two programs
    "python3 code/python/handoff_check.py" and "python3 code/python/claims_gate.py FILE.md", which only read.
    Give times in UTC: TZ=UTC git log --date=format-local:'%Y-%m-%d %H:%M:%S' --format='%h %ad %s'
  - Change, create or delete no file except your REPORT file. Do not use the network.
  - Do not read the folder provenance/handoff_parts/, the files HANDOFF_GPT_6_2_Sol_provenance.* and the folder
    reports/audit/ apart from your own TEXT and REPORT files: they hold the author's own account and other reviews.

What to check. Every statement of your sections that says something about the repository or the computer:
  1. names: every file, folder, script, program and command that the text names exists, and it is what the text
     says it is (for a script or a program: read the comment at its head and, where the text says what it does or
     refuses, the lines of code that do it);
  2. the history: every commit that the text names exists; its time (UTC) and the first line of its message are as
     the text says; what the text says a commit added is what "git show --stat" shows;
  3. numbers: counts of files, programs, documents, pages, lines, checks, as far as a command can show them;
  4. rules of the repository that the text states (for example which documents the build scripts refuse to build,
     which files are never committed, what the build gate tests): against the scripts and the lists themselves.
Statements of physics, and what the owner wrote or meant, are outside your review.

The form of your report. For each statement that the repository does not bear out: the section; the sentence,
quoted; what the repository shows, with the command that you used. Then a short list of what you checked and found
correct, and a list of what you could not check, with the reason. Be strict, and report only what you have seen
yourself in the output of a command.
~~~~
<!-- GQ:END -->

**Step 5. Keep the records.** For each reviewer the program

```
python3 code/python/audit_extract.py RECORD AGENT reports/audit/NAME.partK.record.txt
```

writes the time of the start, the brief, the time of the report or of the stop, the number of seconds, and the
final answer of the reviewer (the word done, or a short form of its report), taken from the record of the session (RECORD is the file of that record, AGENT the name
that the application gave to the reviewer). The REPORT files that the reviewers wrote themselves stay in
`reports/audit/` as they are.

**Step 6. Settle the findings.** Every finding is either corrected in the document or answered with the reason why
the text stands. The list of the findings with what was done about each belongs in the provenance file of the
document. After the corrections the document is built again (the build gate runs first), and the parts whose text
was changed in more than wording are read again in the same way.

## 3. What to watch for

1. *The limit holds for every agent,* and it is the task of whoever starts an agent to measure the time. A brief
   that names the limit is not enough: the first two reviewers of this project did not stop by themselves.
2. *A reviewer must write as it goes.* A reviewer that composes one long answer at the end loses everything when it
   is stopped. The brief of the reviewers of rule E5 therefore demands a first block in the REPORT file as soon as
   the two files are read, and the brief of the reviewers for the facts demands a block after every few checks.
3. *A reviewer of rule E5 sees the text and the ledger and nothing else.* Its brief forbids it to read anything else; no
   program prevents it, so the brief must say so plainly. A reviewer for the facts sees the repository, but its brief
   forbids it the author's account of how the document was made; the standing brief names the files of that account
   for the handoff, and for another document the message that starts the reviewer must name them.
4. *On the computer of the owner* a reviewer with access to the repository must be told in its brief: to work only
   inside the folder of the project; never to run the command `wolframscript` or a Wolfram program; to run only
   commands that read; and never to open the owner's input files at the top of the folder. The standing brief of
   Step 4 contains the first three of these points; the fourth must be added in the message that starts the reviewer.
5. *The author does not audit the author's work.* The assistant may reject a finding only with a reason that it
   writes down next to the finding.

## 4. The programs

The program that cuts a document into parts:

<!-- GQ:FILE code/python/audit_parts.py -->
File `code/python/audit_parts.py`:

```
lines    136
bytes    7856
sha256   199a02460b920c3cddc4f7cb122896375faafdd2f9f707b37838344f243c0cac
```

~~~~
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
~~~~
<!-- GQ:END -->

The program that takes the brief, the times and the report of a reviewer from the record of the session:

<!-- GQ:FILE code/python/audit_extract.py -->
File `code/python/audit_extract.py`:

```
lines    118
bytes    6503
sha256   0be66d15dab1250c73698467f6c9579af461e41b4c41fbf79839e849cbaf2f38
```

~~~~
#!/usr/bin/env python3
"""
audit_extract.py  --  PROJECT gq: take the brief and the report of a separate reviewer out of the record of
the assistant's session, unchanged.

WHY THIS PROGRAM EXISTS
    Hard rule E5 of the project demands that a separate reviewer, who has no access to the reasoning of the
    author, reads each document together with the rows of the claims ledger and looks for statements without a
    check.  The assistant starts such a reviewer as a fresh session of the AI system ("agent") and gives it a
    written brief.  The report of the reviewer comes back as a message.  The brief and the report are records:
    typed again by hand they could differ from what was written.  The application in which the assistant works
    keeps a record of the session (one JSON object per line).  This program reads that record and writes, for
    one reviewer: when it was started, the brief word for word, when the report arrived (or when the reviewer
    was stopped), the number of seconds between, and the report word for word.
    The number of seconds matters because of hard rule A5: an agent may run 360 seconds at most.

WHAT IT READS
    Three kinds of entries of the record:
      - the entry in which the assistant starts an agent (tool "Agent"): its time, its short description and
        its brief;
      - the entry with the answer of the application to that start, which names the agent;
      - the entry by which the report of that agent was put into the queue of the session, or the entry in
        which the assistant stopped the agent (tool "TaskStop").

USE (from the top folder of the repository)
    python3 code/python/audit_extract.py SESSION_RECORD.jsonl AGENT OUT.txt [BRIEF.txt]
    AGENT is the name that the application gave to the agent (16 or 17 characters, letters and digits).
    If a fourth name is given, the brief alone is written to that file as well.
    The record lies outside the repository, in the folder in which the application keeps the assistant's
    sessions.  Python 3.10 or later, standard library only.

OUTPUT
    A text file: a head with the times, then the brief, then the report.  The application indents every line
    of a report by two spaces; the program removes exactly that indentation and changes nothing else.
    The program prints one line that says what it wrote.
"""
import json, sys
from datetime import datetime

src, agent, dst = sys.argv[1], sys.argv[2], sys.argv[3]

def when(s):
    """time stamp of the record -> datetime (UTC)"""
    return datetime.strptime(s[:19], "%Y-%m-%dT%H:%M:%S")

starts = {}        # identifier of the tool call -> (time, description, brief)
mine = None        # the tool call that started this agent
report = None      # (time, text)
stopped = None     # time at which the assistant stopped the agent
MARK = '<agent-message from="%s">' % agent
with open(src, encoding="utf-8", errors="replace") as f:
    for line in f:
        if agent not in line and '"Agent"' not in line:
            continue
        try:
            rec = json.loads(line)
        except ValueError:
            continue
        kind = rec.get("type")
        content = rec.get("message", {}).get("content") if isinstance(rec.get("message"), dict) else None
        if kind == "assistant" and isinstance(content, list) and rec.get("timestamp"):
            for b in content:
                if not (isinstance(b, dict) and b.get("type") == "tool_use"):
                    continue
                if b.get("name") == "Agent":
                    i = b.get("input", {})
                    starts[b["id"]] = (rec["timestamp"], i.get("description", ""), i.get("prompt", ""))
                elif b.get("name") == "TaskStop" and b.get("input", {}).get("task_id") == agent and stopped is None:
                    stopped = rec["timestamp"]
        elif kind == "user" and isinstance(content, list):
            for b in content:
                if isinstance(b, dict) and b.get("type") == "tool_result" and b.get("tool_use_id") in starts:
                    if agent in json.dumps(b.get("content")):
                        mine = b["tool_use_id"]
        elif kind == "queue-operation" and report is None:
            c = rec.get("content")
            if isinstance(c, str) and c.startswith(MARK):
                report = (rec["timestamp"], c)

if mine is None:
    sys.exit("audit_extract: no start of the agent %s found in the record" % agent)
t0, description, brief = starts[mine]
out = ["PROJECT gq: record of a separate reviewer (hard rule E5), taken from the record of the session by",
       "code/python/audit_extract.py; the brief and the report are unchanged.",
       "",
       "reviewer (name given by the application): " + agent,
       "short description given at the start:      " + description,
       "started:                                   " + t0[:19] + " UTC"]
if report is not None:
    t1, text = report
    frame = "The report follows:"
    i = text.index(frame) + len(frame)
    j = text.rindex("</agent-message>")
    body = text[i:j].strip("\n").split("\n")
    assert all(ln.startswith("  ") or ln.strip() == "" for ln in body), "a line of the report is not indented"
    body = [ln[2:] if ln.startswith("  ") else "" for ln in body]
    secs = int((when(t1) - when(t0)).total_seconds())
    out += ["report arrived:                            " + t1[:19] + " UTC",
            "seconds from the start to the report:      %d" % secs]
    state = "report of %d lines after %d seconds" % (len(body), secs)
elif stopped is not None:
    secs = int((when(stopped) - when(t0)).total_seconds())
    body = None
    out += ["stopped by the assistant (rule A5):        " + stopped[:19] + " UTC",
            "seconds from the start to the stop:        %d" % secs,
            "report:                                    none; the reviewer had not written one when it was stopped"]
    state = "no report; stopped after %d seconds" % secs
else:
    sys.exit("audit_extract: neither a report nor a stop of the agent %s found in the record" % agent)
out += ["", "=" * 30 + " THE BRIEF " + "=" * 30, ""] + brief.rstrip("\n").split("\n")
if body is not None:
    out += ["", "=" * 30 + " THE REPORT " + "=" * 29, ""] + body
with open(dst, "w", encoding="utf-8") as f:
    f.write("\n".join(out) + "\n")
if len(sys.argv) > 4:
    with open(sys.argv[4], "w", encoding="utf-8") as f:
        f.write(brief.rstrip("\n") + "\n")
print("audit_extract: %s: %s; written: %s" % (agent, state, dst))
~~~~
<!-- GQ:END -->

The files of this handoff, with their sizes and SHA-256 fingerprints:

<!-- GQ:HASH code/python/audit_parts.py code/python/audit_extract.py code/audit/brief_E5.txt code/audit/brief_facts.txt reports/audit/HANDOFF_GPT_6_2_Sol.parts.txt -->
```
code/python/audit_parts.py   (7856 bytes)
    sha256 199a02460b920c3cddc4f7cb122896375faafdd2f9f707b37838344f243c0cac
code/python/audit_extract.py   (6503 bytes)
    sha256 0be66d15dab1250c73698467f6c9579af461e41b4c41fbf79839e849cbaf2f38
code/audit/brief_E5.txt   (5077 bytes)
    sha256 c60ac1948c3c0989be8bfce82a9dece1d25398fd9f3495c079f457d857a02a2d
code/audit/brief_facts.txt   (3554 bytes)
    sha256 a518ea7d0a00e220b36a9c41710cd82876d0cc3a736501c3bda52b6ec7338e5f
reports/audit/HANDOFF_GPT_6_2_Sol.parts.txt   (804 bytes)
    sha256 4c0e697f8429b2b56c6a29c6c3fcb3643122e170b3d877225ace8f19f2797313
```
<!-- GQ:END -->
