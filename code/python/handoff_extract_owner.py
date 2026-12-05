#!/usr/bin/env python3
"""
handoff_extract_owner.py  --  PROJECT gq: take the messages of the owner out of the record of the
assistant's session, unchanged.

WHY THIS PROGRAM EXISTS
    The handoff for GPT 6.2 Sol prints the task and every later message of the owner word for word.
    Text typed again by hand could differ from what he wrote.  The application in which the assistant
    works keeps a record of the session (one JSON object per line).  This program reads that record
    and writes every message of the owner that it contains to a file, with the time at which it was
    sent and the place where it was written (the thread, or the chat of the project, from which the
    coordinator passed it on).

WHAT IT READS
    Only two kinds of entries of the record: the entries by which a message was put into the queue of
    the session, and the entries of messages that were delivered.  System texts, the assistant's own
    texts and the outputs of tools are skipped (they can contain the same marks without being
    messages of the owner).

USE
    python3 code/python/handoff_extract_owner.py SESSION_RECORD.jsonl reports/handoff/owner_messages.json
    The record lies outside the repository, in the folder in which the application keeps the
    assistant's sessions.  Python 3.10 or later, standard library only.

OUTPUT
    A JSON list, ordered by the time of sending; each entry has "sent" (UTC), "where" ("thread" or
    "project chat"), "id" and "text" (the message, with the characters as the owner typed them).
"""
import html, json, re, sys
src, dst = sys.argv[1], sys.argv[2]
def walk(o, acc):
    if isinstance(o, str):
        if "<wake" in o or "<cited " in o:
            acc.append(o)
    elif isinstance(o, dict):
        for v in o.values():
            walk(v, acc)
    elif isinstance(o, list):
        for v in o:
            walk(v, acc)
found = {}
with open(src, encoding="utf-8", errors="replace") as f:
    for line in f:
        if "<wake" not in line and "<cited " not in line:
            continue
        try:
            rec = json.loads(line)
        except ValueError:
            continue
        if rec.get("type") not in ("user", "queue-operation"):
            continue                      # system prompts and the assistant's own text are not messages
        if rec.get("type") == "user":
            content = rec.get("message", {}).get("content")
            if isinstance(content, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in content):
                continue                  # outputs of tools (they echo the patterns searched for)
        acc = []
        walk(rec, acc)
        for c in acc:
            for m in re.finditer(r'<message ([^>]*from="human"[^>]*)>(.*?)</message>', c, flags=re.S):
                attrs, body = m.group(1), m.group(2)
                mid = re.search(r'(?<![\w-])id="([^"]+)"', attrs)
                sent = re.search(r'sent-at="([^"]+)"', attrs)
                text = html.unescape(body)
                found.setdefault(("thread", text), {"sent": sent.group(1) if sent else "", "where": "thread",
                                                    "id": mid.group(1) if mid else "", "text": text})
            for m in re.finditer(r'<cited ([^>]*author="user"[^>]*)>(.*?)</cited>', c, flags=re.S):
                attrs, body = m.group(1), m.group(2)
                mid = re.search(r'(?<![\w-])id="([^"]+)"', attrs)
                sent = re.search(r'\bat="([^"]+)"', attrs)
                # the relay indents the lines of a cited message by six spaces: remove that indentation
                lines = body.strip("\n").split("\n")
                lines = [ln[6:] if ln.startswith("      ") else ln.strip() for ln in lines]
                text = html.unescape("\n".join(lines)).strip()
                found.setdefault(("chat", mid.group(1) if mid else text),
                                 {"sent": sent.group(1) if sent else "", "where": "project chat",
                                  "id": mid.group(1) if mid else "", "text": text})
out = sorted(found.values(), key=lambda d: d["sent"])
json.dump(out, open(dst, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
print(len(out), "messages")
for d in out:
    print(d["sent"], d["where"], len(d["text"]), repr(d["text"][:70]))
