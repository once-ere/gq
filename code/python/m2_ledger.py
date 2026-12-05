#!/usr/bin/env python3
"""
m2_ledger.py  --  PROJECT gq: write the rows of the claims ledger for the document of the second model,
docs/M2_second_model.md.

WHY THIS PROGRAM EXISTS
    Rule E2 of the project demands one ledger (claims/LEDGER.tsv) with a row for every claim.  This program
    holds the evidence of every claim of docs/M2_second_model.md: the checks with the files in which their
    verdicts stand ("chk"), the rows of the result tables from which the numbers of a claim are read ("num"),
    numbers that follow by arithmetic ("ari"), chosen parameters and quoted values ("par"), and references
    with the place where the value stands ("cite").  The text and the fingerprint of each claim are taken
    from the document itself by the gate program (option --rows), so that a row always belongs to the
    sentence as it is printed; the gate then tests every row (code/python/claims_gate.py).
    All evidence stands in the commit given by COMMIT below: the checks were made and committed before the
    sentences were written (rule E6).

USE (from the top folder of the repository)
    python3 code/python/m2_ledger.py
    It replaces the rows of the document in claims/LEDGER.tsv and stops if the document has a claim for which
    no evidence is listed here, or if evidence is listed for a claim that the document does not contain.  It
    also writes reports/model2v2/ledger_rows.txt, the same rows in a form that can be printed and read.
    Python 3.10 or later, standard library only.
PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence model) for Patrick Lee Nash,
    Ph.D., 5 December 2026.
"""
import csv, subprocess, sys
DOC = "docs/M2_second_model.md"
COMMIT = "cd44e83"
W1 = "reports/model2/algebra_wolfram.tsv"; R1 = "reports/model2/algebra_rust.tsv"
W2 = "reports/model2v2/algebra_wolfram.tsv"; WD = "reports/model2v2/dark_wolfram.tsv"
RD = "reports/model2v2/dark_rust.tsv"; PD = "reports/model2v2/dark_python.tsv"
WF = "reports/model2v2/dark_figures_wolfram_stdout.txt"; WFT = "reports/model2v2/dark_figures_wolfram.tsv"
RB = "reports/model2v2/bound_rust_stdout.txt"
def chk(i, f): return f"chk|{i}|{f}"
def num(p, fmt, f, row, col=""): return f"num|{p}|{fmt}|{f}|{row}|{col}"
def par(p, why): return f"par|{p}|{why}"
def cite(r, pg): return f"cite|{r}|{pg}"
def ari(p, fmt, e): return f"ari|{p}|{fmt}|{e}"
CITED_PAR = "a value quoted from the cited abstract"
MS = [par("0.1", "a chosen value of the parameter m_star"), par("0.2", "a chosen value of the parameter m_star"),
      par("0.3", "the benchmark value of m_star, chosen"), par("0.5", "a chosen value of the parameter m_star")]
def brow(F, w, what): return f"B F = {F}, w today {w}: {what}"
E = {}
E["M2-01"] = ("COMPUTED", [chk("MA1", W1)])
E["M2-02"] = ("COMPUTED", [chk("MA4", W1), chk("RA2", R1)])
E["M2-03"] = ("COMPUTED", [chk("MA2", W1), chk("MA9", W1), chk("RA1", R1)])
E["M2-04"] = ("COMPUTED", [chk("MA3", W1), chk("RA1", R1)])
E["M2-05"] = ("COMPUTED", [chk("MA9", W1), chk("RA1", R1)])
E["M2-06"] = ("COMPUTED", [chk("MV1", W2), chk("Q10", PD)])
E["M2-07"] = ("COMPUTED", [chk("MD1", WD), chk("Q10", PD)])
E["M2-08"] = ("COMPUTED", [chk("MD1", WD), chk("Q2", PD)])
E["M2-09"] = ("COMPUTED", [chk("MD3", WD), chk("DK0", RD)])
E["M2-10"] = ("COMPUTED", [chk("DK0", RD)] + MS)
E["M2-11"] = ("COMPUTED", [chk("DK0", RD), num("11.33", "%.2f", RD, "A m_star = 0.3: G_1 = 1/(4 I(m_star))"),
    num("-2.44\\times10^{-4}", "sci2", RD, "A m_star = 0.3: vacuum energy E(m_star, 0), measured from zero order parameters"),
    par("0.3", "the benchmark value of m_star, chosen")])
E["M2-12"] = ("COMPUTED", [chk("MA6", W1), chk("RA3", R1)])
E["M2-13"] = ("COMPUTED", [chk("MD4", WD), chk("Q10", PD)])
E["M2-14"] = ("COMPUTED", [num("0.0662", "%.4f", RD, "A m_star = 0.3: f = m_star sqrt(J(m_star)) (the zeugon mass is M_A = g_A f)"),
    num("9.06", "%.2f", RD, "A m_star = 0.3: largest g_A with M_A < 2 m_star, 2 m_star/f")])
E["M2-15"] = ("ASSUMED", [])
E["M2-16"] = ("COMPUTED", [chk("MD5", WD), chk("Q8", PD)])
E["M2-17"] = ("COMPUTED", [chk("MD5", WD), chk("Q8", PD)])
E["M2-18"] = ("CITED", [cite("Planck Collaboration, Astron. Astrophys. 641, A6 (2020), arXiv:1807.06209", "abstract")] +
    [par(x, CITED_PAR) for x in ("67.4", "0.5", "0.315", "0.007", "0.120", "0.001", "2.99", "0.17")])
E["M2-19"] = ("CITED", [cite("J. J. Bennett and others, J. Cosmol. Astropart. Phys. 04 (2021) 073, arXiv:2012.02726", "abstract"),
    par("3.0440", CITED_PAR), par("0.0002", CITED_PAR)])
E["M2-20"] = ("CITED", [cite("D. J. Fixsen, Astrophys. J. 707, 916 (2009), arXiv:0911.1955", "abstract"),
    par("2.72548", CITED_PAR), par("0.00057", CITED_PAR)])
E["M2-21"] = ("COMPUTED", [num("1.4377\\times10^{-33}", "sci4", PD, "Q6 H_0 (eV)"),
    num("3.678\\times10^{-11}", "sci3", PD, "Q6 critical density rho_crit (eV^4)"),
    num("2.240", "%.3f", PD, "Q6 dark-energy density (1 - 0.315) rho_crit, fourth root (meV)"),
    num("0.2642", "%.4f", PD, "Q6 cold dark matter fraction Omega_cdm = 0.120/0.674^2"),
    num("9.207\\times10^{-5}", "sci3", PD, "Q6 radiation fraction Omega_rad (photons of 2.72548 K and 3.044 neutrino kinds)"),
    par("3.044", "the Standard-Model value of N_eff of the cited abstract, rounded"),
    num("1.2209\\times10^{19}", "sci4", PD, "Q6 Planck mass M_Pl (GeV)"),
    num("2.4353\\times10^{18}", "sci4", PD, "Q6 reduced Planck mass Mbar (GeV)")])
E["M2-22"] = ("COMPUTED", [chk("MD1", WD), chk("MD3", WD), chk("MD4", WD), chk("DK1", RD), chk("Q2", PD)])
E["M2-23"] = ("ASSUMED", [])
E["M2-24"] = ("COMPUTED", [chk("DK1", RD), chk("Q2", PD), chk("MD4", WD)] + MS)
E["M2-25"] = ("COMPUTED", [chk("MD2", WD), chk("Q1", PD)])
E["M2-26"] = ("COMPUTED", [chk("DK2", RD), chk("Q1", PD), chk("MD3", WD),
    par("2\\times10^{-8}", "a bound on the printed deviations, 1.046e-8 (Rust, DK2) and 1.687e-8 (Python, Q1)")] + MS)
E["M2-27"] = ("COMPUTED", [chk("DK3", RD), chk("MD4", WD), chk("Q10", PD), chk("DK2", RD)])
E["M2-28"] = ("ASSUMED", [])
E["M2-29"] = ("COMPUTED", [num("6.03", "%.2f", RD, "A m_star = 0.3: k_max/M_Pl per unit of F = F_Phi/Mbar, 1/((f/2) sqrt(8 pi))"),
    num("0.1659", "%.4f", RD, "B benchmark m_star = 0.3: F at which the cutoff equals the Planck mass, (f/2) sqrt(8 pi)")])
E["M2-30"] = ("COMPUTED", [chk("DK6", RD), chk("Q3", PD), chk("MF1", WF),
    par("2\\times10^{-7}", "a bound on the printed deviations, 1.05e-7 (Python, Q3) and 8.4e-8 (Wolfram, MF1)")])
E["M2-31"] = ("COMPUTED", [chk("DK4", RD), chk("DK5", RD),
    num("0.685", "%.3f", RD, "B check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)"),
    num("3.995", "%.3f", RD, "B check: ratio of successive differences of theta today for N, 2N, 4N steps (4 for a second-order method)")])
def trow(F, Ftxt, kfmt, dprinted, dfmt, v0p, w0p, wap, m5p, m5fmt, fpar):
    items = [num(kfmt, "%.3f", RD, f"B F = {F}: cutoff k_max/M_Pl for m_star = 0.3"),
             num(dprinted, dfmt, RD, brow(F, "-0.82", "delta")), num(v0p, "%.4f", RD, brow(F, "-0.82", "v0")),
             num(w0p, "%.4f", RD, brow(F, "-0.82", "w0_fit")), num(wap, "%.4f", RD, brow(F, "-0.82", "wa_fit")),
             num(m5p, m5fmt, RD, brow(F, "-0.82", "m_5/H0")), chk("DK6", RD)]
    if fpar:
        items.append(par(Ftxt, "a chosen value of F"))
    else:
        items.append(num(Ftxt, "%.4f", RD, "B benchmark m_star = 0.3: F at which the cutoff equals the Planck mass, (f/2) sqrt(8 pi)"))
    return ("COMPUTED", items)
E["M2-32"] = trow("0.050000", "0.05", "0.301", "1.185\\times10^{-7}", "sci3", "0.6952", "-0.9701", "-0.0730", "20.42", "%.2f", True)
E["M2-33"] = trow("0.100000", "0.1", "0.603", "9.485\\times10^{-4}", "sci3", "0.7074", "-0.9419", "-0.1377", "10.30", "%.2f", True)
E["M2-34"] = trow("0.165930", "0.1659", "1.000", "0.02801", "%.5f", "0.7271", "-0.9099", "-0.2022", "6.294", "%.3f", False)
E["M2-35"] = trow("0.340000", "0.34", "2.049", "0.3265", "%.4f", "0.8063", "-0.8618", "-0.2654", "3.235", "%.3f", True)
E["M2-36"] = trow("1.000000", "1", "6.027", "1.461", "%.3f", "1.5529", "-0.8304", "-0.2712", "1.526", "%.3f", True)
E["M2-36"][1].pop()   # F = 1 is an integer; no item needed
E["M2-37"] = ("COMPUTED", [num("0.03413", "%.5f", RD, brow("0.165930", "-0.7", "delta")), num("0.7565", "%.4f", RD, brow("0.165930", "-0.7", "v0")),
    num("-0.8496", "%.4f", RD, brow("0.165930", "-0.7", "w0_fit")), num("-0.3377", "%.4f", RD, brow("0.165930", "-0.7", "wa_fit")),
    par("-0.70", "a chosen present value of w"), chk("DK6", RD)])
PP = "Q6 P: F = 0.165930, w today -0.82: "
E["M2-38"] = ("COMPUTED", [num("3.66\\times10^{18}", "sci2", PD, PP + "dark spinor mass m_star k_max (GeV)"),
    num("8.08\\times10^{17}", "sci2", PD, PP + "zeugon mass for g_A = 1, f k_max (GeV)"),
    num("1.91", "%.2f", PD, PP + "height V_0 = (v0/2) rho_crit, fourth root (meV)"),
    num("9.05\\times10^{-33}", "sci2", PD, PP + "mass of the axial mode m_5 (eV)"),
    num("1.72\\times10^{-120}", "sci2", PD, PP + "G_x in units of 1/k_max^2"),
    num("8.9\\times10^{-3}", "sci1", PD, PP + "chance that a random angle lies within delta of the top, delta/pi"),
    par("-0.82", "a chosen present value of w")])
E["M2-39"] = ("CITED", [cite("DES Collaboration, arXiv:2605.27221 (2026)", "abstract")] +
    [par(x, CITED_PAR) for x in ("-0.84", "0.06", "0.07", "-0.53", "0.33", "0.28", "2.3", "-0.82", "0.05", "-0.63", "0.21", "0.18", "3.0")])
E["M2-40"] = ("COMPUTED", [num("-0.8496", "%.4f", RD, brow("0.165930", "-0.7", "w0_fit")), num("-0.3377", "%.4f", RD, brow("0.165930", "-0.7", "wa_fit")),
    num("-0.9099", "%.4f", RD, brow("0.165930", "-0.82", "w0_fit")), num("-0.2022", "%.4f", RD, brow("0.165930", "-0.82", "wa_fit")),
    ari("0.59", "%.2f", "(0.8496-0.82)/0.05"), ari("1.39", "%.2f", "(0.63-0.3377)/0.21"),
    ari("1.80", "%.2f", "(0.9099-0.82)/0.05"), ari("2.04", "%.2f", "(0.63-0.2022)/0.21"),
    par("-0.70", "a chosen present value of w"), par("-0.82", "a chosen present value of w")])
E["M2-41"] = ("COMPUTED", [chk("Q7", PD)])
E["M2-42"] = ("COMPUTED", [num("1.72\\times10^{-120}", "sci2", PD, PP + "G_x in units of 1/k_max^2"),
    num("11.33", "%.2f", RD, "A m_star = 0.3: G_1 = 1/(4 I(m_star))")])
E["M2-43"] = ("COMPUTED", [num("0.0157", "%.4f", RD, brow("0.165930", "-0.95", "delta")), num("0.0341", "%.4f", RD, brow("0.165930", "-0.7", "delta")),
    num("0.603", "%.3f", RD, "B F = 0.100000: cutoff k_max/M_Pl for m_star = 0.3"),
    num("5.3\\times10^{-4}", "sci1", RD, brow("0.100000", "-0.95", "delta")), num("1.16\\times10^{-3}", "sci2", RD, brow("0.100000", "-0.7", "delta")),
    num("0.301", "%.3f", RD, "B F = 0.050000: cutoff k_max/M_Pl for m_star = 0.3"),
    num("6.6\\times10^{-8}", "sci1", RD, brow("0.050000", "-0.95", "delta")), num("1.46\\times10^{-7}", "sci2", RD, brow("0.050000", "-0.7", "delta")),
    par("-0.95", "a chosen present value of w"), par("-0.70", "a chosen present value of w")])
E["M2-44"] = ("COMPUTED", [chk("MD6", WD)])
PF = "Q6 F: m_5 = "
E["M2-45"] = ("COMPUTED", [num("0.0147", "%.4f", PD, PF + "2e-20 eV: F_Phi theta_i / Mbar for Omega = Omega_cdm"),
    num("0.0886", "%.4f", PD, PF + "2e-20 eV: cutoff for theta_i = 1, k_max / M_Pl"),
    num("0.00747", "%.5f", PD, PF + "3e-19 eV: F_Phi theta_i / Mbar for Omega = Omega_cdm"),
    num("0.0450", "%.4f", PD, PF + "3e-19 eV: cutoff for theta_i = 1, k_max / M_Pl"),
    num("0.00311", "%.5f", PD, PF + "1e-17 eV: F_Phi theta_i / Mbar for Omega = Omega_cdm"),
    num("0.0187", "%.4f", PD, PF + "1e-17 eV: cutoff for theta_i = 1, k_max / M_Pl"),
    par("2\\times10^{-20}", "a chosen mass of the axial mode (the cited bound)"), par("3\\times10^{-19}", "a chosen mass of the axial mode (the cited bound)"),
    chk("MD6", WD)])
E["M2-46"] = ("CITED", [cite("K. K. Rogers and H. V. Peiris, Phys. Rev. Lett. 126, 071302 (2021), arXiv:2007.12705; N. Dalal and A. Kravtsov, arXiv:2203.05750 (2022)", "abstracts"),
    par("2\\times10^{-20}", CITED_PAR), par("3\\times10^{-19}", CITED_PAR)])
E["M2-47"] = ("COMPUTED", [num("1.1\\times10^{-93}", "sci1", PD, PF + "2e-20 eV: G_x in units of 1/k_max^2 (theta_i = 1)"),
    num("9.3\\times10^{-91}", "sci1", PD, PF + "3e-19 eV: G_x in units of 1/k_max^2 (theta_i = 1)"),
    num("6.0\\times10^{-87}", "sci1", PD, PF + "1e-17 eV: G_x in units of 1/k_max^2 (theta_i = 1)")])
E["M2-48"] = ("COMPUTED", [chk("DK0", RD), num("-2.44\\times10^{-4}", "sci2", RD, "A m_star = 0.3: vacuum energy E(m_star, 0), measured from zero order parameters")])
PS = "Q6 dark spinor of "
E["M2-49"] = ("COMPUTED", [num("2.6\\times10^{-7}", "sci1", PD, PS + "3.000e+02 eV at the mean dark-matter density today: Fermi velocity k_F/m"),
    num("5.2\\times10^{-8}", "sci1", PD, PS + "1.000e+03 eV at the mean dark-matter density today: Fermi velocity k_F/m"),
    num("5.2\\times10^{-16}", "sci1", PD, PS + "1.000e+09 eV at the mean dark-matter density today: Fermi velocity k_F/m"),
    num("9.3\\times10^{-41}", "sci1", PD, PS + "3.663e+27 eV at the mean dark-matter density today: Fermi velocity k_F/m"),
    num("3.66\\times10^{18}", "sci2", PD, PP + "dark spinor mass m_star k_max (GeV)"), par("0.3", "a chosen mass, 0.3 keV")])
E["M2-50"] = ("COMPUTED", [chk("Q5", PD), num("22.967", "%.3f", PD, "Q6 Lane-Emden constant C_LE (g = 4): M R^3 = C_LE / (G^3 m^8)"),
    num("0.300", "%.3f", PD, "Q6 smallest dark spinor mass for which a degenerate ball of 1e7 solar masses fits within 300 pc (keV)")])
E["M2-51"] = ("CITED", [cite("J. Alvey and others, Mon. Not. R. Astron. Soc. 501, 1188 (2021), arXiv:2010.03572", "abstract"),
    par("0.18", CITED_PAR), par("0.13", CITED_PAR)])
E["M2-52"] = ("ASSUMED", [])
E["M2-53"] = ("CITED", [cite("P. Agrawal, F.-Y. Cyr-Racine, L. Randall and J. Scholtz, J. Cosmol. Astropart. Phys. 05 (2017) 022, arXiv:1610.04611", "abstract")])
PDIM = "Q6 dimer, form "
E["M2-54"] = ("COMPUTED", [num("6.3\\times10^{-6}", "sci1", PD, PDIM + "B, g_A = 0.25, g_V = 0.5: binding energy / m_star (N = 128)"),
    num("4.9\\times10^{-2}", "sci1", PD, PDIM + "A, g_A = 4, g_V = 2: binding energy / m_star (N = 128)"),
    num("8.3\\times10^{-4}", "sci1", PD, PDIM + "A, g_A = 4, g_V = 0: binding energy / m_star (N = 128)"),
    par("0.3", "the benchmark value of m_star, chosen"), par("0.5", "a chosen value of the coupling g_V"),
    chk("C7", RB), chk("C4", RB)])
E["M2-55"] = ("COMPUTED", [num("3.36", "%.2f", PD, "Q6 illustrative small galaxy: mean density (GeV/cm^3)"),
    num("4.0\\times10^{-5}", "sci1", PD, "Q6 illustrative small galaxy: velocity sqrt(G M/R) (units of c)"),
    num("563", "%.0f", PD, "Q6 largest dimer mass for which a gas of dimers there is degenerate, (rho (2 pi/v)^3)^(1/4) (eV)")])
E["M2-56"] = ("COMPUTED", [chk("Q4", PD), num("0.2717", "%.4f", PD, "Q4 g = 4: largest mass of a dark ball, units M_Pl^3/m^2"),
    num("2.374", "%.3f", PD, "Q4 g = 4: its radius, units M_Pl/m^2"), num("0.3843", "%.4f", PD, "Q4 g = 2: largest mass, units M_Pl^3/m^2")])
E["M2-57"] = ("COMPUTED", [num("4.93", "%.2f", PD, "Q6 dark ball, k_max = 1.0e+00 GeV: largest mass (solar masses)"),
    num("2.4\\times10^{-11}", "sci1", PD, "Q6 dark ball, k_max = 4.5e+05 GeV: largest mass (solar masses)"),
    num("2.4\\times10^{-17}", "sci1", PD, "Q6 dark ball, k_max = 4.5e+08 GeV: largest mass (solar masses)"),
    num("7.0\\times10^{5}", "sci1", WFT, "map: lowest cutoff with all dark balls below 1e-11 solar masses (GeV)"),
    par("0.3", "the benchmark ratio m_star/k_max, chosen"), par("4.5\\times10^{5}", "a chosen cutoff"), par("4.5\\times10^{8}", "a chosen cutoff")])
E["M2-58"] = ("CITED", [cite("H. Niikura and others, Nature Astronomy 3, 524 (2019), arXiv:1701.02151", "abstract")])
E["M2-59"] = ("COMPUTED", [num("9.06", "%.2f", RD, "A m_star = 0.3: largest g_A with M_A < 2 m_star, 2 m_star/f"), chk("MD4", WD)])
E["M2-60"] = ("COMPUTED", [chk("MD7", WD), num("4.403", "%.3f", PD, "Q6 DeltaNeff per xi^4: massless vector boson of U(1)_V (two states)")])
E["M2-61"] = ("COMPUTED", [num("0.286", "%.3f", PD, "Q6 DeltaNeff allowed at two standard deviations, 2.99 + 2(0.17) - 3.044"),
    num("0.505", "%.3f", PD, "Q6 largest xi = T_dark/T_photon, vector boson alone"),
    num("0.456", "%.3f", PD, "Q6 largest xi, vector boson and a thermal population of the axial mode (one state)")])
E["M2-62"] = ("CITED", [cite("M. Garny, M. Sandora and M. S. Sloth, Phys. Rev. Lett. 116, 101302 (2016), arXiv:1511.03278", "abstract")])
E["M2-63"] = ("COMPUTED", [chk("Q9", PD), par("-0.95", "the criterion of check Q9, fixed before its first run")])

out_rows = subprocess.run([sys.executable, "code/python/claims_gate.py", DOC, "--rows"], capture_output=True, text=True).stdout
rows = [line.split("\t") for line in out_rows.split("\n") if line.strip()]
head, body_rows = rows[0], rows[1:]
out = []
for r in body_rows:
    cid = r[0]
    if cid not in E:
        sys.exit(f"m2_ledger: no evidence listed for the claim {cid}")
    st, ev = E[cid]
    r[2] = st
    r[3] = " ;; ".join(ev)
    r[4] = COMMIT if any(e.startswith(("chk|", "num|")) for e in ev) else ""
    out.append(r)
extra = set(E) - {r[0] for r in body_rows}
if extra:
    sys.exit(f"m2_ledger: evidence listed for claims that the document does not contain: {sorted(extra)}")
led = [line.split("\t") for line in open("claims/LEDGER.tsv").read().split("\n") if line.strip()]
keep = [r for r in led if not (len(r) > 1 and r[1] == DOC)]
with open("claims/LEDGER.tsv", "w") as fh:
    for r in keep + out:
        fh.write("\t".join(r) + "\n")
with open("reports/model2v2/ledger_rows.txt", "w") as fh:
    fh.write("The rows of the claims ledger for " + DOC + " (written by code/python/m2_ledger.py).\n")
    fh.write("Each row: claim, status, evidence (items separated by ' ;; '), commit of the evidence.\n\n")
    for r in out:
        fh.write(f"{r[0]}  {r[2]}  commit {r[4] or '-'}\n")
        for item in (r[3].split(" ;; ") if r[3] else ["(assumption: no evidence item)"]):
            fh.write("    " + item + "\n")
        fh.write("\n")
print(f"m2_ledger: {len(out)} rows written for {DOC}; printable rows in reports/model2v2/ledger_rows.txt")
