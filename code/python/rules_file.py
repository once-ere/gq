#!/usr/bin/env python3
"""
rules_file.py  --  PROJECT gq: write the file "NEW HARD RULES.md" from the records, unchanged.

WHY THIS PROGRAM EXISTS
    On 5 December 2026 the owner of the project adopted a refactored set of his HARD RULES (sections A
    to E) and ordered a Markdown file "NEW HARD RULES.md" with that set, for his records.  The set was
    written by the coordinator of the project in the chat of the project (15:03:30 UTC), where the
    rules carried marks with the numbers of the old rules they came from; the owner adopted it without those
    numbers (15:12:21 UTC), and the coordinator passed the text without them on to the assistant
    (15:12:58 UTC).  A text typed again by hand could differ from the adopted one.  This program takes
    the text from two places of the record of the assistant's session (both written by the coordinator)
    and writes the file only if both give the same text:
      way 1  the text that the coordinator passed on, between its lines =====BEGIN===== and =====END=====;
      way 2  the text of the coordinator's message in the chat of the project, as the tool of the
             application returned it, with the marks " [old ...]" at the ends of the rules removed.

USE
    python3 code/python/rules_file.py SESSION_RECORD.jsonl build/original_hard_rules.md
    This reproduces sections A through E only. Keep the historical output separate from the active rules.
    The record lies outside the repository, in the folder in which the application keeps the
    assistant's sessions.  Python 3.10 or later, standard library only.
"""
import hashlib
import html
import json
import re
import sys

src, dst = sys.argv[1], sys.argv[2]


def strings(obj, acc):
    if isinstance(obj, str):
        acc.append(obj)
    elif isinstance(obj, dict):
        for v in obj.values():
            strings(v, acc)
    elif isinstance(obj, list):
        for v in obj:
            strings(v, acc)


way1 = way2 = None
with open(src, encoding="utf-8", errors="replace") as f:
    for line in f:
        if "=====BEGIN=====" not in line and "Here is the refactored set" not in line:
            continue
        try:
            rec = json.loads(line)
        except ValueError:
            continue
        if rec.get("type") not in ("user", "queue-operation"):
            continue
        acc = []
        strings(rec, acc)
        for s in acc:
            if way1 is None and "=====BEGIN=====" in s and "=====END=====" in s and "<relay " in s:
                body = html.unescape(s[s.index("=====BEGIN=====") + len("=====BEGIN====="):s.index("=====END=====")])
                lines = body.strip("\n").split("\n")
                indent = min(len(ln) - len(ln.lstrip(" ")) for ln in lines if ln.strip())
                way1 = "\n".join(ln[indent:].rstrip() for ln in lines).strip("\n") + "\n"
            start = s.find('{"messages":[')
            if way2 is None and start >= 0 and "Here is the refactored set" in s:
                try:
                    answer, _ = json.JSONDecoder().raw_decode(s[start:])
                except ValueError:
                    continue
                for m in answer.get("messages", []):
                    body = m.get("body", "")
                    if m.get("author") == "agent" and body.startswith("Here is the refactored set"):
                        block = body[body.index("```\n") + 4:]
                        block = block[:block.index("\n```")]
                        block = re.sub(r" \[old [0-9, ]+\]$", "", block, flags=re.M)
                        way2 = "\n".join(ln.rstrip() for ln in block.split("\n")).strip("\n") + "\n"
if way1 is None or way2 is None:
    sys.exit(f"rules_file: a source was not found in the record (way 1: {way1 is not None}, way 2: {way2 is not None})")
if way1 != way2:
    a, b = way1.split("\n"), way2.split("\n")
    for i, (x, y) in enumerate(zip(a, b), 1):
        if x != y:
            sys.exit(f"rules_file: the two sources differ at line {i}:\n  passed on: {x!r}\n  chat:      {y!r}")
    sys.exit(f"rules_file: the two sources differ in length ({len(a)} and {len(b)} lines)")
if any(ord(c) > 127 for c in way1):
    sys.exit("rules_file: the text contains a character that is not plain ASCII")
with open(dst, "w", encoding="utf-8") as g:
    g.write(way1)
print(f"rules_file: the two sources agree: {len(way1.splitlines())} lines, {len(way1)} characters, "
      f"SHA-256 {hashlib.sha256(way1.encode('utf-8')).hexdigest()}")
print(f"rules_file: written: {dst}")
