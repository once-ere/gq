#!/usr/bin/env python3
"""
handoff_extract_chat.py  --  PROJECT gq: take the messages that the owner wrote in the chat of the
project out of the record of the assistant's session, unchanged.

WHY THIS PROGRAM EXISTS
    The owner writes in two places: in the thread, where the assistant works, and in the chat of the
    project, where he speaks with the coordinator.  The coordinator passes most of his chat messages
    on to the assistant, but not all.  Version 1 of the handoff for GPT 6.2 Sol printed only the
    messages that had reached the assistant, and claimed to contain every later message of the owner.
    That claim was false (provenance note D5).  On 5 December 2026 the assistant read the whole chat
    of the project with the tool of the application that returns its messages; the answers of that
    tool stand in the record of the session.  This program reads those answers and writes every
    message of the owner in the chat to a file.

WHAT IT READS
    The entries of the record that hold an answer of the tool that reads the chat of the project
    (a JSON object with the list "messages").  Of each message it keeps those whose author is the
    user.  A message whose text the tool shortened (the task itself, which is longer than the tool
    returns in one piece) is kept with the mark "shortened": true and without its text.

USE
    python3 code/python/handoff_extract_chat.py SESSION_RECORD.jsonl reports/handoff/owner_chat_messages.json
    Python 3.10 or later, standard library only.

OUTPUT
    A JSON list ordered by time; each entry has "sent" (UTC), "id", "text", and "edited" (the time of
    an edit, if the owner edited the message).
"""
import json
import sys

src, dst = sys.argv[1], sys.argv[2]


def texts(obj, acc):
    """Collect every string of a JSON value."""
    if isinstance(obj, str):
        acc.append(obj)
    elif isinstance(obj, dict):
        for v in obj.values():
            texts(v, acc)
    elif isinstance(obj, list):
        for v in obj:
            texts(v, acc)


found = {}
with open(src, encoding="utf-8", errors="replace") as f:
    for line in f:
        if "read_project_chat" not in line and '{\\"messages\\":[' not in line:
            continue
        try:
            rec = json.loads(line)
        except ValueError:
            continue
        if rec.get("type") != "user":
            continue                                   # the answers of tools are entries of this kind
        acc = []
        texts(rec, acc)
        for s in acc:
            start = s.find('{"messages":[')
            if start < 0:
                continue
            try:
                answer, _ = json.JSONDecoder().raw_decode(s[start:])
            except ValueError:
                continue
            for m in answer.get("messages", []):
                if m.get("author") != "user" or m.get("id") != m.get("thread_id"):
                    continue                           # only messages of the chat itself, written by the owner
                body = m.get("body", "")
                entry = {"sent": m.get("created_at", ""), "id": m.get("id", ""), "text": body}
                if "bytes truncated" in body:
                    entry = {"sent": entry["sent"], "id": entry["id"], "text": "", "shortened": True}
                if m.get("edited_at"):
                    entry["edited"] = m["edited_at"]
                found[entry["id"]] = entry
out = sorted(found.values(), key=lambda d: d["sent"])
json.dump(out, open(dst, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
print(len(out), "messages of the owner in the chat of the project")
for d in out:
    print(d["sent"], "shortened" if d.get("shortened") else len(d["text"]), repr(d["text"][:60]))
