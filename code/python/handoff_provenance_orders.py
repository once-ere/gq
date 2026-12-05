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
