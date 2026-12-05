#!/usr/bin/env python3
"""
handoff_check.py  --  PROJECT gq: checks of the file HANDOFF_GPT_6_2_Sol.md against the records.

WHY THIS PROGRAM EXISTS
    The handoff for GPT 6.2 Sol prints the task of the owner and his later messages "word for word",
    and it quotes numbers of the repository.  Rule 2 of the task forbids every statement that nothing
    has produced.  This program therefore compares, mechanically,
      H1  the task printed in Section 3.1 with the text of the owner's first message in the record
          (reports/handoff/owner_messages.json), after the three replacements of characters that the
          section itself names, and with nothing else changed;
      H2  every later message printed in Section 3.2 with the record, in order, with its time;
      H3  the three passages of the task quoted in Section 2.1 with the task (each must be one
          uninterrupted part of it);
      H4  the numbers that the newly written sections quote with the result tables of the programs
          (each number rounded as the handoff prints it), and that each stands in the handoff;
      H5  the table of the programs (Section 6.4) with the execution records reports/runs/RUNS.tsv:
          41 programs, each with the exit code 0, in the same order, with the same seconds;
      H6  the list of commits (Section 6.5) with the history of the repository: the list is the
          history from the first commit to the last commit listed, without a gap;
      H7  the table of the documents (Section 6.3) with the files: every tracked document except
          the handoff itself and its provenance file has a row; version and number of pages agree;
      H8  the messages of the owner in the chat of the project (reports/handoff/owner_chat_messages.json,
          taken from the answers of the tool that read the chat): each of them is printed in
          Section 3.2, either among the messages that reached the assistant or among those that
          did not, and the second group is printed unchanged, in order, with its times.  (Two of
          these messages repeat the owner's list of the rules 0 to 16 word for word; the handoff
          prints that list once, in message 15, and a line in square brackets in its place in the
          two messages.  The check puts the list back before it compares.)
      H9  the HARD RULES printed in Section 1.1 with the file "NEW HARD RULES.md".
    It prints one line for each check, "verified" or "FAILS", and ends with the exit code 1 if any
    check fails.

USE (from the top folder of the repository)
    python3 code/python/handoff_check.py > reports/handoff/check.out.txt
    Python 3.10 or later, standard library only; the programs git and pdfinfo must be installed.
"""
from __future__ import annotations

import csv
import json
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
FENCE = "~~~~"
GREEK = "\u03b6\u03b5\u1fe6\u03b3\u03bf\u03c2"      # the Greek word of item [3], as the owner wrote it

results: list[tuple[str, bool, str]] = []


def verdict(label: str, ok: bool, note: str) -> None:
    results.append((label, ok, note))
    print(f"{label}: {'verified' if ok else 'FAILS'}  ({note})")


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
    F, S1, B, M = "reports/pair/forces_rust.tsv", "reports/pair/spin1_forces_rust.tsv", "reports/pair/bound_rust.tsv", "reports/modes/results_rust.tsv"
    eq = ": radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)"
    numbers = [
        ("0.0943713398", "%.10f", table_value("reports/superfluid/results_rust.tsv", "Delta_0 (HS, gap equation)")),
        ("0.428345", "%.6f", table_value("reports/dark/first_breaking_rust.tsv", "m_star = sqrt(m_ds^2+upsilon_star^2)")),
        ("9.79", "%.2f", table_value(M, "III. largest G_zeugon for any g_I (limit of very strong coupling): 1/(2 dn/dmu)")),
        ("0.714", "%.3f", table_value("reports/modes/zeugon_rust.tsv", "1", "G_zeugon")),
        ("4\\times10^{-24}", "%.0e", table_value("reports/modes/zeugon_rust.tsv", "1", "gap")),
        ("3.8633", "%.4f", table_value(F, "V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)")),
        ("11.1181", "%.4f", table_value(F, "V_ds, pair of like members, coupling at the Fermi surface")),
        ("14.7956", "%.4f", table_value(F, "V_ds, pair of the project, coupling for slow particles: G_P s^2/2")),
        ("14.7956", "%.4f", table_value(F, "V_ds, pair of like members, coupling for slow particles")),
        ("3.9727", "%.4f", table_value(F, "heavy bosons, slow particles: strength of their Yukawa repulsion in units of the zeugon attraction, 2(1+s^2)")),
        ("1.2879", "%.4f", table_value(S1, "spin one: central Yukawa term of the heavy bosons in units of the zeugon attraction, (4/3) s^2 - 2 c^2")),
        ("105.56", "%.2f", table_value(S1, "spin zero: contact term of the heavy bosons, 1/(2 f^2)")),
        ("35.19", "%.2f", table_value(S1, "spin one: contact term of the heavy bosons, 1/(6 f^2)")),
        ("1.417", "%.3f", table_value(B, "g_I = 0.5" + eq)),
        ("1.473", "%.3f", table_value(B, "g_I = 4" + eq)),
        ("0.105\\,m_\\star", "%.3f", table_value(B, "g_I = 1, hard core 1.3/k_max: state 3P0: E_b divided by m_star")),
        ("1.50\\,m_\\star", "%.2f", table_value(B, "g_I = 1, hard core 1/k_max: state 3P0: E_b divided by m_star")),
    ]
    bad = []
    for printed, fmt, value in numbers:
        shown = fmt % value
        if fmt == "%.0e":
            mant, expo = shown.split("e")
            shown = f"{mant}\\times10^{{{int(expo)}}}"
        core = printed.split("\\,")[0]
        if shown != core or printed not in text:
            bad.append((printed, shown))
    # the values of the equal-binding radius lie between the two quoted ends for all six couplings
    radii = [table_value(B, f"g_I = {g}" + eq) for g in ("0.5", "1", "1.5", "2", "3", "4")]
    if not (min(radii) == radii[0] and max(radii) == radii[-1]):
        bad.append(("range of the radius", str(radii)))
    # the output of the unfinished program pair_cutoff (Section 8.3, point 1)
    with open("reports/pair/cutoff_table_rust.tsv", encoding="utf-8") as f:
        ct = [r for r in csv.DictReader(f, delimiter="\t")]
    block = lambda b: [r for r in ct if float(r["block"]) == b]
    bound = [(float(r["g_I"]), -float(r["E_any_minus_2m"])) for r in ct if float(r["bound_states"]) > 0]
    want = ["0.003517", "0.002434", "0.001241", "0.000309"]
    if [f"{e:.6f}" for _, e in bound] != want or [g for g, _ in bound] != [0.5, 1.0, 1.5, 2.0] \
            or any(float(r["block"]) != 3 for r in ct if float(r["bound_states"]) > 0) \
            or any(w not in text for w in want):
        bad.append(("pair_cutoff, bound blocks", str(bound)))
    rel = [-float(r["E_slow_rel_minus_2m"]) for r in block(1)]
    non = [-float(r["E_slow_nonrel_minus_2m"]) for r in block(1)]
    if (f"{min(rel):.2f}", f"{max(rel):.2f}", f"{min(non):.2f}", f"{max(non):.2f}") != ("0.61", "0.66", "0.26", "0.31") \
            or "0.61 to 0.66" not in text or "0.26 to 0.31" not in text:
        bad.append(("pair_cutoff, slow particles", f"{rel} {non}"))
    if any(-float(r["E_any_minus_2m"]) > 1e-6 for r in ct if float(r["block"]) != 3):
        bad.append(("pair_cutoff, other blocks", "a block other than the block of spin one, total angular momentum one, is bound"))
    verdict("H4", not bad, f"{len(numbers)} quoted numbers and the quoted output of pair_cutoff agree with the result tables"
            + ("" if not bad else f"; DIFFERENCES: {bad}"))

    # H5 ------------------------------------------------------------------------------------------
    with open("reports/runs/RUNS.tsv", encoding="utf-8") as f:
        runs = list(csv.DictReader(f, delimiter="\t"))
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
    tracked = [f.strip('"')[:-3] for f in subprocess.run(["git", "ls-files", "*.md"], capture_output=True, text=True).stdout.split("\n")
               if f and not f.startswith("HANDOFF_GPT_6_2_Sol") and "NEW HARD RULES" not in f]
    ok = [ln.strip("|").split("|")[0].strip().strip("`") for ln in rows] == tracked
    for ln in rows:
        cells = [c.strip() for c in ln.strip("|").split("|")]
        base = cells[0].strip("`")
        info = subprocess.run(["pdfinfo", base + ".pdf"], capture_output=True, text=True).stdout
        m = re.search(r"Pages:\s+(\d+)", info)
        head = Path(base + ".md").read_text(encoding="utf-8").split("\n")[:6]
        ver = next((mm.group(1) for h in head for mm in [re.search(r"version (\d+)", h)] if mm), None)
        if base == "manuscript/toward_quantum_gravity":
            ver = "-"
        ok = ok and m is not None and cells[3] == m.group(1) and cells[2] == (ver or "1") \
            and Path(base + ".tex").exists()
    verdict("H7", ok, f"{len(rows)} documents, all tracked documents except the handoff and its provenance file: "
            "version and number of pages as in the files; each has .md, .tex and .pdf")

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

    failed = [label for label, good, _ in results if not good]
    print("ALL CHECKS VERIFIED" if not failed else "FAILED: " + ", ".join(failed))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
