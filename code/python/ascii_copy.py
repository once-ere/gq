#!/usr/bin/env python3
"""
ascii_copy.py  --  PROJECT gq: make a copy of a text file in which the few characters outside ASCII are replaced by
ASCII, so that the converter of the project, which prints listings in ASCII only, can print the copy.

WHY THIS PROGRAM EXISTS
    The reports of the reviewers are records and are printed word for word in the provenance files.  A few of them
    contain a dash or a quotation mark outside ASCII.  This program replaces each such character by a fixed ASCII
    equivalent, says at the head of the copy which characters it replaced and how often, and stops if it meets a
    character for which it has no equivalent, so that nothing is replaced silently.

USE (from the top folder of the repository)
    python3 code/python/ascii_copy.py FILE COPY
    Python 3.10 or later, standard library only.
"""
import sys
from collections import Counter

EQUIVALENT = {"—": "--", "–": "-", "‘": "'", "’": "'", "“": '"', "”": '"',
              "→": "->", "×": "x", "…": "...", " ": " ", "⋆": "*", "≥": ">=", "≤": "<="}
src, dst = sys.argv[1], sys.argv[2]
text = open(src, encoding="utf-8").read()
count = Counter(c for c in text if ord(c) > 127 or c == "\t")
unknown = [c for c in count if c not in EQUIVALENT and c != "\t"]
if unknown:
    sys.exit("ascii_copy: no equivalent for %s in %s" % (", ".join("U+%04X" % ord(c) for c in unknown), src))
out = "".join(EQUIVALENT.get(c, "    " if c == "\t" else c) for c in text)
note = "; ".join("U+%04X replaced by %r, %d times" % (ord(c), EQUIVALENT.get(c, "    "), n) for c, n in sorted(count.items()))
head = "[ASCII copy of %s made by code/python/ascii_copy.py; %s]\n" % (src, note or "no character replaced")
open(dst, "w", encoding="utf-8").write(head + out)
print("ascii_copy: %s -> %s (%s)" % (src, dst, note or "no character replaced"))
