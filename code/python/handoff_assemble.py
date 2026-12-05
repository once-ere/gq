#!/usr/bin/env python3
"""
handoff_assemble.py  --  PROJECT gq: put the handoff for GPT 6.2 Sol together (version 3).

WHY THIS PROGRAM EXISTS
    The handoff consists of text written by the assistant and of records that must be printed unchanged:
    the task and the messages of the owner, the tables of the programs and of the documents, the list of
    the commits.  This program joins the two, so that no record is typed by hand.

WHAT IT READS
    provenance/handoff_parts/     the text written by the assistant: the four parts of version 2 (part_a, part_b,
                                  part_c1, part_d), the sections rewritten for version 3 with the marks of the
                                  claims (v3_s7, v3_blocks, v3_small), and four passages taken over from the earlier
                                  handoff file HANDOFF.md (frag_commands, frag_manuscript, frag_rule8, frag_quirks).
                                  The files have the ending .txt so that the build scripts do not take them for
                                  documents.
    reports/handoff/owner_messages.json, owner_chat_messages.json
                                  the messages of the owner (made by handoff_extract_owner.py and
                                  handoff_extract_chat.py from the record of the session)
    reports/runs/RUNS.tsv, the tracked documents, the history of the repository
                                  for the tables of Section 6

WHAT IT DOES
    It replaces Sections 1, 2.2, 5.3, 7, 8.1, 8.3, 10, 12 and 16 of version 2 by the rewritten sections, changes
    the names of the rules to those of the new HARD RULES, and puts the records into their places.  For every
    replacement it tests that the text to be replaced occurs exactly once, and it stops otherwise.  Two messages
    of the owner in the chat repeat his list of the rules 0 to 16 word for word; that list is printed once, in
    message 15, and a line in square brackets marks its place in the two messages.

USE (from the top folder of the repository)
    python3 code/python/handoff_assemble.py HANDOFF_GPT_6_2_Sol.md
    then: python3 code/python/handoff_ledger.py HANDOFF_GPT_6_2_Sol.md   (the rows of the claims ledger)
          code/scripts/build_doc.sh HANDOFF_GPT_6_2_Sol.md               (blocks, build gate, LaTeX, PDF)
          python3 code/python/handoff_check.py                           (the nine checks against the records)
    Python 3.10 or later, standard library only; the programs git and pdfinfo must be installed.
"""
import csv, json, re, subprocess, sys
from pathlib import Path
sp = Path("provenance/handoff_parts"); data = Path("reports/handoff"); out = Path(sys.argv[1])
FENCE = "~~~~"
def rd(n): return (sp / n.replace(".md", ".txt")).read_text(encoding="utf-8")
def rep(s, a, b, n=1):
    assert s.count(a) == n, (a[:80], s.count(a))
    return s.replace(a, b)
def blocks(name):
    d, cur = {}, None
    for ln in rd(name).split("\n"):
        m = re.fullmatch(r"=== (\w+) ===", ln)
        if m: cur = m.group(1); d[cur] = []
        elif cur: d[cur].append(ln)
    return {k: "\n".join(v).strip("\n") + "\n" for k, v in d.items()}
def cut(s, start, stop):
    i = s.index(start); j = s.index(stop, i + len(start))
    return i, j
B = blocks("v3_blocks.md"); S = blocks("v3_small.md"); S7 = rd("v3_s7.md").strip("\n") + "\n"

a, b, c, d = rd("part_a.md"), rd("part_b.md"), rd("part_c1.md"), rd("part_d.md")

# ---------------------------------------------------------------- part a (Sections 0 to 2)
a = re.sub(r"^Date: .*$", "Date: 5 December 2026, version 3 (version 3: the HARD RULES of the owner in their new form, sections A to E, and every statement of physics with the check that tests it; version 2 added six messages of the owner that had not reached the assistant)", a, count=1, flags=re.M)
a = rep(a, "as rules 4 and 10 of the task demand.", "as rule C3 demands.")
a = rep(a, "**Units and symbols.** $c=\\hbar=1$. Every symbol is defined where it is first used; Section 15 lists them all.",
        "**Units and symbols.** [[d]]$c=\\hbar=1$.[[/d]] Every symbol is defined where it is first used; Section 15 lists them\nall.\n\n" + S["HOWMARKED"].rstrip("\n"))
i, j = cut(a, "## 1. What to know first", "## 2. Why the work was stopped")
a = a[:i] + S["S1"] + "\n" + a[j:]
i, j = cut(a, "### 2.2 What was found on 5 December 2026", "### 2.3 What the assistant did instead")
a = a[:i] + B["S22"] + "\n" + a[j:]
a = rep(a, "describes, then rule 2 applies:", "describes, then rule B2 applies:")
a = rep(a, "In the same message the owner states his judgment", "With messages 14 to 16 the owner then made six new rules against statements that are written without a\ncomputation, and adopted a new form of all his rules (Section 1.1).\n\nIn message 12 the owner also states his judgment")

# ---------------------------------------------------------------- part b (Sections 3 to 6)
b = rep(b, "The owner gave the task as the first message of the thread, on 4 December 2026 at 23:33:31 UTC.",
        "The owner gave the task as the first message of the thread, on 4 December 2026 at 23:33:31 UTC. The HARD RULES at\nits head are the rules in their first form, numbered 0 to 10; the rules in force now are printed in Section 1.1.")
b = rep(b, "In message 13 \"the other thread\" is the assistant,\nwhich the owner names by its model.",
        "In message 13 \"the other thread\" is the assistant,\nwhich the owner names by its model. Message 15 is the owner's list of his rules with the numbers 0 to 16. Two\nlater messages of his in the chat (G and H below) repeat that list word for word; there it is printed once, in\nmessage 15, and the place where it stands in G and H is marked by a line in square brackets.")
b = rep(b, "The coordinator passed the thirteen messages above on to the assistant, but not the six that follow.",
        "The coordinator passed the messages above on to the assistant, but not the eight that follow.")
b = rep(b, "Version 1 of this file did not contain them (incident 15 of Section 9).", "Version 1 of this file did not contain the first six of them (incident 15 of Section 9).")
b = rep(b, "the owner edited it at 23:22:09 UTC; rule 0 of the task repeats it.", "the owner edited it at 23:22:09 UTC; the task repeats it in its rule 0, and the rules A3 and A4 hold it now.")
i, j = cut(b, "To chat message F the coordinator answered with six rules that it proposed to the owner.", "### 3.3 What the task leaves undefined")
b = b[:i] + ("To chat message F the coordinator answered with six rules against statements that are written without a\n"
             "computation. With message 14 the owner adopted them. With message 15 he wrote all his rules as one list, numbered\n"
             "0 to 16. With chat message H he asked the coordinator for a new form of that list, equivalent to the old one;\n"
             "the coordinator answered with a set in five sections, A to E. With message 16 the owner adopted that set; it is\n"
             "printed in Section 1.1.\n\n") + b[j:]
b = rep(b, "For the gauge\n   group of the model of 5 December this makes XXX the translations together with the compact group.",
        "For the gauge\n   group of the model of 5 December this makes XXX the translations together with the compact group (claim HG-10,\n   Section 7.1).")
b = rep(b, "**4.1 The Wolfram applications.** Rule 0 prescribes", "**4.1 The Wolfram applications.** Rule A4 prescribes")
b = rep(b, "paths and applies the time limit of rule 0.", "paths and applies the time limit of rule A5.")
b = rep(b, "(rule 6). The owner", "(rule A1). The owner")
b = rep(b, "Push after every object (rule 5).", "Push after every object (rule A2).")
b = rep(b, "**4.8 The time limit** of rule 0 is 360 seconds", "**4.8 The time limit** of rule A5 is 360 seconds")
b = rep(b, "Rule 8 of the task says that they often\nuse the same symbol for different objects.", "Rule C6 says that they often\nuse the same symbol for different objects.")
i = b.index("## 5. The computer, the folder, the repository, the tools, the input files")
b = b[:i] + S["S411"] + "\n" + b[i:]
i, j = cut(b, "**5.3 The space-time M31 and the context of the author.**", "## 6. The state of the repository at the stop")
b = b[:i] + B["S53"] + "\n" + b[j:]
b = rep(b, "this file with its provenance file and its programs, the new versions of the two records, and the unfinished\nprogram of Section 6.6; the next commit adds version 2 and the provenance note D5.",
        "this file with its provenance file and its programs, the new versions of the two records, and the unfinished\nprogram of Section 6.6; later commits added version 2 with the provenance note D5, the rule file of Section 1.1\nwith its provenance file, and the build gate of Section 4.11.")
b = rep(b, "At the stop there were 31; the two records at the top were brought to their present versions\ntogether with this file (their new parts say that the owner stopped the work), and the provenance note D5 was\nadded with version 2 of this file. This file and its provenance file are not in the table.",
        "At the stop there were 31; the two records at the top were brought to their present versions\ntogether with this file (their new parts say that the owner stopped the work); the provenance note D5 was added\nwith version 2 of this file, and the provenance file of the rule file after that. This file, its provenance file\nand the rule file are not in the table. All documents of the table except the last-named provenance file are\nfrozen (Section 4.11).")
b = rep(b, "The last one added\nversion 1 of this file:", "The last ones added\nthe versions 1 and 2 of this file, the rule file and the build gate:")

# ---------------------------------------------------------------- part c (Sections 7 to 9)
i, j = cut(c, "## 7. The model of 5 December, its results, and where it fails the task", "## 8. What is verified, and what is not")
c = c[:i] + S7 + "\n" + c[j:]
i, j = cut(c, "### 8.1 Verified by programs", "### 8.2 What this verification covers, and what it does not")
c = c[:i] + B["S81"] + "\n" + c[j:]
i, j = cut(c, "### 8.3 Not verified: do not quote any of this as a result", "### 8.4 Not done at all")
c = c[:i] + B["S83"] + "\n" + c[j:]
c = rep(c, "the assistant wrote a number that no program had computed ($-0.07325$; the computed value is $+0.0155133$), and a sentence that claimed a check that had not been made",
        "the assistant wrote a number that no program had computed, and a sentence that claimed a check that had not been made (the computed number is the first one of claim HG-27)")
c = rep(c, "the assistant paused as rule 2 demands;", "the assistant paused as rule B1 demands (in the task as first given: rule 2);")
c = rep(c, "the assistant, on applying rule 8 to the earlier documents", "the assistant, on applying rule C6 to the earlier documents")
c = rep(c, "**What the incidents have in common.**", "After these incidents the owner made the rules E1 to E6 (messages 14 to 16, Section 1.1).\n\n**What the incidents have in common.**")

# ---------------------------------------------------------------- part d (Sections 10 to 16)
i = d.index("Item [7](ii) of the task tells"); j = d.index("## 11. What the successor can use")
d = d[:i] + B["S10"] + "\n" + d[j:]
i, j = cut(d, "## 12. Directions for a new potential and a new gauge group that were not examined", "## 13. Questions that are open with the owner")
d = d[:i] + B["S12"] + "\n" + d[j:]
d = rep(d, "mathematics of a document (rule 8);", "mathematics of a document (rule C6); the build gate of the claims (Section 4.11);")
d = rep(d, "6. The six readings of Section 3.4.", "6. The six readings of Section 3.4.\n7. Whether the way in which the assistant has programmed the rules E1 to E6 (Section 4.11) is the one he intends.")
d = rep(d, "`code/python/md2tex.py` turns it into LaTeX;", "`code/python/claims_gate.py` tests the claims of the document against the ledger and writes the text in which each\nclaim is followed by its mark (Section 4.11); `code/python/md2tex.py` turns that text into LaTeX;")
d = rep(d, "The script `code/scripts/build_doc.sh` does all three for one document.", "The script `code/scripts/build_doc.sh` does all of this for one document. The documents of the stopped model and its\nmanuscript are frozen and are no longer built (Section 4.11); what Sections 14.2 and 14.3 say about them is kept\nfor the record.")
d = rep(d, "One symbol has one meaning in all files of the project (rule 8); the registry is the MASTER provenance. The symbols\nof Lord's own print are listed at the head of Section 10.\n",
        "One symbol has one meaning in all files of the project (rule C6); the registry is the MASTER provenance. The symbols\nof Lord's own print are listed at the head of Section 10.\n\n<!-- DEFINITIONS -->")
i = d.index("## 16. How this file was made")
d = d[:i].rstrip("\n") + "\n<!-- END DEFINITIONS -->\n\n" + S["S16"]
man = rep(rd("frag_manuscript.md"), "no letter may stand for two things (rule 8).", "no letter may stand for two things (rule C6).")
r8 = rep(rd("frag_rule8.md"), "**14.3 Rule 8 (one symbol, one meaning), as it was applied.**", "**14.3 Rule C6 (one symbol, one meaning), as it was applied.**")
d = rep(d, "@@COMMANDS@@", rd("frag_commands.md").rstrip("\n") + "\n")
d = rep(d, "@@MANUSCRIPT@@", man.rstrip("\n") + "\n")
d = rep(d, "@@RULE8@@", r8.rstrip("\n") + "\n")
d = rep(d, "@@QUIRKS@@", rd("frag_quirks.md").rstrip("\n") + "\n")

# ---------------------------------------------------------------- the records: task, messages, tables
ms = json.load(open(data / "owner_messages.json", encoding="utf-8"))
chat = json.load(open(data / "owner_chat_messages.json", encoding="utf-8"))
greek = "\u03b6\u03b5\u1fe6\u03b3\u03bf\u03c2"
task = ms[0]["text"].replace("\u00d7", "x").replace(greek, "[the word in Greek letters]").replace("\u2013", "-")
def quote(start, end):
    i = task.index(start); j = task.index(end, i) + len(end)
    return FENCE + "\n" + task[i:j] + "\n" + FENCE
a = rep(a, "@@Q_CHANGE@@", quote("You must analyze\nall possible viable identifications", "and/or new gauge group cg \\rtimes ncg."))
a = rep(a, "@@Q_PAIRING@@", quote("Moreover, \nThe new gauge boson  MUST mediate pairing", 'the "superfluid solution".'))
a = rep(a, "@@Q_RECURSE@@", quote("You must recursively change the potential for the spinor field", 'which will affect the existence of a "superfluid solution" .'))
b = rep(b, "@@TASK@@", FENCE + "\n" + task.rstrip("\n") + "\n" + FENCE)

later, seen = [], {}
for m in ms[1:]:
    t = m["text"].rstrip("\n"); prev = seen.get(t)
    if prev is not None and prev["where"] != m["where"] and prev["sent"][:16] == m["sent"][:16]:
        prev["both"] = m; continue
    later.append(m); seen[t] = m
rules15 = [m for m in later if m["text"].startswith("summary (includes your 6 new rules)")]
assert len(rules15) == 1
RB = rules15[0]["text"][rules15[0]["text"].index("## HARD RULES"):].rstrip("\n")
MARKLINE = "[here the text of the HARD RULES 0 to 16 follows, exactly as in message 15 from its second line to its last line]"
def day(s): return "4 December 2026" if s.startswith("2026-12-04") else "5 December 2026"
def ascii_ok(t, what):
    assert all(ord(ch) < 128 and ch != "\t" for ch in t), what
    assert all(ln.strip() != FENCE for ln in t.split("\n")), what
res = []
for k, m in enumerate(later, 1):
    t = m["text"].rstrip("\n"); ascii_ok(t, m["sent"])
    if "both" in m:
        o = m["both"]
        place = (f"written in the thread and shown in the project chat ({o['sent'][11:19]} UTC there)" if m["where"] == "thread"
                 else f"written in the project chat and in the thread ({o['sent'][11:19]} UTC there)")
    else:
        place = "written in the " + m["where"]
    res.append(f"**Message {k}: {day(m['sent'])}, {m['sent'][11:19]} UTC, {place}.**\n\n{FENCE}\n{t}\n{FENCE}\n")
b = rep(b, "@@MESSAGES@@", "\n".join(res).rstrip("\n"))
passed_on = {m["id"] for m in ms if m["where"] == "project chat"}
in_thread = {m["text"].rstrip("\n") for m in ms if m["where"] == "thread"}
extra = [m for m in chat if not m.get("shortened") and m["id"] not in passed_on and m["text"].rstrip("\n") not in in_thread]
res = []
for letter, m in zip("ABCDEFGHIJKLMNOP", extra):
    t = m["text"].rstrip("\n"); ascii_ok(t, m["sent"])
    if RB in t and t != RB:
        t = t.replace(RB, MARKLINE)          # the list of the rules 0 to 16 is printed once, in message 15
    res.append(f"**Chat message {letter}: {day(m['sent'])}, {m['sent'][11:19]} UTC.**\n\n{FENCE}\n{t}\n{FENCE}\n")
b = rep(b, "@@CHAT@@", "\n".join(res).rstrip("\n"))
print("messages that reached the assistant:", len(later), "; chat messages not passed on:", len(extra))

rows = list(csv.DictReader(open("reports/runs/RUNS.tsv", encoding="utf-8"), delimiter="\t"))
lines = ["| # | name of the execution record | language | program | seconds |", "|:--|:--|:--|:--|:--|"]
for i, r in enumerate(rows, 1):
    mm = re.search(r"(code/wolfram/\S+\.wls|code/python/\S+\.py|code/rust/\w+)", r["command"])
    lines.append(f"| {i} | `{r['name']}` | {r['language']} | `{mm.group(1)}` | {r['seconds']} |")
prog = "\n".join(lines) + "\n\nThe commands have three forms: `code/scripts/wolfram_run.sh FILE.wls` for a Wolfram program; `timeout -k 10 360 python3\nFILE.py` for a Python program; and, inside the folder of a Rust crate, `timeout -k 10 360 cargo run --release -q`."
b = rep(b, "@@PROGRAMS@@", prog)
files = [f for f in subprocess.run(["git", "ls-files", "*.md"], capture_output=True, text=True, check=True).stdout.split("\n")
         if f and not f.startswith("HANDOFF_GPT_6_2_Sol") and "NEW HARD RULES" not in f]
lines = ["| file (each exists as `.md`, `.tex` and `.pdf`) | what it is | version | pages |", "|:--|:--|:--|:--|"]
for f in files:
    f = f.strip('"')
    txt = Path(f).read_text(encoding="utf-8").split("\n")
    title = txt[0].lstrip("# ").strip(); ver = ""
    for ln in txt[:6]:
        mm = re.search(r"version (\d+)", ln)
        if mm: ver = mm.group(1); break
    info = subprocess.run(["pdfinfo", f[:-3] + ".pdf"], capture_output=True, text=True).stdout
    mm = re.search(r"Pages:\s+(\d+)", info); pages = mm.group(1) if mm else ""
    if f == "manuscript/toward_quantum_gravity.md":
        title = "the manuscript \"Toward Quantum Gravity\" (the `.tex` file is the master; the `.md` file is made from it)"; ver = "-"
    title = title.replace("|", "/")
    if len(title) > 150: title = title[:147].rsplit(" ", 1)[0] + " ..."
    lines.append(f"| `{f[:-3]}` | {title} | {ver or '1'} | {pages} |")
b = rep(b, "@@DOCUMENTS@@", "\n".join(lines))
log = subprocess.run(["git", "log", "--reverse", "--date=format-local:%Y-%m-%d %H:%M", "--format=%h  %ad  %s"],
                     capture_output=True, text=True, check=True, env={"TZ": "UTC", "PATH": "/usr/bin:/bin:/opt/homebrew/bin"}).stdout.rstrip("\n")
ascii_ok(log, "git log")
b = rep(b, "@@COMMITS@@", FENCE + "\n" + log + "\n" + FENCE)
print("documents:", len(files), "commits:", len(log.split("\n")))

text = a.rstrip("\n") + "\n\n" + b.rstrip("\n") + "\n\n" + c.rstrip("\n") + "\n\n" + d.rstrip("\n") + "\n"
left = re.findall(r"@@\w+@@", text)
assert not left, left
for n, ln in enumerate(text.split("\n"), 1):
    bad = [ch for ch in ln if ord(ch) > 127 or ch == "\t"]
    assert not bad, (n, bad, ln[:80])
out.write_text(text, encoding="utf-8")
print("written", out, len(text.split("\n")), "lines")
