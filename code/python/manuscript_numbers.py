#!/usr/bin/env python3
"""
manuscript_numbers.py -- PROJECT gq, item [8]: where every number of the manuscript
"Toward Quantum Gravity" comes from.

PURPOSE
    Rule 2 of the project: no number may be invented.  The source of the manuscript
    (manuscript/src/part*.tex) therefore contains no decimal number typed by hand.
    Where a number is wanted it contains a placeholder

        \\gqnum{ALIAS}{FORMAT}        one number
        \\gqtable{NAME}               the rows of a table

    and the program manuscript_make.py replaces each placeholder by a value that this
    module reads from the result tables of the programs of the repository (folder
    reports/).  This module is the registry: for each ALIAS it says which file, which
    row and which column the number stands in, or by which arithmetic it follows from
    other registered numbers.

KINDS OF ENTRIES (the functions below)
    Q(alias, source, row)             a table with the two columns "quantity", "value":
                                      the value of the row whose first column is `row`
    T(alias, source, keys, column)    a table with a header line: the entry in the column
                                      named `column` of the row whose first columns equal
                                      `keys` (numbers are compared as numbers)
    N(alias, source)                  the number of data rows of a table of checks
    M(alias, source, begin, end)      the largest absolute value among the rows of a
                                      "quantity", "value" table whose first column
                                      begins with `begin` and ends with `end`
    X(alias, expression, note)        arithmetic on registered numbers (a Python
                                      expression in which each alias is a variable)
    L(alias, value, note)             a number that no program of the project computes:
                                      a parameter chosen by the project (typed into its
                                      programs) or a value read in the literature; the
                                      note says which and where it was read

FORMATS (second argument of \\gqnum)
    fN    fixed notation with N decimals                      f4:  0.0944
    sN    N significant digits, fixed notation                s3:  0.0944
    eN    N significant digits, scientific notation in LaTeX  e2:  9.4\\times10^{-2}
    pN    the value times 100, with N decimals (a percentage) p1:  16.2
    iN    rounded to an integer (N is ignored)                i0:  90
    tN    like eN, but a mantissa equal to 1 is left out      t1:  10^{-11}
    gN    N significant digits; scientific notation below     g4:  0.01899,  6.587\\times10^{-8}
          one thousandth, fixed notation otherwise
    nN    the shortest decimal form of the number itself      n0:  0.1725   (for values that
          (N is ignored)                                           are typed parameters)
    a prefix "a" takes the absolute value first (af3), a prefix "+" writes the sign of
    positive numbers too (+f3).

USE
    python3 code/python/manuscript_numbers.py      # prints every alias with its value and source,
                                                   # and writes reports/manuscript/numbers_registry.tsv
    (standard library only; run from the top folder of the repository, after run_all.sh)
"""
from __future__ import annotations

import csv
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# ---------------------------------------------------------------------------
# the result tables (short name -> file); all are written by the programs that
# code/scripts/run_all.sh executes
# ---------------------------------------------------------------------------
SOURCES = {
    "fb": "reports/dark/first_breaking_rust.tsv",
    "sf": "reports/superfluid/results_rust.tsv",
    "rec": "reports/superfluid/recursion_rust.tsv",
    "eos": "reports/eos/eos_rust.tsv",
    "gr": "reports/gravity/results_rust.tsv",
    "grpy": "reports/gravity/results_python.tsv",
    "tov": "reports/gravity/tov_sequence_rust.tsv",
    "de": "reports/darkenergy/results_rust.tsv",
    "depy": "reports/darkenergy/results_python.tsv",
    "q": "reports/darkenergy/quintessence_rust.tsv",
    "mo": "reports/modes/results_rust.tsv",
    "mopy": "reports/modes/results_python.tsv",
    "mowl": "reports/modes/results_wolfram.tsv",
    "zg": "reports/modes/zeugon_rust.tsv",
    "ck_dark": "reports/dark/algebra_wolfram.tsv",
    "ck_axial": "reports/darkenergy/axial_wolfram.tsv",
    "ck_coupling": "reports/gravity/coupling_wolfram.tsv",
    "ck_flrw": "reports/gravity/flrw_wolfram.tsv",
    "ck_metrics": "reports/gravity/metrics_wolfram.tsv",
    "ck_torsion": "reports/gravity/torsion_wolfram.tsv",
    "ck_lord1": "reports/lord/checks_part1_wolfram.tsv",
    "ck_lord2": "reports/lord/checks_part2_wolfram.tsv",
    "ck_dict": "reports/lord/dictionary_wolfram.tsv",
    "ck_modes": "reports/modes/checks_wolfram.tsv",
    "ck_lordrust": "reports/lord/checks_rust.tsv",
    "ck_algebra": "reports/manuscript/algebra_wolfram.tsv",
    "ck_algebrarust": "reports/manuscript/algebra_rust.tsv",
    "algvals": "reports/manuscript/algebra_values_rust.tsv",
    "fbpy": "reports/dark/first_breaking_python.tsv",
    "fbwl": "reports/dark/first_breaking_wolfram.tsv",
    "sfpy": "reports/superfluid/results_python.tsv",
    "sfwl": "reports/superfluid/results_wolfram.tsv",
    "grwl": "reports/gravity/results_wolfram.tsv",
    "pf": "reports/pair/forces_rust.tsv",
    "pfpy": "reports/pair/forces_python.tsv",
    "ck_pair": "reports/pair/checks_wolfram.tsv",
    "ps": "reports/pair/spin1_forces_rust.tsv",
    "pspy": "reports/pair/spin1_forces_python.tsv",
    "ck_spin": "reports/pair/spin1_checks_wolfram.tsv",
    "pb": "reports/pair/bound_rust.tsv",
    "pbpy": "reports/pair/bound_python.tsv",
    "pbwl": "reports/pair/bound_wolfram.tsv",
    "ck_bound": "reports/pair/bound_checks_wolfram.tsv",
}

REGISTRY: dict[str, dict] = {}
ORDER: list[str] = []


def _add(alias: str, entry: dict) -> None:
    if alias in REGISTRY:
        raise SystemExit(f"manuscript_numbers: alias defined twice: {alias}")
    if not alias.isalpha():
        raise SystemExit(f"manuscript_numbers: an alias consists of letters only: {alias}")
    REGISTRY[alias] = entry
    ORDER.append(alias)


def Q(alias: str, source: str, row: str) -> None:
    _add(alias, {"kind": "Q", "source": source, "row": row})


def T(alias: str, source: str, keys, column: str) -> None:
    _add(alias, {"kind": "T", "source": source, "keys": tuple(keys), "column": column})


def N(alias: str, source: str) -> None:
    _add(alias, {"kind": "N", "source": source})


def M(alias: str, source: str, begin: str, end: str) -> None:
    _add(alias, {"kind": "M", "source": source, "begin": begin, "end": end})


def X(alias: str, expression: str, note: str) -> None:
    _add(alias, {"kind": "X", "expr": expression, "note": note})


def L(alias: str, value: float, note: str) -> None:
    _add(alias, {"kind": "L", "value": value, "note": note})


# ===========================================================================
# THE REGISTRY
# ===========================================================================
CHOSEN = "a parameter chosen by the project; typed into its programs"

# ---- the first breaking (Rust program dark_breaking) -----------------------
Q("mds", "fb", "m_ds")
Q("GP", "fb", "G_P (broken benchmark)")
Q("Gcrit", "fb", "G_crit(m_ds)")
Q("Gcritzero", "fb", "G_crit(0) = 2 pi^2")
Q("ups", "fb", "upsilon_star")
Q("mstar", "fb", "m_star = sqrt(m_ds^2+upsilon_star^2)")
Q("Vfirst", "fb", "V(upsilon_star) - V(0)")
Q("fdecay", "fb", "f(m_star)")
Q("mY", "fb", "m_Y / g_I = (upsilon_star/m_star) f")
Q("upsPy", "fbpy", "upsilon_star (minimum of V)")
Q("upsWl", "fbwl", "upsilon_star")
X("fbagree", "max(abs(upsPy/ups-1), abs(upsWl/ups-1))", "the largest relative difference of the order parameter of the first breaking among the Rust, Python and Wolfram programs")
X("twoups", "2*ups", "the mass of the amplitude mode of the first breaking, twice the order parameter")
X("twomstar", "2*mstar", "the mass of the two heavy scalar modes, twice the mass of the dark spinor")
X("gIdecay", "2*mstar/mY", "the coupling above which a boson Y could decay into a pair of dark spinors: 2 m_star/(m_Y/g_I)")
X("gIamp", "2*ups/(2*mY)", "the coupling below which the amplitude mode can decay into two bosons Y: 2 upsilon_star/(2 m_Y/g_I)")
X("mYovermstar", "mY/mstar", "the mass of a boson Y over the mass of the dark spinor, per unit of g_I")
X("halfGP", "GP/2", "half the quartic coupling, the coefficient of the quartic term of the potential")
X("torsionvac", "(3.0/32.0)*mstar**2/GP**2", "the coefficient of -kappa_E k_max^6 in the shift of the vacuum energy by torsion: (3/32) m_star^2/G_P^2")

# ---- the superfluid by three methods (Rust program superfluid) -------------
Q("muN", "sf", "mu_N")
Q("kF", "sf", "k_F = sqrt(mu_N^2 - m_star^2)")
Q("Gpair", "sf", "G_pair")
Q("gapHS", "sf", "Delta_0 (HS, gap equation)")
Q("gapCJT", "sf", "Delta_0 (CJT, minimum of the variational energy)")
Q("gapKS", "sf", "Delta_0 (KS, self-consistent iteration at fixed density)")
Q("muKS", "sf", "mu_KS returned by the KS iteration")
Q("KSiter", "sf", "KS iterations")
Q("VHS", "sf", "ground state: V_HS(Delta_0) (condensation energy density)")
Q("VCJT", "sf", "ground state: V_CJT(Delta_0)")
Q("VKS", "sf", "ground state: V_KS(Delta_0) (fixed density)")
Q("qpgap", "sf", "quasi-particle gap min_k E_-(k)")
Q("firstexc", "sf", "first excited state (one broken pair): 2 min_k E_-")
Q("nN", "sf", "density n_N in the superfluid")
Q("nNormal", "sf", "density of the normal state at the same mu_N")
Q("dndmu", "sf", "dn/dmu")
Q("stiffT", "sf", "phase stiffness in time (1/8) dn/dmu")
Q("stiffX", "sf", "phase stiffness in space n/(8 mu)")
Q("cstwo", "sf", "c_s^2 = n/(mu dn/dmu)")
Q("cs", "sf", "c_s")
Q("dHSCJT", "sf", "check |Delta_HS - Delta_CJT|")
Q("dHSKS", "sf", "check |Delta_HS - Delta_KS|")
Q("dVHSCJT", "sf", "check |V_HS - V_CJT| at the minimum")
Q("gapPy", "sfpy", "Delta_0 (minimum of V_HS)")
Q("gapWl", "sfwl", "Delta_0 (gap equation)")
X("sfagree", "max(abs(gapPy/gapHS-1), abs(gapWl/gapHS-1))", "the largest relative difference of the gap among the Rust, Python and Wolfram programs")
X("vFermi", "kF/muN", "the Fermi velocity at the benchmark density, k_F/mu_N")
X("xizero", "mstar-muN", "the energy variable of the pair state of zero momentum, m_star - mu_N")
X("Ezero", "math.sqrt((mstar-muN)**2+gapHS**2)", "the quasi-particle energy at zero momentum, sqrt((m_star-mu_N)^2+Delta_0^2)")
X("occzero", "0.5*(1-(mstar-muN)/math.sqrt((mstar-muN)**2+gapHS**2))", "the occupation of the pair state of zero momentum, (1/2)(1 - xi/E)")
for _g in ("4", "6", "8", "10", "12"):
    T("rec" + {"4": "four", "6": "six", "8": "eight", "10": "ten", "12": "twelve"}[_g] + "G", "rec", (_g,), "G_pair")
    T("rec" + {"4": "four", "6": "six", "8": "eight", "10": "ten", "12": "twelve"}[_g] + "HS", "rec", (_g,), "Delta_HS")
    T("rec" + {"4": "four", "6": "six", "8": "eight", "10": "ten", "12": "twelve"}[_g] + "CJT", "rec", (_g,), "Delta_CJT")
    T("rec" + {"4": "four", "6": "six", "8": "eight", "10": "ten", "12": "twelve"}[_g] + "KS", "rec", (_g,), "Delta_KS")

# ---- the superfluid in motion (Rust program modes; Python and Wolfram checks)
Q("gapmodes", "mo", "I. gap Delta_0 (benchmark), from the gap equation on the fine set of modes")
Q("halfVpp", "mo", "I. (1/2) V'' = Delta_0^2 Sum W/(2 E^3): curvature of the effective potential at the minimum")
Q("Zamp", "mo", "I. Z_amp = Sum W xi^2/(4 E^5): coefficient of the kinetic term of the amplitude")
Q("freqlocal", "mo", "I. frequency sqrt(V''/Z_amp) of the local Lagrangian")
Q("freqlocalgap", "mo", "I. the same in units of Delta_0 (weak-coupling value: sqrt(12) = 3.4641)")
Q("twogap", "mo", "I. exact zero of the amplitude channel: 2 Delta_0")
Q("mixing", "mo", "I. mixing with the phase channel at omega = 0: M(0)^2/(4 Delta_0^2 J(0)^2)")
Q("Jzero", "mo", "I. J(0) = Sum W/(8 E^3)")
Q("Xzero", "mo", "I. X(0) = Sum W xi/(4 E^3) (with its sign)")
Q("coefphase", "mo", "I. coefficient Delta_0^2 J(0) of (dphi/dt)^2")
Q("coefmix", "mo", "I. coefficient 2 Delta_0 X(0) of the term that couples amplitude and phase")
Q("dgapdmuK", "mo", "I. dDelta_0/dmu_N from the kernels: X(0)/(2 Delta_0 J(0))")
Q("phasekin", "mo", "I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0))")
Q("sqrtA", "mo", "I. K11/K11(0) / sqrt(1 - x^2) at x = omega/(2 Delta_0) = 0.99")
Q("sqrtB", "mo", "I. K11/K11(0) / sqrt(1 - x^2) at x = omega/(2 Delta_0) = 0.999")
Q("sqrtC", "mo", "I. K11/K11(0) / sqrt(1 - x^2) at x = omega/(2 Delta_0) = 0.9999")
Q("gapGi", "mo", "II. large system (400 + 400 nodes): gap for G_i = 11.8")
Q("gapGf", "mo", "II. large system: gap for G_f = 12")
Q("quencherr", "mo", "II. large system: largest extrapolation error estimate of |Delta(t)|")
Q("gapinf", "mo", "II. large system: late-time mean of |Delta|, Delta_inf (100 <= t <= 800)")
Q("gapinfrel", "mo", "II. large system: Delta_inf / (gap of the final coupling) - 1")
Q("freqA", "mo", "II. large system, 100 <= t <= 400: frequency of the oscillation")
Q("freqArel", "mo", "II. large system, 100 <= t <= 400: frequency / (2 Delta_inf)")
Q("freqB", "mo", "II. large system, 400 <= t <= 800: frequency of the oscillation")
Q("freqBrel", "mo", "II. large system, 400 <= t <= 800: frequency / (2 Delta_inf)")
Q("decaypower", "mo", "II. large system: power p of the decay, amplitude ~ t^(-p) (expected 0.5), 100 <= t <= 800")
Q("ampfirst", "mo", "II. large system: amplitude times sqrt(t) at the first extremum used")
Q("amplast", "mo", "II. large system: amplitude times sqrt(t) at the last extremum used")
Q("tfirst", "mo", "II. large system: first extremum used, time")
Q("tlast", "mo", "II. large system: last extremum used, time")
Q("dgapdmuG", "mo", "III. check: dDelta_0/dmu_N from the gap equation at mu_N +- 0.0001")
Q("dgapdmurel", "mo", "III. check: (dDelta_0/dmu_N from the kernels) / (from the gap equation) - 1")
Q("phasekinrel", "mo", "III. check: kinetic coefficient of the phase from the kernels / ((1/8) dn_N/dmu_N) - 1")
Q("mel", "mo", "III. electric mass of the boson B in the superfluid, m_el/g_N = sqrt(dn_N/dmu_N)")
Q("mmag", "mo", "III. magnetic mass of the boson B in the superfluid, m_mag/g_N = sqrt(n_N/mu_N)")
Q("depth", "mo", "III. penetration depth of the field of B, g_N/m_mag (units 1/k_max)")
Q("DF", "mo", "III. density of states per mode at the Fermi surface, N_F = k_F mu_N/(2 pi^2)")
Q("dndmuunp", "mo", "III. unpaired gas: dn_N/dmu_N = 2 k_F mu_N/pi^2")
Q("mD", "mo", "III. screening mass of the zeugon in the unpaired gas, m_D/g_I = sqrt(dn/dmu)/2")
Q("Cwc", "mo", "III. constant C0 of the weak-coupling form 1/G = 2 N_F ln(1/Delta) + C0")
Q("wcthree", "mo", "III. check, G = 3: weak-coupling form / full - 1")
Q("wcsix", "mo", "III. check, G = 6: weak-coupling form / full - 1")
Q("GZmax", "mo", "III. largest G_zeugon for any g_I (limit of very strong coupling): 1/(2 dn/dmu)")
X("gapratio", "gapGf/gapGi-1", "the size of the disturbance: the ratio of the two gaps minus one")
X("localoverexact", "freqlocalgap/2", "the frequency of the local Lagrangian over the exact one, in units of the pair-breaking threshold")
X("GZratio", "Gpair/zgoneG", "how many times the benchmark pairing coupling exceeds the coupling from zeugon exchange at g_I = 1")
X("torsionpair", "4.5*math.pi", "the torsion pairing coupling in units of (k_max/M_Pl)^2/k_max^2: 9 pi/2")
X("torsioncoef", "1.5*math.pi", "the torsion contact coupling (3/16) kappa_E k_max^2 in units of (k_max/M_Pl)^2: 3 pi/2")
X("torsioncut", "math.sqrt(Gpair/(4.5*math.pi))", "the cutoff, in Planck masses, at which the torsion pairing coupling equals the benchmark pairing coupling")
_ZNAME = {"0.5": "half", "1": "one", "1.5": "onehalf", "2": "two", "3": "three", "4": "four", "6": "six", "8": "eight"}
for _g, _n in _ZNAME.items():
    T("zg" + _n + "g", "zg", (_g,), "g_I")
    T("zg" + _n + "alpha", "zg", (_g,), "alpha_Z = g_I^2/(16 pi)")
    T("zg" + _n + "mD", "zg", (_g,), "m_D")
    T("zg" + _n + "G", "zg", (_g,), "G_zeugon")
    T("zg" + _n + "gap", "zg", (_g,), "gap")
M("smallmaxPy", "mopy", "II. small system: |Delta| at t = ", ": relative difference from the Rust program")
M("smallmaxWl", "mowl", "II. small system: |Delta| at t = ", ": relative difference from the Rust program")
M("staticmaxPy", "mopy", "I. ", ": relative difference from the Rust program")
X("smallmax", "max(smallmaxPy, smallmaxWl)", "the largest relative difference of the three programs on the small system")

# ---- the equation of state (Rust program eos) -------------------------------
for _m, _n in (("0.44", "A"), ("0.46", "B"), ("0.5", "C"), ("0.6", "D"), ("0.8", "E")):
    for _c, _cn in (("k_F", "kF"), ("Delta_0", "gap"), ("n_N", "n"), ("w_E", "w"), ("cs2", "cs")):
        T("eos" + _n + _cn, "eos", (_m,), _c)

# ---- gravity: the expanding universe and the balls (Rust program gravity) ---
_FL = {"0.9": "A", "0.8": "B", "0.7": "C", "0.6": "D", "0.5": "E", "0.45": "F", "0.435": "G"}
for _m, _n in _FL.items():
    L("fl" + _n + "mu", float(_m), CHOSEN + " (the chemical potential of an epoch of the table of the expanding universe; typed into the program gravity)")
    Q("fl" + _n + "a", "gr", f"FLRW: scale factor a at mu_N = {_m}")
    Q("fl" + _n + "w", "gr", f"FLRW: w_E at mu_N = {_m}")
    Q("fl" + _n + "cs", "gr", f"FLRW: c_s^2 at mu_N = {_m}")
    Q("fl" + _n + "t", "gr", f"FLRW: time t at mu_N = {_m} (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)")
    Q("fl" + _n + "H", "gr", f"FLRW: Hubble rate H at mu_N = {_m} (unit sqrt(kappa) k_max^2)")
    Q("fl" + _n + "gap", "gr", f"FLRW: gap Delta_0 at mu_N = {_m}")
Q("flconserve", "gr", "FLRW check: largest |dln(rho)/dln(a) + 3(1+w)|")
Q("fllate", "gr", "FLRW: late times, (t2 - t1) / [(2/3)(1/H2 - 1/H1)] (1 for cold matter)")
Q("Mmax", "gr", "maximum mass, paired: M_max")
Q("Mmaxmu", "gr", "maximum mass, paired: central mu_c")
Q("MmaxR", "gr", "maximum mass, paired: radius")
Q("Mmaxcompact", "gr", "maximum mass, paired: 2 M/R")
Q("Mmaxunp", "gr", "maximum mass, unpaired: M_max")
Q("Mmaxunpmu", "gr", "maximum mass, unpaired: central mu_c")
Q("MmaxunpR", "gr", "maximum mass, unpaired: radius")
Q("pairingeffect", "gr", "effect of the pairing on the maximum mass: M_max(paired)/M_max(unpaired) - 1")
Q("OVcheck", "gr", "check 2: relative difference of the unpaired M_max from it")
Q("halfgapr", "gr", "ball, paired, mu_c = 0.6: r/R at which the gap is half its central value")
Q("ballredshift", "gr", "ball, paired, mu_c = 0.6: exp(Phi_c) = m_star sqrt(1 - 2M/R)/mu_c")
Q("LEzero", "gr", "check 1: Lane-Emden index 3/2, first zero xi_1 (computed here)")
Q("LEdiffA", "gr", "check 1: relative difference at mu_c = 1.0005 m_star")
Q("LEdiffB", "gr", "check 1: relative difference at mu_c = 1.00025 m_star")
Q("LEratio", "gr", "check 1: ratio of the two differences (expected 2)")
Q("unitmass", "grpy", "units for k_max = 1 GeV: unit of mass M_Pl^3/k_max^2 in solar masses")
Q("unitlength", "grpy", "units for k_max = 1 GeV: unit of length M_Pl/k_max^2 in km")
Q("unittime", "grpy", "units for k_max = 1 GeV: unit of time 1/(sqrt(kappa_E) k_max^2) in seconds")
Q("MmaxGeVsolar", "grpy", "for k_max = 1 GeV: maximum mass of the superfluid ball in solar masses")
Q("MmaxGeVkm", "grpy", "for k_max = 1 GeV: its radius in km")
for _m, _n in (("0.4400", "A"), ("0.4800", "B"), ("0.5200", "C"), ("0.5300", "D"), ("0.5600", "E"), ("0.6000", "F"), ("0.7000", "G"), ("0.8000", "H")):
    for _c, _cn in (("mu_c", "mu"), ("rho_c", "rho"), ("R", "R"), ("M", "M"), ("2M/R", "c"), ("exp(Phi_c)", "z"), ("M_unpaired", "Mu")):
        T("tov" + _n + _cn, "tov", (_m,), _c)
M("ballPy", "grpy", "ball, mu_c = ", ": relative difference from the Rust program")
M("ballWl", "grwl", "ball, mu_c = ", ": relative difference from the Rust program")
Q("MmaxPy", "grpy", "maximum mass, paired: M_max: relative difference from the Rust program")
Q("MmaxWl", "grwl", "maximum mass, paired: M_max: relative difference from the Rust program")
X("ballagree", "max(ballPy, ballWl, abs(MmaxPy), abs(MmaxWl))", "the largest relative difference among the three programs in the radius and the mass of three balls and in the largest mass")
X("Mmaxgrav", "Mmaxunp*mstar**2", "the largest mass of the unpaired gas in units of M_Pl^3/m_star^2")
X("mstarPlanckGeV", "mstar*MPlGeV", "the mass of the dark spinor in GeV when the cutoff is the Planck mass")

# ---- dark energy (Rust program darkenergy; Python program darkenergy.py) ----
Q("upszero", "de", "I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)")
Q("Vtwozero", "de", "I.1 m_ds = 0: V(upsilon_star) - V(0)")
Q("flat", "de", "I.1 m_ds = 0: largest change of V along the flat direction (five angles)")
Q("nonparA", "de", "I.2 m_ds = 0: V(non-parallel, angle 30 degrees between Sigma and Upsilon) - V(parallel)")
Q("nonparB", "de", "I.2 m_ds = 0: V(non-parallel, angle 60 degrees between Sigma and Upsilon) - V(parallel)")
Q("nonparC", "de", "I.2 m_ds = 0: V(non-parallel, angle 90 degrees between Sigma and Upsilon) - V(parallel)")
Q("fA", "de", "I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha")
Q("kmaxperF", "de", "I.4 cutoff in Planck masses per unit of F: k_max/(F M_Pl) = 1/(sqrt(8 pi) f_A)")
Q("Itwo", "de", "I.4 I2 at M = upsilon_star")
for _m, _n in (("0.05", "A"), ("0.005", "B"), ("0.0005", "C")):
    Q("bar" + _n + "exact", "de", f"I.3 m_ds = {_m}: barrier V(alpha=0) - V(alpha=pi/2), exact")
    Q("bar" + _n + "formula", "de", f"I.3 m_ds = {_m}: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2")
    Q("bar" + _n + "rel", "de", f"I.3 m_ds = {_m}: exact/formula - 1")
    Q("bar" + _n + "shape", "de", f"I.3 m_ds = {_m}: largest deviation of the shape from cos^2(alpha)")
    Q("mA" + _n + "ratio", "de", f"I.4 m_ds = {_m}: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))")
Q("upsbottom", "de", "I.3 m_ds = 0.05: upsilon at the bottom (alpha = pi/2)")
Q("Vbottom", "de", "I.3 m_ds = 0.05: V at the bottom, measured from zero order parameters (the energy of the first breaking)")
Q("topcheck", "de", "II.0 check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)")
Q("ordercheck", "de", "II.0 check: ratio of successive differences of theta(today) for N, 2N, 4N steps (4 for second order)")
_FN = {"0.05": "A", "0.1": "B", "0.1725": "C", "0.34": "D", "1": "E"}
_WN = {"-0.95": "a", "-0.9": "b", "-0.82": "c", "-0.7": "d"}
for _f, _fn in _FN.items():
    Q("cut" + _fn, "de", f"II. F = {_f}: cutoff k_max / M_Pl")
    for _w, _wn in _WN.items():
        for _c, _cn in (("F", "F"), ("w0_target", "wt"), ("delta", "delta"), ("v0", "v"), ("w0_fit", "wz"), ("wa_fit", "wa"), ("theta_today", "th"), ("m_A/H0", "m")):
            T("q" + _fn + _wn + _cn, "q", (_f, _w), _c)
    X("slope" + _fn, f"-q{_fn}cwa/(1+q{_fn}cwz)", "the ratio -w_a/(1+w_0) of the fitted numbers for the present equation of state -0.82")
_PF = {"0.05": "A", "0.1": "B", "0.1725": "C", "0.34": "D", "1.0": "E"}
for _f, _fn in _PF.items():
    Q("mA" + _fn + "eV", "depy", f"III. F = {_f}: mass of the axial mode m_A in eV (w_0 = -0.82)")
    Q("mds" + _fn + "eV", "depy", f"III. F = {_f}: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)")
    Q("mds" + _fn + "H", "depy", f"III. F = {_f}: mass parameter m_ds in units of H_0")
    Q("VA" + _fn + "meV", "depy", f"III. F = {_f}: height of the potential V_A0, fourth root in meV")
    Q("chance" + _fn, "depy", f"III. F = {_f}: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)")
    Q("mdsk" + _fn, "depy", f"III. F = {_f}: ratio m_ds / k_max")
    Q("ginst" + _fn, "depy", f"III. F = {_f}: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)")
    Q("pyw" + _fn, "depy", f"II. F = {_f}: w_0 for the delta and v0 of the Rust program")
    Q("pyh" + _fn, "depy", f"II. F = {_f}: h^2 today")
Q("HzeroeV", "depy", "III. Hubble rate H_0 in eV")
Q("MbareV", "depy", "III. reduced Planck mass in eV")
Q("rhocrit", "depy", "III. critical density 3 H_0^2 Mbar^2 in eV^4")
Q("rhoDEmeV", "depy", "III. dark energy density (1 - Omega_mat) rho_crit: fourth root in meV")
Q("rhoDMmeV", "depy", "III. cold dark matter density today: fourth root in meV")
Q("Omegarad", "depy", "III. radiation today (photons and three kinds of massless neutrinos): Omega_rad")
Q("OmegaAcoef", "depy", "III. axial mode as cold matter: Omega_A / [(m_A/H_0)^(1/2) (f_A theta_i/Mbar)^2]")
Q("Omegacdm", "depy", "III. cold dark matter today: Omega_cdm")
for _m, _n in (("2e-20", "A"), ("3e-19", "B"), ("1e-17", "C")):
    Q("fuzzy" + _n + "F", "depy", f"III. m_A = {_m} eV: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter")
    Q("fuzzy" + _n + "GeV", "depy", f"III. m_A = {_m} eV: the same, f_A theta_i in GeV")
    Q("fuzzy" + _n + "cut", "depy", f"III. m_A = {_m} eV: cutoff k_max / M_Pl for theta_i = 1")
    Q("fuzzy" + _n + "mds", "depy", f"III. m_A = {_m} eV: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)")
Q("gNGeV", "depy", "III. k_max = 1 GeV: largest g_N for which gravity wins over the number repulsion")
Q("gNball", "depy", "III. k_max = 4.5e5 GeV: largest g_N for which gravity wins over the number repulsion")
Q("gNPlanck", "depy", "III. k_max = M_Pl: largest g_N for which gravity wins over the number repulsion")
Q("CLE", "depy", "III. constant C of M R^3 = C/(G^3 m^8) for four fermion modes")
Q("mphase", "depy", "III. dwarf galaxy (10^7 solar masses within 300 pc): mass of the dark spinor for which the degenerate gas has this size, in eV")
Q("dNeffcoef", "depy", "III. zeugon gas: Delta N_eff / xi^4")
Q("dNeffmax", "depy", "III. largest Delta N_eff allowed at two standard deviations (N_eff = 2.99 +- 0.17, standard value 3.044)")
Q("ximax", "depy", "III. largest temperature ratio xi of the zeugon gas")
for _m, _n in (("0.3 keV", "A"), ("1 keV", "B"), ("1 GeV", "C"), ("0.43 M_Pl", "D")):
    Q("cold" + _n + "v", "depy", f"III. m_star = {_m}: Fermi velocity k_F/m_star of the dark matter at its mean density today")
    Q("cold" + _n + "w", "depy", f"III. m_star = {_m}: w_E = k_F^2/(5 m_star^2) today")
for _k, _n in (("1 GeV", "A"), ("4.5e5 GeV", "B"), ("4.5e8 GeV", "C"), ("M_Pl", "D")):
    Q("ball" + _n + "M", "depy", f"III. k_max = {_k}: largest mass of a dark ball in solar masses")
    Q("ball" + _n + "R", "depy", f"III. k_max = {_k}: radius of that ball in metres")
X("ballAkm", "ballAR/1000", "the radius of the largest ball for a cutoff of 1 GeV, in kilometres")
X("mAminH", "2e-20/HzeroeV", "the smallest mass of the axial mode as dark matter, 2e-20 eV, in units of the Hubble rate today")
X("sigwzC", "(qCdwz-obsBwz)/obsBwzerr", "distance of the fitted w_0 (cutoff at the Planck mass, present value -0.70) from the observed one, in standard deviations")
X("sigwaC", "(qCdwa-obsBwa)/obsBwaup", "distance of the fitted w_a (cutoff at the Planck mass, present value -0.70) from the observed one, in standard deviations")
X("sigwzCc", "(qCcwz-obsBwz)/obsBwzerr", "the same for the present value -0.82, w_0")
X("sigwaCc", "(qCcwa-obsBwa)/obsBwaup", "the same for the present value -0.82, w_a")
X("obsAratio", "-obsAwa/(1+obsAwz)", "the ratio -w_a/(1+w_0) of the central values of the first observational result")
X("obsBratio", "-obsBwa/(1+obsBwz)", "the ratio -w_a/(1+w_0) of the central values of the second observational result")
X("obsBpast", "obsBwz+obsBwa", "the equation of state in the distant past according to the central values of the second observational result, w_0 + w_a")
X("pywmax", "max(abs(pywA-wtargetC), abs(pywB-wtargetC), abs(pywC-wtargetC), abs(pywD-wtargetC), abs(pywE-wtargetC))", "the largest difference between the present equation of state found by the Python program and the target -0.82")
X("pyhmax", "max(abs(pyhA-1), abs(pyhB-1), abs(pyhC-1), abs(pyhD-1), abs(pyhE-1))", "the largest difference from 1 of the squared Hubble rate today found by the Python program")
X("alphaZbound", "1e-4*(1e3/1e12)**1.5", "the bound 1e-4 at 1000 GeV scaled to 1 keV with the power 3/2 of the mass: an extrapolation")

# ---- parameters chosen by the project, and values read in the literature ----
L("thrA", 0.99, CHOSEN + " (fraction of the pair-breaking threshold at which the kernel is evaluated)")
L("thrB", 0.999, CHOSEN + " (the same)")
L("thrC", 0.9999, CHOSEN + " (the same)")
L("cutball", 4.5e5, CHOSEN + " (the cutoff, in GeV, above which every ball is lighter than the microlensing limit)")
L("galmass", 1e7, "the mass of a small galaxy in solar masses: a round number chosen by the project; typed into the program darkenergy.py")
L("galradius", 300.0, "the radius of a small galaxy in parsec: a round number chosen by the project; typed into the program darkenergy.py")
L("lenslimit", 1e-11, "the mass, in solar masses, above which compact objects are excluded as the main part of the dark matter by microlensing: P. Montero-Camacho et al., J. Cosmol. Astropart. Phys. 08 (2019) 031 and later works; read in the summary given by a search tool on 5 December 2026 (published values lie between 4e-12 and 1e-10)")
L("fitamin", 0.4, CHOSEN + " (the smallest scale factor of the interval on which the straight line is fitted; typed into the program darkenergy)")
Q("nonassoc", "algvals", "number of ordered triples of octonion units that do not associate")
Q("ntriples", "algvals", "number of ordered triples of octonion units")
Q("jacrank", "algvals", "rank of the Jacobi sums of all triples of imaginary octonion units (complex dimension of their span)")
L("Fmin", 0.05, CHOSEN)
L("FPlanck", 0.1725, CHOSEN + " (the decay constant for which the cutoff is the Planck mass)")
L("wtargetA", -0.95, CHOSEN)
L("wtargetB", -0.90, CHOSEN)
L("wtargetC", -0.82, CHOSEN)
L("wtargetD", -0.70, CHOSEN)
L("zstart", 99.0, CHOSEN)
L("Gi", 11.8, CHOSEN)
L("Gf", 12.0, CHOSEN)
L("gNex", 0.3, "a value chosen for a worked example")
X("exforce", "0.25-gNex**2", "worked example: g_I^2/4 - g_N^2 for g_I = 1 and g_N = 0.3")
X("exalpha", "(0.25-gNex**2)/(4*math.pi)", "worked example: the strength (g_I^2/4 - g_N^2)/(4 pi) for g_I = 1 and g_N = 0.3")
PLANCK = "Planck Collaboration, Astron. Astrophys. 641, A6 (2020); the value was read in the abstract on 5 December 2026 and is typed into the program darkenergy.py"
L("Hzerokm", 67.4, PLANCK)
L("Omegamat", 0.315, PLANCK)
L("Omegade", 0.685, "1 - Omega_mat for a spatially flat universe; typed into the programs")
L("Neffobs", 2.99, PLANCK)
L("Nefferr", 0.17, PLANCK)
L("Neffstd", 3.044, "the standard value of the effective number of neutrino species; typed into the program darkenergy.py from the assistant's knowledge of the literature")
L("MPlGeV", 1.22089e19, "the Planck mass in GeV; typed into the programs from the assistant's knowledge of the literature")
L("MbarGeV", 2.4353e18, "the reduced Planck mass in GeV (the Planck mass divided by sqrt(8 pi)); typed into the programs")
DES = "DES Collaboration, arXiv:2605.27221 (2026); the value was read in the abstract on 5 December 2026 and is typed into the program darkenergy.wls"
L("obsAwz", -0.84, DES)
L("obsAwzup", 0.06, DES)
L("obsAwzdown", 0.07, DES)
L("obsAwa", -0.53, DES)
L("obsAwaup", 0.33, DES)
L("obsAwadown", 0.28, DES)
L("obsAsig", 2.3, DES)
L("obsBwz", -0.82, DES)
L("obsBwzerr", 0.05, DES)
L("obsBwa", -0.63, DES)
L("obsBwaup", 0.21, DES)
L("obsBwadown", 0.18, DES)
L("obsBsig", 3.0, DES)
L("alveybound", 0.13, "J. Alvey et al., arXiv:2010.03572: lower bound in keV on the mass of fermionic dark matter (95 per cent confidence); read in the summary given by a search tool on 5 December 2026")
L("fuzzyA", 2e-20, "K. K. Rogers and H. V. Peiris, arXiv:2007.12705: lower limit in eV; read in the summary given by a search tool on 5 December 2026; also typed into darkenergy.py")
L("fuzzyB", 3e-19, "N. Dalal and A. Kravtsov, arXiv:2203.05750: lower limit in eV; read in the summary given by a search tool on 5 December 2026; also typed into darkenergy.py")
L("OVvalue", 0.384, "the largest mass of Oppenheimer and Volkoff for one kind of fermion in units of M_Pl^3/m^2, to three digits; typed into the program gravity from the assistant's knowledge of the literature and used only as a check")

# ---- the computer checks ----------------------------------------------------
N("nckdark", "ck_dark")
N("nckaxial", "ck_axial")
N("nckcoupling", "ck_coupling")
N("nckflrw", "ck_flrw")
N("nckmetrics", "ck_metrics")
N("ncktorsion", "ck_torsion")
N("ncklordA", "ck_lord1")
N("ncklordB", "ck_lord2")
N("nckdict", "ck_dict")
N("nckmodes", "ck_modes")
N("ncklordrust", "ck_lordrust")
N("nckalgebra", "ck_algebra")
N("nckalgebrarust", "ck_algebrarust")
N("nckpair", "ck_pair")
N("nckspin", "ck_spin")
X("nckspinexact", "nckspin-1", "the exact checks W1 to W8 and W10 to W12 of the forces in all four spin states and of the tensor operator in the states with orbital angular momentum (the ninth row of the table, W9, is a comparison of numbers and is not counted as an exact check)")
N("nckbound", "ck_bound")
X("nckgravity", "nckcoupling+nckflrw+nckmetrics+ncktorsion", "the number of exact checks of the coupling to gravity")
X("ncklord", "ncklordA+ncklordB", "the number of exact checks of Lord's Sections 1 and 4")
X("nckexact", "nckdark+nckaxial+nckcoupling+nckflrw+nckmetrics+ncktorsion+ncklordA+ncklordB+nckdict+nckmodes+nckalgebra+nckpair+nckspinexact+nckbound", "the number of all exact checks made with the Wolfram Language")

# ---- the forces in the pair channels (programs pair_forces) -------------------
Q("sinsq", "pf", "sine squared")
Q("Ystrength", "pf", "heavy bosons, slow particles: strength of their Yukawa repulsion in units of the zeugon attraction, 2(1+s^2)")
Q("Yrange", "pf", "gauge bosons, slow particles: the zeugon wins beyond the distance ln(2(1+s^2)) / m_Y; ln(2(1+s^2))")
Q("Ycontact", "pf", "heavy bosons, slow particles: contact term g_I^2 s^2/(2 m_Y^2) = 1/(2 f^2)")
Q("VdsSlowContact", "pf", "V_ds, slow particles: contact potential -G_P s^2")
X("GPsinsq", "-VdsSlowContact", "the strength G_P sin^2(theta_star) of the contact attraction by the potential between slow particles")
Q("twokF", "pf", "largest momentum transferred at the Fermi surface, 2 k_F")
Q("GdsSlow", "pf", "V_ds, pair of the project, coupling for slow particles: G_P s^2/2")
Q("GdsFS", "pf", "V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)")
Q("GdsCut", "pf", "V_ds, pair of the project, coupling at the cutoff (k = q = 1)")
Q("GdsLikeSlow", "pf", "V_ds, pair of like members, coupling for slow particles")
Q("GdsLikeFS", "pf", "V_ds, pair of like members, coupling at the Fermi surface")
Q("GdsLikeCut", "pf", "V_ds, pair of like members, coupling at the cutoff")
Q("GdsDiff", "pf", "V_ds at the Fermi surface: like members minus pair of the project")
Q("GdsHalf", "pf", "half of the difference of the two couplings of V_ds at the Fermi surface")
M("pairdevrust", "pf", "check N", ")")
M("pairdevpy", "pfpy", "check Q", ")")
X("pairdev", "max(pairdevrust,pairdevpy)", "the largest deviation of the two numerical programs from the closed forms of the pair forces")

# ---- the bound pairs of two slow dark spinors, spin zero and spin one (programs pair_spin1 and pair_bound) ----
Q("YstrengthOne", "ps", "spin one: central Yukawa term of the heavy bosons in units of the zeugon attraction, (4/3) s^2 - 2 c^2")
Q("YcontactOne", "ps", "spin one: contact term of the heavy bosons, 1/(6 f^2)")
X("YcontactDiff", "Ycontact-YcontactOne", "the contact term of the heavy bosons in the state of spin zero minus that in the states of spin one, 1/(2 f^2) - 1/(6 f^2)")
Q("TenShort", "ps", "spin one: coefficient of the tensor force at short distance, 1/(2 f^2)/(4 pi)")
M("spindevrust", "ps", "check H", ")")
# (the three checks J1 to J3 only: the later checks J4, J5 of the same program measure other things)
M("spindevpyA", "pspy", "check J1:", ")")
M("spindevpyB", "pspy", "check J2:", ")")
M("spindevpyC", "pspy", "check J3:", ")")
X("spindevpy", "max(spindevpyA,spindevpyB,spindevpyC)", "the largest deviation in the checks J1 to J3 of the Python program on the forces in the four spin states")
X("spindev", "max(spindevrust,spindevpy)", "the largest deviation in the checks of the two numerical programs on the forces in the four spin states (the largest is the difference of the two programs for moving particles)")
Q("rBohr", "pb", "Bohr radius times g_I^2: 32 pi/m_star")
Q("ERyd", "pb", "Rydberg energy divided by g_I^4: m_star/(1024 pi^2)")
Q("pbOneFreeZero", "pb", "g_I = 1: ground state: E_b/E_Ry")
for _g, _gv in (("One", "1"), ("Two", "2")):
    for _c, _cv in (("A", "1"), ("B", "2"), ("C", "3")):
        _tag = f"g_I = {_gv}, hard core {_cv}/k_max: "
        Q(f"pb{_g}{_c}Zero", "pb", _tag + "spin zero: E_b/E_Ry")
        Q(f"pb{_g}{_c}Cen", "pb", _tag + "spin one, central force only: E_b/E_Ry")
        Q(f"pb{_g}{_c}Ten", "pb", _tag + "spin one with the tensor force: E_b/E_Ry")
X("pbOneATenAdd", "pbOneATen-pbOneACen", "what the tensor force adds to the binding energy of the pair of spin one for g_I = 1 and a hard core of the radius 1/k_max, in Rydberg energies")
X("pbOneCTenAdd", "pbOneCTen-pbOneCCen", "the same for a hard core of the radius 3/k_max")
Q("rcritOne", "pb", "g_I = 1: spin one: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)")
Q("benchrBone", "pb", "g_I = 1: (density of the benchmark) x r_B^3")
# (the checks V3 to V6: the states without orbital angular momentum; the later checks have their own entries below)
M("bounddevpyA", "pbpy", "check V3:", "Rust program")
M("bounddevpyB", "pbpy", "check V4:", "Rust program")
M("bounddevpyC", "pbpy", "check V5:", "Rust program")
M("bounddevpyD", "pbpy", "check V6:", "Rust program")
X("bounddevpy", "max(bounddevpyA,bounddevpyB,bounddevpyC,bounddevpyD)", "the largest difference of a binding energy of the Python program from the Rust program, states without orbital angular momentum (checks V3 to V6)")
Q("bounddevwlone", "pbwl", "one state: largest difference of a binding energy from the Rust program")
Q("bounddevwltwo", "pbwl", "spin one with the tensor force: largest difference of a binding energy from the Rust program")
X("bounddev", "max(bounddevpy,bounddevwlone,bounddevwltwo)", "the largest difference of a binding energy between the three programs of the bound pairs")
# the states with orbital angular momentum (version 2 of the document on the bound pairs)
X("TenShortFour", "4*TenShort", "four times the coefficient of the tensor force at short distance: the strength of the attraction in the state 3P0")
Q("rcritPzero", "pb", "g_I = 1: state 3P0: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)")
Q("rcritPzeroPure", "pb", "pure force 1/r^3: critical radius of the hard core for the state 3P0, 16 x (that strength)/j^2 with the first zero j of J_3")
Q("requalHalf", "pb", "g_I = 0.5: radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)")
Q("requalOne", "pb", "g_I = 1: radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)")
Q("requalFour", "pb", "g_I = 4: radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)")
Q("pzeroOneMassLow", "pb", "g_I = 1, hard core 1.3/k_max: state 3P0: E_b divided by m_star")
Q("pzeroOneMassCut", "pb", "g_I = 1, hard core 1/k_max: state 3P0: E_b divided by m_star")
Q("pbOneBPzero", "pb", "g_I = 1, hard core 2/k_max: state 3P0: E_b/E_Ry")
Q("pbOneBDtwo", "pb", "g_I = 1, hard core 2/k_max: state 3D2: E_b/E_Ry")
Q("orbdevpy", "pbpy", "check V8: states with orbital angular momentum, largest relative difference of a binding energy from the Rust program")
Q("orbdevwlone", "pbwl", "states with orbital angular momentum, one radial function: largest relative difference of a binding energy from the Rust program")
Q("orbdevwltwo", "pbwl", "states with orbital angular momentum, two coupled radial functions: largest relative difference of a binding energy from the Rust program")
X("orbdev", "max(orbdevpy,orbdevwlone,orbdevwltwo)", "the largest relative difference of a binding energy of a state with orbital angular momentum between the three programs")
L("coreMid", 1.5, CHOSEN + " (a radius of the hard core in units of 1/k_max; typed into the programs of the bound pairs)")
L("coreLow", 1.3, CHOSEN + " (a radius of the hard core in units of 1/k_max; typed into the programs of the bound pairs)")
L("gIsmallest", 0.5, CHOSEN + " (the smallest gauge coupling of dark isospin for which the bound pairs are computed)")


# ---- the tables of the manuscript ---------------------------------------------
# \gqtable{NAME} is replaced by the rows below; each cell is again a placeholder
# \gqnum{ALIAS}{FORMAT}, so every number of a table is registered like any other.
def _cell(alias: str, code: str) -> str:
    return "$\\gqnum{" + alias + "}{" + code + "}$"


def _row(cells) -> str:
    return " & ".join(cells) + " \\\\"


TABLES: dict[str, list[str]] = {}
TABLES["recursion"] = [
    _row([_cell("rec" + g + "G", "i0"), _cell("rec" + g + "HS", "e4"), _cell("rec" + g + "CJT", "e4"), _cell("rec" + g + "KS", "e4")])
    for g in ("four", "six", "eight", "ten", "twelve")
]
TABLES["zeugon"] = [
    _row([_cell("zg" + g + "g", "n0"), _cell("zg" + g + "alpha", "s3"), _cell("zg" + g + "mD", "f4"), _cell("zg" + g + "G", "f3"), _cell("zg" + g + "gap", "e1")])
    for g in ("half", "one", "onehalf", "two", "three", "four", "six", "eight")
] + [_row(["benchmark", "", "", _cell("Gpair", "i0"), _cell("gapHS", "f4")])]
TABLES["flrw"] = [
    _row([_cell("fl" + e + "mu", "n0"), _cell("fl" + e + "a", "f4"), _cell("fl" + e + "t", "s4") if e != "D" else "$0$", _cell("fl" + e + "H", "s4"),
          _cell("fl" + e + "gap", "s3"), _cell("fl" + e + "w", "s3"), _cell("fl" + e + "cs", "s3")])
    for e in ("A", "B", "C", "D", "E", "F", "G")
]
TABLES["tov"] = [
    _row([_cell("tov" + e + "mu", "f2"), _cell("tov" + e + "rho", "e3"), _cell("tov" + e + "R", "s5"), _cell("tov" + e + "M", "f4"),
          _cell("tov" + e + "c", "f4"), _cell("tov" + e + "z", "f4"), _cell("tov" + e + "Mu", "f4")])
    for e in ("A", "B", "C", "D", "E", "F", "G", "H")
]
TABLES["quint"] = [
    _row([_cell("q" + f + w + "F", "n0"), _cell("cut" + f, "f3"), _cell("q" + f + w + "wt", "f2"), _cell("q" + f + w + "delta", "g4"),
          _cell("q" + f + w + "v", "f4"), _cell("q" + f + w + "wz", "f4"), _cell("q" + f + w + "wa", "f4"), _cell("q" + f + w + "th", "f3"),
          _cell("q" + f + w + "m", "s4")])
    for f in ("A", "B", "C", "D", "E") for w in ("a", "b", "c", "d")
]

TABLES["pairspin"] = [
    _row(["$" + gv + "$", "$" + cv + "$", _cell("pb" + g + c + "Zero", "f3"), _cell("pb" + g + c + "Cen", "f3"), _cell("pb" + g + c + "Ten", "f3")])
    for g, gv in (("One", "1"), ("Two", "2")) for c, cv in (("A", "1"), ("B", "2"), ("C", "3"))
]

# ===========================================================================
# evaluation
# ===========================================================================
_TABLES: dict[str, list[list[str]]] = {}


def _table(source: str) -> list[list[str]]:
    if source not in _TABLES:
        path = ROOT / SOURCES[source]
        if not path.exists():
            raise SystemExit(f"manuscript_numbers: the result table {SOURCES[source]} does not exist; run code/scripts/run_all.sh first")
        with path.open(newline="") as fh:
            rows = [r for r in csv.reader(fh, delimiter="\t") if r and not r[0].startswith("#")]
        _TABLES[source] = rows
    return _TABLES[source]


def _number(text: str) -> float:
    """A number as the programs write it; the Wolfram programs write 1.2*^-3 and 0.5`12."""
    t = text.strip().strip('"').replace("*^", "e")
    if "`" in t:
        t = t.split("`")[0]
    return float(t)


def _same(a: str, b: str) -> bool:
    try:
        return math.isclose(_number(a), _number(b), rel_tol=1e-12, abs_tol=0.0)
    except ValueError:
        return a.strip().strip('"') == b.strip().strip('"')


_CACHE: dict[str, float] = {}


def value(alias: str) -> float:
    """The number that belongs to an alias (not rounded)."""
    if alias in _CACHE:
        return _CACHE[alias]
    if alias not in REGISTRY:
        raise SystemExit(f"manuscript_numbers: unknown alias {alias!r}")
    e = REGISTRY[alias]
    kind = e["kind"]
    if kind == "Q":
        hits = [r for r in _table(e["source"]) if r[0].strip().strip('"') == e["row"]]
        if len(hits) != 1:
            raise SystemExit(f"manuscript_numbers: alias {alias}: {len(hits)} rows named {e['row']!r} in {SOURCES[e['source']]}")
        v = _number(hits[0][1])
    elif kind == "T":
        rows = _table(e["source"])
        header = [h.strip().strip('"') for h in rows[0]]
        if e["column"] not in header:
            raise SystemExit(f"manuscript_numbers: alias {alias}: no column {e['column']!r} in {SOURCES[e['source']]}")
        col = header.index(e["column"])
        hits = [r for r in rows[1:] if all(_same(r[i], k) for i, k in enumerate(e["keys"]))]
        if len(hits) != 1:
            raise SystemExit(f"manuscript_numbers: alias {alias}: {len(hits)} rows with the keys {e['keys']} in {SOURCES[e['source']]}")
        v = _number(hits[0][col])
    elif kind == "N":
        v = float(len(_table(e["source"])) - 1)
    elif kind == "M":
        hits = [abs(_number(r[1])) for r in _table(e["source"])
                if r[0].strip().strip('"').startswith(e["begin"]) and r[0].strip().strip('"').endswith(e["end"])]
        if not hits:
            raise SystemExit(f"manuscript_numbers: alias {alias}: no row of {SOURCES[e['source']]} begins with {e['begin']!r} and ends with {e['end']!r}")
        v = max(hits)
    elif kind == "L":
        v = float(e["value"])
    elif kind == "X":
        names = {a: value(a) for a in REGISTRY if a != alias and _mentions(e["expr"], a)}
        v = float(eval(e["expr"], {"__builtins__": {}, "math": math, "max": max, "min": min, "abs": abs}, names))  # the expressions are those of this file
    else:
        raise SystemExit(f"manuscript_numbers: unknown kind {kind}")
    _CACHE[alias] = v
    return v


def _mentions(expr: str, alias: str) -> bool:
    import re
    return re.search(r"(?<![A-Za-z_.])" + alias + r"(?![A-Za-z_])", expr) is not None


def where(alias: str) -> str:
    """One line that says where the number of an alias comes from."""
    e = REGISTRY[alias]
    kind = e["kind"]
    if kind == "Q":
        return f"{SOURCES[e['source']]}, row \"{e['row']}\""
    if kind == "T":
        return f"{SOURCES[e['source']]}, row with first column(s) {', '.join(e['keys'])}, column \"{e['column']}\""
    if kind == "N":
        return f"{SOURCES[e['source']]}, number of rows"
    if kind == "M":
        return f"{SOURCES[e['source']]}, largest absolute value of the rows that begin with \"{e['begin']}\" and end with \"{e['end']}\""
    if kind == "L":
        return "not computed by a program: " + e["note"]
    return f"arithmetic: {e['expr']}   ({e['note']})"


def _round_sig(x: float, n: int) -> tuple[float, int]:
    """x rounded to n significant digits, and the number of decimals that shows them."""
    if x == 0.0:
        return 0.0, max(n - 1, 0)
    exponent = math.floor(math.log10(abs(x)))
    decimals = n - 1 - exponent
    r = round(x, decimals)
    if r != 0.0 and math.floor(math.log10(abs(r))) != exponent:      # 9.996 -> 10.0
        decimals -= 1
    return r, max(decimals, 0)


def fmt(x: float, code: str) -> str:
    """The LaTeX text of a number in one of the formats of the header."""
    plus = code.startswith("+")
    if plus:
        code = code[1:]
    if code.startswith("a"):
        x = abs(x)
        code = code[1:]
    kind, n = code[0], int(code[1:])
    if kind == "f":
        s = f"{x:.{n}f}"
    elif kind == "p":
        s = f"{100.0 * x:.{n}f}"
    elif kind == "i":
        s = f"{round(x):d}"
    elif kind == "s":
        r, d = _round_sig(x, n)
        s = f"{r:.{d}f}"
    elif kind == "n":
        s = f"{x:.10g}"
    elif kind == "g" and (x == 0.0 or abs(x) >= 1e-3):
        r, d = _round_sig(x, n)
        s = f"{r:.{d}f}"
    elif kind in ("e", "t", "g"):
        if x == 0.0:
            s = "0"
        else:
            exponent = math.floor(math.log10(abs(x)))
            mant = round(x / 10.0 ** exponent, n - 1)
            if abs(mant) >= 10.0:
                mant /= 10.0
                exponent += 1
            m = f"{mant:.{n - 1}f}"
            s = f"{m}\\times10^{{{exponent}}}"
            if kind == "t" and float(m) == 1.0:
                s = f"10^{{{exponent}}}"
    else:
        raise SystemExit(f"manuscript_numbers: unknown format {code!r}")
    if s.startswith("-") and float(s.split("\\")[0]) == 0.0 and "times" not in s:
        s = s[1:]                                               # no "-0.000"
    if plus and not s.startswith("-"):
        s = "+" + s
    return s


def main() -> int:
    out = ROOT / "reports" / "manuscript"
    out.mkdir(parents=True, exist_ok=True)
    width = max(len(a) for a in ORDER)
    with (out / "numbers_registry.tsv").open("w", newline="") as fh:
        w = csv.writer(fh, delimiter="\t", lineterminator="\n")
        w.writerow(["alias", "value", "kind", "where it comes from"])
        for a in ORDER:
            v = value(a)
            w.writerow([a, f"{v:.12e}", REGISTRY[a]["kind"], where(a)])
            print(f"{a:<{width}}  {v: .12e}  {where(a)}")
    print(f"{len(ORDER)} aliases; table: reports/manuscript/numbers_registry.tsv")
    return 0


if __name__ == "__main__":
    sys.exit(main())
