#!/usr/bin/env python3
"""
handoff_assemble.py  --  PROJECT gq: put the handoff for GPT 6.2 Sol together (version 3).

WHY THIS PROGRAM EXISTS
    The handoff consists of text written by the assistant and of records that must be printed unchanged:
    the task and the messages of the owner, the tables of the programs and of the documents, the list of
    the commits.  This program joins the two, so that no record is typed by hand.

WHAT IT READS
    provenance/handoff_parts/     the text written by the assistant: the four parts of version 2 (part_a, part_b,
                                  part_c1, part_d), the sections rewritten for version 3 with the marks of the
                                  claims (v3_s7, v3_blocks, v3_small), and four passages taken over from the earlier
                                  handoff file HANDOFF.md (frag_commands, frag_manuscript, frag_rule8, frag_quirks).
                                  The files have the ending .txt so that the build scripts do not take them for
                                  documents.
    reports/handoff/owner_messages.json, owner_chat_messages.json
                                  the messages of the owner (made by handoff_extract_owner.py and
                                  handoff_extract_chat.py from the record of the session); chat_last_read.txt (the time at which
                                  the chat was last read to its end)
    reports/runs/RUNS.tsv, the tracked documents, the history of the repository
                                  for the tables of Section 6
    claims/LEGACY.txt             the list of the frozen documents, for the last column of the table of Section 6.3
    provenance/handoff_parts/audit_summary.txt
                                  the paragraph of Section 16 on the audit, written after the reports of the reviewers

WHAT IT DOES
    It replaces Sections 1, 2.2, 5.3, 7, 8.1, 8.3, 10, 12 and 16 of version 2 by the rewritten sections, changes
    the names of the rules to those of the new HARD RULES, and puts the records into their places.  For every
    replacement it tests that the text to be replaced occurs exactly once, and it stops otherwise.  Two messages
    of the owner in the chat repeat his list of the rules 0 to 16 word for word; that list is printed once, in
    message 15, and a line in square brackets marks its place in the two messages.

USE (from the top folder of the repository)
    python3 code/python/handoff_assemble.py HANDOFF_GPT_6_2_Sol.md
    then: python3 code/python/handoff_ledger.py HANDOFF_GPT_6_2_Sol.md   (the rows of the claims ledger)
          code/scripts/build_doc.sh HANDOFF_GPT_6_2_Sol.md               (blocks, build gate, LaTeX, PDF)
          python3 code/python/handoff_check.py                           (the fifteen checks against the records and the repository)
    Python 3.10 or later, standard library only; the programs git and pdfinfo must be installed.
"""
import csv, json, re, subprocess, sys
from pathlib import Path
from handoff_check import TURNOVER_SNAPSHOT, turnover_file, turnover_paths
sp = Path("provenance/handoff_parts"); data = Path("reports/handoff"); out = Path(sys.argv[1])
FENCE = "~~~~"
def rd(n): return (sp / n.replace(".md", ".txt")).read_text(encoding="utf-8")
def rep(s, a, b, n=1):
    assert s.count(a) == n, (a[:80], s.count(a))
    return s.replace(a, b)
def blocks(name):
    d, cur = {}, None
    for ln in rd(name).split("\n"):
        m = re.fullmatch(r"=== (\w+) ===", ln)
        if m: cur = m.group(1); d[cur] = []
        elif cur: d[cur].append(ln)
    return {k: "\n".join(v).strip("\n") + "\n" for k, v in d.items()}
def cut(s, start, stop):
    i = s.index(start); j = s.index(stop, i + len(start))
    return i, j
B = blocks("v3_blocks.md"); S = blocks("v3_small.md"); S7 = rd("v3_s7.md").strip("\n") + "\n"

a, b, c, d = rd("part_a.md"), rd("part_b.md"), rd("part_c1.md"), rd("part_d.md")

# ---------------------------------------------------------------- part a (Sections 0 to 2)
a = re.sub(r"^Date: .*$", "Date: 5 December 2026, version 4 (version 4: checked on the order of the owner's message 17, by programs and by separate reviewers, and corrected; version 3: the HARD RULES of the owner in their new form, sections A to E, and every statement of physics with the check that tests it; version 2 added six messages of the owner that had not reached the assistant)", a, count=1, flags=re.M)
a = rep(a, "as rules 4 and 10 of the task demand.", "as rule C3 demands.")
a = rep(a, "**Units and symbols.** $c=\\hbar=1$. Every symbol is defined where it is first used; Section 15 lists them all.",
        "**Units and symbols.** [[d]]$c=\\hbar=1$.[[/d]] Every symbol is defined where it is first used; Section 15 lists them\nall.\n\n" + S["HOWMARKED"].rstrip("\n"))
i, j = cut(a, "## 1. What to know first", "## 2. Why the work was stopped")
a = a[:i] + S["S1"] + "\n" + a[j:]
i, j = cut(a, "### 2.2 What was found on 5 December 2026", "### 2.3 What the assistant did instead")
a = a[:i] + B["S22"] + "\n" + a[j:]
a = rep(a, "describes, then rule 2 applies:", "describes, then rule B2 applies:")
a = rep(a, "when the first potential\n   offered nothing that could be dark energy, it changed the potential (Section 7.6). When the pairing itself failed, it did\n   not see",
        "when it had concluded\n   that the first potential cannot supply dark energy, it changed the potential (Section 7.6 says what that\n   conclusion rests on). When the comparisons of Section 2.2 went against the pair of spin zero, it did\n   not see")
a = rep(a, "Nothing was\nrun and no document was changed after 13:56:41 UTC, except for this handoff.",
        "After\n13:56:41 UTC no program that computes a result of the project was run, and no document of the stopped model was\n"
        "changed, except that the two records at the top of the repository received the parts that say that the work was\n"
        "stopped (Section 6.1). Everything else that was made after that time belongs to this handoff, to the rules of\n"
        "Section 1.1 or to the build gate of Section 4.11; Section 6.5 lists the commits.")
a = rep(a, "In the same message the owner states his judgment", "With messages 14 to 16 the owner then made six new rules against statements that are written without a\ncomputation, and adopted a new form of all his rules (Section 1.1).\n\nIn message 12 the owner also states his judgment")

# ---------------------------------------------------------------- part b (Sections 3 to 6)
b = rep(b, "The owner gave the task as the first message of the thread, on 4 December 2026 at 23:33:31 UTC.",
        "The owner gave the task as the first message of the thread, on 4 December 2026 at 23:33:31 UTC. The HARD RULES at\nits head are the rules in their first form, numbered 0 to 10; the rules in force now are printed in Section 1.1.")
b = rep(b, "In message 13 \"the other thread\" is the assistant,\nwhich the owner names by its model.",
        "In message 13 \"the other thread\" is the assistant,\nwhich the owner names by its model. Message 15 is the owner's list of his rules with the numbers 0 to 16. Two\nlater messages of his in the chat (G and H below) repeat that list word for word; there it is printed once, in\nmessage 15, and the place where it stands in G and H is marked by a line in square brackets. Message 17 is the\norder by which this file was checked and by which instructions for its use were written for the owner.")
b = rep(b, "They are printed from the chat itself, which the assistant read in full on 5 December 2026 at 14:40 UTC, each\ncomplete and unchanged.",
        "They are printed from the chat itself, which the assistant read in full on 5 December 2026 at 14:40 UTC and read\n"
        "to its end again before this version was built (the last time at @@CHATREAD@@ UTC), each complete and unchanged.")
b = rep(b, "The coordinator passed the thirteen messages above on to the assistant, but not the six that follow.",
        "The coordinator passed the messages above on to the assistant, but not the eight that follow.")
b = rep(b, "Version 1 of this file did not contain them (incident 15 of Section 9).", "Version 1 of this file did not contain the first six of them (incident 15 of Section 9).")
b = rep(b, "the owner edited it at 23:22:09 UTC; rule 0 of the task repeats it.", "the owner edited it at 23:22:09 UTC; the task repeats it in its rule 0, and the rules A3 and A4 hold it now.")
i, j = cut(b, "To chat message F the coordinator answered with six rules that it proposed to the owner.", "### 3.3 What the task leaves undefined")
b = b[:i] + ("To chat message F the coordinator answered with six rules against statements that are written without a\n"
             "computation. With message 14 the owner adopted them. With message 15 he wrote all his rules as one list, numbered\n"
             "0 to 16. With chat message H he asked the coordinator for a new form of that list, equivalent to the old one;\n"
             "the coordinator answered with a set in five sections, A to E. With message 16 the owner adopted that set; it is\n"
             "printed in Section 1.1.\n\n") + b[j:]
b = rep(b, "C.4, not needed, because the equations of Lord's Section 4 are checked independently;",
        "C.4, set aside: the assistant checked the equations of Lord's Section 4 with programs of its own (Section 10);")
i, j = cut(b, "2. **XXX.** Item [7](v) asks for", "3. **Lord's paper.**")
b = b[:i] + ("2. **XXX.** Item [7](v) asks for \"the gauge fields of XXX\". The assistant first read XXX as the compact group cg.\n"
             "   That was wrong. The owner defined XXX in message 2 (Section 3.2). The assistant read his definition in this\n"
             "   way: XXX is what remains of the gauge group beside ${\\rm SL}(2,\\mathbb C)$, and the two together make up the\n"
             "   gauge group as a semidirect product. For the model of 5 December it took XXX to be the translations together\n"
             "   with the compact group, on the ground of claim HG-10 (Section 7.1): that set is a normal subgroup, every\n"
             "   element of the gauge group is uniquely a product of one of its elements and an element of\n"
             "   ${\\rm SL}(2,\\mathbb C)$, and ${\\rm SL}(2,\\mathbb C)$ is not a normal subgroup. Whether this reading is the one\n"
             "   that the owner means was not asked (Section 3.4, point 7). For a new gauge group XXX has to be worked out\n"
             "   again from his definition.\n") + b[j:]
i, j = cut(b, "### 3.4 Places where the assistant chose a reading", "## 4. Rules of conduct on the owner's computer")
b = b[:i] + S["S34"] + "\n" + b[j:]
b = rep(b, "**4.1 The Wolfram applications.** Rule 0 prescribes", "**4.1 The Wolfram applications.** Rule A4 prescribes")
b = rep(b, "paths and applies the time limit of rule 0.", "paths and applies the time limit of rule A5.")
b = rep(b, "(rule 6). The owner", "(rule A1). The owner")
b = rep(b, "Push after every object (rule 5).", "Push after every object (rule A2).")
b = rep(b, "**4.8 The time limit** of rule 0 is 360 seconds", "**4.8 The time limit** of rule A5 is 360 seconds")
b = rep(b, "The scripts of the repository apply it with\n`timeout -k 10 360`,", "The scripts of the repository apply it to every program and to every LaTeX run with\n`timeout -k 10 360`,")
b = rep(b, "because a Wolfram kernel once ignored the plain stop signal (provenance note T1).",
        "because a Wolfram kernel once ignored the plain stop signal (provenance note T1). The limit holds for agents as\n"
        "well, that is, for sessions of an AI system that an agent starts for a part of its work, such as the reviewers of\n"
        "Section 4.11: each is given a piece of work that fits into the limit, and a timer after which it is stopped\n"
        "(incident 18 of Section 9).")
b = rep(b, "Rule 8 of the task says that they often\nuse the same symbol for different objects.", "Rule C6 says that they often\nuse the same symbol for different objects.")
b = rep(b, "**4.3 The input files.** The 28 input files of the owner at the top of the folder (Section 5.2) are read-only and are",
        "**4.3 The input files.** The input files of the owner at the top of the folder (Section 5.2) are read-only and are")
b = rep(b, "**5.2 The input files.** The owner placed 28 files at the top of the folder. Rule C6 says that they often",
        "**5.2 The input files.** The owner placed 30 files at the top of the folder as the inputs of the project. The MASTER\n"
        "provenance counts them as 28 items, because it lists each of the two context files once for its `.md` and `.tex`\n"
        "forms together and once for its `.pdf` form; the table below uses its numbers. Rule C6 says that they often")
b = rep(b, "The SHA-256 fingerprints of the 28 files are in\n`provenance/input_files.sha256`.",
        "The file `provenance/input_files.sha256` holds the SHA-256 fingerprints of the 30 files, and that of the file\n"
        "`prompt_gq.txt` as it was on 4 December 2026; the owner has changed that file since.")
b = rep(b, "(`docs/MASTER_provenance`,\nversion 11, 29 pages)", "(`docs/MASTER_provenance`,\nversion 11 by its date line, 29 pages; a later line of the same file still says version 10)")
b = rep(b, "Also at the top of the folder,\nand likewise never committed:", "Also at the top of the folder, and not in the repository:")
b = rep(b, "and a folder `download` with the owner's own copies of files that were sent to him (Section 4.10).",
        "and a folder `download` with the owner's own copies of files that were sent to him (Section 4.10). No prompt\nfile, no notebook and no context file was ever committed. Two PDF files of the folder `download` were taken into\nthe commit 7ab2b1e by mistake and removed again by the next commit, 4efec34, 41 seconds later; they are still in\nthe history (Section 13, question 2).")
i = b.index("## 5. The computer, the folder, the repository, the tools, the input files")
b = b[:i] + S["S411"] + "\n" + b[i:]
i, j = cut(b, "**5.3 The space-time M31 and the context of the author.**", "## 6. The state of the repository at the stop")
b = b[:i] + B["S53"] + "\n" + b[j:]
b = rep(b, "31 documents in three forms each, 30 figures in two forms each, the manuscript with its\nfolder of files to upload,",
        "31 documents in three forms each (the manuscript is one of them), 30 figures in two forms each, the folder of the\nfiles of the manuscript to upload,")
b = rep(b, "**6.2 The folders.**\n", "**6.2 The folders,** at the original turnover snapshot ed2888b. The folder `claims/` and, inside\n`provenance/` and `reports/`, the folders `handoff_parts/`, `handoff/` and `audit/` were added after the stop.\n")
b = rep(b, "| top | `HANDOFF` and `TASK_RECORD` (the earlier handoff file and the task record, each as `.md`, `.tex`, `.pdf`), this file and its provenance file, `LICENSE`; and, not in the repository:",
        "| top | `HANDOFF` and `TASK_RECORD` (the earlier handoff file and the task record, each as `.md`, `.tex`, `.pdf`); this file `HANDOFF_GPT_6_2_Sol` and its provenance file; the instructions for the owner on the use of this file, `HANDOFF_GPT_6_2_Sol_INSTRUCTIONS`, with their provenance file and with the text of a first message to the successor (`HANDOFF_GPT_6_2_Sol_FIRST_MESSAGE.txt`); the rule file `NEW HARD RULES` (`.md`, `.tex`, `.pdf`) and its provenance file `NEW_HARD_RULES_provenance`; `LICENSE`; and, not in the repository:")
b = rep(b, "| `code/scripts/` | `run_all.sh`, `build_all.sh`, `build_doc.sh`, `build_manuscript.sh`, `wolfram_run.sh`, `check_wolfram_lock.sh` |",
        "| `code/scripts/` | `run_all.sh`, `build_all.sh`, `build_doc.sh`, `build_manuscript.sh`, `build_rules_file.sh`, `wolfram_run.sh`, `check_wolfram_lock.sh`, `check_turnover.sh`, `rules_fingerprints.sh`, `build_handoff_set.sh` |\n"
        "| `claims/` | the claims ledger `LEDGER.tsv`, the list of the frozen documents `LEGACY.txt`, and the list `RECORDS.txt` of the files that hold the owner's words unchanged (Section 4.11) |")
b = rep(b, "the execution records in `reports/runs/` (one record and one saved output per program), the lists of letters in `reports/symbols/` |",
        "the execution records in `reports/runs/` (one record and one saved output per program), the lists of letters in `reports/symbols/`, the records of this handoff in `reports/handoff/` (the messages of the owner as the programs took them from the record of the session, and the outputs of the checks), and the briefs and reports of the reviewers in `reports/audit/` |")
b = rep(b, "| `provenance/` | the deviation notes D1 to D5, the notes T1 and T2 on runs that exceeded the time limit with their handoff notes, and the fingerprints of the input files |",
        "| `provenance/` | the deviation notes D1 to D5, the notes T1 to T3 on runs that exceeded the time limit with their handoff notes, the fingerprints of the input files, and in `handoff_parts/` the parts of the text of this file |")
b = rep(b, "this file with its provenance file and its programs, the new versions of the two records, and the unfinished\nprogram of Section 6.6; the next commit adds version 2 and the provenance note D5.",
        "this file with its provenance file, its programs and their outputs (the outputs of its checks, the record of the\nowner's messages, the list of its letters), the new versions of the two records, and the unfinished\nprogram of Section 6.6; later commits added version 2 with the provenance note D5, the rule file of Section 1.1\nwith its provenance file, the build gate of Section 4.11, and version 3 before its audit. The commit that contains\nthis version also holds the note T3 with its handoff note (incident 18 of Section 9), the briefs and reports of\nthe reviewers, and the instructions for the owner on the use of this file.")
b = rep(b, "At the stop there were 31; the two records at the top were brought to their present versions\ntogether with this file (their new parts say that the owner stopped the work), and the provenance note D5 was\nadded with version 2 of this file. This file and its provenance file are not in the table.",
        "At the stop there were 31; the two records at the top were brought to their present versions\ntogether with this file (their new parts say that the owner stopped the work); the provenance note D5 was added\nwith version 2 of this file, the provenance file of the rule file after that, and the note T3 with its handoff\nnote with this version. This file, its provenance file, the instructions for the owner on its use with their\nprovenance file, and the rule file are not in the table. The last column says which documents are frozen\n(Section 4.11): those were written before the rules E1 to E6.")
b = rep(b, "as they are now. At the stop there were 31;", "at that snapshot. At the stop there were 31;")
b = rep(b, "The last one added\nversion 1 of this file:", "The last ones added\nthe versions 1 and 2 of this file, the rule file, the build gate, and version 3 of this file before its audit.\nThe original turnover snapshot follows after the last line:")

# ---------------------------------------------------------------- part c (Sections 7 to 9)
i, j = cut(c, "## 7. The model of 5 December, its results, and where it fails the task", "## 8. What is verified, and what is not")
c = c[:i] + S7 + "\n" + c[j:]
i, j = cut(c, "### 8.1 Verified by programs", "### 8.2 What this verification covers, and what it does not")
c = c[:i] + B["S81"] + "\n" + c[j:]
i, j = cut(c, "### 8.3 Not verified: do not quote any of this as a result", "### 8.4 Not done at all")
c = c[:i] + B["S83"] + "\n" + c[j:]
i, j = cut(c, "A verified number is a correct property of the model of 5 December,", "### 8.3 ")
c = c[:i] + ("A number of Section 7 is what a program of the repository printed for the model of 5 December, or for the pairing\n"
             "interaction that was put into it by hand. It is not evidence that the model meets the task. Three parts of the\n"
             "work were made without reference to the potential or to the compact group: the study of Lord's paper with its\n"
             "checks (Section 10), the audit of the symbols of the input files in the MASTER provenance, and the tools that make\n"
             "and check the documents (Section 14). The coupling to gravity (Section 7.5) was derived for the fields of the\n"
             "model of 5 December; for a new model the successor derives it again.\n\n") + c[j:]
c = rep(c, "everything computed again on the licensed kernel, with identical results;", "everything computed again on the licensed kernel (note D1 records the comparison);")
c = rep(c, "Errors of derivation, each found by a program before or soon after a first build: the sign of the contact term that torsion leaves (first taken from memory, wrong); the pair operator printed without the minus sign between the two orders of the spins; the energy variable of a pair of antiparticles with the wrong sign; a factor two from the angle by which the two bilinears turn",
        "Errors of derivation in four places, each found by a program before or soon after a first build: the sign of the contact term that torsion leaves (first taken from memory; the checked form is claim HG-19); a sign in the printed pair operator; the sign of an energy variable of a pair of antiparticles; a factor two in the angle by which two bilinears turn")
c = rep(c, "The sentence that the potential is without influence on the two particles of a pair, written without a computation; false (point 3 of Section 2.2)",
        "The sentence that the potential is without influence on the two particles of a pair, written without a computation; the coupling of claim HG-30 contradicts it (point 3 of Section 2.2)")
c = rep(c, "The sentence that the forces select the pair of the project at low density, written after a comparison of the pairs of spin zero only; false (point 4 of Section 2.2)",
        "The sentence that the forces select the pair of the project at low density, written after a comparison of the pairs of spin zero only; by claim HG-37 the pair of spin one is bound more strongly, with a hard core in the place of the cutoff (point 4 of Section 2.2)")
c = rep(c, "corrected; a check added (K11); the values with two or three decimals in the text were not affected", "corrected; a check added (K11)")
c = rep(c, "The condensate that the forces of the model produce, in any pair channel;", "A condensate computed with the forces of the model, in any pair channel;")
c = rep(c, "the model was kept although its forces do not give the required superfluid",
        "the model was kept although its superfluid rested on an interaction put in by hand and the two-body comparisons with the forces of the model and a hard core (claims HG-37 and HG-39) went against the pair of spin zero")
c = rep(c, "the assistant wrote a number that no program had computed ($-0.07325$; the computed value is $+0.0155133$), and a sentence that claimed a check that had not been made",
        "the assistant wrote a number that no program had computed, and a sentence that claimed a check that had not been made (the computed number is the first one of claim HG-27)")
c = rep(c, "the assistant paused as rule 2 demands;", "the assistant paused as rule B1 demands (in the task as first given: rule 2);")
c = rep(c, "the assistant, on applying rule 8 to the earlier documents", "the assistant, on applying rule C6 to the earlier documents")
c = rep(c, "**What the incidents have in common.**", "After incident 15 the owner made the rules E1 to E6 (messages 14 to 16, Section 1.1); incidents 16 to 18 happened\nunder them.\n\n**What the incidents have in common.**")

# ---------------------------------------------------------------- part d (Sections 10 to 16)
i = d.index("Item [7](ii) of the task tells"); j = d.index("## 11. What the successor can use")
d = d[:i] + B["S10"] + "\n" + d[j:]
i, j = cut(d, "## 12. Directions for a new potential and a new gauge group that were not examined", "## 13. Questions that are open with the owner")
d = d[:i] + B["S12"] + "\n" + d[j:]
d = rep(d, "of the 28 input files in the MASTER provenance;", "of the input files in the MASTER provenance;")
d = rep(d, "the derivations of the coupling to gravity (Section 7.5), which have\nto be made again for a new gauge group;",
        "the derivations of the coupling to gravity (Section 7.5), which were\nmade for the model of 5 December;")
d = rep(d, "the rotations about the third axis of dark isospin that remain after the first breaking |", "the group of the rotations about the third axis of dark isospin |")
d = rep(d, "| $r_{\\rm c}$ | radius of a hard core that stands for the cutoff |", "| $r_{\\rm c}$ | radius of a hard core that the programs of the bound pairs put in the place of the cutoff (assumption HG-43) |")
d = rep(d, "The benchmark\nstrength of the pairing interaction (claim HG-17) and everything that follows from it as a statement about the model.",
        "The strength\n12 of the reduced pairing interaction (claims HG-17 and HG-18) and everything that follows from it as a statement about the model.")
d = rep(d, "output of the program `pair_cutoff` and the two arguments of Section 8.3.", "output of the program `pair_cutoff` and the two ideas of Section 8.3.")
d = rep(d, "A document is written as a Markdown file (ASCII characters only outside mathematics).",
        "A document is written as a Markdown file. Outside mathematics the converter accepts the ASCII characters and a\nshort list of other characters that it knows how to print, and it stops at any other character.")
d = rep(d, "| $\\mathsf k_{\\max}$ | the momentum cutoff of the model; 1 in all numbers |", "| $\\mathsf k_{\\max}$ | the momentum cutoff of the model; the unit of the momenta, masses and energies of this file wherever no other unit is named |")
d = rep(d, "the mixing angle, $\\cos\\theta_\\star=m_{\\rm ds}/m_\\star$ |", "the mixing angle, defined by $\\cos\\theta_\\star=m_{\\rm ds}/m_\\star$ and $\\sin\\theta_\\star=\\upsilon_\\star/m_\\star$, with $m_\\star=\\sqrt{m_{\\rm ds}^2+\\upsilon_\\star^2}$ by definition |")
d = rep(d, "decay constants of the first breaking and of the axial angle; mass of the heavy bosons |", "the numbers that the documents of the stopped model call the decay constants of the first breaking and of the axial angle, and the mass of the heavy bosons (claims HG-14 and HG-24) |")
d = rep(d, "mathematics of a document (rule 8);", "mathematics of a document (rule C6); the build gate of the claims (Section 4.11);")
d = rep(d, "6. The six readings of Section 3.4.", "6. The six readings of Section 3.4.\n7. Whether the way in which the assistant has programmed the rules E1 to E6 (Section 4.11) is the one he intends.")
d = rep(d, "It is not\ndescribed here, and nothing in this file anticipates its results.",
        "It is not\ndescribed here, and nothing in this file anticipates its results. This file describes the repository up to the\n"
        "commit that contains it; the command `git log --oneline` shows what was added after that commit.\n\n"
        "With message 17 the owner ordered that this file be checked and that instructions for its use be written. The\n"
        "instructions are the file `HANDOFF_GPT_6_2_Sol_INSTRUCTIONS` (`.md`, `.tex`, `.pdf`) at the top of the repository.\n"
        "They are written for the owner: they say what he gives to the successor, in which order, and how he can test\n"
        "that the successor has started correctly. The successor does not need them; this file is complete without them.")
d = rep(d, "`code/python/md2tex.py` turns it into LaTeX;", "`code/python/claims_gate.py` tests the claims of the document against the ledger and writes the text in which each\nclaim is followed by its mark (Section 4.11); `code/python/md2tex.py` turns that text into LaTeX;")
d = rep(d, "The script `code/scripts/build_doc.sh` does all three for one document.", "The script `code/scripts/build_doc.sh` does all of this for one document. The documents of the stopped model and its\nmanuscript are frozen and are no longer built (Section 4.11); what Sections 14.2 and 14.3 say about them is kept\nfor the record.")
d = rep(d, "One symbol has one meaning in all files of the project (rule 8); the registry is the MASTER provenance. The symbols\nof Lord's own print are listed at the head of Section 10.\n",
        "One symbol has one meaning in all files of the project (rule C6); the registry is the MASTER provenance. The symbols\nof Lord's own print are listed at the head of Section 10.\n\n<!-- DEFINITIONS -->")
i = d.index("## 16. How this file was made")
d = d[:i].rstrip("\n") + "\n<!-- END DEFINITIONS -->\n\n" + S["S16"]
man = rep(rd("frag_manuscript.md"), "no letter may stand for two things (rule 8).", "no letter may stand for two things (rule C6).")
r8 = rep(rd("frag_rule8.md"), "**14.3 Rule 8 (one symbol, one meaning), as it was applied.**", "**14.3 Rule C6 (one symbol, one meaning), as it was applied.**")
d = rep(d, "@@COMMANDS@@", rd("frag_commands.md").rstrip("\n") + "\n")
d = rep(d, "@@MANUSCRIPT@@", man.rstrip("\n") + "\n")
d = rep(d, "@@RULE8@@", r8.rstrip("\n") + "\n")
d = rep(d, "@@QUIRKS@@", rd("frag_quirks.md").rstrip("\n") + "\n")

# ---------------------------------------------------------------- the records: task, messages, tables
ms = json.load(open(data / "owner_messages.json", encoding="utf-8"))
chat = json.load(open(data / "owner_chat_messages.json", encoding="utf-8"))
greek = "\u03b6\u03b5\u1fe6\u03b3\u03bf\u03c2"
task = ms[0]["text"].replace("\u00d7", "x").replace(greek, "[the word in Greek letters]").replace("\u2013", "-")
def quote(start, end):
    i = task.index(start); j = task.index(end, i) + len(end)
    return FENCE + "\n" + task[i:j] + "\n" + FENCE
a = rep(a, "@@Q_CHANGE@@", quote("You must analyze\nall possible viable identifications", "and/or new gauge group cg \\rtimes ncg."))
a = rep(a, "@@Q_PAIRING@@", quote("Moreover, \nThe new gauge boson  MUST mediate pairing", 'the "superfluid solution".'))
a = rep(a, "@@Q_RECURSE@@", quote("You must recursively change the potential for the spinor field", 'which will affect the existence of a "superfluid solution" .'))
b = rep(b, "@@TASK@@", FENCE + "\n" + task.rstrip("\n") + "\n" + FENCE)

later, seen = [], {}
for m in ms[1:]:
    t = m["text"].rstrip("\n"); prev = seen.get(t)
    if prev is not None and prev["where"] != m["where"] and prev["sent"][:16] == m["sent"][:16]:
        prev["both"] = m; continue
    later.append(m); seen[t] = m
rules15 = [m for m in later if m["text"].startswith("summary (includes your 6 new rules)")]
assert len(rules15) == 1
RB = rules15[0]["text"][rules15[0]["text"].index("## HARD RULES"):].rstrip("\n")
MARKLINE = "[here the text of the HARD RULES 0 to 16 follows, exactly as in message 15 from its second line to its last line]"
def day(s): return "4 December 2026" if s.startswith("2026-12-04") else "5 December 2026"
def ascii_ok(t, what):
    assert all(ord(ch) < 128 and ch != "\t" for ch in t), what
    assert all(ln.strip() != FENCE for ln in t.split("\n")), what
res = []
for k, m in enumerate(later, 1):
    t = m["text"].rstrip("\n"); ascii_ok(t, m["sent"])
    if "both" in m:
        o = m["both"]
        place = (f"written in the thread and shown in the project chat ({o['sent'][11:19]} UTC there)" if m["where"] == "thread"
                 else f"written in the project chat and in the thread ({o['sent'][11:19]} UTC there)")
    else:
        place = "written in the " + m["where"]
    res.append(f"**Message {k}: {day(m['sent'])}, {m['sent'][11:19]} UTC, {place}.**\n\n{FENCE}\n{t}\n{FENCE}\n")
b = rep(b, "@@MESSAGES@@", "\n".join(res).rstrip("\n"))
passed_on = {m["id"] for m in ms if m["where"] == "project chat"}
in_thread = {m["text"].rstrip("\n") for m in ms if m["where"] == "thread"}
extra = [m for m in chat if not m.get("shortened") and m["id"] not in passed_on and m["text"].rstrip("\n") not in in_thread]
res = []
for letter, m in zip("ABCDEFGHIJKLMNOP", extra):
    t = m["text"].rstrip("\n"); ascii_ok(t, m["sent"])
    if RB in t and t != RB:
        t = t.replace(RB, MARKLINE)          # the list of the rules 0 to 16 is printed once, in message 15
    res.append(f"**Chat message {letter}: {day(m['sent'])}, {m['sent'][11:19]} UTC.**\n\n{FENCE}\n{t}\n{FENCE}\n")
b = rep(b, "@@CHAT@@", "\n".join(res).rstrip("\n"))
assert len(extra) == 8, "the text of Section 3.2 says that eight chat messages were not passed on"
b = rep(b, "@@CHATREAD@@", (data / "chat_last_read.txt").read_text(encoding="utf-8").strip()[11:16])
print("messages that reached the assistant:", len(later), "; chat messages not passed on:", len(extra))

rows = list(csv.DictReader(turnover_file("reports/runs/RUNS.tsv").decode().splitlines(), delimiter="\t"))
lines = ["| # | name of the execution record | language | program | seconds |", "|:--|:--|:--|:--|:--|"]
for i, r in enumerate(rows, 1):
    mm = re.search(r"(code/wolfram/\S+\.wls|code/python/\S+\.py|code/rust/\w+)", r["command"])
    lines.append(f"| {i} | `{r['name']}` | {r['language']} | `{mm.group(1)}` | {r['seconds']} |")
prog = "\n".join(lines) + "\n\nThe commands have three forms: `code/scripts/wolfram_run.sh FILE.wls` for a Wolfram program; `timeout -k 10 360 python3\nFILE.py` for a Python program; and, inside the folder of a Rust crate, `timeout -k 10 360 cargo run --release -q`."
b = rep(b, "@@PROGRAMS@@", prog)
files = [f for f in turnover_paths()
         if f.endswith(".md") and not f.startswith("HANDOFF_GPT_6_2_Sol") and f != "NEW HARD RULES.md"]
frozen = {ln.strip() for ln in turnover_file("claims/LEGACY.txt").decode().splitlines() if ln.strip() and not ln.startswith("#")}
lines = ["| file (each exists as `.md`, `.tex` and `.pdf`) | what it is | version | pages | frozen |", "|:--|:--|:--|:--|:--|"]
for f in files:
    txt = turnover_file(f).decode().splitlines()
    title = txt[0].lstrip("# ").strip(); ver = ""
    for ln in txt[:6]:
        mm = re.search(r"version (\d+)", ln)
        if mm: ver = mm.group(1); break
    info = subprocess.check_output(["pdfinfo", "-"], input=turnover_file(f[:-3] + ".pdf")).decode()
    mm = re.search(r"Pages:\s+(\d+)", info); pages = mm.group(1) if mm else ""
    if f == "manuscript/toward_quantum_gravity.md":
        title = "the manuscript \"Toward Quantum Gravity\" (the `.tex` file is the master; the `.md` file is made from it)"; ver = "-"
    title = title.replace("|", "/")
    if len(title) > 150: title = title[:147].rsplit(" ", 1)[0] + " ..."
    lines.append(f"| `{f[:-3]}` | {title} | {ver or '1'} | {pages} | {'yes' if f in frozen else 'no'} |")
b = rep(b, "@@DOCUMENTS@@", "\n".join(lines))
log = subprocess.run(["git", "log", "--reverse", "--date=format-local:%Y-%m-%d %H:%M", "--format=%h  %ad  %s", TURNOVER_SNAPSHOT + "^"],
                     capture_output=True, text=True, check=True, env={"TZ": "UTC", "PATH": "/usr/bin:/bin:/opt/homebrew/bin"}).stdout.rstrip("\n")
ascii_ok(log, "git log")
b = rep(b, "@@COMMITS@@", FENCE + "\n" + log + "\n" + FENCE)
print("documents:", len(files), "commits:", len(log.split("\n")))

d = rep(d, "@@AUDITSUMMARY@@", rd("audit_summary.md").strip("\n"))
text = a.rstrip("\n") + "\n\n" + b.rstrip("\n") + "\n\n" + c.rstrip("\n") + "\n\n" + d.rstrip("\n") + "\n"
left = re.findall(r"@@\w+@@", text)
assert not left, left
for n, ln in enumerate(text.split("\n"), 1):
    bad = [ch for ch in ln if ord(ch) > 127 or ch == "\t"]
    assert not bad, (n, bad, ln[:80])
out.write_text(text, encoding="utf-8")
print("written", out, len(text.split("\n")), "lines")
