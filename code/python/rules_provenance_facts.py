#!/usr/bin/env python3
"""
rules_provenance_facts.py  --  PROJECT gq: print, from files of the repository, the facts that the provenance file
of "NEW HARD RULES.md" states, so that none of them is typed by hand.

WHY THIS PROGRAM EXISTS
    A separate reviewer of version 1 of that provenance file (hard rule E5) found 26 statements that nothing printed
    supported: numbers of rules and sections, times, the history of the file, the build.  This program prints each
    of them from its source:
      F1  the sections and the rules of the file "NEW HARD RULES.md" (lines that begin with a letter A to E, a
          number and a full stop), and that the file contains no mark of the form "[old ...]" and not the sentence
          "Each rule ends with the old rule numbers it comes from";
      F2  the numbered headings "## N." of the HARD RULES at the head of the task and of the owner's message of
          14:58:02 UTC, from the data file reports/handoff/owner_messages.json (made by handoff_extract_owner.py
          from the record of the session);
      F3  the times and first lines of the owner's messages that the provenance file names, from the same data
          file and from reports/handoff/owner_chat_messages.json;
      F4  the commit that added the file, its time, and that the file is unchanged since then; the fingerprint of
          the copy in the owner's folder download/2/;
      F5  that the copy which the build script converts differs from the rule file only in its last line;
      F6  that the converter refuses the rule file itself (a second line of the form "# ..."), and why;
      F7  the number of pages of the PDF form and the number of warnings of too wide lines of its last build;
      F8  the versions of the tools that were used.

USE (from the top folder of the repository)
    python3 code/python/rules_provenance_facts.py > reports/handoff/rules_provenance_facts.out.txt
    Python 3.10 or later, standard library only; git, pdfinfo, latexmk and pdflatex must be installed.  It changes
    no file of the repository (the test of the converter writes into the ignored folder build/).
"""
import hashlib
import json
import re
import subprocess
from pathlib import Path

RULES = Path("NEW HARD RULES.md")


def run(*cmd: str) -> str:
    out = subprocess.run(list(cmd), capture_output=True, text=True, env={"TZ": "UTC", "PATH": "/opt/homebrew/bin:/usr/bin:/bin:/Library/TeX/texbin"})
    return (out.stdout + out.stderr).strip()


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


text = RULES.read_text(encoding="utf-8")
rules = re.findall(r"^([A-E])(\d+)\. ", text, flags=re.M)
sections = sorted({s for s, _ in rules})
print("F1  the file NEW HARD RULES.md: %d lines, SHA-256 %s" % (len(text.rstrip("\n").split("\n")), sha(RULES)))
for s in sections:
    nums = [int(n) for t, n in rules if t == s]
    print("    section %s: rules %s%d to %s%d, %d rules" % (s, s, min(nums), s, max(nums), len(nums)))
print("    in all: %d sections, %d rules" % (len(sections), len(rules)))
print("    marks of the form [old ...] in the file: %d; the sentence 'Each rule ends with the old rule numbers it comes from': %d"
      % (len(re.findall(r"\[old ", text)), text.count("Each rule ends with the old rule numbers it comes from")))

msgs = json.load(open("reports/handoff/owner_messages.json", encoding="utf-8"))
chat = json.load(open("reports/handoff/owner_chat_messages.json", encoding="utf-8"))
task = msgs[0]["text"]
rules_block = task[:task.index("# HARD RULES END")]
heads = re.findall(r"^## (\d+)", rules_block, flags=re.M)
print("F2  the HARD RULES at the head of the task (%s UTC): headings %s, that is %d rules numbered %s to %s"
      % (msgs[0]["sent"][:19].replace("T", " "), " ".join(heads), len(heads), heads[0], heads[-1]))
m15 = next(m for m in msgs if m["sent"].startswith("2026-12-05T14:58:02"))
heads15 = re.findall(r"^## (\d+)", m15["text"], flags=re.M)
print("    the owner's list of 14:58:02 UTC: headings %s, that is %d rules numbered %s to %s"
      % (" ".join(heads15), len(heads15), heads15[0], heads15[-1]))

print("F3  messages of the owner that the provenance file names (time UTC, where, first line):")
wanted = ["2026-12-05T14:34:23", "2026-12-05T14:54:54", "2026-12-05T14:58:02", "2026-12-05T15:03:00", "2026-12-05T15:12:21"]
seen = set()
for m in sorted(msgs + [dict(c, where="project chat") for c in chat], key=lambda d: d["sent"]):
    key = m["sent"][:19]
    if key in wanted and key not in seen and m.get("text"):
        seen.add(key)
        print("    %s  %-12s  %s" % (key.replace("T", " "), m["where"], m["text"].split("\n")[0][:90]))

print("F4  the history of the file:")
print("    " + run("git", "log", "--date=format-local:%Y-%m-%d %H:%M:%S", "--format=%h %ad %s", "--", str(RULES)).replace("\n", "\n    "))
first = run("git", "log", "--format=%h", "--diff-filter=A", "--", str(RULES)).split("\n")[-1]
at_first = subprocess.run(["git", "show", "%s:%s" % (first, RULES)], capture_output=True).stdout
print("    SHA-256 of the file in the commit that added it (%s): %s; now: %s; the same: %s"
      % (first, hashlib.sha256(at_first).hexdigest(), sha(RULES), hashlib.sha256(at_first).hexdigest() == sha(RULES)))
copy = Path("download/2") / RULES.name
print("    the copy in download/2/: %s" % ("SHA-256 %s; the same as the file: %s" % (sha(copy), sha(copy) == sha(RULES)) if copy.is_file() else "missing"))

conv = Path("build/rules/NEW_HARD_RULES.md")
if conv.is_file():
    a, b = text.rstrip("\n").split("\n"), conv.read_text(encoding="utf-8").rstrip("\n").split("\n")
    diff = [(i + 1, x, y) for i, (x, y) in enumerate(zip(a, b)) if x != y]
    print("F5  the converted copy build/rules/NEW_HARD_RULES.md: %d lines against %d; lines that differ: %d" % (len(b), len(a), len(diff)))
    for i, x, y in diff:
        print("    line %d: %r -> %r" % (i, x, y))
else:
    print("F5  the converted copy is missing: run code/scripts/build_rules_file.sh first")

out = run("python3", "code/python/md2tex.py", str(RULES), "build/rules/test_of_the_converter.tex")
print("F6  the converter on the rule file itself: " + out.split("\n")[-1])
titles = [i + 1 for i, ln in enumerate(text.split("\n")) if ln.startswith("# ")]
print("    lines of the rule file that begin with '# ': %s" % titles)

info = run("pdfinfo", "NEW HARD RULES.pdf")
pages = re.search(r"Pages:\s+(\d+)", info)
log = Path("build/rules/NEW_HARD_RULES.log")
over = log.read_text(encoding="latin-1").count("Overfull") if log.is_file() else None
print("F7  NEW HARD RULES.pdf: %s pages; warnings of too wide lines in the log of its last build: %s" % (pages.group(1) if pages else "?", over))
if log.is_file():
    lines = log.read_text(encoding="latin-1").split("\n")
    for i, ln in enumerate(lines):
        if ln.startswith("Overfull"):
            print("    the warning: %s" % ln.strip()[:100])
            print("    the line it concerns begins: %s" % " ".join(lines[i + 1:i + 3]).strip()[:100])

print("F8  tools:")
for cmd in (["python3", "--version"], ["git", "--version"], ["pdfinfo", "-v"], ["latexmk", "-v"], ["pdflatex", "--version"]):
    first_line = next((ln for ln in run(*cmd).split("\n") if ln.strip()), "?")
    print("    %-9s %s" % (cmd[0], first_line[:100]))
