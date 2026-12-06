#!/usr/bin/env python3
"""
handoff_check.py  --  PROJECT gq: checks of the file HANDOFF_GPT_6_2_Sol.md against the records.

WHY THIS PROGRAM EXISTS
    The handoff for GPT 6.2 Sol prints the task of the owner and his later messages "word for word",
    and it quotes numbers of the repository and names its files.  The hard rules of the owner forbid
    every statement that nothing has produced (rule B1; in the task as first given: rule 2).  This
    program therefore compares, mechanically,
      H1  the task printed in Section 3.1 with the text of the owner's first message in the record
          (reports/handoff/owner_messages.json), after the three replacements of characters that the
          section itself names, and with nothing else changed;
      H2  every later message printed in Section 3.2 with the record, in order, with its time;
      H3  the three passages of the task quoted in Section 2.1 with the task (each must be one
          uninterrupted part of it);
      H4  every number of every claim of the handoff with the result tables of the programs in the
          working folder: for each item of evidence of the kind "num" in the rows of the claims
          ledger for this document, the entry of the table, written in the format that the row
          names, is the number that the claim prints.  (The build gate makes the same test against
          the tables as they stand in the commit of the evidence; this check makes it against the
          files as they are now.)  It also tests that the three tables of the unfinished program
          pair_cutoff exist and that the handoff says that it states none of their numbers;
      H5  the table of the programs (Section 6.4) with the archived execution records reports/runs/RUNS.tsv:
          41 programs, each with the exit code 0, in the same order, with the same seconds;
      H6  the list of commits (Section 6.5) with the history of the repository: the list is the
          history from the first commit to the last commit listed, without a gap;
      H7  the table of the documents (Section 6.3) with the archived files: every tracked document except
          the handoff itself, the instructions for its use (each with its provenance file) and the
          rule file has a row; version and number of pages agree; the last column says "yes" exactly
          for the documents on the list claims/LEGACY.txt (the frozen ones);
      H8  the messages of the owner in the chat of the project (reports/handoff/owner_chat_messages.json,
          taken from the answers of the tool that read the chat): each of them is printed in
          Section 3.2, either among the messages that reached the assistant or among those that
          did not, and the second group is printed unchanged, in order, with its times.  (Two of
          these messages repeat the owner's list of the rules 0 to 16 word for word; the handoff
          prints that list once, in message 15, and a line in square brackets in its place in the
          two messages.  The check puts the list back before it compares.)
      H9  the HARD RULES printed in Section 1.1 with the file "NEW HARD RULES.md";
      H10 every name of a file, of a folder, of a program or of an execution record that the handoff
          prints in code font outside the marks of claims, definitions and statements marked NOT
          COMPUTED (inside those marks a text in code font is a quotation from the evidence, which
          the build gate tests): each is put into exactly one class (a path of the repository; a file
          name; a folder name; a document; a program; an execution record; a thing of the workspace
          that is not in the repository; a prescribed application; or a text that is not a name of a
          file, such as a command), and for every class but the last the program tests that the
          thing exists.  A text that fits no class makes the check fail, so that no name escapes.
          Every commit that the prose names by its short identifier must exist in the history;
      H11 the numbers of Section 6.1 (commits, tracked files, programs by language, shell scripts,
          documents, figures at the stop; the times of two commits) with the repository at the
          commit of the stop;
      H12 the table of the folders (Section 6.2) with the archived repository: the scripts named are exactly
          the scripts that exist; every folder and every file at the top is named; the folders said
          to be added after the stop are absent at the commit of the stop; the numbers of figures;
      H13 the input files (Section 5.2): the list of fingerprints has 30 entries for input files and
          one for the file prompt_gq.txt; each of the 30 files lies at the top of the folder, none is
          part of the repository, each fingerprint is the SHA-256 of the file; the file prompt_gq.txt
          differs from its fingerprint of 4 December 2026, as the section says; the 30 files are the
          28 items of the table of the section (two of its rows stand for three files each); the
          fingerprint printed in Section 10 is that of Lord's paper; there are five files whose names
          begin with "prompt", none of them in the repository; and the version and the number of
          pages of the MASTER provenance are as the section says.  (This check needs the owner's
          input files; it fails in a copy of the repository without them.)
      H14 the table of the checks (Section 8.1): for every row, the programs that it names have
          execution records; every range of names of checks ("F1 to F8") is complete in the saved
          outputs of those programs (the first and the last name stand there, and no name of the
          same kind with a smaller or larger number); every quoted last line stands in one of them.
      H15 the sentences of the handoff that mark a statement NOT COMPUTED and name the one check
          that exists for it ("One check in one language says so: B2 (Wolfram), with the verdict
          verified"): each named check is recorded as verified in a table of checks of that language.
    It prints one line for each check, "verified" or "FAILS", and ends with the exit code 1 if any
    check fails.

USE (from the top folder of the repository)
    python3 code/python/handoff_check.py > reports/handoff/check.out.txt
    Python 3.10 or later, standard library only; the programs git and pdfinfo must be installed.
"""
from __future__ import annotations

import csv
import glob
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

HANDOFF = Path("HANDOFF_GPT_6_2_Sol.md")
RECORD = Path("reports/handoff/owner_messages.json")
CHAT = Path("reports/handoff/owner_chat_messages.json")
NOT_REACHED = "**Messages of the owner that did not reach the assistant.**"
RULES_MARK = "[here the text of the HARD RULES 0 to 16 follows, exactly as in message 15 from its second line to its last line]"
RULES_FILE = Path("NEW HARD RULES.md")
TURNOVER_SNAPSHOT = "ed2888b4675a11d13b072b8cc91c89896fcbfe4a"
FENCE = "~~~~"
GREEK = "\u03b6\u03b5\u1fe6\u03b3\u03bf\u03c2"      # the Greek word of item [3], as the owner wrote it

results: list[tuple[str, bool, str]] = []


def verdict(label: str, ok: bool, note: str) -> None:
    results.append((label, ok, note))
    print(f"{label}: {'verified' if ok else 'FAILS'}  ({note})")


def turnover_file(path: str) -> bytes:
    return subprocess.check_output(["git", "show", f"{TURNOVER_SNAPSHOT}:{path}"])


def turnover_paths() -> list[str]:
    return subprocess.check_output(
        ["git", "ls-tree", "-r", "-z", "--name-only", TURNOVER_SNAPSHOT], text=True
    ).rstrip("\0").split("\0")


def section(lines: list[str], start: str, stop: str) -> list[str]:
    """The lines from the heading that begins with `start` to the heading that begins with `stop`;
    headings inside listings are not headings."""
    out, inside, fenced = [], False, False
    for ln in lines:
        if ln.strip() == FENCE:
            fenced = not fenced
        if not fenced and ln.startswith(start):
            inside = True
        elif not fenced and inside and ln.startswith(stop):
            break
        if inside:
            out.append(ln)
    return out


def listings(lines: list[str]) -> list[str]:
    """The texts of all listings (blocks between two fence lines) in the given lines."""
    out, cur = [], None
    for ln in lines:
        if ln.strip() == FENCE:
            if cur is None:
                cur = []
            else:
                out.append("\n".join(cur))
                cur = None
        elif cur is not None:
            cur.append(ln)
    return out


def table_value(path: str, key: str, column: str | None = None) -> float:
    """The value of the row whose first column is `key` (a table 'quantity, value'), or the entry of
    the named column in the row whose first column is `key`."""
    with open(path, encoding="utf-8") as f:
        rows = list(csv.reader(f, delimiter="\t"))
    header = rows[0]
    hits = [r for r in rows[1:] if r and r[0] == key]
    if len(hits) != 1:
        raise SystemExit(f"{path}: {len(hits)} rows with the first column {key!r}")
    return float(hits[0][1] if column is None else hits[0][header.index(column)])


def main() -> int:
    text = HANDOFF.read_text(encoding="utf-8")
    lines = text.split("\n")
    record = json.load(open(RECORD, encoding="utf-8"))
    task = record[0]["text"]
    task_printed = task.replace("\u00d7", "x").replace(GREEK, "[the word in Greek letters]").replace("\u2013", "-")
    counts = (task.count("\u00d7"), task.count(GREEK), task.count("\u2013"))
    others = sorted({ch for ch in task_printed if ord(ch) > 127})

    # H1 ------------------------------------------------------------------------------------------
    sec31 = section(lines, "### 3.1 ", "### 3.2 ")
    got = listings(sec31)
    ok = len(got) == 1 and got[0] == task_printed.rstrip("\n") and counts == (6, 1, 1) and not others
    verdict("H1", ok, f"the task: {len(task)} characters, {len(task_printed.rstrip(chr(10)).split(chr(10)))} lines; "
            f"replaced: {counts[0]} multiplication signs, {counts[1]} Greek word, {counts[2]} dash; nothing else differs")

    # H2 ------------------------------------------------------------------------------------------
    later, seen = [], {}
    for d in record[1:]:
        t = d["text"].rstrip("\n")
        prev = seen.get(t)
        if prev is not None and prev["where"] != d["where"] and prev["sent"][:16] == d["sent"][:16]:
            continue                                # one message, written in the thread and shown in the chat
        later.append(d)
        seen[t] = d
    sec32_all = section(lines, "### 3.2 ", "### 3.3 ")
    cut = next((i for i, ln in enumerate(sec32_all) if ln.startswith(NOT_REACHED)), len(sec32_all))
    sec32, sec32_chat = sec32_all[:cut], sec32_all[cut:]
    heads = [ln for ln in sec32 if ln.startswith("**Message ")]
    got = listings(sec32)
    ok = len(got) == len(later) == len(heads)
    if ok:
        for k, (d, g, h) in enumerate(zip(later, got, heads), 1):
            ok = ok and g == d["text"].rstrip("\n") and h.startswith(f"**Message {k}: ") and d["sent"][11:19] + " UTC" in h
    verdict("H2", ok, f"{len(later)} later messages, each identical to the record, in order, with its time")

    # H3 ------------------------------------------------------------------------------------------
    sec21 = section(lines, "### 2.1 ", "### 2.2 ")
    got = listings(sec21)
    ok = len(got) == 3 and all(g in task_printed for g in got)
    verdict("H3", ok, "the three passages quoted in Section 2.1 are uninterrupted parts of the task")

    # H4 ------------------------------------------------------------------------------------------
    sys.path.insert(0, "code/python")
    import claims_gate as gate_program                 # the functions that read tables and checks
    with open("claims/LEDGER.tsv", encoding="utf-8", newline="") as f:
        ledger = [r for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE) if r["document"] == str(HANDOFF)]
    bad, n_numbers, n_places, tables = [], set(), 0, set()
    for r in ledger:
        for item in [gate_program.cells_of(i) for i in r["evidence"].split(" ;; ") if i.strip()]:
            if item[0] != "num":
                continue
            _, printed, fmt, path, rowkey, column = item
            try:
                shown = gate_program.fmt_number(gate_program.table_entry(Path(path).read_text(encoding="utf-8"), rowkey, column), fmt)
            except (OSError, ValueError, gate_program.GateError) as err:
                bad.append((r["claim"], printed, str(err))); continue
            n_numbers.add((r["claim"], printed)); n_places += 1; tables.add(path)
            if shown != printed or printed not in r["text"] or r["text"] not in " ".join(text.split()).replace("[[/c]]", ""):
                if shown != printed or printed not in r["text"]:
                    bad.append((r["claim"], printed, shown))
    cutoff_tables = ["reports/pair/cutoff_rust.tsv", "reports/pair/cutoff_kernel_rust.tsv", "reports/pair/cutoff_table_rust.tsv"]
    sec83 = " ".join(" ".join(section(lines, "### 8.3 ", "### 8.4 ")).split())
    if not all(Path(t).is_file() for t in cutoff_tables) or "This file therefore states none of its numbers" not in sec83:
        bad.append(("the three tables of the unfinished program pair_cutoff", ""))
    verdict("H4", not bad and len(n_numbers) > 0, f"{len(n_numbers)} numbers of the claims, read at {n_places} places of {len(tables)} result tables of the "
            "working folder: each table entry, written in the format of the ledger, is the number that the handoff prints; the "
            "three tables of the unfinished program pair_cutoff exist, and the handoff states none of their numbers"
            + ("" if not bad else f"; DIFFERENCES: {bad}"))

    # H5 ------------------------------------------------------------------------------------------
    snapshot = turnover_paths()
    runs = list(csv.DictReader(turnover_file("reports/runs/RUNS.tsv").decode().splitlines(), delimiter="\t"))
    sec64 = section(lines, "**6.4 The programs.**", "**6.5 ")
    rows = [ln for ln in sec64 if re.match(r"\| \d+ \| `", ln)]
    ok = len(runs) == len(rows) == 41 and all(r["exit_code"] == "0" for r in runs)
    if ok:
        for i, (r, ln) in enumerate(zip(runs, rows), 1):
            cells = [c.strip() for c in ln.strip("|").split("|")]
            ok = ok and cells[0] == str(i) and cells[1] == f"`{r['name']}`" and cells[2] == r["language"] \
                and cells[3].strip("`") in r["command"] and cells[4] == r["seconds"]
    span = f"{runs[0]['started_utc']} to {runs[-1]['started_utc']}"
    verdict("H5", ok, f"41 programs, all with the exit code 0; started {span}; sum of the seconds {sum(int(r['seconds']) for r in runs)}")

    # H6 ------------------------------------------------------------------------------------------
    sec65 = section(lines, "**6.5 The commits,**", "**6.6 ")
    got = listings(sec65)[0].split("\n")
    last = got[-1].split()[0]
    out = subprocess.run(["git", "log", "--reverse", "--date=format-local:%Y-%m-%d %H:%M", "--format=%h  %ad  %s", last],
                         capture_output=True, text=True, env={"TZ": "UTC", "PATH": "/usr/bin:/bin:/opt/homebrew/bin"})
    ok = out.returncode == 0 and out.stdout.rstrip("\n").split("\n") == got
    verdict("H6", ok, f"{len(got)} commits, from the first one to {last}: each line identical to the history "
            "(identifier, time in UTC, subject), none missing")

    # H7 ------------------------------------------------------------------------------------------
    sec63 = section(lines, "**6.3 The documents.**", "**6.4 ")
    rows = [ln for ln in sec63 if ln.startswith("| `")]
    tracked = [f[:-3] for f in snapshot
               if f.endswith(".md") and not f.startswith("HANDOFF_GPT_6_2_Sol") and f != RULES_FILE.name]
    frozen = {ln.strip() for ln in turnover_file("claims/LEGACY.txt").decode().splitlines()
              if ln.strip() and not ln.startswith("#")}
    ok = [ln.strip("|").split("|")[0].strip().strip("`") for ln in rows] == tracked
    for ln in rows:
        cells = [c.strip() for c in ln.strip("|").split("|")]
        base = cells[0].strip("`")
        info = subprocess.check_output(["pdfinfo", "-"], input=turnover_file(base + ".pdf")).decode()
        m = re.search(r"Pages:\s+(\d+)", info)
        head = turnover_file(base + ".md").decode().splitlines()[:6]
        ver = next((mm.group(1) for h in head for mm in [re.search(r"version (\d+)", h)] if mm), None)
        if base == "manuscript/toward_quantum_gravity":
            ver = "-"
        ok = ok and m is not None and cells[3] == m.group(1) and cells[2] == (ver or "1") \
            and base + ".tex" in snapshot and cells[4] == ("yes" if base + ".md" in frozen else "no")
    n_frozen = sum(1 for ln in rows if ln.rstrip().endswith("| yes |"))
    verdict("H7", ok, f"{len(rows)} documents, all tracked documents except the handoff, the instructions for its use "
            "(each with its provenance file) and the rule file: version and number of pages as in the files; each has "
            f".md, .tex and .pdf; {n_frozen} are marked frozen, as on the list claims/LEGACY.txt")

    # H8 ------------------------------------------------------------------------------------------
    chat = json.load(open(CHAT, encoding="utf-8"))
    passed_on = {d["id"] for d in record if d["where"] == "project chat"}
    in_thread = {d["text"].rstrip("\n") for d in record if d["where"] == "thread"}
    extra = [d for d in chat if not d.get("shortened") and d["id"] not in passed_on
             and d["text"].rstrip("\n") not in in_thread]
    printed_main = set(listings(sec32))
    list15 = [d["text"] for d in later if d["text"].startswith("summary (includes your 6 new rules)")]
    rules_block = list15[0][list15[0].index("## HARD RULES"):].rstrip("\n") if list15 else None
    got = [g.replace(RULES_MARK, rules_block) if rules_block else g for g in listings(sec32_chat)]
    heads = [ln for ln in sec32_chat if ln.startswith("**Chat message ")]
    ok = len(got) == len(extra) == len(heads) and sum(1 for d in chat if d.get("shortened")) == 1
    if ok:
        for letter, d, g, h in zip("ABCDEFGHIJ", extra, got, heads):
            ok = ok and g == d["text"].rstrip("\n") and h.startswith(f"**Chat message {letter}: ") and d["sent"][11:19] + " UTC" in h
    covered = all(d.get("shortened") or d["text"].rstrip("\n") in printed_main or d in extra for d in chat)
    verdict("H8", ok and covered, f"{len(chat)} messages of the owner in the chat of the project: 1 is the task, "
            f"{len(chat) - 1 - len(extra)} are printed among the messages that reached the assistant, "
            f"{len(extra)} did not reach it and are printed unchanged, in order, with their times")

    # H9 ------------------------------------------------------------------------------------------
    sec11 = section(lines, "### 1.1 ", "### 1.2 ")
    got = listings(sec11)
    rules = RULES_FILE.read_text(encoding="utf-8").rstrip("\n")
    ok = len(got) == 1 and got[0] == rules
    verdict("H9", ok, f"the HARD RULES of Section 1.1 are the file {RULES_FILE.name}: {len(rules.splitlines())} lines, identical")


    # H10 -----------------------------------------------------------------------------------------
    STOP = "c67f7e5"                                    # the commit at which the work was stopped
    tracked_all = [f.strip('"') for f in subprocess.run(["git", "-c", "core.quotepath=off", "ls-files"], capture_output=True, text=True).stdout.split("\n") if f]
    tracked_set = set(tracked_all)
    folders = {str(Path(f).parents[k]) for f in tracked_all for k in range(len(Path(f).parents) - 1)}
    basenames = {Path(f).name for f in tracked_all}
    folder_names = {Path(d).name for d in folders}
    with open("reports/runs/RUNS.tsv", encoding="utf-8") as f:
        run_names = {r["name"] for r in csv.DictReader(f, delimiter="\t")}
    programs = {Path(f).parts[2] for f in tracked_all if f.startswith("code/rust/")} \
        | {Path(f).stem for f in tracked_all if f.startswith(("code/python/", "code/wolfram/"))}
    # texts in code font that are not names of files of the workspace, each with the reason
    NOT_NAMES = {
        "$InstallationDirectory": "a variable of the Wolfram Language", "[workspace]": "a section of a Cargo file",
        "\\gqnum{NAME}{FORMAT}": "a LaTeX command of the manuscript", "\\gqtable{NAME}": "a LaTeX command of the manuscript",
        "aps": "class option", "prd": "class option", "twocolumn": "class option", "superscriptaddress": "class option",
        "nofootinbib": "class option", "floatfix": "class option", "longbibliography": "class option",
        "examples": "a package name that the build tool of Rust refuses", "main": "the branch",
        "ms_": "the beginning of a file name", "prompt": "the beginning of a file name",
        "git add -A": "a command", "git log --oneline": "a command", "latexmk": "a program", "sed": "a program",
        "sed -i 's/a/b/' file": "a command", "stat": "a program", "stat -c %s": "a command", "timeout": "a program",
        "timeout -k 10 360": "a command", "wolframscript": "the command that must not be typed",
        "https://github.com/once-ere/gq.git": "the address of the repository", "journals.aps.org": "a site", "physh.org": "a site",
        "/tmp": "a folder outside the workspace (not touched by this program)",
        "/Users/nsh/Developer/github/qg": "the folder of the earlier project, outside the workspace (not touched by this program)",
        "qg": "the folder of the earlier project, outside the workspace (not touched by this program)",
        "Cargo.toml": "a file in the folder above the repository (not touched by this program)",
        "timeout -k 10 360 python3 FILE.py": "a command with a placeholder", "timeout -k 10 360 cargo run --release -q": "a command",
    }
    OUTSIDE_REPO = {".gitignore", "download", "download/", "download/2/", "prompt_gq.txt"}   # in the folder, not in the repository
    APPLICATIONS = {"/Applications", "/Applications/Wolfram.app", "/Applications/WolframScript.app"}
    spans: dict[str, int] = {}
    para, fenced = [], None
    def flush() -> None:
        joined = " ".join(para)
        joined = re.sub(r"\[\[(c:[A-Za-z0-9_.-]+|d|n)\]\].*?\[\[/(c|d|n)\]\]", " ", joined)   # quotations inside the marks
        for mm in re.finditer(r"`([^`]+)`", joined):
            spans[mm.group(1)] = spans.get(mm.group(1), 0) + 1
        para.clear()
    prose_lines = []
    for ln in lines:
        st = ln.strip()
        if fenced is None and (st == FENCE or st.startswith("```")):
            flush(); fenced = FENCE if st == FENCE else "```"; continue
        if fenced is not None:
            if (fenced == FENCE and st == FENCE) or (fenced == "```" and st.startswith("```")):
                fenced = None
            continue
        if ln.startswith("<!--"):
            continue
        prose_lines.append(ln)
        if st == "" or ln.startswith("|"):
            flush()
            if ln.startswith("|"):
                para.append(ln); flush()
        else:
            para.append(st)
    flush()
    classes = {k: 0 for k in ("path of the repository", "file name", "folder name", "document", "program", "execution record",
                              "in the folder but not in the repository", "prescribed application", "the working folder", "not a name of a file")}
    bad = []
    def is_doc(base: str) -> bool:
        return base + ".md" in tracked_set or base in tracked_set
    for sp in sorted(spans):
        t = sp.strip()
        if re.fullmatch(r"\.[a-z0-9]+", t) or t.startswith("<!-- GQ:") or t in NOT_NAMES:
            classes["not a name of a file"] += 1; continue
        if t in APPLICATIONS:
            classes["prescribed application"] += 1
            if not os.path.exists(t): bad.append((t, "the application is missing"))
            continue
        if t == "/Users/nsh/Developer/github/gq":
            classes["the working folder"] += 1
            if str(Path.cwd()) != t: bad.append((t, "is not the folder in which the check runs"))
            continue
        if t in OUTSIDE_REPO:
            classes["in the folder but not in the repository"] += 1
            if not os.path.exists(t.rstrip("/")): bad.append((t, "missing in the folder"))
            if any(f == t or f.startswith(t.rstrip("/") + "/") for f in tracked_all): bad.append((t, "is part of the repository"))
            continue
        first = t.split()[0]
        if " " in t and first != t and not is_doc(t):   # a command: its first word must be a program of the repository
            if first in ("python3",):
                first = t.split()[1]
            if first in tracked_set:
                classes["path of the repository"] += 1
            else:
                bad.append((t, "a command whose program is not a file of the repository; unclassified"))
            continue
        if re.search(r"\b(NAME|FILE|CRATE)\b", t):
            classes["not a name of a file"] += 1; continue          # a pattern with a placeholder
        if "/" in t.rstrip("/"):                                    # a path
            classes["path of the repository"] += 1
            q = t.rstrip("/")
            if "*" in q:
                if not [g for g in glob.glob(q) if g in tracked_set]: bad.append((t, "no tracked file fits the pattern"))
            elif not (q in tracked_set or q in folders or is_doc(q)):
                bad.append((t, "no such file, folder or document in the repository"))
            continue
        if t.endswith("/"):
            classes["folder name"] += 1
            if t.rstrip("/") not in folder_names: bad.append((t, "no folder of this name in the repository"))
            continue
        if re.search(r"\.[A-Za-z0-9]+$", t):
            classes["file name"] += 1
            if t not in basenames: bad.append((t, "no file of this name in the repository"))
            continue
        if is_doc(t):
            classes["document"] += 1; continue
        if t in run_names:
            classes["execution record"] += 1; continue
        if t in programs:
            classes["program"] += 1; continue
        bad.append((t, "fits no class"))
    prose = "\n".join(prose_lines)
    ids = sorted({mm.group(0) for mm in re.finditer(r"\b[0-9a-f]{7}\b", prose) if re.search(r"\d", mm.group(0)) and re.search(r"[a-f]", mm.group(0))})
    for c in ids:
        if subprocess.run(["git", "cat-file", "-e", c + "^{commit}"], capture_output=True).returncode != 0:
            bad.append((c, "no such commit"))
    verdict("H10", not bad, f"{len(spans)} different texts in code font: " + "; ".join(f"{v} {k}" for k, v in classes.items() if v)
            + f"; {len(ids)} commits named in the prose exist" + ("" if not bad else f"; FAILURES: {bad}"))

    # H11 -----------------------------------------------------------------------------------------
    sec61 = " ".join(section(lines, "**6.1 Numbers.**", "**6.2 "))
    tree = [f.strip('"') for f in subprocess.run(["git", "-c", "core.quotepath=off", "ls-tree", "-r", "--name-only", STOP], capture_output=True, text=True).stdout.split("\n") if f]
    tset = set(tree)
    def when_utc(c: str) -> str:
        return subprocess.run(["git", "show", "-s", "--date=format-local:%H:%M:%S", "--format=%ad", c], capture_output=True, text=True,
                              env={"TZ": "UTC", "PATH": "/usr/bin:/bin:/opt/homebrew/bin"}).stdout.strip()
    facts = {
        "commits": int(subprocess.run(["git", "rev-list", "--count", STOP], capture_output=True, text=True).stdout),
        "tracked files": len(tree),
        "Python programs": sum(1 for f in tree if f.startswith("code/python/") and f.endswith(".py")),
        "Wolfram programs": sum(1 for f in tree if f.startswith("code/wolfram/") and f.endswith(".wls")),
        "Rust programs (crates)": len({Path(f).parts[2] for f in tree if f.startswith("code/rust/")}),
        "shell scripts": sum(1 for f in tree if f.startswith("code/scripts/")),
        "documents in three forms each": sum(1 for f in tree if f.endswith(".md") and f[:-3] + ".tex" in tset and f[:-3] + ".pdf" in tset),
        "figures in two forms each": sum(1 for f in tree if f.startswith("figures/") and f.endswith(".pdf") and f[:-4] + ".png" in tset),
    }
    bad = [(k, v) for k, v in facts.items() if f"{v} {k}" not in sec61]
    if sum(1 for f in tree if f.endswith(".md")) != facts["documents in three forms each"]:
        bad.append(("a Markdown file at the stop has no .tex or .pdf", ""))
    if f"commit {STOP} (5 December 2026, {when_utc(STOP)} UTC)" not in sec61:
        bad.append(("time of the stop commit", when_utc(STOP)))
    if f"Commit e2fad89 ({when_utc('e2fad89')} UTC)" not in sec61:
        bad.append(("time of the commit of version 1", when_utc("e2fad89")))
    verdict("H11", not bad, "the numbers of Section 6.1 at the commit of the stop: " + ", ".join(f"{v} {k}" for k, v in facts.items())
            + "; the times of the two commits" + ("" if not bad else f"; DIFFERENCES: {bad}"))

    # H12 -----------------------------------------------------------------------------------------
    sec62 = section(lines, "**6.2 The folders,**", "**6.3 ")
    rows62 = {c[0].strip(): c[1].strip() for c in (ln.strip("|").split("|", 1) for ln in sec62 if ln.startswith("| ") and not ln.startswith("| folder"))}
    bad = []
    scripts_named = sorted(re.findall(r"`([^`]+\.sh)`", rows62.get("`code/scripts/`", "")))
    scripts_real = sorted(Path(f).name for f in snapshot if f.startswith("code/scripts/"))
    if scripts_named != scripts_real:
        bad.append(("scripts", scripts_named, scripts_real))
    top_folders = sorted({Path(f).parts[0] for f in snapshot if "/" in f})
    named_folders = sorted({mm.rstrip("/").split("/")[0] for key in rows62 for mm in re.findall(r"`([^`]+)`", key)})
    if named_folders != top_folders:
        bad.append(("folders at the top", named_folders, top_folders))
    top_named = set(re.findall(r"`([^`]+)`", rows62.get("top", "")))
    for f in snapshot:
        if "/" in f:
            continue
        base = re.sub(r"\.(md|tex|pdf)$", "", f)
        base = re.sub(r"_provenance$", "", base)
        if not (base in top_named or f in top_named or base + "_provenance" in top_named):
            bad.append(("a file at the top is not named", f))
    for d in ("claims", "provenance/handoff_parts", "reports/handoff", "reports/audit"):
        if any(f.startswith(d + "/") for f in tree) or not any(f.startswith(d + "/") for f in snapshot):
            bad.append(("folder said to be added after the stop", d))
    figs_pdf = [f for f in snapshot if f.startswith("figures/") and f.endswith(".pdf")]
    figs_png = [f for f in snapshot if f.startswith("figures/") and f.endswith(".png")]
    n_ms = sum(1 for f in figs_pdf if Path(f).name.startswith("ms_"))
    if f"{len(figs_pdf)} figures as" not in rows62.get("`figures/`", "") or len(figs_pdf) != len(figs_png) \
            or f"the {n_ms} figures of the manuscript" not in rows62.get("`figures/`", ""):
        bad.append(("figures", len(figs_pdf), len(figs_png), n_ms))
    for note in ["deviations/D%d_" % k for k in range(1, 6)] + ["timeouts/T%d_" % k for k in range(1, 4)] + ["timeouts/HANDOFF_T%d_" % k for k in range(1, 4)]:
        if not any(f.startswith("provenance/" + note) and f.endswith(".md") for f in snapshot):
            bad.append(("note missing", note))
    verdict("H12", not bad, f"the table of the folders: {len(scripts_real)} scripts, {len(top_folders)} folders at the top, every file at the top named, "
            f"4 folders added after the stop, {len(figs_pdf)} figures in two forms ({n_ms} of the manuscript), the notes D1 to D5 and T1 to T3"
            + ("" if not bad else f"; DIFFERENCES: {bad}"))

    # H13 -----------------------------------------------------------------------------------------
    entries = []
    for ln in Path("provenance/input_files.sha256").read_text(encoding="utf-8").split("\n"):
        mm = re.fullmatch(r"([0-9a-f]{64})\s+(\d+)\s+(.+)", ln)
        if mm:
            entries.append((mm.group(1), int(mm.group(2)), mm.group(3)))
    def sha_of(q: Path) -> str:
        h = hashlib.sha256()
        with open(q, "rb") as f:
            for chunk in iter(lambda: f.read(1 << 20), b""):
                h.update(chunk)
        return h.hexdigest()
    bad = []
    inputs = [e for e in entries if e[2] != "prompt_gq.txt"]
    for digest, size, name in inputs:
        q = Path(name)
        if not q.is_file():
            bad.append((name, "missing")); continue
        if name in tracked_set:
            bad.append((name, "is part of the repository"))
        if sha_of(q) != digest or q.stat().st_size != size:
            bad.append((name, "fingerprint or size differs"))
    pr = [e for e in entries if e[2] == "prompt_gq.txt"]
    prompt_changed = len(pr) == 1 and Path("prompt_gq.txt").is_file() and sha_of(Path("prompt_gq.txt")) != pr[0][0]
    lord = [d for d, _, n in entries if n == "General relativity from gauge invariance.pdf"]
    sec10 = "\n".join(section(lines, "## 10. ", "## 11. "))
    if len(lord) != 1 or lord[0] not in sec10:
        bad.append(("the fingerprint of Lord's paper in Section 10", ""))
    prompts = sorted(glob.glob("prompt*"))
    if len(prompts) != 5 or any(q in tracked_set for q in prompts):
        bad.append(("files whose names begin with prompt", prompts))
    sec52_lines = section(lines, "**5.2 The input files.**", "**5.3 ")
    sec52 = " ".join(sec52_lines)
    # the table of the section: the numbers of its first column are the items 1 to 28; a row with two numbers stands
    # for the three forms of a context file; every input file is named in the table (a notebook may be named by a
    # phrase such as "and two earlier versions", so the count is tested, and the names where they are printed)
    items = []
    for ln in sec52_lines:
        mm = re.match(r"\| ([0-9, ]+) \|", ln)
        if mm:
            items += [int(x) for x in mm.group(1).replace(" ", "").split(",")]
    n_files_of_table = sum((3 if "context_M31" in ln else len(re.match(r"\| ([0-9, ]+) \|", ln).group(1).split(",")))
                           for ln in sec52_lines if re.match(r"\| ([0-9, ]+) \|", ln))
    if sorted(items) != list(range(1, 29)) or n_files_of_table != len(inputs):
        bad.append(("the table of Section 5.2", sorted(items), n_files_of_table))
    if len(inputs) != 30 or "placed 30 files" not in sec52 or "counts them as 28 items" not in sec52 \
            or "five text files whose names begin with" not in sec52:
        bad.append(("number of the input files", len(inputs)))
    if not prompt_changed or "the owner has changed that file since" not in sec52:
        bad.append(("prompt_gq.txt against its fingerprint of 4 December", prompt_changed))
    mm = re.search(r"\(`docs/MASTER_provenance`,\s+version (\d+) by its date line, (\d+) pages; a later line of the same file still says version (\d+)\)", sec52)
    info = subprocess.run(["pdfinfo", "docs/MASTER_provenance.pdf"], capture_output=True, text=True).stdout
    master = Path("docs/MASTER_provenance.md").read_text(encoding="utf-8").split("\n")
    head, later = " ".join(master[:6]), " ".join(master[6:])
    if not mm or f"Pages:          {mm.group(2)}" not in re.sub(r"Pages:\s+", "Pages:          ", info) or f"version {mm.group(1)}" not in head \
            or f"This is version {mm.group(3)}." not in later:
        bad.append(("version and pages of the MASTER provenance", mm.groups() if mm else None))
    # the folder download: two of its files stand in the history (two commits), none is in the repository now
    hist = subprocess.run(["git", "log", "--all", "--format=%h", "--", "download"], capture_output=True, text=True).stdout.split()
    if sorted(hist) != sorted(["7ab2b1e", "4efec34"]) or "the commit 7ab2b1e by mistake and removed again by the next commit, 4efec34" not in sec52 \
            or any(f.startswith("download/") for f in tracked_all):
        bad.append(("the folder download in the history", hist))
    never = subprocess.run(["git", "log", "--all", "--format=", "--name-only", "--diff-filter=A"], capture_output=True, text=True).stdout.split("\n")
    if any(re.match(r"(prompt|context_M31)", f) or (f.endswith(".nb") and "/" not in f) for f in never):
        bad.append(("an input file was committed at some time", ""))
    verdict("H13", not bad, f"{len(inputs)} input files (the 28 items of the table): each lies at the top of the folder, none is in the "
            "repository, each SHA-256 and size as in the list of fingerprints; prompt_gq.txt differs from its fingerprint of "
            "4 December 2026, as the section says; the fingerprint of Lord's paper printed in Section 10 is that of the file; "
            f"{len(prompts)} files whose names begin with prompt, none in the repository; the two version numbers and the pages of the "
            "MASTER provenance as printed; no prompt file, notebook or context file was ever committed; two files of the folder "
            "download stand in the history in the two commits named" + ("" if not bad else f"; FAILURES: {bad}"))

    # H14 -----------------------------------------------------------------------------------------
    with open("reports/runs/RUNS.tsv", encoding="utf-8") as f:
        run_rows = list(csv.DictReader(f, delimiter="\t"))
    ID = r"[A-Z]\d+(?:-\d+)?[A-Za-z]?"
    def ids_of(record: str) -> list[str]:
        out = []
        for ln in Path(f"reports/runs/{record}.out.txt").read_text(encoding="utf-8").split("\n"):
            mm = re.match(r"(" + ID + r")\s", ln)
            if mm:
                out.append(mm.group(1))
        return out
    def key(i: str) -> tuple[str, int]:
        mm = re.fullmatch(r"(.*?)(\d+)[A-Za-z]?", i)
        return mm.group(1), int(mm.group(2))
    sec81 = section(lines, "### 8.1 ", "### 8.2 ")
    bad, n_ranges, n_ids, n_rows = [], 0, 0, 0
    for ln in sec81:
        if not ln.startswith("| ") or ln.startswith("| subject") or ln.startswith("|:"):
            continue
        n_rows += 1
        cells = [c.strip() for c in ln.strip("|").split("|")]
        progs = re.findall(r"`([^`]+)`", cells[1])
        records = []
        for g in progs:
            hit = [r["name"] for r in run_rows if (g.endswith(".wls") and r["command"].endswith("code/wolfram/" + g))
                   or (not g.endswith(".wls") and re.search(r"code/(rust/%s\b|python/%s\.py|wolfram/%s\.wls)" % (g, g, g), r["command"]))]
            if not hit:
                bad.append((cells[0], g, "no execution record"))
            records += hit
        texts_out = {r: Path(f"reports/runs/{r}.out.txt").read_text(encoding="utf-8") for r in records}
        found = [i for r in records for i in ids_of(r)]
        for a, b2 in re.findall(r"\b(" + ID + r") to (" + ID + r")\b", cells[2]):
            n_ranges += 1
            pre = key(a)[0]
            same = sorted({key(i)[1] for i in found if key(i)[0] == pre})
            want = list(range(key(a)[1], key(b2)[1] + 1))
            n_ids += len([i for i in set(found) if key(i)[0] == pre])
            if a not in found or b2 not in found or same != want:
                bad.append((cells[0], f"{a} to {b2}", same))
        rest = re.sub(r"\b" + ID + r" to " + ID + r"\b", "", cells[2])
        for single in re.findall(r"\b(" + ID + r")\b", rest):
            n_ranges += 1; n_ids += 1
            if single not in found:
                bad.append((cells[0], single, "not in the outputs"))
        for quoted in re.findall(r'"([^"]+)"', cells[2]):
            if not any(quoted in t for t in texts_out.values()):
                bad.append((cells[0], quoted, "quoted words not in the outputs"))
    verdict("H14", not bad and n_rows == 12, f"the table of the checks: {n_rows} rows, {n_ranges} ranges or single names of checks, {n_ids} different "
            "names of checks found complete in the saved outputs of the programs that the rows name; every quoted last line stands there"
            + ("" if not bad else f"; FAILURES: {bad}"))

    # H15 -----------------------------------------------------------------------------------------
    named = re.findall(r"One check in one language says so: (\S+) \((Wolfram|Rust|Python)\), with the verdict verified", " ".join(text.split()))
    bad = []
    for check_id, language in named:
        hits = [t for t in sorted(glob.glob("reports/*/*.tsv")) if language.lower() in t.lower()
                and gate_program.check_verified(Path(t).read_text(encoding="utf-8"), check_id)]
        if not hits:
            bad.append((check_id, language))
    verdict("H15", not bad and len(named) >= 1, f"{len(named)} sentences mark a statement NOT COMPUTED and name the one check that exists for it "
            f"({', '.join(c for c, _ in named)}): each of these checks is recorded as verified in a table of checks of the language named"
            + ("" if not bad else f"; MISSING: {bad}"))

    failed = [label for label, good, _ in results if not good]
    print("ALL CHECKS VERIFIED" if not failed else "FAILED: " + ", ".join(failed))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
