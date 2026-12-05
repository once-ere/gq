# Provenance note T3: two separate reviewers ran longer than 360 seconds
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1

## 1. What this note is

Two of the HARD RULES of the owner of PROJECT gq meet in this note. In his words:

> A5. The 360 second limit. If any agent or stage takes more than 360 seconds to complete, then: (a) stop this
> process; (b) write a provenance note stating the text of the command and why it is important; (c) write a named
> handoff markdown file for possibly continuing the stage; (d) notify the user of this problem; (e) continue other
> stages and do not stop.

> E5. An independent audit pass. After each document, a separate reviewer with no access to the author's reasoning
> reads only the text and the ledger and tries to find any statement without a check. The author does not audit
> their own work.

On 5 December 2026 the assistant started two reviewers under rule E5, and both ran longer than the limit of rule
A5. This note is the provenance note that rule A5 demands under (b). The handoff file that it demands under (c) has
the name `HANDOFF_T3_reviewers.md` and lies in the same folder as this note. This note is complete in itself: it
prints the commands, the programs and the records that it speaks of.

**Who is who.** *The owner*: Patrick Lee Nash, Ph.D., who sets the rules and the task of the project. *The
assistant*: Claude, the AI system that does the work of the project and wrote this note. *An agent*: a fresh
session of the same AI system that the assistant starts for one piece of work. An agent knows nothing of the
assistant's work except the written brief that the assistant gives it, and it answers with a report. *A reviewer*:
an agent that carries out rule E5. *A brief*: the text by which an agent is started; it is the command of rule A5
(b). *The ledger*: the file `claims/LEDGER.tsv` of the repository, which lists every statement of physics of the
documents of the project with the checks that test it. *The record of the session*: the file in which the
application that runs the assistant keeps every message, every start of an agent and every answer of a tool, with
the times. *The thread*: the conversation in which the owner gave the task and in which the assistant reports to
him. Times are in Coordinated Universal Time (UTC) on 5 December 2026; the owner's clock is eight hours behind.

## 2. What happened

The assistant started two reviewers, each with a written brief and with no limit of time.

| | reviewer 1 | reviewer 2 |
|:--|:--|:--|
| the document | the provenance file of the rule file, `NEW_HARD_RULES_provenance.md` | the handoff for GPT 6.2 Sol, `HANDOFF_GPT_6_2_Sol.md`, version 3 |
| what it was given | the printed text (287 lines) and the note that the ledger has no row for this document | the printed text (2065 lines) and the rows of the ledger for its 43 claims (528 lines) |
| started | 15:17:25 | 15:27:25 |
| ended | 15:33:18, with its report | 15:40:34, stopped by the assistant; it had written no report |
| seconds | 953 | 789 |

The times and the numbers of seconds are those that the program of Section 5 took from the record of the session.
Its output:

<!-- GQ:FILE reports/audit/T3_extract.out.txt -->
File `reports/audit/T3_extract.out.txt`:

```
lines    2
bytes    268
sha256   6b26f739c5284d19303d6abe04f77bf872b07923be197702f24cf83d5bfcaa70
```

~~~~
audit_extract: a945ccc34688fcb36: report of 93 lines after 953 seconds; written: reports/audit/NEW_HARD_RULES_provenance.audit_1.txt
audit_extract: a2ec7a5f85b29aebf: no report; stopped after 789 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.audit_1_stopped.txt
~~~~
<!-- GQ:END -->

The assistant noticed the breach of rule A5 when the report of reviewer 1 had arrived and it read the rule again.
Reviewer 2 was then still at work. The record of reviewer 2 showed that it had read its two files within the first
half minute and had been composing its answer since; no part of an answer existed.

**The commands.** The command by which an agent is started is its brief. The two briefs, unchanged:

Reviewer 1:

<!-- GQ:FILE reports/audit/T3_brief_reviewer_1.txt -->
File `reports/audit/T3_brief_reviewer_1.txt`:

```
lines    22
bytes    2449
sha256   474b87a202c8c95023a32906d15a34851afe473b7b29632631d9edb9bb6199fb
```

~~~~
You are an independent reviewer for a physics project. You have not seen how the document under review was written, and you must not try to find out.

Read ONLY these two files, completely:
1. /Users/nsh/Developer/github/gq/build/claims/NEW_HARD_RULES_provenance.md  (the document under review, in the form that is printed)
2. /Users/nsh/Developer/github/gq/reports/audit/NEW_HARD_RULES_provenance.ledger.txt  (the rows of the project's claims ledger for this document)

Do not read any other file. Do not search the folder. Do not run programs. Do not edit anything.

The rules of the project that you are auditing against:
- Every physics statement in a document (a formula, a sign, a statement such as "X does not act in channel Y", a number) must cite the ID of a program check that tests exactly that statement. If no check exists, the sentence must be written as "NOT COMPUTED" or left out.
- One ledger file lists every claim with its status: computed (with check ID and commit), cited (with reference and page), or assumed (stated as an assumption in the text).
- Negative statements ("does not act", "vanishes", "is zero", "is negligible", "no ...") each need a computation in two independent programming languages.

How a compliant document looks: a claim is followed by a tag in square brackets of the form [ID: check ...]; a statement may instead carry the words NOT COMPUTED; a definition of a symbol or of a term asserts nothing and needs no tag. Listings (blocks of program code, program output, or quoted messages) are records that the document prints, not statements that it makes.

Your task: try to find any statement of physics or of mathematics in the document that
(a) carries no tag, is not a definition, and is not marked NOT COMPUTED; or
(b) carries a tag for which the ledger has no row, or whose ledger row does not show evidence that tests exactly that statement; or
(c) is a negative statement whose ledger row does not name checks in two different programming languages.
Also look for any other factual statement in the document that looks unsupported or that contradicts another statement in the same document.

Report as a numbered list. For each finding give: the section, the exact sentence quoted, the category, and one line of reason. If you find nothing in a category, say so explicitly. End with the total number of findings. Be strict; do not give the author the benefit of the doubt. Do not propose rewrites.
~~~~
<!-- GQ:END -->

Reviewer 2:

<!-- GQ:FILE reports/audit/T3_brief_reviewer_2.txt -->
File `reports/audit/T3_brief_reviewer_2.txt`:

```
lines    23
bytes    3746
sha256   2a94c69821deec69bff5e0927d6154648273ae9c6a09ce40649e39ead0d9bc22
```

~~~~
You are an independent reviewer for a physics project. You have not seen how the document under review was written, and you must not try to find out.

Read ONLY these two files, completely (the first is about 2,000 lines; read it in consecutive chunks until you have read all of it):
1. /Users/nsh/Developer/github/gq/reports/audit/HANDOFF_GPT_6_2_Sol.text_for_audit_1.md.txt  (the document under review, as it is printed)
2. /Users/nsh/Developer/github/gq/reports/audit/HANDOFF_GPT_6_2_Sol.ledger.txt  (the rows of the project's claims ledger for this document: for every claim its name, status, text, evidence, commit, and what each cited check tests in the words of the program that made the check)

Do not read any other file. Do not search the folder. Do not run programs. Do not edit anything.

The rules of the project that you are auditing against:
- Every physics statement in a document (a formula, a sign, a statement such as "X does not act in channel Y", a number) must cite the ID of a program check that tests exactly that statement. If no check exists, the sentence must be written as "NOT COMPUTED" or left out.
- One ledger file lists every claim with its status: computed (with check ID and commit), cited (with reference and page), or assumed (stated as an assumption in the text). No other status is allowed.
- Negative statements ("does not act", "vanishes", "is zero", "is negligible", "no ...") each need an explicit computation showing the zero, in two independent programming languages.

How the document marks things: a claim is followed by a tag in square brackets of the form [HG-12: check B2] or [HG-13: checks ...; numbers from some_table.tsv]. A statement may instead carry the words NOT COMPUTED. A definition of a symbol or of a term asserts nothing and needs no tag. Text between two lines that consist of ~~~~ , text between two lines that begin with ``` , and lines that begin with ">" are records that the document prints (the owner's task and messages, the owner's rules, lists of commits, outputs of programs, quotations): they are not statements of the document and are outside your audit. Tables that only list files, programs, commits or names of checks are inventories.

Your task: try to find any statement of physics or of mathematics in the document (outside the records) that
(a) carries no tag, is not a definition, and is not marked NOT COMPUTED. Look especially at plain-word statements such as "X attracts Y", "X is bound more strongly than Y", "the model fails ...", "X is an estimate", and at sentences that refer to a claim by name instead of carrying a tag; say for each whether in your judgment it makes a physics statement of its own;
(b) carries a tag for which the ledger has no row, or whose ledger row does not show evidence that tests exactly that statement. For each tagged claim compare the text of the claim, part by part, with what the ledger says the cited checks test and with the rows of the result tables named for its numbers; report every part of a claim that the cited evidence does not cover;
(c) is a negative statement whose ledger row does not name checks in two different programming languages;
(d) is presented as a definition but in fact asserts something.
Also report any place where the document contradicts itself.

Report as a numbered list. For each finding give: the section number, the exact sentence or phrase quoted, the category (a, b, c, d or contradiction), and one or two lines of reason. If you find nothing in a category, say so explicitly. End with the total number of findings and with a list of the claim names (HG-..) that you examined and found fully covered. Be strict; do not give the author the benefit of the doubt. Do not propose rewrites.
~~~~
<!-- GQ:END -->

**Why these commands are important.** Rule E5 makes the reading by a separate reviewer a part of every document:
a document of the project is finished only when someone who does not know the author's reasoning has looked for
statements without a check and the findings are settled. The first of the two documents is the provenance file of
the owner's own rule file. The second is the handoff by which the owner will turn the project over to another AI
system; with his message of 15:33:33 he ordered that it be checked and that all problems be fixed.

## 3. Why the limit was exceeded

1. *No timer.* The assistant started both reviewers and waited for their reports. Nothing measured the time.
2. *The size of the piece of work.* Reviewer 2 was given the whole handoff in one piece, and its brief asks it to
   compare each of the 43 claims, part by part, with the evidence in the ledger. The brief of reviewer 1 asks for
   every statement without support in a text of 287 lines, and it sets no bound on the kinds of statements.
   Neither brief names a time.
3. *The rule was applied too narrowly.* Until then the assistant had applied the limit to programs only: the
   script `run_all.sh` starts every program of the project, the script `wolfram_run.sh` every Wolfram program, and
   the build scripts every LaTeX run under the command `timeout`, which stops it after 360 seconds. The
   rule begins with the words "any agent or stage". The assistant did not apply it to the agents that it started
   itself.

The cause is thus a fault of the assistant, and nothing that the computer or the documents did.

## 4. What was done

1. *Rule A5 (a).* The assistant stopped reviewer 2 at 15:40:34. Its work is lost. Reviewer 1 had ended by itself;
   its report is complete and is kept (`reports/audit/NEW_HARD_RULES_provenance.audit_1.txt`). Its findings are
   settled in version 2 of the document that it read; they were not yet settled when this note was written.
2. *Rule A5 (d).* The assistant told the owner in the thread at 15:41:02.
3. *Rule A5 (b) and (c).* This note, and the handoff file `HANDOFF_T3_reviewers.md`.
4. *Rule A5 (e).* The other work went on, and the audit was done again in a form that keeps the limit:
   a program cuts the printed text of a document into parts and writes for each part the rows of the ledger that
   belong to it; each reviewer receives one part, a standing brief that names the limit, and a file of its own to
   which it writes its findings step by step, so that nothing is lost if it is stopped; a timer of 345 seconds is
   started together with the reviewers, and when it ends the assistant stops every reviewer that is still at
   work. The 15 seconds that remain are for the stopping itself.

5. *The new form in use.* On the same day the handoff for GPT 6.2 Sol was read in this form by ten reviewers that
   were started together with one timer: seven compared the text with the ledger (parts 1 to 7), and three compared
   what the handoff says about the repository with the repository (A, B and C). All ten wrote their reports to the
   end before the timer ended. The program of Section 5 took the number of seconds of each from the record of the
   session (the lines count the final answer of each reviewer, which is the word done or a short form of its report;
   the reports themselves are the files that the reviewers wrote):

<!-- GQ:FILE reports/audit/HANDOFF_GPT_6_2_Sol.audit_2.summary.txt -->
File `reports/audit/HANDOFF_GPT_6_2_Sol.audit_2.summary.txt`:

```
lines    10
bytes    1051
sha256   ab7660a3f4299b2685067801cd771e4b2a5f5baa326416cd533a4c223b3683e7
```

~~~~
part1: report of 1 lines after 151 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.part1.record.txt
part2: report of 26 lines after 124 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.part2.record.txt
part3: report of 18 lines after 85 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.part3.record.txt
part4: report of 1 lines after 115 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.part4.record.txt
part5: report of 1 lines after 183 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.part5.record.txt
part6: report of 3 lines after 163 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.part6.record.txt
part7: report of 34 lines after 147 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.part7.record.txt
factsA: report of 20 lines after 102 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.factsA.record.txt
factsB: report of 17 lines after 208 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.factsB.record.txt
factsC: report of 32 lines after 100 seconds; written: reports/audit/HANDOFF_GPT_6_2_Sol.factsC.record.txt
~~~~
<!-- GQ:END -->

## 5. The programs and the standing briefs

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

The program that cuts a document into parts for the reviewers:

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

The standing brief for a reviewer who compares the text with the ledger (rule E5):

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

The standing brief for a reviewer who compares what a document says about the repository with the repository:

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

How to run the two programs, from the top folder of the repository (Python 3.10 or later, standard library only; the
cutting program also needs the program git, because it runs the build gate, which is printed below; RECORD stands for the file of the record of the session, which lies outside the repository; AGENT for the name
that the application gave to the agent):

```
python3 code/python/audit_extract.py RECORD AGENT reports/audit/NAME.txt
python3 code/python/audit_parts.py DOCUMENT.md reports/audit/DOCUMENT.parts.txt reports/audit
```

The second argument of the cutting program names a short text file: each of its lines that begins with `PART `
gives the beginning of the line of the printed document at which a part starts, and each line that begins with
`INVENTORY ` gives the beginning of the head row of a table whose rows are left out. The program runs the build gate
of the project, which writes the printed text of the document and the rows of the ledger; the gate, complete:

<!-- GQ:FILE code/python/claims_gate.py -->
File `code/python/claims_gate.py`:

```
lines    546
bytes    30891
sha256   defe997f5ac6a5c19262df86ba048cc39996b78e111485a3e1e1c74b3135f0fb
```

~~~~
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
~~~~
<!-- GQ:END -->

The files of this note, with their sizes and SHA-256 fingerprints:

<!-- GQ:HASH reports/audit/T3_extract.out.txt reports/audit/T3_brief_reviewer_1.txt reports/audit/T3_brief_reviewer_2.txt reports/audit/NEW_HARD_RULES_provenance.audit_1.txt reports/audit/HANDOFF_GPT_6_2_Sol.audit_1_stopped.txt code/python/audit_extract.py code/python/audit_parts.py code/audit/brief_E5.txt code/audit/brief_facts.txt -->
```
reports/audit/T3_extract.out.txt   (268 bytes)
    sha256 6b26f739c5284d19303d6abe04f77bf872b07923be197702f24cf83d5bfcaa70
reports/audit/T3_brief_reviewer_1.txt   (2449 bytes)
    sha256 474b87a202c8c95023a32906d15a34851afe473b7b29632631d9edb9bb6199fb
reports/audit/T3_brief_reviewer_2.txt   (3746 bytes)
    sha256 2a94c69821deec69bff5e0927d6154648273ae9c6a09ce40649e39ead0d9bc22
reports/audit/NEW_HARD_RULES_provenance.audit_1.txt   (16018 bytes)
    sha256 b1167af9bdcc29448a7cd89fc300d7d757e3ce7fcc6070f86b069939aa2d3671
reports/audit/HANDOFF_GPT_6_2_Sol.audit_1_stopped.txt   (4405 bytes)
    sha256 959398561f10842664cf26d842c70f896e991531f305183f7deb2eb09b7fb429
code/python/audit_extract.py   (6503 bytes)
    sha256 0be66d15dab1250c73698467f6c9579af461e41b4c41fbf79839e849cbaf2f38
code/python/audit_parts.py   (7856 bytes)
    sha256 199a02460b920c3cddc4f7cb122896375faafdd2f9f707b37838344f243c0cac
code/audit/brief_E5.txt   (5077 bytes)
    sha256 c60ac1948c3c0989be8bfce82a9dece1d25398fd9f3495c079f457d857a02a2d
code/audit/brief_facts.txt   (3554 bytes)
    sha256 a518ea7d0a00e220b36a9c41710cd82876d0cc3a736501c3bda52b6ec7338e5f
```
<!-- GQ:END -->

## 6. What this note does not show

The record of the session lies outside the repository, so a reader of the repository cannot run the first program
again; the times in this note rest on that record. The work that reviewer 2 had done when it was stopped cannot be
recovered. Whether a limit of 360 seconds for each reviewer makes the audit less thorough than one long reading
would be is not known; the cut into parts is the assistant's way of keeping both rules, and the owner may order
another.
