#!/usr/bin/env python3
"""
claims_gate_negative.py  --  PROJECT gq: a test of the build gate itself, on the handoff for GPT 6.2 Sol.

WHY THIS PROGRAM EXISTS
    A check that cannot fail proves nothing.  This program gives the build gate (code/python/claims_gate.py)
    copies of the handoff or of the claims ledger, each with one deliberate fault, and prints for each whether the
    gate stopped it.  Every fault must stop the gate.  At the end the original files are put back and the gate is
    run once more on them; it must pass.

THE FAULTS
    1. a number of a claim changed in its last digit;
    2. one word of a claim changed after its ledger row was written;
    3. a sentence with a formula and a number added outside every mark;
    4. a ledger row that cites a check that does not exist;
    5. the ledger row of a claim removed;
    6. a text in code font of a claim changed, so that it stands nowhere in the evidence (test G9);
    7. a claim with a negation added whose row has evidence in one language only (test G6).

USE (from the top folder of the repository)
    python3 code/python/claims_gate_negative.py > reports/handoff/gate_negative_test.out.txt
    It changes HANDOFF_GPT_6_2_Sol.md and claims/LEDGER.tsv for a moment and always puts them back (also when it
    is interrupted by an error).  Python 3.10 or later, standard library only; git must be installed.
"""
import subprocess
from pathlib import Path

doc = Path("HANDOFF_GPT_6_2_Sol.md"); orig = doc.read_text(encoding="utf-8")
led = Path("claims/LEDGER.tsv"); led_orig = led.read_text(encoding="utf-8")
stopped = []


def run(label: str) -> None:
    out = subprocess.run(["python3", "code/python/claims_gate.py", str(doc)], capture_output=True, text=True)
    fails = [ln.strip() for ln in out.stdout.split("\n") if ln.strip().startswith("FAILS")]
    stopped.append(out.returncode != 0)
    print(f"{label}: exit code {out.returncode}; failures: {len(fails)}")
    for f in fails[:2]:
        print("    " + f[:220])


def swap(text: str, a: str, b: str) -> str:
    assert text.count(a) == 1, a
    return text.replace(a, b)


try:
    print("TEST OF THE BUILD GATE on the handoff: one deliberate fault at a time; each must stop the build.")
    doc.write_text(swap(orig, "the critical coupling $20.0395$", "the critical coupling $20.0396$"), encoding="utf-8")
    run("1. a number of a claim changed in its last digit")
    doc.write_text(swap(orig, "gives the factor $+\\tfrac14$ in an isovector", "gives the factor $+\\tfrac14$ in every isovector"), encoding="utf-8")
    run("2. one word of a claim changed after its ledger row was written")
    doc.write_text(swap(orig, "**7.11 A conjecture", "The zeugon binds the pair with the strength $x=0.5$.\n\n**7.11 A conjecture"), encoding="utf-8")
    run("3. a sentence with a formula and a number added outside every mark")
    doc.write_text(orig, encoding="utf-8")
    led.write_text(swap(led_orig, "chk|B1|reports/dark/algebra_wolfram.tsv", "chk|B9|reports/dark/algebra_wolfram.tsv"), encoding="utf-8")
    run("4. a ledger row cites a check that does not exist")
    led.write_text("\n".join(ln for ln in led_orig.split("\n") if not ln.startswith("HG-16\t")), encoding="utf-8")
    run("5. the ledger row of a claim removed")
    led.write_text(led_orig, encoding="utf-8")
    doc.write_text(swap(orig, "`G_pair` of the table of the superfluid.[[/c]]", "`G_pairing` of the table of the superfluid.[[/c]]"), encoding="utf-8")
    run("6. a text in code font of a claim that stands nowhere in its evidence")
    import sys
    sys.path.insert(0, "code/python")
    import claims_gate
    new = swap(orig, "[[c:HG-11]]With this mass matrix both members of the doublet have the mass",
               "[[c:HG-11]]With this mass matrix neither member of the doublet has another mass than")
    doc.write_text(new, encoding="utf-8")
    text11 = " ".join(new.split("[[c:HG-11]]")[1].split("[[/c]]")[0].split())
    row11 = next(ln for ln in led_orig.split("\n") if ln.startswith("HG-11\t")).split("\t")
    led.write_text(led_orig.replace(row11[5], claims_gate.sha16(text11), 1), encoding="utf-8")
    run("7. a claim with a negation whose row has evidence in one language only")
finally:
    doc.write_text(orig, encoding="utf-8")
    led.write_text(led_orig, encoding="utf-8")
out = subprocess.run(["python3", "code/python/claims_gate.py", str(doc)], capture_output=True, text=True)
print("after the test, with the files restored: " + out.stdout.strip().split("\n")[-1])
print("ALL FAULTS STOPPED THE GATE: " + str(all(stopped) and len(stopped) == 7))
