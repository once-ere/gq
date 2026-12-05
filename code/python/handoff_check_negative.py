#!/usr/bin/env python3
"""
handoff_check_negative.py  --  PROJECT gq: a test of the checking program of the handoff itself.

WHY THIS PROGRAM EXISTS
    A check that cannot fail proves nothing.  This program puts into the handoff (or into a file that a check
    reads) one deliberate fault at a time, runs code/python/handoff_check.py, and prints which checks failed.  For
    each fault the check that is aimed at must fail.  The files are always put back, also after an error, and the
    checking program is run once more at the end on the true files.

USE (from the top folder of the repository)
    python3 code/python/handoff_check_negative.py > reports/handoff/check_negative_test.out.txt
    Python 3.10 or later, standard library only; git and pdfinfo must be installed.
"""
import re
import subprocess
from pathlib import Path

DOC = Path("HANDOFF_GPT_6_2_Sol.md")
TABLE = Path("reports/dark/first_breaking_rust.tsv")
originals = {DOC: DOC.read_text(encoding="utf-8"), TABLE: TABLE.read_text(encoding="utf-8")}
results = []


def failing() -> list[str]:
    out = subprocess.run(["python3", "code/python/handoff_check.py"], capture_output=True, text=True).stdout
    return re.findall(r"^(H\d+): FAILS", out, flags=re.M)


def fault(aim: str, label: str, path: Path, a: str, b: str) -> None:
    text = originals[path]
    assert text.count(a) >= 1, (label, a)
    path.write_text(text.replace(a, b, 1), encoding="utf-8")
    try:
        got = failing()
    finally:
        path.write_text(originals[path], encoding="utf-8")
    ok = aim in got
    results.append(ok)
    print(f"{aim:4s} {'stopped' if ok else 'NOT STOPPED'}  {label}; checks that failed: {', '.join(got) or 'none'}")


try:
    print("TEST OF THE CHECKS OF THE HANDOFF: one deliberate fault at a time; the check that is aimed at must fail.")
    fault("H1", "one word of the task in Section 3.1", DOC, "define a spinor field, called the 'dark spinor',", "define a spinor field, named the 'dark spinor',")
    fault("H2", "one word of message 11", DOC, "ARE you an idiot?", "ARE you a idiot?")
    fault("H3", "one word of a passage quoted in Section 2.1", DOC, "You must recursively change the potential", "You must repeatedly change the potential")
    fault("H4", "the last digit of a number in a result table", TABLE, "G_crit(m_ds)\t2.003949875863e1", "G_crit(m_ds)\t2.003959875863e1")
    fault("H5", "the seconds of a program in the table of Section 6.4", DOC, "| `lord_part2_wolfram` | Wolfram | `code/wolfram/check_lord_part2.wls` | 17 |", "| `lord_part2_wolfram` | Wolfram | `code/wolfram/check_lord_part2.wls` | 18 |")
    fault("H6", "the time of a commit in Section 6.5", DOC, "c67f7e5  2026-12-05 13:54", "c67f7e5  2026-12-05 13:55")
    fault("H7", "the number of pages of a document in Section 6.3", DOC, "| `TASK_RECORD` | Task record of PROJECT gq | 10 | 14 |", "| `TASK_RECORD` | Task record of PROJECT gq | 10 | 15 |")
    fault("H8", "one word of chat message E", DOC, "thread is 'pontificating'.", "thread is 'preaching'.")
    fault("H9", "one word of the HARD RULES in Section 1.1", DOC, "A5. The 360 second limit.", "A5. The 300 second limit.")
    fault("H10", "a name of a file in code font that does not exist", DOC, "`code/scripts/check_wolfram_lock.sh` tests that", "`code/scripts/check_wolfram_locks.sh` tests that")
    fault("H11", "a number of Section 6.1", DOC, "56 commits, 426 tracked files", "56 commits, 427 tracked files")
    fault("H12", "a script missing in the table of the folders", DOC, "`build_rules_file.sh`, `wolfram_run.sh`", "`wolfram_run.sh`")
    fault("H13", "the number of the input files in Section 5.2", DOC, "placed 30 files", "placed 31 files")
    fault("H14", "the range of the names of a check in the table of Section 8.1", DOC, "| F1 to F8; N1 to N5; Q1 to Q6 |", "| F1 to F9; N1 to N5; Q1 to Q6 |")
    fault("H15", "the name of the one check of a statement marked NOT COMPUTED", DOC, "says so: B2 (Wolfram)", "says so: B7 (Wolfram)")
finally:
    for path, text in originals.items():
        path.write_text(text, encoding="utf-8")
last = subprocess.run(["python3", "code/python/handoff_check.py"], capture_output=True, text=True).stdout.strip().split("\n")[-1]
print("after the test, with the files restored, the last line of the checking program: " + last)
print("EVERY FAULT WAS STOPPED BY ITS CHECK: " + str(all(results) and len(results) == 15))
