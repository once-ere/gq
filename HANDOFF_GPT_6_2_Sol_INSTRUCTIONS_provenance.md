# Provenance of the file "Instructions for the owner: how to turn PROJECT gq over to GPT 6.2 Sol with its handoff"
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1

## 1. What this file is

Rule C5 of the HARD RULES of PROJECT gq demands a provenance file for every document. This is the provenance file of
the instructions for the owner (`HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md`, `.tex`, `.pdf`, at the top of the
repository), of the text of the first message to the successor (`HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt`) and of the
test script (`code/scripts/check_turnover.sh`). It says where each part comes from, prints the programs and their
outputs, reports the reading by a separate reviewer, and states the limits. It is complete in itself.

**Who is who.** *The owner*: Patrick Lee Nash, Ph.D., who set the task of the project. *The assistant*: Claude, the
AI system that worked on the project on 4 and 5 December 2026 and wrote this file. *The successor*: GPT 6.2 Sol.
*The coordinator*: a second session of the same AI system, which speaks with the owner in the chat of the project.
*The handoff*: the file `HANDOFF_GPT_6_2_Sol` at the top of the repository, which hands the project over to the
successor. *A reviewer*: a separate, fresh session of an AI system that the assistant starts for the reading that
rule E5 demands; it sees nothing of the assistant's work except the files that its brief names. *The record of the
session*: the file in which the application that runs the assistant keeps every message and every answer of a
tool, with the times. Times are in Coordinated Universal Time (UTC).

## 2. The order

The owner wrote in the chat of the project on 5 December 2026 at 15:33:33 UTC; the coordinator passed the message
on. It is the last of the following five messages, which a program took from the record of the session (the other
four are the orders to which the handoff answers):

<!-- GQ:FILE reports/handoff/provenance_orders.txt -->
File `reports/handoff/provenance_orders.txt`:

```
lines    39
bytes    4234
sha256   a75b826b13285b2c1ed64cb9275b7e393e61477ab3edb8dcaa9c1505a2b1d6e0
```

~~~~
====================================================================================================
2026-12-05 13:45:09 UTC, written in the thread: the stop order; the order to prepare the handoff (message 9 of the handoff)
----------------------------------------------------------------------------------------------------
"Needs you: The model's own forces put the spin-one pair below the spin-zero pair the project is built on (note D4). The choices are to keep the spin-zero superfluid as a stated assumption, build on the spin-one pair, or change the model".

YOU were CLEARLY told to change Vds and/or gauge group cg \rtimes ncg if a problem like this arises:  DO YOU REMEMBER the following instruction:
You must analyze
all possible viable identifications of dark matter and dark energy
with any or all of these new fields
[superfluid or a superconductor  boson singlet  (\(S=0\)) field, new Goldstone bosons that
appear in virtue of spontaneous symmetry breaking and acquire a gravitational interactionn via
the 'Higgs' type Mechanism described above; even the zeugon may play a role].
that have acquired a gravitational interactionn via
If no viable identifications of dark matter and dark energy exist the choose a new Vds
and/or new gauge group cg \rtimes ncg. 

Since you cannot follow instructions, DO THIS NOW: PAUSE and/or STOP your stages. PREPARE A complete, precise, correct HANDOFF, in entirety,  to GPT 6.2 Sol , who will be told  to start from scratch and follow instructions and re-do , correctly, your entire task. DO THIS NOW!
====================================================================================================
2026-12-05 13:59:31 UTC, written in the thread: the stop order repeated (message 11)
----------------------------------------------------------------------------------------------------
ARE you an idiot? you say 'The stages have not stopped yet, and the handoff has not been started'. I repeat: DO THIS NOW: PAUSE and/or STOP your stages. PREPARE A complete, precise, correct HANDOFF, in entirety,  to GPT 6.2 Sol , who will be told  to start from scratch and follow instructions and re-do , correctly, your entire task. DO THIS NOW!
Can you understand this, and act correctly? If not, how should i re-phrase it so you are able to understand.
====================================================================================================
2026-12-05 14:54:54 UTC, written in the project chat: the order to include the six new rules in the handoff (message 14)
----------------------------------------------------------------------------------------------------
please add these six rules to the project instructions, and revise the handoff to GPT so that these rules are included
====================================================================================================
2026-12-05 15:12:21 UTC, written in the project chat: the adoption of the HARD RULES in sections A to E (message 16)
----------------------------------------------------------------------------------------------------
We immediately adopt your refactored set of HARD RULES,
but remove the part
'Each rule ends with the old rule numbers it comes from'
because this part may be difficult to parse and interpret. FOR MY RECORDS, create a markdown file named "NEW HARD RULES.md" that contains your refactored set of HARD RULES, write this file to the workspace folder and push it to the repo.
====================================================================================================
2026-12-05 15:33:33 UTC, written in the project chat: the order to check the handoff, to fix all problems, and to write instructions for its use (message 17)
----------------------------------------------------------------------------------------------------
Check and verify the handoff for GPT 6.2 Sol; fix all problems.
Create a correct, precise , well organized set of instructions, in entirety, for  employing this handoff for GPT 6.2 Sol when  turning this project over to GPT 6; create markdown, tex and pdf instructions , and write these files to the workspace folder and push them to the repo.
====================================================================================================
~~~~
<!-- GQ:END -->

The program that wrote this file of messages:

<!-- GQ:FILE code/python/handoff_provenance_orders.py -->
File `code/python/handoff_provenance_orders.py`:

```
lines    37
bytes    2150
sha256   62bdc8330a33e9260887a97da5ef1f3f74b49e70c3a584443c767c1c1d31ecad
```

~~~~
#!/usr/bin/env python3
"""
handoff_provenance_orders.py  --  PROJECT gq: write the orders of the owner that the handoff for GPT 6.2 Sol
answers, word for word, into one text file, for the provenance file of the handoff.

WHY THIS PROGRAM EXISTS
    The provenance file of the handoff prints the owner's orders to which the handoff answers.  Typed again by hand
    they could differ from what he wrote.  This program takes them from the data file that the program
    handoff_extract_owner.py made from the record of the session, and writes each with its time.

USE (from the top folder of the repository)
    python3 code/python/handoff_provenance_orders.py
    It writes reports/handoff/provenance_orders.txt.  Python 3.10 or later, standard library only.
"""
import json
from pathlib import Path

data = json.load(open("reports/handoff/owner_messages.json", encoding="utf-8"))
wanted = {  # the time of sending (UTC) and the reason why the order is printed
    "2026-12-05T13:45:09Z": "the stop order; the order to prepare the handoff (message 9 of the handoff)",
    "2026-12-05T13:59:31Z": "the stop order repeated (message 11)",
    "2026-12-05T14:54:54Z": "the order to include the six new rules in the handoff (message 14)",
    "2026-12-05T15:12:21Z": "the adoption of the HARD RULES in sections A to E (message 16)",
    "2026-12-05T15:33:33Z": "the order to check the handoff, to fix all problems, and to write instructions for its use (message 17)",
}
out = []
for m in data:
    if m["sent"] in wanted and m["sent"] not in [o[0] for o in out]:
        out.append((m["sent"], wanted[m["sent"]], m["where"], m["text"].rstrip("\n")))
assert len(out) == len(wanted), [o[0] for o in out]
lines = []
for sent, why, where, text in out:
    assert all(ord(c) < 128 and c != "\t" for c in text), sent
    lines += ["=" * 100, f"{sent[:10]} {sent[11:19]} UTC, written in the {where}: {why}", "-" * 100] + text.split("\n")
lines.append("=" * 100)
Path("reports/handoff/provenance_orders.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
print("provenance_orders: written reports/handoff/provenance_orders.txt with", len(out), "messages")
~~~~
<!-- GQ:END -->

## 3. Where each part of the instructions comes from

| section of the instructions | source |
|:--|:--|
| Section 0 | the order of Section 2; the names of the files of the repository |
| Section 1.1 | the rule that two agents never write in one folder at the same time, which the assistant draws from the way git works; the command is the ordinary one of git |
| Section 1.2 | the rules A1 and A2 of the HARD RULES; question 1 of Section 13 of the handoff |
| Sections 1.3, 1.4 | the test script of Section 5 of this file; the fingerprints of Section 8 of the instructions, which the program that fills the marked blocks writes at each build |
| Section 1.5 | the rules A3, A4 and B2 |
| Section 1.6 | Sections 4.1, 4.3 and 4.10 of the handoff: the owner's messages 3, 4 and 13 and the task |
| Section 2 | written new; what is and is not given follows from Section 11 of the handoff |
| Section 3 | the file of the first message, printed by the program that fills the marked blocks |
| Section 4 | the rules of the HARD RULES (A1, A3 to A5, B1 to B3, C1 to C6, E1 to E6), the task (its items [1] to [8] and the passages on the journal and on Lord's paper), the owner's messages 3, 4, 12 and 13, and Sections 3.4, 4, 11 and 13 of the handoff |
| Section 5 | the conventions of the repository (the build gate, the ledger, the folder of the reports); the test script |
| Section 6 | the rules B1 and B2; Section 2.7 of the handoff |
| Section 7 | written new |
| Section 8 | the test script and the fingerprints, printed by the program that fills the marked blocks |

## 4. The first message

The text of `HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt` was written by the assistant for this order. It contains only
ASCII characters, so that it can be pasted into any program. It names two files that the successor must read: the
rule file and the handoff. Naming them is its purpose; it does not send the owner to another file for a definition.
Its ten points of Step 2 are the ten rows of the table of Section 4 of the instructions, so that the owner can test
each answer against one row.

## 5. The test script

The script `code/scripts/check_turnover.sh` was written for this order. It changes nothing in the folder, starts no
Wolfram program, uses no network, and reads nothing outside the folder. Its twelve tests are listed at its head; the
script is printed word for word in Section 8 of the instructions. The command and its output when the instructions
were built (at that moment three tests fail by necessity: the provenance file of the handoff and the new documents
had not yet been read by reviewers, and the files of this very build were not yet committed; after the commit and
the readings the script is run again, and its output then is in Section 7 of this file):

```
code/scripts/check_turnover.sh > reports/handoff/check_turnover_build.out.txt
```

<!-- GQ:FILE reports/handoff/check_turnover_build.out.txt -->
File `reports/handoff/check_turnover_build.out.txt`:

```
lines    13
bytes    1330
sha256   2984c707338cbc5d953e7d9b981f13027d0a46fab55da074e9b10c1ab9c3c835
```

~~~~
PASS  T1 the working folder is /Users/nsh/Developer/github/gq
PASS  T2 the 30 input files are present, ignored, and not in the repository
PASS  T3 no prompt file and no file of download/ is in the repository
PASS  T4 check_wolfram_lock: only /Applications/WolframScript.app and /Applications/Wolfram.app can be started
PASS  T5 every Wolfram program tests its kernel; no program names a path inside a folder Documents
FAIL  T6; no .tex: HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md; no .pdf: HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md
FAIL  T7; the gate fails for HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md; the gate fails for HANDOFF_GPT_6_2_Sol_provenance.md
PASS  T8 every document under the rules has its provenance file
FAIL  T9; no report of a reviewer for HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md; no report of a reviewer for HANDOFF_GPT_6_2_Sol_provenance.md; no report of a reviewer for provenance/timeouts/HANDOFF_T3_reviewers.md; no report of a reviewer for provenance/timeouts/T3_reviewers.md
PASS  T10 every row of the claims ledger names a document that exists
FAIL  T11 uncommitted changes: [ M HANDOFF_GPT_6_2_Sol.md  M HANDOFF_GPT_6_2_Sol.pdf  M HANDOFF_GPT_6_2_Sol.tex A  HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt AM HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md]; commits not pushed: 0
PASS  T12 the folder download/2/ exists (27 files)
SOME TESTS FAIL
~~~~
<!-- GQ:END -->

The script that writes the fingerprints of the rule file for Section 8 of the instructions (the program that fills
the marked blocks cannot read a name with a space):

<!-- GQ:FILE code/scripts/rules_fingerprints.sh -->
File `code/scripts/rules_fingerprints.sh`:

```
lines    14
bytes    836
sha256   55d0013b73b080de00c97edaabece2867ae8330215e95f6c031080842ca6be38
```

~~~~
#!/usr/bin/env bash
# rules_fingerprints.sh -- PROJECT gq: write the SHA-256 fingerprints and sizes of the rule file in its two forms,
# whose names contain a space, to reports/handoff/rules_fingerprints.txt, for the instructions on the use of the
# handoff (the program that fills the blocks of a document cannot read a name with a space).
# USE (from the top folder of the repository): code/scripts/rules_fingerprints.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
{
  echo "SHA-256 fingerprints (first column) and sizes in bytes of the rule file, by: shasum -a 256 and wc -c"
  for f in "NEW HARD RULES.md" "NEW HARD RULES.pdf"; do
    printf '%s  %s bytes  %s\n' "$(shasum -a 256 "$f" | cut -d' ' -f1)" "$(wc -c < "$f" | tr -d ' ')" "$f"
  done
} > reports/handoff/rules_fingerprints.txt
cat reports/handoff/rules_fingerprints.txt
~~~~
<!-- GQ:END -->

## 6. The reading by a separate reviewer (rule E5)

It was under way when this state of the file was built.

## 7. The test script after the commit

The script is run again after the commit; this state of the file was built before it.

## 8. The build

The command (from the top folder of the repository):

```
code/scripts/build_doc.sh HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md HANDOFF_GPT_6_2_Sol_INSTRUCTIONS_provenance.md
```

The script fills the marked blocks, runs the build gate (the instructions make no statement of physics; the gate
finds no claim in them and passes), turns the text into LaTeX and compiles it under the time limit of 360 seconds.
The assistant looked at every page of the PDF of the instructions as an image after the last build.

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

## 9. Limits

1. The instructions do not say how GPT 6.2 Sol is given access to the folder and to the computer: that depends on
   the form of that program that the owner uses, of which the assistant knows nothing.
2. The test script tests the conventions of this repository. A successor that keeps other conventions must change
   the script, and say so.
3. The table of Section 4 of the instructions gives the core of a correct answer; a good answer may say more.
4. The test of the handed-over files rests on their SHA-256 fingerprints at the commit that contains the
   instructions. A later change of a file changes its fingerprint; Section 1.4 of the instructions says what the
   owner then does.
