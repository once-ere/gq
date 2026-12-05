# Provenance of the file "NEW HARD RULES.md": the HARD RULES of PROJECT gq as the owner adopted them on 5 December 2026
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1

## 1. What this file is

The file `NEW HARD RULES.md` at the top of the repository holds the HARD RULES of PROJECT gq in the form that the
owner of the project adopted on 5 December 2026: five sections, A to E, with twenty-six rules. He ordered the file
for his records. The present file is its provenance file: it says where the text comes from, how it was written
without being typed again, how its LaTeX and PDF forms were made, and what was not done. It is complete in itself.

**Who is who.** *The owner*: Patrick Lee Nash, Ph.D., who sets the rules and the task of the project. *The
assistant*: Claude, the AI system that does the work of the project and wrote this file. *The coordinator*: a second
session of the same AI system, which speaks with the owner in the chat of the project and passes his messages on to
the assistant. *The record of the session*: the file in which the application that runs the assistant keeps every
message that the assistant received and every answer of a tool, with the times. Times are in Coordinated Universal
Time (UTC) on 5 December 2026.

## 2. The order of the owner

The owner wrote in the chat of the project at 15:12:21 UTC (printed from the chat, complete and unchanged):

~~~~
We immediately adopt your refactored set of HARD RULES,
but remove the part
'Each rule ends with the old rule numbers it comes from'
because this part may be difficult to parse and interpret. FOR MY RECORDS, create a markdown file named "NEW HARD RULES.md" that contains your refactored set of HARD RULES, write this file to the workspace folder and push it to the repo.
~~~~

## 3. Where the text of the rules comes from

1. The task of the project, given on 4 December 2026, begins with eleven HARD RULES, numbered 0 to 10.
2. At 14:34:34 UTC the coordinator proposed six further rules to the owner, against statements that are written
   without a computation. At 14:54:54 UTC the owner adopted them:

~~~~
please add these six rules to the project instructions, and revise the handoff to GPT so that these rules are included
~~~~

3. At 14:58:02 UTC the owner wrote his rules as one list, numbered 0 to 16, in which the six new rules have the
   numbers 11 to 16.
4. At 15:03:00 UTC the owner asked the coordinator for a new form of that list. His message begins with the line

~~~~
refine and refactor the following HARD RULES, such that the new rules are equivalent to the old:
~~~~

   and continues with the list of the rules 0 to 16.
5. At 15:03:30 UTC the coordinator answered with the refactored set, in five sections A to E. In that answer every
   rule ended with a mark of the form "[old 6]", which named the old rules that it came from.
6. At 15:12:21 UTC the owner adopted the refactored set without those marks (Section 2), and at 15:12:58 UTC the
   coordinator passed the text without the marks on to the assistant.

## 4. How the file was written

The assistant did not type the text. The following program takes it from the record of the session in two
independent ways: the text that the coordinator passed on, and the answer of the coordinator in the chat of the
project (which the assistant had read with the tool of the application that returns the messages of the chat) with
the marks of the old rule numbers removed. It writes the file only if both ways give the same text, character for
character. The program, complete:

<!-- GQ:FILE code/python/rules_file.py -->
File `code/python/rules_file.py`:

```
lines    89
bytes    4362
sha256   cd812fd2ae6e4eebcc5d72b7131e87582bbed430ce0c443d5457d99fabbee522
```

~~~~
#!/usr/bin/env python3
"""
rules_file.py  --  PROJECT gq: write the file "NEW HARD RULES.md" from the records, unchanged.

WHY THIS PROGRAM EXISTS
    On 5 December 2026 the owner of the project adopted a refactored set of his HARD RULES (sections A
    to E) and ordered a Markdown file "NEW HARD RULES.md" with that set, for his records.  The set was
    written by the coordinator of the project in the chat of the project (15:03:30 UTC), where each
    rule ended with the numbers of the old rules it came from; the owner adopted it without those
    numbers (15:12:21 UTC), and the coordinator passed the text without them on to the assistant
    (15:12:58 UTC).  A text typed again by hand could differ from the adopted one.  This program takes
    the text from the record of the assistant's session in two independent ways and writes the file
    only if both give the same text:
      way 1  the text that the coordinator passed on, between its lines =====BEGIN===== and =====END=====;
      way 2  the text of the coordinator's message in the chat of the project, as the tool of the
             application returned it, with the marks " [old ...]" at the ends of the rules removed.

USE
    python3 code/python/rules_file.py SESSION_RECORD.jsonl "NEW HARD RULES.md"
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
~~~~
<!-- GQ:END -->

The command, with the full path of the record written here as RECORD, and its complete output:

```
python3 code/python/rules_file.py RECORD "NEW HARD RULES.md"
```

<!-- GQ:FILE reports/handoff/rules_file.out.txt -->
File `reports/handoff/rules_file.out.txt`:

```
lines    2
bytes    175
sha256   5b1a5829b4d34846270d6b9441ff167a1ad41931dc378e9b118a50cab86479fe
```

~~~~
rules_file: the two sources agree: 127 lines, 6013 characters, SHA-256 b6aaf37d37bc3d5e1416e6d6b259c699cc87f592fb1c93a7845b9512a79fa9cd
rules_file: written: NEW HARD RULES.md
~~~~
<!-- GQ:END -->

The program was run twice; the second run wrote a file identical to the first. The file was committed and pushed
at once, as commit d7d6995, sent to the owner in the thread and copied into his folder `download/2/`.

## 5. The LaTeX and PDF forms

The rules of the project demand a LaTeX and a PDF form of every Markdown file. The converter of the project accepts
one line of the form "# ..." in a file, the title; the rule file ends with a second such line. The LaTeX tools also
handle a file name with spaces badly. The following script therefore converts a copy with another name, in which
only that last line is written in bold type, and copies the results back under the name of the file. No word of
the rules is changed. The PDF has three pages; one line, which ends with the long name of the working folder, is a
few points wider than the page. The script, complete:

<!-- GQ:FILE code/scripts/build_rules_file.sh -->
File `code/scripts/build_rules_file.sh`:

```
lines    31
bytes    1912
sha256   c45c5cbd6401b422e019815bd013c365c6fb7968b7c568377f160114336e92b8
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# build_rules_file.sh  --  PROJECT gq: make the LaTeX and the PDF form of the
# file "NEW HARD RULES.md" (the HARD RULES of the owner of the project).
#
# WHY A SCRIPT OF ITS OWN.  The file is the owner's text and must stay exactly
# as he adopted it.  It differs from the documents of the project in two ways
# that the converter code/python/md2tex.py does not accept: its last line is a
# second line of the form "# ...", and its name contains spaces, which the
# LaTeX tools handle badly.  This script therefore works on a copy with another
# name, in which only that last line is written as a line in bold type, and
# copies the results back under the name of the file.  No word is changed.
# The file is not sent through the build gate of the claims: it is the text of
# the rules themselves, a record, and it makes no statement of physics.
#
# USE (from the top folder of the repository):  code/scripts/build_rules_file.sh
# -----------------------------------------------------------------------------
set -euo pipefail
cd "$(dirname "$0")/../.."
src="NEW HARD RULES.md"
out=build/rules
mkdir -p "$out"
test "$(tail -n 1 "$src")" = "# END OF HARD RULES"
sed '$s/^# END OF HARD RULES$/**END OF HARD RULES**/' "$src" > "$out/NEW_HARD_RULES.md"
python3 code/python/md2tex.py "$out/NEW_HARD_RULES.md" "$out/NEW_HARD_RULES.tex"
( cd "$out" && timeout 360 latexmk -pdf -interaction=nonstopmode -halt-on-error NEW_HARD_RULES.tex > latexmk.stdout 2>&1 )
cp "$out/NEW_HARD_RULES.tex" "NEW HARD RULES.tex"
cp "$out/NEW_HARD_RULES.pdf" "NEW HARD RULES.pdf"
pages="$(pdfinfo "NEW HARD RULES.pdf" | awk '/^Pages/{print $2}')"
over="$(grep -c "Overfull" "$out/NEW_HARD_RULES.log" || true)"
echo "build_rules_file: NEW HARD RULES.md -> NEW HARD RULES.tex, NEW HARD RULES.pdf ($pages pages, $over overfull-box warnings)"
~~~~
<!-- GQ:END -->

The tools:

<!-- GQ:TOOLS -->
```
operating system
    version  macOS 27.2.1, Darwin 27.2.0, arm64
    path     -
WolframScript
    version  WolframScript 1.14.0 for Mac OS X ARM (64-bit)
    path     /Applications/WolframScript.app/Contents/MacOS/wolframscript
Wolfram kernel
    version  15.0.1 for Mac OS X ARM (64-bit) (July 2, 2026)
    path     /Applications/Wolfram.app/Contents/MacOS/WolframKernel
Rust compiler
    version  rustc 1.100.1 (20ddd0171 2026-11-25)
    path     /Users/nsh/.cargo/bin/rustc
Cargo
    version  cargo 1.100.1 (3acc79c0c 2026-11-05)
    path     /Users/nsh/.cargo/bin/cargo
Python
    version  Python 3.15.2
    path     /opt/homebrew/bin/python3
pdfTeX
    version  pdfTeX 3.141592653-2.6-1.40.29 (TeX Live 2026)
    path     /Library/TeX/texbin/pdflatex
latexmk
    version  Latexmk, John Collins, 9 March 2026. Version 4.88
    path     /Library/TeX/texbin/latexmk
timeout
    version  timeout (GNU coreutils) 9.12
    path     /opt/homebrew/opt/coreutils/libexec/gnubin/timeout
```
<!-- GQ:END -->

## 6. What was not done

1. The assistant did not compare the refactored rules with the rules 0 to 16, rule by rule. The coordinator wrote
   to the owner that nothing is dropped and nothing is added, and it named two places where the old wording can be
   read in two ways and where it kept the owner's words: the order of the programming languages (rule D3), and what
   the words "these instructions" cover (rule B4). The owner adopted the set as it stands.
2. The rule file is not sent through the build gate of the claims of the project. It is the text of the rules
   themselves, a record of the owner's words, and it makes no statement of physics. This provenance file is sent
   through the gate, and it contains no claim.
3. That the file agrees with what the owner read in the chat rests on the answers of the tool that returns the
   messages of the chat, as they stand in the record of the session. Only the owner can confirm it from the chat
   itself.
