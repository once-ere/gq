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
    Three rules of this file, made after the first reading by separate reviewers (5 December 2026):
    a number is cited with the row of every result table that holds it, so that the languages of the
    evidence can be seen; a check that only reports that all checks of a program pass is not cited,
    because it does not say what it tests; and a number keeps the sign that the table holds.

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
TW = "reports/gravity/torsion_wolfram.tsv"
EW = "reports/manuscript/algebra_wolfram.tsv"; ER = "reports/manuscript/algebra_rust.tsv"
L1 = "reports/lord/checks_part1_wolfram.tsv"; L2 = "reports/lord/checks_part2_wolfram.tsv"; LR = "reports/lord/checks_rust.tsv"; LD = "reports/lord/dictionary_wolfram.tsv"
FB = "reports/dark/first_breaking_rust.tsv"; FBP = "reports/dark/first_breaking_python.tsv"
SF = "reports/superfluid/results_rust.tsv"; SFP = "reports/superfluid/results_python.tsv"; SFW = "reports/superfluid/results_wolfram.tsv"
REC = "reports/superfluid/recursion_rust.tsv"
GR = "reports/gravity/results_rust.tsv"; GRP = "reports/gravity/results_python.tsv"; GRW = "reports/gravity/results_wolfram.tsv"
DE = "reports/darkenergy/results_rust.tsv"; DEP = "reports/darkenergy/results_python.tsv"; DEW = "reports/darkenergy/results_wolfram.tsv"
MO = "reports/modes/results_rust.tsv"; MOP = "reports/modes/results_python.tsv"; ZG = "reports/modes/zeugon_rust.tsv"
FR = "reports/pair/forces_rust.tsv"; FRP = "reports/pair/forces_python.tsv"; S1 = "reports/pair/spin1_forces_rust.tsv"
BR = "reports/pair/bound_rust.tsv"; BRP = "reports/pair/bound_python.tsv"
def run(n): return f"reports/runs/{n}.out.txt"
def chk(i, f, v=None): return f"chk|{i}|{f}" + (f"|{v}" if v else "")
def num(p, fmt, f, row, col=""): return f"num|{p}|{fmt}|{f}|{row.replace('|', '{bar}')}|{col}"
def nums(p, fmt, *places):
    """the same printed number from several tables: (file, row) or (file, row, column)"""
    return [num(p, fmt, *pl) for pl in places]
def par(p, why): return f"par|{p}|{why}"
FAILS = "FAILS as printed; holds after correction"
EQ = ": radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)"
NEAR = "g_I = 0.5: at %s times the radius of the Rust program at which 3P0 and 3S1-3D1 are bound equally: E_b/E_Ry of 3P0 minus that of 3S1-3D1"
VHS = "ground state: V_HS(Delta_0) (condensation energy density)"
CONTEXT = "the author's context, input file context_M31.pdf (34 pages)"
E = {
 "HG-01": ("COMPUTED", [chk("E3", EW), chk("E2", EW), chk("E3", ER), chk("E2", ER)]),
 "HG-02": ("CITED", [f"cite|{CONTEXT}, Definition 7.1 and Theorem 7.2|13 and 14"]),
 "HG-03": ("CITED", [f"cite|{CONTEXT}, Definitions 6.1 and 6.4|10 and 11"]),
 "HG-10": ("COMPUTED", [chk("X1", AW), chk("E11", EW), chk("E11", ER)]),
 "HG-11": ("COMPUTED", [chk("B1", AW)]),
 "HG-13": ("COMPUTED", nums("0.05", "%.2f", (FB, "m_ds"), (FBP, "m_ds"))
                       + nums("30", "%.0f", (FB, "G_P (broken benchmark)"), (FBP, "G_P (broken benchmark)"))
                       + nums("20.0395", "%.4f", (FB, "G_crit(m_ds)"), (FBP, "G_crit(m_ds) from the formula"))
                       + nums("0.4254171", "%.7f", (FB, "upsilon_star"), (FBP, "upsilon_star (minimum of V)"))
                       + nums("0.4283453", "%.7f", (FB, "m_star = sqrt(m_ds^2+upsilon_star^2)"), (FBP, "m_star"))
                       + nums("-5.834\\times10^{-4}", "sci3", (FB, "V(upsilon_star) - V(0)"), (FBP, "V(upsilon_star) - V(0)"))),
 "HG-14": ("COMPUTED", nums("0.0688227", "%.7f", (FB, "f(m_star)"), (FBP, "f(m_star)"))
                       + nums("0.0683523", "%.7f", (FB, "m_Y / g_I = (upsilon_star/m_star) f"), (FBP, "m_Y / g_I"))),
 "HG-15": ("COMPUTED", [chk("P2", AW), chk("P4", AW)]),
 "HG-16": ("COMPUTED", [chk("P3", AW), chk("E10", EW), chk("E10", ER)]),
 "HG-17": ("COMPUTED", nums("0.6", "%.1f", (SF, "mu_N")) + nums("12", "%.0f", (SF, "G_pair"))
                       + nums("0.0943713", "%.7f", (SF, "Delta_0 (HS, gap equation)"), (SF, "Delta_0 (CJT, minimum of the variational energy)"),
                              (SF, "Delta_0 (KS, self-consistent iteration at fixed density)"), (SFP, "Delta_0 (minimum of V_HS)"),
                              (SFW, "Delta_0 (gap equation)"), (SFW, "Delta_0 (minimum of V_CJT)"))
                       + nums("0.1887427", "%.7f", (SF, "first excited state (one broken pair): 2 min_k E_-"), (SFP, "first excited state 2 Delta_0"),
                              (SFW, "first excited state 2 Delta_0"))
                       + nums("-1.1537\\times10^{-4}", "sci4", (SF, VHS), (SFP, "V_HS(Delta_0)"), (SFW, "V_HS(Delta_0)"))
                       + nums("0.0070384", "%.7f", (SF, "density n_N in the superfluid"), (SFP, "density n_N"), (SFW, "density n_N"))
                       + nums("0.4074", "%.4f", (SF, "c_s"), (SFP, "c_s"))),
 "HG-18": ("COMPUTED", [num("0.5", "%.1f", REC, "0.5", "G_pair")]
                       + [num("0", "%.0f", REC, g, "all_three_above_1e-4") for g in ("0.5", "2")]
                       + [num("1", "%.0f", REC, g, "all_three_above_1e-4") for g in ("4", "6", "8", "10", "12")]),
 "HG-19": ("COMPUTED", [chk("T4", TW), chk("T5", TW)]),
 "HG-20": ("COMPUTED", nums("1.2407", "%.4f", (GR, "maximum mass, paired: M_max"), (GRP, "maximum mass, paired: M_max"), (GRW, "maximum mass, paired: M_max"))
                       + nums("0.5301", "%.4f", (GR, "maximum mass, paired: central mu_c"), (GRP, "maximum mass, paired: central mu_c"),
                              (GRW, "maximum mass, paired: central mu_c"))
                       + nums("1.4809", "%.4f", (GR, "maximum mass, unpaired: M_max"))),
 "HG-21": ("COMPUTED", nums("-5.834\\times10^{-4}", "sci3", (FB, "V(upsilon_star) - V(0)"), (FBP, "V(upsilon_star) - V(0)"))
                       + nums("-1.154\\times10^{-4}", "sci3", (SF, VHS), (SFP, "V_HS(Delta_0)"))),
 "HG-23": ("COMPUTED", [chk("A8", XW)]),
 "HG-24": ("COMPUTED", nums("0.034411", "%.6f", (DE, "I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha"),
                            (DEP, "I. decay constant f_A"), (DEW, "I. decay constant f_A"))),
 "HG-27": ("COMPUTED", [num("0.0155133", "%.7f", MO, "I. coefficient 2 Delta_0 X(0) of the term that couples amplitude and phase"),
                        num("0.082193", "%.6f", MO, "I. X(0) = Sum W xi/(4 E^3) (with its sign)")]),
 "HG-28": ("COMPUTED", [num("9.79", "%.2f", MO, "III. largest G_zeugon for any g_I (limit of very strong coupling): 1/(2 dn/dmu)"),
                        num("0.714", "%.3f", MO, "III. g_I = 1: G_zeugon"), num("4\\times10^{-24}", "sci0", ZG, "1", "gap")]
                       + nums("3.1327", "%.4f", (MO, "III. g_I = 3: G_zeugon"), (MOP, "III. g_I = 3: G_zeugon with the angular average done numerically"))),
 "HG-29": ("COMPUTED", [chk("F1", PW), chk("B3", AW), chk("B3b", AW)]),
 "HG-30": ("COMPUTED", [chk("F3", PW), chk("F4", PW), chk("N2", run("pair_forces_rust")), chk("N3", run("pair_forces_rust")),
                        chk("Q1", run("pair_forces_python")), chk("Q2", run("pair_forces_python"))]),
 "HG-31": ("COMPUTED", nums("30", "%.0f", (FR, "G_P")) + nums("0.6", "%.1f", (FR, "mu_N (benchmark)"))
                       + nums("14.7956", "%.4f", (FR, "V_ds, pair of the project, coupling for slow particles: G_P s^2/2"),
                            (FR, "V_ds, pair of like members, coupling for slow particles"),
                            (FRP, "V_ds, pair of the project, coupling for slow particles (|k| = |q| = 0.0001)"),
                            (FRP, "V_ds, pair of like members, coupling for slow particles (|k| = |q| = 0.0001)"))
                       + nums("3.8633", "%.4f", (FR, "V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)"),
                              (FRP, "V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)"),
                              (FR, "the same from explicit states, pair of the project (q perpendicular to k): -M/2"))
                       + nums("11.1181", "%.4f", (FR, "V_ds, pair of like members, coupling at the Fermi surface"),
                              (FRP, "V_ds, pair of like members, coupling at the Fermi surface"))
                       + nums("7.2548", "%.4f", (FR, "V_ds at the Fermi surface: like members minus pair of the project"),
                              (FRP, "V_ds at the Fermi surface: like members minus pair of the project"))
                       + nums("-7.1692", "%.4f", (FR, "V_ds, pair of the project, at the Fermi surface, forward (q = k)"))
                       + nums("14.8958", "%.4f", (FR, "V_ds, pair of the project, at the Fermi surface, backward (q = -k)"))),
 "HG-32": ("COMPUTED", [chk("F7", PW), chk("W6", SW), chk("U7", BW), chk("W3", SW),
                        num("3.9727", "%.4f", FR, "heavy bosons, slow particles: strength of their Yukawa repulsion in units of the zeugon attraction, 2(1+s^2)"),
                        num("105.56", "%.2f", FR, "heavy bosons, slow particles: contact term g_I^2 s^2/(2 m_Y^2) = 1/(2 f^2)"),
                        num("-29.59", "%.2f", S1, "contact term of V_ds in all four spin states, -G_P s^2")]),
 "HG-33": ("COMPUTED", [chk("P3", AW), chk("F5", PW), chk("Q4", run("pair_forces_python"))]),
 "HG-34": ("COMPUTED", [chk("W3", SW), chk("W4", SW), chk("J2", run("pair_spin1_python")), chk("H2", run("pair_spin1_rust"))]),
 "HG-35": ("COMPUTED", [chk("U8", BW), chk("W6", SW),
                        num("1.2879", "%.4f", S1, "spin one: central Yukawa term of the heavy bosons in units of the zeugon attraction, (4/3) s^2 - 2 c^2"),
                        num("35.19", "%.2f", S1, "spin one: contact term of the heavy bosons, 1/(6 f^2)"),
                        num("105.56", "%.2f", S1, "spin zero: contact term of the heavy bosons, 1/(2 f^2)"),
                        num("8.4003", "%.4f", S1, "spin one: coefficient of the tensor force at short distance, 1/(2 f^2)/(4 pi)")]),
 "HG-36": ("COMPUTED", [chk("U8", BW), chk("U7", BW)]),
 "HG-37": ("COMPUTED", [chk("K6", run("pair_bound_rust")), chk("V6", run("pair_bound_python"))]),
 "HG-38": ("COMPUTED", [chk("W11", SW)]),
 "HG-39": ("COMPUTED", [num("1.417", "%.3f", BR, "g_I = 0.5" + EQ),
                        num("0.0729", "%.4f", BRP, NEAR % "0.999999"), num("-0.0727", "%.4f", BRP, NEAR % "1.000001"),
                        par("0.999999", "a factor that stands in the name of a row of the table"),
                        num("0.9226", "%.4f", BR, "g_I = 1, hard core 1/k_max: spin zero: E_b/E_Ry"),
                        num("1.3356", "%.4f", BR, "g_I = 1, hard core 1/k_max: spin one with the tensor force: E_b/E_Ry")]
                       + nums("15152.2", "%.1f", (BR, "g_I = 1, hard core 1/k_max: state 3P0: E_b/E_Ry"), (BRP, "g_I = 1, hard core 1/k_max: state 3P0: E_b/E_Ry"))
                       + [num("1.50", "%.2f", BR, "g_I = 1, hard core 1/k_max: state 3P0: E_b divided by m_star"),
                          num("0.105", "%.3f", BR, "g_I = 1, hard core 1.3/k_max: state 3P0: E_b divided by m_star"),
                          par("0.5", "a gauge coupling of the tables, chosen by the assistant"),
                          par("1.000001", "a factor that stands in the name of a row of the table"),
                          par("1.3", "a radius of the hard core that stands in the name of a row of the table")]),
 "HG-41": ("COMPUTED", [chk("J4", run("pair_spin1_python"))]),
 "HG-45": ("COMPUTED", [chk("U9", BW)]),
 "HG-42": ("COMPUTED", [chk("E10", EW), chk("E10", ER)]),
 "HG-43": ("ASSUMED", []),
 "HG-44": ("COMPUTED", [num("9.79", "%.2f", MO, "III. largest G_zeugon for any g_I (limit of very strong coupling): 1/(2 dn/dmu)"), num("12", "%.0f", SF, "G_pair")]),
 "HG-49": ("CITED", ["cite|E. A. Lord, Proc. Camb. Phil. Soc. 69, 423 (1971)|433 and 434"]),
 "HG-50": ("COMPUTED", [chk("D5", LD)]),
 "HG-51": ("COMPUTED", [chk("D2", LD), chk("D3", LD), chk("D7", LD)]),
 "HG-52": ("COMPUTED", [chk("C0", GW)]),
 "HG-53": ("COMPUTED", [chk("S4-6", L1, FAILS), chk("R4", LR, FAILS)]),
 "HG-54": ("COMPUTED", [chk("S4-16", L1, FAILS), chk("R7", LR, FAILS)]),
 "HG-55": ("COMPUTED", [chk("S4-9", L1, FAILS)]),
 "HG-56": ("COMPUTED", [chk("S4-11", L1, FAILS), chk("R9", LR, FAILS)]),
 "HG-57": ("COMPUTED", [chk("S4-13", L1, FAILS), chk("R11", LR, FAILS)]),
 "HG-58": ("COMPUTED", [chk("S4-23", L2, FAILS)]),
 "HG-59": ("COMPUTED", [chk("S4-31", L2, FAILS), chk("R17", LR, FAILS)]),
 "HG-60": ("COMPUTED", [chk("S4-30", L2, "FAILS as printed; holds after correction (sign)"), chk("R14", LR, FAILS)]),
 "HG-61": ("COMPUTED", [chk("S4-2", L1, "FAILS as stated; holds after restriction"), chk("R1", LR, "FAILS as stated; holds after restriction")]),
 "HG-62": ("COMPUTED", [chk("S4-15", L1, FAILS), chk("R5", LR, FAILS)]),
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
