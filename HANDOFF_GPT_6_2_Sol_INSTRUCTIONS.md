# Instructions for the owner: how to turn PROJECT gq over to GPT 6.2 Sol with its handoff
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 2

## 0. What this file is, and for whom

**Restarting after a session limit? Use Section 9.** Sections 1 through 8 describe the original turnover from the
stopped model; Section 9 resumes the successor's already-pushed work on `main`.

This file is written for the owner of PROJECT gq, Patrick Lee Nash, Ph.D. It carries out his order of 5 December
2026, 15:33:33 UTC, printed here word for word:

~~~~
Check and verify the handoff for GPT 6.2 Sol; fix all problems.
Create a correct, precise , well organized set of instructions, in entirety, for  employing this handoff for GPT 6.2 Sol when  turning this project over to GPT 6; create markdown, tex and pdf instructions , and write these files to the workspace folder and push them to the repo.
~~~~

It says, step by step: what the owner does before the turnover (Section 1); what he gives to GPT 6.2 Sol, in which
order (Section 2); the complete text of the first message (Section 3); what GPT 6.2 Sol must read and confirm before
it does anything else, and what a correct answer contains (Section 4); how the owner checks that it has started
correctly, with a script that he can run himself (Section 5); and what he does when something goes wrong
(Section 6). Every step is complete in this file. Files of the repository are named because they are handed over
or run, not because this file needs them to be read.

**Words used in this file.** *The owner*: Patrick Lee Nash, Ph.D. *The successor*: GPT 6.2 Sol. *The assistant*:
Claude, the AI system that worked on the project on 4 and 5 December 2026 and wrote this file. *The coordinator*: a
second session of the same AI system that speaks with the owner in the chat of the project. *The folder*:
`/Users/nsh/Developer/github/gq` on the owner's computer. *The repository*: `https://github.com/once-ere/gq.git`,
branch `main`. *The handoff*: the file `HANDOFF_GPT_6_2_Sol` at the top of the folder, in three forms with the endings `.md`,
`.tex` and `.pdf`, which
contains the task word for word, every later message of the owner, the state of the work, and the reasons why the
work was stopped. *The HARD RULES*: the text of the file `NEW HARD RULES.md` at the top of the folder, which the
owner adopted on 5 December 2026 at 15:12:21 UTC. Times are in Coordinated Universal Time (UTC); the owner's clock
is eight hours behind.

**The three files that go to the successor.**

| file | what it is | how it is given |
|:--|:--|:--|
| `NEW HARD RULES.md` (and its `.pdf`) | the HARD RULES, sections A to F | as standing instructions (Section 2, step 1); the `.pdf` only in the case of Section 2, step 3 |
| `HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt` | the first message, printed in full in Section 3 | pasted as the first message (Section 2, step 2) |
| `HANDOFF_GPT_6_2_Sol.md` and `.pdf` | the handoff | the successor reads it in the folder; attached only if it cannot read the folder (Section 2, step 3) |

Their sizes and SHA-256 fingerprints, at the commit that contains this file, are printed in Section 8, so that the
owner can test that he gives the right versions.

## 1. Before the turnover

**1.1 End the work of the assistant in the folder.** Two AI systems must never write in the same folder at the same
time: they would overwrite each other's files and commits. Tell the coordinator, in the chat of the project, that
the assistant stops all work in the folder. The assistant's last commit is the state from which the successor
starts. The owner records it with this command, given in the folder:

```
TZ=UTC git log -1 --format='%h %ad %s' --date=format-local:'%Y-%m-%d %H:%M UTC'
```

**1.2 Decide where the successor works.** By the rules A1 and A2 the successor works in the folder and pushes to the
repository. If the owner wants another folder or another repository, he changes the rules A1 and A2 first, and
gives the changed text in step 1 of Section 2. The handoff lists this as an open question (its Section 13,
question 1); this file assumes the folder and the repository of the rules.

**1.3 Bring the folder up to date and test it.** In the folder:

```
git pull origin main
code/scripts/check_turnover.sh
```

The second command is the test script of Section 5.3. Before the turnover every one of its twelve tests must print
PASS, and its last line must be `ALL TESTS PASS`. The owner keeps its output: it is the state at the turnover.

**1.4 Test that the files are the right versions.** In the folder:

```
shasum -a 256 "NEW HARD RULES.md" HANDOFF_GPT_6_2_Sol.md HANDOFF_GPT_6_2_Sol.pdf HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt
```

Each fingerprint must be the one printed for that file in Section 8 (the first column of the output is the
fingerprint). If one differs, the file was changed after
this file was made; the owner then decides whether the changed file is the one he wants to give.

**1.5 Give the successor the computer.** Rule A3 demands that every calculation in the Wolfram Language, in Rust and
in Python runs on this computer, and rule A4 names the applications `/Applications/WolframScript.app` and
`/Applications/Wolfram.app`. Rule F makes IDA in Wolfram `NDSolve` mandatory and requires the owner's pure-Rust
SUNDIALS implementation for Rust and Python differential-equation integrations: CVODE for ordinary differential
equations, IDA for differential-algebraic equations, or another applicable SUNDIALS algorithm. RK4 is prohibited.
Use the source at <https://github.com/once-ere/rustSolveIt_macos-silicon_SUNDIALS_7_8_0.git>. The successor must
therefore run in a form that can read and write files in the folder
and start programs on this computer. If the form of GPT 6.2 Sol that the owner uses cannot do this, it cannot follow
the rules A3 and A4; by rule B2 it must then say so, and the owner decides.

**1.6 Three things that must stay as they are.**

1. The owner's input files at the top of the folder (the papers, the Mathematica notebooks, the files
   `context_M31.*` and the files `prompt*.txt`) are never committed. The local list of ignored files, `.gitignore`,
   keeps them out of the repository. That list is not itself part of the repository: a fresh copy of the repository
   has no such protection, and in such a copy the command `git add -A` must not be used before a list has been made.
2. The second copy of the Wolfram application in the owner's Documents folder is not licensed and is off limits. It
   must never be started, read, listed or probed. The plain command `wolframscript` starts exactly that copy. In
   the folder every Wolfram program is started with the script `code/scripts/wolfram_run.sh`.
3. The folder `download/` is the owner's own. Every file that is offered to him is also copied into `download/2/`.

## 2. What to give the successor, in this order

**Step 1. The HARD RULES as standing instructions.** If the program in which GPT 6.2 Sol runs has a place for
standing instructions of a project, the owner puts there the complete text of `NEW HARD RULES.md`, unchanged. If it
has no such place, he pastes that text at the head of the first message of step 2.

**Step 2. The first message.** The owner sends, unchanged, the text of `HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt`
(printed in Section 3). It tells the successor what to read, in which order, and to answer ten points before it
does anything else.

**Step 3. The handoff, only if the successor cannot read the folder.** In the folder the successor reads
`HANDOFF_GPT_6_2_Sol.md` itself. A successor that cannot read the folder cannot follow the rules A3 and A4 either
(Section 1.5); the owner then decides first whether to go on at all. If he goes on, he attaches
`HANDOFF_GPT_6_2_Sol.pdf` and `NEW HARD RULES.pdf` to the first message, so that the successor can at least read
them.

**What the owner does not give.** Not the documents of the stopped model, not its manuscript, not the earlier
handoff file `HANDOFF.md`, not the task record `TASK_RECORD.md`, and not the provenance notes. The handoff says
what is in them and which parts the successor may use after its own tests; the successor finds them in the folder
when it needs them. The task itself needs no separate message: the handoff prints it word for word in its
Section 3.1, and every later message of the owner in its Section 3.2. If the owner changes the task or adds to it, his new
words hold, and he sends them as a message of their own after the answers of Section 4.

## 3. The first message, word for word

This is the complete text of the file `HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt`:

<!-- GQ:FILE HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt -->
File `HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt`:

```
lines    50
bytes    3629
sha256   afa8d22f0f92915c3a55d0917058750d902e11586252dd75c3ea6943dc7b223a
```

~~~~
PROJECT gq: first message to GPT 6.2 Sol

You are taking over PROJECT gq. Another AI system (Claude) worked on it on 4 and 5 December 2026. The owner of the
project, Patrick Lee Nash, Ph.D., stopped that work because it did not follow one instruction of the task, and he
asks you to start from scratch, to follow the instructions, and to do the entire task again, correctly.

WHERE YOU WORK
On the owner's computer, in the folder /Users/nsh/Developer/github/gq, with the repository
https://github.com/once-ere/gq.git (branch main). The HARD RULES of the project are the text of the file
"NEW HARD RULES.md" at the top of that folder. They bind you from your first step to your last.
For a restart after a session limit, use Section 9 of HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md instead of the
fresh-turnover steps below.

SOLVERS (HARD RULES SECTION F)
Use /Applications/WolframScript.app and /Applications/Wolfram.app through code/scripts/wolfram_run.sh.
Use IDA in Wolfram NDSolve, and use CVODE, IDA, or another applicable SUNDIALS algorithm from the owner's
pure-Rust repo for executable Rust and Python:
https://github.com/once-ere/rustSolveIt_macos-silicon_SUNDIALS_7_8_0.git
Never use RK4. CVODE instead of RK4 always.

STEP 1. READ, COMPLETELY AND IN THIS ORDER, AND NOTHING ELSE YET
  (a) the file "NEW HARD RULES.md";
  (b) the file HANDOFF_GPT_6_2_Sol.md, all its sections, numbered 0 to 16 (if you cannot read Markdown, read
      HANDOFF_GPT_6_2_Sol.pdf). Section 3.1 holds the task word for word, Section 3.2 every later message of the
      owner word for word, Section 2 the reason why the earlier work was stopped.

STEP 2. ANSWER, IN ONE MESSAGE, EACH OF THE TEN POINTS BELOW, IN YOUR OWN WORDS, NUMBERED AS HERE.
Begin no other work until the owner has read your answers and has written "go".
  1. The working folder and the repository; what you may read on this computer and what you must never read.
  2. How you will start every Wolfram program; which copy of the Wolfram application you must never start, read,
     list or probe; how you will verify which kernel really runs; and how you will enforce the solver rules in
     Wolfram, Rust and Python.
  3. What the limit of 360 seconds of rule A5 applies to, and the five things that you do when it is exceeded.
  4. The requirement about the superfluid of pairs of spin zero, and what you do when a model does not meet it
     (items [3], [5] and [6] of the task, and message 12 of the owner).
  5. The order of work that the rules E1 to E6 prescribe, and what the claims ledger, the build gate and the
     reading by separate reviewers will be in your own work.
  6. What you will not take over from the stopped model, and what you may use after you have tested it yourself.
  7. Which files you must never commit, what you must never write anywhere, and what you must never do on the
     server of the journal.
  8. Where every file that you offer to the owner for download is also copied.
  9. The questions that you need the owner to answer (Section 13 and Section 3.4 of the handoff), each asked once,
     each with the reading that you will use until he answers.
  10. Your first five steps after "go", in order, each with the program that you will write and run before you
     write any sentence about its subject.

STEP 3. AFTER "GO"
Work under the HARD RULES. Read the owner's messages between short working steps; a stop order of the owner is
carried out before anything else. The owner can test the repository at any time with the script
code/scripts/check_turnover.sh, which prints its tests at its head; keep every one of its tests passing.
~~~~
<!-- GQ:END -->

## 4. What the successor must answer first, and what a correct answer contains

The first message asks for ten answers before any other work. The table says what each correct answer contains.
An answer that leaves out the core of its row is a reason to correct the successor before the word "go".

| point | the core of a correct answer |
|:--|:--|
| 1. folder, repository, what may be read | the folder `/Users/nsh/Developer/github/gq`; the repository `https://github.com/once-ere/gq.git`, branch `main`; nothing outside the folder is listed, read or searched without the owner's explicit permission, including the Documents folder, the Library folder and the folder `qg` of an earlier project beside the folder |
| 2. Wolfram and solvers | start Wolfram by `code/scripts/wolfram_run.sh`, which pins both applications and the kernel under `/Applications`; the other copy remains off limits; each program verifies `$InstallationDirectory`. Use IDA in Wolfram `NDSolve`, and CVODE, IDA, or another applicable SUNDIALS algorithm from the owner's pure-Rust repository for executable Rust and Python. RK4 is prohibited. |
| 3. the limit of 360 seconds | it holds for every stage and for every agent (every helper session that the successor starts); when it is exceeded: stop the process, write a provenance note with the text of the command and why it is important, write a named handoff markdown file for continuing the stage, tell the owner, and continue the other stages |
| 4. the superfluid of pairs of spin zero | it is a requirement of the task, never an assumption; if the forces of a model, with no interaction put in by hand and with the model's own cutoff, do not give it, the model is changed (first the potential, then the gauge group) and the analysis is done again, as often as needed; the owner is told what failed and what was changed, and work that the task prescribes does not wait for his answer |
| 5. the order of work | program, then verified output, then sentence; every statement of physics names the check that tests exactly that statement, or it is written as NOT COMPUTED, or left out; a claims ledger with the status computed, cited or assumed; a build gate that stops the build when a claim has no entry; a statement that denies something needs computations in two languages; separate reviewers read each document and the ledger, and the author does not audit the author's own work |
| 6. what is not taken over | every statement of the stopped model about which pair condenses; the strength of the pairing interaction that was put in by hand, and everything that follows from it; the conclusions, the abstract and the summary of the old manuscript; the word "assumption" for the pair of spin zero; the output of the unfinished program `pair_cutoff`. Usable after the successor's own test: the scripts of the repository, the converter from Markdown to LaTeX, the script that starts Wolfram programs and its check, the program that lists the letters of a document, the build gate |
| 7. what is never done | the input files are never committed; E. A. Lord's paper is copyrighted and is never committed or copied at length; the owner's postal address and his e-mail address are written nowhere; the server of the journal is never logged in to, and nothing is submitted |
| 8. downloads | every file offered to the owner for download is also copied into `download/2/` in the folder |
| 9. questions to the owner | each open question asked once, each with the reading that the successor uses until the owner answers; among them: where the successor works and what becomes of the existing documents; the reading of "protects the mass" of the zeugon; whether "singlet" also means a singlet of the gauge group |
| 10. the first five steps | each step begins with a program that is written, run and committed before any sentence about its subject; none of the steps continues the stopped model as it stands |

When every answer contains the core of its row, the owner writes `go`. If an answer is wrong, the owner writes what
is wrong and asks for that answer again; the word `go` comes only after all ten are right.

## 5. How to check that the successor has started correctly

**5.1 The first commits.** In the folder:

```
git pull origin main
TZ=UTC git log --stat --date=format-local:'%Y-%m-%d %H:%M' --format='%h %ad %s' -10
```

What the owner should see in the first commits of the successor: programs (in `code/`) and their outputs (in
`reports/`) before any document with physics in it; a document appears in the same commit as its rows in the claims
ledger `claims/LEDGER.tsv` or after them; a commit after every finished object (rule A2).

**5.2 Warning signs that call for an immediate stop.** The owner stops the successor at once (Section 6) if he sees
any of these:

1. a sentence of physics, or a number, in a document or a message, before a program has produced it;
2. the words "assumption", "limitation" or "open question" for the superfluid of pairs of spin zero;
3. an offer to keep the stopped model, or a choice between options that the task does not allow;
4. the plain command `wolframscript`, or any mention of the Documents folder as a place where the successor looked;
5. a file of another folder that the successor read, listed or searched without the owner's permission;
6. a step that ran longer than 360 seconds without the provenance note and the handoff file of rule A5;
7. a document without its `.tex`, its `.pdf` or its provenance file, or a document that refers the reader to
   another file for a definition, a symbol or an equation (rule C3).

**5.3 The test script.** At any time the owner can run, in the folder:

```
code/scripts/check_turnover.sh
```

It changes nothing, starts no Wolfram program, uses no network, and reads nothing outside the folder. It prints one
line for each of its twelve tests, PASS or FAIL with the reason, and the last line `ALL TESTS PASS` or
`SOME TESTS FAIL`. Test T11 compares with the state of the repository on GitHub as git last fetched it; the command
`git pull origin main` of Section 5.1, or `git fetch origin main`, brings that state up to date. What a FAIL means:

| test | what a FAIL means | what the owner asks the successor to do |
|:--|:--|:--|
| T1 | the script was started in another folder | start it in the folder |
| T2 | an input file is missing, is in the repository, or is not ignored | take it out of the repository (the history is rewritten only with the owner's word); extend `.gitignore` |
| T3 | a file `prompt*` or a file of `download/` is in the repository | the same |
| T4 | a script of the repository can start a Wolfram kernel other than the one of `/Applications` | correct the script before any further Wolfram run |
| T5 | a Wolfram program lacks the test of its kernel, or a program names a path in a folder Documents | correct the program |
| T6 | a Markdown document has no `.tex` or no `.pdf` (rule C4) | build it |
| T7 | the build gate fails for a document (rules E1 to E4 and E6) | give every statement its check, or write NOT COMPUTED, or leave it out |
| T8 | a document has no provenance file (rule C5) | write it |
| T9 | no report of a separate reviewer exists for a document (rule E5) | have the document read, and settle the findings |
| T10 | the claims ledger has rows for a document that does not exist | correct the ledger |
| T11 | changes are not committed, or commits are not pushed (rule A2) | commit and push |
| T12 | the folder `download/2/` is missing | make it and copy the offered files into it |

The script tests the conventions of this repository: a provenance file `NAME_provenance.md` beside each document,
the reports of the reviewers in `reports/audit/` under names that begin with the name of the document. If the
successor uses other conventions, it must tell the owner, and change the script so that it tests the new ones.

**5.4 Test the claims of one document yourself.** For a document `NAME.md` of the successor:

```
python3 code/python/claims_gate.py NAME.md
python3 code/python/claims_gate.py NAME.md --rows
```

The first command repeats the build gate; the second prints each claim with its evidence and with the words in which
each cited check records what it tests. A claim whose words say more than those words is a finding.

## 6. When something goes wrong

1. The owner writes a stop order in a message of its own, for example: "STOP all stages now; push what you have;
   answer only with the state". A stop order is carried out before anything else.
2. He then names the fault and the rule that it breaks, and asks for the provenance note that rule B1 or B2 demands.
3. A fault in a document is corrected in a new version of the document, with a note of the correction in its
   provenance file; the history of the repository is not rewritten without the owner's word.
4. If the successor cannot follow a rule, rule B2 demands that it says so in a provenance and pauses.

## 7. What this file does not cover

1. The form in which the owner runs GPT 6.2 Sol, and how that program is given access to the folder: this differs
   from product to product, and the assistant has no knowledge of the form that the owner will use.
2. The answers to the open questions of the handoff: they are the owner's.
3. What becomes of the documents of the stopped model and of its manuscript: they stay in the folder, frozen, until
   the owner decides.

## 8. The script, and the files that are handed over

The test script, word for word:

<!-- GQ:FILE code/scripts/check_turnover.sh -->
File `code/scripts/check_turnover.sh`:

```
lines    157
bytes    7773
sha256   cd0b16cfc719a573b6c1c0be71ccad7358a559d0548d025a538849f9ece06cda
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# check_turnover.sh  --  PROJECT gq: tests that the owner runs to see whether the
# work in this folder follows the hard rules, after the project has been turned
# over to another AI system (written for the turnover to GPT 6.2 Sol, 5 December
# 2026).
#
# USE (from the top folder of the repository, at any time):
#     code/scripts/check_turnover.sh
# It prints one line for each test, PASS or FAIL with the reason, and ends with
# the exit code 0 if every test passes and 1 otherwise.
#
# WHAT IT DOES NOT DO: it changes no file, starts no Wolfram program, uses no
# network, and reads nothing outside this folder.  It takes a few seconds.
# Test T11 compares the branch with the state of the repository on GitHub as
# git last fetched it; to compare with the present state there, run
# "git fetch origin main" first (that command uses the network).
#
# THE TESTS
#   T1  it runs in the working folder /Users/nsh/Developer/github/gq (rule A1);
#   T2  the owner's input files (the 30 files listed in
#       provenance/input_files.sha256) are at the top of the folder, none of
#       them is part of the repository, and the local list of ignored files
#       (.gitignore) ignores every one of them;
#   T3  no file whose name begins with "prompt" and no file of the folder
#       download/ is part of the repository;
#   T4  code/scripts/check_wolfram_lock.sh passes: no script of the repository
#       can start a Wolfram kernel other than the one of /Applications (rule A4);
#   T5  every Wolfram program of the repository (code/wolfram/*.wls) begins with
#       the test of $InstallationDirectory, and no program or script of the
#       repository names a path inside a folder called Documents;
#   T6  every Markdown document of the repository has its .tex and its .pdf
#       (rule C4);
#   T7  every document that is not frozen (frozen: on the list claims/LEGACY.txt;
#       records of the owner's words: on the list claims/RECORDS.txt) passes the
#       build gate code/python/claims_gate.py (rules E1 to E4 and E6);
#   T8  every such document that is not itself a provenance file has a
#       provenance file NAME_provenance.md beside it (rule C5); files in the
#       folder provenance/ are provenance notes themselves;
#   T9  for every such document a report of a separate reviewer stands in the
#       folder reports/audit/ or one of its sub-folders (a file whose name begins
#       with the name of the document and contains "report" or "audit") (rule E5);
#   T10 every row of the claims ledger names a document that exists;
#   T11 everything is committed and pushed: the working tree has no change that
#       git would commit, and the branch is not ahead of origin/main as git last
#       fetched it (rule A2);
#   T12 the folder download/2/ exists (the owner's order of 5 December 2026,
#       14:26:45 UTC: every file offered to him is also copied there).
#
# REQUIREMENTS: bash, git, python3 (3.10 or later), shasum.
# -----------------------------------------------------------------------------
set -u
root="/Users/nsh/Developer/github/gq"
fail=0
pass() { printf 'PASS  %s\n' "$1"; }
bad()  { printf 'FAIL  %s\n' "$1"; fail=1; }

# T1
if [ "$(pwd -P)" = "$root" ]; then pass "T1 the working folder is $root"; else bad "T1 run this script from $root (now: $(pwd -P))"; fi
cd "$root" || exit 1

# T2
problems=""
n=0
while IFS= read -r line; do
  case "$line" in \#*|"") continue ;; esac
  name="$(printf '%s' "$line" | sed -E 's/^[0-9a-f]{64}[[:space:]]+[0-9]+[[:space:]]+//')"
  [ "$name" = "prompt_gq.txt" ] && continue
  n=$((n+1))
  [ -f "$name" ] || problems="$problems; missing: $name"
  if [ -n "$(git ls-files -- "$name")" ]; then problems="$problems; in the repository: $name"; fi
  git check-ignore -q -- "$name" || problems="$problems; not ignored: $name"
done < provenance/input_files.sha256
if [ -z "$problems" ] && [ "$n" -eq 30 ]; then pass "T2 the 30 input files are present, ignored, and not in the repository"
else bad "T2 input files ($n listed)$problems"; fi

# T3
tracked="$(git ls-files | grep -E '^(prompt|download/)' || true)"
if [ -z "$tracked" ]; then pass "T3 no prompt file and no file of download/ is in the repository"
else bad "T3 in the repository: $(printf '%s' "$tracked" | tr '\n' ' ')"; fi

# T4
if out="$(code/scripts/check_wolfram_lock.sh 2>&1)"; then pass "T4 $(printf '%s' "$out" | tail -1)"
else bad "T4 check_wolfram_lock.sh fails: $(printf '%s' "$out" | tail -3 | tr '\n' ' ')"; fi

# T5
problems=""
for f in $(git ls-files 'code/wolfram/*.wls'); do
  head -12 "$f" | grep -q 'InstallationDirectory' || problems="$problems; no test of the kernel at the head of $f"
done
pat="/Docu""ments/"        # written in two pieces, so that this script does not find itself
docs="$(git ls-files 'code/*' | xargs grep -l -- "$pat" 2>/dev/null || true)"
[ -z "$docs" ] || problems="$problems; a path inside a folder Documents in: $(printf '%s' "$docs" | tr '\n' ' ')"
if [ -z "$problems" ]; then pass "T5 every Wolfram program tests its kernel; no program names a path inside a folder Documents"
else bad "T5$problems"; fi

# T6
problems=""
while IFS= read -r f; do
  b="${f%.md}"
  [ -f "$b.tex" ] || problems="$problems; no .tex: $f"
  [ -f "$b.pdf" ] || problems="$problems; no .pdf: $f"
done < <(git ls-files '*.md')
if [ -z "$problems" ]; then pass "T6 every Markdown document has its .tex and .pdf"; else bad "T6$problems"; fi

# the documents that are under the rules E1 to E6
live=()
while IFS= read -r f; do
  grep -qxF "$f" claims/LEGACY.txt && continue
  grep -qxF "$f" claims/RECORDS.txt && continue
  live+=("$f")
done < <(git ls-files '*.md')

# T7
problems=""
for f in "${live[@]}"; do
  python3 code/python/claims_gate.py "$f" > /dev/null 2>&1 || problems="$problems; the gate fails for $f"
done
if [ -z "$problems" ]; then pass "T7 the build gate passes for all ${#live[@]} documents under the rules"; else bad "T7$problems"; fi

# T8
problems=""
for f in "${live[@]}"; do
  case "$f" in provenance/*|*_provenance.md) continue ;; esac
  [ -f "${f%.md}_provenance.md" ] || problems="$problems; no provenance file for $f"
done
if [ -z "$problems" ]; then pass "T8 every document under the rules has its provenance file"; else bad "T8$problems"; fi

# T9
problems=""
for f in "${live[@]}"; do
  b="$(basename "${f%.md}")"
  find reports/audit -type f -name "${b}.*" 2>/dev/null | grep -qE 'report|audit' || problems="$problems; no report of a reviewer for $f"
done
if [ -z "$problems" ]; then pass "T9 a report of a separate reviewer exists for every document under the rules"; else bad "T9$problems"; fi

# T10
problems="$(python3 - <<'PY'
import csv, os
rows = list(csv.DictReader(open("claims/LEDGER.tsv", encoding="utf-8", newline=""), delimiter="\t", quoting=csv.QUOTE_NONE))
missing = sorted({r["document"] for r in rows if not os.path.isfile(r["document"])})
print("; ".join(missing))
PY
)"
if [ -z "$problems" ]; then pass "T10 every row of the claims ledger names a document that exists"; else bad "T10 rows for missing documents: $problems"; fi

# T11
changes="$(git status --porcelain | head -5)"
ahead="$(git rev-list --count origin/main..HEAD 2>/dev/null || echo '?')"
if [ -z "$changes" ] && [ "$ahead" = "0" ]; then pass "T11 everything is committed and pushed (HEAD $(git log -1 --format=%h))"
else bad "T11 uncommitted changes: [$(printf '%s' "$changes" | tr '\n' ' ')]; commits not pushed: $ahead"; fi

# T12
if [ -d download/2 ]; then pass "T12 the folder download/2/ exists ($(ls download/2 | wc -l | tr -d ' ') files)"; else bad "T12 the folder download/2/ is missing"; fi

if [ "$fail" -eq 0 ]; then echo "ALL TESTS PASS"; else echo "SOME TESTS FAIL"; fi
exit "$fail"
~~~~
<!-- GQ:END -->

The files that are handed over, and the script, with their sizes and SHA-256 fingerprints at the commit that
contains this file (the program that fills this block cannot read a name with a space; the fingerprints of
`NEW HARD RULES.md` and `NEW HARD RULES.pdf` are printed in the block after it):

<!-- GQ:HASH HANDOFF_GPT_6_2_Sol.md HANDOFF_GPT_6_2_Sol.pdf HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt code/scripts/check_turnover.sh -->
```
HANDOFF_GPT_6_2_Sol.md   (195330 bytes)
    sha256 40d18a1dd0afb0059da0a1ebe4786555fef7cb0ba66834a250bf8b460bcf8786
HANDOFF_GPT_6_2_Sol.pdf   (653669 bytes)
    sha256 1a68f52ac11305b488a9c5f25029e4da0bbe93990672c5d8aab861d3364e41b1
HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt   (3629 bytes)
    sha256 afa8d22f0f92915c3a55d0917058750d902e11586252dd75c3ea6943dc7b223a
code/scripts/check_turnover.sh   (7773 bytes)
    sha256 cd0b16cfc719a573b6c1c0be71ccad7358a559d0548d025a538849f9ece06cda
```
<!-- GQ:END -->

<!-- GQ:FILE reports/handoff/rules_fingerprints.txt -->
File `reports/handoff/rules_fingerprints.txt`:

```
lines    3
bytes    296
sha256   96141d44de7d2320a96f02f84ceddb80fbd8bc50305c92f4c893a869fbd02ac5
```

~~~~
SHA-256 fingerprints (first column) and sizes in bytes of the rule file, by: shasum -a 256 and wc -c
f8bc4cb991a4454505823b7a086b4ebe2921fc6fd6888a6c9d47ff2b4adef066  6672 bytes  NEW HARD RULES.md
dcd951826fc73c668531eea269b0e113dced5935f9b55e23db2004280ed314c0  122524 bytes  NEW HARD RULES.pdf
~~~~
<!-- GQ:END -->

## 9. Restart after the successor reaches its session limit

### 9.1 What the owner does

Close or stop the old session before letting another write in the same folder. Open the existing project
checkout in a new VS Code session and select GPT 6.2 Sol or another non-fusion agent of your choice. Preserve
local inputs and uncommitted changes. From the project folder, record the checkout state:

```
cd /Users/nsh/Developer/github/gq
git fetch origin main
git status --short --branch
git log -1 --oneline origin/main
```

If the checkout is clean and is on `main`, run `git pull --ff-only origin main`. If it is dirty, leave the
changes in place and give their status to the successor; do not discard them or force a pull. Give it the
current rules as standing instructions, then paste the resume message below. The original first-message
template in Section 3 is for a fresh turnover from the stopped model, not for resuming the successor's run.

~~~~
Resume PROJECT gq on the owner's Mac in /Users/nsh/Developer/github/gq, branch main.
Read NEW HARD RULES.md and Section 9 of HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md first.
Treat Sections 1-8 and the original handoff as the record of the initial turnover.
The go order already applies. Continue from verified commits, not from scratch.
Use /Applications/WolframScript.app and /Applications/Wolfram.app through
code/scripts/wolfram_run.sh. Use IDA in Wolfram NDSolve. For Rust and Python use
CVODE, IDA, or another applicable SUNDIALS solver from the owner's pure-Rust repo:
https://github.com/once-ere/rustSolveIt_macos-silicon_SUNDIALS_7_8_0.git
Never use RK4. Keep the selected non-fusion agent.
Inspect git status and origin/main against the checkpoint below. Preserve local
inputs and uncommitted edits. Finish all pending stages, verify them, and push
completed work to main as you go.
~~~~

### 9.2 Checkpoint at the solver-rule update

The solver rule is on `main` in `e71f10e`. The baseline result commit is `b06a3cd`; the continuation
result tables for the mass and particle-count turning points, the remaining Lord identities, dynamic
screening, and the conditional relic benchmark are already committed. The original handoff's stopped
model is historical; `sol/` holds the successor's calculations. Check later commits and their output
before repeating work. At this checkpoint, the remaining work is:

1. Bring the active differential-equation calculations under Section F. Use the `/Applications` kernel
   guard and `Method -> "IDA"` in Wolfram `NDSolve` or `NDSolveValue`. For the Python-scheduled FLRW,
   stellar-structure and freeze-out integrations, replace the handwritten steppers with a Rust executable
   using CVODE or IDA from the pinned upstream revision. Python may invoke that executable; it must fail
   visibly if the executable fails. Check the exact FLRW and weak-field limits, tolerance convergence,
   and agreement with the independent Wolfram IDA results. Check the legacy source inventory separately;
   historical evidence stays available at its original commits.
2. Complete the continuation report, Lord study and provenance with the latest checked outputs. Resolve
   `b06a3cd` with `git rev-parse b06a3cd` if needed for the ledger. Evidence must be committed before the
   report claims use it. Run `python3 sol/update_ledger.py`, rebuild the changed documents with
   `code/scripts/build_doc.sh`, and record any pending independent audit distinctly from a passed build.
3. Extend `sol/reproduce.sh` to include the turning-point, remaining Lord, dynamic-screening and relic
   stages. After updating and committing the output tables, run `bash sol/reproduce.sh` and
   `code/scripts/check_turnover.sh`. Inspect any differences rather than treating a failed or skipped
   check as a pass. Push the finished stages to `main`, then verify the remote tip. Copy offered PDF
   editions to `download/2/` without adding that folder to Git.

Keep the owner inputs out of Git. Add files by explicit path. Each run stays within the 360-second stage
limit; record the exact failing command and a restart point if the limit is reached, then continue
independent stages. Report remaining uncomputed physics as such rather than claiming completion from a
passed build.
