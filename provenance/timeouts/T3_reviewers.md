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
3. *The rule was applied too narrowly.* Until then the assistant had applied the limit to programs only: every
   script of the repository starts its program under the command `timeout`, which stops it after 360 seconds. The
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
   session (the lines count the short answer by which a reviewer says that it is done; the reports themselves are
   the files that the reviewers wrote):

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

How to run the two programs, from the top folder of the repository (Python 3.10 or later, standard library only;
RECORD stands for the file of the record of the session, which lies outside the repository; AGENT for the name
that the application gave to the agent):

```
python3 code/python/audit_extract.py RECORD AGENT reports/audit/NAME.txt
python3 code/python/audit_parts.py DOCUMENT.md reports/audit/DOCUMENT.parts.txt reports/audit
```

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
