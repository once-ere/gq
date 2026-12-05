#!/usr/bin/env python3
"""Make the parts of the handoff for GPT 6.2 Sol that are taken from records, not written by hand:
the owner's messages, the tables of programs, documents and commits, and the passages on the model
that are taken over from HANDOFF.md (its Sections 3, 4, 5.3, 5.4, 6 and 7) with their section numbers adapted.

USE (from the top folder of the repository; FOLDER holds owner_messages.json and receives the parts):
    python3 code/python/handoff_fragments.py FOLDER
Python 3.10 or later, standard library only; the programs git and pdfinfo must be installed."""
import csv, json, re, subprocess, sys
from pathlib import Path
sp = Path(sys.argv[1])
root = Path(".")
FENCE = "~~~~"

def check_ascii(text, what):
    for n, ln in enumerate(text.split("\n"), 1):
        bad = [ch for ch in ln if ord(ch) > 127 or ch == "\t"]
        if bad:
            raise SystemExit(f"{what}: line {n} has {bad!r}")
        if ln.strip() == FENCE:
            raise SystemExit(f"{what}: a line is the fence")

# ---------------------------------------------------------------- the owner's messages
ms = json.load(open(sp / "owner_messages.json", encoding="utf-8"))
task = ms[0]["text"]
n_times = task.count("\u00d7")
greek = "\u03b6\u03b5\u1fe6\u03b3\u03bf\u03c2"
assert task.count(greek) == 1 and task.count("\u2013") == 1 and n_times == 6
task_ascii = (task.replace("\u00d7", "x")
                  .replace(greek, "[the word in Greek letters]")
                  .replace("\u2013", "-"))
check_ascii(task_ascii, "task")
(sp / "frag_task.md").write_text(FENCE + "\n" + task_ascii.rstrip("\n") + "\n" + FENCE + "\n", encoding="utf-8")
print("task: lines", len(task_ascii.split("\n")), "characters", len(task), "x:", n_times)

out = []
k = 0
seen_text = {}
for d in ms[1:]:
    t = d["text"].rstrip("\n")
    check_ascii(t, d["sent"])
    key = t
    if key in seen_text and seen_text[key][1] != d["where"] and abs(int(d["sent"][17:19]) - int(seen_text[key][0][17:19])) < 30 and d["sent"][:16] == seen_text[key][0][:16]:
        # the same message, written in the thread and shown in the project chat within a few seconds
        out[seen_text[key][2]] = out[seen_text[key][2]].replace("PLACE", "thread and project chat (" + d["sent"][11:19] + " UTC there)" if seen_text[key][1] == "thread" else "project chat and thread (" + d["sent"][11:19] + " UTC there)")
        continue
    k += 1
    date = "4 December 2026" if d["sent"].startswith("2026-12-04") else "5 December 2026"
    head = f"**Message {k}: {date}, {d['sent'][11:19]} UTC, PLACE.**"
    out.append(head + "\n\n" + FENCE + "\n" + t + "\n" + FENCE + "\n")
    seen_text[key] = (d["sent"], d["where"], len(out) - 1)
out = [o.replace("PLACE", "WHERE") for o in out]
# fill the remaining places
final = []
i = 0
for d in ms[1:]:
    pass
# second pass: set the place of every message that was not a pair
places = {}
for d in ms[1:]:
    places.setdefault(d["text"].rstrip("\n") + "|" + d["sent"][:16], []).append(d["where"])
res = []
for o in out:
    if "WHERE" in o:
        # find the message by its time
        m = re.search(r"(\d\d:\d\d:\d\d) UTC, WHERE", o)
        tm = m.group(1)
        d = [x for x in ms[1:] if x["sent"][11:19] == tm][0]
        o = o.replace("WHERE", "written in the " + d["where"])
    else:
        o = o.replace("thread and project chat", "written in the thread and shown in the project chat").replace("project chat and thread", "written in the project chat and in the thread")
    res.append(o)
(sp / "frag_messages.md").write_text("\n".join(res), encoding="utf-8")
print("later messages:", len(res))

# the messages that the owner wrote in the chat of the project and that were not passed on to the assistant
chat = json.load(open(sp / "owner_chat_messages.json", encoding="utf-8"))
passed_on = {d["id"] for d in ms if d["where"] == "project chat"}          # passed on by the coordinator
in_thread = {d["text"].rstrip("\n") for d in ms if d["where"] == "thread"}    # written by the owner in the thread too
extra = [d for d in chat if not d.get("shortened") and d["id"] not in passed_on
         and d["text"].rstrip("\n") not in in_thread]
res = []
for letter, d in zip("ABCDEFGHIJ", extra):
    t = d["text"].rstrip("\n")
    check_ascii(t, "chat " + d["sent"])
    date = "4 December 2026" if d["sent"].startswith("2026-12-04") else "5 December 2026"
    res.append(f"**Chat message {letter}: {date}, {d['sent'][11:19]} UTC.**\n\n" + FENCE + "\n" + t + "\n" + FENCE + "\n")
(sp / "frag_chat.md").write_text("\n".join(res), encoding="utf-8")
print("chat messages not passed on:", len(res), [d["sent"] for d in extra])
for o in res:
    print("   ", o.split("\n")[0])

# ---------------------------------------------------------------- programs
rows = list(csv.DictReader(open("reports/runs/RUNS.tsv", encoding="utf-8"), delimiter="\t"))
assert len(rows) == 41 and all(r["exit_code"] == "0" for r in rows)
lines = ["| # | name of the execution record | language | command | seconds | exit code |", "|:--|:--|:--|:--|:--|:--|"]
total = 0
for i, r in enumerate(rows, 1):
    total += int(r["seconds"])
    lines.append(f"| {i} | `{r['name']}` | {r['language']} | `{r['command']}` | {r['seconds']} | {r['exit_code']} |")
(sp / "frag_programs.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
print("programs:", len(rows), "first", rows[0]["started_utc"], "last", rows[-1]["started_utc"], "sum of seconds", total)
print("languages:", {l: sum(1 for r in rows if r["language"] == l) for l in sorted({r["language"] for r in rows})})

# ---------------------------------------------------------------- documents
files = [f for f in subprocess.run(["git", "ls-files", "*.md"], capture_output=True, text=True, check=True).stdout.split()
         if not f.startswith("HANDOFF_GPT_6_2_Sol")]      # the handoff itself and its provenance file are not listed in it
lines = ["| file (each exists as `.md`, `.tex` and `.pdf`) | what it is | version | pages |", "|:--|:--|:--|:--|"]
ndoc = 0
for f in files:
    txt = Path(f).read_text(encoding="utf-8").split("\n")
    title = txt[0].lstrip("# ").strip()
    ver = ""
    for ln in txt[:6]:
        m = re.search(r"version (\d+)", ln)
        if m:
            ver = m.group(1); break
    pages = ""
    pdf = Path(f[:-3] + ".pdf")
    if pdf.exists():
        info = subprocess.run(["pdfinfo", str(pdf)], capture_output=True, text=True).stdout
        m = re.search(r"Pages:\s+(\d+)", info)
        pages = m.group(1) if m else ""
    if f == "manuscript/toward_quantum_gravity.md":
        title = "the manuscript \"Toward Quantum Gravity\" (the `.tex` file is the master; the `.md` file is made from it)"; ver = "-"
    title = title.replace("|", "/")
    if len(title) > 150:
        title = title[:147].rsplit(" ", 1)[0] + " ..."
    lines.append(f"| `{f[:-3]}` | {title} | {ver or '1'} | {pages} |")
    ndoc += 1
(sp / "frag_documents.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
print("documents:", ndoc)

# ---------------------------------------------------------------- commits
log = subprocess.run(["git", "log", "--reverse", "--date=format-local:%Y-%m-%d %H:%M", "--format=%h  %ad  %s"],
                     capture_output=True, text=True, check=True, env={"TZ": "UTC", "PATH": "/usr/bin:/bin:/opt/homebrew/bin"}).stdout.rstrip("\n")
check_ascii(log, "git log")
(sp / "frag_commits.md").write_text(FENCE + "\n" + log + "\n" + FENCE + "\n", encoding="utf-8")
print("commits:", len(log.split("\n")))

# ---------------------------------------------------------------- passages taken over from HANDOFF.md, version 8
h = Path("HANDOFF.md").read_text(encoding="utf-8")
assert "Date: 5 December 2026, version 9" in h
def between(a, b):
    i = h.index(a); j = h.index(b, i)
    return h[i:j]
def rep(s, a, b, n=1):
    assert s.count(a) == n, (a, s.count(a))
    return s.replace(a, b)

lord = between("## 3. What must be remembered about Lord's paper", "## 4. The model and its results, in brief")
lord = rep(lord, "## 3. What must be remembered about Lord's paper", "## 10. Lord's paper: what must be remembered")
lord = rep(lord, "(Section 4.5 below)", "(Section 7.5)")
(sp / "frag_lord.md").write_text(lord, encoding="utf-8")

model = between("**4.1 Fields and group.**", "## 5. What remains, in order")
for n in range(1, 10):
    model = rep(model, f"**4.{n} ", f"**7.{n} ")
model = rep(model, "(forgetting this cost a factor two once,\nsee Section 8 of the provenance file of the document)", "(forgetting this once cost a factor two)")
model = rep(model, "(three pictures in the document, Section 8)", "(the document on dark matter and dark energy draws three pictures of this)")
model = rep(model, "project at low density: Section 4.9.)", "project at low density: Section 7.9.)")
model = rep(model, "(Sections 4.4, 4.7)", "(Sections 7.4, 7.7)")
model = rep(model, "core (Section 5.6); the condensate of pairs of spin one.", "core (an unfinished and unverified attempt: Section 8.3); the condensate of pairs of spin one.")
model = rep(model, "**7.6 Dark matter and dark energy (final analysis, done).**", "**7.6 Dark matter and dark energy.**")
model = rep(model, "**7.7 The superfluid in motion (item [5], rest; done).**", "**7.7 The superfluid in motion (item [5] of the task, second part).**")
(sp / "frag_model.md").write_text(model, encoding="utf-8")

man = between("**5.3 The manuscript (item [8]). Done.**", "What remains is for the author: to read and review everything")
man = rep(man, "**5.3 The manuscript (item [8]). Done.**", "**14.2 How the manuscript is made.**")
(sp / "frag_manuscript.md").write_text(man, encoding="utf-8")

r8 = between("**5.4 Rule 8 in the six earlier documents. Done (5 December 2026).**", "**5.5 Housekeeping.**")
r8 = rep(r8, "**5.4 Rule 8 in the six earlier documents. Done (5 December 2026).**", "**14.3 Rule 8 (one symbol, one meaning), as it was applied.**")
(sp / "frag_rule8.md").write_text(r8, encoding="utf-8")

cmd = between("## 6. Commands", "## 7. Quirks of this computer")
cmd = rep(cmd, "## 6. Commands\n", "**14.1 Commands.** All commands are given from the top folder of the repository.\n")
cmd = rep(cmd, "# run all programs, record the executions (about 5 minutes)", "# run all 41 programs, record the executions (about 5 minutes)")
(sp / "frag_commands.md").write_text(cmd, encoding="utf-8")

quirks = between("## 7. Quirks of this computer", "## 8. Open questions for the author")
quirks = rep(quirks, "## 7. Quirks of this computer\n", "**14.4 Quirks of this computer.**\n")
(sp / "frag_quirks.md").write_text(quirks, encoding="utf-8")

for name in ("frag_lord.md", "frag_model.md", "frag_manuscript.md", "frag_rule8.md", "frag_commands.md", "frag_quirks.md"):
    t = (sp / name).read_text(encoding="utf-8")
    print(name, len(t.split("\n")), "lines; mentions of sections:", sorted(set(re.findall(r"Sections? [0-9][0-9.]*(?:,? (?:and )?[0-9][0-9.]*)*", t))))
