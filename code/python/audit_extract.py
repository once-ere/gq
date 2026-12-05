#!/usr/bin/env python3
"""
audit_extract.py  --  PROJECT gq: take the brief and the report of a separate reviewer out of the record of
the assistant's session, unchanged.

WHY THIS PROGRAM EXISTS
    Hard rule E5 of the project demands that a separate reviewer, who has no access to the reasoning of the
    author, reads each document together with the rows of the claims ledger and looks for statements without a
    check.  The assistant starts such a reviewer as a fresh session of the AI system ("agent") and gives it a
    written brief.  The report of the reviewer comes back as a message.  The brief and the report are records:
    typed again by hand they could differ from what was written.  The application in which the assistant works
    keeps a record of the session (one JSON object per line).  This program reads that record and writes, for
    one reviewer: when it was started, the brief word for word, when the report arrived (or when the reviewer
    was stopped), the number of seconds between, and the report word for word.
    The number of seconds matters because of hard rule A5: an agent may run 360 seconds at most.

WHAT IT READS
    Three kinds of entries of the record:
      - the entry in which the assistant starts an agent (tool "Agent"): its time, its short description and
        its brief;
      - the entry with the answer of the application to that start, which names the agent;
      - the entry by which the report of that agent was put into the queue of the session, or the entry in
        which the assistant stopped the agent (tool "TaskStop").

USE (from the top folder of the repository)
    python3 code/python/audit_extract.py SESSION_RECORD.jsonl AGENT OUT.txt [BRIEF.txt]
    AGENT is the name that the application gave to the agent (16 or 17 characters, letters and digits).
    If a fourth name is given, the brief alone is written to that file as well.
    The record lies outside the repository, in the folder in which the application keeps the assistant's
    sessions.  Python 3.10 or later, standard library only.

OUTPUT
    A text file: a head with the times, then the brief, then the report.  The application indents every line
    of a report by two spaces; the program removes exactly that indentation and changes nothing else.
    The program prints one line that says what it wrote.
"""
import json, sys
from datetime import datetime

src, agent, dst = sys.argv[1], sys.argv[2], sys.argv[3]

def when(s):
    """time stamp of the record -> datetime (UTC)"""
    return datetime.strptime(s[:19], "%Y-%m-%dT%H:%M:%S")

starts = {}        # identifier of the tool call -> (time, description, brief)
mine = None        # the tool call that started this agent
report = None      # (time, text)
stopped = None     # time at which the assistant stopped the agent
MARK = '<agent-message from="%s">' % agent
with open(src, encoding="utf-8", errors="replace") as f:
    for line in f:
        if agent not in line and '"Agent"' not in line:
            continue
        try:
            rec = json.loads(line)
        except ValueError:
            continue
        kind = rec.get("type")
        content = rec.get("message", {}).get("content") if isinstance(rec.get("message"), dict) else None
        if kind == "assistant" and isinstance(content, list) and rec.get("timestamp"):
            for b in content:
                if not (isinstance(b, dict) and b.get("type") == "tool_use"):
                    continue
                if b.get("name") == "Agent":
                    i = b.get("input", {})
                    starts[b["id"]] = (rec["timestamp"], i.get("description", ""), i.get("prompt", ""))
                elif b.get("name") == "TaskStop" and b.get("input", {}).get("task_id") == agent and stopped is None:
                    stopped = rec["timestamp"]
        elif kind == "user" and isinstance(content, list):
            for b in content:
                if isinstance(b, dict) and b.get("type") == "tool_result" and b.get("tool_use_id") in starts:
                    if agent in json.dumps(b.get("content")):
                        mine = b["tool_use_id"]
        elif kind == "queue-operation" and report is None:
            c = rec.get("content")
            if isinstance(c, str) and c.startswith(MARK):
                report = (rec["timestamp"], c)

if mine is None:
    sys.exit("audit_extract: no start of the agent %s found in the record" % agent)
t0, description, brief = starts[mine]
out = ["PROJECT gq: record of a separate reviewer (hard rule E5), taken from the record of the session by",
       "code/python/audit_extract.py; the brief and the report are unchanged.",
       "",
       "reviewer (name given by the application): " + agent,
       "short description given at the start:      " + description,
       "started:                                   " + t0[:19] + " UTC"]
if report is not None:
    t1, text = report
    frame = "The report follows:"
    i = text.index(frame) + len(frame)
    j = text.rindex("</agent-message>")
    body = text[i:j].strip("\n").split("\n")
    assert all(ln.startswith("  ") or ln.strip() == "" for ln in body), "a line of the report is not indented"
    body = [ln[2:] if ln.startswith("  ") else "" for ln in body]
    secs = int((when(t1) - when(t0)).total_seconds())
    out += ["report arrived:                            " + t1[:19] + " UTC",
            "seconds from the start to the report:      %d" % secs]
    state = "report of %d lines after %d seconds" % (len(body), secs)
elif stopped is not None:
    secs = int((when(stopped) - when(t0)).total_seconds())
    body = None
    out += ["stopped by the assistant (rule A5):        " + stopped[:19] + " UTC",
            "seconds from the start to the stop:        %d" % secs,
            "report:                                    none; the reviewer had not written one when it was stopped"]
    state = "no report; stopped after %d seconds" % secs
else:
    sys.exit("audit_extract: neither a report nor a stop of the agent %s found in the record" % agent)
out += ["", "=" * 30 + " THE BRIEF " + "=" * 30, ""] + brief.rstrip("\n").split("\n")
if body is not None:
    out += ["", "=" * 30 + " THE REPORT " + "=" * 29, ""] + body
with open(dst, "w", encoding="utf-8") as f:
    f.write("\n".join(out) + "\n")
if len(sys.argv) > 4:
    with open(sys.argv[4], "w", encoding="utf-8") as f:
        f.write(brief.rstrip("\n") + "\n")
print("audit_extract: %s: %s; written: %s" % (agent, state, dst))
