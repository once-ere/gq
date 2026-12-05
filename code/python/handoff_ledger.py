#!/usr/bin/env python3
"""
handoff_ledger.py  --  PROJECT gq: write the rows of the claims ledger for the handoff to GPT 6.2 Sol.

WHY THIS PROGRAM EXISTS
    Rule E2 of the project demands one ledger with a row for every claim.  The handoff states results of
    the stopped first model; for each of its claims this program holds the evidence: the names of the
    checks with the files in which their verdicts stand, the rows of the result tables from which the
    numbers of the claim are read, or a reference with a page.  The text and the fingerprint of each
    claim are taken from the document itself, by the gate program (option --rows), so that a row always
    belongs to the sentence as it is printed.  The gate then tests every row (code/python/claims_gate.py).
    All evidence of this file stands in the commit c67f7e5, the last commit before the handoff: the
    checks were made and committed before the sentences were written (rule E6).

USE (from the top folder of the repository)
    python3 code/python/handoff_ledger.py HANDOFF_GPT_6_2_Sol.md
    It replaces the rows of that document in claims/LEDGER.tsv and stops if the document has a claim
    for which no evidence is listed here, or if evidence is listed for a claim that the document does
    not contain.  It also writes reports/handoff/ledger_rows.txt, the same rows in a form that can be
    printed and read.  Python 3.10 or later, standard library only.
"""
import csv, subprocess, sys
C = "c67f7e5"
AW = "reports/dark/algebra_wolfram.tsv"; PW = "reports/pair/checks_wolfram.tsv"; SW = "reports/pair/spin1_checks_wolfram.tsv"
BW = "reports/pair/bound_checks_wolfram.tsv"; XW = "reports/darkenergy/axial_wolfram.tsv"; GW = "reports/gravity/coupling_wolfram.tsv"
TW = "reports/gravity/torsion_wolfram.tsv"; LW = "reports/modes/checks_wolfram.tsv"
EW = "reports/manuscript/algebra_wolfram.tsv"; ER = "reports/manuscript/algebra_rust.tsv"
L1 = "reports/lord/checks_part1_wolfram.tsv"; L2 = "reports/lord/checks_part2_wolfram.tsv"; LR = "reports/lord/checks_rust.tsv"; LD = "reports/lord/dictionary_wolfram.tsv"
FB = "reports/dark/first_breaking_rust.tsv"; SF = "reports/superfluid/results_rust.tsv"; GR = "reports/gravity/results_rust.tsv"
DE = "reports/darkenergy/results_rust.tsv"; MO = "reports/modes/results_rust.tsv"; ZG = "reports/modes/zeugon_rust.tsv"
FR = "reports/pair/forces_rust.tsv"; S1 = "reports/pair/spin1_forces_rust.tsv"; BR = "reports/pair/bound_rust.tsv"
def run(n): return f"reports/runs/{n}.out.txt"
def chk(i, f, v=None): return f"chk|{i}|{f}" + (f"|{v}" if v else "")
def num(p, fmt, f, row, col=""): return f"num|{p}|{fmt}|{f}|{row}|{col}"
def par(p, why): return f"par|{p}|{why}"
FAILS = "FAILS as printed; holds after correction"
EQ = ": radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)"
ALLR = lambda n: chk("ALL CHECKS PASS", run(n), "true")
E = {
 "HG-01": ("COMPUTED", [chk("E3", EW), chk("E2", EW), chk("E3", ER), chk("E2", ER)]),
 "HG-10": ("COMPUTED", [chk("X1", AW), chk("C7", GW)]),
 "HG-11": ("COMPUTED", [chk("B1", AW)]),
 "HG-12": ("COMPUTED", [chk("B2", AW)]),
 "HG-13": ("COMPUTED", [par("0.05", "the mass parameter of the benchmark, chosen by the assistant"),
                        num("20.0395", "%.4f", FB, "G_crit(m_ds)"), num("0.425417072572", "%.12f", FB, "upsilon_star"),
                        num("0.428345287865", "%.12f", FB, "m_star = sqrt(m_ds^2+upsilon_star^2)"),
                        num("5.834\\times10^{-4}", "abs:sci3", FB, "V(upsilon_star) - V(0)"),
                        ALLR("dark_breaking_rust"), chk("ALL CHECKS PASS", run("dark_breaking_python"), "True")]),
 "HG-14": ("COMPUTED", [num("0.068822744", "%.9f", FB, "f(m_star)"), num("0.068352264", "%.9f", FB, "m_Y / g_I = (upsilon_star/m_star) f"),
                        ALLR("dark_breaking_rust")]),
 "HG-15": ("COMPUTED", [chk("P2", AW), chk("P4", AW)]),
 "HG-16": ("COMPUTED", [chk("P3", AW)]),
 "HG-17": ("COMPUTED", [par("0.6", "the chemical potential of the benchmark, chosen by the assistant"),
                        num("0.0943713398", "%.10f", SF, "Delta_0 (HS, gap equation)"),
                        num("0.0943713427", "%.10f", SF, "Delta_0 (CJT, minimum of the variational energy)"),
                        num("0.0943713398", "%.10f", SF, "Delta_0 (KS, self-consistent iteration at fixed density)"),
                        num("0.1887426799", "%.10f", SF, "first excited state (one broken pair): 2 min_k E_-"),
                        num("1.1537\\times10^{-4}", "abs:sci4", SF, "ground state: V_HS(Delta_0) (condensation energy density)"),
                        num("0.0070384", "%.7f", SF, "density n_N in the superfluid"), num("0.4074", "%.4f", SF, "c_s"),
                        ALLR("superfluid_rust"), chk("AGREES WITH THE RUST PROGRAM", run("superfluid_python"), "True"),
                        chk("AGREES WITH THE RUST PROGRAM", run("superfluid_wolfram"), "True")]),
 "HG-18": ("COMPUTED", [par("0.5", "the first value of the strength, chosen by the assistant"), ALLR("superfluid_rust")]),
 "HG-19": ("COMPUTED", [chk("T4", TW), chk("T5", TW)]),
 "HG-20": ("COMPUTED", [num("1.2407", "%.4f", GR, "maximum mass, paired: M_max"), num("0.5301", "%.4f", GR, "maximum mass, paired: central mu_c"),
                        num("1.4809", "%.4f", GR, "maximum mass, unpaired: M_max"), chk("AGREES WITH THE RUST PROGRAM", run("gravity_python"), "True")]),
 "HG-21": ("COMPUTED", [num("5.834\\times10^{-4}", "abs:sci3", FB, "V(upsilon_star) - V(0)"),
                        num("1.154\\times10^{-4}", "abs:sci3", SF, "ground state: V_HS(Delta_0) (condensation energy density)"),
                        ALLR("dark_breaking_rust"), ALLR("superfluid_rust")]),
 "HG-23": ("COMPUTED", [chk("A8", XW)]),
 "HG-24": ("COMPUTED", [num("0.034411", "%.6f", DE, "I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha"), chk("A7", XW)]),
 "HG-27": ("COMPUTED", [num("0.0155133", "%.7f", MO, "I. coefficient 2 Delta_0 X(0) of the term that couples amplitude and phase"),
                        num("0.082193", "%.6f", MO, "I. X(0) = Sum W xi/(4 E^3) (with its sign)"), chk("L10", LW), ALLR("modes_rust")]),
 "HG-28": ("COMPUTED", [num("9.79", "%.2f", MO, "III. largest G_zeugon for any g_I (limit of very strong coupling): 1/(2 dn/dmu)"),
                        num("0.714", "%.3f", ZG, "1", "G_zeugon"), num("4\\times10^{-24}", "sci0", ZG, "1", "gap"), chk("L8", LW), ALLR("modes_rust")]),
 "HG-29": ("COMPUTED", [chk("F1", PW), chk("B3", AW), chk("B3b", AW)]),
 "HG-30": ("COMPUTED", [chk("F3", PW), chk("F4", PW), chk("N2", run("pair_forces_rust")), chk("N3", run("pair_forces_rust")),
                        chk("Q1", run("pair_forces_python")), chk("Q2", run("pair_forces_python"))]),
 "HG-31": ("COMPUTED", [num("14.7956", "%.4f", FR, "V_ds, pair of the project, coupling for slow particles: G_P s^2/2"),
                        num("14.7956", "%.4f", FR, "V_ds, pair of like members, coupling for slow particles"),
                        num("3.8633", "%.4f", FR, "V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)"),
                        num("11.1181", "%.4f", FR, "V_ds, pair of like members, coupling at the Fermi surface"), chk("F3", PW), chk("F4", PW)]),
 "HG-32": ("COMPUTED", [chk("F7", PW), chk("U7", BW), chk("W3", SW),
                        num("3.9727", "%.4f", FR, "heavy bosons, slow particles: strength of their Yukawa repulsion in units of the zeugon attraction, 2(1+s^2)"),
                        num("105.56", "%.2f", FR, "heavy bosons, slow particles: contact term g_I^2 s^2/(2 m_Y^2) = 1/(2 f^2)"),
                        num("29.59", "abs:%.2f", S1, "contact term of V_ds in all four spin states, -G_P s^2")]),
 "HG-33": ("COMPUTED", [chk("P3", AW), chk("F5", PW), chk("Q4", run("pair_forces_python"))]),
 "HG-34": ("COMPUTED", [chk("W3", SW), chk("W4", SW), chk("J2", run("pair_spin1_python")), chk("H2", run("pair_spin1_rust"))]),
 "HG-35": ("COMPUTED", [chk("U8", BW), chk("W6", SW),
                        num("1.2879", "%.4f", S1, "spin one: central Yukawa term of the heavy bosons in units of the zeugon attraction, (4/3) s^2 - 2 c^2"),
                        num("3.9727", "%.4f", FR, "heavy bosons, slow particles: strength of their Yukawa repulsion in units of the zeugon attraction, 2(1+s^2)"),
                        num("35.19", "%.2f", S1, "spin one: contact term of the heavy bosons, 1/(6 f^2)"),
                        num("105.56", "%.2f", S1, "spin zero: contact term of the heavy bosons, 1/(2 f^2)"),
                        num("8.4003", "%.4f", S1, "spin one: coefficient of the tensor force at short distance, 1/(2 f^2)/(4 pi)")]),
 "HG-36": ("COMPUTED", [chk("U8", BW)]),
 "HG-37": ("COMPUTED", [chk("K6", run("pair_bound_rust")), chk("V6", run("pair_bound_python"))]),
 "HG-38": ("COMPUTED", [chk("W11", SW)]),
 "HG-39": ("COMPUTED", [num("1.417", "%.3f", BR, "g_I = 0.5" + EQ), num("1.473", "%.3f", BR, "g_I = 4" + EQ),
                        num("0.105", "%.3f", BR, "g_I = 1, hard core 1.3/k_max: state 3P0: E_b divided by m_star"),
                        num("1.50", "%.2f", BR, "g_I = 1, hard core 1/k_max: state 3P0: E_b divided by m_star"),
                        par("0.5", "a gauge coupling of the tables, chosen by the assistant"), par("1.3", "a radius of the hard core, chosen by the assistant"),
                        par("1.0", "a radius of the hard core, chosen by the assistant"),
                        chk("V8", run("pair_bound_python")), chk("V9", run("pair_bound_python")), chk("K10", run("pair_bound_rust"))]),
 "HG-40": ("COMPUTED", [chk("U7", BW), chk("U8", BW), chk("P3", AW)]),
 "HG-41": ("COMPUTED", [chk("J4", run("pair_spin1_python")), chk("W11", SW)]),
 "HG-49": ("CITED", ["cite|E. A. Lord, Proc. Camb. Phil. Soc. 69, 423 (1971)|433 and 434"]),
 "HG-50": ("COMPUTED", [chk("D5", LD)]),
 "HG-51": ("COMPUTED", [chk("D2", LD), chk("D3", LD), chk("D7", LD)]),
 "HG-52": ("COMPUTED", [chk("C0", GW)]),
 "HG-53": ("COMPUTED", [chk("S4-6", L1, FAILS), chk("S4-15", L1, FAILS), chk("R4", LR, FAILS), chk("R5", LR, FAILS)]),
 "HG-54": ("COMPUTED", [chk("S4-16", L1, FAILS), chk("R7", LR, FAILS)]),
 "HG-55": ("COMPUTED", [chk("S4-9", L1, FAILS)]),
 "HG-56": ("COMPUTED", [chk("S4-11", L1, FAILS), chk("R9", LR, FAILS)]),
 "HG-57": ("COMPUTED", [chk("S4-13", L1, FAILS), chk("R11", LR, FAILS)]),
 "HG-58": ("COMPUTED", [chk("S4-23", L2, FAILS)]),
 "HG-59": ("COMPUTED", [chk("S4-31", L2, FAILS), chk("R17", LR, FAILS)]),
 "HG-60": ("COMPUTED", [chk("S4-30", L2, "FAILS as printed; holds after correction (sign)"), chk("R14", LR, FAILS)]),
 "HG-61": ("COMPUTED", [chk("S4-2", L1, "FAILS as stated; holds after restriction"), chk("R1", LR, "FAILS as stated; holds after restriction")]),
}
doc = sys.argv[1]
ledger = "claims/LEDGER.tsv"
cols = ["claim", "document", "status", "evidence", "commit", "sha", "text", "checks_say"]
old = [r for r in csv.DictReader(open(ledger, encoding="utf-8", newline=""), delimiter="\t", quoting=csv.QUOTE_NONE) if r["document"] != doc]
def rows_now():
    out = subprocess.run(["python3", "code/python/claims_gate.py", doc, "--rows"], capture_output=True, text=True, check=True).stdout
    return list(csv.DictReader(out.splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE))
def write(rows):
    with open(ledger, "w", encoding="utf-8", newline="") as f:
        f.write("\t".join(cols) + "\n")
        for r in old + rows:
            f.write("\t".join(r.get(c, "") for c in cols) + "\n")
first = rows_now()
missing = [r["claim"] for r in first if r["claim"] not in E]; unused = [k for k in E if k not in {r["claim"] for r in first}]
assert not missing and not unused, (missing, unused)
rows = [{"claim": r["claim"], "document": doc, "status": E[r["claim"]][0], "evidence": " ;; ".join(E[r["claim"]][1]),
         "commit": C if E[r["claim"]][0] == "COMPUTED" else "", "sha": r["sha"], "text": r["text"], "checks_say": ""} for r in first]
write(rows)
second = {r["claim"]: r for r in rows_now()}          # now with what the checks say
for r in rows:
    r["checks_say"] = second[r["claim"]]["checks_say"]
write(rows)
with open("reports/handoff/ledger_rows.txt", "w", encoding="utf-8") as f:
    f.write(f"The rows of the claims ledger (claims/LEDGER.tsv) for the document {doc}: {len(rows)} claims.\n")
    f.write("Each claim: its name, its status, its text as it stands in the document, its evidence, the commit that\n")
    f.write("holds the evidence, and what each cited check tests in the words of the program that made the check.\n")
    for r in rows:
        f.write("\n" + "-" * 100 + "\n")
        f.write(f"claim    {r['claim']}\nstatus   {r['status']}\ncommit   {r['commit'] or '-'}\ntext     {r['text']}\n")
        for item in r["evidence"].split(" ;; "):
            f.write(f"evidence {item}\n")
        for say in [s for s in r["checks_say"].split(" // ") if s]:
            f.write(f"says     {say}\n")
print("ledger rows written:", len(rows))
