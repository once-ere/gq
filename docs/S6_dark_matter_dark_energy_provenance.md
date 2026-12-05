# Provenance of the document "Dark matter and dark energy from the dark spinor: every field of the model examined, the changed potential, and its light axial mode"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 3

## 0. What this file is

This is the provenance file of one document of PROJECT gq: the document with the title above, whose three versions are
the files `docs/S6_dark_matter_dark_energy.md`, `docs/S6_dark_matter_dark_energy.tex` and
`docs/S6_dark_matter_dark_energy.pdf`. A *provenance file* is the record of how a document came to be: who wrote it, when,
from which inputs and with which tools; where each of its statements comes from (a program, a derivation by hand, or the
published literature); the complete source code of every program, the command that runs it, and the complete output of
its execution; and what went wrong on the way and how it was corrected. This file is complete in itself: every symbol
it uses is defined in Section 4, and every program and output it speaks of is printed in Section 6.

## 1. The document

| item | value |
|:--|:--|
| title | Dark matter and dark energy from the dark spinor: every field of the model examined, the changed potential, and its light axial mode |
| what it answers | items [3] and [6] of the task of PROJECT gq, as far as they concern dark matter and dark energy (Section 2 of this file states them) |
| version described here | version 3, of 5 December 2026 (version 3 changed letters only; see the last part of Section 8 of this file) |
| what it replaces | a preliminary document of four pages on the same question, written on 4 December 2026 before the gravity part of the project existed; it was removed from the repository when this document was finished |
| author of the task and of its rules | Patrick Lee Nash, Ph.D. |
| writer of the text and of the programs | the assistant of PROJECT gq, an artificial-intelligence model (Claude, made by Anthropic), working on the author's computer at his request |
| how the three versions are made | the Markdown file is written by hand; the LaTeX file is made from it by the program `md2tex.py` of the project; the PDF file is made from the LaTeX file by pdfLaTeX, run by `latexmk` |

The files of the document and the tables written by its programs, as they were when this provenance was made (SHA-256 is
a fingerprint of the content of a file: two files with the same SHA-256 have the same content). The PDF file of the
document and the files of its four figures (`figures/fig_axial_potential`, `fig_dark_energy_w`, `fig_w0_wa`,
`fig_axial_start`, each as `.pdf` and `.png`) are not in the list, because each carries the date and time at which it was
made and so changes its fingerprint each time it is made again, although its content stays the same.

<!-- GQ:HASH docs/S6_dark_matter_dark_energy.md docs/S6_dark_matter_dark_energy.tex reports/darkenergy/axial_wolfram.tsv reports/darkenergy/results_rust.tsv reports/darkenergy/alpha_curve_rust.tsv reports/darkenergy/quintessence_rust.tsv reports/darkenergy/wz_curves_rust.tsv reports/darkenergy/results_python.tsv reports/darkenergy/results_wolfram.tsv reports/eos/eos_rust.tsv reports/gravity/results_rust.tsv reports/gravity/torsion_wolfram.tsv -->
```
docs/S6_dark_matter_dark_energy.md   (258439 bytes)
    sha256 e85a4360007d70dabf8dca3b8552c127e67416f52caecd32dfb03e1bd5c6122d
docs/S6_dark_matter_dark_energy.tex   (272072 bytes)
    sha256 2bc5cd586c26f683089a030eb043cd6808076926fbf2c163d1a44f2a8fcc9ddc
reports/darkenergy/axial_wolfram.tsv   (2021 bytes)
    sha256 f2c78d6100ec167c7dc2525b841fba9af034880f6ad79dd6e562ad3a806c78d3
reports/darkenergy/results_rust.tsv   (9224 bytes)
    sha256 9714e8dd73b402015e67db2edd81066f49fedfc830f20e7d0ae0b2fd1afed5f3
reports/darkenergy/alpha_curve_rust.tsv   (2481 bytes)
    sha256 51e5709d0b57386a2f821fd15403ab6aa0935f4f1b768b0604cce40c752c7305
reports/darkenergy/quintessence_rust.tsv   (1764 bytes)
    sha256 2eb39c931f4893fb3729102cb3aa7ed8f8d4821e8848ce46a698584afc456e49
reports/darkenergy/wz_curves_rust.tsv   (17838 bytes)
    sha256 28af4f0b54d6977c3fd23471e8cff1793b7a060c1e8297d3aa4aae729d9987f8
reports/darkenergy/results_python.tsv   (9773 bytes)
    sha256 808d5458ef8bed889e23afcc87267c8d5a0cc9119f97f678ff6bad59071d78ff
reports/darkenergy/results_wolfram.tsv   (1918 bytes)
    sha256 71327327c08caa2bdbdae0d08f656479975e4d171d74d0a775e55a07d9cf4ff6
reports/eos/eos_rust.tsv   (767 bytes)
    sha256 6b22fac36da979d6f09920fca38cc2f334ae358ac7805d1c47ab7555839b68ec
reports/gravity/results_rust.tsv   (5475 bytes)
    sha256 d3efb0b251388a7142ef6ad9dc677aa683181d71871c51a2b84489092eb7e6f4
reports/gravity/torsion_wolfram.tsv   (1879 bytes)
    sha256 34f9c0c793753ef4f297771a4a57e906f3f60c364ac5da710c33ac3d3aef647b
```
<!-- GQ:END -->

The command that makes the `.tex` and the `.pdf` from the `.md` (given from the top folder of the repository):

```
code/scripts/build_doc.sh docs/S6_dark_matter_dark_energy.md
```

It first makes the listings and outputs printed inside the document identical to the files of the repository (program
`fill_blocks.py`), then converts the Markdown to LaTeX (program `md2tex.py`), then runs `latexmk -pdf` with a time limit of
360 seconds, and reports errors, undefined references and lines that are too wide.

## 2. What was asked (the parts of the task that the document answers)

In the words of this file, not of the task. **Item [3], last part.** The self-interaction potential of the dark spinor
must break the gauge symmetry spontaneously, and the new gauge boson called the zeugon must mediate the pairing of dark
spinors and their condensation into a superfluid of spin zero. Then: analyse every viable identification of dark matter
and of dark energy with any or all of the new fields (the superfluid, the new Goldstone bosons, even the zeugon); and if
no viable identification of dark matter and dark energy exists, choose a new potential or a new gauge group.
**Item [6].** Give this analysis again in full, with documentation, provenance and source code.

**Readings.** (i) "Viable" is read as: not contradicted by what is observed, with the conditions stated; it is not read as
"proved to be the dark matter". (ii) The instruction to choose a new potential "if no viable identifications of dark
matter and dark energy exist" is read as applying when either of the two has no candidate; with the first potential
dark matter has candidates and dark energy has none, so the potential was changed. (iii) The gauge group was not
changed, because the change of the potential was enough.

## 3. Inputs

| input | what it was used for |
|:--|:--|
| the task of PROJECT gq, a message of the author of 4 December 2026 | what is asked; the rules |
| the model of the project: the dark spinor and its gauge group; the first potential with the benchmark values $m_{\rm ds}=0.05$ and $G_{\rm P}=30$ (units of the cutoff); the pairing model with the benchmark values $\mu_{\rm N}=0.6$ and $G_{\rm pair}=12$ | Section 2 of the document restates all of it; its numbers are recomputed by the programs of this file |
| the gravity results of the project: the equations of hydrostatic equilibrium and the torsion contact term | Sections 4.1 and 4.3 of the document; recomputed by the programs `gravity` and `check_torsion.wls` printed here |
| the internet, on 5 December 2026 (table below) | the observational values and limits |

**What was read on the internet, and how.** The assistant used a search tool and a browser. Nothing was downloaded. For
each source the table says what was actually read; no paper was read in full.

| source | what was read | what was taken from it |
|:--|:--|:--|
| DES Collaboration, arXiv:2605.27221 (2026) | the abstract, on the page of the preprint server | the two rows of the table of Section 6.4 of the document |
| Planck Collaboration, Astron. Astrophys. 641, A6 (2020), arXiv:1807.06209 | the abstract | $H_0=67.4$ km/s/Mpc, $\Omega_{\rm mat}=0.315$, $\Omega_{\rm cdm}\,(H_0/(100\ {\rm km/s/Mpc}))^2=0.120$, and $2.99\pm0.17$ for the number of kinds of neutrinos |
| L. Ackerman and others, arXiv:0810.5126, Phys. Rev. D 79, 023519 (2009) | the abstract | a long-range dark force must be weaker than about $10^{-4}$ for particles of 1000 GeV |
| P. Agrawal and others, arXiv:1610.04611, J. Cosmol. Astropart. Phys. 05 (2017) 022 | the abstract | that bound is much weaker than first thought |
| M. Garny, M. Sandora and M. S. Sloth, arXiv:1511.03278, Phys. Rev. Lett. 116, 101302 (2016) | the abstract | dark matter that interacts by gravity alone and is heavier than about one hundredth of the Planck mass is ruled out when produced by gravity |
| J. Alvey and others, arXiv:2010.03572 | the summary given by the search tool | the bound $m\ge0.13$ keV (95 per cent confidence) for fermions as dark matter |
| K. K. Rogers and H. V. Peiris, arXiv:2007.12705 | the summary given by the search tool | the lower limit $2\times10^{-20}$ eV for very light bosons as dark matter |
| N. Dalal and A. Kravtsov, arXiv:2203.05750 | the summary given by the search tool | the lower limit $3\times10^{-19}$ eV |
| P. Montero-Camacho and others, J. Cosmol. Astropart. Phys. 08 (2019) 031, and later works | the summary given by the search tool | the range of masses in which compact objects are not excluded as dark matter; the summary said that the limits are disputed |

All other works that the document lists under "References" were **not opened**; what the document says about them
comes from the assistant's knowledge of the literature.

## 4. Symbols used in this file

Units: $c=\hbar=1$; masses and momenta of the model in units of the momentum cutoff $\mathsf k_{\max}$.

| symbol | meaning |
|:--|:--|
| $\Psi$ | the dark spinor: a quantized fermion field with eight anticommuting components (a four-component Dirac spinor that is a doublet of dark isospin, with the members $(+)$ and $(-)$) |
| $\gamma^\mu$, $\gamma^{\rm ch}$, $\tau_\iota$ | the Dirac matrices; the chirality matrix $i\gamma^0\gamma^1\gamma^2\gamma^3$; the Pauli matrices acting on dark isospin |
| $S_\iota$, $P_\iota$ | the bilinears $\bar\Psi(1_4\otimes\tau_\iota)\Psi$ and $\bar\Psi(i\gamma^{\rm ch}\otimes\tau_\iota)\Psi$ |
| $m_{\rm ds}$, $G_{\rm P}$ | the mass parameter and the quartic coupling of the potential of the dark spinor; version 1 of the potential is $m_{\rm ds}\bar\Psi\Psi-\tfrac12G_{\rm P}\sum_\iota P_\iota^2$, version 2 is $m_{\rm ds}\bar\Psi\Psi-\tfrac12G_{\rm P}\sum_\iota(S_\iota^2+P_\iota^2)$ |
| $\Xi^\iota$, $\Upsilon^\iota$ | the scalar and the pseudoscalar order parameter, $-G_{\rm P}\langle S_\iota\rangle$ and $-G_{\rm P}\langle P_\iota\rangle$ |
| $\upsilon_\star$, $m_\star$ | the length of the order parameter in the vacuum; the mass $\sqrt{m_{\rm ds}^2+\upsilon_\star^2}$ of the dark spinor |
| $I_1$, $I_2$ | the loop integrals $\int\frac{d^4k}{(2\pi)^4}(k^2+M^2)^{-1}$ and $\int\frac{d^4k}{(2\pi)^4}(k^2+M^2)^{-2}$ with the cutoff $\vert k\vert\le\mathsf k_{\max}$ |
| $\beta_{\rm A}$, $\alpha_{\rm A}$, $\vartheta_{\rm A}$ | the angle of the axial transformation $\Psi\to\exp(i\beta_{\rm A}\gamma^{\rm ch}\otimes1_2)\Psi$; the angle between the scalar and the pseudoscalar order parameter, which changes by $2\beta_{\rm A}$; the axial angle $2\alpha_{\rm A}$ |
| $f_{\rm A}$, $m_{\rm A}$, $V_{\rm A0}$ | the decay constant of the axial angle; the mass of the axial mode $f_{\rm A}\vartheta_{\rm A}$; the height of its potential $\tfrac12V_{\rm A0}(1+\cos\vartheta_{\rm A})$ |
| $F_{\rm A}$, $\delta_{\rm A}$ | $f_{\rm A}$ divided by the reduced Planck mass; the displacement of $\vartheta_{\rm A}$ from the top of its potential at the start |
| $M_{\rm Pl}$, $\bar M_{\rm Pl}$, $\kappa_{\rm E}$ | the Planck mass $G_{\rm Newton}^{-1/2}$; the reduced Planck mass $M_{\rm Pl}/\sqrt{8\pi}$; $\kappa_{\rm E}=8\pi G_{\rm Newton}$ |
| $H_0$, $\Omega_{\rm mat}$, $w_{\rm de}$, $w_0$, $w_a$ | the Hubble rate today; the present density of matter in units of the critical density; the equation of state of the dark energy, and the two numbers of its straight-line description $w_0+w_a(1-a_{\rm FL})$, where $a_{\rm FL}$ is the scale factor of the universe (1 today) |
| $\mu_{\rm N}$, $\Delta_0$, $G_{\rm pair}$ | the chemical potential of dark fermion number; the gap of the superfluid of pairs; the pairing coupling |
| $g_{\rm I}$, $g_{\rm N}$ | the gauge couplings of dark isospin and of dark fermion number |
| $\mathcal Y^\pm$, $m_{\mathcal Y}$ | the two gauge bosons of dark isospin that become massive, and their mass; the third, massless one is the zeugon |
| A1 to A9, T0a to T7 | names of the checks made by the two Wolfram programs of Sections 6.2 and 6.8 |

## 5. Every statement of the document and the evidence for it

| statement of the document | section | evidence |
|:--|:--|:--|
| the benchmark values of the first breaking: $\upsilon_\star=0.425417$, $m_\star=0.428345$, energy $-5.834\times10^{-4}$ | 2, 4.1 | the Rust program `darkenergy` (lines "I.3 m_ds = 0.05" of its output: the bottom of the potential of version 2 is the vacuum of version 1) |
| the benchmark values of the superfluid, the table of its equation of state, $V_{\rm cond}=-1.154\times10^{-4}$ | 2, 4.1, 4.2 | the Rust program `eos`; it checks $n_{\rm N}=dP_{\rm E}/d\mu_{\rm N}$ and the speed of sound two ways |
| the cosmological numbers of Section 3 in electron volts | 3 | the Python program, part III, from the constants typed in its source |
| the torsion contact term $+\tfrac{3}{16}\kappa_{\rm E}\mathcal J_{\rm ax}\cdot\mathcal J_{\rm ax}$, the vacuum expectation value $32m_\star^2I_1^2$ | 4.1 | checks T4, T5, T6 (exact); the step from them to the energy shift $-\tfrac{3}{32}\kappa_{\rm E}m_\star^2/G_{\rm P}^2$ is three lines of arithmetic in the text, with the gap equation |
| a vacuum energy counts as dark energy only if positive; the zero of the energy is not fixed | 4.1 | a statement of principle, argued in the text |
| the gas of dark spinors becomes cold; its Fermi velocity and equation of state today for four masses | 4.2 | the Python program, part III |
| the phase-space estimate $m_\star\ge0.30$ keV | 4.2 | the Python program computes the Lane-Emden function of index $3/2$ and the constant $22.967$; the mass and radius of the galaxy ($10^7$ solar masses, 300 parsec) are round numbers **chosen by the assistant from its knowledge**; the published bound is from the search summary |
| the gap is negligible at cosmic density | 4.2 | the fall of the gap in the table of the Rust program `eos`, extrapolated with the form $\exp(-0.58\,\mathsf k_{\max}/\mathsf k_{\rm F})$ fitted to its last two rows; **an extrapolation** over many orders of magnitude |
| the collision bound and its scaling with the mass | 4.2 | the two abstracts; the scaling is one line of algebra in the text; the number for 1 keV is an extrapolation and is called so |
| the bound on $g_{\rm N}$ from the repulsion of two dark spinors | 4.2 | one line of algebra; the numbers by the Python program |
| a homogeneous universe cannot carry a net charge of a massless gauge field | 4.2 | a standard argument (Gauss's law), stated in the text; **not computed** |
| production by gravity alone is ruled out above about one hundredth of the Planck mass | 4.2, 8 | the abstract of Garny, Sandora and Sloth; the paper was not read, and the document does not check whether its assumptions hold for the dark spinor |
| the equations of hydrostatic equilibrium | 4.3 | **quoted** (the standard equations) |
| the largest mass $1.2407$ and its radius $13.486$, the unpaired value $1.4809$ | 4.3 | the Rust program `gravity`; its internal checks (the dilute limit against the Lane-Emden solution, the unpaired largest mass against the value of Oppenheimer and Volkoff) are in its output |
| the masses and radii of the balls in solar masses and metres; the bound on $g_{\rm N}$ | 4.3 | the Python program, which has the numbers $1.240691$ and $13.486398$ typed in from the output of the program `gravity` |
| the limits on compact objects from microlensing | 4.3 | the search summary; the document gives the range of published values |
| $\Delta N_{\rm eff}=4.403\,\xi_{\mathcal Z}^4$ and $\xi_{\mathcal Z}\le0.505$ | 4.4 | the Python program; the formula is the standard one for a gas of massless bosons with two polarization states |
| $m_{\mathcal Y}=2g_{\rm I}\upsilon_\star\sqrt{I_2}$; the bosons $\mathcal Y^\pm$ are stable for $g_{\rm I}<12.5$ | 4.4 | the kinetic term of the Goldstone modes from check A8; the stability is an argument from the conservation of the zeugon charge and of dark fermion number, in the text |
| the amplitude mode has the mass $2\upsilon_\star$ | 4.5 | check A8 |
| the axial transformation and what it does to the bilinears | 5.1 | check A1 (exact, with the $8\times8$ matrices) |
| the mass spectrum for arbitrary order parameters | 5.2 | checks A2 (twelve exact random cases) and A2s (symbols, order parameters in one plane) |
| the flat direction, the energy $-6.0456\times10^{-4}$, the cost of non-parallel order parameters | 5.2 | the Rust program `darkenergy`, lines I.1 and I.2 |
| the potential of the angle, $8I_2m_{\rm ds}^2\upsilon_\star^2\cos^2\alpha_{\rm A}$ | 5.3 | checks A3, A4, A5 (exact); the comparison with the full potential for three values of $m_{\rm ds}$ by the Rust program (lines I.3); the Python program (Gauss-Legendre quadrature) and the Wolfram program (adaptive quadrature) recompute the case $m_{\rm ds}=0.005$ and agree to $10^{-11}$ |
| the vacuum of version 2 is the vacuum of version 1 | 5.3 | the minimum of the potential of the angle is at $\alpha_{\rm A}=\pi/2$ (checks A3, A4 and the Rust program) |
| the one-loop Lagrangian of a fluctuation, and the table of the masses of the collective modes | 5.4 | the traces: check A8 (exact, arbitrary momenta, no expansion); the steps from the trace to the Lagrangian (the rotation to Euclidean momenta, the shift of the integration variable, the use of the gap equation) are **done by hand in the text** |
| $m_{\rm A}=2m_{\rm ds}$ | 5.4 | check A8; check A7 (the same from the correlation function of the axial current and the potential of the angle); numerically by the Rust program (lines I.4: $0.99999998$) and by the Python program for $m_{\rm ds}=0.005$ |
| $f_{\rm A}=\upsilon_\star\sqrt{I_2}=0.034411$ | 5.4 | checks A6 to A8; the number by the three numerical programs (agreement $10^{-13}$ and $5\times10^{-9}$) |
| the equations of the axial mode in the expanding universe | 6.1 | **quoted** (the standard equations of a scalar field in a Friedmann-Lemaitre-Robertson-Walker universe), rewritten in the variables of the document by hand |
| the starting velocity | 6.1 | derived by hand in this file, Section 7, item 4 |
| the table of twenty expansion histories | 6.2 | the Rust program (every entry); the Python and the Wolfram program integrate the five cases with present equation of state $-0.82$ again with other methods and agree to $8\times10^{-8}$ in $w_{\rm de}$ and $1.2\times10^{-8}$ in $\mathsf h^2$ |
| the two checks of the method | 6.2 | the Rust program, lines II.0 |
| the table in ordinary units; the chances | 6.3 | the Python program, part III |
| the observational values | 6.4 | the abstract of the DES Collaboration (2026) |
| the numbers of standard deviations; the ratios $\mathsf c$ | 6.4 | arithmetic by hand from the table of Section 6.2 and the observational values, without the correlation of the errors |
| the axial mode can never have $w_{\rm de}<-1$ | 6.4 | from the formula for $w_{\rm de}$: numerator and denominator differ by twice the positive potential |
| the four costs | 6.5 | the tables of Sections 6.2 and 6.3; the remark on instantons is marked as a remark (the number $0.75$ is computed by the Python program from the stated formula) |
| the torsion pairing strength $14.1\,(\mathsf k_{\max}/M_{\rm Pl})^2$ | 6.5 | check T7 for the spin structure; the factor between a contact potential and the pairing coupling is derived by hand (Section 7, item 6); **an estimate** |
| the oscillating field is cold matter; the formula for $\Omega_{\rm A}$ | 7 | check A9 (the exact solution in the radiation era and its late-time energy); the step to $\Omega_{\rm A}$ by hand in the text; the numbers by the Python program |
| the published lower limits on the mass | 7 | the search summaries |
| the three pictures and the table of all identifications | 8, 9 | they collect the results above |

## 6. The programs: source code, commands, outputs and execution records

### 6.1 Tools, and how to compile and run

<!-- GQ:TOOLS -->
```
operating system
    version  macOS 27.2.1, Darwin 27.2.0, arm64
    path     -
WolframScript
    version  WolframScript 1.14.0 for Mac OS X ARM (64-bit)
    path     /Applications/WolframScript.app/Contents/MacOS/wolframscript
Wolfram kernel
    version  15.0.1 for Mac OS X ARM (64-bit) (July 2, 2026)
    path     /Applications/Wolfram.app/Contents/MacOS/WolframKernel
Rust compiler
    version  rustc 1.100.1 (20ddd0171 2026-11-25)
    path     /Users/nsh/.cargo/bin/rustc
Cargo
    version  cargo 1.100.1 (3acc79c0c 2026-11-05)
    path     /Users/nsh/.cargo/bin/cargo
Python
    version  Python 3.15.2
    path     /opt/homebrew/bin/python3
pdfTeX
    version  pdfTeX 3.141592653-2.6-1.40.29 (TeX Live 2026)
    path     /Library/TeX/texbin/pdflatex
latexmk
    version  Latexmk, John Collins, 9 March 2026. Version 4.88
    path     /Library/TeX/texbin/latexmk
timeout
    version  timeout (GNU coreutils) 9.12
    path     /opt/homebrew/opt/coreutils/libexec/gnubin/timeout
```
<!-- GQ:END -->

The commands, given from the top folder of the repository of the project (the folder that contains the folder `code`), in
this order, because the Python program and the Wolfram program `darkenergy.wls` read the tables that the Rust program
`darkenergy` writes:

```
code/scripts/wolfram_run.sh code/wolfram/check_axial.wls
(cd code/rust/darkenergy && cargo run --release)
python3 code/python/darkenergy.py
code/scripts/wolfram_run.sh code/wolfram/darkenergy.wls
(cd code/rust/eos && cargo run --release)
(cd code/rust/gravity && cargo run --release)
code/scripts/wolfram_run.sh code/wolfram/check_torsion.wls
```

All programs of the project are executed together, and their executions recorded, by the script `run_all.sh` printed
here; the execution records of this section were written by it. No program may run longer than 360 seconds.

<!-- GQ:FILE code/scripts/run_all.sh -->
File `code/scripts/run_all.sh`:

```
lines    125
bytes    8764
sha256   d7673a7982c782408a5c09529cf45ceb7720aa0d4a33256cceeb6ad23ac636f9
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# run_all.sh -- PROJECT gq: execute every program of the repository and record
# the execution (rule 9 of the project: the code must be executed, with
# provenance).
#
# For each program the script records, in the table reports/runs/RUNS.tsv,
#   name, language, command, started_utc, seconds, exit_code, sha256_stdout
# and keeps the complete standard output (and error output) of the run in
# reports/runs/<name>.out.txt.  Before anything is started, the script
# check_wolfram_lock.sh makes sure that no program of the repository can start a
# Wolfram kernel other than the one of /Applications/Wolfram.app; if that check
# fails, nothing is run.  Each program is limited to 360 seconds (rule 0:
# stop signal at 360 s, kill signal 10 s later).  Wolfram programs are run by
# code/scripts/wolfram_run.sh, i.e. with /Applications/WolframScript.app and
# /Applications/Wolfram.app.  Rust programs are compiled first (the compile
# time is not part of the recorded run time).
#
# The script also writes reports/runs/TOOLS.tsv: the tools that were used
# (operating system, Wolfram programs, Rust, Python, LaTeX) with their versions
# and the files they are run from, as found at the time of the run.
#
# USE (from any folder):   code/scripts/run_all.sh
# The order matters in eight places: superfluid_wolfram reads the table written
# by superfluid_rust; gravity_python and gravity_wolfram read the results
# written by gravity_rust; darkenergy_python and darkenergy_wolfram read the
# results written by darkenergy_rust; modes_python and modes_wolfram read the
# results written by modes_rust; pair_forces_rust and pair_forces_python read
# the tables of the first breaking (written by dark_breaking_rust and
# dark_breaking_python), and pair_forces_python compares itself with the table
# written by pair_forces_rust; pair_spin1_python and pair_spin1_wolfram compare
# themselves with the table written by pair_spin1_rust (which reads the table of
# dark_breaking_rust); pair_bound_python and pair_bound_wolfram compare
# themselves with the tables written by pair_bound_rust, and pair_bound_wolfram
# draws its figures from them; and the four programs of the manuscript come
# last, in this order: manuscript_numbers reads the result tables of all other
# programs and writes the registry of the numbers of the manuscript,
# manuscript_figures reads the result tables and that registry and draws the
# thirteen figures, manuscript_make puts the numbers into the text, and
# manuscript_symbols lists every letter of that text and of the other documents
# (for rule 8).
# -----------------------------------------------------------------------------
set -uo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$root"
mkdir -p reports/runs
tsv=reports/runs/RUNS.tsv
printf 'name\tlanguage\tcommand\tstarted_utc\tseconds\texit_code\tsha256_stdout\n' > "$tsv"
fail=0
# ---- before anything is started: only the two Wolfram applications of /Applications may be used ----
code/scripts/check_wolfram_lock.sh || { echo "run_all: stopped, nothing was run"; exit 1; }
# ---- the tools and their versions --------------------------------------------
tools=reports/runs/TOOLS.tsv
WSBIN="/Applications/WolframScript.app/Contents/MacOS/wolframscript"
WKBIN="/Applications/Wolfram.app/Contents/MacOS/WolframKernel"
tool() { printf '%s\t%s\t%s\n' "$1" "$2" "$3" >> "$tools"; }
printf 'tool\tversion\tpath\n' > "$tools"
tool "operating system"  "$(sw_vers -productName) $(sw_vers -productVersion), $(uname -sr), $(uname -m)" "-"
tool "WolframScript"     "$("$WSBIN" -version 2>&1 | head -1)" "$WSBIN"
tool "Wolfram kernel"    "$(timeout -k 10 360 "$WSBIN" -local "$WKBIN" -code '$Version' 2>&1 | head -1)" "$WKBIN"
tool "Rust compiler"     "$(rustc --version)" "$(command -v rustc)"
tool "Cargo"             "$(cargo --version)" "$(command -v cargo)"
tool "Python"            "$(python3 --version 2>&1)" "$(command -v python3)"
tool "pdfTeX"            "$(pdflatex --version | head -1)" "$(command -v pdflatex)"
tool "latexmk"           "$(latexmk -v 2>&1 | grep -m1 -i version)" "$(command -v latexmk)"
tool "timeout"           "$(timeout --version | head -1)" "$(command -v timeout)"
# ---- the programs -------------------------------------------------------------
run() {
  local name="$1" lang="$2" cmd="$3"
  local out="reports/runs/$name.out.txt" t0 t1 rc started
  started="$(date -u +%Y-%m-%dT%H:%M:%SZ)"; t0=$(date +%s)
  bash -c "$cmd" > "$out" 2>&1; rc=$?
  t1=$(date +%s)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$lang" "$cmd" "$started" "$((t1-t0))" "$rc" "$(shasum -a 256 "$out" | cut -d' ' -f1)" >> "$tsv"
  printf '%-26s %-8s %4ss  exit %s\n' "$name" "$lang" "$((t1-t0))" "$rc"
  [ "$rc" -ne 0 ] && fail=1
  return 0
}
# compile the Rust programs (not timed as runs)
for c in lord_check dark_breaking superfluid eos gravity darkenergy modes pair_forces pair_spin1 pair_bound algebra_check; do
  (cd "code/rust/$c" && timeout -k 10 360 cargo build --release -q) || { echo "build failed: $c"; fail=1; }
done
W="code/scripts/wolfram_run.sh"
run lord_part1_wolfram      Wolfram "$W code/wolfram/check_lord_part1.wls"
run lord_part2_wolfram      Wolfram "$W code/wolfram/check_lord_part2.wls"
run lord_dictionary_wolfram Wolfram "$W code/wolfram/check_lord_dictionary.wls"
run lord_check_rust         Rust    "cd code/rust/lord_check && timeout -k 10 360 cargo run --release -q"
run dark_algebra_wolfram    Wolfram "$W code/wolfram/check_dark_sector.wls"
run dark_breaking_rust      Rust    "cd code/rust/dark_breaking && timeout -k 10 360 cargo run --release -q"
run dark_breaking_python    Python  "timeout -k 10 360 python3 code/python/dark_breaking.py"
run dark_breaking_wolfram   Wolfram "$W code/wolfram/dark_breaking.wls"
run superfluid_rust         Rust    "cd code/rust/superfluid && timeout -k 10 360 cargo run --release -q"
run superfluid_python       Python  "timeout -k 10 360 python3 code/python/superfluid.py"
run superfluid_wolfram      Wolfram "$W code/wolfram/superfluid.wls"
run eos_rust                Rust    "cd code/rust/eos && timeout -k 10 360 cargo run --release -q"
run gravity_flrw_wolfram    Wolfram "$W code/wolfram/check_gravity_flrw.wls"
run gravity_coupling_wolfram Wolfram "$W code/wolfram/check_gravity_coupling.wls"
run gravity_metrics_wolfram Wolfram "$W code/wolfram/check_gravity_metrics.wls"
run torsion_wolfram         Wolfram "$W code/wolfram/check_torsion.wls"
run gravity_rust            Rust    "cd code/rust/gravity && timeout -k 10 360 cargo run --release -q"
run gravity_python          Python  "timeout -k 10 360 python3 code/python/gravity.py"
run gravity_wolfram         Wolfram "$W code/wolfram/gravity.wls"
run axial_wolfram           Wolfram "$W code/wolfram/check_axial.wls"
run darkenergy_rust         Rust    "cd code/rust/darkenergy && timeout -k 10 360 cargo run --release -q"
run darkenergy_python       Python  "timeout -k 10 360 python3 code/python/darkenergy.py"
run darkenergy_wolfram      Wolfram "$W code/wolfram/darkenergy.wls"
run modes_rust              Rust    "cd code/rust/modes && timeout -k 10 360 cargo run --release -q"
run modes_python            Python  "timeout -k 10 360 python3 code/python/modes.py"
run modes_wolfram           Wolfram "$W code/wolfram/modes.wls"
run pair_forces_wolfram     Wolfram "$W code/wolfram/check_pair_forces.wls"
run pair_forces_rust        Rust    "cd code/rust/pair_forces && timeout -k 10 360 cargo run --release -q"
run pair_forces_python      Python  "timeout -k 10 360 python3 code/python/pair_forces.py"
run pair_spin1_rust         Rust    "cd code/rust/pair_spin1 && timeout -k 10 360 cargo run --release -q"
run pair_spin1_python       Python  "timeout -k 10 360 python3 code/python/pair_spin1.py"
run pair_spin1_wolfram      Wolfram "$W code/wolfram/check_pair_spin1.wls"
run pair_bound_rust         Rust    "cd code/rust/pair_bound && timeout -k 10 360 cargo run --release -q"
run pair_bound_python       Python  "timeout -k 10 360 python3 code/python/pair_bound.py"
run pair_bound_wolfram      Wolfram "$W code/wolfram/pair_bound.wls"
run manuscript_algebra_rust Rust    "cd code/rust/algebra_check && timeout -k 10 360 cargo run --release -q"
run manuscript_algebra_wolfram Wolfram "$W code/wolfram/check_manuscript_algebra.wls"
run manuscript_numbers_python Python "timeout -k 10 360 python3 code/python/manuscript_numbers.py"
run manuscript_figures_wolfram Wolfram "$W code/wolfram/manuscript_figures.wls"
run manuscript_make_python  Python  "timeout -k 10 360 python3 code/python/manuscript_make.py"
run manuscript_symbols_python Python "timeout -k 10 360 python3 code/python/manuscript_symbols.py"
echo "table: $tsv"
exit $fail
~~~~
<!-- GQ:END -->

The Wolfram programs are started only by this script, which names the two applications of the folder `/Applications`
that the rules of the project prescribe, and stops a program after 360 seconds:

<!-- GQ:FILE code/scripts/wolfram_run.sh -->
File `code/scripts/wolfram_run.sh`:

```
lines    31
bytes    1832
sha256   19135d1cdde239282877d98cf596ca225b59bc05ffade2e5c3cb52602296d948
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# wolfram_run.sh -- PROJECT gq: run a Wolfram Language program with exactly the
# applications that rule 0 of the project prescribes:
#     /Applications/WolframScript.app   (the program wolframscript)
#     /Applications/Wolfram.app         (the Wolfram kernel)
# and with the time limit of the same rule: the stop signal after 360 seconds
# and the kill signal 10 seconds later (a kernel can ignore the stop signal).
#
# WHY THIS SCRIPT EXISTS.  The program wolframscript, called without the name
# of a kernel, chooses a kernel by itself (its help text: "the most recent
# version of the Wolfram Language found on the local system").  On the project
# computer that choice does not fall on /Applications/Wolfram.app but on another
# copy, which the owner of the computer has declared off limits: it must never
# be started, read or listed.  So the bare command "wolframscript" must NEVER be
# used in this project.  This script names both applications by their full
# paths: the option -local with the path of the kernel selects the kernel of
# /Applications/Wolfram.app.  Every Wolfram program of the project also checks
# $InstallationDirectory and stops if it is not "/Applications/Wolfram.app/Contents".
#
# USE (from any folder):   code/scripts/wolfram_run.sh code/wolfram/NAME.wls
# -----------------------------------------------------------------------------
set -euo pipefail
WS="/Applications/WolframScript.app/Contents/MacOS/wolframscript"
WK="/Applications/Wolfram.app/Contents/MacOS/WolframKernel"
if [ ! -x "$WS" ] || [ ! -x "$WK" ]; then
  echo "wolfram_run: $WS or $WK is missing; rule 0 of PROJECT gq cannot be met" >&2
  exit 4
fi
cd "$(dirname "$0")/../.."
exec timeout -k 10 360 "$WS" -local "$WK" -file "$1"
~~~~
<!-- GQ:END -->

This script, run before the programs, makes sure that no file of the repository can start a Wolfram program in any
other way:

<!-- GQ:FILE code/scripts/check_wolfram_lock.sh -->
File `code/scripts/check_wolfram_lock.sh`:

```
lines    51
bytes    3371
sha256   67cb09da3558c7c4c0bd07c38c1d463c0732df231be796a76d70aecea28aec75
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# check_wolfram_lock.sh -- PROJECT gq: make sure that no file of the repository
# can start a Wolfram kernel other than the one of /Applications/Wolfram.app.
#
# WHY.  Rule 0 of the project allows two Wolfram applications only:
#     /Applications/WolframScript.app   and   /Applications/Wolfram.app .
# The program wolframscript, called without the name of a kernel, chooses a
# kernel by itself ("the most recent version of the Wolfram Language found on
# the local system", in the words of its own help text).  On the computer of the
# project that choice fell on another copy of the Wolfram application, which the
# owner of the computer has declared off limits: it must never be started, read
# or listed.  This script therefore refuses the repository if any of its
# programs could start a kernel that is not named explicitly.
#
# WHAT IT CHECKS (it only reads files of the repository; it starts nothing):
#   1. no Wolfram program (code/wolfram/*.wls) begins with a "#!" line, so that
#      none can be started as a command;
#   2. every Wolfram program contains the test of $InstallationDirectory that
#      stops it on any kernel other than the one of /Applications/Wolfram.app;
#   3. in the shell scripts (code/scripts/*.sh) every line that starts the
#      program wolframscript gives it the option -local with the kernel of
#      /Applications/Wolfram.app.
# EXIT CODE: 0 if all three hold, 1 otherwise.
# USE (from any folder):   code/scripts/check_wolfram_lock.sh
# -----------------------------------------------------------------------------
set -uo pipefail
cd "$(dirname "$0")/../.."
bad=0
for f in code/wolfram/*.wls; do
  if [ "$(head -c 2 "$f")" = "#!" ]; then echo "LOCK: $f begins with #! and could be started as a command"; bad=1; fi
  if ! grep -q 'If\[\$InstallationDirectory =!= "/Applications/Wolfram.app/Contents"' "$f"; then
    echo "LOCK: $f does not test the kernel"; bad=1; fi
done
for f in code/scripts/*.sh; do
  # lines that run the program: they contain the variable that holds its path ("$WS" or "$WSBIN") followed by an option
  while IFS= read -r line; do
    case "$line" in
      *'-version'*) ;;                                   # prints the version of WolframScript; starts no kernel
      *'-local "$WK"'*|*'-local "$WKBIN"'*) ;;           # the kernel is named
      *) echo "LOCK: $f starts wolframscript without naming the kernel: $line"; bad=1 ;;
    esac
  done < <(grep -E '"\$(WS|WSBIN)" +-' "$f" | grep -v '^[[:space:]]*#')
  # the bare command must not be used at all
  if grep -E '(^|[;&|(] *|timeout[^#]* )wolframscript +-' "$f" | grep -v '^[[:space:]]*#' | grep -q .; then
    echo "LOCK: $f uses the bare command wolframscript"; bad=1; fi
done
grep -q '^WK="/Applications/Wolfram.app/Contents/MacOS/WolframKernel"$' code/scripts/wolfram_run.sh || { echo "LOCK: wolfram_run.sh does not name the kernel of /Applications/Wolfram.app"; bad=1; }
grep -q '^WS="/Applications/WolframScript.app/Contents/MacOS/wolframscript"$' code/scripts/wolfram_run.sh || { echo "LOCK: wolfram_run.sh does not name the wolframscript of /Applications/WolframScript.app"; bad=1; }
if [ "$bad" -eq 0 ]; then echo "check_wolfram_lock: only /Applications/WolframScript.app and /Applications/Wolfram.app can be started"; fi
exit $bad
~~~~
<!-- GQ:END -->

### 6.2 The Wolfram program `check_axial.wls` (checks A1 to A9)

<!-- GQ:FILE code/wolfram/check_axial.wls -->
File `code/wolfram/check_axial.wls`:

```
lines    179
bytes    16442
sha256   8b0703edde06ab0ac27c9b7ba1f0182dd762dcff324ce13ff0b94baf20190aa3
```

~~~~
(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_axial.wls -- PROJECT gq, items [3] and [6]: the second version of the
   potential of the dark spinor and its axial symmetry, checked in exact algebra.

   THE POTENTIAL (version 2).  With the dark spinor Psi (8 components: Dirac index slower, dark isospin faster),
   Psibar = Psi^dagger (gamma^0 (x) 1_2), the Pauli matrices tau_iota on dark isospin and the chirality matrix
   gammaCh = i gamma^0 gamma^1 gamma^2 gamma^3:
       S_iota = Psibar (1_4 (x) tau_iota) Psi          (scalar isovector)
       P_iota = Psibar (i gammaCh (x) tau_iota) Psi    (pseudoscalar isovector)
       V2 = m_ds Psibar Psi - (G_P/2) Sum_iota ( S_iota^2 + P_iota^2 ).
   Version 1 of the project had the P terms only.
   THE AXIAL TRANSFORMATION:  Psi -> R Psi, R = exp(i alpha gammaCh (x) 1_2); then Psibar -> Psibar R (because gammaCh
   anticommutes with gamma^0), and a bilinear Psibar X Psi becomes Psibar (R X R) Psi.
   MEAN FIELD.  Constant order parameters Sigma_iota (for S) and Upsilon_iota (for P) give the mass matrix
       Mop = m 1_8 + Sigma.tau (on isospin) + i gammaCh (x) Upsilon.tau .

   THE CHECKS
     A1  R gamma^mu R = gamma^mu (the kinetic term is invariant);  R (1 (x) tau) R = cos(2 alpha) (1 (x) tau) + sin(2 alpha) (i gammaCh (x) tau);
         R (i gammaCh (x) tau) R = cos(2 alpha) (i gammaCh (x) tau) - sin(2 alpha) (1 (x) tau):  (S, P) turn by the angle
         2 alpha, so S^2 + P^2 and with it the quartic term of V2 are invariant;  R 1_8 R = cos(2 alpha) 1_8 + sin(2 alpha) i gammaCh:
         the mass term m_ds Psibar Psi is NOT invariant.  The axial symmetry is exact for m_ds = 0 and broken by m_ds.
     A2  The mass spectrum.  det(kslash - Mop) = ( (k^2)^2 - 2 a k^2 + a^2 - b2 )^2  with  a = m^2 + Sigma^2 + Upsilon^2 and
         b2 = 4 |m Sigma - Sigma x Upsilon|^2:  two Dirac fermions with the squared masses a + sqrt(b2) and a - sqrt(b2).
     A3  For parallel order parameters, Sigma = upsilon cos(alpha) n, Upsilon = upsilon sin(alpha) n (n a unit vector):
         b2 = 4 m^2 upsilon^2 cos(alpha)^2, so the squared masses are m^2 + upsilon^2 +- 2 m upsilon |cos alpha|;
         for m = 0 both are upsilon^2 for every alpha (the flat direction of the axial symmetry).
         For perpendicular order parameters of equal length and m = 0 the squared masses are 2 upsilon^2... times
         (1 +- 1)/1: upsilon^2 +- upsilon^2, that is 2 upsilon^2 and 0.
     A4  Expansion in the mass: Sum over the two signs of ln(k^2 + upsilon^2 + m^2 +- 2 m upsilon c)
         = 2 ln(k^2 + upsilon^2) + 2 m^2/(k^2 + upsilon^2) - 4 m^2 upsilon^2 c^2/(k^2 + upsilon^2)^2 + O(m^4).
         With the fermion loop  -2 Int d^4k/(2 pi)^4 ln(k^2 + M^2)  per Dirac fermion this gives the potential of the angle,
         V(alpha) = constant + 8 I2 m^2 upsilon^2 cos(alpha)^2,   I2 = Int d^4k/(2 pi)^4 1/(k^2 + upsilon^2)^2.
     A5  I2 with the cutoff |k| <= kmax:  I2 = (1/(16 pi^2)) ( ln(1 + kmax^2/M^2) - kmax^2/(kmax^2 + M^2) ).
     A6  The trace identity behind the decay constant.  For one Dirac fermion of mass M,
         tr[gamma^mu gammaCh (kslash + M) gamma^nu gammaCh (kslash + M)] - tr[gamma^mu (kslash + M) gamma^nu (kslash + M)] = -8 M^2 eta^{mu nu}:
         the correlation function of two axial currents differs from that of two vector currents by a term
         proportional to M^2; in Euclidean form the difference at zero momentum is 8 M^2 I2 eta^{mu nu}.
         For the eight-component dark spinor the same difference with the generator gammaCh (x) 1_2 is twice as large
         (trace -16 M^2 eta^{mu nu}), and with gammaCh (x) tau_3/2 it is half as large (trace -4 M^2 eta^{mu nu}).
     A7  The normalization of the axial mode (corrected on 5 December 2026: the first version of this check took the
         angle between the order parameters for the angle of the spinor and so found half the true mass).
         Let beta be the angle of the axial transformation of the SPINOR, Psi -> exp(i beta gammaCh) Psi.  By A6 its
         kinetic term is (F^2/2)(d beta)^2 with F^2 = 16 M^2 I2.  By A1 the order parameters turn by TWICE that angle:
         the angle alpha between the scalar and the pseudoscalar order parameter is alpha = 2 beta, and the potential of
         A4, 8 I2 m^2 M^2 cos(alpha)^2 = (V0/2)(1 + cos theta), V0 = 8 I2 m^2 M^2, has the period 2 pi in theta = 2 alpha = 4 beta.
         So the canonically normalized field is F beta = (F/4) theta: the decay constant of theta is f_A = F/4 = M Sqrt[I2],
         V0 = 8 f_A^2 m^2, and the mass of the mode, the square root of (d^2V/d beta^2)/F^2 at the minimum, is 2 m:
         THE MASS OF THE AXIAL MODE IS TWICE THE MASS PARAMETER m_ds.
     A8  The same result without an expansion, and the other collective modes.  In the vacuum the mass matrix is
         Mop = m 1_8 + i upsilon gammaCh (x) tau_3, the propagator is (kslash + C)/(k^2 - M^2) with
         C = m 1_8 - i upsilon gammaCh (x) tau_3 and M^2 = m^2 + upsilon^2.  A fluctuation that couples to the spinor
         through the matrix Gam has the one-loop term  (i/2) Int d^4k/(2 pi)^4 tr[Gam (kslash + C) Gam (kslash + pslash + C)]
         / ((k^2 - M^2)((k + p)^2 - M^2)), and the trace is
              tr[...] = 4 [ (k^2 - M^2) + ((k + p)^2 - M^2) ] - 4 (p^2 - mu^2)
         with  mu^2 = 4 m^2        for Gam = 1_4 (x) tau_3            (the axial mode: the scalar order parameter along the condensate),
               mu^2 = 4 upsilon^2  for Gam = i gammaCh (x) tau_3      (the amplitude mode: the length of the condensate),
               mu^2 = 0            for Gam = i gammaCh (x) tau_1, tau_2 (the two Goldstone modes of dark isospin),
               mu^2 = 4 M^2        for Gam = 1_4 (x) tau_1, tau_2      (two heavy scalar modes);
         the first bracket gives a constant that the gap equation cancels, so mu is the mass of the mode.  The mixed
         trace of the axial and the amplitude mode vanishes (they do not mix).
     A9  The axial mode as cold matter (used for the question whether it can be the dark matter).  A homogeneous field
         phi(t) of mass m in a universe filled with radiation (Hubble rate 1/(2 t)) obeys phi'' + (3/(2 t)) phi' + m^2 phi = 0.
         The solution that starts at rest at the value phi_i is  phi = phi_i Gamma(5/4) (2/(m t))^(1/4) J_{1/4}(m t)
         (J: the Bessel function); and at late times its energy density (phi'^2 + m^2 phi^2)/2 tends to
         (1/2) m^2 phi_i^2 Gamma(5/4)^2 Sqrt[2] (2/Pi) (m t)^(-3/2):  it falls like the density of cold matter.
   OUTPUT: reports/darkenergy/axial_wolfram.tsv (id, what, verdict)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_axial.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
SetAttributes[record, HoldAll];
record[id_, what_, okExpr_] := Module[{ok = TimeConstrained[okExpr, 100, "late"], verdict},
   verdict = Which[ok === "late", "NOT FINISHED in 100 s", TrueQ[ok], "verified", True, "FAILS"];
   AppendTo[results, {id, what, verdict}]; Print[StringPadRight[id, 4], StringPadRight[verdict, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[jj]]}, {-s[[jj]], 0}}], {jj, 3}]];
gCh = I gam[[1]] . gam[[2]] . gam[[3]] . gam[[4]];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;

(* ---- A1 ---- *)
Module[{al, R, c2, s2},
  R = Simplify[MatrixExp[I al kp[gCh, id2]]]; c2 = Cos[2 al]; s2 = Sin[2 al];
  record["A1", "axial transformation: kinetic term invariant; (S, P) turn by 2 alpha, so S^2 + P^2 is invariant; the mass term is not invariant",
   (* the rule "Psibar X Psi -> Psibar (R X R) Psi" rests on gamma^0 R^dagger gamma^0 = R (checked at a real value of alpha): *)
   zeroQ[kp[gam[[1]], id2] . ConjugateTranspose[R /. al -> 3/7] . kp[gam[[1]], id2] - (R /. al -> 3/7)] &&
   zeroQ[Table[R . kp[id4, s[[ii]]] . R - (c2 kp[id4, s[[ii]]] + s2 kp[I gCh, s[[ii]]]), {ii, 3}]] &&
   zeroQ[Table[R . kp[I gCh, s[[ii]]] . R - (c2 kp[I gCh, s[[ii]]] - s2 kp[id4, s[[ii]]]), {ii, 3}]] &&
   zeroQ[R . R - (c2 id8 + s2 I kp[gCh, id2])] && zeroQ[Table[R . kp[gam[[mm]], id2] . R - kp[gam[[mm]], id2], {mm, 4}]]]];

(* ---- A2: the spectrum for arbitrary constant order parameters ---- *)
mopOf[m_, sg_, up_] := m id8 + kp[id4, Sum[sg[[ii]] s[[ii]], {ii, 3}]] + I kp[gCh, Sum[up[[ii]] s[[ii]], {ii, 3}]];
kslash[kv_] := Sum[eta[[ll, ll]] kv[[ll]] kp[gam[[ll]], id2], {ll, 4}];
Module[{ok = True, m, sg, up, kv, a, b2, k2, det},
  SeedRandom[7];
  Do[
   m = RandomInteger[{-3, 3}]/RandomInteger[{1, 4}]; sg = Table[RandomInteger[{-3, 3}]/RandomInteger[{1, 4}], {3}];
   up = Table[RandomInteger[{-3, 3}]/RandomInteger[{1, 4}], {3}]; kv = Table[RandomInteger[{-5, 5}]/RandomInteger[{1, 3}], {4}];
   a = m^2 + sg . sg + up . up; b2 = 4 (m sg - Cross[sg, up]) . (m sg - Cross[sg, up]); k2 = kv[[1]]^2 - kv[[2]]^2 - kv[[3]]^2 - kv[[4]]^2;
   det = Det[kslash[kv] - mopOf[m, sg, up]];
   ok = ok && (det == (k2^2 - 2 a k2 + a^2 - b2)^2), {12}];
  record["A2", "det(kslash - Mop) = ((k^2)^2 - 2 a k^2 + a^2 - b2)^2, a = m^2 + Sigma^2 + Upsilon^2, b2 = 4 |m Sigma - Sigma x Upsilon|^2 (12 random rational cases, exact)", ok]];
(* the same identity with symbols, for order parameters in the plane of the axes 1 and 3 *)
Module[{m, s1, s3, u1, u3, k0, k1, k2v, k3, a, b2, K2},
  a = m^2 + s1^2 + s3^2 + u1^2 + u3^2; b2 = 4 (m {s1, 0, s3} - Cross[{s1, 0, s3}, {u1, 0, u3}]) . (m {s1, 0, s3} - Cross[{s1, 0, s3}, {u1, 0, u3}]);
  K2 = k0^2 - k1^2 - k2v^2 - k3^2;
  record["A2s", "the same identity with symbols (order parameters in the plane of the isospin axes 1 and 3)",
   zeroQ[Expand[Det[kslash[{k0, k1, k2v, k3}] - mopOf[m, {s1, 0, s3}, {u1, 0, u3}]] - (K2^2 - 2 a K2 + a^2 - b2)^2]]]];

(* ---- A3 ---- *)
Module[{m, u, al, n = {2/7, 3/7, 6/7}, b2par, b2perp},
  b2par = Simplify[4 (m u Cos[al] n - Cross[u Cos[al] n, u Sin[al] n]) . (m u Cos[al] n - Cross[u Cos[al] n, u Sin[al] n])];
  b2perp = 4 (Cross[{u/Sqrt[2], 0, 0}, {0, u/Sqrt[2], 0}]) . (Cross[{u/Sqrt[2], 0, 0}, {0, u/Sqrt[2], 0}]);
  record["A3", "parallel order parameters: b2 = 4 m^2 upsilon^2 cos(alpha)^2 (masses^2 = m^2 + upsilon^2 +- 2 m upsilon |cos alpha|); perpendicular, equal lengths, m = 0: b2 = upsilon^4 (masses^2 = 2 upsilon^2 and 0)",
   zeroQ[b2par - 4 m^2 u^2 Cos[al]^2] && zeroQ[b2perp - u^4]]];

(* ---- A4, A5 ---- *)
Module[{m, u, c, k, ser, kmax, M, i2},
  ser = Normal[Series[Log[k^2 + u^2 + m^2 + 2 m u c] + Log[k^2 + u^2 + m^2 - 2 m u c], {m, 0, 3}]];
  record["A4", "Sum over +- of ln(k^2 + upsilon^2 + m^2 +- 2 m upsilon c) = 2 ln(k^2 + upsilon^2) + 2 m^2/(k^2 + upsilon^2) - 4 m^2 upsilon^2 c^2/(k^2 + upsilon^2)^2 + O(m^4)",
   zeroQ[ser - (2 Log[k^2 + u^2] + 2 m^2/(k^2 + u^2) - 4 m^2 u^2 c^2/(k^2 + u^2)^2)]];
  (* a function of |k| only: Int d^4k/(2 pi)^4 = (1/(8 pi^2)) Int k^3 dk *)
  i2 = Integrate[k^3/(k^2 + M^2)^2, {k, 0, kmax}, Assumptions -> {M > 0, kmax > 0}]/(8 Pi^2);
  record["A5", "I2 = Int d^4k/(2 pi)^4 (k^2 + M^2)^-2 with cutoff kmax = (1/(16 pi^2)) (ln(1 + kmax^2/M^2) - kmax^2/(kmax^2 + M^2))",
   zeroQ[FullSimplify[i2 - (Log[1 + kmax^2/M^2] - kmax^2/(kmax^2 + M^2))/(16 Pi^2), {M > 0, kmax > 0}]]]];

(* ---- A6: the trace identity ---- *)
Module[{M, kv = {k0, k1, k2v, k3}, ks4, ks8, tr4, tr8a, tr8b},
  ks4 = Sum[eta[[ll, ll]] kv[[ll]] gam[[ll]], {ll, 4}]; ks8 = kslash[kv];
  tr4 = Table[Tr[gam[[mm]] . gCh . (ks4 + M id4) . gam[[nn]] . gCh . (ks4 + M id4)] - Tr[gam[[mm]] . (ks4 + M id4) . gam[[nn]] . (ks4 + M id4)], {mm, 4}, {nn, 4}];
  tr8a = Table[Tr[kp[gam[[mm]] . gCh, id2] . (ks8 + M id8) . kp[gam[[nn]] . gCh, id2] . (ks8 + M id8)] - Tr[kp[gam[[mm]], id2] . (ks8 + M id8) . kp[gam[[nn]], id2] . (ks8 + M id8)], {mm, 4}, {nn, 4}];
  tr8b = Table[Tr[kp[gam[[mm]] . gCh, s[[3]]/2] . (ks8 + M id8) . kp[gam[[nn]] . gCh, s[[3]]/2] . (ks8 + M id8)] - Tr[kp[gam[[mm]], s[[3]]/2] . (ks8 + M id8) . kp[gam[[nn]], s[[3]]/2] . (ks8 + M id8)], {mm, 4}, {nn, 4}];
  record["A6", "axial minus vector trace = -8 M^2 eta^{mu nu} for one Dirac fermion; -16 M^2 eta^{mu nu} for the dark spinor with generator gammaCh (x) 1_2; -4 M^2 eta^{mu nu} with gammaCh (x) tau_3/2",
   zeroQ[tr4 + 8 M^2 eta] && zeroQ[tr8a + 16 M^2 eta] && zeroQ[tr8b + 4 M^2 eta]]];

(* ---- A7 (corrected) ---- *)
Module[{M, m, i2, F2, fA, V0, beta, alphaOf, pot, curv},
  F2 = 16 M^2 i2;                       (* kinetic term (F2/2)(d beta)^2 of the angle beta of the spinor *)
  alphaOf = 2 beta;                     (* the order parameters turn by twice the angle of the spinor (A1) *)
  pot = 8 i2 m^2 M^2 Cos[alphaOf]^2;    (* the potential of A4 *)
  fA = Sqrt[F2]/4; V0 = 8 i2 m^2 M^2;
  curv = D[pot, {beta, 2}] /. beta -> Pi/4;        (* the minimum: alpha = Pi/2 *)
  record["A7", "normalization: kinetic term (F^2/2)(d beta)^2, F^2 = 16 M^2 I2, order parameters turn by alpha = 2 beta; theta = 2 alpha has decay constant f_A = F/4 = M Sqrt[I2]; V0 = 8 I2 m^2 M^2 = 8 f_A^2 m^2; mass of the axial mode = Sqrt[V''(beta)/F^2] = Sqrt[V0/(2 f_A^2)] = 2 m",
   zeroQ[pot - (V0/2) (1 + Cos[4 beta])] && zeroQ[(D[pot, beta] /. beta -> Pi/4)] && zeroQ[V0 - 8 fA^2 m^2] &&
   zeroQ[Simplify[Sqrt[curv/F2] - 2 m, {m > 0, M > 0, i2 > 0}]] && zeroQ[Simplify[Sqrt[V0/(2 fA^2)] - 2 m, {m > 0, M > 0, i2 > 0}]]]];

(* ---- A8: the one-loop traces of the collective modes, without an expansion in m ---- *)
Module[{m, u, kv = {k0, k1, k2v, k3}, pv = {p0, p1, p2v, p3}, M2, mop, cc, K2, KP2, P2, trOf, expect, gS3, gP3, gP1, gP2, gS1, gS2},
  M2 = m^2 + u^2; mop = m id8 + I u kp[gCh, s[[3]]]; cc = m id8 - I u kp[gCh, s[[3]]];
  K2 = kv . eta . kv; KP2 = (kv + pv) . eta . (kv + pv); P2 = pv . eta . pv;
  trOf[g1_, g2_] := Expand[Tr[g1 . (kslash[kv] + cc) . g2 . (kslash[kv + pv] + cc)]];
  expect[mu2_] := Expand[4 ((K2 - M2) + (KP2 - M2)) - 4 (P2 - mu2)];
  gS3 = kp[id4, s[[3]]]; gP3 = kp[I gCh, s[[3]]]; gP1 = kp[I gCh, s[[1]]]; gP2 = kp[I gCh, s[[2]]]; gS1 = kp[id4, s[[1]]]; gS2 = kp[id4, s[[2]]];
  record["A8", "propagator (kslash + C)/(k^2 - M^2); one-loop traces 4[(k^2 - M^2) + ((k+p)^2 - M^2)] - 4(p^2 - mu^2) with mu^2 = 4 m^2 (axial mode), 4 upsilon^2 (amplitude mode), 0 (two Goldstone modes), 4 M^2 (two heavy scalar modes); axial and amplitude mode do not mix",
   zeroQ[(kslash[kv] - mop) . (kslash[kv] + cc) - (K2 - M2) id8] &&
   zeroQ[trOf[gS3, gS3] - expect[4 m^2]] && zeroQ[trOf[gP3, gP3] - expect[4 u^2]] &&
   zeroQ[trOf[gP1, gP1] - expect[0]] && zeroQ[trOf[gP2, gP2] - expect[0]] &&
   zeroQ[trOf[gS1, gS1] - expect[4 M2]] && zeroQ[trOf[gS2, gS2] - expect[4 M2]] &&
   zeroQ[trOf[gS3, gP3]] && zeroQ[trOf[gP3, gS3]]]];

(* ---- A9: the oscillating field in the radiation era ---- *)
Module[{x, phi, eq, lim, energy, late},
  phi = Gamma[5/4] (2/x)^(1/4) BesselJ[1/4, x];                       (* x = m t, phi_i = 1 *)
  eq = FullSimplify[D[phi, {x, 2}] + (3/(2 x)) D[phi, x] + phi, x > 0];
  lim = Limit[phi, x -> 0, Direction -> "FromAbove"];
  energy = (D[phi, x]^2 + phi^2)/2;
  late = N[(energy /. x -> 40000) 40000^(3/2), 30]/N[(1/2) Gamma[5/4]^2 Sqrt[2] (2/Pi), 30];
  record["A9", "phi = phi_i Gamma(5/4) (2/(m t))^(1/4) J_{1/4}(m t) solves phi'' + (3/(2t)) phi' + m^2 phi = 0 and starts at phi_i; at late times its energy density is (1/2) m^2 phi_i^2 Gamma(5/4)^2 Sqrt[2] (2/Pi) (m t)^(-3/2) (checked at m t = 40000 to one part in 10^4)",
   zeroQ[eq] && lim === 1 && Abs[late - 1] < 10^-4]];

Export["reports/darkenergy/axial_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/darkenergy/axial_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN axial_wolfram -->
Execution record of the program `axial_wolfram`:

```
program         axial_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_axial.wls
started (UTC)   2026-12-05T13:47:53Z
run time        2 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    11
output sha256   33b27303425b6c61fbf86d4ec2d34b1eaf378b28fc2cc6a99e1844c3cc0e6bc5
```

Complete output of this execution (standard output and error output):

~~~~
A1  verified  axial transformation: kinetic term invariant; (S, P) turn by 2 alpha, so S^2 + P^2 is invariant; the mass term is not invariant
A2  verified  det(kslash - Mop) = ((k^2)^2 - 2 a k^2 + a^2 - b2)^2, a = m^2 + Sigma^2 + Upsilon^2, b2 = 4 |m Sigma - Sigma x Upsilon|^2 (12 random rational cases, exact)
A2s verified  the same identity with symbols (order parameters in the plane of the isospin axes 1 and 3)
A3  verified  parallel order parameters: b2 = 4 m^2 upsilon^2 cos(alpha)^2 (masses^2 = m^2 + upsilon^2 +- 2 m upsilon |cos alpha|); perpendicular, equal lengths, m = 0: b2 = upsilon^4 (masses^2 = 2 upsilon^2 and 0)
A4  verified  Sum over +- of ln(k^2 + upsilon^2 + m^2 +- 2 m upsilon c) = 2 ln(k^2 + upsilon^2) + 2 m^2/(k^2 + upsilon^2) - 4 m^2 upsilon^2 c^2/(k^2 + upsilon^2)^2 + O(m^4)
A5  verified  I2 = Int d^4k/(2 pi)^4 (k^2 + M^2)^-2 with cutoff kmax = (1/(16 pi^2)) (ln(1 + kmax^2/M^2) - kmax^2/(kmax^2 + M^2))
A6  verified  axial minus vector trace = -8 M^2 eta^{mu nu} for one Dirac fermion; -16 M^2 eta^{mu nu} for the dark spinor with generator gammaCh (x) 1_2; -4 M^2 eta^{mu nu} with gammaCh (x) tau_3/2
A7  verified  normalization: kinetic term (F^2/2)(d beta)^2, F^2 = 16 M^2 I2, order parameters turn by alpha = 2 beta; theta = 2 alpha has decay constant f_A = F/4 = M Sqrt[I2]; V0 = 8 I2 m^2 M^2 = 8 f_A^2 m^2; mass of the axial mode = Sqrt[V''(beta)/F^2] = Sqrt[V0/(2 f_A^2)] = 2 m
A8  verified  propagator (kslash + C)/(k^2 - M^2); one-loop traces 4[(k^2 - M^2) + ((k+p)^2 - M^2)] - 4(p^2 - mu^2) with mu^2 = 4 m^2 (axial mode), 4 upsilon^2 (amplitude mode), 0 (two Goldstone modes), 4 M^2 (two heavy scalar modes); axial and amplitude mode do not mix
A9  verified  phi = phi_i Gamma(5/4) (2/(m t))^(1/4) J_{1/4}(m t) solves phi'' + (3/(2t)) phi' + m^2 phi = 0 and starts at phi_i; at late times its energy density is (1/2) m^2 phi_i^2 Gamma(5/4)^2 Sqrt[2] (2/Pi) (m t)^(-3/2) (checked at m t = 40000 to one part in 10^4)
written reports/darkenergy/axial_wolfram.tsv
~~~~
<!-- GQ:END -->

### 6.3 The Rust program `darkenergy`

<!-- GQ:FILE code/rust/darkenergy/Cargo.toml -->
File `code/rust/darkenergy/Cargo.toml`:

```
lines    11
bytes    334
sha256   39f5c6d3725136c1c86e62806dfeb4c52197c73c15ab9b2960282cfd6b411b7b
```

~~~~
[package]
name = "darkenergy"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, items [3],[6]: the axial mode of the second potential of the dark spinor as dark energy (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/darkenergy/src/main.rs -->
File `code/rust/darkenergy/src/main.rs`:

```
lines    493
bytes    25570
sha256   bff06b859f91d147d14aa5dcc04e4c854163f042d26a694d2086e7b5ff91a9b0
```

~~~~
//! darkenergy -- PROJECT gq, items [3] and [6]: the second version of the potential of
//! the dark spinor, its axial mode, and that mode as a candidate for dark energy.
//!
//! PART I.  THE POTENTIAL OF VERSION 2 IN THE MEAN FIELD (units: momentum cutoff k_max = 1).
//!   V2 = m_ds Psibar Psi - (G_P/2) Sum_iota [ (Psibar tau_iota Psi)^2 + (Psibar i gammaCh tau_iota Psi)^2 ].
//! Constant order parameters Sigma (a vector in dark isospin, for the scalar terms) and
//! Upsilon (for the pseudoscalar terms) give two Dirac fermions with the squared masses
//!   M+-^2 = a +- sqrt(b2),  a = m_ds^2 + Sigma^2 + Upsilon^2,  b2 = 4 |m_ds Sigma - Sigma x Upsilon|^2
//! (checked in exact algebra by the Wolfram program check_axial.wls).  Each Dirac fermion of
//! mass M contributes -2 Int d^4k/(2 pi)^4 ln(k^2 + M^2) to the energy density, so
//!   V(Sigma, Upsilon) = (Sigma^2 + Upsilon^2)/(2 G_P)
//!        - (1/(4 pi^2)) Int_0^1 k^3 [ ln((k^2 + M+^2)/(k^2 + m_ds^2)) + ln((k^2 + M-^2)/(k^2 + m_ds^2)) ] dk,
//! measured from Sigma = Upsilon = 0.  For parallel order parameters, Sigma = upsilon cos(alpha) n,
//! Upsilon = upsilon sin(alpha) n:  M+-^2 = m_ds^2 + upsilon^2 +- 2 m_ds upsilon |cos alpha|.
//! THE PROGRAM COMPUTES
//!   1. for m_ds = 0: the minimum upsilon_star of V along the parallel direction (it is the same
//!      for every alpha: the flat direction of the axial symmetry);
//!   2. that parallel order parameters have a lower energy than non-parallel ones of the same length;
//!   3. for m_ds > 0: V(alpha), minimized over upsilon at each alpha, and its comparison with the
//!      leading formula  8 I2 m_ds^2 upsilon_star^2 cos(alpha)^2,
//!      I2 = (1/(16 pi^2)) (ln(1 + 1/M^2) - 1/(1 + M^2)) at M = upsilon_star;
//!   4. the decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha (the kinetic term of
//!      the mode is (f_A^2/2)(d theta)^2; exact algebra: check_axial.wls, checks A6 to A8), the height
//!      V_A0 = 8 f_A^2 m_ds^2 of the potential (V_A0/2)(1 + cos theta), and the mass of the axial mode,
//!      m_A = sqrt(d^2V/dtheta^2)/f_A = sqrt(d^2V/dalpha^2)/(2 f_A), compared with its exact value 2 m_ds.
//!      (CORRECTION, 5 December 2026: the first version of this program used f_A = 2 upsilon_star sqrt(I2),
//!      twice the true value, and so printed half the true mass.)
//!
//! PART II.  THE AXIAL MODE IN THE EXPANDING UNIVERSE (dark energy).
//! Variables: l = ln(a) (a the scale factor, a = 1 today); theta(l) the angle, measured from the
//! top of its potential; F = f_A/Mbar (Mbar = 1/sqrt(kappa_E), the reduced Planck mass; the Planck
//! mass is M_Pl = sqrt(8 pi) Mbar, so the cutoff is k_max = F M_Pl/(sqrt(8 pi) f_A/k_max) = 5.797 F M_Pl);
//! y = F dtheta/dl; h = H/H_0 (the Hubble rate in units of its present value); energy densities in
//! units of 3 H_0^2 Mbar^2: matter Omega_mat exp(-3 l), potential v = (v0/2)(1 + cos theta).
//!   h^2 = (Omega_mat exp(-3 l) + v)/(1 - y^2/6)                         (Friedmann equation)
//!   dtheta/dl = y/F
//!   dy/dl = -(3 + dlnh/dl) y + (3 v0/(2 F)) sin(theta)/h^2            (field equation)
//!   dlnh/dl = -(1/2)(3 Omega_mat exp(-3 l)/h^2 + y^2)
//! Start at redshift 99 with theta = delta (the displacement from the top) and the slowly rolling
//! solution of the matter era, y = (v0/(3 F)) sin(delta)/h^2.  The height v0 is adjusted so that
//! h = 1 today (then the dark energy is the fraction 1 - Omega_mat of the present density).
//! Equation of state of the field: w_de = (h^2 y^2/6 - v)/(h^2 y^2/6 + v).
//! NUMERICAL METHOD: the second-order backward differentiation formula (BDF2; first step with the
//! trapezoidal rule), each step solved by Newton's method, with N and 2N steps and extrapolation
//! (the error of BDF2 is proportional to 1/N^2).  No Runge-Kutta method is used.
//! OUTPUT OF PART II: for several values of F, the displacement delta that gives a chosen present
//! value w_0 of the equation of state, the fitted slope w_a of w_de(a) = w_0 + w_a (1 - a) (least
//! squares on 0.4 <= a <= 1), and the mass of the mode in units of H_0, m_A/H_0 = sqrt(3 v0/2)/F.
//!
//! BUILD AND RUN (from code/rust/darkenergy): cargo run --release
//! OUTPUT (folder reports/darkenergy): results_rust.tsv, alpha_curve_rust.tsv,
//! quintessence_rust.tsv, wz_curves_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const G_P: f64 = 30.0; // quartic coupling (benchmark of the project)
const NK: usize = 4000; // Simpson intervals in k (even)
const OMEGA_MAT: f64 = 0.315; // present matter fraction (Planck 2018)
const Z_START: f64 = 99.0;

// ----------------------------------------------------------------------------
// Part I: the mean-field potential
// ----------------------------------------------------------------------------
/// (1/(8 pi^2)) Int_0^1 k^3 f(k) dk  =  Int d^4k/(2 pi)^4 f(|k|) with the cutoff |k| <= 1
fn int4<F: Fn(f64) -> f64>(f: F) -> f64 {
    let h = 1.0 / NK as f64;
    let g = |k: f64| k * k * k * f(k);
    let mut s = g(0.0) + g(1.0);
    for i in 1..NK {
        s += g(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0 / (8.0 * PI * PI)
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// the two squared masses for the order parameters sigma, ups and the mass parameter m
fn masses2(sigma: [f64; 3], ups: [f64; 3], m: f64) -> (f64, f64) {
    let a = m * m + dot(sigma, sigma) + dot(ups, ups);
    let c = cross(sigma, ups);
    let v = [m * sigma[0] - c[0], m * sigma[1] - c[1], m * sigma[2] - c[2]];
    let b = 2.0 * dot(v, v).sqrt();
    (a + b, (a - b).max(0.0))
}
/// the mean-field potential, measured from sigma = ups = 0
fn veff(sigma: [f64; 3], ups: [f64; 3], m: f64) -> f64 {
    let (mp, mm) = masses2(sigma, ups, m);
    // k^3 ln(k^2 + 0) is integrable; avoid ln(0) at the single point k = 0, where the weight k^3 vanishes
    let lnr = |k: f64, m2: f64| if k == 0.0 { 0.0 } else { ((k * k + m2) / (k * k + m * m)).ln() };
    (dot(sigma, sigma) + dot(ups, ups)) / (2.0 * G_P) - 2.0 * int4(|k| lnr(k, mp) + lnr(k, mm))
}
/// parallel order parameters of length u at the angle alpha, along the third axis
fn parallel(u: f64, alpha: f64) -> ([f64; 3], [f64; 3]) {
    ([0.0, 0.0, u * alpha.cos()], [0.0, 0.0, u * alpha.sin()])
}
fn golden_min<F: Fn(f64) -> f64>(f: F, mut a: f64, mut b: f64) -> f64 {
    let r = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..90 {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - r * (b - a);
            fc = f(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + r * (b - a);
            fd = f(d);
        }
    }
    0.5 * (a + b)
}
fn i2(m: f64) -> f64 {
    ((1.0 + 1.0 / (m * m)).ln() - 1.0 / (1.0 + m * m)) / (16.0 * PI * PI)
}
/// V minimized over the length upsilon, at the angle alpha, for the mass parameter m
fn v_alpha(alpha: f64, m: f64) -> (f64, f64) {
    let f = |u: f64| {
        let (s, p) = parallel(u, alpha);
        veff(s, p, m)
    };
    let u = golden_min(f, 0.2, 0.7);
    (f(u), u)
}

// ----------------------------------------------------------------------------
// Part II: the axial mode in the expanding universe
// ----------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct Model {
    f: f64,  // F = f_A / reduced Planck mass
    v0: f64, // height of the potential in units of 3 H_0^2 Mbar^2
}
fn hubble2(md: &Model, l: f64, theta: f64, y: f64) -> f64 {
    (OMEGA_MAT * (-3.0 * l).exp() + 0.5 * md.v0 * (1.0 + theta.cos())) / (1.0 - y * y / 6.0)
}
/// derivatives of (theta, y) with respect to l = ln a
fn rhs(md: &Model, l: f64, theta: f64, y: f64) -> (f64, f64) {
    let h2 = hubble2(md, l, theta, y);
    let dlnh = -0.5 * (3.0 * OMEGA_MAT * (-3.0 * l).exp() / h2 + y * y);
    (y / md.f, -(3.0 + dlnh) * y + 1.5 * md.v0 / md.f * theta.sin() / h2)
}
fn implicit_step(md: &Model, l_new: f64, base: (f64, f64), beta_h: f64, guess: (f64, f64)) -> (f64, f64) {
    let (mut x, mut y) = guess;
    for _ in 0..60 {
        let res = |x: f64, y: f64| {
            let (fx, fy) = rhs(md, l_new, x, y);
            (x - base.0 - beta_h * fx, y - base.1 - beta_h * fy)
        };
        let (r0, r1) = res(x, y);
        let (hx, hy) = (1e-7 * (x.abs() + 1e-9), 1e-7 * (y.abs() + 1e-9));
        let (ax, ay) = res(x + hx, y);
        let (bx, by) = res(x, y + hy);
        let (j00, j10, j01, j11) = ((ax - r0) / hx, (ay - r1) / hx, (bx - r0) / hy, (by - r1) / hy);
        let det = j00 * j11 - j01 * j10;
        let (dx, dy) = ((r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det);
        x -= dx;
        y -= dy;
        if dx.abs() <= 1e-14 * (x.abs() + 1e-14) && dy.abs() <= 1e-14 * (y.abs() + 1e-14) {
            break;
        }
    }
    (x, y)
}
/// integrate from redshift Z_START to today with n steps; returns the list of (l, theta, y)
fn evolve(md: &Model, delta: f64, n: usize) -> Vec<(f64, f64, f64)> {
    let l0 = -(1.0 + Z_START).ln();
    let h = -l0 / n as f64;
    let h2i = OMEGA_MAT * (-3.0 * l0).exp();
    let mut prev = (delta, md.v0 / (3.0 * md.f) * delta.sin() / h2i);
    let mut out = Vec::with_capacity(n + 1);
    out.push((l0, prev.0, prev.1));
    let (f0x, f0y) = rhs(md, l0, prev.0, prev.1);
    // first step: trapezoidal rule
    let base = (prev.0 + 0.5 * h * f0x, prev.1 + 0.5 * h * f0y);
    let mut cur = implicit_step(md, l0 + h, base, 0.5 * h, (prev.0 + h * f0x, prev.1 + h * f0y));
    out.push((l0 + h, cur.0, cur.1));
    for i in 2..=n {
        let base = ((4.0 * cur.0 - prev.0) / 3.0, (4.0 * cur.1 - prev.1) / 3.0);
        let new = implicit_step(md, l0 + i as f64 * h, base, 2.0 * h / 3.0, (2.0 * cur.0 - prev.0, 2.0 * cur.1 - prev.1));
        prev = cur;
        cur = new;
        out.push((l0 + i as f64 * h, cur.0, cur.1));
    }
    out
}
fn w_of(md: &Model, l: f64, theta: f64, y: f64) -> f64 {
    let h2 = hubble2(md, l, theta, y);
    let (kin, pot) = (h2 * y * y / 6.0, 0.5 * md.v0 * (1.0 + theta.cos()));
    (kin - pot) / (kin + pot)
}
/// h^2 today minus 1, for given F, delta, v0 (Richardson-extrapolated from n and 2n steps)
fn closure(f: f64, delta: f64, v0: f64, n: usize) -> f64 {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    (4.0 * hb - ha) / 3.0 - 1.0
}
/// the height v0 for which h = 1 today (bisection on [lo, hi]); None if there is no sign change
fn solve_v0(f: f64, delta: f64, n: usize) -> Option<f64> {
    let (mut lo, mut hi) = (0.2, 0.685);
    // for a field still at the top, v0 = 1 - Omega_mat = 0.685 closes the universe; a field that has rolled needs more
    let mut glo = closure(f, delta, lo, n);
    let mut ghi = closure(f, delta, hi, n);
    let mut tries = 0;
    while ghi < 0.0 && tries < 40 {
        lo = hi;
        glo = ghi;
        hi *= 1.15;
        ghi = closure(f, delta, hi, n);
        tries += 1;
    }
    if glo > 0.0 || ghi < 0.0 {
        return None;
    }
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if closure(f, delta, mid, n) > 0.0 { hi = mid } else { lo = mid }
    }
    Some(0.5 * (lo + hi))
}
/// present equation of state w_0, the fit (w0_fit, wa_fit) on 0.4 <= a <= 1, the present angle
fn observables(md: &Model, delta: f64, n: usize) -> (f64, f64, f64, f64) {
    let tr = evolve(md, delta, n);
    let last = *tr.last().unwrap();
    let w0 = w_of(md, 0.0, last.1, last.2);
    // least squares for w = c0 + c1 (1 - a) on the points with a >= 0.4, weighted uniformly in a
    let (mut s1, mut sx, mut sxx, mut sw, mut sxw) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for k in 1..tr.len() {
        let (l, th, y) = tr[k];
        let a = l.exp();
        if a < 0.4 {
            continue;
        }
        let da = a - tr[k - 1].0.exp(); // weight: the step in a
        let x = 1.0 - a;
        let w = w_of(md, l, th, y);
        s1 += da;
        sx += da * x;
        sxx += da * x * x;
        sw += da * w;
        sxw += da * x * w;
    }
    let det = s1 * sxx - sx * sx;
    let c1 = (s1 * sxw - sx * sw) / det;
    let c0 = (sw - c1 * sx) / s1;
    (w0, c0, c1, last.1)
}

/// (w_0, h^2 today) for given F, delta, v0, extrapolated from n and 2n steps (error of BDF2 proportional to 1/n^2)
fn today(f: f64, delta: f64, v0: f64, n: usize) -> (f64, f64) {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (wa, wb) = (w_of(&md, 0.0, a.1, a.2), w_of(&md, 0.0, b.1, b.2));
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    ((4.0 * wb - wa) / 3.0, (4.0 * hb - ha) / 3.0)
}
/// Newton's method in the two unknowns (ln delta, v0) for the two conditions w_0 = target and h = 1 today,
/// started from the result of the coarse search
fn polish(f: f64, target: f64, delta: f64, v0: f64, n: usize) -> (f64, f64) {
    let (mut ld, mut v) = (delta.ln(), v0);
    for _ in 0..12 {
        let g = |ld: f64, v: f64| {
            let (w, h2) = today(f, ld.exp(), v, n);
            (w - target, h2 - 1.0)
        };
        let (g0, g1) = g(ld, v);
        let (e1, e2) = (1e-5, 1e-6);
        let (a0, a1) = g(ld + e1, v);
        let (b0, b1) = g(ld, v + e2);
        let (j00, j10, j01, j11) = ((a0 - g0) / e1, (a1 - g1) / e1, (b0 - g0) / e2, (b1 - g1) / e2);
        let det = j00 * j11 - j01 * j10;
        let (d0, d1) = ((g0 * j11 - g1 * j01) / det, (j00 * g1 - j10 * g0) / det);
        ld -= d0;
        v -= d1;
        if d0.abs() < 1e-11 && d1.abs() < 1e-11 {
            break;
        }
    }
    (ld.exp(), v)
}

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/darkenergy/");
    let mut ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        if v != 0.0 && v.abs() < 1e-3 {
            println!("{:<96}{:>16.6e}", name, v);
        } else {
            println!("{:<96}{:>16.10}", name, v);
        }
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };

    // ---------------- Part I ----------------
    let (v_min0, u_star) = v_alpha(0.5 * PI, 0.0);
    show("I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)", u_star, &mut res);
    show("I.1 m_ds = 0: V(upsilon_star) - V(0)", v_min0, &mut res);
    let spread = [0.0, 0.3, 0.7, 1.1, 1.5]
        .iter()
        .map(|&al| {
            let (s, p) = parallel(u_star, al);
            (veff(s, p, 0.0) - v_min0).abs()
        })
        .fold(0.0, f64::max);
    show("I.1 m_ds = 0: largest change of V along the flat direction (five angles)", spread, &mut res);
    ok &= spread < 1e-12 && (u_star - 0.428345287865).abs() < 1e-7;
    // alignment: order parameters of the same total length with an angle beta between Sigma and Upsilon
    for beta_deg in [30.0_f64, 60.0, 90.0] {
        let beta = beta_deg.to_radians();
        let l = u_star / 2.0_f64.sqrt();
        let s = [l, 0.0, 0.0];
        let p = [l * beta.cos(), l * beta.sin(), 0.0];
        let dv = veff(s, p, 0.0) - v_min0;
        show(&format!("I.2 m_ds = 0: V(non-parallel, angle {beta_deg} degrees between Sigma and Upsilon) - V(parallel)"), dv, &mut res);
        ok &= dv > 0.0;
    }
    let f_a = u_star * i2(u_star).sqrt();
    show("I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha", f_a, &mut res);
    show("I.4 cutoff in Planck masses per unit of F: k_max/(F M_Pl) = 1/(sqrt(8 pi) f_A)", 1.0 / ((8.0 * PI).sqrt() * f_a), &mut res);
    show("I.4 I2 at M = upsilon_star", i2(u_star), &mut res);
    let mut curve = String::from("alpha\tV_exact(m=0.05)\tV_formula(m=0.05)\tV_exact(m=0.005)\tV_formula(m=0.005)\n");
    for m in [0.05, 0.005, 0.0005] {
        let (v_bottom, u_bottom) = v_alpha(0.5 * PI, m);
        let (v_top, u_top) = v_alpha(0.0, m);
        let barrier = v_top - v_bottom;
        let formula = 8.0 * i2(u_star) * m * m * u_star * u_star;
        show(&format!("I.3 m_ds = {m}: barrier V(alpha=0) - V(alpha=pi/2), exact"), barrier, &mut res);
        show(&format!("I.3 m_ds = {m}: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2"), formula, &mut res);
        show(&format!("I.3 m_ds = {m}: exact/formula - 1"), barrier / formula - 1.0, &mut res);
        show(&format!("I.3 m_ds = {m}: upsilon at the bottom (alpha = pi/2)"), u_bottom, &mut res);
        show(&format!("I.3 m_ds = {m}: V at the bottom, measured from zero order parameters (the energy of the first breaking)"), v_bottom, &mut res);
        show(&format!("I.3 m_ds = {m}: upsilon at the top (alpha = 0)"), u_top, &mut res);
        // the shape: largest deviation of [V(alpha) - V(pi/2)]/barrier from cos^2(alpha)
        let mut dev = 0.0_f64;
        for i in 0..=18 {
            let al = i as f64 * PI / 36.0;
            let (v, _) = v_alpha(al, m);
            dev = dev.max(((v - v_bottom) / barrier - al.cos().powi(2)).abs());
        }
        show(&format!("I.3 m_ds = {m}: largest deviation of the shape from cos^2(alpha)"), dev, &mut res);
        // the mass of the axial mode from the curvature at the bottom: m_A^2 = (d^2V/dtheta^2)/f_A^2 = (d^2V/dalpha^2)/(4 f_A^2);
        // second differences with the steps e and e/2, extrapolated (the error is then proportional to e^4)
        let d2 = |e: f64| (v_alpha(0.5 * PI + e, m).0 - 2.0 * v_bottom + v_alpha(0.5 * PI - e, m).0) / (e * e);
        let e = 0.04;
        let curv = (4.0 * d2(0.5 * e) - d2(e)) / 3.0;
        let m_a = (curv / (4.0 * f_a * f_a)).sqrt();
        show(&format!("I.4 m_ds = {m}: mass of the axial mode from the curvature, m_A / (2 m_ds)"), m_a / (2.0 * m), &mut res);
        // the exact one-loop result is m_A = 2 m_ds with the kinetic term at the actual bottom, f_A^2 -> upsilon_bottom^2 I2:
        show(&format!("I.4 m_ds = {m}: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))"),
            (curv / (4.0 * u_bottom * u_bottom * i2((u_bottom * u_bottom + m * m).sqrt()))).sqrt() / (2.0 * m), &mut res);
        if m < 0.01 {
            ok &= (barrier / formula - 1.0).abs() < 0.02 && (m_a / (2.0 * m) - 1.0).abs() < 0.02;
        }
    }
    for i in 0..=36 {
        let al = i as f64 * PI / 36.0;
        let (v1, _) = v_alpha(al, 0.05);
        let (b1, _) = v_alpha(0.5 * PI, 0.05);
        let (v2, _) = v_alpha(al, 0.005);
        let (b2, _) = v_alpha(0.5 * PI, 0.005);
        let f1 = 8.0 * i2(u_star) * 0.05_f64.powi(2) * u_star * u_star * al.cos().powi(2);
        let f2 = 8.0 * i2(u_star) * 0.005_f64.powi(2) * u_star * u_star * al.cos().powi(2);
        let _ = writeln!(curve, "{:.6}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}", al, v1 - b1, f1, v2 - b2, f2);
    }
    std::fs::write(format!("{dir}alpha_curve_rust.tsv"), curve).expect("write");

    // ---------------- Part II ----------------
    let n = 4000;
    // a check of the integrator: a field that sits at the top (delta = 0) is a cosmological constant
    {
        let v0 = solve_v0(0.34, 0.0, n).unwrap();
        show("II.0 check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)", v0, &mut res);
        ok &= (v0 - (1.0 - OMEGA_MAT)).abs() < 1e-9;
    }
    // convergence of the method for one case
    {
        let md = Model { f: 0.34, v0: 0.8 };
        let a = *evolve(&md, 0.2, n).last().unwrap();
        let b = *evolve(&md, 0.2, 2 * n).last().unwrap();
        let c = *evolve(&md, 0.2, 4 * n).last().unwrap();
        let ratio = (a.1 - b.1) / (b.1 - c.1);
        show("II.0 check: ratio of successive differences of theta(today) for N, 2N, 4N steps (4 for second order)", ratio, &mut res);
        ok &= (ratio - 4.0).abs() < 0.2;
    }
    let mut table = String::from("F\tw0_target\tdelta\tv0\tw0\tw0_fit\twa_fit\ttheta_today\tm_A/H0\n");
    let mut curves = String::new();
    // F = 0.1725 is the value for which the cutoff equals the Planck mass (k_max = 0.99993 M_Pl)
    for f in [0.05, 0.1, 0.1725, 0.34, 1.0] {
        show(&format!("II. F = {f}: cutoff k_max / M_Pl"), f / ((8.0 * PI).sqrt() * f_a), &mut res);
        for w0_target in [-0.95, -0.90, -0.82, -0.70] {
            // find delta such that w_0 = w0_target: w_0 grows with delta; bisection on log(delta)
            // (w_0, present angle) for the displacement delta, with the height v0 that closes the universe
            let w0_of = |delta: f64| -> Option<(f64, f64)> {
                let v0 = solve_v0(f, delta, n / 4)?;
                let md = Model { f, v0 };
                let ob = observables(&md, delta, n / 4);
                Some((ob.0, ob.3))
            };
            // Come from very small displacements (1e-30 leaves the field at the top until today, w_0 = -1) and
            // find the FIRST displacement for which w_0 exceeds the target.  The field is then on its way down
            // for the first time (the "thawing" branch).  Larger displacements give fields that have passed
            // the bottom of the potential and oscillate; they also reach the target value of w_0 at some
            // moment, but they are not the case studied here.  While the present angle is below 0.01 it is
            // proportional to delta (the potential is a parabola near its top), so one jump brings it to 0.02;
            // from there steps of 0.05 in ln(delta); then bisection.
            let (mut lo, mut hi) = (1e-30_f64.ln(), f64::NAN);
            let mut ld = lo;
            let mut found = false;
            while ld < 3.0_f64.ln() {
                match w0_of(ld.exp()) {
                    Some((w, _)) if w > w0_target => {
                        hi = ld;
                        found = true;
                        break;
                    }
                    Some((_, th)) => {
                        lo = ld;
                        ld += if th < 0.01 { (0.02 / th).ln() } else { 0.05 };
                    }
                    None => break,
                }
            }
            if !found {
                let _ = writeln!(table, "{}\t{}\tno solution", f, w0_target);
                println!("II. F = {f}, w_0 = {w0_target}: no displacement gives this value");
                continue;
            }
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                match w0_of(mid.exp()) {
                    Some((w, _)) if w > w0_target => hi = mid,
                    Some(_) => lo = mid,
                    None => hi = mid,
                }
            }
            // the coarse search above used n/4 steps; refine both unknowns with the extrapolated integration
            let delta = (0.5 * (lo + hi)).exp();
            let v0 = solve_v0(f, delta, n / 4).unwrap();
            // for a small F the field moves fast at the end (m_A/H_0 = 20 for F = 0.05): four times as many steps
            let nf = if f < 0.1 { 4 * n } else { n };
            let (delta, v0) = polish(f, w0_target, delta, v0, nf);
            let md = Model { f, v0 };
            let (_, c0, c1, th) = observables(&md, delta, 2 * nf);
            let (w0, h2) = today(f, delta, v0, nf);
            ok &= (h2 - 1.0).abs() < 1e-8;
            let ma = (1.5 * v0).sqrt() / f;
            println!(
                "II. F = {:<5} w_0 target {:<6}: delta = {:.6e}  v0 = {:.6}  w_0 = {:.6}  fit: w0 = {:.4}, wa = {:.4}  theta today = {:.5}  m_A/H0 = {:.4}",
                f, w0_target, delta, v0, w0, c0, c1, th, ma
            );
            let _ = writeln!(table, "{}\t{}\t{:.8e}\t{:.8}\t{:.8}\t{:.6}\t{:.6}\t{:.6}\t{:.6}", f, w0_target, delta, v0, w0, c0, c1, th, ma);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: delta\t{:.12e}", delta);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: v0\t{:.12e}", v0);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: w0_fit\t{:.12e}", c0);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: wa_fit\t{:.12e}", c1);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: m_A/H0\t{:.12e}", ma);
            // the field must still be on its first way down: between the top (0) and the bottom (pi)
            ok &= (w0 - w0_target).abs() < 1e-8 && th > 0.0 && th < PI;
            if (w0_target + 0.82).abs() < 1e-9 {
                // the curve w_de(z) for the figure
                let tr = evolve(&md, delta, 2 * nf);
                for k in (0..tr.len()).step_by(40) {
                    let (l, th, y) = tr[k];
                    let z = (-l).exp() - 1.0;
                    if z <= 3.0 {
                        let _ = writeln!(curves, "{}\t{:.6}\t{:.8}\t{:.8}", f, z, w_of(&md, l, th, y), th);
                    }
                }
            }
        }
    }
    std::fs::write(format!("{dir}quintessence_rust.tsv"), table).expect("write");
    std::fs::write(format!("{dir}wz_curves_rust.tsv"), format!("F\tz\tw_de\ttheta\n{curves}")).expect("write");

    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(res, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{dir}results_rust.tsv"), res).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN darkenergy_rust -->
Execution record of the program `darkenergy_rust`:

```
program         darkenergy_rust
language        Rust
command         cd code/rust/darkenergy && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T13:47:55Z
run time        42 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    64
output sha256   745d0d72cf998ab3a302296f92c69803e4c2665fad2f66a08be7312d88ea6da8
```

Complete output of this execution (standard output and error output):

~~~~
I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)                                 0.4283452880
I.1 m_ds = 0: V(upsilon_star) - V(0)                                                                -6.045606e-4
I.1 m_ds = 0: largest change of V along the flat direction (five angles)                            4.336809e-19
I.2 m_ds = 0: V(non-parallel, angle 30 degrees between Sigma and Upsilon) - V(parallel)              1.108322e-4
I.2 m_ds = 0: V(non-parallel, angle 60 degrees between Sigma and Upsilon) - V(parallel)              3.488894e-4
I.2 m_ds = 0: V(non-parallel, angle 90 degrees between Sigma and Upsilon) - V(parallel)              4.806974e-4
I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha                         0.0344113720
I.4 cutoff in Planck masses per unit of F: k_max/(F M_Pl) = 1/(sqrt(8 pi) f_A)                      5.7966633872
I.4 I2 at M = upsilon_star                                                                          0.0064538072
I.3 m_ds = 0.05: barrier V(alpha=0) - V(alpha=pi/2), exact                                           2.342624e-5
I.3 m_ds = 0.05: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2                         2.368285e-5
I.3 m_ds = 0.05: exact/formula - 1                                                                 -0.0108354102
I.3 m_ds = 0.05: upsilon at the bottom (alpha = pi/2)                                               0.4254170750
I.3 m_ds = 0.05: V at the bottom, measured from zero order parameters (the energy of the first breaking)    -5.834155e-4
I.3 m_ds = 0.05: upsilon at the top (alpha = 0)                                                     0.4235800690
I.3 m_ds = 0.05: largest deviation of the shape from cos^2(alpha)                                    7.097050e-4
I.4 m_ds = 0.05: mass of the axial mode from the curvature, m_A / (2 m_ds)                          0.9931638771
I.4 m_ds = 0.05: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))    0.9999999848
I.3 m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2), exact                                          2.368032e-7
I.3 m_ds = 0.005: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2                        2.368285e-7
I.3 m_ds = 0.005: exact/formula - 1                                                                 -1.068041e-4
I.3 m_ds = 0.005: upsilon at the bottom (alpha = pi/2)                                              0.4283160924
I.3 m_ds = 0.005: V at the bottom, measured from zero order parameters (the energy of the first breaking)    -6.043441e-4
I.3 m_ds = 0.005: upsilon at the top (alpha = 0)                                                    0.4282986049
I.3 m_ds = 0.005: largest deviation of the shape from cos^2(alpha)                                   7.364017e-6
I.4 m_ds = 0.005: mass of the axial mode from the curvature, m_A / (2 m_ds)                         0.9999318457
I.4 m_ds = 0.005: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))    0.9999999843
I.3 m_ds = 0.0005: barrier V(alpha=0) - V(alpha=pi/2), exact                                         2.368283e-9
I.3 m_ds = 0.0005: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2                       2.368285e-9
I.3 m_ds = 0.0005: exact/formula - 1                                                                -1.067791e-6
I.3 m_ds = 0.0005: upsilon at the bottom (alpha = pi/2)                                             0.4283450045
I.3 m_ds = 0.0005: V at the bottom, measured from zero order parameters (the energy of the first breaking)    -6.045584e-4
I.3 m_ds = 0.0005: upsilon at the top (alpha = 0)                                                   0.4283448080
I.3 m_ds = 0.0005: largest deviation of the shape from cos^2(alpha)                                  7.144363e-8
I.4 m_ds = 0.0005: mass of the axial mode from the curvature, m_A / (2 m_ds)                        1.0000012897
I.4 m_ds = 0.0005: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))    1.0000019652
II.0 check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)         0.6850000000
II.0 check: ratio of successive differences of theta(today) for N, 2N, 4N steps (4 for second order)    3.9950415960
II. F = 0.05: cutoff k_max / M_Pl                                                                   0.2898331694
II. F = 0.05  w_0 target -0.95 : delta = 6.586977e-8  v0 = 0.687784  w_0 = -0.950000  fit: w0 = -0.9918, wa = -0.0201  theta today = 0.34195  m_A/H0 = 20.3143
II. F = 0.05  w_0 target -0.9  : delta = 9.128495e-8  v0 = 0.690606  w_0 = -0.900000  fit: w0 = -0.9835, wa = -0.0404  theta today = 0.48522  m_A/H0 = 20.3559
II. F = 0.05  w_0 target -0.82 : delta = 1.185228e-7  v0 = 0.695205  w_0 = -0.820000  fit: w0 = -0.9700, wa = -0.0732  theta today = 0.65463  m_A/H0 = 20.4236
II. F = 0.05  w_0 target -0.7  : delta = 1.455479e-7  v0 = 0.702310  w_0 = -0.700000  fit: w0 = -0.9495, wa = -0.1234  theta today = 0.85252  m_A/H0 = 20.5277
II. F = 0.1: cutoff k_max / M_Pl                                                                    0.5796663387
II. F = 0.1   w_0 target -0.95 : delta = 5.290748e-4  v0 = 0.691099  w_0 = -0.950000  fit: w0 = -0.9839, wa = -0.0381  theta today = 0.36874  m_A/H0 = 10.1816
II. F = 0.1   w_0 target -0.9  : delta = 7.321405e-4  v0 = 0.697287  w_0 = -0.900000  fit: w0 = -0.9677, wa = -0.0765  theta today = 0.52263  m_A/H0 = 10.2271
II. F = 0.1   w_0 target -0.82 : delta = 9.485006e-4  v0 = 0.707377  w_0 = -0.820000  fit: w0 = -0.9416, wa = -0.1383  theta today = 0.70377  m_A/H0 = 10.3008
II. F = 0.1   w_0 target -0.7  : delta = 1.161284e-3  v0 = 0.722984  w_0 = -0.700000  fit: w0 = -0.9020, wa = -0.2321  theta today = 0.91391  m_A/H0 = 10.4138
II. F = 0.1725: cutoff k_max / M_Pl                                                                 0.9999244343
II. F = 0.1725 w_0 target -0.95 : delta = 1.899330e-2  v0 = 0.697084  w_0 = -0.950000  fit: w0 = -0.9742, wa = -0.0576  theta today = 0.41232  m_A/H0 = 5.9279
II. F = 0.1725 w_0 target -0.9  : delta = 2.621645e-2  v0 = 0.709346  w_0 = -0.900000  fit: w0 = -0.9483, wa = -0.1152  theta today = 0.58305  m_A/H0 = 5.9798
II. F = 0.1725 w_0 target -0.82 : delta = 3.383539e-2  v0 = 0.729351  w_0 = -0.820000  fit: w0 = -0.9069, wa = -0.2076  theta today = 0.78226  m_A/H0 = 6.0635
II. F = 0.1725 w_0 target -0.7  : delta = 4.121733e-2  v0 = 0.760317  w_0 = -0.700000  fit: w0 = -0.8448, wa = -0.3465  theta today = 1.01032  m_A/H0 = 6.1909
II. F = 0.34: cutoff k_max / M_Pl                                                                   1.9708655517
II. F = 0.34  w_0 target -0.95 : delta = 1.866271e-1  v0 = 0.718151  w_0 = -0.950000  fit: w0 = -0.9613, wa = -0.0740  theta today = 0.53556  m_A/H0 = 3.0526
II. F = 0.34  w_0 target -0.9  : delta = 2.556829e-1  v0 = 0.751714  w_0 = -0.900000  fit: w0 = -0.9228, wa = -0.1479  theta today = 0.75046  m_A/H0 = 3.1232
II. F = 0.34  w_0 target -0.82 : delta = 3.264661e-1  v0 = 0.806326  w_0 = -0.820000  fit: w0 = -0.8617, wa = -0.2656  theta today = 0.99304  m_A/H0 = 3.2346
II. F = 0.34  w_0 target -0.7  : delta = 3.923402e-1  v0 = 0.890556  w_0 = -0.700000  fit: w0 = -0.7710, wa = -0.4415  theta today = 1.25812  m_A/H0 = 3.3994
II. F = 1: cutoff k_max / M_Pl                                                                      5.7966633872
II. F = 1     w_0 target -0.95 : delta = 9.497424e-1  v0 = 0.924128  w_0 = -0.950000  fit: w0 = -0.9523, wa = -0.0759  theta today = 1.10916  m_A/H0 = 1.1774
II. F = 1     w_0 target -0.9  : delta = 1.225767e0  v0 = 1.164650  w_0 = -0.900000  fit: w0 = -0.9051, wa = -0.1514  theta today = 1.45302  m_A/H0 = 1.3217
II. F = 1     w_0 target -0.82 : delta = 1.460591e0  v0 = 1.552943  w_0 = -0.820000  fit: w0 = -0.8304, wa = -0.2712  theta today = 1.76930  m_A/H0 = 1.5262
II. F = 1     w_0 target -0.7  : delta = 1.639869e0  v0 = 2.145223  w_0 = -0.700000  fit: w0 = -0.7205, wa = -0.4491  theta today = 2.04560  m_A/H0 = 1.7938
ALL CHECKS PASS: true
~~~~
<!-- GQ:END -->

### 6.4 The Python program `darkenergy.py`

<!-- GQ:FILE code/python/darkenergy.py -->
File `code/python/darkenergy.py`:

```
lines    339
bytes    19014
sha256   59e68caf597d19601e0eba2605ffee36d4ddebd55243c91f7871267021ff07aa
```

~~~~
#!/usr/bin/env python3
"""
darkenergy.py -- PROJECT gq, items [3] and [6]: independent check of the Rust
program "darkenergy", and the numbers of the dark matter and dark energy
analysis in ordinary units.

PART I (units k_max = 1).  The second version of the potential of the dark spinor,
    V2 = m_ds Psibar Psi - (G_P/2) Sum_iota [(Psibar tau_iota Psi)^2 + (Psibar i gammaCh tau_iota Psi)^2],
in the mean field with parallel order parameters of length upsilon at the angle alpha:
    V(upsilon, alpha) = upsilon^2/(2 G_P) - (1/(4 pi^2)) Sum_{+-} Int_0^1 k^3 ln((k^2 + M+-^2)/(k^2 + m_ds^2)) dk,
    M+-^2 = m_ds^2 + upsilon^2 +- 2 m_ds upsilon |cos alpha|.
Checked here with Gauss-Legendre quadrature (the Rust program uses Simpson's rule): the barrier
V(alpha = 0) - V(alpha = pi/2) minimized over upsilon, the decay constant f_A = upsilon_star sqrt(I2)
of the angle theta = 2 alpha, and the ratio m_A/(2 m_ds) of the mass of the axial mode,
m_A = sqrt(d^2V/dalpha^2)/(2 f_A), to its exact value 2 m_ds.
(CORRECTION, 5 December 2026: the first version of this program used f_A = 2 upsilon_star sqrt(I2),
twice the true value, and so found half the true mass of the mode and half the true cutoff.)

PART II.  The axial mode in the expanding universe (see the Rust program for the equations):
    h^2 = (Omega_mat exp(-3 l) + v)/(1 - y^2/6),  v = (v0/2)(1 + cos theta),
    dtheta/dl = y/F,  dy/dl = -(3 + dlnh/dl) y + (3 v0/(2F)) sin(theta)/h^2,
    dlnh/dl = -(1/2)(3 Omega_mat exp(-3 l)/h^2 + y^2).
For the displacement delta and the height v0 that the Rust program found for a present equation of
state w_0 = -0.82, this program integrates the same equations with a different method (the
trapezoidal rule, an implicit Adams-Moulton method, solved by Newton's method, with N and 2N steps
and extrapolation; the Rust program uses BDF2) and compares w_0 and h today.  No Runge-Kutta method.

PART III.  Numbers in ordinary units.  Constants (standard values, typed here; the cosmological
ones are those of the Planck 2018 analysis: H_0 = 67.4 km/s/Mpc, Omega_mat = 0.315, cold dark
matter Omega_c h^2 = 0.120): see the code.  Printed: the Hubble rate in eV; the critical and the
dark energy density; the cutoff k_max = F Mbar/(f_A/k_max), the mass of the mode m_A, the mass
parameter m_ds = m_A/2 and the height of the potential that belong to each F; the chance that a
random starting angle lies as close to the top as required; the gauge coupling for which
exp(-8 pi^2/g^2) equals m_ds/k_max (an order-of-magnitude estimate, see the code); the axial mode
as cold matter (the abundance of an oscillating field, and what it requires); the largest coupling
g_N of dark fermion number for which gravity still wins over the repulsion of two dark spinors;
the smallest mass of a dark spinor whose degenerate gas fits into a dwarf
galaxy; the temperature of a zeugon gas allowed by the bound on extra radiation; the Fermi
momentum of the dark matter today for several masses; the masses and radii of the largest dark balls.

USE:    python3 code/python/darkenergy.py       (standard library only)
        Run the Rust program "darkenergy" first: this program reads
        reports/darkenergy/quintessence_rust.tsv and results_rust.tsv.
OUTPUT: reports/darkenergy/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

G_P, OMEGA_MAT, Z_START = 30.0, 0.315, 99.0


def gauss_legendre(n):
    """Nodes and weights of the n-point Gauss-Legendre rule on [-1, 1] (Newton iteration)."""
    xs, ws = [], []
    for i in range(1, n + 1):
        x = math.cos(math.pi * (i - 0.25) / (n + 0.5))
        dp = 1.0
        for _ in range(100):
            p0, p1 = 1.0, x
            for k in range(2, n + 1):
                p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
            dp = n * (x * p1 - p0) / (x * x - 1.0)
            dx = p1 / dp
            x -= dx
            if abs(dx) < 1e-15:
                break
        xs.append(x)
        ws.append(2.0 / ((1.0 - x * x) * dp * dp))
    return xs, ws


XS, WS = gauss_legendre(200)


def int4(f):
    """(1/(8 pi^2)) Int_0^1 k^3 f(k) dk."""
    return sum(w * (0.5 * (1 + x)) ** 3 * f(0.5 * (1 + x)) for x, w in zip(XS, WS)) * 0.5 / (8.0 * math.pi ** 2)


def veff(u, alpha, m):
    b = 2.0 * m * u * abs(math.cos(alpha))
    mp, mm = m * m + u * u + b, max(m * m + u * u - b, 0.0)
    return u * u / (2.0 * G_P) - 2.0 * int4(lambda k: math.log((k * k + mp) / (k * k + m * m)) + math.log((k * k + mm) / (k * k + m * m)))


def golden_min(f, a, b):
    r = (math.sqrt(5.0) - 1.0) / 2.0
    c, d = b - r * (b - a), a + r * (b - a)
    fc, fd = f(c), f(d)
    for _ in range(90):
        if fc < fd:
            b, d, fd = d, c, fc
            c = b - r * (b - a)
            fc = f(c)
        else:
            a, c, fc = c, d, fd
            d = a + r * (b - a)
            fd = f(d)
    return 0.5 * (a + b)


def v_alpha(alpha, m):
    u = golden_min(lambda uu: veff(uu, alpha, m), 0.2, 0.7)
    return veff(u, alpha, m), u


def i2(m):
    return (math.log(1.0 + 1.0 / (m * m)) - 1.0 / (1.0 + m * m)) / (16.0 * math.pi ** 2)


# ---------------- Part II ----------------
def hubble2(f, v0, l, th, y):
    return (OMEGA_MAT * math.exp(-3.0 * l) + 0.5 * v0 * (1.0 + math.cos(th))) / (1.0 - y * y / 6.0)


def rhs(f, v0, l, th, y):
    h2 = hubble2(f, v0, l, th, y)
    dlnh = -0.5 * (3.0 * OMEGA_MAT * math.exp(-3.0 * l) / h2 + y * y)
    return y / f, -(3.0 + dlnh) * y + 1.5 * v0 / f * math.sin(th) / h2


def w_de(f, v0, l, th, y):
    h2 = hubble2(f, v0, l, th, y)
    kin, pot = h2 * y * y / 6.0, 0.5 * v0 * (1.0 + math.cos(th))
    return (kin - pot) / (kin + pot)


def evolve(f, v0, delta, n):
    """Trapezoidal rule with Newton's method from redshift Z_START to today; returns (theta, y) today."""
    l = -math.log(1.0 + Z_START)
    h = -l / n
    th, y = delta, v0 / (3.0 * f) * math.sin(delta) / (OMEGA_MAT * math.exp(-3.0 * l))
    fx, fy = rhs(f, v0, l, th, y)
    for _ in range(n):
        ln = l + h
        tn, yn = th + h * fx, y + h * fy
        for _ in range(60):
            gx, gy = rhs(f, v0, ln, tn, yn)
            r0, r1 = tn - th - 0.5 * h * (fx + gx), yn - y - 0.5 * h * (fy + gy)
            e0, e1 = 1e-7 * (abs(tn) + 1e-9), 1e-7 * (abs(yn) + 1e-9)
            ax, ay = rhs(f, v0, ln, tn + e0, yn)
            bx, by = rhs(f, v0, ln, tn, yn + e1)
            j00, j10 = 1.0 - 0.5 * h * (ax - gx) / e0, -0.5 * h * (ay - gy) / e0
            j01, j11 = -0.5 * h * (bx - gx) / e1, 1.0 - 0.5 * h * (by - gy) / e1
            det = j00 * j11 - j01 * j10
            d0, d1 = (r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det
            tn, yn = tn - d0, yn - d1
            if abs(d0) <= 1e-14 * (abs(tn) + 1e-14) and abs(d1) <= 1e-14 * (abs(yn) + 1e-14):
                break
        l, th, y = ln, tn, yn
        fx, fy = rhs(f, v0, l, th, y)
    return th, y


def today(f, v0, delta, n=3000):
    a, b = evolve(f, v0, delta, n), evolve(f, v0, delta, 2 * n)
    wa, wb = w_de(f, v0, 0.0, *a), w_de(f, v0, 0.0, *b)
    ha, hb = hubble2(f, v0, 0.0, *a), hubble2(f, v0, 0.0, *b)
    return (4.0 * wb - wa) / 3.0, (4.0 * hb - ha) / 3.0


def lane_emden_three_halves(n=40000):
    """First zero xi_1 of the Lane-Emden function of index 3/2 and xi_1^2 |theta'(xi_1)|.

    theta'' + (2/xi) theta' + theta^(3/2) = 0, theta(0) = 1, theta'(0) = 0, as a system for theta and
    phi = -xi^2 theta': theta' = -phi/xi^2, phi' = xi^2 theta^(3/2); start with the series at xi = 0.01;
    trapezoidal rule solved by iteration, with n and 2n steps and extrapolation.
    """
    def run(steps):
        x = 0.01
        h = (4.0 - x) / steps
        th, ph = 1.0 - x * x / 6.0 + x ** 4 / 80.0, x ** 3 / 3.0 - x ** 5 / 20.0
        while True:
            f0, g0 = -ph / (x * x), x * x * max(th, 0.0) ** 1.5
            tn, pn = th + h * f0, ph + h * g0
            for _ in range(50):
                f1, g1 = -pn / ((x + h) ** 2), (x + h) ** 2 * max(tn, 0.0) ** 1.5
                tn, pn = th + 0.5 * h * (f0 + f1), ph + 0.5 * h * (g0 + g1)
            if tn <= 0.0:
                frac = th / (th - tn)
                return x + frac * h, ph + frac * (pn - ph)
            x, th, ph = x + h, tn, pn
    a, b = run(n // 2), run(n)
    return (4.0 * b[0] - a[0]) / 3.0, (4.0 * b[1] - a[1]) / 3.0


def main():
    root = Path(__file__).resolve().parents[2] / "reports"
    rows, worst = [], 0.0

    def add(name, value):
        rows.append((name, value))

    def compare(name, value, reference, tol):
        nonlocal worst
        rel = abs(value / reference - 1.0)
        worst = max(worst, rel / tol)
        rows.append((name, value))
        rows.append((name + ": relative difference from the Rust program", rel))

    rust = {}
    for line in (root / "darkenergy" / "results_rust.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        k, v = line.split("\t")
        rust[k] = float(v)

    # ---- Part I ----
    v0min, u_star = v_alpha(0.5 * math.pi, 0.0)
    compare("I. m_ds = 0: upsilon_star", u_star, rust["I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)"], 1e-7)
    f_a = u_star * math.sqrt(i2(u_star))
    compare("I. decay constant f_A", f_a, rust["I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha"], 1e-7)
    m = 0.005
    vb, _ = v_alpha(0.5 * math.pi, m)
    vt, _ = v_alpha(0.0, m)
    compare("I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)", vt - vb, rust["I.3 m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2), exact"], 1e-5)
    def d2(e):
        return (v_alpha(0.5 * math.pi + e, m)[0] - 2.0 * vb + v_alpha(0.5 * math.pi - e, m)[0]) / (e * e)

    curv = (4.0 * d2(0.02) - d2(0.04)) / 3.0      # second differences with two steps, extrapolated
    compare("I. m_ds = 0.005: m_A/(2 m_ds)", math.sqrt(curv / (4.0 * f_a * f_a)) / (2.0 * m),
            rust["I.4 m_ds = 0.005: mass of the axial mode from the curvature, m_A / (2 m_ds)"], 1e-4)

    # ---- Part II ----
    table = [ln.split("\t") for ln in (root / "darkenergy" / "quintessence_rust.tsv").read_text(encoding="utf-8").splitlines()[1:]]
    cases = {}
    for r in table:
        if len(r) >= 9:
            cases[(float(r[0]), float(r[1]))] = dict(delta=float(r[2]), v0=float(r[3]), w0=float(r[4]), w0fit=float(r[5]), wafit=float(r[6]), ma=float(r[8]))
    fs = sorted({key[0] for key in cases})        # the values of F of the Rust table
    for f in fs:
        c = cases[(f, -0.82)]
        w0, h2 = today(f, c["v0"], c["delta"])
        compare(f"II. F = {f}: w_0 for the delta and v0 of the Rust program", w0, c["w0"], 2e-6)
        compare(f"II. F = {f}: h^2 today", h2, 1.0, 2e-6)

    # ---- Part III: ordinary units ----
    hbar_ev_s = 6.582119569e-16          # eV s
    mpc_km = 3.0856775814913673e19       # km in one megaparsec
    h0 = 67.4 / mpc_km * hbar_ev_s       # the Hubble rate today in eV
    m_pl = 1.220890e28                   # Planck mass G^(-1/2) in eV
    m_bar = m_pl / math.sqrt(8.0 * math.pi)   # reduced Planck mass 1/sqrt(kappa_E) in eV
    rho_crit = 3.0 * h0 ** 2 * m_bar ** 2     # critical density in eV^4
    add("III. Hubble rate H_0 in eV", h0)
    add("III. reduced Planck mass in eV", m_bar)
    add("III. critical density 3 H_0^2 Mbar^2 in eV^4", rho_crit)
    add("III. dark energy density (1 - Omega_mat) rho_crit: fourth root in meV", ((1.0 - OMEGA_MAT) * rho_crit) ** 0.25 * 1e3)
    for f in fs:
        c = cases[(f, -0.82)]
        k_max = f * m_bar / f_a                   # the cutoff in eV: f_A = F Mbar and f_A = 0.0344114 k_max
        m_ds = 0.5 * c["ma"] * h0                 # the mass of the mode is twice the mass parameter
        add(f"III. F = {f}: cutoff k_max / M_Pl  (k_max = F Mbar / {f_a:.6f})", k_max / m_pl)
        add(f"III. F = {f}: mass of the axial mode m_A in eV (w_0 = -0.82)", c["ma"] * h0)
        add(f"III. F = {f}: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)", m_ds)
        add(f"III. F = {f}: mass parameter m_ds in units of H_0", m_ds / h0)
        add(f"III. F = {f}: height of the potential V_A0, fourth root in meV", (c["v0"] * rho_crit) ** 0.25 * 1e3)
        # the starting angle must lie within delta of the top; a random angle between 0 and 2 pi does so with the chance delta/pi
        add(f"III. F = {f}: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)", c["delta"] / math.pi)
        add(f"III. F = {f}: ratio m_ds / k_max", m_ds / k_max)
        # An order-of-magnitude estimate, not a result of the project: if the mass parameter were produced by the
        # instantons of dark isospin, it would be of the order k_max exp(-8 pi^2/g^2) (prefactor ignored); the
        # coupling g for which this equals the m_ds found above:
        add(f"III. F = {f}: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)", math.sqrt(8.0 * math.pi ** 2 / math.log(k_max / m_ds)))
    # The axial mode as cold matter.  A field of mass m_A displaced by the angle theta_i from the bottom of its potential
    # starts to oscillate when the Hubble rate falls below its mass; in the radiation era the exact solution (check A9 of
    # check_axial.wls) gives today the density parameter
    #     Omega_A = (4 Gamma(5/4)^2/(3 pi)) Omega_rad^(3/4) (m_A/H_0)^(1/2) (f_A theta_i/Mbar)^2
    # (small angles; the number of radiation species is taken as today's, which is right for m_A below about 1e-17 eV).
    k_boltzmann = 8.617333e-5            # eV per kelvin
    t_cmb = 2.7255 * k_boltzmann         # temperature of the cosmic microwave background in eV
    omega_gamma = (math.pi ** 2 / 15.0) * t_cmb ** 4 / rho_crit
    omega_rad = omega_gamma * (1.0 + (7.0 / 8.0) * (4.0 / 11.0) ** (4.0 / 3.0) * 3.044)
    coeff_mis = 4.0 * math.gamma(1.25) ** 2 / (3.0 * math.pi) * omega_rad ** 0.75
    omega_cdm = 0.120 / 0.674 ** 2
    add("III. radiation today (photons and three kinds of massless neutrinos): Omega_rad", omega_rad)
    add("III. axial mode as cold matter: Omega_A / [(m_A/H_0)^(1/2) (f_A theta_i/Mbar)^2]", coeff_mis)
    add("III. cold dark matter today: Omega_cdm", omega_cdm)
    for label, m_a in (("2e-20 eV", 2.0e-20), ("3e-19 eV", 3.0e-19), ("1e-17 eV", 1.0e-17)):
        f_theta = math.sqrt(omega_cdm / (coeff_mis * math.sqrt(m_a / h0)))     # f_A theta_i / Mbar
        add(f"III. m_A = {label}: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter", f_theta)
        add(f"III. m_A = {label}: the same, f_A theta_i in GeV", f_theta * m_bar * 1e-9)
        add(f"III. m_A = {label}: cutoff k_max / M_Pl for theta_i = 1", f_theta * m_bar / f_a / m_pl)
        add(f"III. m_A = {label}: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)", 0.5 * m_a / (f_theta * m_bar / f_a))
    # The repulsion of two dark spinors by the gauge boson of dark fermion number, g_N^2/(4 pi r), against their
    # gravitational attraction, m_star^2/(M_Pl^2 r): gravity wins if g_N < sqrt(4 pi) m_star/M_Pl, m_star = 0.428345 k_max.
    for label, kmax_ev in (("1 keV", 1.0e3), ("1 GeV", 1.0e9), ("4.5e5 GeV", 4.5e14), ("4.5e8 GeV", 4.5e17), ("M_Pl", m_pl)):
        add(f"III. k_max = {label}: largest g_N for which gravity wins over the number repulsion", math.sqrt(4.0 * math.pi) * 0.428345 * kmax_ev / m_pl)
    # The degenerate gas of dark spinors in a dwarf galaxy.  A cold, non-relativistic Fermi gas of particles of mass m
    # with g = 4 modes has the pressure P = K rho^(5/3), K = (1/5)(6 pi^2/g)^(2/3)/m^(8/3); a ball of it held together
    # by its own (Newtonian) gravity obeys M R^3 = C/(G^3 m^8) with
    # C = 4 pi (5 Khat/(8 pi))^3 xi1^3 (xi1^2 |theta'(xi1)|), Khat = (1/5)(6 pi^2/g)^(2/3),
    # where xi1 and xi1^2 |theta'(xi1)| belong to the Lane-Emden function of index 3/2, computed here.
    xi1, mfac = lane_emden_three_halves()
    add("III. Lane-Emden function of index 3/2: first zero xi_1", xi1)
    add("III. Lane-Emden function of index 3/2: xi_1^2 |theta'(xi_1)|", mfac)
    khat = 0.2 * (6.0 * math.pi ** 2 / 4.0) ** (2.0 / 3.0)
    c_le = 4.0 * math.pi * (5.0 * khat / (8.0 * math.pi)) ** 3 * xi1 ** 3 * mfac
    add("III. constant C of M R^3 = C/(G^3 m^8) for four fermion modes", c_le)
    ev_kg = 1.78266192e-36               # kg per eV
    m_sun_ev = 1.98841e30 / ev_kg        # solar mass in eV
    hbar_c_ev_m = 1.973269804e-7         # eV m
    pc_m = 3.0856775814913673e16
    mass, radius = 1.0e7 * m_sun_ev, 300.0 * pc_m / hbar_c_ev_m    # 10^7 solar masses within 300 parsec, in eV and 1/eV
    m_min = (c_le * m_pl ** 6 / (mass * radius ** 3)) ** 0.125
    add("III. dwarf galaxy (10^7 solar masses within 300 pc): mass of the dark spinor for which the degenerate gas has this size, in eV", m_min)
    # the zeugon as radiation: Delta N_eff = (8/7)(11/4)^(4/3) xi^4 for a massless vector with temperature xi T_photon
    coeff = (8.0 / 7.0) * (11.0 / 4.0) ** (4.0 / 3.0)
    add("III. zeugon gas: Delta N_eff / xi^4", coeff)
    dn_max = 2.99 + 2 * 0.17 - 3.044
    add("III. largest Delta N_eff allowed at two standard deviations (N_eff = 2.99 +- 0.17, standard value 3.044)", dn_max)
    add("III. largest temperature ratio xi of the zeugon gas", (dn_max / coeff) ** 0.25)
    # the Fermi momentum of the dark matter today (four modes: n = 2 k_F^3/(3 pi^2)) for several masses
    h_small = 0.674
    rho_dm = 0.120 / h_small ** 2 * rho_crit
    add("III. cold dark matter density today: fourth root in meV", rho_dm ** 0.25 * 1e3)
    for label, mass_ev in (("0.3 keV", 300.0), ("1 keV", 1.0e3), ("1 GeV", 1.0e9), ("0.43 M_Pl", 0.428345 * m_pl)):
        k_f = (1.5 * math.pi ** 2 * rho_dm / mass_ev) ** (1.0 / 3.0)
        add(f"III. m_star = {label}: Fermi velocity k_F/m_star of the dark matter at its mean density today", k_f / mass_ev)
        add(f"III. m_star = {label}: w_E = k_F^2/(5 m_star^2) today", (k_f / mass_ev) ** 2 / 5.0)
    # the largest dark ball: M_max = 1.240691 M_Pl^3/k_max^2 (a result of the project: the largest mass of a ball of the
    # superfluid in hydrostatic equilibrium, computed by three agreeing programs)
    mmax = 1.240691
    rmax = 13.486398                     # its radius in units M_Pl/k_max^2 (same computation)
    for label, kmax_ev in (("1 GeV", 1.0e9), ("4.5e5 GeV", 4.5e14), ("4.5e8 GeV", 4.5e17), ("M_Pl", m_pl)):
        add(f"III. k_max = {label}: largest mass of a dark ball in solar masses", mmax * m_pl ** 3 / kmax_ev ** 2 / m_sun_ev)
        add(f"III. k_max = {label}: radius of that ball in metres", rmax * m_pl / kmax_ev ** 2 * hbar_c_ev_m)

    ok = worst <= 1.0
    with open(root / "darkenergy" / "results_python.tsv", "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:118s} {v:.8f}" if 1e-3 <= abs(v) < 1e6 else f"{k:118s} {v:.6e}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"agrees with the Rust values within the stated tolerances (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN darkenergy_python -->
Execution record of the program `darkenergy_python`:

```
program         darkenergy_python
language        Python
command         timeout -k 10 360 python3 code/python/darkenergy.py
started (UTC)   2026-12-05T13:48:37Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    117
output sha256   0ad186784e8c9ea37de16815157840d4ccd16bdd7591935775512a8036e55040
```

Complete output of this execution (standard output and error output):

~~~~
I. m_ds = 0: upsilon_star                                                                                              0.42834529
I. m_ds = 0: upsilon_star: relative difference from the Rust program                                                   9.814372e-14
I. decay constant f_A                                                                                                  0.03441137
I. decay constant f_A: relative difference from the Rust program                                                       1.096900e-13
I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)                                                                    2.368032e-07
I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2): relative difference from the Rust program                         1.450917e-11
I. m_ds = 0.005: m_A/(2 m_ds)                                                                                          0.99993185
I. m_ds = 0.005: m_A/(2 m_ds): relative difference from the Rust program                                               4.197068e-09
II. F = 0.05: w_0 for the delta and v0 of the Rust program                                                             -0.82000006
II. F = 0.05: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                  7.534738e-08
II. F = 0.05: h^2 today                                                                                                1.00000000
II. F = 0.05: h^2 today: relative difference from the Rust program                                                     2.586567e-09
II. F = 0.1: w_0 for the delta and v0 of the Rust program                                                              -0.82000007
II. F = 0.1: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                   8.075308e-08
II. F = 0.1: h^2 today                                                                                                 1.00000001
II. F = 0.1: h^2 today: relative difference from the Rust program                                                      1.212324e-08
II. F = 0.1725: w_0 for the delta and v0 of the Rust program                                                           -0.82000001
II. F = 0.1725: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                6.875973e-09
II. F = 0.1725: h^2 today                                                                                              1.00000001
II. F = 0.1725: h^2 today: relative difference from the Rust program                                                   5.206862e-09
II. F = 0.34: w_0 for the delta and v0 of the Rust program                                                             -0.82000000
II. F = 0.34: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                  1.560645e-09
II. F = 0.34: h^2 today                                                                                                1.00000000
II. F = 0.34: h^2 today: relative difference from the Rust program                                                     1.747257e-09
II. F = 1.0: w_0 for the delta and v0 of the Rust program                                                              -0.82000000
II. F = 1.0: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                   1.432928e-09
II. F = 1.0: h^2 today                                                                                                 1.00000000
II. F = 1.0: h^2 today: relative difference from the Rust program                                                      4.008887e-09
III. Hubble rate H_0 in eV                                                                                             1.437723e-33
III. reduced Planck mass in eV                                                                                         2.435323e+27
III. critical density 3 H_0^2 Mbar^2 in eV^4                                                                           3.677771e-11
III. dark energy density (1 - Omega_mat) rho_crit: fourth root in meV                                                  2.24036521
III. F = 0.05: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                        0.28983317
III. F = 0.05: mass of the axial mode m_A in eV (w_0 = -0.82)                                                          2.936346e-32
III. F = 0.05: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                         1.468173e-32
III. F = 0.05: mass parameter m_ds in units of H_0                                                                     10.21179700
III. F = 0.05: height of the potential V_A0, fourth root in meV                                                        2.24866340
III. F = 0.05: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                     3.772699e-08
III. F = 0.05: ratio m_ds / k_max                                                                                      4.149088e-60
III. F = 0.05: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                                0.75990524
III. F = 0.1: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                         0.57966634
III. F = 0.1: mass of the axial mode m_A in eV (w_0 = -0.82)                                                           1.480970e-32
III. F = 0.1: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                          7.404850e-33
III. F = 0.1: mass parameter m_ds in units of H_0                                                                      5.15040250
III. F = 0.1: height of the potential V_A0, fourth root in meV                                                         2.25844197
III. F = 0.1: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                      3.019171e-04
III. F = 0.1: ratio m_ds / k_max                                                                                       1.046313e-60
III. F = 0.1: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                                 0.75610579
III. F = 0.1725: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                      0.99992443
III. F = 0.1725: mass of the axial mode m_A in eV (w_0 = -0.82)                                                        8.717663e-33
III. F = 0.1725: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                       4.358831e-33
III. F = 0.1725: mass parameter m_ds in units of H_0                                                                   3.03176100
III. F = 0.1725: height of the potential V_A0, fourth root in meV                                                      2.27578060
III. F = 0.1725: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                   0.01077014
III. F = 0.1725: ratio m_ds / k_max                                                                                    3.570478e-61
III. F = 0.1725: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                              0.75317980
III. F = 0.34: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                        1.97086555
III. F = 0.34: mass of the axial mode m_A in eV (w_0 = -0.82)                                                          4.650474e-33
III. F = 0.34: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                         2.325237e-33
III. F = 0.34: mass parameter m_ds in units of H_0                                                                     1.61730550
III. F = 0.34: height of the potential V_A0, fourth root in meV                                                        2.33358630
III. F = 0.34: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                     0.10391738
III. F = 0.34: ratio m_ds / k_max                                                                                      9.663482e-62
III. F = 0.34: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                                0.74966837
III. F = 1.0: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                         5.79666339
III. F = 1.0: mass of the axial mode m_A in eV (w_0 = -0.82)                                                           2.194313e-33
III. F = 1.0: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                          1.097156e-33
III. F = 1.0: mass parameter m_ds in units of H_0                                                                      0.76312100
III. F = 1.0: height of the potential V_A0, fourth root in meV                                                         2.74906539
III. F = 1.0: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                      0.46492062
III. F = 1.0: ratio m_ds / k_max                                                                                       1.550293e-62
III. F = 1.0: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                                 0.74483333
III. radiation today (photons and three kinds of massless neutrinos): Omega_rad                                        9.207134e-05
III. axial mode as cold matter: Omega_A / [(m_A/H_0)^(1/2) (f_A theta_i/Mbar)^2]                                       3.277362e-04
III. cold dark matter today: Omega_cdm                                                                                 0.26415659
III. m_A = 2e-20 eV: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter                        0.01470042
III. m_A = 2e-20 eV: the same, f_A theta_i in GeV                                                                      3.580028e+16
III. m_A = 2e-20 eV: cutoff k_max / M_Pl for theta_i = 1                                                               0.08521340
III. m_A = 2e-20 eV: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)                                         9.612040e-48
III. m_A = 3e-19 eV: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter                        0.00746977
III. m_A = 3e-19 eV: the same, f_A theta_i in GeV                                                                      1.819129e+16
III. m_A = 3e-19 eV: cutoff k_max / M_Pl for theta_i = 1                                                               0.04329972
III. m_A = 3e-19 eV: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)                                         2.837459e-46
III. m_A = 1e-17 eV: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter                        0.00310876
III. m_A = 1e-17 eV: the same, f_A theta_i in GeV                                                                      7.570838e+15
III. m_A = 1e-17 eV: cutoff k_max / M_Pl for theta_i = 1                                                               0.01802044
III. m_A = 1e-17 eV: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)                                         2.272626e-44
III. k_max = 1 keV: largest g_N for which gravity wins over the number repulsion                                       1.243719e-25
III. k_max = 1 GeV: largest g_N for which gravity wins over the number repulsion                                       1.243719e-19
III. k_max = 4.5e5 GeV: largest g_N for which gravity wins over the number repulsion                                   5.596733e-14
III. k_max = 4.5e8 GeV: largest g_N for which gravity wins over the number repulsion                                   5.596733e-11
III. k_max = M_Pl: largest g_N for which gravity wins over the number repulsion                                        1.51844349
III. Lane-Emden function of index 3/2: first zero xi_1                                                                 3.65375374
III. Lane-Emden function of index 3/2: xi_1^2 |theta'(xi_1)|                                                           2.71405512
III. constant C of M R^3 = C/(G^3 m^8) for four fermion modes                                                          22.96723820
III. dwarf galaxy (10^7 solar masses within 300 pc): mass of the dark spinor for which the degenerate gas has this size, in eV 300.25094411
III. zeugon gas: Delta N_eff / xi^4                                                                                    4.40320466
III. largest Delta N_eff allowed at two standard deviations (N_eff = 2.99 +- 0.17, standard value 3.044)               0.28600000
III. largest temperature ratio xi of the zeugon gas                                                                    0.50483481
III. cold dark matter density today: fourth root in meV                                                                1.76547487
III. m_star = 0.3 keV: Fermi velocity k_F/m_star of the dark matter at its mean density today                          2.608860e-07
III. m_star = 0.3 keV: w_E = k_F^2/(5 m_star^2) today                                                                  1.361230e-14
III. m_star = 1 keV: Fermi velocity k_F/m_star of the dark matter at its mean density today                            5.239370e-08
III. m_star = 1 keV: w_E = k_F^2/(5 m_star^2) today                                                                    5.490199e-16
III. m_star = 1 GeV: Fermi velocity k_F/m_star of the dark matter at its mean density today                            5.239370e-16
III. m_star = 1 GeV: w_E = k_F^2/(5 m_star^2) today                                                                    5.490199e-32
III. m_star = 0.43 M_Pl: Fermi velocity k_F/m_star of the dark matter at its mean density today                        5.771899e-41
III. m_star = 0.43 M_Pl: w_E = k_F^2/(5 m_star^2) today                                                                6.662964e-82
III. k_max = 1 GeV: largest mass of a dark ball in solar masses                                                        2.02421338
III. k_max = 1 GeV: radius of that ball in metres                                                                      32490.69331324
III. k_max = 4.5e5 GeV: largest mass of a dark ball in solar masses                                                    9.996115e-12
III. k_max = 4.5e5 GeV: radius of that ball in metres                                                                  1.604479e-07
III. k_max = 4.5e8 GeV: largest mass of a dark ball in solar masses                                                    9.996115e-18
III. k_max = 4.5e8 GeV: radius of that ball in metres                                                                  1.604479e-13
III. k_max = M_Pl: largest mass of a dark ball in solar masses                                                         1.358011e-38
III. k_max = M_Pl: radius of that ball in metres                                                                       2.179746e-34
AGREES WITH THE RUST PROGRAM: True
~~~~
<!-- GQ:END -->

### 6.5 The Wolfram program `darkenergy.wls` (the solver IDA and the figures)

<!-- GQ:FILE code/wolfram/darkenergy.wls -->
File `code/wolfram/darkenergy.wls`:

```
lines    140
bytes    13365
sha256   33546cfad67a36bb6fddb2d875be1eae05e9c5546bb70aa616acbbbec6dbe390
```

~~~~
(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   darkenergy.wls -- PROJECT gq, items [3] and [6]: third, independent computation
   of the axial mode of the second potential of the dark spinor and of its
   evolution as dark energy, and the three figures of this part of the project.

   PART I (units kmax = 1).  Parallel order parameters of length u at the angle al; mass parameter m:
     V(u, al) = u^2/(2 gP) - (1/(4 Pi^2)) Sum_{+-} Int_0^1 k^3 Log[(k^2 + Mpm^2)/(k^2 + m^2)] dk,
     Mpm^2 = m^2 + u^2 +- 2 m u |Cos[al]|.
   Computed here with NIntegrate and FindMinimum: the minimum ustar for m = 0, the barrier
   V(al = 0) - V(al = Pi/2) for m = 0.005, the decay constant fA = ustar Sqrt[I2] of the angle th = 2 al
   (the kinetic term of the mode is (fA^2/2)(d th)^2; then the potential is (V0/2)(1 + Cos[th]) with
   V0 = 8 fA^2 m^2 and the mass of the mode is 2 m: exact algebra in check_axial.wls, checks A6 to A8).
   (CORRECTION, 5 December 2026: the first version of this program used fA = 2 ustar Sqrt[I2], twice the
   true value, and so its figures showed half the true cutoff.)
   PART II.  The axial mode in the expanding universe; l = Log[a]; th the angle from the top of its potential;
   F = fA/(reduced Planck mass); y = F th'; h = H/H0; v = (v0/2)(1 + Cos[th]); Omat the present matter fraction:
     h^2 = (Omat Exp[-3 l] + v)/(1 - y^2/6),   th' = y/F,
     y' = -(3 + dlnh) y + (3 v0/(2 F)) Sin[th]/h^2,   dlnh = -(1/2)(3 Omat Exp[-3 l]/h^2 + y^2).
   METHOD: NDSolve with Method -> "IDA" (the backward differentiation solver of the SUNDIALS library), from
   redshift 99 to today, for the displacement and the height that the Rust program found for a present equation
   of state -0.82; the present equation of state and the present Hubble rate are compared with the Rust program.
   OUTPUT: reports/darkenergy/results_wolfram.tsv; reports/darkenergy/wz_points_wolfram.tsv (the points of the
           curves of the equation of state: F, z, w_de); figures/fig_axial_potential, fig_dark_energy_w,
           fig_w0_wa, fig_axial_start (each .pdf and .png)
   RUN (after the Rust program, whose tables it reads):
        code/scripts/wolfram_run.sh code/wolfram/darkenergy.wls   (from the top folder of the repository)
   =========================================================================== *)
gP = 30.; omat = 0.315; zStart = 99.;
rows = {}; worst = 0.;
compare[name_, value_, reference_, tol_] := Module[{rel = Abs[value/reference - 1]},
   worst = Max[worst, rel/tol]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": relative difference from the Rust program", rel}];
   Print[StringPadRight[name, 62], StringPadRight[ToString[value, InputForm], 24], " relative difference from the Rust program: ", ToString[rel, InputForm]]];
rust = Association[Rule @@@ Select[Rest[Import["reports/darkenergy/results_rust.tsv", "TSV"]], Length[#] == 2 &]];

(* ---- Part I ---- *)
int4[f_] := NIntegrate[k^3 f[k], {k, 0, 1}, PrecisionGoal -> 12, AccuracyGoal -> Infinity, Method -> {"GlobalAdaptive", "SymbolicProcessing" -> 0}]/(8 Pi^2);
veff[u_?NumericQ, al_?NumericQ, m_] := Module[{b = 2 m u Abs[Cos[al]], mp, mm},
   mp = m^2 + u^2 + b; mm = Max[m^2 + u^2 - b, 0.];
   u^2/(2 gP) - 2 int4[Function[k, Log[(k^2 + mp)/(k^2 + m^2)] + Log[(k^2 + mm)/(k^2 + m^2)]]]];
valpha[al_, m_] := Module[{uu, r}, r = FindMinimum[veff[uu, al, m], {uu, 0.4, 0.3, 0.6}, AccuracyGoal -> 7, PrecisionGoal -> 7]; {r[[1]], uu /. r[[2]]}];
i2[m_] := (Log[1 + 1/m^2] - 1/(1 + m^2))/(16 Pi^2);
{vmin0, ustar} = valpha[Pi/2., 0.];
compare["I. m_ds = 0: upsilon_star", ustar, rust["I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)"], 10.^-6];
fA = ustar Sqrt[i2[ustar]];
compare["I. decay constant f_A", fA, rust["I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha"], 10.^-6];
kmaxPerF = 1/(Sqrt[8 Pi] fA);        (* the cutoff in Planck masses for F = 1: kmax = F Mbar/(fA/kmax), M_Pl = Sqrt[8 Pi] Mbar *)
compare["I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)", valpha[0., 0.005][[1]] - valpha[Pi/2., 0.005][[1]], rust["I.3 m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2), exact"], 10.^-5];

(* ---- Part II: the IDA solver ---- *)
table = Select[Rest[Import["reports/darkenergy/quintessence_rust.tsv", "TSV"]], Length[#] >= 9 &];     (* F, w0 target, delta, v0, w0, w0fit, wafit, theta, mA/H0 *)
h2of[ff_, v0_, l_, th_, y_] := (omat Exp[-3 l] + (v0/2) (1 + Cos[th]))/(1 - y^2/6);
wOf[ff_, v0_, l_, th_, y_] := With[{kin = h2of[ff, v0, l, th, y] y^2/6, pot = (v0/2) (1 + Cos[th])}, (kin - pot)/(kin + pot)];
solve[ff_, v0_, delta_] := Module[{l0 = -Log[1 + zStart], th, y, l, sol},
   sol = NDSolve[{th'[l] == y[l]/ff,
      y'[l] == -(3 - (1/2) (3 omat Exp[-3 l]/h2of[ff, v0, l, th[l], y[l]] + y[l]^2)) y[l] + (3 v0/(2 ff)) Sin[th[l]]/h2of[ff, v0, l, th[l], y[l]],
      th[l0] == delta, y[l0] == v0/(3 ff) Sin[delta]/(omat Exp[-3 l0])}, {th, y}, {l, l0, 0},
     Method -> "IDA", AccuracyGoal -> 22, PrecisionGoal -> 11, MaxSteps -> 10^6];
   (* AccuracyGoal 22: the error test must be a RELATIVE one, because for a small F the angle starts at 1e-7
      and grows by a factor of several millions; with an absolute tolerance of 1e-13 the first part of the
      path would be computed to six digits only *)
   {th /. First[sol], y /. First[sol]}];
fs = Union[table[[All, 1]]];        (* the values of F of the Rust table *)
fsLabel = Map[If[# == Round[#], ToString[Round[#]] <> ".0", ToString[#]] &, fs];
curvesOwn = {};
Do[Module[{c = SelectFirst[table, Abs[#[[1]] - ff] < 10^-9 && Abs[#[[2]] + 0.82] < 10^-9 &], th, y},
   {th, y} = solve[ff, c[[4]], c[[3]]];
   compare["II. F = " <> ToString[ff] <> ": w_0", wOf[ff, c[[4]], 0., th[0.], y[0.]], c[[5]], 2.*10^-6];
   compare["II. F = " <> ToString[ff] <> ": h^2 today", h2of[ff, c[[4]], 0., th[0.], y[0.]], 1., 2.*10^-6];
   AppendTo[curvesOwn, Table[{zz, wOf[ff, c[[4]], -Log[1 + zz], th[-Log[1 + zz]], y[-Log[1 + zz]]]}, {zz, {0., 0.5, 1., 2.}}]]], {ff, fs}];
(* the points of the curves, for the figures (also read by the figure program of the manuscript) *)
Export["reports/darkenergy/wz_points_wolfram.tsv", Join[{{"F", "z", "w_de"}},
   Flatten[Table[{fs[[ii]], pt[[1]], ToString[pt[[2]], InputForm]}, {ii, Length[fs]}, {pt, curvesOwn[[ii]]}], 1]], "TSV"];
ok = worst <= 1.;
Print["AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/darkenergy/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"agrees with the Rust values within the stated tolerances (1 = yes)", If[ok, 1, 0]}}], "TSV"];

(* ---- the figures ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451]; purple = RGBColor[0.8, 0.475, 0.655]; sky = RGBColor[0.337, 0.706, 0.914];
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
(* figure 1: the potential of the axial angle *)
ac = numeric[Import["reports/darkenergy/alpha_curve_rust.tsv", "TSV"]];               (* alpha, exact(0.05), formula(0.05), exact(0.005), formula(0.005) *)
top = ac[[1, 3]];
fig1 = Show[
   Plot[Cos[x]^2, {x, 0, Pi}, PlotStyle -> Directive[blue, AbsoluteThickness[2]], Frame -> True, PlotRange -> {{0, Pi}, {-0.05, 1.08}},
    FrameTicks -> {{Automatic, None}, {{{0, "0"}, {Pi/4, "\[Pi]/4"}, {Pi/2, "\[Pi]/2"}, {3 Pi/4, "3\[Pi]/4"}, {Pi, "\[Pi]"}}, None}},
    FrameLabel -> {lab[Row[{"angle ", Subscript["\[Alpha]", "A"], " between the scalar and the pseudoscalar order parameter"}]],
      lab[Row[{"potential of the angle / (8 ", Subscript[it["f"], "A"]^2, " ", Subscript[it["m"], "ds"]^2, ")"}]]},
    PlotLegends -> Placed[LineLegend[{lab[Row[{"leading formula  ", Superscript["cos", "2"], Subscript["\[Alpha]", "A"]}]]}], {0.5, 0.88}], LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}],
   ListPlot[Transpose[{ac[[All, 1]], ac[[All, 2]]/top}], PlotStyle -> Directive[Black, PointSize[0.014]]],
   Graphics[{Black, Text[lab[Row[{"dots: exact one-loop potential, ", Subscript[it["m"], "ds"], " = 0.05 ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"]}]], {Pi/2, 0.76}]}]];
Export["figures/fig_axial_potential.pdf", fig1]; Export["figures/fig_axial_potential.png", fig1, ImageResolution -> 200];
(* figure 2: the equation of state of the axial mode against redshift *)
wz = numeric[Import["reports/darkenergy/wz_curves_rust.tsv", "TSV"]];                 (* F, z, w, theta *)
styles = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed],
   Directive[purple, AbsoluteThickness[2], Dotted], Directive[Black, AbsoluteThickness[1.3]]};
fig2 = Show[
   ListLinePlot[Table[SortBy[Select[wz, Abs[#[[1]] - ff] < 10^-9 &][[All, {2, 3}]], First], {ff, fs}], PlotStyle -> styles, Frame -> True,
    PlotRange -> {{0, 3}, {-1.01, -0.8}},
    FrameLabel -> {lab[Row[{"redshift ", it["z"]}]], lab[Row[{"equation of state of the axial mode  ", Subscript[it["w"], "de"]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{Subscript[it["f"], "A"], " = ", fsLabel[[ii]], " ", Subscript[OverBar[it["M"]], "Pl"], "  (", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], " = ", ToString[NumberForm[fs[[ii]] kmaxPerF, {3, 2}]], " ", Subscript[it["M"], "Pl"], ")"}]], {ii, Length[fs]}]], {0.68, 0.7}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}],
   ListPlot[Flatten[curvesOwn, 1], PlotStyle -> Directive[Black, PointSize[0.014]]]];
Export["figures/fig_dark_energy_w.pdf", fig2]; Export["figures/fig_dark_energy_w.png", fig2, ImageResolution -> 200];
(* figure 3: the plane of the two fitted parameters; observational values from the abstract of DES Collaboration, arXiv:2605.27221 (2026) *)
tracks = Table[SortBy[Select[table, Abs[#[[1]] - ff] < 10^-9 &][[All, {6, 7}]], First], {ff, fs}];
obs = {{-0.84, -0.53, 0.07, 0.06, 0.28, 0.33}, {-0.82, -0.63, 0.05, 0.05, 0.18, 0.21}};   (* w0, wa, minus and plus errors of w0, minus and plus errors of wa *)
cross[{w0_, wa_, m0_, p0_, ma_, pa_}, style_] := {style, Line[{{w0 - m0, wa}, {w0 + p0, wa}}], Line[{{w0, wa - ma}, {w0, wa + pa}}], PointSize[0.016], Point[{w0, wa}]};
fig3 = Show[
   ListLinePlot[tracks, PlotStyle -> styles, PlotMarkers -> {Automatic, 7}, Frame -> True, PlotRange -> {{-1.02, -0.56}, {-0.95, 0.08}},
    FrameLabel -> {lab[Row[{"fitted  ", Subscript[it["w"], "0"]}]], lab[Row[{"fitted  ", Subscript[it["w"], it["a"]]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{Subscript[it["f"], "A"], " = ", fsLabel[[ii]], " ", Subscript[OverBar[it["M"]], "Pl"]}]], {ii, Length[fs]}]], {0.825, 0.77}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}],
   Graphics[{cross[obs[[1]], Directive[GrayLevel[0.45], AbsoluteThickness[1.5]]], cross[obs[[2]], Directive[Black, AbsoluteThickness[1.5]]],
     Black, Text[lab["DES + DESI"], {-0.925, -0.50}], Text[lab["DES + DESI + CMB"], {-0.742, -0.69}],
     PointSize[0.02], Point[{-1, 0}], Text[lab["cosmological constant"], {-0.925, 0.035}]}]];
Export["figures/fig_w0_wa.pdf", fig3]; Export["figures/fig_w0_wa.png", fig3, ImageResolution -> 200];
(* figure 4: how close to the top of its potential the angle must start, against the cutoff *)
targets = {-0.95, -0.9, -0.82, -0.7};
startTracks = Table[SortBy[Map[{#[[1]] kmaxPerF, #[[3]]} &, Select[table, Abs[#[[2]] - ww] < 10^-9 &]], First], {ww, targets}];
styles4 = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed],
   Directive[Black, AbsoluteThickness[1.3]]};
fig4 = ListLogLogPlot[startTracks, Joined -> True, PlotStyle -> styles4, PlotMarkers -> {Automatic, 7}, Frame -> True,
   PlotRange -> {{0.2, 8}, {10^-8, 5}},
   FrameLabel -> {lab[Row[{"cutoff  ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], " / ", Subscript[it["M"], "Pl"]}]],
     lab[Row[{"starting displacement  ", Subscript["\[Delta]", "A"], "  from the top (radian)"}]]},
   PlotLegends -> Placed[LineLegend[Table[lab[Row[{"present ", Subscript[it["w"], "de"], " = ", ToString[NumberForm[targets[[ii]], {3, 2}]]}]], {ii, 4}]], {0.72, 0.3}],
   GridLines -> {{1.}, None}, GridLinesStyle -> Directive[GrayLevel[0.6], Dashed],
   LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}];
Export["figures/fig_axial_start.pdf", fig4]; Export["figures/fig_axial_start.png", fig4, ImageResolution -> 200];
Print["written figures/fig_axial_potential, fig_dark_energy_w, fig_w0_wa, fig_axial_start (.pdf and .png)"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN darkenergy_wolfram -->
Execution record of the program `darkenergy_wolfram`:

```
program         darkenergy_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/darkenergy.wls
started (UTC)   2026-12-05T13:48:38Z
run time        4 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    17
output sha256   98ff510d69dd3c8634c1cfcc2e5bc19cde0fc1224149479c2398d1a6929dbab0
```

Complete output of this execution (standard output and error output):

~~~~
I. m_ds = 0: upsilon_star                                     0.42834528063961813      relative difference from the Rust program: 1.7205703084499646*^-8
I. decay constant f_A                                         0.03441137182683022      relative difference from the Rust program: 5.152069437741602*^-9
I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)           2.368032103812652*^-7    relative difference from the Rust program: 9.015121982258734*^-12
II. F = 0.05: w_0                                             -0.8200000223962983      relative difference from the Rust program: 2.731255888122064*^-8
II. F = 0.05: h^2 today                                       0.9999999998463128       relative difference from the Rust program: 1.5368717409813826*^-10
II. F = 0.1: w_0                                              -0.8200000648273034      relative difference from the Rust program: 7.905768706351068*^-8
II. F = 0.1: h^2 today                                        1.0000000119201307       relative difference from the Rust program: 1.1920130660314499*^-8
II. F = 0.1725: w_0                                           -0.8200000051966275      relative difference from the Rust program: 6.337350644258777*^-9
II. F = 0.1725: h^2 today                                     1.000000005073527        relative difference from the Rust program: 5.0735269319091*^-9
II. F = 0.34: w_0                                             -0.8200000012646842      relative difference from the Rust program: 1.5422978449919356*^-9
II. F = 0.34: h^2 today                                       0.9999999982441071       relative difference from the Rust program: 1.7558928755434522*^-9
II. F = 1.: w_0                                               -0.8199999988466181      relative difference from the Rust program: 1.4065633102688935*^-9
II. F = 1.: h^2 today                                         0.999999995965535        relative difference from the Rust program: 4.034464984314923*^-9
AGREES WITH THE RUST PROGRAM: True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_axial_potential, fig_dark_energy_w, fig_w0_wa, fig_axial_start (.pdf and .png)
~~~~
<!-- GQ:END -->

**The message in this output.** When the kernel writes a PNG file of a figure it prints the message
"RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed." The PNG files are
written all the same. They and the PDF files of the four figures were inspected by eye; the third figure was drawn
again twice after inspection, because its legend first covered a curve and then was cut off at the edge. The numbers of
the program are computed and printed before the message.

### 6.6 The Rust program `eos`

<!-- GQ:FILE code/rust/eos/Cargo.toml -->
File `code/rust/eos/Cargo.toml`:

```
lines    11
bytes    311
sha256   3ed21f43233270159cbc87e9be8ac5873d5269409f3c87657d196da1194b5acf
```

~~~~
[package]
name = "eos"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, items [3],[6]: equation of state of the superfluid of dark spinor pairs (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/eos/src/main.rs -->
File `code/rust/eos/src/main.rs`:

```
lines    120
bytes    5590
sha256   1c7ac3cea3b533ba89767112cefdbce2b26917b07df5a472c28ba942b3dbe157
```

~~~~
//! eos -- PROJECT gq, items [3] and [6] (first analysis): the equation of state
//! of the superfluid of pairs of dark spinors, as a source of gravity.
//!
//! MODEL (as in the program "superfluid"; units k_max = 1).  Two members (+),(-)
//! of mass m_star, two spin states each (4 fermion modes per momentum), chemical
//! potential mu_N, eps(k) = sqrt(k^2 + m_star^2), xi_-+ = eps -+ mu_N,
//! E_-+ = sqrt(xi_-+^2 + Delta^2), reduced pairing coupling G_pair,
//! I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk.
//!   gap equation      1/G_pair = I[1/E_- + 1/E_+]                (gives Delta_0(mu_N))
//!   pressure          P_E(mu_N) = P_free(mu_N) - V_HS(Delta_0),
//!                     P_free = 4 I[theta(k_F - k)(mu_N - eps)]   (free Fermi gas),
//!                     V_HS = Delta^2/G_pair - 2 I[(E_- - |xi_-|) + (E_+ - xi_+)];
//!   density           n_N = 2 I[(1 - xi_-/E_-) - (1 - xi_+/E_+)]   (= dP_E/dmu_N, checked)
//!   energy density    rho_E = mu_N n_N - P_E
//!   equation of state w_E = P_E / rho_E
//!   speed of the phase mode  c_s^2 = dP_E/drho_E = n_N/(mu_N dn_N/dmu_N)
//! The pressure is measured from the state with mu_N = 0 and Delta = 0: the
//! energy of the filled Dirac sea (the vacuum energy) is NOT included here; it
//! is discussed in the document.
//! CHECKS: (1) n_N from its formula against the numerical derivative dP_E/dmu_N;
//! (2) c_s^2 from n/(mu dn/dmu) against the numerical derivative dP_E/drho_E.
//! BUILD AND RUN (from code/rust/eos): cargo run --release
//! It also prints the condensation energy V_HS(Delta_0) at the benchmark mu_N = 0.6.
//! OUTPUT: reports/eos/eos_rust.tsv (mu_N, k_F, Delta_0, n_N, P_E, rho_E, w_E, cs2)

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865;
const G_PAIR: f64 = 12.0;
const NS: usize = 4000;

fn int3<F: Fn(f64) -> f64>(f: F, ksplit: f64) -> f64 {
    let seg = |a: f64, b: f64| -> f64 {
        if b <= a {
            return 0.0;
        }
        let h = (b - a) / NS as f64;
        let g = |k: f64| k * k * f(k);
        let mut s = g(a) + g(b);
        for i in 1..NS {
            s += g(a + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    let ks = ksplit.clamp(0.0, 1.0);
    (seg(0.0, ks) + seg(ks, 1.0)) / (2.0 * PI * PI)
}
fn eps(k: f64) -> f64 {
    (k * k + M_STAR * M_STAR).sqrt()
}
fn kf(mu: f64) -> f64 {
    if mu > M_STAR { (mu * mu - M_STAR * M_STAR).sqrt() } else { 0.0 }
}
fn e(x: f64, d: f64) -> f64 {
    (x * x + d * d).sqrt()
}
fn gap_rhs(d: f64, mu: f64) -> f64 {
    int3(|k| 1.0 / e(eps(k) - mu, d) + 1.0 / e(eps(k) + mu, d), kf(mu))
}
fn gap(mu: f64) -> f64 {
    let (mut lo, mut hi) = (1e-12, 2.0);
    if gap_rhs(lo, mu) < 1.0 / G_PAIR {
        return 0.0;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid, mu) > 1.0 / G_PAIR { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}
fn v_hs(d: f64, mu: f64) -> f64 {
    d * d / G_PAIR - 2.0 * int3(|k| (e(eps(k) - mu, d) - (eps(k) - mu).abs()) + (e(eps(k) + mu, d) - (eps(k) + mu)), kf(mu))
}
fn p_free(mu: f64) -> f64 {
    4.0 * int3(|k| if eps(k) < mu { mu - eps(k) } else { 0.0 }, kf(mu))
}
fn pressure(mu: f64) -> f64 {
    p_free(mu) - v_hs(gap(mu), mu)
}
fn density(mu: f64) -> f64 {
    let d = gap(mu);
    2.0 * int3(|k| (1.0 - (eps(k) - mu) / e(eps(k) - mu, d)) - (1.0 - (eps(k) + mu) / e(eps(k) + mu, d)), kf(mu))
}

fn main() {
    let mut out = String::from("mu_N\tk_F\tDelta_0\tn_N\tP_E\trho_E\tw_E\tcs2\n");
    let h = 1e-4;
    let mut worst_n = 0.0_f64;
    let mut worst_cs = 0.0_f64;
    println!("{:>7} {:>8} {:>10} {:>11} {:>11} {:>11} {:>8} {:>8}", "mu_N", "k_F", "Delta_0", "n_N", "P_E", "rho_E", "w_E", "cs2");
    for mu in [0.44, 0.46, 0.50, 0.55, 0.60, 0.70, 0.80] {
        let (d, n, p) = (gap(mu), density(mu), pressure(mu));
        let rho = mu * n - p;
        let dn = (density(mu + h) - density(mu - h)) / (2.0 * h);
        let cs2 = n / (mu * dn);
        // checks
        let n_num = (pressure(mu + h) - pressure(mu - h)) / (2.0 * h);
        let rho_p = (mu + h) * density(mu + h) - pressure(mu + h);
        let rho_m = (mu - h) * density(mu - h) - pressure(mu - h);
        let cs2_num = (pressure(mu + h) - pressure(mu - h)) / (rho_p - rho_m);
        worst_n = worst_n.max((n_num - n).abs() / n);
        worst_cs = worst_cs.max((cs2_num - cs2).abs() / cs2);
        println!("{:7.3} {:8.4} {:10.6} {:11.4e} {:11.4e} {:11.4e} {:8.4} {:8.4}", mu, kf(mu), d, n, p, rho, p / rho, cs2);
        let _ = writeln!(out, "{}\t{:.6}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.6}\t{:.6}", mu, kf(mu), d, n, p, rho, p / rho, cs2);
    }
    // the two vacuum-like energies that the document quotes, at the benchmark mu_N = 0.6
    println!("condensation energy V_HS(Delta_0) at mu_N = 0.6: {:.7e}", v_hs(gap(0.6), 0.6));
    println!("density of the unpaired gas at mu_N = 0.6: {:.7e}", 2.0 * kf(0.6).powi(3) / (3.0 * PI * PI));
    println!("check: largest relative difference between n_N and dP_E/dmu_N: {:.2e}", worst_n);
    println!("check: largest relative difference between the two forms of c_s^2: {:.2e}", worst_cs);
    let ok = worst_n < 1e-4 && worst_cs < 1e-3;
    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(out, "# check n = dP/dmu, largest relative difference\t{:.3e}", worst_n);
    let _ = writeln!(out, "# check cs2 two ways, largest relative difference\t{:.3e}", worst_cs);
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/eos/eos_rust.tsv"), out).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN eos_rust -->
Execution record of the program `eos_rust`:

```
program         eos_rust
language        Rust
command         cd code/rust/eos && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T13:47:34Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    13
output sha256   a77f65e20d60dadfc5fa578d858c1b44ceb121d957278231ac5e60271eca9a75
```

Complete output of this execution (standard output and error output):

~~~~
   mu_N      k_F    Delta_0         n_N         P_E       rho_E      w_E      cs2
  0.440   0.1006   0.000679   6.9283e-5   3.1979e-7   3.0165e-5   0.0106   0.0172
  0.460   0.1677   0.006763   3.4444e-4   4.1499e-6   1.5429e-4   0.0269   0.0407
  0.500   0.2579   0.029367   1.4632e-3   3.7770e-5   6.9384e-4   0.0544   0.0784
  0.550   0.3450   0.062793   3.8366e-3   1.6624e-4   1.9439e-3   0.0855   0.1232
  0.600   0.4201   0.094371   7.0384e-3   4.3519e-4   3.7878e-3   0.1149   0.1659
  0.700   0.5536   0.144610   1.5114e-2   1.5275e-3   9.0526e-3   0.1687   0.2419
  0.800   0.6757   0.175971   2.4675e-2   3.5070e-3   1.6233e-2   0.2160   0.3048
condensation energy V_HS(Delta_0) at mu_N = 0.6: -1.1537061e-4
density of the unpaired gas at mu_N = 0.6: 5.0095767e-3
check: largest relative difference between n_N and dP_E/dmu_N: 1.12e-5
check: largest relative difference between the two forms of c_s^2: 1.08e-5
ALL CHECKS PASS: true
~~~~
<!-- GQ:END -->

### 6.7 The Rust program `gravity`

<!-- GQ:FILE code/rust/gravity/Cargo.toml -->
File `code/rust/gravity/Cargo.toml`:

```
lines    11
bytes    339
sha256   f0c1e5f5293506538f525fe50fb33b78f28753deb5defa87af32aaedcdd44b1b
```

~~~~
[package]
name = "gravity"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, item [7](v): the superfluid of dark spinor pairs in the flat FLRW universe and in a static star (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/gravity/src/main.rs -->
File `code/rust/gravity/src/main.rs`:

```
lines    606
bytes    31025
sha256   e5a735cfc42d710ba19ea7cc9d06cf2815aa0c592dbe3ecc79589d605cecb497
```

~~~~
//! gravity -- PROJECT gq, item [7](v): the superfluid of pairs of dark spinors as
//! a source of gravity, (A) in the spatially flat Friedmann-Lemaitre-Robertson-
//! Walker (FLRW) universe and (B) in a static, spherically symmetric ball in
//! hydrostatic equilibrium (the static example).
//!
//! THE MATTER (units: c = hbar = 1, momentum cutoff k_max = 1).
//! The dark spinor has two members (+), (-) of mass m_star and two spin states each
//! (4 fermion modes per momentum).  At zero temperature and chemical potential mu
//! (written mu_N in the documents) pairs condense with the gap Delta_0(mu):
//!   eps(k) = sqrt(k^2 + m_star^2),  xi-+ = eps -+ mu,  E-+ = sqrt(xi-+^2 + Delta^2),
//!   I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk,
//!   gap equation   1/G_pair = I[1/E- + 1/E+],
//!   pressure       P(mu) = 4 I[theta(k_F - k)(mu - eps)] - V_HS(Delta_0),
//!                  V_HS = Delta^2/G_pair - 2 I[(E- - |xi-|) + (E+ - xi+)],
//!   density        n(mu) = 2 I[(1 - xi-/E-) - (1 - xi+/E+)]  (= dP/dmu),
//!   energy density rho = mu n - P,  w = P/rho,  c_s^2 = n/(mu dn/dmu).
//! "Unpaired" means the same formulas with Delta = 0 (a free Fermi gas); it is
//! computed for comparison, to show what the pairing changes.
//! QUADRATURE.  For a small gap the integrands change within the narrow range
//! |k - k_F| ~ Delta/v_F around the Fermi momentum k_F (v_F = k_F/mu is the Fermi
//! velocity).  The integrals are therefore taken with Simpson's rule in the
//! variable tau defined by  k = k_F -+ width sinh(tau)  on the two sides of k_F,
//! with width = Delta/v_F: equal steps of tau are fine steps of k near k_F and
//! coarse steps far from it, and the integrand is smooth in tau however small
//! the gap is.  (With equal steps in k the density of a dilute, weakly paired gas
//! is wrong in the sixth digit; this was found by comparing this program with
//! the Python program, which used a different rule.)  In the same integrals
//! xi- = eps(k) - mu is a difference of two nearly equal numbers close to k_F;
//! it is computed without loss of digits from the identity
//!   eps(k) - mu = (k - k_F)(k + k_F)/(eps(k) + mu)      (because mu^2 = k_F^2 + m_star^2),
//! with k - k_F taken directly from the integration variable.
//! The equation of state is tabulated once on a uniform grid of the variable
//! u = sqrt(mu - m_star), in which P ~ u^5 and n ~ u^3 are smooth at zero density,
//! and interpolated by the cubic polynomial through the four nearest grid points.
//!
//! (A) THE FLRW UNIVERSE.  Einstein's equations give H^2 = (kappa/3) rho (H the
//! Hubble rate, kappa = 8 pi G_Newton), and the number of dark spinors in a
//! comoving volume is conserved: n a^3 = constant (a the scale factor).  So
//!   a(mu) = (n(mu_ref)/n(mu))^(1/3),     t(mu) = Int d(ln a)/H,
//! with a = 1 and t = 0 at the benchmark mu_ref = 0.6.  Time is given in the unit
//! 1/(sqrt(kappa) k_max^2).  No differential equation has to be solved: the time is
//! a quadrature (Simpson's rule on the grid of u).
//!
//! (B) THE STATIC BALL.  In the metric ds^2 = e^(2 Phi) dt^2 - dr^2/(1 - 2 G m(r)/r)
//! - r^2 dOmega^2, Einstein's equations with a perfect fluid are
//!   dm/dr = 4 pi r^2 rho,   dPhi/dr = G (m + 4 pi r^3 P)/(r (r - 2 G m)),
//! and at zero temperature mu e^Phi is constant in the ball, so that
//!   dmu/dr = - mu G (m + 4 pi r^3 P)/(r (r - 2 G m)).
//! Units: r in 1/(sqrt(G) k_max^2), m in 1/(G^(3/2) k_max^2); then G drops out.
//! mu falls from its central value mu_c to m_star at the surface, where n = 0.
//! NUMERICAL METHOD.  mu is used as the independent variable, through
//!   mu(s) = m_star + (mu_c - m_star) (1 - s^2)^2,   0 <= s <= 1,
//! and the unknowns are x = r^2 and y = m/r^3, which are smooth functions of s
//! from the centre (s = 0) to the surface (s = 1):
//!   dx/dmu = -2 (1 - 2 x y)/(mu (y + 4 pi P)),
//!   dy/dmu = -(4 pi rho - 3 y)(1 - 2 x y)/(mu x (y + 4 pi P)),
//!   at the centre x = 0, y = (4 pi/3) rho_c, dy/dmu = (4 pi/5) mu_c dn/dmu.
//! The equations are integrated with the second-order backward differentiation
//! formula (BDF2; the first step with the trapezoidal rule), each implicit step
//! solved by Newton's method.  BDF is the family of methods of the SUNDIALS
//! solvers; no Runge-Kutta method is used.  Every ball is computed with N, 2N and
//! 4N steps; the error of BDF2 is proportional to 1/N^2, so (4 v(2N) - v(N))/3 is
//! the extrapolated value, and the difference between the two extrapolations
//! (from N, 2N and from 2N, 4N) is printed as the estimate of the error.
//!
//! CHECKS MADE BY THE PROGRAM
//!  1. unpaired gas, dilute limit: M R^3 tends to the constant of the Lane-Emden
//!     solution of index 3/2 (the classical result for a cold, non-relativistic
//!     Fermi gas held together by its own gravity);
//!  2. unpaired gas: the maximum mass, compared with the value 0.384/(sqrt 2 m_star^2)
//!     that follows from the classical result of Oppenheimer and Volkoff for two
//!     spin states (0.384 in units 1/(G^(3/2) m^2)), rescaled to four states;
//!  3. the extrapolation errors are below 1e-6;
//!  4. FLRW: d(ln rho)/d(ln a) = -3 (1 + w) (conservation of energy), from the table.
//! BUILD AND RUN (from code/rust/gravity): cargo run --release
//! OUTPUT (folder reports/gravity): eos_table_rust.tsv, flrw_superfluid_rust.tsv,
//! tov_sequence_rust.tsv, tov_profile_rust.tsv, results_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865; // mass of the two members after the first breaking
const G_PAIR: f64 = 12.0; // pairing coupling (benchmark)
const NS: usize = 4000; // Simpson intervals on each side of the Fermi momentum (even)
const MU_MAX: f64 = 0.9; // largest chemical potential of the table (k_F = 0.79 < k_max)
const NT: usize = 600; // intervals of the table in u = sqrt(mu - m_star)
const MU_REF: f64 = 0.6; // benchmark: a = 1 and t = 0 here

// ----------------------------------------------------------------------------
// the microscopic formulas (the same as in the programs "superfluid" and "eos")
// ----------------------------------------------------------------------------
/// (1/(2 pi^2)) Int_0^1 k^2 f(k) dk, split at ksplit (the Fermi momentum), by Simpson's rule in the variable tau
/// with k = ksplit -+ width sinh(tau) on the two sides (see QUADRATURE above); width = infinity gives equal steps in k.
/// The integrand f receives k and dk = k - ksplit (the distance from the Fermi momentum, known without rounding).
fn int3w<F: Fn(f64, f64) -> f64>(f: F, ksplit: f64, width: f64) -> f64 {
    let ks = ksplit.clamp(0.0, 1.0);
    let seg = |len: f64, sign: f64| -> f64 {
        // Integral over k from ks to ks + sign*len
        if len <= 0.0 {
            return 0.0;
        }
        let g = |dk: f64| (ks + dk) * (ks + dk) * f(ks + dk, dk);
        if !width.is_finite() || len / width < 1e-3 {
            let h = len / NS as f64; // equal steps in k
            let mut s = g(0.0) + g(sign * len);
            for i in 1..NS {
                s += g(sign * i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
            }
            return s * h / 3.0;
        }
        let tmax = (len / width).asinh();
        let h = tmax / NS as f64;
        let gt = |tau: f64| g(sign * width * tau.sinh()) * width * tau.cosh();
        let mut s = gt(0.0) + g(sign * len) * width * tmax.cosh();
        for i in 1..NS {
            s += gt(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    (seg(ks, -1.0) + seg(1.0 - ks, 1.0)) / (2.0 * PI * PI)
}
/// xi- = eps(k) - mu without loss of digits near the Fermi momentum: (k - k_F)(k + k_F)/(eps(k) + mu)
fn xi_minus(k: f64, dk: f64, mu: f64) -> f64 {
    let k_f = kf(mu);
    if k_f > 0.0 { dk * (k + k_f) / (eps(k) + mu) } else { eps(k) - mu }
}
/// the width Delta/v_F of the region around the Fermi momentum in which the paired integrands vary
fn width(d: f64, mu: f64) -> f64 {
    let k = kf(mu);
    if d > 0.0 && k > 0.0 { d * mu / k } else { f64::INFINITY }
}
fn eps(k: f64) -> f64 {
    (k * k + M_STAR * M_STAR).sqrt()
}
fn kf(mu: f64) -> f64 {
    if mu > M_STAR { (mu * mu - M_STAR * M_STAR).sqrt() } else { 0.0 }
}
fn e(x: f64, d: f64) -> f64 {
    (x * x + d * d).sqrt()
}
fn gap_rhs(d: f64, mu: f64) -> f64 {
    int3w(|k, dk| 1.0 / e(xi_minus(k, dk, mu), d) + 1.0 / e(eps(k) + mu, d), kf(mu), width(d, mu))
}
/// the gap Delta_0(mu): the root of the gap equation, by bisection (0 if the quadrature finds none)
fn gap(mu: f64) -> f64 {
    // below 1e-14 the gap changes nothing in the fourteen digits that are kept
    let (mut lo, mut hi) = (1e-14, 2.0);
    if gap_rhs(lo, mu) < 1.0 / G_PAIR {
        return 0.0;
    }
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid, mu) > 1.0 / G_PAIR { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}
fn v_hs(d: f64, mu: f64) -> f64 {
    d * d / G_PAIR
        - 2.0
            * int3w(
                |k, dk| {
                    let xm = xi_minus(k, dk, mu);
                    (e(xm, d) - xm.abs()) + (e(eps(k) + mu, d) - (eps(k) + mu))
                },
                kf(mu),
                width(d, mu),
            )
}
fn p_free(mu: f64) -> f64 {
    4.0 * int3w(|k, dk| if dk < 0.0 { -xi_minus(k, dk, mu) } else { 0.0 }, kf(mu), f64::INFINITY)
}
/// (gap, pressure, density) at the chemical potential mu; paired = false sets the gap to zero
fn micro(mu: f64, paired: bool) -> (f64, f64, f64) {
    if mu <= M_STAR {
        return (0.0, 0.0, 0.0);
    }
    let d = if paired { gap(mu) } else { 0.0 };
    let p = p_free(mu) - if d > 0.0 { v_hs(d, mu) } else { 0.0 };
    let n = if d > 0.0 {
        2.0 * int3w(
            |k, dk| {
                let xm = xi_minus(k, dk, mu);
                (1.0 - xm / e(xm, d)) - (1.0 - (eps(k) + mu) / e(eps(k) + mu, d))
            },
            kf(mu),
            width(d, mu),
        )
    } else {
        2.0 * kf(mu).powi(3) / (3.0 * PI * PI) // 4 modes: 4 k_F^3/(6 pi^2)
    };
    (d, p, n)
}

// ----------------------------------------------------------------------------
// the table of the equation of state in u = sqrt(mu - m_star)
// ----------------------------------------------------------------------------
struct Table {
    du: f64,
    gap: Vec<f64>,
    p: Vec<f64>,
    n: Vec<f64>,
    dndu: Vec<f64>,
}
impl Table {
    fn new(paired: bool) -> Table {
        let umax = (MU_MAX - M_STAR).sqrt();
        let du = umax / NT as f64;
        let (mut gap, mut p, mut n) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=NT {
            let u = i as f64 * du;
            let (d, pp, nn) = micro(M_STAR + u * u, paired);
            gap.push(d);
            p.push(pp);
            n.push(nn);
        }
        // dn/du by five-point differences (fourth order); one-sided at the two ends
        let mut dndu = vec![0.0; NT + 1];
        for i in 0..=NT {
            let j = i.clamp(2, NT - 2); // centre of the five-point stencil
            let f = |k: usize| n[k];
            dndu[i] = match i as isize - j as isize {
                0 => (f(j - 2) - 8.0 * f(j - 1) + 8.0 * f(j + 1) - f(j + 2)) / (12.0 * du),
                -1 => (-3.0 * f(j - 2) - 10.0 * f(j - 1) + 18.0 * f(j) - 6.0 * f(j + 1) + f(j + 2)) / (12.0 * du),
                -2 => (-25.0 * f(j - 2) + 48.0 * f(j - 1) - 36.0 * f(j) + 16.0 * f(j + 1) - 3.0 * f(j + 2)) / (12.0 * du),
                1 => (-f(j - 2) + 6.0 * f(j - 1) - 18.0 * f(j) + 10.0 * f(j + 1) + 3.0 * f(j + 2)) / (12.0 * du),
                _ => (3.0 * f(j - 2) - 16.0 * f(j - 1) + 36.0 * f(j) - 48.0 * f(j + 1) + 25.0 * f(j + 2)) / (12.0 * du),
            };
        }
        Table { du, gap, p, n, dndu }
    }
    /// cubic interpolation through the four nearest grid points
    fn cubic(&self, v: &[f64], u: f64) -> f64 {
        let x = (u / self.du).clamp(0.0, NT as f64);
        let i = (x.floor() as usize).clamp(1, NT - 2);
        let t = x - i as f64; // position relative to grid point i; the four points are i-1, i, i+1, i+2
        let (a, b, c, d) = (v[i - 1], v[i], v[i + 1], v[i + 2]);
        -a * t * (t - 1.0) * (t - 2.0) / 6.0 + b * (t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0 - c * (t + 1.0) * t * (t - 2.0) / 2.0
            + d * (t + 1.0) * t * (t - 1.0) / 6.0
    }
    /// (P, n, dn/dmu, gap) at mu
    fn at(&self, mu: f64) -> (f64, f64, f64, f64) {
        let u = (mu - M_STAR).max(0.0).sqrt();
        let dndmu = if u > 1e-9 { self.cubic(&self.dndu, u) / (2.0 * u) } else { 0.0 };
        (self.cubic(&self.p, u), self.cubic(&self.n, u), dndmu, self.cubic(&self.gap, u))
    }
}

// ----------------------------------------------------------------------------
// (B) the static ball: BDF2 in the variable s
// ----------------------------------------------------------------------------
/// derivative of (x, y) = (r^2, m/r^3) with respect to s
fn rhs(tab: &Table, mu_c: f64, s: f64, x: f64, y: f64) -> (f64, f64) {
    let q = 1.0 - s * s;
    let mu = M_STAR + (mu_c - M_STAR) * q * q;
    let dmuds = -4.0 * (mu_c - M_STAR) * s * q;
    if dmuds == 0.0 {
        return (0.0, 0.0); // at the centre and at the surface the finite derivatives are multiplied by 0
    }
    let (p, n, dndmu, _) = tab.at(mu);
    let rho = mu * n - p;
    let den = mu * (y + 4.0 * PI * p);
    let dxdmu = -2.0 * (1.0 - 2.0 * x * y) / den;
    let dydmu = if x > 1e-14 { -(4.0 * PI * rho - 3.0 * y) * (1.0 - 2.0 * x * y) / (den * x) } else { 0.8 * PI * mu * dndmu };
    (dxdmu * dmuds, dydmu * dmuds)
}
/// one implicit step: solve z = base + beta_h * F(s_new, z) for z = (x, y) by Newton's method
fn implicit_step(tab: &Table, mu_c: f64, s_new: f64, base: (f64, f64), beta_h: f64, guess: (f64, f64)) -> (f64, f64) {
    let (mut x, mut y) = guess;
    for _ in 0..60 {
        let res = |x: f64, y: f64| {
            let (fx, fy) = rhs(tab, mu_c, s_new, x, y);
            (x - base.0 - beta_h * fx, y - base.1 - beta_h * fy)
        };
        let (r0, r1) = res(x, y);
        let (hx, hy) = (1e-7 * (x.abs() + 1e-6), 1e-7 * (y.abs() + 1e-6));
        let (ax, ay) = res(x + hx, y);
        let (bx, by) = res(x, y + hy);
        let (j00, j10, j01, j11) = ((ax - r0) / hx, (ay - r1) / hx, (bx - r0) / hy, (by - r1) / hy);
        let det = j00 * j11 - j01 * j10;
        let (dx, dy) = ((r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det);
        x -= dx;
        y -= dy;
        if dx.abs() <= 1e-15 * (x.abs() + 1e-12) && dy.abs() <= 1e-15 * (y.abs() + 1e-12) {
            break;
        }
    }
    (x, y)
}
/// integrate one ball with nsteps steps; returns (radius R, mass M) and, if wanted, the profile (s, r, m, mu)
fn ball(tab: &Table, mu_c: f64, nsteps: usize, profile: Option<&mut Vec<(f64, f64, f64, f64)>>) -> (f64, f64) {
    let h = 1.0 / nsteps as f64;
    let (pc, nc, dndmu_c, _) = tab.at(mu_c);
    let rho_c = mu_c * nc - pc;
    let mut prev = (0.0, 4.0 * PI * rho_c / 3.0); // centre
    let mut prof = profile;
    if let Some(v) = prof.as_deref_mut() {
        v.push((0.0, 0.0, 0.0, mu_c));
    }
    // first step: trapezoidal rule, F(0) = 0; first guess from the series at the centre
    let mu1 = M_STAR + (mu_c - M_STAR) * (1.0 - h * h).powi(2);
    let guess = (
        -2.0 / (mu_c * (prev.1 + 4.0 * PI * pc)) * (mu1 - mu_c),
        prev.1 + 0.8 * PI * mu_c * dndmu_c * (mu1 - mu_c),
    );
    let mut cur = implicit_step(tab, mu_c, h, prev, 0.5 * h, guess);
    let push = |i: usize, z: (f64, f64), prof: &mut Option<&mut Vec<(f64, f64, f64, f64)>>| {
        if let Some(v) = prof.as_deref_mut() {
            let s = i as f64 * h;
            let r = z.0.sqrt();
            v.push((s, r, z.1 * r * r * r, M_STAR + (mu_c - M_STAR) * (1.0 - s * s).powi(2)));
        }
    };
    push(1, cur, &mut prof);
    for i in 2..=nsteps {
        // BDF2: z_new = (4 z_cur - z_prev)/3 + (2h/3) F(s_new, z_new)
        let base = ((4.0 * cur.0 - prev.0) / 3.0, (4.0 * cur.1 - prev.1) / 3.0);
        let guess = (2.0 * cur.0 - prev.0, 2.0 * cur.1 - prev.1);
        let new = implicit_step(tab, mu_c, i as f64 * h, base, 2.0 * h / 3.0, guess);
        prev = cur;
        cur = new;
        push(i, cur, &mut prof);
    }
    let r = cur.0.sqrt();
    (r, cur.1 * r * r * r)
}
/// radius and mass with Richardson extrapolation; returns (R, M, error estimate of R, of M)
fn ball_extrapolated(tab: &Table, mu_c: f64, n0: usize) -> (f64, f64, f64, f64) {
    let (r1, m1) = ball(tab, mu_c, n0, None);
    let (r2, m2) = ball(tab, mu_c, 2 * n0, None);
    let (r4, m4) = ball(tab, mu_c, 4 * n0, None);
    let (ra, ma) = ((4.0 * r2 - r1) / 3.0, (4.0 * m2 - m1) / 3.0);
    let (rb, mb) = ((4.0 * r4 - r2) / 3.0, (4.0 * m4 - m2) / 3.0);
    (rb, mb, (rb - ra).abs(), (mb - ma).abs())
}
/// the central chemical potential with the largest mass, by golden-section search in [lo, hi]
fn max_mass(tab: &Table, mut lo: f64, mut hi: f64) -> (f64, f64, f64) {
    let gr = (5.0_f64.sqrt() - 1.0) / 2.0;
    let f = |mu: f64| ball_extrapolated(tab, mu, 500).1;
    let (mut c, mut d) = (hi - gr * (hi - lo), lo + gr * (hi - lo));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..40 {
        if fc > fd {
            hi = d;
            d = c;
            fd = fc;
            c = hi - gr * (hi - lo);
            fc = f(c);
        } else {
            lo = c;
            c = d;
            fc = fd;
            d = lo + gr * (hi - lo);
            fd = f(d);
        }
    }
    let mu = 0.5 * (lo + hi);
    let (r, m, _, _) = ball_extrapolated(tab, mu, 1000);
    (mu, r, m)
}

/// The Lane-Emden equation of index 3/2, theta'' + (2/xi) theta' + theta^(3/2) = 0, theta(0) = 1, theta'(0) = 0:
/// the structure of a ball of gas with P proportional to rho^(5/3) in Newtonian gravity.  Returns its first
/// zero xi_1 and the number xi_1^2 |theta'(xi_1)|.  Written as a system for theta and phi = -xi^2 theta':
/// theta' = -phi/xi^2, phi' = xi^2 theta^(3/2); started with the series theta = 1 - xi^2/6 + xi^4/80,
/// phi = xi^3/3 - xi^5/20; integrated with the trapezoidal rule (implicit, solved by iteration) with n and 2n
/// steps and extrapolated (error proportional to 1/n^2).
fn lane_emden_three_halves() -> (f64, f64) {
    let run = |n: usize| -> (f64, f64) {
        let x0: f64 = 0.01;
        let h = (4.0 - x0) / n as f64;
        let f = |x: f64, th: f64, ph: f64| (-ph / (x * x), x * x * th.max(0.0).powf(1.5));
        let (mut x, mut th, mut ph) = (x0, 1.0 - x0 * x0 / 6.0 + x0.powi(4) / 80.0, x0.powi(3) / 3.0 - x0.powi(5) / 20.0);
        loop {
            let (f0, g0) = f(x, th, ph);
            let (mut tn, mut pn) = (th + h * f0, ph + h * g0);
            for _ in 0..50 {
                let (f1, g1) = f(x + h, tn, pn);
                tn = th + 0.5 * h * (f0 + f1);
                pn = ph + 0.5 * h * (g0 + g1);
            }
            if tn <= 0.0 {
                // the zero lies in this step: theta is nearly linear here, theta' = -phi/xi^2
                let frac = th / (th - tn);
                return (x + frac * h, ph + frac * (pn - ph));
            }
            x += h;
            th = tn;
            ph = pn;
        }
    };
    let (a, b) = (run(20000), run(40000));
    ((4.0 * b.0 - a.0) / 3.0, (4.0 * b.1 - a.1) / 3.0)
}

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/gravity/");
    let mut ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        // small numbers (errors, differences) in exponent form, the others with ten decimals
        if v != 0.0 && v.abs() < 1e-3 {
            println!("{:<88}{:>16.4e}", name, v);
        } else {
            println!("{:<88}{:>16.10}", name, v);
        }
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };

    // ---- the two tables of the equation of state ----
    let paired = Table::new(true);
    let free = Table::new(false);
    let mut out = String::from("u\tmu_N\tDelta_0\tP_E\tn_N\tdn_N/dmu_N\trho_E\tP_E_unpaired\tn_N_unpaired\n");
    for i in (0..=NT).step_by(10) {
        let u = i as f64 * paired.du;
        let mu = M_STAR + u * u;
        let (p, n, dn, d) = paired.at(mu);
        let (pf, nf, _, _) = free.at(mu);
        let _ = writeln!(out, "{:.6}\t{:.8}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}", u, mu, d, p, n, dn, mu * n - p, pf, nf);
    }
    std::fs::write(format!("{dir}eos_table_rust.tsv"), out).expect("write");
    // the interpolation against a direct evaluation between two grid points
    {
        let mu = 0.6;
        let (d, p, n) = micro(mu, true);
        let (pt, nt, _, dt) = paired.at(mu);
        show("check: table against direct evaluation at mu = 0.6, |dP|/P", ((pt - p) / p).abs(), &mut res);
        show("check: table against direct evaluation at mu = 0.6, |dn|/n", ((nt - n) / n).abs(), &mut res);
        show("check: table against direct evaluation at mu = 0.6, |dDelta|/Delta", ((dt - d) / d).abs(), &mut res);
        ok &= ((pt - p) / p).abs() < 1e-8 && ((nt - n) / n).abs() < 1e-8;
    }

    // ---- (A) the FLRW universe ----
    let (_, n_ref, _, _) = paired.at(MU_REF);
    let du = paired.du;
    // The time between two values of mu: dt = d(ln a)/H with ln a = -(1/3) ln n and H = sqrt(rho/3) (unit
    // sqrt(kappa) k_max^2), so  t(mu_b) - t(mu_a) = Int_{u_b}^{u_a} (2u dn/dmu)/(3n) / sqrt(rho/3) du  for mu_b < mu_a,
    // by Simpson's rule with 2000 intervals in u on the interpolated table.
    let time_direct = |mu_a: f64, mu_b: f64| -> f64 {
        let (ua, ub) = ((mu_a - M_STAR).sqrt(), (mu_b - M_STAR).sqrt());
        let m = 2000;
        let h = (ua - ub) / m as f64;
        let g = |u: f64| {
            let mu = M_STAR + u * u;
            let (p, n, dndmu, _) = paired.at(mu);
            let rho = mu * n - p;
            (2.0 * u * dndmu / (3.0 * n)) / (rho / 3.0).sqrt()
        };
        let mut s = g(ub) + g(ua);
        for j in 1..m {
            s += g(ub + j as f64 * h) * if j % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    let mut out = String::from("mu_N\ta\tt\tDelta_0\trho_E\tP_E\tw_E\tcs2\tH\trho_E/(m_star n_N)\tdlnrho/dlna\t-3(1+w)\n");
    let mut worst_cons = 0.0_f64;
    let mut rows = 0;
    let mut i = NT;
    while i >= 20 {
        let u = i as f64 * du;
        let mu = M_STAR + u * u;
        let (p, n, dndmu, d) = paired.at(mu);
        let rho = mu * n - p;
        let a = (n_ref / n).powf(1.0 / 3.0);
        let w = p / rho;
        let cs2 = n / (mu * dndmu);
        // conservation of energy: d ln rho / d ln a = -3 (1 + w); here d rho = mu dn and d ln a = -dn/(3n)
        let dlnrho_dlna = -3.0 * mu * n / rho;
        worst_cons = worst_cons.max((dlnrho_dlna + 3.0 * (1.0 + w)).abs());
        if (NT - i) % 20 == 0 || (i <= 60 && i % 4 == 0) {
            // the time since the benchmark (a = 1): positive later (smaller mu), negative earlier
            let t = if mu < MU_REF { time_direct(MU_REF, mu) } else { -time_direct(mu, MU_REF) };
            let _ = writeln!(
                out,
                "{:.8}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8}\t{:.8}\t{:.8e}\t{:.8}\t{:.8}\t{:.8}",
                mu, a, t, d, rho, p, w, cs2, (rho / 3.0).sqrt(), rho / (M_STAR * n), dlnrho_dlna, -3.0 * (1.0 + w)
            );
            rows += 1;
        }
        i -= 1;
    }
    std::fs::write(format!("{dir}flrw_superfluid_rust.tsv"), out).expect("write");
    show("FLRW: rows written", rows as f64, &mut res);
    show("FLRW check: largest |dln(rho)/dln(a) + 3(1+w)|", worst_cons, &mut res);
    ok &= worst_cons < 1e-9;
    for mu in [0.9, 0.8, 0.7, 0.6, 0.5, 0.45, 0.435] {
        let (p, n, dndmu, _) = paired.at(mu);
        let rho = mu * n - p;
        show(&format!("FLRW: scale factor a at mu_N = {mu}"), (n_ref / n).powf(1.0 / 3.0), &mut res);
        show(&format!("FLRW: w_E at mu_N = {mu}"), p / rho, &mut res);
        show(&format!("FLRW: c_s^2 at mu_N = {mu}"), n / (mu * dndmu), &mut res);
        let t = if mu < MU_REF { time_direct(MU_REF, mu) } else if mu > MU_REF { -time_direct(mu, MU_REF) } else { 0.0 };
        show(&format!("FLRW: time t at mu_N = {mu} (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)"), t, &mut res);
        show(&format!("FLRW: Hubble rate H at mu_N = {mu} (unit sqrt(kappa) k_max^2)"), (rho / 3.0).sqrt(), &mut res);
        show(&format!("FLRW: gap Delta_0 at mu_N = {mu}"), paired.at(mu).3, &mut res);
    }
    show("FLRW: time from mu_N = 0.8 to 0.6 (unit 1/(sqrt(kappa) k_max^2))", time_direct(0.8, 0.6), &mut res);
    show("FLRW: time from mu_N = 0.6 to 0.5", time_direct(0.6, 0.5), &mut res);
    show("FLRW: time from mu_N = 0.5 to 0.45", time_direct(0.5, 0.45), &mut res);
    {
        // late times: for cold matter H = 2/(3t), so H t tends to 2/3 (t counted from the beginning of the expansion;
        // here the time between two late epochs is used: (t2 - t1) = (2/3)(1/H2 - 1/H1) for exact cold matter)
        let (mu1, mu2) = (0.4300, 0.4295);
        let h_of = |mu: f64| {
            let (p, n, _, _) = paired.at(mu);
            ((mu * n - p) / 3.0).sqrt()
        };
        let ratio = time_direct(mu1, mu2) / ((2.0 / 3.0) * (1.0 / h_of(mu2) - 1.0 / h_of(mu1)));
        show("FLRW: late times, (t2 - t1) / [(2/3)(1/H2 - 1/H1)] (1 for cold matter)", ratio, &mut res);
    }

    // ---- (B) the static ball ----
    // check 1: the dilute, unpaired limit against the Lane-Emden solution of index 3/2
    {
        let mu_c = M_STAR * 1.0005;
        let (r, m, er, em) = ball_extrapolated(&free, mu_c, 2000);
        // P = K rho^(5/3) with K = (1/5)(6 pi^2/g)^(2/3)/m^(8/3), g = 4;  M R^3 = 4 pi (5K/(8 pi))^3 xi1^3 (xi1^2 |theta'|)
        let k = 0.2 * (6.0 * PI * PI / 4.0_f64).powf(2.0 / 3.0) / M_STAR.powf(8.0 / 3.0);
        let (xi1, mfac) = lane_emden_three_halves();
        show("check 1: Lane-Emden index 3/2, first zero xi_1 (computed here)", xi1, &mut res);
        show("check 1: Lane-Emden index 3/2, xi_1^2 |theta'(xi_1)| (computed here)", mfac, &mut res);
        let le = 4.0 * PI * (5.0 * k / (8.0 * PI)).powi(3) * xi1.powi(3) * mfac;
        show("check 1: unpaired, mu_c = 1.0005 m_star: M R^3", m * r.powi(3), &mut res);
        show("check 1: Lane-Emden value of M R^3 (index 3/2, four modes)", le, &mut res);
        let d1 = (m * r.powi(3) / le - 1.0).abs();
        show("check 1: relative difference at mu_c = 1.0005 m_star", d1, &mut res);
        // the difference is a relativistic correction, proportional to mu_c/m_star - 1: half as dilute, half the difference
        let (r2, m2, _, _) = ball_extrapolated(&free, M_STAR * 1.00025, 2000);
        let d2 = (m2 * r2.powi(3) / le - 1.0).abs();
        show("check 1: relative difference at mu_c = 1.00025 m_star", d2, &mut res);
        show("check 1: ratio of the two differences (expected 2)", d1 / d2, &mut res);
        ok &= d1 < 5e-3 && (d1 / d2 - 2.0).abs() < 0.05 && er < 1e-6 * r && em < 1e-6 * m;
    }
    // the sequence of balls, paired and unpaired
    let mut out = String::from("mu_c\trho_c\tR\tM\t2M/R\texp(Phi_c)\tR_unpaired\tM_unpaired\terrR\terrM\n");
    let mut worst_err = 0.0_f64;
    let mut mu_c = 0.44;
    while mu_c < 0.9001 {
        let (r, m, er, em) = ball_extrapolated(&paired, mu_c, 500);
        let (rf, mf, _, _) = ball_extrapolated(&free, mu_c, 500);
        let (p, n, _, _) = paired.at(mu_c);
        worst_err = worst_err.max(er / r).max(em / m);
        let _ = writeln!(
            out,
            "{:.4}\t{:.8e}\t{:.8}\t{:.8}\t{:.8}\t{:.8}\t{:.8}\t{:.8}\t{:.2e}\t{:.2e}",
            mu_c, mu_c * n - p, r, m, 2.0 * m / r, M_STAR * (1.0 - 2.0 * m / r).sqrt() / mu_c, rf, mf, er, em
        );
        mu_c += 0.01;
    }
    std::fs::write(format!("{dir}tov_sequence_rust.tsv"), out).expect("write");
    show("check 3: largest relative extrapolation error in the sequence", worst_err, &mut res);
    ok &= worst_err < 1e-6;
    for mu_c in [0.5, 0.6, 0.7] {
        let (r, m, er, em) = ball_extrapolated(&paired, mu_c, 1000);
        show(&format!("ball, paired, mu_c = {mu_c}: radius R (unit 1/(sqrt(G) k_max^2))"), r, &mut res);
        show(&format!("ball, paired, mu_c = {mu_c}: mass M (unit 1/(G^(3/2) k_max^2))"), m, &mut res);
        show(&format!("ball, paired, mu_c = {mu_c}: error estimate of R"), er, &mut res);
        show(&format!("ball, paired, mu_c = {mu_c}: error estimate of M"), em, &mut res);
    }
    let (mu_p, r_p, m_p) = max_mass(&paired, 0.45, 0.9);
    let (mu_f, r_f, m_f) = max_mass(&free, 0.45, 0.9);
    show("maximum mass, paired: central mu_c", mu_p, &mut res);
    show("maximum mass, paired: M_max", m_p, &mut res);
    show("maximum mass, paired: radius", r_p, &mut res);
    show("maximum mass, paired: 2 M/R", 2.0 * m_p / r_p, &mut res);
    show("maximum mass, unpaired: central mu_c", mu_f, &mut res);
    show("maximum mass, unpaired: M_max", m_f, &mut res);
    show("maximum mass, unpaired: radius", r_f, &mut res);
    let ov = 0.384 / (2.0_f64.sqrt() * M_STAR * M_STAR);
    show("check 2: 0.384/(sqrt(2) m_star^2) (Oppenheimer-Volkoff value, four modes)", ov, &mut res);
    show("check 2: relative difference of the unpaired M_max from it", (m_f / ov - 1.0).abs(), &mut res);
    ok &= (m_f / ov - 1.0).abs() < 5e-3;
    show("effect of the pairing on the maximum mass: M_max(paired)/M_max(unpaired) - 1", m_p / m_f - 1.0, &mut res);
    // the profile of the benchmark ball
    let mut prof = Vec::new();
    let _ = ball(&paired, MU_REF, 2000, Some(&mut prof));
    let mut out = String::from("s\tr\tm\tmu_N\tDelta_0\tP_E\trho_E\n");
    for (j, (s, r, m, mu)) in prof.iter().enumerate() {
        if j % 20 == 0 {
            let (p, n, _, d) = paired.at(*mu);
            let _ = writeln!(out, "{:.5}\t{:.8e}\t{:.8e}\t{:.8}\t{:.8e}\t{:.8e}\t{:.8e}", s, r, m, mu, d, p, mu * n - p);
        }
    }
    std::fs::write(format!("{dir}tov_profile_rust.tsv"), out).expect("write");
    {
        // where inside the benchmark ball the gap has fallen to half its central value (linear interpolation in the profile)
        let r_ball = prof[prof.len() - 1].1;
        let gap_c = paired.at(MU_REF).3;
        let mut r_half = 0.0;
        for w in prof.windows(2) {
            let (g0, g1) = (paired.at(w[0].3).3 / gap_c, paired.at(w[1].3).3 / gap_c);
            if g0 >= 0.5 && g1 < 0.5 {
                r_half = w[0].1 + (w[1].1 - w[0].1) * (g0 - 0.5) / (g0 - g1);
            }
        }
        show("ball, paired, mu_c = 0.6: r/R at which the gap is half its central value", r_half / r_ball, &mut res);
        show("ball, paired, mu_c = 0.6: central gap", gap_c, &mut res);
        show("ball, paired, mu_c = 0.6: exp(Phi_c) = m_star sqrt(1 - 2M/R)/mu_c", M_STAR * (1.0 - 2.0 * prof[prof.len() - 1].2 / r_ball).sqrt() / MU_REF, &mut res);
    }

    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(res, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{dir}results_rust.tsv"), res).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN gravity_rust -->
Execution record of the program `gravity_rust`:

```
program         gravity_rust
language        Rust
command         cd code/rust/gravity && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T13:47:41Z
run time        3 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    85
output sha256   5e50d9ad1de5f7487d517d4706dc4eb9b8ab694da845a923f98f96060fcdf42b
```

Complete output of this execution (standard output and error output):

~~~~
check: table against direct evaluation at mu = 0.6, |dP|/P                                    2.4083e-11
check: table against direct evaluation at mu = 0.6, |dn|/n                                    1.9961e-12
check: table against direct evaluation at mu = 0.6, |dDelta|/Delta                            1.1009e-12
FLRW: rows written                                                                         38.0000000000
FLRW check: largest |dln(rho)/dln(a) + 3(1+w)|                                                1.3323e-15
FLRW: scale factor a at mu_N = 0.9                                                          0.5845336400
FLRW: w_E at mu_N = 0.9                                                                     0.2575524009
FLRW: c_s^2 at mu_N = 0.9                                                                   0.3569305142
FLRW: time t at mu_N = 0.9 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                  -9.8541419667
FLRW: Hubble rate H at mu_N = 0.9 (unit sqrt(kappa) k_max^2)                                0.0916893955
FLRW: gap Delta_0 at mu_N = 0.9                                                             0.1878047585
FLRW: scale factor a at mu_N = 0.8                                                          0.6582755038
FLRW: w_E at mu_N = 0.8                                                                     0.2160470919
FLRW: c_s^2 at mu_N = 0.8                                                                   0.3047953723
FLRW: time t at mu_N = 0.8 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                  -8.4036368807
FLRW: Hubble rate H at mu_N = 0.8 (unit sqrt(kappa) k_max^2)                                0.0735585942
FLRW: gap Delta_0 at mu_N = 0.8                                                             0.1759710122
FLRW: scale factor a at mu_N = 0.7                                                          0.7751049399
FLRW: w_E at mu_N = 0.7                                                                     0.1687325292
FLRW: c_s^2 at mu_N = 0.7                                                                   0.2419012216
FLRW: time t at mu_N = 0.7 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                  -5.8218775619
FLRW: Hubble rate H at mu_N = 0.7 (unit sqrt(kappa) k_max^2)                                0.0549320570
FLRW: gap Delta_0 at mu_N = 0.7                                                             0.1446102350
FLRW: scale factor a at mu_N = 0.6                                                          1.0000000000
FLRW: w_E at mu_N = 0.6                                                                     0.1148929933
FLRW: c_s^2 at mu_N = 0.6                                                                   0.1659368132
FLRW: time t at mu_N = 0.6 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                   0.0000000000
FLRW: Hubble rate H at mu_N = 0.6 (unit sqrt(kappa) k_max^2)                                0.0355331899
FLRW: gap Delta_0 at mu_N = 0.6                                                             0.0943713398
FLRW: scale factor a at mu_N = 0.5                                                          1.6880597995
FLRW: w_E at mu_N = 0.5                                                                     0.0544367390
FLRW: c_s^2 at mu_N = 0.5                                                                   0.0784377152
FLRW: time t at mu_N = 0.5 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                  23.2939721400
FLRW: Hubble rate H at mu_N = 0.5 (unit sqrt(kappa) k_max^2)                                0.0152078619
FLRW: gap Delta_0 at mu_N = 0.5                                                             0.0293666097
FLRW: scale factor a at mu_N = 0.45                                                         3.3703468057
FLRW: w_E at mu_N = 0.45                                                                    0.0190615579
FLRW: c_s^2 at mu_N = 0.45                                                                  0.0297420209
FLRW: time t at mu_N = 0.45 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                105.0522589059
FLRW: Hubble rate H at mu_N = 0.45 (unit sqrt(kappa) k_max^2)                               0.0052019877
FLRW: gap Delta_0 at mu_N = 0.45                                                            0.0030321353
FLRW: scale factor a at mu_N = 0.435                                                        6.2059618329
FLRW: w_E at mu_N = 0.435                                                                   0.0061323501
FLRW: c_s^2 at mu_N = 0.435                                                                 0.0100925119
FLRW: time t at mu_N = 0.435 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)               298.4658477255
FLRW: Hubble rate H at mu_N = 0.435 (unit sqrt(kappa) k_max^2)                              0.0020600539
FLRW: gap Delta_0 at mu_N = 0.435                                                              1.3615e-4
FLRW: time from mu_N = 0.8 to 0.6 (unit 1/(sqrt(kappa) k_max^2))                            8.4036368807
FLRW: time from mu_N = 0.6 to 0.5                                                          23.2939721400
FLRW: time from mu_N = 0.5 to 0.45                                                         81.7582867658
FLRW: late times, (t2 - t1) / [(2/3)(1/H2 - 1/H1)] (1 for cold matter)                      0.9987177135
check 1: Lane-Emden index 3/2, first zero xi_1 (computed here)                              3.6537537358
check 1: Lane-Emden index 3/2, xi_1^2 |theta'(xi_1)| (computed here)                        2.7140551201
check 1: unpaired, mu_c = 1.0005 m_star: M R^3                                          20181.7182282720
check 1: Lane-Emden value of M R^3 (index 3/2, four modes)                              20265.4767547492
check 1: relative difference at mu_c = 1.0005 m_star                                        0.0041330647
check 1: relative difference at mu_c = 1.00025 m_star                                       0.0020690251
check 1: ratio of the two differences (expected 2)                                          1.9975904185
check 3: largest relative extrapolation error in the sequence                                  3.0584e-7
ball, paired, mu_c = 0.5: radius R (unit 1/(sqrt(G) k_max^2))                              15.9657625577
ball, paired, mu_c = 0.5: mass M (unit 1/(G^(3/2) k_max^2))                                 1.2155212977
ball, paired, mu_c = 0.5: error estimate of R                                                  1.5206e-8
ball, paired, mu_c = 0.5: error estimate of M                                                  9.5348e-9
ball, paired, mu_c = 0.6: radius R (unit 1/(sqrt(G) k_max^2))                              10.2341551822
ball, paired, mu_c = 0.6: mass M (unit 1/(G^(3/2) k_max^2))                                 1.1913306705
ball, paired, mu_c = 0.6: error estimate of R                                                  1.1630e-8
ball, paired, mu_c = 0.6: error estimate of M                                                  1.5075e-8
ball, paired, mu_c = 0.7: radius R (unit 1/(sqrt(G) k_max^2))                               7.9737173238
ball, paired, mu_c = 0.7: mass M (unit 1/(G^(3/2) k_max^2))                                 1.0844288071
ball, paired, mu_c = 0.7: error estimate of R                                                  1.6203e-8
ball, paired, mu_c = 0.7: error estimate of M                                                  2.0089e-8
maximum mass, paired: central mu_c                                                          0.5300513468
maximum mass, paired: M_max                                                                 1.2406911098
maximum mass, paired: radius                                                               13.4863979763
maximum mass, paired: 2 M/R                                                                 0.1839914723
maximum mass, unpaired: central mu_c                                                        0.5577232120
maximum mass, unpaired: M_max                                                               1.4809038280
maximum mass, unpaired: radius                                                             12.9375768019
check 2: 0.384/(sqrt(2) m_star^2) (Oppenheimer-Volkoff value, four modes)                   1.4798859233
check 2: relative difference of the unpaired M_max from it                                     6.8783e-4
effect of the pairing on the maximum mass: M_max(paired)/M_max(unpaired) - 1               -0.1622068319
ball, paired, mu_c = 0.6: r/R at which the gap is half its central value                    0.3811442933
ball, paired, mu_c = 0.6: central gap                                                       0.0943713398
ball, paired, mu_c = 0.6: exp(Phi_c) = m_star sqrt(1 - 2M/R)/mu_c                           0.6253065710
ALL CHECKS PASS: true
~~~~
<!-- GQ:END -->

### 6.8 The Wolfram program `check_torsion.wls` (checks T0a to T7)

<!-- GQ:FILE code/wolfram/check_torsion.wls -->
File `code/wolfram/check_torsion.wls`:

```
lines    174
bytes    15735
sha256   5041510326dd9d2bc0b3002801133d2379690100bec66de32346b5b808efe7ae
```

~~~~
(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_torsion.wls -- PROJECT gq, item [7](vi): the role of torsion.

   QUESTION.  In a gauge theory of the Poincare group with a Lagrangian (the Einstein-Cartan theory) the spin
   connection omega is varied independently of the tetrad.  Matter with spin then produces torsion; the equation
   for the torsion contains no derivative of it, so the torsion can be eliminated, and what remains is a contact
   interaction of four fermion fields (Hehl and Datta 1971).  Its sign decides (a) whether torsion helps or opposes
   the pairing of dark spinors and (b) the sign of the energy that it adds to the vacuum.  A sign taken from memory
   is not acceptable here; this program derives the coefficient and the sign from the definitions of gq.

   CONVENTIONS OF gq (all fixed by the checks T0)
     signature (+,-,-,-); frame indices I,J,K,L,M = 0..3, moved with eta = diag(1,-1,-1,-1)
     tetrad e^I_mu, inverse e_I^mu; spin connection omega^I_{J mu};  D_mu v^I = d_mu v^I + omega^I_{J mu} v^J
     curvature R^I_{J mu nu} = d_mu omega^I_{J nu} - d_nu omega^I_{J mu} + omega^I_{K mu} omega^K_{J nu} - omega^I_{K nu} omega^K_{J mu}
     scalar curvature R = e_I^mu e_J^nu R^{IJ}_{mu nu}   (it is -6 (a''/a + a'^2/a^2) in the flat FLRW universe, check T0a)
     action  S = Integral |e| ( -R/(2 kappa) + L_matter ),  kappa = kappa_E = 8 pi G_Newton  (it gives 3 H^2 = kappa rho, check T0b)
     Dirac Lagrangian  L_D = (i/2)( psibar gamma^mu D_mu psi - (D_mu psibar) gamma^mu psi ) - m psibar psi,
       D_mu psi = d_mu psi + Omega_mu psi,  Omega_mu = (1/4) omega_{IJ mu} gamma^I gamma^J,  psibar = psi^dagger gamma^0
     chirality matrix gammaCh = i gamma^0 gamma^1 gamma^2 gamma^3; Levi-Civita symbol eps^{0123} = +1 (upper indices)
     axial current J5^L = psibar gamma^L gammaCh psi  (a real vector)
     contortion K_{IJM}: the difference between the spin connection and the torsion-free (Levi-Civita) one,
       omega_{IJ mu} = omegaLC_{IJ mu} + K_{IJM} e^M_mu,  K_{IJM} = -K_{JIM}  (24 components)
     torsion  T^I_{MN} = K^I_{MN} - K^I_{NM}  (from T^rho_{mu nu} = Gamma^rho_{mu nu} - Gamma^rho_{nu mu} with the
       tetrad postulate  d_nu e^I_mu + omega^I_{J nu} e^J_mu - Gamma^rho_{mu nu} e^I_rho = 0)

   THE CHECKS
     T0a the curvature function of this program gives R = -6 (a''/(a N^2) - a' N'/(a N^3) + a'^2/(a^2 N^2)) for
         ds^2 = N(t)^2 dt^2 - a(t)^2 dx^2 (for N = 1 the value quoted above).
     T0b the action -(1/(2 kappa)) |e| R - |e| rho(a), varied with respect to the lapse N, gives 3 H^2 = kappa rho:
         the sign of the gravitational action is the physical one.
     T1  gamma^M gamma^I gamma^J + gamma^I gamma^J gamma^M = 2 gamma^{MIJ} for I != J (gamma^{MIJ}: the antisymmetrized
         product), and gamma^{MIJ} = i eps^{MIJL} gamma_L gammaCh.
     T2  gamma^0 Omega_mu^dagger gamma^0 = -Omega_mu for a real omega (so D_mu psibar = d_mu psibar - psibar Omega_mu), and
         the part of L_D that contains omega is  -(1/4) eps^{IJML} omega_{IJM} J5_L:  a Dirac field feels only the
         totally antisymmetric part of the spin connection, through its axial current.
     T3  for a constant contortion on the flat tetrad, R = K^I_{LI} K^{LJ}_J - K^I_{LJ} K^{LJ}_I; for a totally
         antisymmetric K this is  - K_{IJM} K^{IJM}.
     T4  the 24 equations dL/dK_{IJM} = 0 for L = -(1/(2 kappa)) R(K) - (1/4) eps^{IJML} K_{IJM} J5_L have the
         unique solution K_{IJM} = (kappa/4) eps_{IJML} J5^L: the torsion is totally antisymmetric and proportional
         to the axial current.  The program prints the coefficient that it finds.
     T5  putting the solution back: L = LAMBDA4 J5^L J5_L, and the program prints LAMBDA4/kappa.  (Expected from the
         derivation by hand: +3/16.)
     T6  the vacuum after the first breaking: with the mass matrix M = m 1_8 + i upsilon gammaCh (x) tau_3 and
         Mt = m 1_8 - i upsilon gammaCh (x) tau_3,  (kslash - M)(kslash + Mt) = (k^2 - m^2 - upsilon^2) 1_8, so the
         propagator at equal points is I1 Mt with I1 = Integral d^4k/(2 pi)^4 1/(k^2 + m^2 + upsilon^2) (Euclidean k).
         Wick's theorem then gives <J5^L J5_L> = (tr[G_L I1 Mt])(tr[G^L I1 Mt]) - tr[G_L I1 Mt G^L I1 Mt] with
         G_L = gamma_L gammaCh (x) 1_2; the program evaluates the two traces: the first is 0, the second is
         -32 (m^2 + upsilon^2) I1^2.
     T7  two particles at rest: psibar gamma^0 gammaCh psi = 0 and psibar gamma^j gammaCh psi = phi^dagger sigma_j phi for
         psi = (phi, phi)/sqrt 2, so J5^L J5_L -> -(spin vector)^2, and between two different particles the contact
         term is the two-body potential 2 LAMBDA4 (sigma_1 . sigma_2) delta^3(r); sigma_1 . sigma_2 has the value -3
         on the spin singlet (the antisymmetric spin state, the one of the pairing matrix) and +1 on the triplet.
   OUTPUT: reports/gravity/torsion_wolfram.tsv (id, what, verdict, value found)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_torsion.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
record[id_, what_, ok_, val_: ""] := (AppendTo[results, {id, what, If[TrueQ[ok], "verified", "FAILS"], val}];
   Print[StringPadRight[id, 5], If[TrueQ[ok], "verified  ", "FAILS     "], what, If[val === "", "", "  | found: " <> val]]);
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];   (* gamma^I *)
gamL = Table[Sum[eta[[I, J]] gam[[J]], {J, 4}], {I, 4}];                                                   (* gamma_I *)
gCh = I gam[[1]] . gam[[2]] . gam[[3]] . gam[[4]];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;
epsU = LeviCivitaTensor[4, List];                               (* eps^{IJKL}, eps^{0123} = +1 *)
epsL = Table[eta[[I, I]] eta[[J, J]] eta[[K, K]] eta[[L, L]] epsU[[I, J, K, L]], {I, 4}, {J, 4}, {K, 4}, {L, 4}];   (* eps_{IJKL} *)

(* the scalar curvature of a spin connection om[[I,J,mu]] = omega^I_{J mu} with inverse tetrad einv[[mu,I]] = e_I^mu *)
curvScalar[om_, einv_, X_] := Module[{Rm},
  Rm = Table[D[om[[I, J, n]], X[[m]]] - D[om[[I, J, m]], X[[n]]] + Sum[om[[I, K, m]] om[[K, J, n]] - om[[I, K, n]] om[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}];
  Sum[einv[[m, I]] einv[[n, J]] Sum[eta[[J, L]] Rm[[I, L, m, n]], {L, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}]];

(* ---- T0: the conventions, anchored on the flat FLRW universe with a lapse function ---- *)
Module[{X = {t, x1, x2, x3}, e, ei, g, gi, chr, om, R, L, eqN, kap, rho},
  e = DiagonalMatrix[{nn[t], a[t], a[t], a[t]}]; ei = Inverse[e];                 (* e^I_mu; ds^2 = N^2 dt^2 - a^2 dx^2 *)
  g = Transpose[e] . eta . e; gi = Inverse[g];
  chr = Table[(1/2) Sum[gi[[l, r]] (D[g[[r, m]], X[[n]]] + D[g[[r, n]], X[[m]]] - D[g[[m, n]], X[[r]]]), {r, 4}], {l, 4}, {m, 4}, {n, 4}];
  om = Table[-Sum[ei[[n, J]] (D[e[[I, n]], X[[m]]] - Sum[chr[[l, n, m]] e[[I, l]], {l, 4}]), {n, 4}], {I, 4}, {J, 4}, {m, 4}];   (* tetrad postulate, zero torsion *)
  R = Simplify[curvScalar[om, ei, X]];
  record["T0a", "R = -6 (a''/(a N^2) - a' N'/(a N^3) + a'^2/(a^2 N^2)) for ds^2 = N^2 dt^2 - a^2 dx^2",
   zeroQ[R + 6 (a''[t]/(a[t] nn[t]^2) - a'[t] nn'[t]/(a[t] nn[t]^3) + a'[t]^2/(a[t]^2 nn[t]^2))], ToString[R /. nn -> (1 &), InputForm]];
  L = -(1/(2 kap)) nn[t] a[t]^3 R - nn[t] a[t]^3 rho;                             (* |e| = N a^3; matter: minus its energy *)
  eqN = Simplify[(D[L, nn[t]] - D[D[L, nn'[t]], t]) /. {nn''[t] -> 0, nn'[t] -> 0, nn[t] -> 1}];
  record["T0b", "varying the lapse in -(1/(2 kappa)) |e| R - |e| rho gives 3 H^2 = kappa rho",
   zeroQ[eqN - a[t]^3 (3 a'[t]^2/(kap a[t]^2) - rho)], ToString[eqN, InputForm]]];

(* ---- T1 ---- *)
asym3[m_, i_, j_] := (1/6) Sum[Signature[p] gam[[{m, i, j}[[p[[1]]]]]] . gam[[{m, i, j}[[p[[2]]]]]] . gam[[{m, i, j}[[p[[3]]]]]], {p, Permutations[{1, 2, 3}]}];
record["T1", "gamma^M gamma^I gamma^J + gamma^I gamma^J gamma^M = 2 gamma^{MIJ} (I != J);  gamma^{MIJ} = i eps^{MIJL} gamma_L gammaCh",
  zeroQ[Table[If[i != j, gam[[m]] . gam[[i]] . gam[[j]] + gam[[i]] . gam[[j]] . gam[[m]] - 2 asym3[m, i, j], 0 id4], {m, 4}, {i, 4}, {j, 4}]] &&
  zeroQ[Table[asym3[m, i, j] - I Sum[epsU[[m, i, j, l]] gamL[[l]] . gCh, {l, 4}], {m, 4}, {i, 4}, {j, 4}]]];

(* ---- T2: the part of the Dirac Lagrangian that contains the spin connection ---- *)
wsym = Table[0, {4}, {4}, {4}];
Do[If[i < j, wsym[[i, j, m]] = w[i, j, m]; wsym[[j, i, m]] = -w[i, j, m]], {i, 4}, {j, 4}, {m, 4}];        (* omega_{IJM}: real symbols *)
OmF = Table[(1/4) Sum[wsym[[i, j, m]] gam[[i]] . gam[[j]], {i, 4}, {j, 4}], {m, 4}];                        (* Omega_M (frame component) *)
record["T2a", "gamma^0 Omega^dagger gamma^0 = -Omega for a real spin connection",
  zeroQ[Table[gam[[1]] . ConjugateTranspose[OmF[[m]] /. w[__] -> 1] . gam[[1]] + (OmF[[m]] /. w[__] -> 1), {m, 4}]] &&
  zeroQ[Table[gam[[1]] . (ConjugateTranspose[OmF[[m]]] /. Conjugate[w[q__]] :> w[q]) . gam[[1]] + OmF[[m]], {m, 4}]]];
(* L_D contains (i/2)( psibar gamma^M Omega_M psi + psibar Omega_M gamma^M psi ) = psibar [ (i/2) {gamma^M, Omega_M} ] psi *)
omegaPart = (I/2) Sum[gam[[m]] . OmF[[m]] + OmF[[m]] . gam[[m]], {m, 4}];
record["T2", "(i/2) {gamma^M, Omega_M} = -(1/4) eps^{IJML} omega_{IJM} gamma_L gammaCh  (so L_D contains -(1/4) eps^{IJML} omega_{IJM} J5_L)",
  zeroQ[omegaPart + (1/4) Sum[epsU[[i, j, m, l]] wsym[[i, j, m]] gamL[[l]] . gCh, {i, 4}, {j, 4}, {m, 4}, {l, 4}]]];

(* ---- T3: the scalar curvature of a constant contortion on the flat tetrad ---- *)
ksym = Table[0, {4}, {4}, {4}];
Do[If[i < j, ksym[[i, j, m]] = k[i, j, m]; ksym[[j, i, m]] = -k[i, j, m]], {i, 4}, {j, 4}, {m, 4}];        (* K_{IJM} *)
kUD = Table[Sum[eta[[i, p]] ksym[[p, j, m]], {p, 4}], {i, 4}, {j, 4}, {m, 4}];                              (* K^I_{J M} *)
Rquad = Expand[curvScalar[kUD, id4, {y0, y1, y2, y3}]];
kUUD = Table[Sum[eta[[j, p]] kUD[[i, p, m]], {p, 4}], {i, 4}, {j, 4}, {m, 4}];                              (* K^{IJ}_M *)
record["T3a", "constant contortion: R = K^I_{LI} K^{LJ}_J - K^I_{LJ} K^{LJ}_I",
  zeroQ[Rquad - (Sum[kUD[[i, l, i]] kUUD[[l, j, j]], {i, 4}, {j, 4}, {l, 4}] - Sum[kUD[[i, l, j]] kUUD[[l, j, i]], {i, 4}, {j, 4}, {l, 4}])]];
Module[{av = {a0, a1, a2, a3}, kA, kAUD, RA, kk},
  kA = Table[Sum[epsL[[i, j, m, l]] eta[[l, l]] av[[l]], {l, 4}], {i, 4}, {j, 4}, {m, 4}];                  (* K_{IJM} = eps_{IJML} A^L, with A_L = av *)
  kAUD = Table[Sum[eta[[i, p]] kA[[p, j, m]], {p, 4}], {i, 4}, {j, 4}, {m, 4}];
  RA = Expand[curvScalar[kAUD, id4, {y0, y1, y2, y3}]];
  kk = Sum[kA[[i, j, m]] eta[[i, i]] eta[[j, j]] eta[[m, m]] kA[[i, j, m]], {i, 4}, {j, 4}, {m, 4}];        (* K_{IJM} K^{IJM} *)
  record["T3b", "totally antisymmetric contortion K_{IJM} = eps_{IJML} A^L: R = - K_{IJM} K^{IJM} = 6 A^L A_L",
   zeroQ[RA + kk] && zeroQ[RA - 6 Sum[eta[[l, l]] av[[l]]^2, {l, 4}]], ToString[RA, InputForm]]];

(* ---- T4, T5: eliminate the contortion ---- *)
j5L = {j0, j1, j2, j3};                                         (* J5_L, lower index; J5^L = eta^{LL} J5_L *)
LK = -(1/(2 kappa)) Rquad - (1/4) Sum[epsU[[i, j, m, l]] ksym[[i, j, m]] j5L[[l]], {i, 4}, {j, 4}, {m, 4}, {l, 4}];
vars = Flatten[Table[If[i < j, k[i, j, m], Nothing], {i, 4}, {j, 4}, {m, 4}]];
sol = Solve[Thread[D[LK, {vars}] == 0], vars];
kStar = ksym /. First[sol];
ratio = Module[{target = Table[Sum[epsL[[i, j, m, l]] eta[[l, l]] j5L[[l]], {l, 4}], {i, 4}, {j, 4}, {m, 4}], pos},
   pos = First[Position[target, _?(# =!= 0 &), {3}, 1, Heads -> False]]; Simplify[Extract[kStar, pos]/Extract[target, pos]]];
(* (Heads -> False: the first version of this line let Position find the head "List" of a row, so that the
   ratio came out as List/List = 1 and check T4 reported a failure that was an error of the checker.) *)
record["T4", "the 24 equations for the contortion have one solution, K_{IJM} = c kappa eps_{IJML} J5^L (totally antisymmetric, proportional to the axial current); expected c = 1/4",
  Length[sol] == 1 && Length[vars] == 24 &&
   zeroQ[kStar - ratio Table[Sum[epsL[[i, j, m, l]] eta[[l, l]] j5L[[l]], {l, 4}], {i, 4}, {j, 4}, {m, 4}]] && zeroQ[ratio - kappa/4],
  "c = " <> ToString[ratio/kappa, InputForm]];
Lstar = Simplify[LK /. First[sol]];
j5sq = Sum[eta[[l, l]] j5L[[l]]^2, {l, 4}];                     (* J5^L J5_L *)
lam4 = Simplify[Lstar/j5sq];
record["T5", "after the elimination L = LAMBDA4 J5^L J5_L with LAMBDA4 = + (3/16) kappa",
  zeroQ[Lstar - lam4 j5sq] && FreeQ[lam4, j0 | j1 | j2 | j3] && zeroQ[lam4 - 3 kappa/16], "LAMBDA4/kappa = " <> ToString[lam4/kappa, InputForm]];
(* the torsion that belongs to the solution: T_{IMN} = K_{IMN} - K_{INM} *)
record["T5b", "the torsion of the solution is totally antisymmetric: T_{IMN} = K_{IMN} - K_{INM} = (kappa/2) eps_{IMNL} J5^L",
  zeroQ[Table[kStar[[i, m, n]] - kStar[[i, n, m]] - (kappa/2) Sum[epsL[[i, m, n, l]] eta[[l, l]] j5L[[l]], {l, 4}], {i, 4}, {m, 4}, {n, 4}]]];

(* ---- T6: the expectation value of J5.J5 in the vacuum after the first breaking ---- *)
Module[{m, u, kv = {k0, k1, k2, k3}, A, Mm, Mt, ks, G, GU, hartree, fock},
  A = kp[gCh, s[[3]]]; Mm = m id8 + I u A; Mt = m id8 - I u A;
  ks = Sum[eta[[l, l]] kv[[l]] kp[gam[[l]], id2], {l, 4}];                                                   (* kslash = k_mu gamma^mu *)
  G = Table[kp[gamL[[l]] . gCh, id2], {l, 4}]; GU = Table[kp[gam[[l]] . gCh, id2], {l, 4}];                    (* G_L and G^L *)
  hartree = Table[Tr[G[[l]] . Mt], {l, 4}];
  fock = Simplify[Sum[Tr[G[[l]] . Mt . GU[[l]] . Mt], {l, 4}]];
  record["T6a", "(kslash - M)(kslash + Mt) = (k^2 - m^2 - upsilon^2) 1_8: the propagator at equal points is I1 Mt",
   zeroQ[(ks - Mm) . (ks + Mt) - (k0^2 - k1^2 - k2^2 - k3^2 - m^2 - u^2) id8]];
  record["T6", "tr[G_L Mt] = 0 and tr[G_L Mt G^L Mt] = -32 (m^2 + upsilon^2), so <J5.J5> = +32 (m^2 + upsilon^2) I1^2 > 0",
   zeroQ[hartree] && zeroQ[fock + 32 (m^2 + u^2)], "tr[G_L Mt G^L Mt] = " <> ToString[fock, InputForm]]];

(* ---- T7: two particles at rest ---- *)
Module[{phi = {p1, p2}, psi, bar, j50, j5j, ss, sing = {0, 1, -1, 0}, trip = {{1, 0, 0, 0}, {0, 1, 1, 0}, {0, 0, 0, 1}}},
  psi = Join[phi, phi]/Sqrt[2]; bar = Conjugate[psi] . gam[[1]];
  j50 = Simplify[bar . gam[[1]] . gCh . psi];
  j5j = Table[Simplify[bar . gam[[j + 1]] . gCh . psi - Conjugate[phi] . s[[j]] . phi], {j, 3}];
  ss = Sum[kp[s[[j]], s[[j]]], {j, 3}];
  record["T7", "at rest: psibar gamma^0 gammaCh psi = 0, psibar gamma^j gammaCh psi = phi^dagger sigma_j phi; sigma_1.sigma_2 = -3 on the spin singlet, +1 on the triplet",
   zeroQ[j50] && zeroQ[j5j] && zeroQ[ss . sing + 3 sing] && zeroQ[Table[ss . v - v, {v, trip}]]]];

Export["reports/gravity/torsion_wolfram.tsv", Prepend[results, {"id", "what", "verdict", "value found"}], "TSV"];
Print["written reports/gravity/torsion_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN torsion_wolfram -->
Execution record of the program `torsion_wolfram`:

```
program         torsion_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_torsion.wls
started (UTC)   2026-12-05T13:47:39Z
run time        2 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    14
output sha256   4f5cd05bc42a46b8b32e5035b16c6b17bf204b8d364579d6cc27dba22435c07b
```

Complete output of this execution (standard output and error output):

~~~~
T0a  verified  R = -6 (a''/(a N^2) - a' N'/(a N^3) + a'^2/(a^2 N^2)) for ds^2 = N^2 dt^2 - a^2 dx^2  | found: (-6*(Derivative[1][a][t]^2 + a[t]*Derivative[2][a][t]))/a[t]^2
T0b  verified  varying the lapse in -(1/(2 kappa)) |e| R - |e| rho gives 3 H^2 = kappa rho  | found: -(rho$1405*a[t]^3) + (3*a[t]*Derivative[1][a][t]^2)/kap$1405
T1   verified  gamma^M gamma^I gamma^J + gamma^I gamma^J gamma^M = 2 gamma^{MIJ} (I != J);  gamma^{MIJ} = i eps^{MIJL} gamma_L gammaCh
T2a  verified  gamma^0 Omega^dagger gamma^0 = -Omega for a real spin connection
T2   verified  (i/2) {gamma^M, Omega_M} = -(1/4) eps^{IJML} omega_{IJM} gamma_L gammaCh  (so L_D contains -(1/4) eps^{IJML} omega_{IJM} J5_L)
T3a  verified  constant contortion: R = K^I_{LI} K^{LJ}_J - K^I_{LJ} K^{LJ}_I
T3b  verified  totally antisymmetric contortion K_{IJM} = eps_{IJML} A^L: R = - K_{IJM} K^{IJM} = 6 A^L A_L  | found: 6*a0^2 - 6*a1^2 - 6*a2^2 - 6*a3^2
T4   verified  the 24 equations for the contortion have one solution, K_{IJM} = c kappa eps_{IJML} J5^L (totally antisymmetric, proportional to the axial current); expected c = 1/4  | found: c = 1/4
T5   verified  after the elimination L = LAMBDA4 J5^L J5_L with LAMBDA4 = + (3/16) kappa  | found: LAMBDA4/kappa = 3/16
T5b  verified  the torsion of the solution is totally antisymmetric: T_{IMN} = K_{IMN} - K_{INM} = (kappa/2) eps_{IMNL} J5^L
T6a  verified  (kslash - M)(kslash + Mt) = (k^2 - m^2 - upsilon^2) 1_8: the propagator at equal points is I1 Mt
T6   verified  tr[G_L Mt] = 0 and tr[G_L Mt G^L Mt] = -32 (m^2 + upsilon^2), so <J5.J5> = +32 (m^2 + upsilon^2) I1^2 > 0  | found: tr[G_L Mt G^L Mt] = -32*(m$1439^2 + u$1439^2)
T7   verified  at rest: psibar gamma^0 gammaCh psi = 0, psibar gamma^j gammaCh psi = phi^dagger sigma_j phi; sigma_1.sigma_2 = -3 on the spin singlet, +1 on the triplet
written reports/gravity/torsion_wolfram.tsv
~~~~
<!-- GQ:END -->

### 6.9 The programs that make the three versions of the document

<!-- GQ:FILE code/scripts/build_doc.sh -->
File `code/scripts/build_doc.sh`:

```
lines    59
bytes    2717
sha256   61601594989a8359dd02a4f6b8beac912a67114b20b7a5145ea3ae258d64acab
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# build_doc.sh  --  PROJECT gq: make the .tex and the .pdf of a gq document.
#
# USE (from the top folder of the repository):
#     code/scripts/build_doc.sh docs/NAME.md [docs/OTHER.md ...]
#
# WHAT IT DOES, for each NAME.md:
#   0. python3 code/python/fill_blocks.py NAME.md        (the program listings,
#      outputs and execution records printed inside NAME.md are made identical
#      to the files of the repository);
#   1. python3 code/python/md2tex.py NAME.md NAME.tex   (Markdown -> LaTeX)
#   2. latexmk -pdf in build/latex/NAME/ (auxiliary files stay out of docs/),
#      with a time limit of 360 seconds (HARD RULE 0 of the project);
#   3. copies the PDF next to NAME.md, as NAME.pdf;
#   4. checks the LaTeX log: it fails if there is an error, an undefined
#      reference, or an undefined control sequence, and reports the number of
#      overfull-box warnings so that a person can look at them.
# A file that is already a .tex master (a REVTeX manuscript) is compiled the
# same way without step 1.
#
# REQUIREMENTS: python3 (3.10 or later), a TeX Live with latexmk and pdflatex.
# -----------------------------------------------------------------------------
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"

status=0
for src in "$@"; do
  case "$src" in
    *.md)  base="${src%.md}"
           python3 code/python/fill_blocks.py "$src" || { status=1; continue; }
           python3 code/python/md2tex.py "$src" "$base.tex" || { status=1; continue; } ;;
    *.tex) base="${src%.tex}" ;;
    *) echo "build_doc: not a .md or .tex file: $src" >&2; status=1; continue ;;
  esac
  name="$(basename "$base")"
  dir="$(dirname "$base")"
  out="build/latex/$name"
  mkdir -p "$out"
  if ! TEXINPUTS="$root:$root/$dir:" timeout 360 latexmk -pdf -interaction=nonstopmode -halt-on-error \
        -output-directory="$out" "$base.tex" > "$out/latexmk.stdout" 2>&1; then
    echo "build_doc: LaTeX FAILED for $src (log: $out/$name.log)" >&2
    grep -n -A3 "^!" "$out/$name.log" | head -40 >&2 || true
    status=1
    continue
  fi
  cp "$out/$name.pdf" "$base.pdf"
  if grep -q -E "undefined references|Undefined control sequence|Reference .* undefined|Citation .* undefined" "$out/$name.log"; then
    echo "build_doc: undefined references or commands in $src:" >&2
    grep -E "undefined|Undefined" "$out/$name.log" | head -20 >&2
    status=1
  fi
  pages="$(pdfinfo "$base.pdf" 2>/dev/null | awk '/^Pages/{print $2}')"
  over="$(grep -c "Overfull" "$out/$name.log" || true)"
  echo "build_doc: $src -> $base.pdf ($pages pages, $over overfull-box warnings)"
done
exit $status
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/python/fill_blocks.py -->
File `code/python/fill_blocks.py`:

```
lines    239
bytes    9373
sha256   e2dda0ceb4c383aaf0001c855064231b8323391720f4abf5072e253eb479bfbe
```

~~~~
#!/usr/bin/env python3
"""
fill_blocks.py  --  PROJECT gq: keep the program listings, the program outputs,
the execution records and the file hashes that are printed INSIDE a gq
document identical to the files of the repository.

WHY THIS PROGRAM EXISTS
    Every document of project gq must be complete in itself: the source code
    of every program whose result it quotes, the command that runs the
    program, the complete output and the record of the execution are printed
    in the document.  Text copied by hand would silently go out of date when a
    program is changed.  So the documents carry marked blocks, and this
    program rewrites the inside of every block from the files of the
    repository.  Running it twice changes nothing the second time.

THE BLOCKS (the two marker lines are Markdown comments, each alone on a line)
    <!-- GQ:FILE path -->                 the complete text of the file `path`
    ...                                   (name, number of lines and SHA-256,
    <!-- GQ:END -->                       then the text in a ~~~~ listing)

    <!-- GQ:RUN name -->                  the execution record of the program
    ...                                   `name` (from reports/runs/RUNS.tsv)
    <!-- GQ:END -->                       and its complete output
                                          (reports/runs/<name>.out.txt)

    <!-- GQ:HASH path [path ...] -->      a table: SHA-256, size in bytes and
    ...                                   name of each file (a path may contain
    <!-- GQ:END -->                       the wildcard *)

    <!-- GQ:TOOLS -->                     the table of the tools (compilers,
    ...                                   interpreters) and their versions,
    <!-- GQ:END -->                       from reports/runs/TOOLS.tsv

    Everything between a marker and the next "<!-- GQ:END -->" is replaced.

SAFETY CHECKS (the program stops with a message, and writes nothing, if)
    - a named file or program record does not exist;
    - the output file of a program does not have the SHA-256 that was recorded
      when the program ran (the record and the output do not belong together);
    - a file to be listed contains a tab, a non-ASCII character, a line that
      is exactly the fence "~~~~", or a line that is exactly a block marker
      (the listing could not be printed, or the block could not be found again).

USE (from the top folder of the repository)
    python3 code/python/fill_blocks.py FILE.md [FILE.md ...]     rewrite the blocks
    python3 code/python/fill_blocks.py --check FILE.md [...]     write nothing; exit
                                          code 1 if a file is not up to date
    Python 3.10 or later, standard library only.
    (code/scripts/build_doc.sh calls this program before it makes the .tex.)
"""

from __future__ import annotations

import csv
import glob
import hashlib
import re
import sys
from pathlib import Path

FENCE = "~~~~"
RUNS = Path("reports/runs/RUNS.tsv")
TOOLS = Path("reports/runs/TOOLS.tsv")
TIME_LIMIT_S = 360          # rule 0 of the project: no stage may run longer


class BlockError(Exception):
    """A block cannot be filled; the message says why."""


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def read_listable(path: Path) -> tuple[list[str], bytes]:
    """The lines of a text file that can be printed in a listing, and its bytes."""
    if not path.is_file():
        raise BlockError(f"file not found: {path}")
    data = path.read_bytes()
    try:
        text = data.decode("ascii")
    except UnicodeDecodeError as e:
        raise BlockError(f"{path}: non-ASCII byte at offset {e.start}; a listing must be plain ASCII") from e
    lines = text.splitlines()
    for n, line in enumerate(lines, start=1):
        if "\t" in line:
            raise BlockError(f"{path}:{n}: tab character; a listing must not contain tabs")
        if line.strip() == FENCE:
            raise BlockError(f"{path}:{n}: the line is the listing fence itself")
        if line.strip() == END or MARK.fullmatch(line.strip()):
            raise BlockError(f"{path}:{n}: the line is a block marker of this program")
    return lines, data


def block_file(arg: str) -> list[str]:
    path = Path(arg.strip())
    lines, data = read_listable(path)
    return [f"File `{path}`:", "",
            "```",
            f"lines    {len(lines)}",
            f"bytes    {len(data)}",
            f"sha256   {sha256(data)}",
            "```", "",
            FENCE, *lines, FENCE]


def load_runs() -> dict[str, dict[str, str]]:
    if not RUNS.is_file():
        raise BlockError(f"{RUNS} not found; run code/scripts/run_all.sh first")
    with open(RUNS, newline="", encoding="ascii") as f:
        return {row["name"]: row for row in csv.DictReader(f, delimiter="\t")}


def block_run(arg: str) -> list[str]:
    name = arg.strip()
    runs = load_runs()
    if name not in runs:
        raise BlockError(f"no execution record for the program {name!r} in {RUNS}")
    r = runs[name]
    out_path = RUNS.parent / f"{name}.out.txt"
    lines, data = read_listable(out_path)
    if sha256(data) != r["sha256_stdout"]:
        raise BlockError(f"{out_path} does not have the SHA-256 recorded in {RUNS}; run code/scripts/run_all.sh again")
    return [f"Execution record of the program `{name}`:", "",
            "```",
            f"program         {name}",
            f"language        {r['language']}",
            f"command         {r['command']}",
            f"started (UTC)   {r['started_utc']}",
            f"run time        {r['seconds']} s   (limit of the project: {TIME_LIMIT_S} s)",
            f"exit code       {r['exit_code']}   (0 = the program ended without error)",
            f"output lines    {len(lines)}",
            f"output sha256   {r['sha256_stdout']}",
            "```", "",
            f"Complete output of this execution (standard output and error output):", "",
            FENCE, *lines, FENCE]


def block_hash(arg: str) -> list[str]:
    paths: list[Path] = []
    for pattern in arg.split():
        found = sorted(glob.glob(pattern))
        if not found:
            raise BlockError(f"no file matches {pattern!r}")
        paths.extend(Path(p) for p in found)
    rows = []
    for p in paths:
        if not p.is_file():
            raise BlockError(f"file not found: {p}")
        data = p.read_bytes()
        rows.append(f"{p}   ({len(data)} bytes)")
        rows.append(f"    sha256 {sha256(data)}")
    return ["```", *rows, "```"]


def block_tools(arg: str) -> list[str]:
    if arg.strip():
        raise BlockError("GQ:TOOLS takes no argument")
    if not TOOLS.is_file():
        raise BlockError(f"{TOOLS} not found; run code/scripts/run_all.sh first")
    with open(TOOLS, newline="", encoding="ascii") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    out = ["```"]
    for r in rows:
        out.append(f"{r['tool']}")
        out.append(f"    version  {r['version']}")
        out.append(f"    path     {r['path']}")
    out.append("```")
    return out


BLOCKS = {"FILE": block_file, "RUN": block_run, "HASH": block_hash, "TOOLS": block_tools}
MARK = re.compile(r"<!-- GQ:(FILE|RUN|HASH|TOOLS)(.*?)-->")
END = "<!-- GQ:END -->"


def fill(text: str, name: str) -> str:
    """Return the text of a document with the inside of every block rewritten."""
    lines = text.split("\n")
    out: list[str] = []
    i = 0
    while i < len(lines):
        m = MARK.fullmatch(lines[i].strip())
        if not m:
            if lines[i].strip().startswith("<!-- GQ:") and lines[i].strip() != END:
                raise BlockError(f"{name}:{i + 1}: marker not understood: {lines[i].strip()}")
            if lines[i].strip() == END:
                raise BlockError(f"{name}:{i + 1}: GQ:END without a block before it")
            out.append(lines[i])
            i += 1
            continue
        j = i + 1
        while j < len(lines) and lines[j].strip() != END:
            if MARK.fullmatch(lines[j].strip()):
                raise BlockError(f"{name}:{i + 1}: block not closed before the next block at line {j + 1}")
            j += 1
        if j == len(lines):
            raise BlockError(f"{name}:{i + 1}: block not closed by {END}")
        try:
            content = BLOCKS[m.group(1)](m.group(2))
        except BlockError as e:
            raise BlockError(f"{name}:{i + 1}: {e}") from e
        out.append(lines[i].strip())
        out.extend(content)
        out.append(END)
        i = j + 1
    return "\n".join(out)


def main() -> int:
    args = sys.argv[1:]
    check = bool(args) and args[0] == "--check"
    if check:
        args = args[1:]
    if not args:
        print(__doc__)
        return 2
    status = 0
    for a in args:
        path = Path(a)
        old = path.read_text(encoding="utf-8")
        try:
            new = fill(old, path.name)
        except BlockError as e:
            print(f"fill_blocks: {e}", file=sys.stderr)
            status = 1
            continue
        if new != old:
            if check:
                print(f"fill_blocks: NOT up to date: {path}")
                status = 1
            else:
                path.write_text(new, encoding="utf-8")
                print(f"fill_blocks: updated {path}")
    return status


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

## 7. What is not verified by a program, said plainly

1. **The one-loop approximation with a sharp cutoff.** Everything about the potential and the collective modes is
   computed in it. Its results depend on the cutoff; the relation $m_{\rm A}=2m_{\rm ds}$ is exact within it, not beyond it.
2. **From the trace to the Lagrangian of a mode** (Section 5.4 of the document). The program verifies the trace. By
   hand: $\int\frac{d^4k}{(2\pi)^4}\frac{1}{k^2-M^2}=-iI_1$ and $\int\frac{d^4k}{(2\pi)^4}\frac{1}{(k^2-M^2)((k+\mathsf p)^2-M^2)}=iI_2$ (the time component of
   $k$ is turned to the imaginary axis); the first bracket of the trace then gives $\tfrac i2\cdot4\cdot2\cdot(-iI_1)=4I_1$ and the second
   $\tfrac i2\cdot(-4)(\mathsf p^2-m_{\rm mode}^2)\cdot iI_2=2I_2(\mathsf p^2-m_{\rm mode}^2)$ ($m_{\rm mode}$ is the mass of the mode); with $1/G_{\rm P}=8I_1$ the constant terms cancel. A shift of the integration
   variable is used for one of the two terms of the first bracket; with a sharp cutoff this is correct only up to terms
   that vanish when the cutoff is large compared with the momentum $\mathsf p$ of the fluctuation.
3. **The equations of the axial mode in the expanding universe** are the standard ones, quoted; their form in the
   variables of the document was derived by hand. That the three programs agree shows that the three solve the same
   equations correctly, not that the equations are right.
4. **The starting velocity.** While matter dominates, $d\ln\mathsf h/d\mathsf N=-\tfrac32$ and $1/\mathsf h^2\propto e^{3\mathsf N}$. Trying
   $\mathsf y=\mathsf c\,\sin\delta_{\rm A}/\mathsf h^2$ with the angle held fixed in the equation for $\mathsf y$ gives $3\mathsf y=-\tfrac32\mathsf y+\tfrac{3\mathsf v_0}{2F_{\rm A}}\sin\delta_{\rm A}/\mathsf h^2$,
   so $\mathsf c=\mathsf v_0/(3F_{\rm A})$. Here $\mathsf y=F_{\rm A}\,d\vartheta_{\rm A}/d\mathsf N$, $\mathsf N$ is the logarithm of the scale factor, $\mathsf h$ the Hubble rate in
   units of its present value, and $\mathsf v_0$ the height of the potential in units of the critical density.
5. **Radiation and everything else are left out of the expansion histories**: the universe of Section 6 of the document
   contains matter and the axial mode only. The effect was not computed; it is small because the field does not move
   at early times.
6. **The torsion pairing strength.** The relation $G_{\rm pair}=-V_{\rm c}/2$ between a contact potential $V_{\rm c}\,\delta^3(\vec r)$ in the
   spin-zero state and the coupling of the pairing model is derived by hand (the part of the potential with zero total
   momentum of the pair); with $V_{\rm c}=-\tfrac98\kappa_{\rm E}$ from the contact term and check T7 it gives $\tfrac{9}{16}\kappa_{\rm E}$. Slow particles
   are assumed, so the number is an estimate.
7. **The comparison with the observations** uses the central values and the one-standard-deviation errors of an
   abstract, ignores the correlation of the two errors, and compares them with a fit of the assistant's own design.
8. **The published limits** (collisions, production by gravity, phase space, very light bosons, compact objects) are
   reported from abstracts and search summaries. The assistant did not read the papers and did not check whether their
   assumptions hold for the particles of this model.
9. **The gap at cosmic density** is an extrapolation of the pairing model over many orders of magnitude in the density.
10. **The constants** used for the values in ordinary units (Planck mass, solar mass, parsec, conversion factors, the
    temperature of the cosmic microwave background) are standard values typed from the assistant's knowledge; they are
    printed in the source of the Python program.
11. **The round numbers for a small galaxy** ($10^7$ solar masses within 300 parsec) are the assistant's choice, from its
    knowledge; the result depends on them only as the eighth root.

## 8. Corrections and incidents

| date (UTC) | what happened | what was done |
|:--|:--|:--|
| 5 December 2026 | **an error of a factor two by the assistant.** The first version of the computation (commit 7154be2 of the repository; its message states "mass = m_ds, decay constant 0.0688 k_max") took the angle between the two order parameters for the angle of the axial transformation of the spinor. The order parameters turn by twice that angle (check A1 says so, and the assistant did not use it). The first version therefore had the decay constant of the axial angle twice too large, the mass of the axial mode half its true value, and for each expansion history half the true cutoff. Its exact check A7 printed "verified", because it tested only the algebra that follows from the wrong premise: an exact check proves what it is given, not that the premise is right | found on 5 December while the document was being written, when the kinetic term was derived a second way (from the wave-function factor of a scalar field coupled to fermions) and gave a different number. Check A7 was rewritten so that the factor two between the two angles is part of what it computes; check A8 was added, which obtains the mass of the mode from the exact trace of the one-loop integrand without any statement about angles; the Rust program compares the curvature of the full potential with $2m_{\rm ds}$ numerically. All three agree. The three programs and the figures were corrected and all programs run again (commit 337991e). The expansion histories as functions of $F_{\rm A}$ were not affected. No document had used the wrong values; the wrong statement stands in the message of commit 7154be2, which cannot be changed without rewriting the history of the repository |
| 5 December 2026 | with the corrected decay constant, a cutoff at the Planck mass corresponds to $F_{\rm A}=0.1725$, not $0.34$; the list of cases was changed to $0.05$, $0.1$, $0.1725$, $0.34$, $1$ | the case $0.05$ needs a displacement of $10^{-7}$; the search of the Rust program, which came from large displacements, found for one of its four cases a field that had passed the bottom and was swinging back. The search now comes from very small displacements and takes the first solution, and the program requires $0<\vartheta_{\rm A}<\pi$ today |
| 5 December 2026 | for the case $0.05$ the Wolfram program disagreed with the Rust and Python programs by $4\times10^{-5}$ and reported that it did not agree | cause: its error test was absolute ($10^{-13}$) while the angle starts at $10^{-7}$. With a relative test it agrees with the Python program to $4\times10^{-8}$; this showed that the Rust result for that case was itself off by $10^{-6}$, and the Rust program now uses four times as many steps there |
| 5 December 2026 | the mass of the axial mode from the curvature of the potential was first computed with one second difference, whose own error ($7\times10^{-5}$) was larger than the effect to be shown | two second differences with different steps are now combined |
| 5 December 2026 | the Python program first read the Lane-Emden constant and the largest mass of a ball from the output file of another program of the project | it now computes the Lane-Emden function itself; the largest mass and its radius are typed in its source with a comment that says where they come from |
| 5 December 2026 | the converter from Markdown to LaTeX printed the two asterisks of a bold passage literally when the passage contained mathematics | the converter was changed; the document was inspected page by page after the change |
| 5 December 2026 | version 1 of the document quoted, in its Section 4.3, the bound $g_{\rm N}<5.6\times10^{-14}$ for the cutoff $4.5\times10^5$ GeV and named the Python program as its source (Section 5 of this file, version 1). The program did not print that bound: it printed the bounds for $1.4\times10^5$ GeV (a value left over from before the correction of the factor two) and for $4.5\times10^8$ GeV, and the number had been obtained by dividing the latter by 1000 | the program now prints the bound for $4.5\times10^5$ GeV, $5.597\times10^{-14}$; the number of the document is unchanged (version 2). All other numbers of the document were compared with the outputs once more on the same day (the 140 entries of the table of Section 6.2 by a short script, the others by reading): each is a line of an output, or arithmetic on such lines, as Section 5 of this file says for each |
| 5 December 2026 | the registry of symbols of the project (its master provenance, version 3) calls the reduced Planck mass $M_{\rm Pl}$, while the gravity part of the project and this document use $M_{\rm Pl}$ for $G_{\rm Newton}^{-1/2}$ | this document defines both, $M_{\rm Pl}$ and $\bar M_{\rm Pl}$, in its own table of symbols; the registry is to be corrected in its next version |

**The letters of the document (rule 8 of the project), 5 December 2026.** Rule 8 of the project asks that no symbol
stand for two different objects anywhere in the project. To apply it to this document, a program of the project
(`manuscript_symbols.py`, printed below) listed every letter of the mathematics of the document: each Greek letter, each
Latin letter in a special font and each italic Latin letter, with the accents and signs in front of it, its labels, its
subscripts and its superscripts, and, for a letter that stands inside a subscript or a superscript, the symbol that
carries it. The list was read letter by letter against the registry of the symbols of the project, and every letter
that stood for a second thing was changed: the four-momentum of a fluctuation is the sans-serif $\mathsf p$ (it had the letter of the index of the octonion units); the effective potential of the first version of the model is $V(\upsilon)$ as elsewhere in the project; the pressure of the unpaired gas is written with a maximum (it had a step function with the letter of an angle); two abbreviations of the mass formula are $\mathsf A_{\rm op}$, $\mathsf B_{\rm op}$ (they had the letters of a translation and of a vector); Euler's gamma function is $\Gamma_{\rm Euler}$; the squared lengths of the two order parameters are $\vert\vec\Xi\vert^2$, $\vert\vec\Upsilon\vert^2$ (they were written like their second components); a velocity, a density and a generic angle no longer have letters. The same letters were changed in this file. In the figures of the document the angle and the reduced Planck mass now carry their labels. The document says the same in the note of its version 3, in
the section that says how its results were obtained; that note quotes the former letters, which is why some of them
still stand in the list below. No statement and no number of the document changed.

**A fault of the first form of that program, said plainly.** The program was first written, on the same day, for the
manuscript of the project. In that form it listed an italic Latin letter only if no other letter stood directly in front
of it or behind it, and it did not list the letters inside subscripts and superscripts at all, although its description
claimed more. The assistant found this when it applied the program to the earlier documents of the project: a letter
that it had just read in a formula was missing from the list. The program was completed, and all lists were made and
read again; the list below is that of the completed program.

The list of the letters of the document as it now is (the file `reports/symbols/S6_dark_matter_dark_energy.txt`, written by the program):

<!-- GQ:FILE reports/symbols/S6_dark_matter_dark_energy.txt -->
File `reports/symbols/S6_dark_matter_dark_energy.txt`:

```
lines    136
bytes    7707
sha256   eaf0a4bf3d4b4d13343f49998d68fbb28076befecc4de45b07cc673a563f225f
```

~~~~
The letters of the mathematics of the document docs/S6_dark_matter_dark_energy.md
83 letters; 252 forms at the base level, 60 forms inside subscripts and superscripts.
Each entry: the form, and in brackets how often it occurs.
'base': the letter with what stands in front of it and behind it.
'script': the letter stands inside the subscript or superscript shown.

Greek alpha, base: \alpha_{\rm A} [19]   \alpha_{\mathcal Z} [3]   \alpha_{\mathcal Z}^2 [2]
      \delta\alpha_{\rm A} [1]
Greek beta, base: \beta_{\rm A} [14]
Greek Delta, base: \Delta [6]   \Delta_0 [5]   \Delta_0^2 [2]
Greek delta, base: \delta [18]   \delta_{\rm A} [8]
Greek epsilon, base: \epsilon_k [3]
Greek eta, base: \eta^{\mu\nu} [2]
Greek Gamma, base: \mathsf\Gamma [7]   \Gamma_{\rm Euler} [6]
Greek gamma, base: \gamma^{\rm ch} [15]   \gamma^\mu [9]   \gamma [6]   \gamma^0 [4]
      \gamma^\nu [2]   \gamma^1 [1]   \gamma^2 [1]   \gamma^3 [1]   \gamma^j [1]
Greek iota, base: \iota [1]
Greek iota, script: P_\iota [17]   S_\iota [12]   \tau_\iota [10]   \Upsilon^\iota [9]
      \Xi^\iota [7]   n^\iota [5]   \mathcal Y^\iota [4]   \sum_\iota [3]   \mathcal
      Y^{\iota\,\mu\nu} [1]   \sum_{\iota=1} [1]
Greek kappa, base: \kappa_{\rm E} [11]   \kappa_{\rm E}^{-1/2} [1]
Greek mu, base: \mu_{\rm N} [9]   \mu [1]   \mu_{\rm N}^2 [1]   \mu_{\rm c} [1]
Greek mu, script: \gamma^\mu [9]   \partial_\mu [7]   \partial^\mu [6]   \mathcal Y^\pm_\mu
      [5]   \mathcal B_\mu [4]   \mathcal J^\mu [3]   \Theta_{\mu\nu} [2]   \eta^{\mu\nu}
      [2]   \mathcal B_{\mu\nu} [2]   \mathcal J_{{\rm ax}\,\mu} [2]   \mathcal Y^\iota_\mu
      [2]   \mathcal Y^\iota_{\mu\nu} [2]   k_\mu [2]   R_{\mu\nu} [1]   \mathcal B^{\mu\nu}
      [1]   \mathcal Y^1_\mu [1]   \mathcal Y^2_\mu [1]   \mathcal Y^3_\mu [1]   \mathcal
      Y^{\iota\,\mu\nu} [1]   \mathcal Z_\mu [1]   g_{\mu\nu} [1]   k^\mu [1]
Greek nu, base: \nu [1]
Greek nu, script: \Theta_{\mu\nu} [2]   \eta^{\mu\nu} [2]   \gamma^\nu [2]   \mathcal
      B_{\mu\nu} [2]   \mathcal Y^\iota_{\mu\nu} [2]   R_{\mu\nu} [1]   \mathcal B^{\mu\nu}
      [1]   \mathcal Y^{\iota\,\mu\nu} [1]   g_{\mu\nu} [1]
Greek Omega, base: \Omega_{\rm cdm} [7]   \Omega_{\rm mat} [5]   \Omega_{\rm A} [4]
      \Omega_{\rm rad} [3]   \Omega [1]   \Omega_{\rm rad}^{3/4} [1]
Greek phi, base: \delta\phi [5]   \delta\phi^2 [5]   \phi_{\rm i} [3]   \phi [2]   \ddot\phi
      [1]   \dot\phi [1]   \dot\phi^2 [1]   \phi^2 [1]   \phi_{\rm i}^2 [1]
Greek pi, base: \pi [30]   \pi^2 [5]
Greek pi, script: e^{-8\pi^2/g_{\rm I}^2} [2]
Greek Psi, base: \Psi [20]   \bar\Psi [17]   \Psi^\dagger [1]   \hat\Psi_{\rm ds} [1]
Greek rho, base: \rho_{\rm crit} [8]   \rho_{\rm E} [7]   \rho_{\rm A} [3]   \rho_{\rm
      E}^{5/3} [1]   \rho_{\rm mat} [1]
Greek sigma, base: \sigma_j [2]   \sigma_1 [1]   \sigma_2 [1]   \sigma_3 [1]
Greek tau, base: \tau_\iota [10]   \tau_3 [4]   \tau_1 [2]   \tau_2 [2]
Greek Theta, base: \Theta_{\mu\nu} [2]
Greek theta, base: \theta_{\rm i} [9]   \theta [1]
Greek Upsilon, base: \vec\Upsilon [10]   \Upsilon^\iota [9]   \delta\Upsilon^1 [1]
      \delta\Upsilon^2 [1]   \delta\Upsilon^3 [1]
Greek upsilon, base: \upsilon_\star [19]   \upsilon [13]   \upsilon_\star^2 [6]   \upsilon^2
      [5]
Greek vartheta, base: \vartheta_{\rm A} [29]   \dot\vartheta_{\rm A}^2 [2]
      \ddot\vartheta_{\rm A} [1]   \dot\vartheta_{\rm A} [1]
Greek Xi, base: \vec\Xi [11]   \Xi^\iota [7]   \delta\Xi^3 [2]   \delta\Xi^1 [1]
      \delta\Xi^2 [1]
Greek xi, base: \xi_{\mathcal Z} [5]   \xi_{\mathcal Z}^4 [3]   \xi^\mp_k [2]   \xi^+_k [1]
      \xi^-_k [1]
sign hbar, base: \hbar [1]
italic a, base: a_{\rm FL} [10]   \dot a_{\rm FL} [1]   a_{\rm FL}^{-2} [1]   a_{\rm
      FL}^{-3} [1]
italic a, script: w_a [13]
italic C, base: C_{\rm LE} [3]
italic c, base: c_{\rm s}^2 [3]   c [2]   c_{\rm s} [2]
italic d, base: d [23]   d^4 [7]
italic E, base: E^+_k [2]   E^-_k [2]   E^\mp_k [1]
italic e, base: e^{-3\mathsf N} [2]   e^{-8\pi^2/g_{\rm I}^2} [2]   e^{-10^6} [1]
italic F, base: F_{\rm A} [16]
italic f, base: f_{\rm A} [20]   f_{\rm A}^2 [5]
italic G, base: G_{\rm P} [19]   G_{\rm pair} [9]   G_{\rm Newton} [4]   G_{\rm P}^2 [3]
      G_{\rm Newton}^3 [1]   G_{\rm Newton}^{-1/2} [1]
italic g, base: g_{\rm I} [20]   g_{\rm N} [13]   g_{\mu\nu} [1]   g_{\rm I}^2 [1]   g_{\rm
      N}^2 [1]
italic g, script: e^{-8\pi^2/g_{\rm I}^2} [2]
italic H, base: H_0 [18]   H_{\rm FL} [4]   H_0^2 [1]   H_{\rm FL}^2 [1]
italic I, base: I_2 [16]   I_1 [7]   I_1^2 [1]
italic i, base: i [22]
italic J, base: J_{1/4} [3]
italic j, base: j [1]
italic j, script: \sigma_j [2]   \gamma^j [1]
italic k, base: k [19]   k^2 [17]   k_\mu [2]   k^\mu [1]
italic k, script: \int_k [4]   \epsilon_k [3]   E^+_k [2]   E^-_k [2]   \xi^\mp_k [2]
      E^\mp_k [1]   \xi^+_k [1]   \xi^-_k [1]
italic M, base: M_{\rm Pl} [20]   M_\odot [11]   M^2 [10]   M [7]   \bar M_{\rm Pl} [7]
      M_\pm^2 [5]   M_{\rm Pl}^3 [3]   M_{\rm ball} [2]   \bar M_{\rm Pl}^2 [2]   M_\pm [1]
      M_{\max} [1]   M_{\rm Pl}^2 [1]
italic m, base: m_{\rm ds} [45]   m_\star [26]   m_{\rm A} [23]   m_\star^2 [17]   m_{\rm
      ds}^2 [15]   m_{\mathcal Y} [6]   m_{\rm gr} [5]   m_{\rm mode}^2 [5]   m_{\rm A}^2
      [4]   m_{\rm mode} [3]   m [2]   m^8 [1]   m^{-8/3} [1]   m_\star^3 [1]
      m_\star^{3/2} [1]   m_{\rm ds}^4 [1]
italic N, base: N_{\rm eff} [6]
italic n, base: n_{\rm N} [7]   n^\iota [5]   n [3]
italic n, script: 1_n [1]
italic O, base: O [1]
italic P, base: P_\iota [11]   P_{\rm E} [11]   P_\iota^2 [6]   P_{\rm A} [2]
italic p, base: p [1]
italic R, base: R [1]   R_{\mu\nu} [1]   R_{\rm ball} [1]   R_{\rm ball}^3 [1]
italic r, base: r [10]   r^2 [1]   r^3 [1]
italic S, base: S_\iota [9]   S_\iota^2 [3]
italic t, base: t [7]   t^{-3/2} [1]
italic V, base: V [7]   V_2 [7]   V_{\rm A0} [7]   V_{\rm A} [6]   V_{\rm cond} [5]   V_{\rm
      ds} [5]   V_1 [1]   V_{\rm A0}^{1/4} [1]
italic w, base: w_0 [13]   w_a [13]   w_{\rm de} [13]   w_{\rm E} [12]
italic X, base: X [2]
italic x, base: x [2]
italic Y, base: Y [1]
italic z, base: z [2]
mathsf A, base: \mathsf A_{\rm op} [6]   \mathsf A_{\rm op}^2 [1]
mathsf a, base: \mathsf a [1]
mathsf B, base: \mathsf B_{\rm op} [8]
mathsf b, base: \mathsf b [1]
mathsf C, base: \mathsf C [5]
mathsf c, base: \mathsf c [4]
mathsf F, base: \mathsf F [3]   \mathsf F^2 [2]
mathsf h, base: \mathsf h^2 [7]   \mathsf h [6]
mathsf K, base: \mathsf K_{\rm gas} [3]
mathsf k, base: \mathsf k_{\max} [38]   \mathsf k_{\max}^2 [11]   \mathsf k_{\max}^4 [7]
      \mathsf k_{\rm F} [7]   \mathsf k_{\rm F}^2 [3]   \mathsf k_{\max}^6 [2]   \mathsf
      k_{\max}^3 [1]   \mathsf k_{\rm F}^3 [1]
mathsf k, script: \int_0^{\mathsf k_{\max}} [1]
mathsf M, base: \mathsf M_{\rm op} [3]
mathsf N, base: \mathsf N [9]
mathsf N, script: e^{-3\mathsf N} [2]
mathsf p, base: \mathsf p [9]   \mathsf p^2 [7]
mathsf R, base: \mathsf R [5]
mathsf v, base: \mathsf v_0 [10]   \mathsf v [4]
mathsf y, base: \mathsf y [7]   \mathsf y^2 [4]
mathsf Z, base: \mathsf Z [5]
mathcal B, base: \mathcal B_\mu [4]   \mathcal B_{\mu\nu} [2]   \mathcal B [1]   \mathcal
      B^{\mu\nu} [1]
mathcal J, base: \mathcal J^\mu_{\rm ax} [3]   \mathcal J_{{\rm ax}\,\mu} [2]
mathcal L, base: \mathcal L^{(2)} [2]   \mathcal L [1]   \mathcal L_{\rm A} [1]
mathcal Y, base: \mathcal Y^\pm [10]   \mathcal Y^\pm_\mu [5]   \mathcal Y^+ [2]   \mathcal
      Y^\iota_\mu [2]   \mathcal Y^\iota_{\mu\nu} [2]   \mathcal Y^- [1]   \mathcal Y^1_\mu
      [1]   \mathcal Y^2_\mu [1]   \mathcal Y^3_\mu [1]   \mathcal Y^{\iota\,\mu\nu} [1]
mathcal Y, script: m_{\mathcal Y} [6]
mathcal Z, base: \mathcal Z_\mu [1]
mathcal Z, script: \xi_{\mathcal Z} [8]   \alpha_{\mathcal Z} [5]
mathfrak a, base: \mathfrak a [7]
~~~~
<!-- GQ:END -->

The program that makes the list, and the record of its last execution:

<!-- GQ:FILE code/python/manuscript_symbols.py -->
File `code/python/manuscript_symbols.py`:

```
lines    454
bytes    20287
sha256   baae0897778787f11c56e27bbc5b48ec8215ebe6cb8708588e6461415919727f
```

~~~~
#!/usr/bin/env python3
"""
manuscript_symbols.py -- PROJECT gq, rule 8: list every letter of the mathematics of the
manuscript "Toward Quantum Gravity" and of the other documents of the project, with all
its decorations.

WHY
    Rule 8 of the project: no symbol may stand for two different objects.  A person
    cannot find every such place by reading hundreds of pages; but a program can list,
    for each letter, every form in which a document uses it (the letter with its font,
    its accents, its labels and its subscripts and superscripts) and how often.  A
    person then reads that list letter by letter: a letter whose forms belong to two
    different objects is a collision.  The lists made by this program are the evidence
    for the paragraphs "collisions found and removed" of the MASTER provenance.

WHAT IT DOES
    For the manuscript (manuscript/toward_quantum_gravity.tex) and for every Markdown
    document of the list DOCUMENTS below:
    1. it collects the mathematics: the displayed equations and the text between $
       signs.  In the manuscript the comments are removed and the macros of the preamble
       are replaced by their definitions.  In a Markdown document the program listings
       (between fences) and the names of files and programs (between backquotes) are
       left out: they are not mathematics;
    2. it finds EVERY occurrence of
         (a) a Greek letter,
         (b) a Latin letter in a special font (bold, sans-serif, calligraphic, fraktur,
             blackboard), and a word in such a font (kind "word"),
         (c) an italic Latin letter,
         (d) the signs \\hbar and \\nabla (kind "sign"),
       wherever it stands.  Roman words inside the mathematics (\\mathrm{...},
       {\\rm ...}, \\text{...}, \\operatorname{...}) are labels: their letters are not
       counted as letters, but the label stays part of the form of the symbol that
       carries it, so that g_{\\rm I} and g_{\\rm Lord} are two forms;
    3. it records each occurrence in one of two ways (the column "place"):
         base    the letter does not stand inside a subscript or superscript.  Its form
                 is the letter with the accents and signs in front of it (bar, hat,
                 tilde, dot, vec, delta, partial, the font) and the primes, subscripts
                 and superscripts behind it;
         script  the letter stands inside a subscript or a superscript (it is an index,
                 or part of an exponent).  Its form is the symbol that carries that
                 subscript or superscript, together with it;
    4. it writes for each document a table with the columns
           kind, letter, place, form, count
       and the same list as plain text for reading, and prints a summary.

WHAT IT DOES NOT DO
    It does not decide what is a collision; that needs the meaning of each form, which
    only a reader of the text knows.  It does not see the letters inside the figures
    (they were read on the figures themselves), and it does not read the program
    listings (the programs keep their own names, and say so).  The MASTER provenance is
    not surveyed, because it must quote the symbols of the input files, which collide;
    the Markdown form of the manuscript is not surveyed, because it is made by a program
    from the LaTeX form, which is.

VERSIONS
    1 (5 December 2026): the manuscript only.  It listed an italic Latin letter only if
      no other letter stood directly in front of it or behind it and only outside
      subscripts and superscripts, and it wrote every roman label as the sign @.  So
      the w of v^Iw^J was not listed, a Latin letter used as an index was not listed,
      and two labels on one letter could not be told apart.  Its header claimed "every
      single italic Latin letter that is not inside a subscript or superscript", which
      was more than it did.  The gap was found on 5 December 2026, when the same method
      was applied to the earlier documents.
    2 (5 December 2026): every occurrence, as described above; labels kept; the
      Markdown documents as well.

USE
    python3 code/python/manuscript_symbols.py
    (standard library only; run from any folder, after manuscript_make.py)

OUTPUT
    reports/manuscript/symbols_used.tsv, .txt      the manuscript
    reports/symbols/NAME.tsv, .txt                 the document NAME.md
"""
from __future__ import annotations

import collections
import csv
import re
import sys
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TEX = ROOT / "manuscript" / "toward_quantum_gravity.tex"
OUT_MANUSCRIPT = ROOT / "reports" / "manuscript" / "symbols_used"
OUT_DOCUMENTS = ROOT / "reports" / "symbols"

DOCUMENTS = (
    "docs/S1_dark_sector.md",
    "docs/S4_superfluid.md",
    "docs/S5_superfluid_modes.md",
    "docs/S6_dark_matter_dark_energy.md",
    "docs/S7_Lord_gauge_theory.md",
    "docs/S8_gravity.md",
    "docs/S9_pair_bound_state.md",
    "docs/S1_dark_sector_provenance.md",
    "docs/S4_superfluid_provenance.md",
    "docs/S5_superfluid_modes_provenance.md",
    "docs/S6_dark_matter_dark_energy_provenance.md",
    "docs/S7_Lord_gauge_theory_provenance.md",
    "docs/S8_gravity_provenance.md",
    "docs/S9_pair_bound_state_provenance.md",
    "manuscript/toward_quantum_gravity_provenance.md",
    "manuscript/cover_letter.md",
    "manuscript/cover_letter_provenance.md",
    "manuscript/submission_information.md",
    "manuscript/submission_information_provenance.md",
    "TASK_RECORD.md",
    "HANDOFF.md",
    "provenance/deviations/D1_wolfram_kernel.md",
    "provenance/deviations/D2_made_up_value.md",
    "provenance/deviations/D3_pair_channel.md",
    "provenance/deviations/D4_spin_one_pair.md",
    "provenance/timeouts/T1_check_lord_part2.md",
    "provenance/timeouts/T2_check_gravity_metrics.md",
    "provenance/timeouts/HANDOFF_T1_check_lord_part2.md",
    "provenance/timeouts/HANDOFF_T2_check_gravity_metrics.md",
)

GREEK = ("alpha beta gamma delta epsilon varepsilon zeta eta theta vartheta iota kappa lambda mu nu xi pi varpi rho "
         "varrho sigma varsigma tau upsilon phi varphi chi psi omega Gamma Delta Theta Lambda Xi Pi Sigma Upsilon Phi "
         "Psi Omega ell").split()
SIGNS = ("hbar", "nabla")
FONTS = ("mathbf", "mathsf", "mathcal", "mathfrak", "mathbb")
ACCENTS = ("bar", "hat", "tilde", "dot", "ddot", "vec", "widehat", "widetilde", "overline")
BEFORE = ("delta", "partial")
ROMAN = ("mathrm", "text", "operatorname", "textrm", "mbox", "textit", "textbf", "emph")
KINDS = ("Greek", "sign", "italic") + FONTS + ("word",)

TOKEN = re.compile(r"\\[A-Za-z]+|\\.|.", re.S)
PREFIX = re.compile(r"((?:\\(?:" + "|".join(ACCENTS + BEFORE + FONTS) + r")\s*\{?\s*)+)$")
OPENER = re.compile(r"\\(?:" + "|".join(ACCENTS + BEFORE + FONTS) + r")\s*$")
ARGUMENT = re.compile(r"\\(?:" + "|".join(ACCENTS + FONTS + ROMAN + ("sqrt",)) + r")\s*$")
FONT_WORD = re.compile(r"\\(" + "|".join(FONTS) + r")\s*\{([A-Za-z]{2,})\}")

Forms = dict  # (kind, letter, place) -> Counter of forms


def clean(form: str) -> str:
    return re.sub(r"\s+", " ", form).strip()


def decoration(s: str, i: int, match: dict[int, int]) -> str:
    """The primes, subscripts and superscripts that follow position i."""
    out = ""
    while i < len(s):
        if s.startswith("{}", i) and i + 2 < len(s) and s[i + 2] in "_^":
            out += "{}"                        # the empty group that keeps the order of indices, as in e^I{}_mu
            i += 2
            continue
        if s[i] not in "_^'":
            break
        if s[i] == "'":
            out += "'"
            i += 1
            continue
        out += s[i]
        i += 1
        while i < len(s) and s[i] == " ":
            i += 1
        if i < len(s) and s[i] == "{" and i in match:
            out += s[i: match[i] + 1]
            i = match[i] + 1
        elif i < len(s) and s[i] == "\\":
            m = TOKEN.match(s, i)
            out += m.group(0)
            i = m.end()
        elif i < len(s):
            out += s[i]
            i += 1
    return out


def host_start(s: str, op: int, match: dict[int, int]) -> int:
    """Where the symbol begins that carries the subscript or superscript whose sign _ or ^ is at op."""
    j = op
    while j > 0:
        while j > 0 and s[j - 1] == " ":
            j -= 1
        if j == 0:
            break
        c = s[j - 1]
        if c == "'":
            j -= 1
            continue
        if c == "}" and (j - 1) in match:
            o = match[j - 1]
            k = o
            while k > 0 and s[k - 1] == " ":
                k -= 1
            if k > 0 and s[k - 1] in "_^" and not (k > 1 and s[k - 2] == "\\"):
                j = k - 1                      # an earlier subscript or superscript, in braces
                continue
            if s[o:j].replace(" ", "") == "{}":
                j = o                          # an empty group, as in e^I{}_mu
                continue
            j = o
            m = ARGUMENT.search(s[:j])         # the command whose argument this group is, with its accents
            if m:
                j = m.start()
                m = PREFIX.search(s[:j])
                if m:
                    j = m.start()
            break
        m = re.search(r"\\[A-Za-z]+$", s[:j])
        t0 = m.start() if m else j - 1
        k = t0
        while k > 0 and s[k - 1] == " ":
            k -= 1
        if k > 0 and s[k - 1] in "_^" and not (k > 1 and s[k - 2] == "\\"):
            j = k - 1                          # an earlier subscript or superscript, one sign long
            continue
        j = t0
        m = PREFIX.search(s[:j])
        if m:
            j = m.start()
        break
    return j


def survey_piece(s: str, forms: Forms) -> None:
    """Record every letter of one piece of mathematics."""
    n = len(s)
    toks = [(m.start(), m.group(0)) for m in TOKEN.finditer(s)]
    # the braces
    match: dict[int, int] = {}
    stack: list[int] = []
    for p, t in toks:
        if t == "{":
            stack.append(p)
        elif t == "}" and stack:
            o = stack.pop()
            match[o] = p
            match[p] = o
    # roman words: labels, not symbols
    roman = [False] * n
    stack = []
    for idx, (p, t) in enumerate(toks):
        if t == "{":
            stack.append(p)
        elif t == "}" and stack:
            stack.pop()
        elif t == "\\rm":
            end = match.get(stack[-1], n) if stack else n
            for x in range(p, end):
                roman[x] = True
        elif t[0] == "\\" and t[1:] in ROMAN:
            k = idx + 1
            while k < len(toks) and toks[k][1].isspace():
                k += 1
            if k < len(toks):
                q, u = toks[k]
                end = match[q] + 1 if (u == "{" and q in match) else q + len(u)
                for x in range(p, end):
                    roman[x] = True
    # words in a special font, such as \mathsf{Sing}
    words = []
    for m in FONT_WORD.finditer(s):
        if not roman[m.start()]:
            words.append(m)
            for x in range(m.start(), m.end()):
                roman[x] = True
    # the subscripts and superscripts: script[x] is the place of the sign _ or ^ whose argument contains x
    args: dict[int, tuple[int, int]] = {}
    for idx, (p, t) in enumerate(toks):
        if t not in ("_", "^") or roman[p]:
            continue
        k = idx + 1
        while k < len(toks) and toks[k][1].isspace():
            k += 1
        if k == len(toks):
            continue
        q, u = toks[k]
        if u == "{" and q in match:
            end = match[q] + 1
        elif u[0] == "\\" and u[1:] in FONTS + ACCENTS + ROMAN:
            k2 = k + 1
            while k2 < len(toks) and toks[k2][1].isspace():
                k2 += 1
            if k2 < len(toks):
                q2, u2 = toks[k2]
                end = match[q2] + 1 if (u2 == "{" and q2 in match) else q2 + len(u2)
            else:
                end = q + len(u)
        else:
            end = q + len(u)
        args[p] = (q, end)
    script = [-1] * n
    for op, (a, b) in sorted(args.items(), key=lambda kv: kv[1][0] - kv[1][1]):   # the longest first
        for x in range(a, b):
            script[x] = op
    # the occurrences
    found = [(m.start(), m.end(), "word", m.group(2)) for m in words]
    for p, t in toks:
        if roman[p]:
            continue
        if t[0] == "\\" and len(t) > 1 and t[1].isalpha():
            if t[1:] in GREEK:
                found.append((p, p + len(t), "Greek", t[1:]))
            elif t[1:] in SIGNS:
                found.append((p, p + len(t), "sign", t[1:]))
        elif len(t) == 1 and t.isascii() and t.isalpha():
            found.append((p, p + 1, "italic", t))
    for start, end, kind, letter in found:
        if kind == "word":
            prefix, symbol = "", clean(s[start:end])
        else:
            m = PREFIX.search(s[:start])
            prefix, symbol = (clean(m.group(1)) if m else ""), s[start:end]
            if kind == "italic":
                for font in FONTS:
                    if "\\" + font in prefix:
                        kind = font
                        break
        op = script[start]
        if op >= 0:
            form = clean(s[host_start(s, op, match): args[op][1]])
            forms[(kind, letter, "script")][form] += 1
            continue
        e, closing = end, ""
        while e < n and s[e] == "}" and e in match and OPENER.search(s[:match[e]]):
            e += 1
            closing += "}"
        gap = " " if (prefix and prefix[-1].isalpha() and symbol[0].isalpha()) else ""
        forms[(kind, letter, "base")][clean(prefix + gap + symbol + closing + decoration(s, e, match))] += 1


def manuscript_pieces() -> list[str]:
    """The mathematics of the manuscript, piece by piece."""
    tex = "\n".join(l for l in TEX.read_text(encoding="utf-8").split("\n") if not l.lstrip().startswith("%"))
    tex = re.sub(r"(?<!\\)%.*", "", tex)
    preamble, body = tex.split("\\begin{document}")
    macros = dict(re.findall(r"\\newcommand\{\\([A-Za-z]+)\}\{(.*)\}\s*$", preamble, flags=re.M))
    pattern = re.compile(r"\\(" + "|".join(sorted(macros, key=len, reverse=True)) + r")(?![A-Za-z])")
    for _ in range(8):
        body = pattern.sub(lambda m: macros[m.group(1)], body)
    display = r"\\begin\{(equation\*?|align\*?|eqnarray\*?)\}(.*?)\\end\{\1\}"
    pieces = [m.group(2) for m in re.finditer(display, body, flags=re.S)]
    rest = re.sub(display, " ", body, flags=re.S).replace("\\$", " ")
    pieces += rest.split("$")[1::2]
    return [tidy(p) for p in pieces]


def markdown_pieces(path: Path) -> tuple[list[str], int]:
    """The mathematics of a Markdown document, piece by piece, and the number of blocks with an odd number of $."""
    # The fences are read by the rules of the converter md2tex.py: a listing opens with a line of four or
    # more tildes and closes with the same line; a code block opens and closes with a line that begins
    # with three backquotes.  Comment lines (the markers of the filled blocks) are left out.
    keep, listing, code = [], None, False
    for line in path.read_text(encoding="utf-8").split("\n"):
        st = line.strip()
        if listing is not None:
            if st == listing:
                listing = None
            continue
        if code:
            if st.startswith("```"):
                code = False
            continue
        if re.fullmatch(r"~~~~+", st):
            listing = st
            continue
        if st.startswith("```"):
            code = True
            continue
        if re.fullmatch(r"<!--.*-->", st):
            continue
        keep.append(line)
    text = re.sub(r"`[^`\n]*`", " ", "\n".join(keep)).replace("\\$", " ")
    pieces, odd = [], 0
    for block in re.split(r"\n\s*\n", text):
        pieces += [m.group(1) for m in re.finditer(r"\$\$(.*?)\$\$", block, flags=re.S)]
        rest = re.sub(r"\$\$.*?\$\$", " ", block, flags=re.S)
        if rest.count("$") % 2:
            odd += 1
            continue
        pieces += rest.split("$")[1::2]
    return [tidy(p) for p in pieces], odd


def tidy(piece: str) -> str:
    """Remove what is not mathematics from a piece: labels of equations, names of environments, lengths."""
    piece = re.sub(r"\\(?:label|tag|ref|eqref|cite)\{[^}]*\}", " ", piece)
    piece = re.sub(r"\\begin\{array\}\{[^}]*\}", " ", piece)
    piece = re.sub(r"\\(?:begin|end)\{[a-z*]*\}", " ", piece)
    piece = re.sub(r"\\[hv]space\*?\{[^}]*\}", " ", piece)
    piece = re.sub(r"\\\\\[[^\]]*\]", r"\\\\ ", piece)          # the length in a line break such as \\[2pt]
    return re.sub(r"\s+", " ", piece)


def write(forms: Forms, out: Path, title: str) -> tuple[int, int, int]:
    """Write the table and the list for reading; return the numbers of letters, base forms and script forms."""
    out.parent.mkdir(parents=True, exist_ok=True)
    keys = sorted(forms, key=lambda k: (KINDS.index(k[0]), k[1].lower(), k[1], k[2]))
    base = script = 0
    with out.with_suffix(".tsv").open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, delimiter="\t", lineterminator="\n")
        w.writerow(["kind", "letter", "place", "form", "count"])
        for key in keys:
            for form, count in sorted(forms[key].items(), key=lambda kv: (-kv[1], kv[0])):
                w.writerow(list(key) + [form, count])
                base += key[2] == "base"
                script += key[2] == "script"
    letters = len({k[:2] for k in keys})
    lines = [title,
             f"{letters} letters; {base} forms at the base level, {script} forms inside subscripts and superscripts.",
             "Each entry: the form, and in brackets how often it occurs.",
             "'base': the letter with what stands in front of it and behind it.",
             "'script': the letter stands inside the subscript or superscript shown.", ""]
    for key in keys:
        entries = "   ".join(f"{form} [{count}]"
                             for form, count in sorted(forms[key].items(), key=lambda kv: (-kv[1], kv[0])))
        head = f"{key[0]} {key[1]}, {key[2]}: "
        lines += textwrap.wrap(head + entries, width=92, subsequent_indent="      ",          # 92: the width of a listing page
                               break_long_words=False, break_on_hyphens=False)
    out.with_suffix(".txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return letters, base, script


def main() -> int:
    if not TEX.exists():
        print(f"manuscript_symbols: {TEX.relative_to(ROOT)} does not exist; run manuscript_make.py first", file=sys.stderr)
        return 1
    forms: Forms = collections.defaultdict(collections.Counter)
    for piece in manuscript_pieces():
        survey_piece(piece, forms)
    letters, base, script = write(forms, OUT_MANUSCRIPT, "The letters of the mathematics of the manuscript \"Toward Quantum Gravity\"")
    print(f"manuscript_symbols: version 2: every letter, also next to another letter and inside subscripts and superscripts")
    print(f"manuscript_symbols: {'manuscript/toward_quantum_gravity.tex':52s} {letters:4d} letters "
          f"{base:5d} base forms {script:5d} script forms")
    status = 0
    for name in DOCUMENTS:
        path = ROOT / name
        if not path.exists():
            print(f"manuscript_symbols: {name} does not exist", file=sys.stderr)
            status = 1
            continue
        forms = collections.defaultdict(collections.Counter)
        pieces, odd = markdown_pieces(path)
        for piece in pieces:
            survey_piece(piece, forms)
        letters, base, script = write(forms, OUT_DOCUMENTS / path.stem, f"The letters of the mathematics of the document {name}")
        print(f"manuscript_symbols: {name:52s} {letters:4d} letters {base:5d} base forms {script:5d} script forms"
              + (f"   WARNING: {odd} blocks with an odd number of $ signs were left out" if odd else ""))
        if odd:
            status = 1
    print(f"manuscript_symbols: tables and lists: {OUT_MANUSCRIPT.relative_to(ROOT)}.tsv, .txt and "
          f"{OUT_DOCUMENTS.relative_to(ROOT)}/NAME.tsv, .txt")
    return status


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN manuscript_symbols_python -->
Execution record of the program `manuscript_symbols_python`:

```
program         manuscript_symbols_python
language        Python
command         timeout -k 10 360 python3 code/python/manuscript_symbols.py
started (UTC)   2026-12-05T13:52:06Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    32
output sha256   7d7ee563c6c61c16ca3b80f23e7c58f03f3545dea0f659f46e830ecf2e41580a
```

Complete output of this execution (standard output and error output):

~~~~
manuscript_symbols: version 2: every letter, also next to another letter and inside subscripts and superscripts
manuscript_symbols: manuscript/toward_quantum_gravity.tex                 138 letters   673 base forms   401 script forms
manuscript_symbols: docs/S1_dark_sector.md                                 66 letters   183 base forms    77 script forms
manuscript_symbols: docs/S4_superfluid.md                                  50 letters   133 base forms    38 script forms
manuscript_symbols: docs/S5_superfluid_modes.md                            53 letters   129 base forms    31 script forms
manuscript_symbols: docs/S6_dark_matter_dark_energy.md                     83 letters   252 base forms    60 script forms
manuscript_symbols: docs/S7_Lord_gauge_theory.md                           75 letters   420 base forms   544 script forms
manuscript_symbols: docs/S8_gravity.md                                     89 letters   393 base forms   329 script forms
manuscript_symbols: docs/S9_pair_bound_state.md                            50 letters   123 base forms    46 script forms
manuscript_symbols: docs/S1_dark_sector_provenance.md                      40 letters    82 base forms    17 script forms
manuscript_symbols: docs/S4_superfluid_provenance.md                       26 letters    65 base forms    16 script forms
manuscript_symbols: docs/S5_superfluid_modes_provenance.md                 51 letters   125 base forms    26 script forms
manuscript_symbols: docs/S6_dark_matter_dark_energy_provenance.md          57 letters   103 base forms    11 script forms
manuscript_symbols: docs/S7_Lord_gauge_theory_provenance.md                39 letters    93 base forms    73 script forms
manuscript_symbols: docs/S8_gravity_provenance.md                          64 letters   106 base forms    46 script forms
manuscript_symbols: docs/S9_pair_bound_state_provenance.md                 28 letters    46 base forms     4 script forms
manuscript_symbols: manuscript/toward_quantum_gravity_provenance.md        16 letters    27 base forms     1 script forms
manuscript_symbols: manuscript/cover_letter.md                              0 letters     0 base forms     0 script forms
manuscript_symbols: manuscript/cover_letter_provenance.md                   0 letters     0 base forms     0 script forms
manuscript_symbols: manuscript/submission_information.md                    1 letters     1 base forms     0 script forms
manuscript_symbols: manuscript/submission_information_provenance.md         1 letters     1 base forms     0 script forms
manuscript_symbols: TASK_RECORD.md                                         63 letters   117 base forms    41 script forms
manuscript_symbols: HANDOFF.md                                             92 letters   242 base forms   134 script forms
manuscript_symbols: provenance/deviations/D1_wolfram_kernel.md              0 letters     0 base forms     0 script forms
manuscript_symbols: provenance/deviations/D2_made_up_value.md              10 letters    13 base forms     2 script forms
manuscript_symbols: provenance/deviations/D3_pair_channel.md               29 letters    54 base forms    12 script forms
manuscript_symbols: provenance/deviations/D4_spin_one_pair.md              21 letters    35 base forms     7 script forms
manuscript_symbols: provenance/timeouts/T1_check_lord_part2.md             10 letters    10 base forms     7 script forms
manuscript_symbols: provenance/timeouts/T2_check_gravity_metrics.md         1 letters     1 base forms     0 script forms
manuscript_symbols: provenance/timeouts/HANDOFF_T1_check_lord_part2.md      4 letters     6 base forms     2 script forms
manuscript_symbols: provenance/timeouts/HANDOFF_T2_check_gravity_metrics.md    1 letters     1 base forms     0 script forms
manuscript_symbols: tables and lists: reports/manuscript/symbols_used.tsv, .txt and reports/symbols/NAME.tsv, .txt
~~~~
<!-- GQ:END -->

## 9. How the document meets the rules of the project

| rule (in brief) | how it is met, or where it is not |
|:--|:--|
| 0: the Wolfram applications of the folder `/Applications`; this computer; no stage longer than 360 seconds | every Wolfram program was started by the script that names the two applications; the longest program of this document (the Rust program `darkenergy`) takes about 42 seconds |
| 1: written for first-year Ph.D. students; a provenance file | every term is defined in Section 1 of the document; every derivation is given in steps; this file is the provenance |
| 2: nothing invented; no shortcut | every number is the output of a program printed here; what is quoted, estimated or extrapolated is said at the place and listed in Section 7 of this file and Section 11 of the document; the assistant's own error is recorded in Section 8 |
| 3: Markdown, LaTeX and PDF versions | the document and this file each exist as `.md`, `.tex` and `.pdf` |
| 4 and 10: complete in itself, no reference to other files | the document defines every symbol it uses, restates the model, prints every program it relies on, and mentions no other document |
| 5: pushed at once | committed and pushed to the repository of the project when made |
| 8: unique symbols | the new symbols do not collide with any other of the project: $\Xi^\iota$ for the scalar order parameter (the letter $\Sigma$ is kept for the generators of the Lorentz group); $m_{\rm mode}$ for the mass of a collective mode (the letter $\mu$ is an index); $\mathsf K_{\rm gas}$ and $C_{\rm LE}$ for two constants of a cold gas (the letter $K$ is an index, and $C$ with a decoration is the charge-conjugation matrix); $\alpha_{\rm A}$, $\beta_{\rm A}$, $\vartheta_{\rm A}$ for the three angles; $\mathfrak a$ for the axial mode; $\mathsf N$ for the logarithm of the scale factor; $\mathsf h$, $\mathsf y$, $\mathsf v_0$; $\bar M_{\rm Pl}$ for the reduced Planck mass. The letter $\Omega$ with a roman subscript is a density in units of the critical density; the spinor connection of the project, which is also written with $\Omega$, does not occur in the document. On 5 December 2026 every letter of the document was listed by a program and read against the registry; the letters that stood for a second thing were changed (Section 8 of this file, last part) |
| 9: commented source code, instructions, execution, figures | seven programs in three languages (Rust first, as the rules prefer; Python; Wolfram), all executed; four figures, each made by a program: the potential of the angle, the equation of state against redshift, the plane of $w_0$ and $w_a$ with the observations, the required starting angle against the cutoff. The preference of the author for the SUNDIALS solvers over Runge-Kutta methods is met (IDA in the Wolfram program, the backward differentiation formula and the trapezoidal rule in the others) |
| item [3]: change the potential if no viable identification exists | done: version 2; the reading of the condition is stated in Section 2 of this file |
