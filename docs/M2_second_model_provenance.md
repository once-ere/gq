# Provenance of the document "The second model of the dark spinor"
Author: Patrick Lee Nash, Ph.D.
Date: 5 December 2026, for version 1 of the document (Parts I and IV)

## 1. What this file is

Rule C5 of the HARD RULES of PROJECT gq demands a provenance file for every document. This is the provenance file
of the document of the second model of the dark spinor (`docs/M2_second_model.md`, with its `.tex` and `.pdf`). It
says where every part of the document comes from, how it was made and checked, which orders of the owner it
answers, what went wrong on the way and how it was corrected, and what was not done. It prints the program that
writes the rows of the claims ledger, the rows themselves, and the script that records the runs of the programs. It
is complete in itself.

**Who is who.** *The owner*, also *the author*: Patrick Lee Nash, Ph.D., who set the task and owns the computer and
the repository. *The assistant*: Claude, the artificial-intelligence system that did the computations and wrote the
document and this file. *A reviewer*: a separate session of an artificial-intelligence system that the assistant
starts for the audit of rule E5; it sees only the files that its brief names. Times are in Coordinated Universal Time
(UTC); the owner's clock is eight hours behind.

## 2. The orders that the document answers

The owner's order of 5 December 2026, 14:09:19 UTC, word for word:

> After the current 'HANDOFF' task is completed, do this:: ... [1] keep the spin-zero superfluid as a stated
> assumption (a requirement; can you understand this?); [2] choose to a new Vds and/or new gauge group cg \rtimes ncg,
> and redo, correctly, the required analysis.

The task (item [3]) says, about the dark matter and the dark energy, in the owner's words: "You must analyze all
possible viable identifications of dark matter and dark energy with any or all of these new fields", and "If no
viable identifications of dark matter and dark energy exist the choose a new Vds and/or new gauge group". The HARD
RULES A to E of the project (file `NEW HARD RULES.md`, in force since 5 December 2026, 15:12 UTC) govern the form:
every statement of physics cites a check (E1), a ledger lists every claim (E2), a build gate stops a document with a
claim that has no ledger row (E3), a statement that denies something needs computations in two languages (E4), a
separate reviewer audits each document (E5), and the program comes before the sentence (E6).

**How the document answers them.** The superfluid of spin-zero pairs is kept as a requirement (the gas pairs in the
spin-zero channel of a member $(+)$ and a member $(-)$; Parts II and III of the document will present those
computations). A new gauge group (${\rm U}(1)_V\times{\rm U}(1)_A$) and a first potential (version 1) were chosen; the
whole analysis was done for version 1; the document (its Section 2.3) explains why version 1 leaves no field that could
be the dark energy; following the task, the potential was changed (version 2) and the analysis was done again. Part IV of the document is the analysis of dark matter and
dark energy for version 2.

## 3. How the document was made, step by step

| step | what | commits |
|:--|:--|:--|
| 1 | algebra of the gauge group and of version 1 of the potential, Wolfram (exact) and Rust | f17947d and earlier |
| 2 | forces and two-body states of version 1, Rust and Python | 500b2fa |
| 3 | pairing in the gas and the three methods for version 1, Rust and Python | 24c63db, 07a08b2 |
| 4 | version 2 of the potential: algebra (Wolfram), two-body states and pairing again (Rust, Python) | 4c7c6c5, 09cb91e |
| 5 | the three methods for version 2 (Rust); a fault of rounding in one check found and corrected | 18badb2 |
| 6 | the light axial mode and its history in the expanding universe (Rust, checks DK0 to DK6) | 01281c5 |
| 7 | the exact algebra of the dark sector (Wolfram, checks MD1 to MD7) | e7afd3a |
| 8 | the independent Python program (checks Q1 to Q10), with the correction of the fit of $w(a)$ | 753e22b, 8817110, cd44e83, 75d72f9 |
| 9 | the third solution of the histories and the six figures (Wolfram, checks MF1, MF2) | ec0708f |
| 10 | the run records of the four programs of Appendix A of the document | c40ee43 |
| 11 | the text of Parts I and IV, the ledger rows, the gate, the `.tex` and the `.pdf` | 2599e50 and this commit |

Every check was run and committed before the sentence that cites it was written (rule E6): the evidence of every
row of the ledger stands in the commit cd44e83, which precedes the text.

## 4. The claims and the ledger

The document has 63 claims: 50 computed, 9 cited and 4 assumed; 15 definitions; and statements marked NOT COMPUTED.
The program `code/python/m2_ledger.py` (printed in Appendix A.1) holds the evidence of every claim and writes the rows
of `claims/LEDGER.tsv`; the gate program `code/python/claims_gate.py` then tests every row: that each claim has
exactly one row, that the cited checks stand as verified in the cited files at the commit of the evidence, that
every number of a claim is the entry of the cited table, that a claim with a negation has evidence in two languages,
and that no formula or number stands outside a claim or a definition. The gate passes for the document. The rows are
printed in Appendix A.2.

**The cited values.** The observational values were read on 5 December 2026 from the abstracts of the works
cited in the document: Planck 2018 (cosmological parameters), Bennett and others (the effective number of neutrino
kinds of the Standard Model), Fixsen (the temperature of the cosmic microwave background), the Dark Energy Survey
2026 (the dark-energy parameters), Alvey and others (the bound on fermionic dark matter), Rogers and Peiris and
Dalal and Kravtsov (the bounds on ultralight dark matter), Agrawal and others (charged dark matter), Garny, Sandora
and Sloth (dark matter related to the Planck scale), and Niikura and others (microlensing). The abstracts were read
by helper sessions of the assistant, which reported the numbers with short quotations; two of the works first
considered (an analysis of the local density of dark matter and a value of a bound on charged dark matter) give no
number in their abstracts, and the document quotes none from them.

## 5. What went wrong, and how it was corrected

Each case is also recorded in the head of the program concerned.

1. **A check of the three methods failed on rounding** (version 2, sets 3 and 4, small gaps). The amplitude
   potential and the condensation formula were summed in forms that lost about eight digits by cancellation. The sums
   were rewritten exactly without cancellation; the check then passed, and version 1 was run again (only the last
   digits of the amplitude potential changed).
2. **Three checks of the Rust program of the dark sector first failed** because their criteria had been set
   without the second-order terms of the potential of the axial mode. The terms were derived, they agreed with the
   computed deviations to four digits, and the checks now test them; one check also asked a search by function
   values for more precision than such a search gives, and now tests the stationarity directly.
3. **The fit of $w(a)$ was of the first order.** Both the Rust and the Python programs weighted each point with the
   step in $a$ to the previous point; the error reached a few ten-thousandths in the fitted $w_a$. The independent
   Python program found it when it extrapolated its fits. Both programs now use the trapezoidal rule with the end
   point interpolated, and extrapolate; they agree to better than one in ten million. The program of the first model
   of the project that the second-model program was built from used the same rule, so the fitted numbers quoted in
   the documents of the first model carry the same error; the first model is superseded.
4. **The dark-ball solver of the Python program was wrong at first**: its step was far too coarse for dilute balls,
   and its search for the largest mass found a secondary maximum. A check of the scaling with the number of modes
   passed nevertheless, because both faults scale in the same way. The solver was corrected and two checks were
   added that would have caught the faults (the dilute limit against the constant of the Lane-Emden polytrope, and the
   maximum against a full scan); the corrected solver reproduces the classic limit of Oppenheimer and Volkoff for two
   modes.
5. **The Wolfram programs at first misread or mis-simplified**: the figure program read numbers of the form
   7.07e-1 as text, and the exact check of the integrals did not identify two equal inverse hyperbolic functions
   without an explicit lemma. Both were corrected; each first run is described in the program.
6. **A statement made to the owner on the way was imprecise.** A progress note in the chat said that in version 2 the
   zeugon alone binds the spin-zero pair of a member $(+)$ and a member $(-)$. The two-body computation shows that,
   without the vector boson, the pair is bound only at the strongest axial coupling; most of the binding comes from
   the vector boson. In the dense gas the zeugon alone does pair the gas in nearly all parameter sets. The document
   states this precisely (Section 8.3 of the document; Part III will present the pairing).

## 6. The reviewers

The original record describes reviewer launches. A later separate read-only audit compared the reader-facing
parts of the main document and this provenance to the main document's claims ledger. It confirmed the
tagged-claim inventory and withheld scientific sign-off on both documents. No assignments under this
provenance's own name appeared in the ledger. The audit findings are retained as a review record, and
the older candidate is kept as an archive rather than used as evidence for the active Sol model.

## 7. How to rebuild

The commands below record the original run, including pre-Section-F steppers, and are historical.
For a document-only rebuild, use `code/scripts/build_doc.sh docs/M2_second_model.md` against the preserved
evidence. For active differential-equation calculations, start `/Applications/WolframScript.app` and
`/Applications/Wolfram.app` through the guarded launcher and use IDA in Wolfram NDSolve. Use the owner's
pure-Rust CVODE or IDA in Rust and Python; RK4 is prohibited.

```
code/scripts/run_one.sh model2v2_dark_rust Rust "cd code/rust/model2_dark && cargo build --release -q && ./target/release/model2_dark"
code/scripts/run_one.sh model2v2_dark_python Python "python3 code/python/model2_dark.py"
code/scripts/run_one.sh model2v2_dark_algebra_wolfram Wolfram "code/scripts/wolfram_run.sh code/wolfram/check_model2v2_dark.wls"
code/scripts/run_one.sh model2v2_dark_figures_wolfram Wolfram "code/scripts/wolfram_run.sh code/wolfram/model2_dark_figures.wls"
python3 code/python/m2_ledger.py
code/scripts/build_doc.sh docs/M2_second_model.md
```

The build script fills the listings of the document from the files, runs the gate, converts to LaTeX and compiles
the PDF.

## 8. Limits

The archived document contains Parts I and IV. Parts II, III and V are outside the scope of this record.
The independent reviewer also found substantive unsupported conclusions beyond the passages marked
NOT COMPUTED. A passing claims gate and the existence of this review are distinct from scientific sign-off.

## Appendix A. Files printed in this provenance

### A.1 The program that writes the ledger rows

<!-- GQ:FILE code/python/m2_ledger.py -->
File `code/python/m2_ledger.py`:

```
lines    218
bytes    18014
sha256   1c9bc24e49898bf5526626ac84163e52228456025e9ded21b7fab4e537c6aa96
```

~~~~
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
~~~~
<!-- GQ:END -->

### A.2 The ledger rows of the document

<!-- GQ:FILE reports/model2v2/ledger_rows.txt -->
File `reports/model2v2/ledger_rows.txt`:

```
lines    381
bytes    21396
sha256   2e41f63fe94ea208ded524fb2b76a1c14269cecbee70271fa762dc7716cdea6f
```

~~~~
The rows of the claims ledger for docs/M2_second_model.md (written by code/python/m2_ledger.py).
Each row: claim, status, evidence (items separated by ' ;; '), commit of the evidence.

M2-01  COMPUTED  commit cd44e83
    chk|MA1|reports/model2/algebra_wolfram.tsv

M2-02  COMPUTED  commit cd44e83
    chk|MA4|reports/model2/algebra_wolfram.tsv
    chk|RA2|reports/model2/algebra_rust.tsv

M2-03  COMPUTED  commit cd44e83
    chk|MA2|reports/model2/algebra_wolfram.tsv
    chk|MA9|reports/model2/algebra_wolfram.tsv
    chk|RA1|reports/model2/algebra_rust.tsv

M2-04  COMPUTED  commit cd44e83
    chk|MA3|reports/model2/algebra_wolfram.tsv
    chk|RA1|reports/model2/algebra_rust.tsv

M2-05  COMPUTED  commit cd44e83
    chk|MA9|reports/model2/algebra_wolfram.tsv
    chk|RA1|reports/model2/algebra_rust.tsv

M2-06  COMPUTED  commit cd44e83
    chk|MV1|reports/model2v2/algebra_wolfram.tsv
    chk|Q10|reports/model2v2/dark_python.tsv

M2-07  COMPUTED  commit cd44e83
    chk|MD1|reports/model2v2/dark_wolfram.tsv
    chk|Q10|reports/model2v2/dark_python.tsv

M2-08  COMPUTED  commit cd44e83
    chk|MD1|reports/model2v2/dark_wolfram.tsv
    chk|Q2|reports/model2v2/dark_python.tsv

M2-09  COMPUTED  commit cd44e83
    chk|MD3|reports/model2v2/dark_wolfram.tsv
    chk|DK0|reports/model2v2/dark_rust.tsv

M2-10  COMPUTED  commit cd44e83
    chk|DK0|reports/model2v2/dark_rust.tsv
    par|0.1|a chosen value of the parameter m_star
    par|0.2|a chosen value of the parameter m_star
    par|0.3|the benchmark value of m_star, chosen
    par|0.5|a chosen value of the parameter m_star

M2-11  COMPUTED  commit cd44e83
    chk|DK0|reports/model2v2/dark_rust.tsv
    num|11.33|%.2f|reports/model2v2/dark_rust.tsv|A m_star = 0.3: G_1 = 1/(4 I(m_star))|
    num|-2.44\times10^{-4}|sci2|reports/model2v2/dark_rust.tsv|A m_star = 0.3: vacuum energy E(m_star, 0), measured from zero order parameters|
    par|0.3|the benchmark value of m_star, chosen

M2-12  COMPUTED  commit cd44e83
    chk|MA6|reports/model2/algebra_wolfram.tsv
    chk|RA3|reports/model2/algebra_rust.tsv

M2-13  COMPUTED  commit cd44e83
    chk|MD4|reports/model2v2/dark_wolfram.tsv
    chk|Q10|reports/model2v2/dark_python.tsv

M2-14  COMPUTED  commit cd44e83
    num|0.0662|%.4f|reports/model2v2/dark_rust.tsv|A m_star = 0.3: f = m_star sqrt(J(m_star)) (the zeugon mass is M_A = g_A f)|
    num|9.06|%.2f|reports/model2v2/dark_rust.tsv|A m_star = 0.3: largest g_A with M_A < 2 m_star, 2 m_star/f|

M2-15  ASSUMED  commit -
    (assumption: no evidence item)

M2-16  COMPUTED  commit cd44e83
    chk|MD5|reports/model2v2/dark_wolfram.tsv
    chk|Q8|reports/model2v2/dark_python.tsv

M2-17  COMPUTED  commit cd44e83
    chk|MD5|reports/model2v2/dark_wolfram.tsv
    chk|Q8|reports/model2v2/dark_python.tsv

M2-18  CITED  commit -
    cite|Planck Collaboration, Astron. Astrophys. 641, A6 (2020), arXiv:1807.06209|abstract
    par|67.4|a value quoted from the cited abstract
    par|0.5|a value quoted from the cited abstract
    par|0.315|a value quoted from the cited abstract
    par|0.007|a value quoted from the cited abstract
    par|0.120|a value quoted from the cited abstract
    par|0.001|a value quoted from the cited abstract
    par|2.99|a value quoted from the cited abstract
    par|0.17|a value quoted from the cited abstract

M2-19  CITED  commit -
    cite|J. J. Bennett and others, J. Cosmol. Astropart. Phys. 04 (2021) 073, arXiv:2012.02726|abstract
    par|3.0440|a value quoted from the cited abstract
    par|0.0002|a value quoted from the cited abstract

M2-20  CITED  commit -
    cite|D. J. Fixsen, Astrophys. J. 707, 916 (2009), arXiv:0911.1955|abstract
    par|2.72548|a value quoted from the cited abstract
    par|0.00057|a value quoted from the cited abstract

M2-21  COMPUTED  commit cd44e83
    num|1.4377\times10^{-33}|sci4|reports/model2v2/dark_python.tsv|Q6 H_0 (eV)|
    num|3.678\times10^{-11}|sci3|reports/model2v2/dark_python.tsv|Q6 critical density rho_crit (eV^4)|
    num|2.240|%.3f|reports/model2v2/dark_python.tsv|Q6 dark-energy density (1 - 0.315) rho_crit, fourth root (meV)|
    num|0.2642|%.4f|reports/model2v2/dark_python.tsv|Q6 cold dark matter fraction Omega_cdm = 0.120/0.674^2|
    num|9.207\times10^{-5}|sci3|reports/model2v2/dark_python.tsv|Q6 radiation fraction Omega_rad (photons of 2.72548 K and 3.044 neutrino kinds)|
    par|3.044|the Standard-Model value of N_eff of the cited abstract, rounded
    num|1.2209\times10^{19}|sci4|reports/model2v2/dark_python.tsv|Q6 Planck mass M_Pl (GeV)|
    num|2.4353\times10^{18}|sci4|reports/model2v2/dark_python.tsv|Q6 reduced Planck mass Mbar (GeV)|

M2-22  COMPUTED  commit cd44e83
    chk|MD1|reports/model2v2/dark_wolfram.tsv
    chk|MD3|reports/model2v2/dark_wolfram.tsv
    chk|MD4|reports/model2v2/dark_wolfram.tsv
    chk|DK1|reports/model2v2/dark_rust.tsv
    chk|Q2|reports/model2v2/dark_python.tsv

M2-24  COMPUTED  commit cd44e83
    chk|DK1|reports/model2v2/dark_rust.tsv
    chk|Q2|reports/model2v2/dark_python.tsv
    chk|MD4|reports/model2v2/dark_wolfram.tsv
    par|0.1|a chosen value of the parameter m_star
    par|0.2|a chosen value of the parameter m_star
    par|0.3|the benchmark value of m_star, chosen
    par|0.5|a chosen value of the parameter m_star

M2-25  COMPUTED  commit cd44e83
    chk|MD2|reports/model2v2/dark_wolfram.tsv
    chk|Q1|reports/model2v2/dark_python.tsv

M2-26  COMPUTED  commit cd44e83
    chk|DK2|reports/model2v2/dark_rust.tsv
    chk|Q1|reports/model2v2/dark_python.tsv
    chk|MD3|reports/model2v2/dark_wolfram.tsv
    par|2\times10^{-8}|a bound on the printed deviations, 1.046e-8 (Rust, DK2) and 1.687e-8 (Python, Q1)
    par|0.1|a chosen value of the parameter m_star
    par|0.2|a chosen value of the parameter m_star
    par|0.3|the benchmark value of m_star, chosen
    par|0.5|a chosen value of the parameter m_star

M2-23  ASSUMED  commit -
    (assumption: no evidence item)

M2-27  COMPUTED  commit cd44e83
    chk|DK3|reports/model2v2/dark_rust.tsv
    chk|MD4|reports/model2v2/dark_wolfram.tsv
    chk|Q10|reports/model2v2/dark_python.tsv
    chk|DK2|reports/model2v2/dark_rust.tsv

M2-28  ASSUMED  commit -
    (assumption: no evidence item)

M2-29  COMPUTED  commit cd44e83
    num|6.03|%.2f|reports/model2v2/dark_rust.tsv|A m_star = 0.3: k_max/M_Pl per unit of F = F_Phi/Mbar, 1/((f/2) sqrt(8 pi))|
    num|0.1659|%.4f|reports/model2v2/dark_rust.tsv|B benchmark m_star = 0.3: F at which the cutoff equals the Planck mass, (f/2) sqrt(8 pi)|

M2-30  COMPUTED  commit cd44e83
    chk|DK6|reports/model2v2/dark_rust.tsv
    chk|Q3|reports/model2v2/dark_python.tsv
    chk|MF1|reports/model2v2/dark_figures_wolfram_stdout.txt
    par|2\times10^{-7}|a bound on the printed deviations, 1.05e-7 (Python, Q3) and 8.4e-8 (Wolfram, MF1)

M2-31  COMPUTED  commit cd44e83
    chk|DK4|reports/model2v2/dark_rust.tsv
    chk|DK5|reports/model2v2/dark_rust.tsv
    num|0.685|%.3f|reports/model2v2/dark_rust.tsv|B check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)|
    num|3.995|%.3f|reports/model2v2/dark_rust.tsv|B check: ratio of successive differences of theta today for N, 2N, 4N steps (4 for a second-order method)|

M2-32  COMPUTED  commit cd44e83
    num|0.301|%.3f|reports/model2v2/dark_rust.tsv|B F = 0.050000: cutoff k_max/M_Pl for m_star = 0.3|
    num|1.185\times10^{-7}|sci3|reports/model2v2/dark_rust.tsv|B F = 0.050000, w today -0.82: delta|
    num|0.6952|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.050000, w today -0.82: v0|
    num|-0.9701|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.050000, w today -0.82: w0_fit|
    num|-0.0730|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.050000, w today -0.82: wa_fit|
    num|20.42|%.2f|reports/model2v2/dark_rust.tsv|B F = 0.050000, w today -0.82: m_5/H0|
    chk|DK6|reports/model2v2/dark_rust.tsv
    par|0.05|a chosen value of F

M2-33  COMPUTED  commit cd44e83
    num|0.603|%.3f|reports/model2v2/dark_rust.tsv|B F = 0.100000: cutoff k_max/M_Pl for m_star = 0.3|
    num|9.485\times10^{-4}|sci3|reports/model2v2/dark_rust.tsv|B F = 0.100000, w today -0.82: delta|
    num|0.7074|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.100000, w today -0.82: v0|
    num|-0.9419|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.100000, w today -0.82: w0_fit|
    num|-0.1377|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.100000, w today -0.82: wa_fit|
    num|10.30|%.2f|reports/model2v2/dark_rust.tsv|B F = 0.100000, w today -0.82: m_5/H0|
    chk|DK6|reports/model2v2/dark_rust.tsv
    par|0.1|a chosen value of F

M2-34  COMPUTED  commit cd44e83
    num|1.000|%.3f|reports/model2v2/dark_rust.tsv|B F = 0.165930: cutoff k_max/M_Pl for m_star = 0.3|
    num|0.02801|%.5f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.82: delta|
    num|0.7271|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.82: v0|
    num|-0.9099|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.82: w0_fit|
    num|-0.2022|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.82: wa_fit|
    num|6.294|%.3f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.82: m_5/H0|
    chk|DK6|reports/model2v2/dark_rust.tsv
    num|0.1659|%.4f|reports/model2v2/dark_rust.tsv|B benchmark m_star = 0.3: F at which the cutoff equals the Planck mass, (f/2) sqrt(8 pi)|

M2-35  COMPUTED  commit cd44e83
    num|2.049|%.3f|reports/model2v2/dark_rust.tsv|B F = 0.340000: cutoff k_max/M_Pl for m_star = 0.3|
    num|0.3265|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.340000, w today -0.82: delta|
    num|0.8063|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.340000, w today -0.82: v0|
    num|-0.8618|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.340000, w today -0.82: w0_fit|
    num|-0.2654|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.340000, w today -0.82: wa_fit|
    num|3.235|%.3f|reports/model2v2/dark_rust.tsv|B F = 0.340000, w today -0.82: m_5/H0|
    chk|DK6|reports/model2v2/dark_rust.tsv
    par|0.34|a chosen value of F

M2-36  COMPUTED  commit cd44e83
    num|6.027|%.3f|reports/model2v2/dark_rust.tsv|B F = 1.000000: cutoff k_max/M_Pl for m_star = 0.3|
    num|1.461|%.3f|reports/model2v2/dark_rust.tsv|B F = 1.000000, w today -0.82: delta|
    num|1.5529|%.4f|reports/model2v2/dark_rust.tsv|B F = 1.000000, w today -0.82: v0|
    num|-0.8304|%.4f|reports/model2v2/dark_rust.tsv|B F = 1.000000, w today -0.82: w0_fit|
    num|-0.2712|%.4f|reports/model2v2/dark_rust.tsv|B F = 1.000000, w today -0.82: wa_fit|
    num|1.526|%.3f|reports/model2v2/dark_rust.tsv|B F = 1.000000, w today -0.82: m_5/H0|
    chk|DK6|reports/model2v2/dark_rust.tsv

M2-37  COMPUTED  commit cd44e83
    num|0.03413|%.5f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.7: delta|
    num|0.7565|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.7: v0|
    num|-0.8496|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.7: w0_fit|
    num|-0.3377|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.7: wa_fit|
    par|-0.70|a chosen present value of w
    chk|DK6|reports/model2v2/dark_rust.tsv

M2-63  COMPUTED  commit cd44e83
    chk|Q9|reports/model2v2/dark_python.tsv
    par|-0.95|the criterion of check Q9, fixed before its first run

M2-38  COMPUTED  commit cd44e83
    num|3.66\times10^{18}|sci2|reports/model2v2/dark_python.tsv|Q6 P: F = 0.165930, w today -0.82: dark spinor mass m_star k_max (GeV)|
    num|8.08\times10^{17}|sci2|reports/model2v2/dark_python.tsv|Q6 P: F = 0.165930, w today -0.82: zeugon mass for g_A = 1, f k_max (GeV)|
    num|1.91|%.2f|reports/model2v2/dark_python.tsv|Q6 P: F = 0.165930, w today -0.82: height V_0 = (v0/2) rho_crit, fourth root (meV)|
    num|9.05\times10^{-33}|sci2|reports/model2v2/dark_python.tsv|Q6 P: F = 0.165930, w today -0.82: mass of the axial mode m_5 (eV)|
    num|1.72\times10^{-120}|sci2|reports/model2v2/dark_python.tsv|Q6 P: F = 0.165930, w today -0.82: G_x in units of 1/k_max^2|
    num|8.9\times10^{-3}|sci1|reports/model2v2/dark_python.tsv|Q6 P: F = 0.165930, w today -0.82: chance that a random angle lies within delta of the top, delta/pi|
    par|-0.82|a chosen present value of w

M2-39  CITED  commit -
    cite|DES Collaboration, arXiv:2605.27221 (2026)|abstract
    par|-0.84|a value quoted from the cited abstract
    par|0.06|a value quoted from the cited abstract
    par|0.07|a value quoted from the cited abstract
    par|-0.53|a value quoted from the cited abstract
    par|0.33|a value quoted from the cited abstract
    par|0.28|a value quoted from the cited abstract
    par|2.3|a value quoted from the cited abstract
    par|-0.82|a value quoted from the cited abstract
    par|0.05|a value quoted from the cited abstract
    par|-0.63|a value quoted from the cited abstract
    par|0.21|a value quoted from the cited abstract
    par|0.18|a value quoted from the cited abstract
    par|3.0|a value quoted from the cited abstract

M2-40  COMPUTED  commit cd44e83
    num|-0.8496|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.7: w0_fit|
    num|-0.3377|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.7: wa_fit|
    num|-0.9099|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.82: w0_fit|
    num|-0.2022|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.82: wa_fit|
    ari|0.59|%.2f|(0.8496-0.82)/0.05
    ari|1.39|%.2f|(0.63-0.3377)/0.21
    ari|1.80|%.2f|(0.9099-0.82)/0.05
    ari|2.04|%.2f|(0.63-0.2022)/0.21
    par|-0.70|a chosen present value of w
    par|-0.82|a chosen present value of w

M2-41  COMPUTED  commit cd44e83
    chk|Q7|reports/model2v2/dark_python.tsv

M2-42  COMPUTED  commit cd44e83
    num|1.72\times10^{-120}|sci2|reports/model2v2/dark_python.tsv|Q6 P: F = 0.165930, w today -0.82: G_x in units of 1/k_max^2|
    num|11.33|%.2f|reports/model2v2/dark_rust.tsv|A m_star = 0.3: G_1 = 1/(4 I(m_star))|

M2-43  COMPUTED  commit cd44e83
    num|0.0157|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.95: delta|
    num|0.0341|%.4f|reports/model2v2/dark_rust.tsv|B F = 0.165930, w today -0.7: delta|
    num|0.603|%.3f|reports/model2v2/dark_rust.tsv|B F = 0.100000: cutoff k_max/M_Pl for m_star = 0.3|
    num|5.3\times10^{-4}|sci1|reports/model2v2/dark_rust.tsv|B F = 0.100000, w today -0.95: delta|
    num|1.16\times10^{-3}|sci2|reports/model2v2/dark_rust.tsv|B F = 0.100000, w today -0.7: delta|
    num|0.301|%.3f|reports/model2v2/dark_rust.tsv|B F = 0.050000: cutoff k_max/M_Pl for m_star = 0.3|
    num|6.6\times10^{-8}|sci1|reports/model2v2/dark_rust.tsv|B F = 0.050000, w today -0.95: delta|
    num|1.46\times10^{-7}|sci2|reports/model2v2/dark_rust.tsv|B F = 0.050000, w today -0.7: delta|
    par|-0.95|a chosen present value of w
    par|-0.70|a chosen present value of w

M2-44  COMPUTED  commit cd44e83
    chk|MD6|reports/model2v2/dark_wolfram.tsv

M2-45  COMPUTED  commit cd44e83
    num|0.0147|%.4f|reports/model2v2/dark_python.tsv|Q6 F: m_5 = 2e-20 eV: F_Phi theta_i / Mbar for Omega = Omega_cdm|
    num|0.0886|%.4f|reports/model2v2/dark_python.tsv|Q6 F: m_5 = 2e-20 eV: cutoff for theta_i = 1, k_max / M_Pl|
    num|0.00747|%.5f|reports/model2v2/dark_python.tsv|Q6 F: m_5 = 3e-19 eV: F_Phi theta_i / Mbar for Omega = Omega_cdm|
    num|0.0450|%.4f|reports/model2v2/dark_python.tsv|Q6 F: m_5 = 3e-19 eV: cutoff for theta_i = 1, k_max / M_Pl|
    num|0.00311|%.5f|reports/model2v2/dark_python.tsv|Q6 F: m_5 = 1e-17 eV: F_Phi theta_i / Mbar for Omega = Omega_cdm|
    num|0.0187|%.4f|reports/model2v2/dark_python.tsv|Q6 F: m_5 = 1e-17 eV: cutoff for theta_i = 1, k_max / M_Pl|
    par|2\times10^{-20}|a chosen mass of the axial mode (the cited bound)
    par|3\times10^{-19}|a chosen mass of the axial mode (the cited bound)
    chk|MD6|reports/model2v2/dark_wolfram.tsv

M2-46  CITED  commit -
    cite|K. K. Rogers and H. V. Peiris, Phys. Rev. Lett. 126, 071302 (2021), arXiv:2007.12705; N. Dalal and A. Kravtsov, arXiv:2203.05750 (2022)|abstracts
    par|2\times10^{-20}|a value quoted from the cited abstract
    par|3\times10^{-19}|a value quoted from the cited abstract

M2-47  COMPUTED  commit cd44e83
    num|1.1\times10^{-93}|sci1|reports/model2v2/dark_python.tsv|Q6 F: m_5 = 2e-20 eV: G_x in units of 1/k_max^2 (theta_i = 1)|
    num|9.3\times10^{-91}|sci1|reports/model2v2/dark_python.tsv|Q6 F: m_5 = 3e-19 eV: G_x in units of 1/k_max^2 (theta_i = 1)|
    num|6.0\times10^{-87}|sci1|reports/model2v2/dark_python.tsv|Q6 F: m_5 = 1e-17 eV: G_x in units of 1/k_max^2 (theta_i = 1)|

M2-48  COMPUTED  commit cd44e83
    chk|DK0|reports/model2v2/dark_rust.tsv
    num|-2.44\times10^{-4}|sci2|reports/model2v2/dark_rust.tsv|A m_star = 0.3: vacuum energy E(m_star, 0), measured from zero order parameters|

M2-49  COMPUTED  commit cd44e83
    num|2.6\times10^{-7}|sci1|reports/model2v2/dark_python.tsv|Q6 dark spinor of 3.000e+02 eV at the mean dark-matter density today: Fermi velocity k_F/m|
    num|5.2\times10^{-8}|sci1|reports/model2v2/dark_python.tsv|Q6 dark spinor of 1.000e+03 eV at the mean dark-matter density today: Fermi velocity k_F/m|
    num|5.2\times10^{-16}|sci1|reports/model2v2/dark_python.tsv|Q6 dark spinor of 1.000e+09 eV at the mean dark-matter density today: Fermi velocity k_F/m|
    num|9.3\times10^{-41}|sci1|reports/model2v2/dark_python.tsv|Q6 dark spinor of 3.663e+27 eV at the mean dark-matter density today: Fermi velocity k_F/m|
    num|3.66\times10^{18}|sci2|reports/model2v2/dark_python.tsv|Q6 P: F = 0.165930, w today -0.82: dark spinor mass m_star k_max (GeV)|
    par|0.3|a chosen mass, 0.3 keV

M2-50  COMPUTED  commit cd44e83
    chk|Q5|reports/model2v2/dark_python.tsv
    num|22.967|%.3f|reports/model2v2/dark_python.tsv|Q6 Lane-Emden constant C_LE (g = 4): M R^3 = C_LE / (G^3 m^8)|
    num|0.300|%.3f|reports/model2v2/dark_python.tsv|Q6 smallest dark spinor mass for which a degenerate ball of 1e7 solar masses fits within 300 pc (keV)|

M2-51  CITED  commit -
    cite|J. Alvey and others, Mon. Not. R. Astron. Soc. 501, 1188 (2021), arXiv:2010.03572|abstract
    par|0.18|a value quoted from the cited abstract
    par|0.13|a value quoted from the cited abstract

M2-52  ASSUMED  commit -
    (assumption: no evidence item)

M2-53  CITED  commit -
    cite|P. Agrawal, F.-Y. Cyr-Racine, L. Randall and J. Scholtz, J. Cosmol. Astropart. Phys. 05 (2017) 022, arXiv:1610.04611|abstract

M2-54  COMPUTED  commit cd44e83
    num|6.3\times10^{-6}|sci1|reports/model2v2/dark_python.tsv|Q6 dimer, form B, g_A = 0.25, g_V = 0.5: binding energy / m_star (N = 128)|
    num|4.9\times10^{-2}|sci1|reports/model2v2/dark_python.tsv|Q6 dimer, form A, g_A = 4, g_V = 2: binding energy / m_star (N = 128)|
    num|8.3\times10^{-4}|sci1|reports/model2v2/dark_python.tsv|Q6 dimer, form A, g_A = 4, g_V = 0: binding energy / m_star (N = 128)|
    par|0.3|the benchmark value of m_star, chosen
    par|0.5|a chosen value of the coupling g_V
    chk|C7|reports/model2v2/bound_rust_stdout.txt
    chk|C4|reports/model2v2/bound_rust_stdout.txt

M2-55  COMPUTED  commit cd44e83
    num|3.36|%.2f|reports/model2v2/dark_python.tsv|Q6 illustrative small galaxy: mean density (GeV/cm^3)|
    num|4.0\times10^{-5}|sci1|reports/model2v2/dark_python.tsv|Q6 illustrative small galaxy: velocity sqrt(G M/R) (units of c)|
    num|563|%.0f|reports/model2v2/dark_python.tsv|Q6 largest dimer mass for which a gas of dimers there is degenerate, (rho (2 pi/v)^3)^(1/4) (eV)|

M2-56  COMPUTED  commit cd44e83
    chk|Q4|reports/model2v2/dark_python.tsv
    num|0.2717|%.4f|reports/model2v2/dark_python.tsv|Q4 g = 4: largest mass of a dark ball, units M_Pl^3/m^2|
    num|2.374|%.3f|reports/model2v2/dark_python.tsv|Q4 g = 4: its radius, units M_Pl/m^2|
    num|0.3843|%.4f|reports/model2v2/dark_python.tsv|Q4 g = 2: largest mass, units M_Pl^3/m^2|

M2-57  COMPUTED  commit cd44e83
    num|4.93|%.2f|reports/model2v2/dark_python.tsv|Q6 dark ball, k_max = 1.0e+00 GeV: largest mass (solar masses)|
    num|2.4\times10^{-11}|sci1|reports/model2v2/dark_python.tsv|Q6 dark ball, k_max = 4.5e+05 GeV: largest mass (solar masses)|
    num|2.4\times10^{-17}|sci1|reports/model2v2/dark_python.tsv|Q6 dark ball, k_max = 4.5e+08 GeV: largest mass (solar masses)|
    num|7.0\times10^{5}|sci1|reports/model2v2/dark_figures_wolfram.tsv|map: lowest cutoff with all dark balls below 1e-11 solar masses (GeV)|
    par|0.3|the benchmark ratio m_star/k_max, chosen
    par|4.5\times10^{5}|a chosen cutoff
    par|4.5\times10^{8}|a chosen cutoff

M2-58  CITED  commit -
    cite|H. Niikura and others, Nature Astronomy 3, 524 (2019), arXiv:1701.02151|abstract

M2-59  COMPUTED  commit cd44e83
    num|9.06|%.2f|reports/model2v2/dark_rust.tsv|A m_star = 0.3: largest g_A with M_A < 2 m_star, 2 m_star/f|
    chk|MD4|reports/model2v2/dark_wolfram.tsv

M2-60  COMPUTED  commit cd44e83
    chk|MD7|reports/model2v2/dark_wolfram.tsv
    num|4.403|%.3f|reports/model2v2/dark_python.tsv|Q6 DeltaNeff per xi^4: massless vector boson of U(1)_V (two states)|

M2-61  COMPUTED  commit cd44e83
    num|0.286|%.3f|reports/model2v2/dark_python.tsv|Q6 DeltaNeff allowed at two standard deviations, 2.99 + 2(0.17) - 3.044|
    num|0.505|%.3f|reports/model2v2/dark_python.tsv|Q6 largest xi = T_dark/T_photon, vector boson alone|
    num|0.456|%.3f|reports/model2v2/dark_python.tsv|Q6 largest xi, vector boson and a thermal population of the axial mode (one state)|

M2-62  CITED  commit -
    cite|M. Garny, M. Sandora and M. S. Sloth, Phys. Rev. Lett. 116, 101302 (2016), arXiv:1511.03278|abstract

~~~~
<!-- GQ:END -->

### A.3 The script that records a run

<!-- GQ:FILE code/scripts/run_one.sh -->
File `code/scripts/run_one.sh`:

```
lines    46
bytes    2532
sha256   6a3af0b4465658080863a73d9d4c5e648ad2ae9e3bf51e7d86aeb3ed395edf5c
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# run_one.sh -- PROJECT gq: run ONE program and record the run, in the same form
# as code/scripts/run_all.sh records all programs, so that a document can print
# the execution record and the complete output (blocks <!-- GQ:RUN name -->,
# filled by code/python/fill_blocks.py).
#
# WHAT IT DOES
#   1. runs the command (through bash, from the top folder of the repository),
#      with the time limit of rule A5 of the project: the stop signal after 360
#      seconds and the kill signal 10 seconds later;
#   2. writes the complete output (standard output and standard error) to
#      reports/runs/NAME.out.txt;
#   3. replaces the row NAME of reports/runs/RUNS.tsv (or appends it) with
#        name  language  command  started_utc  seconds  exit_code  sha256_stdout
#      (the SHA-256 is that of the output file).
#   The Wolfram lock (code/scripts/check_wolfram_lock.sh) must pass first.
#
# USE (from any folder):
#   code/scripts/run_one.sh NAME LANGUAGE "COMMAND"
#   for example
#   code/scripts/run_one.sh model2_dark_python Python "python3 code/python/model2_dark.py"
# EXIT CODE: that of the command (124 or 137 if the time limit stopped it).
# PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence
# model) for Patrick Lee Nash, Ph.D., 5 December 2026.
# -----------------------------------------------------------------------------
set -uo pipefail
if [ "$#" -ne 3 ]; then echo "usage: run_one.sh NAME LANGUAGE \"COMMAND\"" >&2; exit 2; fi
name="$1"; lang="$2"; cmd="$3"
root="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$root"
code/scripts/check_wolfram_lock.sh > /dev/null || { echo "run_one: the Wolfram lock failed; nothing was run" >&2; exit 1; }
mkdir -p reports/runs
tsv=reports/runs/RUNS.tsv
[ -f "$tsv" ] || printf 'name\tlanguage\tcommand\tstarted_utc\tseconds\texit_code\tsha256_stdout\n' > "$tsv"
out="reports/runs/$name.out.txt"
started="$(date -u +%Y-%m-%dT%H:%M:%SZ)"; t0=$(date +%s)
timeout -k 10 360 bash -c "$cmd" > "$out" 2>&1; rc=$?
t1=$(date +%s)
sha="$(shasum -a 256 "$out" | cut -d' ' -f1)"
row="$(printf '%s\t%s\t%s\t%s\t%s\t%s\t%s' "$name" "$lang" "$cmd" "$started" "$((t1-t0))" "$rc" "$sha")"
tmp="$tsv.tmp.$$"          # next to the table, inside the repository
awk -F'\t' -v n="$name" '$1 != n' "$tsv" > "$tmp"
printf '%s\n' "$row" >> "$tmp"
mv "$tmp" "$tsv"
printf 'run_one: %-28s %-8s %4ss  exit %s  (%s)\n' "$name" "$lang" "$((t1-t0))" "$rc" "$out"
exit "$rc"
~~~~
<!-- GQ:END -->
