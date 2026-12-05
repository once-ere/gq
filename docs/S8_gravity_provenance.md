# Provenance of the document "The dark spinor in a gravitational field: covariant derivative, field equation, energy-momentum tensor, Einstein's equations, the expanding universe, a static ball, and torsion"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 3

## 0. What this file is

This is the provenance file of one document of PROJECT gq: the document with the title above, whose three versions are
the files `docs/S8_gravity.md`, `docs/S8_gravity.tex` and `docs/S8_gravity.pdf`. A *provenance file* is the record of how a
document came to be: who wrote it, when, from which inputs and with which tools; where each of its statements comes from
(a program, a derivation by hand, or the published literature); the complete source code of every program, the command
that runs it, and the complete output of its execution; and what went wrong on the way and how it was corrected. This
file is complete in itself: every symbol it uses is defined in Section 4, and every program and output it speaks of is
printed in Section 6.

## 1. The document

| item | value |
|:--|:--|
| title | The dark spinor in a gravitational field: covariant derivative, field equation, energy-momentum tensor, Einstein's equations, the expanding universe, a static ball, and torsion |
| what it answers | item [7], parts (v) and (vi), of the task of PROJECT gq (Section 2 of this file states them) |
| version described here | version 3, of 5 December 2026 (version 1 of the same day read the placeholder XXX of the task as the compact gauge group; version 3 changed letters and repaired two faults of the printed form; see Section 8 of this file) |
| author of the task and of its rules | Patrick Lee Nash, Ph.D. |
| writer of the text and of the programs | the assistant of PROJECT gq, an artificial-intelligence model (Claude, made by Anthropic), working on the author's computer at his request |
| how the three versions are made | the Markdown file is written by hand; the LaTeX file is made from it by the program `md2tex.py` of the project; the PDF file is made from the LaTeX file by pdfLaTeX, run by `latexmk` |

The files of the document and the tables written by its programs, as they were when this provenance was made (SHA-256 is
a fingerprint of the content of a file: two files with the same SHA-256 have the same content). The PDF file of the
document and the files of its three figures (`figures/fig_flrw_superfluid`, `fig_mass_radius`, `fig_ball_profile`, each as
`.pdf` and `.png`) are not in the list, because each carries the date and time at which it was made and so changes its
fingerprint each time it is made again, although its content stays the same.

<!-- GQ:HASH docs/S8_gravity.md docs/S8_gravity.tex reports/gravity/flrw_wolfram.tsv reports/gravity/coupling_wolfram.tsv reports/gravity/metrics_wolfram.tsv reports/gravity/torsion_wolfram.tsv reports/gravity/results_rust.tsv reports/gravity/results_python.tsv reports/gravity/results_wolfram.tsv reports/gravity/eos_table_rust.tsv reports/gravity/flrw_superfluid_rust.tsv reports/gravity/tov_sequence_rust.tsv reports/gravity/tov_profile_rust.tsv -->
```
docs/S8_gravity.md   (229596 bytes)
    sha256 6f992928249961c895c9158e9bc556637836fe04acfc94493059535bb40a17da
docs/S8_gravity.tex   (240219 bytes)
    sha256 19ef02d7e061a5d6e8e5152fd59b74fd839dbc8150cf0fbaeede04b738c7934a
reports/gravity/flrw_wolfram.tsv   (537 bytes)
    sha256 6abe91ebf861b1433ec730073219adc90b1f78637dd25609ebfb5afe84c60c64
reports/gravity/coupling_wolfram.tsv   (1725 bytes)
    sha256 b6a702a8df28484d6f629525efa2f119327ba7a384bdbd88d535e6da1d6ecb06
reports/gravity/metrics_wolfram.tsv   (1447 bytes)
    sha256 a0554f45e023f521d03c66fb7338970ea8d691d4f01f983fb18c6795475667d4
reports/gravity/torsion_wolfram.tsv   (1879 bytes)
    sha256 34f9c0c793753ef4f297771a4a57e906f3f60c364ac5da710c33ac3d3aef647b
reports/gravity/results_rust.tsv   (5475 bytes)
    sha256 d3efb0b251388a7142ef6ad9dc677aa683181d71871c51a2b84489092eb7e6f4
reports/gravity/results_python.tsv   (3846 bytes)
    sha256 cfee2988b3722e1e22e9fd1ca1f01ba5e57fbae5d07f74f4da17be78df3a5eae
reports/gravity/results_wolfram.tsv   (3479 bytes)
    sha256 e4c3999c9a5c5381bed2de8ed48462a3e946fdf18363e44dd79132abce06d90d
reports/gravity/eos_table_rust.tsv   (7261 bytes)
    sha256 a78ad94a51f75a446ec1d6f72ab77b7bcc8cd8f852d3542902a03e2f5fe59011
reports/gravity/flrw_superfluid_rust.tsv   (5805 bytes)
    sha256 7119b561b4add5a18ab70b2db1027bc2f133d0a3b3f356973c48025c9948ac02
reports/gravity/tov_sequence_rust.tsv   (4943 bytes)
    sha256 7e6583d5ae40ed15c747fdf1afa74a03e8f50716d01afb2a0462036ee661dd6a
reports/gravity/tov_profile_rust.tsv   (8902 bytes)
    sha256 96de7e9e833573792516e2ff26b900ea3714bb66d08feab4933faae5a8c98e09
```
<!-- GQ:END -->

The command that makes the `.tex` and the `.pdf` from the `.md` (given from the top folder of the repository):

```
code/scripts/build_doc.sh docs/S8_gravity.md
```

It first makes the listings and outputs printed inside the document identical to the files of the repository (program
`fill_blocks.py`), then converts the Markdown to LaTeX (program `md2tex.py`), then runs `latexmk -pdf` with a time limit of
360 seconds, and reports errors, undefined references and lines that are too wide.

## 2. What was asked (the parts of the task that the document answers)

In the words of this file, not of the task. **(v) The coupling.** Give the full covariant derivative of the dark spinor,
with Lord's connection for ${\rm SL}(2,\mathbb C)$ and the gauge fields of the compact group; show its covariance; give the field
equation of the dark spinor in a curved space-time, the square of its Dirac operator, the energy-momentum tensor of the
dark spinor and of its condensate, and Einstein's equations with them as the source; work out at least the spatially
flat Friedmann-Lemaitre-Robertson-Walker universe and one static example. **(vi) Analysis.** Say what the coupling
predicts; discuss the role of torsion; say whether gravity itself can contribute to the pairing; say what is classical
and what is quantum.

**The meaning of XXX.** The task asks for the covariant derivative with Lord's connection and "the gauge fields of
XXX". Its author has defined XXX (message of 5 December 2026): the whole gauge group is ${\rm SL}(2,\mathbb C)$ combined, as a
semidirect product, with XXX; XXX is not the compact gauge group. For the gauge group of the project,
$[{\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}]\times{\rm ISL}(2,\mathbb C)$, this makes XXX the group of the translations together with the compact group (check
C7), and its gauge fields are the translation field $\mathfrak b^I{}_\mu$ and the fields of dark isospin and of dark fermion number.

**Readings that remain.** (i) In the gauge group of the project ${\rm SL}(2,\mathbb C)$ is not a normal subgroup, so "the gauge
group divided by ${\rm SL}(2,\mathbb C)$" is read as the set of cosets, each of which contains exactly one element of XXX. (ii) The
task refers to a part of an earlier text for the role of torsion, which is not among the files of the project; the
document gives its own analysis. The author was asked on 4 December 2026 and answered on 5 December 2026 that the
project should use its own choices for the questions other than XXX.

## 3. Inputs

| input | what it was used for |
|:--|:--|
| the task of PROJECT gq, a message of the author of 4 December 2026 | what is asked; the rules |
| the results of the project on the dark sector in flat space-time: the dark spinor and its gauge group; the first breaking with the benchmark values $m_\star=0.428345287865$, $\upsilon_\star=0.425417072572$ (units of the cutoff), computed by three agreeing programs; the superfluid with the benchmark gap $0.0943713398$ at the chemical potential $0.6$ and pairing coupling $12$, computed by three agreeing programs | the matter that is coupled to gravity; the document restates what it uses in its Section 1 |
| the result of the project's check of E. A. Lord's paper "General relativity from gauge invariance" (Proc. Camb. Phil. Soc. 69, 423 (1971)): his definitions (4.13) and (4.15), and the finding that his printed equations (4.31) and (4.48) differ from what follows from his definitions | Section 2.4 and the remarks in Sections 2.4 and 2.7 of the document; the document checks the statements again with its own programs (checks C0, C2, C4) |

No file was read for this document other than the files of the project named in Section 6. The works that the document
lists under "References" were **not opened** during this work; what the document says about them comes from the
assistant's knowledge of the literature and is marked as such in Section 7 of this file.

## 4. Symbols used in this file

Units: $c=\hbar=1$; in the numerical parts, masses and momenta in units of the momentum cutoff $\mathsf k_{\max}$.

| symbol | meaning |
|:--|:--|
| $\Psi$ | the dark spinor: a quantized fermion field with eight anticommuting components (a four-component Dirac spinor that is a doublet of dark isospin, with the members $(+)$ and $(-)$) |
| $\gamma^I$, $\gamma^{\rm ch}$ | the Dirac matrices in the chiral basis with a frame index $I=0,1,2,3$, $\{\gamma^I,\gamma^J\}=2\eta^{IJ}$, $\eta={\rm diag}(1,-1,-1,-1)$; the chirality matrix $i\gamma^0\gamma^1\gamma^2\gamma^3$ |
| $\mathfrak e^I{}_\mu$ | the tetrad: $g_{\mu\nu}=\eta_{IJ}\mathfrak e^I{}_\mu\mathfrak e^J{}_\nu$ is the metric of space-time |
| $\omega^I{}_{J\mu}$, $\Omega_\mu$ | the spin connection; the spinor connection $\tfrac14\omega_{IJ\mu}\gamma^I\gamma^J$ |
| $\mathcal D_\mu$ | the full covariant derivative of the dark spinor: $\partial_\mu+\Omega_\mu$ plus the gauge fields of dark isospin and dark fermion number |
| $R^I{}_{J\mu\nu}$, $R$ | the curvature of the spin connection; the scalar curvature |
| $\kappa_{\rm E}$, $G_{\rm Newton}$, $M_{\rm Pl}$ | $\kappa_{\rm E}=8\pi G_{\rm Newton}$; Newton's constant; the Planck mass $G_{\rm Newton}^{-1/2}$ |
| $\rho_{\rm E}$, $P_{\rm E}$, $w_{\rm E}$ | energy density and pressure of a fluid; their ratio $P_{\rm E}/\rho_{\rm E}$ |
| $a_{\rm FL}$, $H_{\rm FL}$ | the scale factor of the expanding universe and the Hubble rate |
| $\mu_{\rm N}$, $n_{\rm N}$, $\Delta_0$ | the chemical potential and the density of dark fermion number; the gap of the superfluid |
| $m_\star$ | the mass of the two members of the dark spinor after the first symmetry breaking |
| $M_{\rm ball}$, $R_{\rm ball}$, $\mu_{\rm c}$ | mass, radius and central chemical potential of a static ball of the superfluid |
| $\mathfrak K_{IJK}$, $\mathcal J^I_{\rm ax}$ | the contortion (the part of the spin connection that is not determined by the tetrad); the axial current $\bar\Psi\gamma^I\gamma^{\rm ch}\Psi$ |
| $\mathfrak b^I{}_\mu$, $\mathcal X^I$ | the gauge field of the translations and the Cartan field; the tetrad is $\partial_\mu\mathcal X^I+\omega^I{}_{J\mu}\mathcal X^J+\mathfrak b^I{}_\mu$ |
| G1 to G6, C0 to C8, M1A to M6, T0a to T7 | names of the checks made by the four Wolfram programs of Sections 6.2 to 6.5 |

## 5. Every statement of the document and the evidence for it

| statement of the document | section | evidence |
|:--|:--|:--|
| the spinor connection $\Omega_\mu=\tfrac14\omega_{IJ\mu}\gamma^I\gamma^J$ makes the Dirac matrices covariantly constant | 2.3 | proof in the text; check C1 (exact, arbitrary spin connection); check G2 in the expanding universe |
| the transformation law of $\Omega_\mu$ | 2.3 | check C2 (exact, with an exact element of the spinor group) |
| the identification with Lord's connection | 2.4 | check C0 |
| the covariant derivative with a coordinate index is covariant under the three local groups at once | 2.5 | proof in the text; check C3 (exact, random fields) |
| the gauge group is ${\rm SL}(2,\mathbb C)$ combined, as a semidirect product, with the group XXX of the task, and XXX is the translations together with the compact group | 2.6 | check C7 (exact group elements as $9\times9$ matrices: product law, normal subgroup, unique factorization, action of the Lorentz group, ${\rm SL}(2,\mathbb C)$ not normal) |
| the full covariant derivative with all gauge fields, $\mathcal D_I=\mathfrak e_I{}^\mu\mathcal D_\mu$: unchanged by local translations, covariant under the local Lorentz and compact groups; the Dirac operator is covariant | 2.6 | check C8 (exact, random fields, with the tetrad built from the Cartan field, the spin connection and the translation field) |
| the tetrad as gauge field of the translations: its three properties | 2.6 | check C6 |
| the commutator of two covariant derivatives, with the coefficient $\tfrac14$ of the curvature | 2.7 | check C4 (arbitrary spin connection); check G5 in the expanding universe |
| the field equation in a curved space-time | 3 | derived by hand in the text; its form in the expanding universe: check G4; in the static metric: check M5. The general derivation was not checked by a program |
| $\gamma^0\Omega_\mu^\dagger\gamma^0=-\Omega_\mu$ | 3 | check T2a |
| the square of the Dirac operator, with $-R/4$ | 4 | derivation in the text from check C4 and the identity of check C5; verified directly for arbitrary spinor fields in the two space-times (checks M2A, M2B) |
| the formula for the energy-momentum tensor of the dark spinor | 5.1 | **quoted** (the standard symmetric tensor of a Dirac field); verified for a homogeneous field in the expanding universe: checks M4, M4b |
| the perfect-fluid form for the condensate | 5.2 | derived in the text from the Lagrangian of the phase, which is **taken from the literature** |
| the vacuum-energy changes $-5.83\times10^{-4}$ and $-1.15\times10^{-4}$ | 5.3 | results of the project for the first breaking and for the condensation (each by three agreeing programs) |
| the signs of the action and of Einstein's equations | 6 | checks T0a, T0b, M1A, M3 |
| the spin connection, $\Omega_\mu$ and the Dirac operator of the expanding universe; the Friedmann equations | 7.1 | checks G1 to G4, M3 |
| the homogeneous classical dark spinor: $\rho_{\rm E}$, $P_{\rm E}$, conservation | 7.2 | checks M4, M4b |
| the formulas of the equation of state | 7.3 | the model of the superfluid of the project (an assumption of the model: a reduced pairing interaction, zero temperature) |
| the table of the expansion history | 7.3 | the Rust program (every entry); the Python and Wolfram programs recompute the scale factor, $w_{\rm E}$ and three time intervals and agree to between $10^{-13}$ and $3\times10^{-7}$ |
| the late-time ratio $0.9987$ | 7.3 | the Rust program |
| the Dirac operator of the static metric | 8.1 | check M5 |
| the equations of hydrostatic equilibrium | 8.1 | check M6 |
| the constancy of $\mu_{\rm N}e^{\Phi_{\rm gr}}$ | 8.1 | two lines of algebra in the text, from the third equation of equilibrium and the thermodynamic identities |
| the table of balls, the largest masses, the effect of the pairing | 8.2 | the Rust program; radius and mass for three central values and the largest mass recomputed by the Python program (agreement better than $2\times10^{-9}$) and by the Wolfram program with the IDA solver (better than $2\times10^{-8}$) |
| the values in solar masses, kilometres and seconds | 7.3, 8.2 | the Python program, from the constants printed in its source |
| instability of the falling branch | 8.2 | **quoted** (the standard criterion); not analysed |
| the dilute limit and the comparison with the value of Oppenheimer and Volkoff | 8.3 | the Rust program; the Lane-Emden constants are computed by the program; the number $0.384$ is **quoted from the literature** |
| the Dirac field feels only the totally antisymmetric part of the spin connection | 9.1 | checks T1, T2 |
| the curvature of a constant contortion | 9.1 | checks T3a, T3b |
| the solution for the contortion and the torsion | 9.1 | checks T4, T5b (the 24 equations solved by the program) |
| the contact term $+\tfrac{3}{16}\kappa_{\rm E}\mathcal J_{\rm ax}^I\mathcal J_{{\rm ax}\,I}$ | 9.2 | check T5; the conventions are anchored by checks T0a, T0b |
| the vacuum expectation value $32m_\star^2I_1^2$ and the shift of the vacuum energy | 9.3 | the algebra: checks T6a, T6; Wick's theorem and first-order perturbation theory are applied by hand; the number $1.91\times10^{-5}$ is $\tfrac{3}{32}m_\star^2/G_{\rm P}^2$ for $m_\star=0.428345$, $G_{\rm P}=30$ |
| the contact potential between two slow particles and its values in the singlet and triplet | 9.4 | check T7 |
| the estimates of Section 10 | 10 | arithmetic with the results above; the relation between a contact potential and the pairing coupling is derived by hand (Section 7 of this file) |

## 6. The programs: source code, commands, outputs and execution records

### 6.1 Tools, and how to compile and run

The programs were executed with these tools:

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

The commands, given from the top folder of the repository of the project (the folder that contains the folder `code`):

```
code/scripts/wolfram_run.sh code/wolfram/check_gravity_flrw.wls
code/scripts/wolfram_run.sh code/wolfram/check_gravity_coupling.wls
code/scripts/wolfram_run.sh code/wolfram/check_gravity_metrics.wls
code/scripts/wolfram_run.sh code/wolfram/check_torsion.wls
(cd code/rust/gravity && cargo run --release)
python3 code/python/gravity.py
code/scripts/wolfram_run.sh code/wolfram/gravity.wls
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

The Wolfram programs are started by the script `wolfram_run.sh`. As the project requires, it uses the two applications
WolframScript and Wolfram of the folder `/Applications`: the program `wolframscript` of the first and the kernel of the
second. Before anything is run, the script `check_wolfram_lock.sh` makes sure that no program of the repository can start
any other Wolfram kernel.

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

### 6.2 The Wolfram program `check_gravity_flrw.wls` (checks G1 to G6)

<!-- GQ:FILE code/wolfram/check_gravity_flrw.wls -->
File `code/wolfram/check_gravity_flrw.wls`:

```
lines    68
bytes    6050
sha256   19c8bb34788203f83167f8530a0832b1e27a5a08de898fd05fbacef1a6dc0764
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
   check_gravity_flrw.wls -- PROJECT gq, item [7](v), first step: the spinor
   connection of the dark spinor in the spatially flat
   Friedmann-Lemaitre-Robertson-Walker (FLRW) universe, checked symbolically.

   SYMBOLS (MASTER provenance of gq).  Coordinates x^mu = (t, x1, x2, x3);
   metric g_{mu nu} = diag(1, -a^2, -a^2, -a^2) with the scale factor a = a_FL(t);
   Hubble rate H_FL = a'/a; tetrad e^I_mu = diag(1, a, a, a) (fraktur e of gq),
   g_{mu nu} = eta_{IJ} e^I_mu e^J_nu, eta = diag(1,-1,-1,-1);
   Christoffel symbol Gamma^l_{mu nu} of g (zero torsion in this check);
   spin connection omega^I_{J mu} from the tetrad postulate
       d_mu e^I_nu + omega^I_{J mu} e^J_nu - Gamma^l_{nu mu} e^I_l = 0;
   spinor connection Omega_mu = (1/8) omega_{IJ mu} [gamma^I, gamma^J], D_mu psi = d_mu psi + Omega_mu psi;
   gamma^I: the chiral Dirac matrices gamma^mu_LL of gq.
   CHECKS
     G1  omega_{IJ mu} is antisymmetric in I, J (metric compatibility).
     G2  the Dirac matrices are covariantly constant:
         [Omega_mu, gamma^K] + omega^K_{J mu} gamma^J = 0.
     G3  Omega_t = 0 and Omega_j = (a'/2) gamma^0 gamma^j (j = 1,2,3).  (A first version of this check stated gamma^j gamma^0, the opposite order, and failed; the order here is the correct one.)
     G4  the Dirac operator: gamma^I e_I^mu (d_mu + Omega_mu) = gamma^0 (d_t + (3/2) H_FL) + (1/a) gamma^j d_j.
     G5  the curvature of the spinor connection,
         d_mu Omega_nu - d_nu Omega_mu + [Omega_mu, Omega_nu] = (1/4) Rs_{mu nu IJ} (1/2)[gamma^I, gamma^J],
         where Rs_{mu nu}^{IJ} = d_mu omega^{IJ}_nu - d_nu omega^{IJ}_mu + omega^I_{K mu} omega^{KJ}_nu - omega^I_{K nu} omega^{KJ}_mu
         is the curvature of the spin connection: the coefficient is 1/4.  (Lord's equation (4.48), the same
         statement for his connection, is printed with the coefficient 1/2.)
     G6  Rs contracted to the scalar curvature gives |R| = 6 (a''/a + H_FL^2), the FLRW value.
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_gravity_flrw.wls   (from the top folder of the repository)
   OUTPUT: reports/gravity/flrw_wolfram.tsv (id, what, verdict)
   =========================================================================== *)
results = {};
record[id_, what_, ok_] := (AppendTo[results, {id, what, If[TrueQ[ok], "verified", "FAILS"]}]; Print[StringPadRight[id, 4], If[TrueQ[ok], "verified  ", "FAILS     "], what]);
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
X = {t, x1, x2, x3}; eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];   (* gamma^I *)
e = DiagonalMatrix[{1, a[t], a[t], a[t]}];          (* e[[I, mu]] = e^I_mu *)
ei = Inverse[e];                                      (* ei[[mu, I]] = e_I^mu *)
g = Transpose[e] . eta . e; gi = Inverse[g];
chr = Table[(1/2) Sum[gi[[l, r]] (D[g[[r, m]], X[[n]]] + D[g[[r, n]], X[[m]]] - D[g[[m, n]], X[[r]]]), {r, 4}], {l, 4}, {m, 4}, {n, 4}];  (* Gamma^l_{m n} *)
(* omega^I_{J mu} = - e_J^nu (d_mu e^I_nu - Gamma^l_{nu mu} e^I_l) *)
om = Table[-Sum[ei[[n, J]] (D[e[[I, n]], X[[m]]] - Sum[chr[[l, n, m]] e[[I, l]], {l, 4}]), {n, 4}], {I, 4}, {J, 4}, {m, 4}];
omL = Table[Sum[eta[[I, K]] om[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}];           (* omega_{IJ mu} *)
comm[x_, y_] := x . y - y . x;
Om = Table[(1/8) Sum[omL[[I, J, m]] comm[gam[[I]], gam[[J]]], {I, 4}, {J, 4}], {m, 4}];
record["G1", "omega_{IJ mu} antisymmetric in I, J", zeroQ[omL + Transpose[omL, {2, 1, 3}]]];
record["G2", "[Omega_mu, gamma^K] + omega^K_{J mu} gamma^J = 0", zeroQ[Table[comm[Om[[m]], gam[[K]]] + Sum[om[[K, J, m]] gam[[J]], {J, 4}], {m, 4}, {K, 4}]]];
record["G3", "Omega_t = 0, Omega_j = (a'/2) gamma^0 gamma^j", zeroQ[Om[[1]]] && zeroQ[Table[Om[[j + 1]] - (a'[t]/2) gam[[1]] . gam[[j + 1]], {j, 3}]]];
psi = Table[f[c][t, x1, x2, x3], {c, 4}];
dirac = Sum[ei[[m, I]] gam[[I]] . (D[psi, X[[m]]] + Om[[m]] . psi), {I, 4}, {m, 4}];
target = gam[[1]] . (D[psi, t] + (3/2) (a'[t]/a[t]) psi) + (1/a[t]) Sum[gam[[j + 1]] . D[psi, X[[j + 1]]], {j, 3}];
record["G4", "Dirac operator = gamma^0 (d_t + 3 H_FL/2) + (1/a) gamma^j d_j", zeroQ[dirac - target]];
omUp = Table[Sum[om[[I, K, m]] eta[[K, J]], {K, 4}], {I, 4}, {J, 4}, {m, 4}];           (* omega^{IJ}_mu *)
Rs = Table[D[omUp[[I, J, n]], X[[m]]] - D[omUp[[I, J, m]], X[[n]]] + Sum[om[[I, K, m]] omUp[[K, J, n]] - om[[I, K, n]] omUp[[K, J, m]], {K, 4}], {m, 4}, {n, 4}, {I, 4}, {J, 4}];
RsL = Table[Sum[eta[[I, K]] eta[[J, L]] Rs[[m, n, K, L]], {K, 4}, {L, 4}], {m, 4}, {n, 4}, {I, 4}, {J, 4}];
F = Table[D[Om[[n]], X[[m]]] - D[Om[[m]], X[[n]]] + comm[Om[[m]], Om[[n]]], {m, 4}, {n, 4}];
record["G5", "spinor curvature = (1/4) Rs_{mu nu IJ} (1/2)[gamma^I, gamma^J]  (coefficient 1/4)",
  zeroQ[Table[F[[m, n]] - (1/4) Sum[RsL[[m, n, I, J]] comm[gam[[I]], gam[[J]]]/2, {I, 4}, {J, 4}], {m, 4}, {n, 4}]]];
scal = Simplify[Sum[ei[[m, I]] ei[[n, J]] Rs[[m, n, I, J]], {m, 4}, {n, 4}, {I, 4}, {J, 4}]];
record["G6", "scalar curvature from Rs: magnitude 6 (a''/a + H_FL^2); value found: " <> ToString[scal, InputForm],
  zeroQ[scal^2 - (6 (a''[t]/a[t] + a'[t]^2/a[t]^2))^2]];
Export["reports/gravity/flrw_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN gravity_flrw_wolfram -->
Execution record of the program `gravity_flrw_wolfram`:

```
program         gravity_flrw_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_gravity_flrw.wls
started (UTC)   2026-12-05T13:47:34Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    6
output sha256   c462aff1e5848f47cfb3f53aceda2c606ceb5a783d3d83ed3a3eec1aeabe1afc
```

Complete output of this execution (standard output and error output):

~~~~
G1  verified  omega_{IJ mu} antisymmetric in I, J
G2  verified  [Omega_mu, gamma^K] + omega^K_{J mu} gamma^J = 0
G3  verified  Omega_t = 0, Omega_j = (a'/2) gamma^0 gamma^j
G4  verified  Dirac operator = gamma^0 (d_t + 3 H_FL/2) + (1/a) gamma^j d_j
G5  verified  spinor curvature = (1/4) Rs_{mu nu IJ} (1/2)[gamma^I, gamma^J]  (coefficient 1/4)
G6  verified  scalar curvature from Rs: magnitude 6 (a''/a + H_FL^2); value found: (-6*(Derivative[1][a][t]^2 + a[t]*Derivative[2][a][t]))/a[t]^2
~~~~
<!-- GQ:END -->

### 6.3 The Wolfram program `check_gravity_coupling.wls` (checks C0 to C8)

<!-- GQ:FILE code/wolfram/check_gravity_coupling.wls -->
File `code/wolfram/check_gravity_coupling.wls`:

```
lines    217
bytes    20912
sha256   9a7b7f7f1ea610fa05eea3987953c4fd61ebcfb67859134178b307c580274cb5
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
   check_gravity_coupling.wls -- PROJECT gq, item [7](v): the full covariant
   derivative of the dark spinor, checked in exact arithmetic.

   THE OBJECTS (symbols of the registry of gq)
     x^mu, mu = 0..3            coordinates;  d_mu = partial derivative
     I, J, K, L = 0..3          frame indices, moved with eta = diag(1,-1,-1,-1)
     gamma^I                    the chiral Dirac matrices gamma^mu_LL of gq (constant 4x4 matrices)
     omega_{IJ mu} = -omega_{JI mu}   the spin connection (gauge field of SL(2,C)); here an ARBITRARY field,
                                so that every result holds with or without torsion
     Omega_mu = (1/4) omega_{IJ mu} gamma^I gamma^J     the spinor connection
     tau_iota (iota = 1,2,3)    Pauli matrices on dark isospin;  T^iota = tau_iota/2
     Y^iota_mu, B_mu            gauge fields of SU(2)_I and of U(1)_N;  g_I, g_N their couplings
     Psi                        the dark spinor: 8 components = 4 (Dirac) x 2 (dark isospin), Dirac index slower
     DD_mu Psi = ( d_mu + Omega_mu (x) 1_2 - i g_I Y^iota_mu 1_4 (x) T^iota - i g_N B_mu ) Psi
                                the full covariant derivative
     S(x)                       a local Lorentz transformation of spinors, S = S_0 (1 + x^mu s_mu + ...), s_mu in
                                the span of the gamma^I gamma^J;  Lam(x) its Lorentz matrix, defined by
                                S^-1 gamma^I S = Lam^I_J gamma^J
     U(x)                       a local transformation of SU(2)_I x U(1)_N (2x2 unitary matrix field)

   THE CHECKS
     C0  Lord's connection.  With Lord's D_a psi = d_a psi - Gamma_a psi and Gamma_a = (1/2) g a_{abc} gamma^{bc},
         gamma^{bc} = (1/2)[gamma^b, gamma^c] (his (4.13), (4.15)), the identification
         a_{mu IJ} = - omega_{IJ mu} / (2 g)  gives  Gamma_mu = - Omega_mu:  gq's derivative d_mu + Omega_mu IS Lord's D_mu.
     C1  [Omega_mu, gamma^K] = - omega^K_{J mu} gamma^J  for an arbitrary antisymmetric omega: the Dirac matrices
         are covariantly constant, and Omega acts on spinors as omega acts on vectors.
     C2  Local Lorentz covariance of the connection: if omega' = Lam omega Lam^-1 - (d Lam) Lam^-1 (the law of
         a connection on vectors v' = Lam v), then Omega' = S Omega S^-1 - (d_mu S) S^-1.
     C3  Covariance of the full derivative under a simultaneous local transformation of SL(2,C), SU(2)_I and U(1)_N:
         with Psi' = (S (x) U) Psi, omega' as in C2, and A' = U A U^-1 - i (d U) U^-1 for the matrix
         A_mu = g_I Y^iota_mu T^iota + g_N B_mu 1_2,   DD'_mu Psi' = (S (x) U) DD_mu Psi.
     C4  The commutator: [DD_mu, DD_nu] Psi = ( (1/4) R_{IJ mu nu} gamma^I gamma^J (x) 1_2
                                               - i g_I Y^iota_{mu nu} 1_4 (x) T^iota - i g_N B_{mu nu} ) Psi,
         R^I_{J mu nu} = d_mu omega^I_{J nu} - d_nu omega^I_{J mu} + omega^I_{K mu} omega^K_{J nu} - omega^I_{K nu} omega^K_{J mu},
         Y^iota_{mu nu} = d_mu Y^iota_nu - d_nu Y^iota_mu + g_I sgn(iota,kappa,lambda) Y^kappa_mu Y^lambda_nu,
         B_{mu nu} = d_mu B_nu - d_nu B_mu.
     C5  The algebraic identity behind the square of the Dirac operator: for ANY tensor R_{abcd} with the
         symmetries of a Riemann tensor (antisymmetric in ab and in cd, symmetric under ab <-> cd, cyclic identity),
         gamma^a gamma^b gamma^c gamma^d R_{abcd} = -2 R 1_4,  R = eta^{ac} eta^{bd} R_{abcd}.
         With C4 (for zero torsion) it gives  (gamma^mu DD_mu)^2 = DD^mu DD_mu - R/4 - (i/2) gamma^mu gamma^nu (g_I Y_{mu nu} + g_N B_{mu nu}).
     C6  The tetrad as a gauge field of the translations.  With a field X^I(x) of frame vectors (the Cartan field
         of gq) and the gauge field b^I_mu of the translations, the tetrad is e^I_mu = d_mu X^I + omega^I_{J mu} X^J + b^I_mu.
         (a) It does not change under a local translation X -> X + a(x), b_mu -> b_mu - (d_mu a + omega_mu a).
         (b) Under a local Lorentz transformation (X -> Lam X, b -> Lam b, omega -> omega' as in C2) it turns as a
             frame vector, e' = Lam e.
         (c) Its covariant curl, the torsion T^I_{mu nu} = D_mu e^I_nu - D_nu e^I_mu, equals
             R^I_{J mu nu} X^J + D_mu b^I_nu - D_nu b^I_mu:  curvature acting on X plus the curl of b.
         In the gauge X = 0 the tetrad is the translation field itself, e = b.
     C7  The structure of the gauge group, and the factor that the task calls XXX.  An element of
         G_gq = [SU(2)_I x U(1)_N] x ISL(2,C) is a triple (M, a, U) (M in SL(2,C), a a translation, U unitary 2x2) with
         the product (M1, a1, U1)(M2, a2, U2) = (M1 M2, L(M1) a2 + a1, U1 U2).  The task defines XXX by
         cg x| ncg = SL(2,C) x| XXX  (x| : semidirect product).  With exact numbers: (a) the triples (1, a, U) form a
         NORMAL subgroup, the group R^{3,1} x SU(2)_I x U(1)_N of the translations and the compact group; (b) every
         element is in exactly one way a product (1, a, U)(M, 0, 1); (c) SL(2,C) acts on that subgroup by
         (1, a, U) -> (1, L(M) a, U); (d) SL(2,C) itself is not normal.  So G_gq = SL(2,C) x| XXX with
         XXX = R^{3,1} x SU(2)_I x U(1)_N: THE GAUGE FIELDS OF XXX ARE b^I_mu (translations), Y^iota_mu AND B_mu.
     C8  The full covariant derivative with ALL gauge fields: omega (SL(2,C); Lord's connection), b (translations),
         Y and B (compact group).  The derivative with a frame index is  DD_I Psi = e_I^mu DD_mu Psi,  where e_I^mu is
         the inverse of the tetrad e^I_mu = d_mu X^I + omega^I_{J mu} X^J + b^I_mu of check C6; the gauge field of the
         translations enters through the tetrad.  (a) DD_I Psi does not change under a local translation.
         (b) Under a simultaneous local transformation of SL(2,C), SU(2)_I and U(1)_N it transforms as a spinor,
         an isospinor and a frame covector:  DD'_I Psi' = (Lam^-1)^J_I (S (x) U) DD_J Psi.
         (c) The Dirac operator is covariant:  gamma^I DD'_I Psi' = (S (x) U) gamma^I DD_I Psi.
   METHOD: all fields are polynomials in x with random rational coefficients (fixed seed); derivatives are exact;
   every identity is evaluated at x = 0, where the values and first derivatives of the fields are arbitrary.
   OUTPUT: reports/gravity/coupling_wolfram.tsv (id, what, verdict)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_gravity_coupling.wls   (from the top folder of the repository)
   =========================================================================== *)
SeedRandom[20261205];
results = {};
record[id_, what_, ok_] := (AppendTo[results, {id, what, If[TrueQ[ok], "verified", "FAILS"]}];
   Print[StringPadRight[id, 4], If[TrueQ[ok], "verified  ", "FAILS     "], what]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};
X = {x0, x1, x2, x3}; at0[e_] := e /. Thread[X -> 0];
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];   (* gamma^I *)
gamL = Table[Sum[eta[[I, J]] gam[[J]], {J, 4}], {I, 4}];                                                   (* gamma_I *)
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;
comm[a_, b_] := a . b - b . a;
rq[] := RandomInteger[{-4, 4}]/RandomInteger[{1, 3}];
poly[deg_] := Sum[rq[] Times @@ (X^e), {e, Select[Tuples[Range[0, deg], 4], Total[#] <= deg &]}];           (* a random polynomial *)

(* ---- the fields ---- *)
omL = Module[{o = Table[0, {4}, {4}, {4}]}, Do[If[I < J, o[[I, J, m]] = poly[2]; o[[J, I, m]] = -o[[I, J, m]]], {I, 4}, {J, 4}, {m, 4}]; o];  (* omega_{IJ mu} *)
om = Table[Sum[eta[[I, K]] omL[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}];                                 (* omega^I_{J mu} *)
Om = Table[(1/4) Sum[omL[[I, J, m]] gam[[I]] . gam[[J]], {I, 4}, {J, 4}], {m, 4}];                           (* Omega_mu *)
Y = Table[poly[2], {i, 3}, {m, 4}]; B = Table[poly[2], {m, 4}];                                              (* Y^iota_mu, B_mu *)
gI = 7/5; gN = 3/10;                                                                                         (* any non-zero numbers *)
A = Table[gI Sum[Y[[i, m]] s[[i]]/2, {i, 3}] + gN B[[m]] id2, {m, 4}];                                       (* A_mu, 2x2 *)
Psi = Table[poly[2] + I poly[2], {8}];
DD[m_, f_] := D[f, X[[m]]] + kp[Om[[m]], id2] . f - I kp[id4, A[[m]]] . f;                                   (* the full covariant derivative *)

(* ---- C0, C1 ---- *)
Module[{g = 13/10, aL, GamLord},
  aL = Table[-omL[[I, J, m]]/(2 g), {m, 4}, {I, 4}, {J, 4}];                                         (* a_{mu IJ}: frame indices lower *)
  GamLord = Table[(1/2) g Sum[aL[[m, I, J]] comm[gam[[I]], gam[[J]]]/2, {I, 4}, {J, 4}], {m, 4}];    (* (1/2) g a_{mu IJ} gamma^{IJ} *)
  record["C0", "Lord's Gamma_mu = (1/2) g a_{mu IJ} gamma^{IJ} with a_{mu IJ} = -omega_{IJ mu}/(2g) equals -Omega_mu (gq's derivative is Lord's D_mu)",
   zeroQ[GamLord + Om]]];
record["C1", "[Omega_mu, gamma^K] = - omega^K_{J mu} gamma^J for an arbitrary antisymmetric omega (Dirac matrices covariantly constant)",
  zeroQ[Table[comm[Om[[m]], gam[[K]]] + Sum[om[[K, J, m]] gam[[J]], {J, 4}], {m, 4}, {K, 4}]]];

(* ---- the local transformations ---- *)
(* S_0: an exact element of the spinor group, S_LL(g) = diag(M(g~), M(g)) for an exact unit bi-quaternion g *)
qmul[{a0_, a1_, a2_, a3_}, {b0_, b1_, b2_, b3_}] := {a0 b0 - a1 b1 - a2 b2 - a3 b3, a0 b1 + a1 b0 + a2 b3 - a3 b2, a0 b2 - a1 b3 + a2 b0 + a3 b1, a0 b3 + a1 b2 - a2 b1 + a3 b0};
Mll[{y0_, y1_, y2_, y3_}] := y0 s0 - I (y1 s[[1]] + y2 s[[2]] + y3 s[[3]]);
unit1[z_, axis_] := Module[{v = {(1 - z^2)/(1 + z^2), 0, 0, 0}}, v[[axis + 1]] = 2 z/(1 + z^2); v];
g0 = Fold[qmul, {unit1[1/2 + I/3, 1], unit1[2/3 - I/4, 2], unit1[-1/3 + I/2, 3]}];
S0 = ArrayFlatten[{{Mll[Conjugate[g0]], 0}, {0, Mll[g0]}}];
gen = Table[Sum[If[I < J, rq[] gam[[I]] . gam[[J]]/2, 0], {I, 4}, {J, 4}], {m, 4}];        (* s_mu: real combinations of gamma^I gamma^J *)
SS = S0 . (id4 + Sum[X[[m]] gen[[m]], {m, 4}]);                                             (* S(x) to first order *)
SSi = (id4 - Sum[X[[m]] gen[[m]], {m, 4}]) . Inverse[S0];                                   (* its inverse to first order *)
Lam = Table[(1/4) Tr[SSi . gam[[I]] . SS . gamL[[J]]], {I, 4}, {J, 4}];                     (* Lam^I_J from S^-1 gamma^I S = Lam^I_J gamma^J *)
Lami = Table[(1/4) Tr[SS . gam[[I]] . SSi . gamL[[J]]], {I, 4}, {J, 4}];                    (* the Lorentz matrix of S^-1 *)
record["C2a", "S_0 is an exact element of the spinor group: S_0^-1 gamma^I S_0 = Lam^I_J gamma^J with Lam a Lorentz matrix",
  zeroQ[Table[at0[SSi] . gam[[I]] . at0[SS] - Sum[at0[Lam][[I, J]] gam[[J]], {J, 4}], {I, 4}]] &&
  zeroQ[Transpose[at0[Lam]] . eta . at0[Lam] - eta] && zeroQ[at0[Lam . Lami] - id4]];
(* omega'^I_{J mu} = Lam^I_K omega^K_{L mu} (Lam^-1)^L_J - (d_mu Lam^I_K)(Lam^-1)^K_J, evaluated at x = 0 *)
omP = Table[at0[Sum[Lam[[I, K]] om[[K, L, m]] Lami[[L, J]], {K, 4}, {L, 4}] - Sum[D[Lam[[I, K]], X[[m]]] Lami[[K, J]], {K, 4}]], {I, 4}, {J, 4}, {m, 4}];
omPL = Table[Sum[eta[[I, K]] omP[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}];
OmP = Table[(1/4) Sum[omPL[[I, J, m]] gam[[I]] . gam[[J]], {I, 4}, {J, 4}], {m, 4}];
record["C2", "omega' = Lam omega Lam^-1 - (d Lam) Lam^-1 is antisymmetric and gives Omega' = S Omega S^-1 - (d_mu S) S^-1",
  zeroQ[omPL + Transpose[omPL, {2, 1, 3}]] &&
  zeroQ[Table[OmP[[m]] - at0[SS . Om[[m]] . SSi - D[SS, X[[m]]] . SSi], {m, 4}]]];
(* U(x): U_0 exact in SU(2) (a Cayley transform) times a first-order SU(2) x U(1) factor *)
U0 = Module[{a = (1/2) s[[1]] - (2/3) s[[2]] + (1/4) s[[3]]}, (id2 + I a) . Inverse[id2 - I a]];
uGen = Table[I (Sum[rq[] s[[i]]/2, {i, 3}] + rq[] id2), {m, 4}];                            (* anti-Hermitian: i (theta.tau/2 + alpha) *)
UU = U0 . (id2 + Sum[X[[m]] uGen[[m]], {m, 4}]); UUi = (id2 - Sum[X[[m]] uGen[[m]], {m, 4}]) . Inverse[U0];
AP = Table[at0[UU . A[[m]] . UUi - I D[UU, X[[m]]] . UUi], {m, 4}];                           (* A'_mu at x = 0 *)
record["C3a", "U_0 is unitary with determinant 1, and A' = U A U^-1 - i (dU) U^-1 is Hermitian",
  zeroQ[ConjugateTranspose[U0] . U0 - id2] && Det[U0] == 1 && zeroQ[AP - (ConjugateTranspose /@ AP)]];
Module[{PsiP = kp[SS, UU] . Psi, lhs, rhs},
  lhs = Table[at0[D[PsiP, X[[m]]]] + kp[OmP[[m]], id2] . at0[PsiP] - I kp[id4, AP[[m]]] . at0[PsiP], {m, 4}];
  rhs = Table[kp[at0[SS], at0[UU]] . at0[DD[m, Psi]], {m, 4}];
  record["C3", "full covariance: DD'_mu Psi' = (S (x) U) DD_mu Psi under simultaneous local SL(2,C), SU(2)_I and U(1)_N", zeroQ[lhs - rhs]]];

(* ---- C4: the commutator ---- *)
Rm = Table[D[om[[I, J, n]], X[[m]]] - D[om[[I, J, m]], X[[n]]] + Sum[om[[I, K, m]] om[[K, J, n]] - om[[I, K, n]] om[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}];  (* R^I_{J mu nu} *)
RmL = Table[Sum[eta[[I, K]] Rm[[K, J, m, n]], {K, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}];                                                                         (* R_{IJ mu nu} *)
Ymn = Table[D[Y[[i, n]], X[[m]]] - D[Y[[i, m]], X[[n]]] + gI Sum[Signature[{i, k, l}] Y[[k, m]] Y[[l, n]], {k, 3}, {l, 3}], {i, 3}, {m, 4}, {n, 4}];
Bmn = Table[D[B[[n]], X[[m]]] - D[B[[m]], X[[n]]], {m, 4}, {n, 4}];
record["C4", "[DD_mu, DD_nu] Psi = ((1/4) R_{IJ mu nu} gamma^I gamma^J - i g_I Y^iota_{mu nu} T^iota - i g_N B_{mu nu}) Psi",
  zeroQ[Table[at0[DD[m, DD[n, Psi]] - DD[n, DD[m, Psi]]
      - (kp[(1/4) Sum[RmL[[I, J, m, n]] gam[[I]] . gam[[J]], {I, 4}, {J, 4}], id2]
         - I gI kp[id4, Sum[Ymn[[i, m, n]] s[[i]]/2, {i, 3}]] - I gN Bmn[[m, n]] id8) . Psi], {m, 4}, {n, 4}]]];

(* ---- C5: the algebraic identity for a tensor with the symmetries of a Riemann tensor ---- *)
Module[{sym, kn, Rt, scal, lhs},
  sym[] := Module[{m = Table[rq[], {4}, {4}]}, m + Transpose[m]];
  kn[h_, k_] := Table[h[[a, c]] k[[b, d]] + h[[b, d]] k[[a, c]] - h[[a, d]] k[[b, c]] - h[[b, c]] k[[a, d]], {a, 4}, {b, 4}, {c, 4}, {d, 4}];
  Rt = Sum[kn[sym[], sym[]], {5}];                              (* R_{abcd}: a sum of Kulkarni-Nomizu products, lower indices *)
  scal = Sum[eta[[a, c]] eta[[b, d]] Rt[[a, b, c, d]], {a, 4}, {b, 4}, {c, 4}, {d, 4}];
  lhs = Sum[Rt[[a, b, c, d]] gam[[a]] . gam[[b]] . gam[[c]] . gam[[d]], {a, 4}, {b, 4}, {c, 4}, {d, 4}];
  record["C5", "gamma^a gamma^b gamma^c gamma^d R_{abcd} = -2 R 1_4 for a random tensor with the symmetries of a Riemann tensor (R = eta^{ac} eta^{bd} R_{abcd})",
   zeroQ[Table[Rt[[a, b, c, d]] + Rt[[a, c, d, b]] + Rt[[a, d, b, c]], {a, 4}, {b, 4}, {c, 4}, {d, 4}]] && zeroQ[lhs + 2 scal id4] && scal =!= 0]];

(* ---- C6: the tetrad from the gauge fields of the translations ---- *)
Module[{Xc, bf, av, tet, tetOf, DX, eA, eB, XcP, bfP, tetP, tors, curlb, rhs},
  Xc = Table[poly[2], {I, 4}]; bf = Table[poly[2], {I, 4}, {m, 4}]; av = Table[poly[2], {I, 4}];        (* X^I, b^I_mu, a^I *)
  DX[v_] := Table[D[v[[I]], X[[m]]] + Sum[om[[I, J, m]] v[[J]], {J, 4}], {I, 4}, {m, 4}];                (* D_mu v^I *)
  tetOf[xv_, bv_] := DX[xv] + bv;
  tet = tetOf[Xc, bf];
  eA = tetOf[Xc + av, bf - DX[av]];                                                                     (* after a local translation *)
  (* after a local Lorentz transformation, evaluated at x = 0 with the transformed connection omP of check C2 *)
  XcP = Lam . Xc; bfP = Lam . bf;
  tetP = Table[at0[D[XcP[[I]], X[[m]]]] + Sum[omP[[I, J, m]] at0[XcP[[J]]], {J, 4}] + at0[bfP[[I, m]]], {I, 4}, {m, 4}];
  tors = Table[D[tet[[I, n]], X[[m]]] - D[tet[[I, m]], X[[n]]] + Sum[om[[I, J, m]] tet[[J, n]] - om[[I, J, n]] tet[[J, m]], {J, 4}], {I, 4}, {m, 4}, {n, 4}];
  curlb = Table[D[bf[[I, n]], X[[m]]] - D[bf[[I, m]], X[[n]]] + Sum[om[[I, J, m]] bf[[J, n]] - om[[I, J, n]] bf[[J, m]], {J, 4}], {I, 4}, {m, 4}, {n, 4}];
  rhs = Table[Sum[Rm[[I, J, m, n]] Xc[[J]], {J, 4}] + curlb[[I, m, n]], {I, 4}, {m, 4}, {n, 4}];
  record["C6", "tetrad e = D X + b: unchanged by local translations; e' = Lam e under local Lorentz transformations; its covariant curl (torsion) = R X + D b - D b",
   zeroQ[eA - tet] && zeroQ[tetP - at0[Lam] . at0[tet]] && zeroQ[tors - rhs]];
  (* ---- C8: the full covariant derivative with the gauge fields of SL(2,C) and of XXX (translations, compact group) ---- *)
  Module[{e0 = at0[tet], einv, einvA, einvP, PsiP = kp[SS, UU] . Psi, dPsi0, dPsiP0, frameD, frameDA, frameDP, lami0 = at0[Lami], su = kp[at0[SS], at0[UU]]},
   dPsi0 = Table[at0[DD[m, Psi]], {m, 4}];                                                             (* DD_mu Psi at x = 0 *)
   dPsiP0 = Table[at0[D[PsiP, X[[m]]]] + kp[OmP[[m]], id2] . at0[PsiP] - I kp[id4, AP[[m]]] . at0[PsiP], {m, 4}];   (* DD'_mu Psi' at x = 0 *)
   einv = Inverse[e0]; einvA = Inverse[at0[eA]]; einvP = Inverse[tetP];                                (* [[mu, I]] = e_I^mu *)
   frameD = Table[Sum[einv[[m, I]] dPsi0[[m]], {m, 4}], {I, 4}];                                       (* DD_I Psi *)
   frameDA = Table[Sum[einvA[[m, I]] dPsi0[[m]], {m, 4}], {I, 4}];                                     (* after a local translation *)
   frameDP = Table[Sum[einvP[[m, I]] dPsiP0[[m]], {m, 4}], {I, 4}];                                    (* after local Lorentz and compact transformations *)
   record["C8", "full derivative with all gauge fields, DD_I = e_I^mu DD_mu with e = D X + b: unchanged by local translations; DD'_I Psi' = (Lam^-1)^J_I (S (x) U) DD_J Psi; Dirac operator gamma^I DD'_I Psi' = (S (x) U) gamma^I DD_I Psi",
    Det[e0] =!= 0 && zeroQ[frameDA - frameD] &&
    zeroQ[Table[frameDP[[I]] - Sum[lami0[[J, I]] su . frameD[[J]], {J, 4}], {I, 4}]] &&
    zeroQ[Sum[kp[gam[[I]], id2] . frameDP[[I]], {I, 4}] - su . Sum[kp[gam[[I]], id2] . frameD[[I]], {I, 4}]]]]];

(* ---- C7: the gauge group as SL(2,C) x| XXX ---- *)
Module[{sig = Join[{s0}, s], lor, elem, slc, uni, m1, m2, a1, a2, u1, u2, g1, g2, nn, hh, conj, l1},
  lor[m_] := Table[(1/2) Tr[sig[[mu]] . m . sig[[nu]] . ConjugateTranspose[m]], {mu, 4}, {nu, 4}];       (* the Lorentz matrix of M *)
  (* the triple (M, a, U) as a 9x9 matrix: the 5x5 matrix of x -> L(M) x + a, then M, then U *)
  elem[m_, a_, u_] := ArrayFlatten[{{ArrayFlatten[{{lor[m], Transpose[{a}]}, {{{0, 0, 0, 0}}, {{1}}}}], 0, 0}, {0, m, 0}, {0, 0, u}}];
  slc[a_, b_, c_] := {{a, b}, {c, (1 + b c)/a}};                                                       (* an exact element of SL(2,C) *)
  uni[v_, ph_] := Module[{h = v[[1]] s[[1]] + v[[2]] s[[2]] + v[[3]] s[[3]]}, ph (s0 + I h) . Inverse[s0 - I h]];   (* an SU(2) matrix times a phase *)
  m1 = slc[2 + I, 1/2 - I/3, -1 + 2 I]; m2 = slc[1 - I/2, 3/4 + I, 1/3];
  a1 = {1/2, -2/3, 3/4, 1}; a2 = {-1, 1/3, 2, -1/5};
  u1 = uni[{1/2, -2/3, 1/4}, (3 + 4 I)/5]; u2 = uni[{-1/3, 1/5, 2}, (5 - 12 I)/13];
  g1 = elem[m1, a1, u1]; g2 = elem[m2, a2, u2]; l1 = lor[m1];
  nn = elem[s0, a2, u2]; hh = elem[m1, {0, 0, 0, 0}, s0];
  conj = g1 . nn . Inverse[g1];
  record["C7", "gauge group: (1,a,U) is a normal subgroup (translations and compact group = the task's XXX); every element is uniquely (1,a,U)(M,0,1); SL(2,C) Lorentz-transforms the translations; SL(2,C) is not normal: G_gq = SL(2,C) x| XXX",
   zeroQ[Det[m1] - 1] && zeroQ[Det[m2] - 1] && zeroQ[ConjugateTranspose[u1] . u1 - s0] && zeroQ[ConjugateTranspose[u2] . u2 - s0] &&
   zeroQ[Im[l1]] && zeroQ[Transpose[l1] . eta . l1 - eta] &&                                           (* L(M) is a real Lorentz matrix *)
   zeroQ[g1 . g2 - elem[m1 . m2, l1 . a2 + a1, u1 . u2]] &&                                            (* the product law *)
   zeroQ[conj - elem[s0, l1 . a2, u1 . u2 . Inverse[u1]]] &&                                           (* (a): normal *)
   zeroQ[g1 - elem[s0, a1, u1] . elem[m1, {0, 0, 0, 0}, s0]] &&                                        (* (b): the factorization *)
   zeroQ[hh . elem[s0, a2, u2] . Inverse[hh] - elem[s0, l1 . a2, u2]] &&                               (* (c): the action *)
   zeroQ[elem[s0, a2, s0] . hh . Inverse[elem[s0, a2, s0]] - elem[m1, a2 - l1 . a2, s0]] &&            (* (d) *)
   ! zeroQ[a2 - l1 . a2]]];

Export["reports/gravity/coupling_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/gravity/coupling_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN gravity_coupling_wolfram -->
Execution record of the program `gravity_coupling_wolfram`:

```
program         gravity_coupling_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_gravity_coupling.wls
started (UTC)   2026-12-05T13:47:35Z
run time        3 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    12
output sha256   48ddaf11d3ea51329cd6cdce3a0b5a3d616316b36bda5037189b5b6f3080d968
```

Complete output of this execution (standard output and error output):

~~~~
C0  verified  Lord's Gamma_mu = (1/2) g a_{mu IJ} gamma^{IJ} with a_{mu IJ} = -omega_{IJ mu}/(2g) equals -Omega_mu (gq's derivative is Lord's D_mu)
C1  verified  [Omega_mu, gamma^K] = - omega^K_{J mu} gamma^J for an arbitrary antisymmetric omega (Dirac matrices covariantly constant)
C2a verified  S_0 is an exact element of the spinor group: S_0^-1 gamma^I S_0 = Lam^I_J gamma^J with Lam a Lorentz matrix
C2  verified  omega' = Lam omega Lam^-1 - (d Lam) Lam^-1 is antisymmetric and gives Omega' = S Omega S^-1 - (d_mu S) S^-1
C3a verified  U_0 is unitary with determinant 1, and A' = U A U^-1 - i (dU) U^-1 is Hermitian
C3  verified  full covariance: DD'_mu Psi' = (S (x) U) DD_mu Psi under simultaneous local SL(2,C), SU(2)_I and U(1)_N
C4  verified  [DD_mu, DD_nu] Psi = ((1/4) R_{IJ mu nu} gamma^I gamma^J - i g_I Y^iota_{mu nu} T^iota - i g_N B_{mu nu}) Psi
C5  verified  gamma^a gamma^b gamma^c gamma^d R_{abcd} = -2 R 1_4 for a random tensor with the symmetries of a Riemann tensor (R = eta^{ac} eta^{bd} R_{abcd})
C6  verified  tetrad e = D X + b: unchanged by local translations; e' = Lam e under local Lorentz transformations; its covariant curl (torsion) = R X + D b - D b
C8  verified  full derivative with all gauge fields, DD_I = e_I^mu DD_mu with e = D X + b: unchanged by local translations; DD'_I Psi' = (Lam^-1)^J_I (S (x) U) DD_J Psi; Dirac operator gamma^I DD'_I Psi' = (S (x) U) gamma^I DD_I Psi
C7  verified  gauge group: (1,a,U) is a normal subgroup (translations and compact group = the task's XXX); every element is uniquely (1,a,U)(M,0,1); SL(2,C) Lorentz-transforms the translations; SL(2,C) is not normal: G_gq = SL(2,C) x| XXX
written reports/gravity/coupling_wolfram.tsv
~~~~
<!-- GQ:END -->

### 6.4 The Wolfram program `check_gravity_metrics.wls` (checks M1A to M6)

<!-- GQ:FILE code/wolfram/check_gravity_metrics.wls -->
File `code/wolfram/check_gravity_metrics.wls`:

```
lines    161
bytes    15077
sha256   c2a6f1be45c17cb162f9970d83f8b6acd719ffc7a1c4dc19c84e5fc374ebe648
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
   check_gravity_metrics.wls -- PROJECT gq, item [7](v): the dark spinor and
   Einstein's equations in two space-times, checked symbolically:
     (A) the spatially flat Friedmann-Lemaitre-Robertson-Walker (FLRW) universe
         ds^2 = dt^2 - a(t)^2 (dx1^2 + dx2^2 + dx3^2);
     (B) a static, spherically symmetric space-time
         ds^2 = exp(2 Phi(r)) dt^2 - exp(2 lam(r)) dr^2 - r^2 (dth^2 + sin(th)^2 dph^2).

   CONVENTIONS OF gq.  Signature (+,-,-,-); eta = diag(1,-1,-1,-1); tetrad e^I_mu with g_{mu nu} = eta_{IJ} e^I_mu e^J_nu;
   Christoffel symbol Gamma^l_{mu nu} of g (zero torsion in this program); spin connection from the tetrad postulate
   d_mu e^I_nu + omega^I_{J mu} e^J_nu - Gamma^l_{nu mu} e^I_l = 0; spinor connection Omega_mu = (1/4) omega_{IJ mu} gamma^I gamma^J;
   D_mu psi = d_mu psi + Omega_mu psi; gamma^I the chiral Dirac matrices of gq.  Riemann tensor
   R^r_{s mu nu} = d_mu Gamma^r_{s nu} - d_nu Gamma^r_{s mu} + Gamma^r_{mu l} Gamma^l_{s nu} - Gamma^r_{nu l} Gamma^l_{s mu};
   Ricci tensor R_{s nu} = R^r_{s r nu}; R = g^{s nu} R_{s nu}; Einstein tensor G_{mu nu} = R_{mu nu} - (1/2) g_{mu nu} R;
   Einstein's equations G_{mu nu} = kappa T_{mu nu}, kappa = kappa_E = 8 pi G_Newton (written GN in the code).
   A perfect fluid at rest has T^mu_nu = diag(rho, -P, -P, -P): rho = energy density, P = pressure.

   THE CHECKS
     M1  (A) and (B): the scalar curvature computed from the spin connection equals the one computed from the
         Christoffel symbols; in (A) it is -6 (a''/a + a'^2/a^2).
     M2  (A) and (B): the square of the Dirac operator.  For an arbitrary spinor field psi,
         (gamma^mu D_mu)(gamma^nu D_nu) psi = g^{mu nu} (d_mu D_nu psi + Omega_mu D_nu psi - Gamma^l_{nu mu} D_l psi) - (R/4) psi.
         (The coefficient -1/4 of R, with R as defined above.)
     M3  (A) Einstein tensor: G_tt = 3 H^2 and G_jj = -(2 a a'' + a'^2), H = a'/a; with the fluid they are the two
         Friedmann equations 3 H^2 = kappa rho and 2 a''/a + H^2 = -kappa P.
     M4  (A) the dark spinor as a classical field that depends on time only.  Its Lagrangian is
         L = (i/2)(Psibar gamma^mu DD_mu Psi - (DD_mu Psibar) gamma^mu Psi) - V,
         V = m Psibar Psi - (G_P/2) Sum_iota (Psibar i gammaCh tau_iota Psi)^2  (8 components, treated as ordinary complex
         functions).  The spin connection drops out of L (the sum over mu of gamma^mu Omega_mu + Omega_mu gamma^mu is 0), the
         field equation is i gamma^0 (d_t + 3H/2) Psi = dV/dPsibar, and with rho = V and P = Psibar dV/dPsibar - V
         the field equation implies d(rho)/dt = -3 H (rho + P): the energy-momentum tensor is conserved.
     M4b (A) the energy-momentum tensor of the dark spinor,
         T_{mu nu} = (i/4)[Psibar gamma_mu DD_nu Psi + Psibar gamma_nu DD_mu Psi - (DD_mu Psibar) gamma_nu Psi - (DD_nu Psibar) gamma_mu Psi] - g_{mu nu} L,
         evaluated for the homogeneous field with the field equation: T_tt = V, T_tj = 0 and T_jk = a^2 delta_jk (Psibar dV/dPsibar - V).
         So the general formula gives the energy density rho = V and the pressure P = Psibar dV/dPsibar - V used in M4.
     M5  (B) the Dirac operator is
         gamma^0 exp(-Phi) d_t + gamma^1 exp(-lam) (d_r + 1/r + Phi'/2) + gamma^2 (1/r)(d_th + cot(th)/2) + gamma^3 (1/(r sin th)) d_ph.
     M6  (B) Einstein's equations with exp(-2 lam) = 1 - 2 GN m(r)/r:
         G^t_t = 2 GN m'/r^2, so G^t_t = kappa rho is  m' = 4 pi r^2 rho;
         G^r_r = -kappa P  is  Phi' = GN (m + 4 pi r^3 P)/(r (r - 2 GN m));
         with these two and P' = -(rho + P) Phi' (conservation of the energy-momentum tensor), the remaining
         equation G^th_th = -kappa P holds identically.  These are the equations of hydrostatic equilibrium
         (Tolman, Oppenheimer and Volkoff).
   OUTPUT: reports/gravity/metrics_wolfram.tsv (id, what, verdict)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_gravity_metrics.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
(* Each check may take at most 60 seconds, so that the whole program stays far below the limit of 360 seconds of
   the project; a check that does not finish is reported as "NOT FINISHED", never as verified. *)
SetAttributes[record, HoldAll];
record[id_, what_, okExpr_] := Module[{ok = TimeConstrained[okExpr, 60, "late"], verdict},
   verdict = Which[ok === "late", "NOT FINISHED in 60 s", TrueQ[ok], "verified", True, "FAILS"];
   AppendTo[results, {id, what, verdict}]; Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
zeroFQ[x_, assum_] := Union[Flatten[{FullSimplify[x, assum]}]] === {0};
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];   (* gamma^I *)
gCh = I gam[[1]] . gam[[2]] . gam[[3]] . gam[[4]];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;

(* A WARNING ABOUT NAMES.  In the Wolfram Language the variable of a Sum or a Table is a global symbol that is given
   values while the sum runs.  If a coordinate has the same name (for example r), then "D[f, r]" inside the sum
   becomes "D[f, 2]", which is an error.  The first version of this program did exactly that (iterators r and m,
   coordinate r, mass function m) and ran past the limit of 360 seconds.  All iterators below therefore carry names
   that are never used for a coordinate or a function: frame indices iI, iJ, iK, iL; coordinate indices mu, nu, la, rh, sg. *)
(* everything that follows from a tetrad e[[I, mu]] = e^I_mu in the coordinates X *)
geometry[e_, X_] := Module[{ei, g, gi, chr, om, omL, Om, riem, ric, scal, RmSpin, scalSpin, ein},
  ei = Simplify[Inverse[e]]; g = Simplify[Transpose[e] . eta . e]; gi = Simplify[Inverse[g]];
  chr = Simplify[Table[(1/2) Sum[gi[[la, rh]] (D[g[[rh, mu]], X[[nu]]] + D[g[[rh, nu]], X[[mu]]] - D[g[[mu, nu]], X[[rh]]]), {rh, 4}], {la, 4}, {mu, 4}, {nu, 4}]];   (* Gamma^la_{mu nu} *)
  om = Simplify[Table[-Sum[ei[[nu, iJ]] (D[e[[iI, nu]], X[[mu]]] - Sum[chr[[la, nu, mu]] e[[iI, la]], {la, 4}]), {nu, 4}], {iI, 4}, {iJ, 4}, {mu, 4}]];           (* omega^I_{J mu} *)
  omL = Table[Sum[eta[[iI, iK]] om[[iK, iJ, mu]], {iK, 4}], {iI, 4}, {iJ, 4}, {mu, 4}];
  Om = Simplify[Table[(1/4) Sum[omL[[iI, iJ, mu]] gam[[iI]] . gam[[iJ]], {iI, 4}, {iJ, 4}], {mu, 4}]];
  riem = Table[D[chr[[rh, sg, nu]], X[[mu]]] - D[chr[[rh, sg, mu]], X[[nu]]] + Sum[chr[[rh, mu, la]] chr[[la, sg, nu]] - chr[[rh, nu, la]] chr[[la, sg, mu]], {la, 4}], {rh, 4}, {sg, 4}, {mu, 4}, {nu, 4}];
  ric = Simplify[Table[Sum[riem[[rh, sg, rh, nu]], {rh, 4}], {sg, 4}, {nu, 4}]];
  scal = Simplify[Sum[gi[[sg, nu]] ric[[sg, nu]], {sg, 4}, {nu, 4}]];
  RmSpin = Table[D[om[[iI, iJ, nu]], X[[mu]]] - D[om[[iI, iJ, mu]], X[[nu]]] + Sum[om[[iI, iK, mu]] om[[iK, iJ, nu]] - om[[iI, iK, nu]] om[[iK, iJ, mu]], {iK, 4}], {iI, 4}, {iJ, 4}, {mu, 4}, {nu, 4}];
  scalSpin = Simplify[Sum[ei[[mu, iI]] ei[[nu, iJ]] Sum[eta[[iJ, iL]] RmSpin[[iI, iL, mu, nu]], {iL, 4}], {iI, 4}, {iJ, 4}, {mu, 4}, {nu, 4}]];
  ein = Simplify[ric - (1/2) g scal];
  <|"ei" -> ei, "g" -> g, "gi" -> gi, "chr" -> chr, "Om" -> Om, "R" -> scal, "Rspin" -> scalSpin, "G" -> ein, "omL" -> omL|>];
(* the two sides of the formula for the square of the Dirac operator *)
squareCheck[geo_, X_, assum_] := Module[{psi, ei = geo["ei"], gi = geo["gi"], chr = geo["chr"], Om = geo["Om"], dirac, Dpsi, lhs, rhs},
  psi = Table[fpsi[iK] @@ X, {iK, 4}];
  dirac[u_] := Sum[ei[[mu, iI]] gam[[iI]] . (D[u, X[[mu]]] + Om[[mu]] . u), {iI, 4}, {mu, 4}];
  Dpsi = Table[D[psi, X[[nu]]] + Om[[nu]] . psi, {nu, 4}];
  lhs = dirac[dirac[psi]];
  rhs = Sum[gi[[mu, nu]] (D[Dpsi[[nu]], X[[mu]]] + Om[[mu]] . Dpsi[[nu]] - Sum[chr[[la, nu, mu]] Dpsi[[la]], {la, 4}]), {mu, 4}, {nu, 4}] - (geo["R"]/4) psi;
  zeroFQ[lhs - rhs, assum]];

(* ======================= (A) the flat FLRW universe ======================= *)
XA = {t, x1, x2, x3};
geoA = geometry[DiagonalMatrix[{1, a[t], a[t], a[t]}], XA];
hub = a'[t]/a[t];
record["M1A", "FLRW: scalar curvature from the spin connection = from the Christoffel symbols = -6 (a''/a + a'^2/a^2)",
  zeroQ[geoA["R"] - geoA["Rspin"]] && zeroQ[geoA["R"] + 6 (a''[t]/a[t] + hub^2)]];
record["M2A", "FLRW: (gamma.D)^2 psi = g^{mu nu} (covariant second derivative) psi - (R/4) psi for an arbitrary spinor field", squareCheck[geoA, XA, a[t] > 0]];
record["M3", "FLRW: G_tt = 3 H^2, G_jj = -(2 a a'' + a'^2), G off-diagonal = 0 (Friedmann: 3 H^2 = kappa rho, 2 a''/a + H^2 = -kappa P)",
  zeroQ[geoA["G"][[1, 1]] - 3 hub^2] && zeroQ[Table[geoA["G"][[nu, nu]] + (2 a[t] a''[t] + a'[t]^2), {nu, 2, 4}]] &&
  zeroQ[geoA["G"] - DiagonalMatrix[Diagonal[geoA["G"]]]]];
(* M4: the homogeneous classical dark spinor *)
Module[{Om = geoA["Om"], ei = geoA["ei"], psi, psib, V, X8, rules, rho, P, spinPart, mds, GP, g0 = kp[gam[[1]], id2]},
  spinPart = Sum[ei[[mu, iI]] (gam[[iI]] . Om[[mu]] + Om[[mu]] . gam[[iI]]), {iI, 4}, {mu, 4}];
  psi = Table[pcomp[iK][t], {iK, 8}]; psib = Table[qcomp[iK][t], {iK, 8}];           (* Psi and Psi^dagger as independent functions *)
  X8 = Table[(psib . g0) . kp[I gCh, s[[iK]]] . psi, {iK, 3}];
  V = mds (psib . g0) . psi - (GP/2) Sum[X8[[iK]]^2, {iK, 3}];
  (* field equations from L = a^3 [ (i/2)(Psi^dag dPsi - dPsi^dag Psi) - V ]:  i (d_t + 3H/2) Psi = dV/dPsi^dag,  -i (d_t + 3H/2) Psi^dag = dV/dPsi *)
  rules = Join[Table[pcomp[iK]'[t] -> -(3/2) hub pcomp[iK][t] - I D[V, qcomp[iK][t]], {iK, 8}], Table[qcomp[iK]'[t] -> -(3/2) hub qcomp[iK][t] + I D[V, pcomp[iK][t]], {iK, 8}]];
  rho = V; P = Sum[qcomp[iK][t] D[V, qcomp[iK][t]], {iK, 8}] - V;
  record["M4", "FLRW: the spin connection drops out of the Lagrangian of a homogeneous dark spinor; with rho = V and P = Psibar dV/dPsibar - V the field equation gives d(rho)/dt = -3 H (rho + P), and d(a^3 Psi^dag Psi)/dt = 0",
   zeroQ[spinPart] && zeroQ[(D[rho, t] /. rules) + 3 hub (rho + P)] && zeroQ[D[a[t]^3 psib . psi, t] /. rules]]];

Module[{Om = geoA["Om"], ei = geoA["ei"], g = geoA["g"], e = DiagonalMatrix[{1, a[t], a[t], a[t]}], psi, psib, bar, V, X8, rules, mds, GP,
   g0 = kp[gam[[1]], id2], gLow, gUp, DPsi, DBar, Lag, T, dVdbar, target},
  psi = Table[pcomp[iK][t], {iK, 8}]; psib = Table[qcomp[iK][t], {iK, 8}]; bar = psib . g0;         (* Psi, Psi^dagger, Psibar *)
  X8 = Table[bar . kp[I gCh, s[[iK]]] . psi, {iK, 3}];
  V = mds bar . psi - (GP/2) Sum[X8[[iK]]^2, {iK, 3}];
  rules = Join[Table[pcomp[iK]'[t] -> -(3/2) hub pcomp[iK][t] - I D[V, qcomp[iK][t]], {iK, 8}], Table[qcomp[iK]'[t] -> -(3/2) hub qcomp[iK][t] + I D[V, pcomp[iK][t]], {iK, 8}]];
  gLow = Table[Sum[e[[iI, mu]] eta[[iI, iI]] kp[gam[[iI]], id2], {iI, 4}], {mu, 4}];                 (* gamma_mu = e^I_mu gamma_I *)
  gUp = Table[Sum[ei[[mu, iI]] kp[gam[[iI]], id2], {iI, 4}], {mu, 4}];                                (* gamma^mu = e_I^mu gamma^I *)
  DPsi = Table[D[psi, XA[[mu]]] + kp[Om[[mu]], id2] . psi, {mu, 4}];
  DBar = Table[D[bar, XA[[mu]]] - bar . kp[Om[[mu]], id2], {mu, 4}];
  Lag = (I/2) Sum[bar . gUp[[mu]] . DPsi[[mu]] - DBar[[mu]] . gUp[[mu]] . psi, {mu, 4}] - V;
  T = Table[(I/4) (bar . gLow[[mu]] . DPsi[[nu]] + bar . gLow[[nu]] . DPsi[[mu]] - DBar[[mu]] . gLow[[nu]] . psi - DBar[[nu]] . gLow[[mu]] . psi) - g[[mu, nu]] Lag, {mu, 4}, {nu, 4}] /. rules;
  dVdbar = Sum[qcomp[iK][t] D[V, qcomp[iK][t]], {iK, 8}];                                             (* Psibar dV/dPsibar = Psi^dagger dV/dPsi^dagger *)
  target = DiagonalMatrix[{V, a[t]^2 (dVdbar - V), a[t]^2 (dVdbar - V), a[t]^2 (dVdbar - V)}];
  record["M4b", "FLRW: the general energy-momentum tensor of the dark spinor gives T_tt = V, T_tj = 0, T_jk = a^2 delta_jk (Psibar dV/dPsibar - V) for the homogeneous field",
   zeroQ[T - target]]];

(* ======================= (B) the static, spherically symmetric space-time ======================= *)
XB = {t, r, th, ph};
assumB = {r > 0, 0 < th < Pi};
geoB = geometry[DiagonalMatrix[{Exp[Phi[r]], Exp[lam[r]], r, r Sin[th]}], XB];
record["M1B", "static metric: scalar curvature from the spin connection = from the Christoffel symbols", zeroFQ[geoB["R"] - geoB["Rspin"], assumB]];
record["M2B", "static metric: (gamma.D)^2 psi = g^{mu nu} (covariant second derivative) psi - (R/4) psi for an arbitrary spinor field", squareCheck[geoB, XB, assumB]];
Module[{psi = Table[fpsi[iK][t, r, th, ph], {iK, 4}], ei = geoB["ei"], Om = geoB["Om"], dirac, target},
  dirac = Sum[ei[[mu, iI]] gam[[iI]] . (D[psi, XB[[mu]]] + Om[[mu]] . psi), {iI, 4}, {mu, 4}];
  target = Exp[-Phi[r]] gam[[1]] . D[psi, t] + Exp[-lam[r]] gam[[2]] . (D[psi, r] + (1/r + Phi'[r]/2) psi) +
     (1/r) gam[[3]] . (D[psi, th] + (Cot[th]/2) psi) + (1/(r Sin[th])) gam[[4]] . D[psi, ph];
  record["M5", "static metric: Dirac operator = gamma^0 e^-Phi d_t + gamma^1 e^-lam (d_r + 1/r + Phi'/2) + gamma^2 (1/r)(d_th + cot(th)/2) + gamma^3 d_ph/(r sin th)",
   zeroFQ[dirac - target, assumB]]];
Module[{Gmix, sub, kap = 8 Pi GN, tov, GttMix, GrrMix, GthMix},
  Gmix = Simplify[geoB["gi"] . geoB["G"]];                                (* G^mu_nu *)
  sub = {lam -> Function[rr, -(1/2) Log[1 - 2 GN mass[rr]/rr]]};          (* exp(-2 lam) = 1 - 2 GN m/r; the mass function m(r) is written mass[r] *)
  GttMix = Simplify[Gmix[[1, 1]] /. sub]; GrrMix = Simplify[Gmix[[2, 2]] /. sub]; GthMix = Simplify[Gmix[[3, 3]] /. sub];
  (* the equations of hydrostatic equilibrium *)
  tov = {mass'[r] -> 4 Pi r^2 rhoE[r], Phi'[r] -> GN (mass[r] + 4 Pi r^3 PE[r])/(r (r - 2 GN mass[r]))};
  record["M6", "static metric with exp(-2 lam) = 1 - 2 GN m/r: G^t_t = 2 GN m'/r^2; G^r_r = -kappa P is Phi' = GN (m + 4 pi r^3 P)/(r (r - 2 GN m)); then G^th_th = G^ph_ph = -kappa P follows from P' = -(rho + P) Phi'",
   zeroQ[GttMix - 2 GN mass'[r]/r^2] &&
   zeroQ[(GrrMix + kap PE[r]) /. tov] &&
   zeroQ[((GthMix + kap PE[r]) /. {Phi''[r] -> D[tov[[2, 2]], r]}) //. Join[tov, {PE'[r] -> -(rhoE[r] + PE[r]) tov[[2, 2]]}]] &&
   zeroQ[Simplify[Gmix[[4, 4]] - Gmix[[3, 3]]]] && zeroQ[Gmix - DiagonalMatrix[Diagonal[Gmix]]]]];

Export["reports/gravity/metrics_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/gravity/metrics_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN gravity_metrics_wolfram -->
Execution record of the program `gravity_metrics_wolfram`:

```
program         gravity_metrics_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_gravity_metrics.wls
started (UTC)   2026-12-05T13:47:38Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    10
output sha256   d31823aa3190bf8c6eae192ee8c9e7c7715061534ac391901ad97b20ca0a154a
```

Complete output of this execution (standard output and error output):

~~~~
M1A  verified  FLRW: scalar curvature from the spin connection = from the Christoffel symbols = -6 (a''/a + a'^2/a^2)
M2A  verified  FLRW: (gamma.D)^2 psi = g^{mu nu} (covariant second derivative) psi - (R/4) psi for an arbitrary spinor field
M3   verified  FLRW: G_tt = 3 H^2, G_jj = -(2 a a'' + a'^2), G off-diagonal = 0 (Friedmann: 3 H^2 = kappa rho, 2 a''/a + H^2 = -kappa P)
M4   verified  FLRW: the spin connection drops out of the Lagrangian of a homogeneous dark spinor; with rho = V and P = Psibar dV/dPsibar - V the field equation gives d(rho)/dt = -3 H (rho + P), and d(a^3 Psi^dag Psi)/dt = 0
M4b  verified  FLRW: the general energy-momentum tensor of the dark spinor gives T_tt = V, T_tj = 0, T_jk = a^2 delta_jk (Psibar dV/dPsibar - V) for the homogeneous field
M1B  verified  static metric: scalar curvature from the spin connection = from the Christoffel symbols
M2B  verified  static metric: (gamma.D)^2 psi = g^{mu nu} (covariant second derivative) psi - (R/4) psi for an arbitrary spinor field
M5   verified  static metric: Dirac operator = gamma^0 e^-Phi d_t + gamma^1 e^-lam (d_r + 1/r + Phi'/2) + gamma^2 (1/r)(d_th + cot(th)/2) + gamma^3 d_ph/(r sin th)
M6   verified  static metric with exp(-2 lam) = 1 - 2 GN m/r: G^t_t = 2 GN m'/r^2; G^r_r = -kappa P is Phi' = GN (m + 4 pi r^3 P)/(r (r - 2 GN m)); then G^th_th = G^ph_ph = -kappa P follows from P' = -(rho + P) Phi'
written reports/gravity/metrics_wolfram.tsv
~~~~
<!-- GQ:END -->

### 6.5 The Wolfram program `check_torsion.wls` (checks T0a to T7)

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

### 6.6 The Rust program `gravity`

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

### 6.7 The Python program `gravity.py`

<!-- GQ:FILE code/python/gravity.py -->
File `code/python/gravity.py`:

```
lines    323
bytes    15305
sha256   150c8ae1b77b88a43ac31523daa8b2c7987cf9ab05f09daa4f1b55f2170f4ee4
```

~~~~
#!/usr/bin/env python3
"""
gravity.py -- PROJECT gq, item [7](v): independent check of the Rust program
"gravity" (the superfluid of pairs of dark spinors in the flat FLRW universe and
in a static ball in hydrostatic equilibrium).

THE MATTER (units c = hbar = 1, k_max = 1; the same formulas as the Rust program).
    eps(k) = sqrt(k^2 + m_star^2), xi-+ = eps -+ mu, E-+ = sqrt(xi-+^2 + Delta^2),
    I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk,
    gap equation   1/G_pair = I[1/E- + 1/E+]                     -> Delta_0(mu)
    pressure       P = 4 I[theta(k_F - k)(mu - eps)] - V_HS(Delta_0),
                   V_HS = Delta^2/G_pair - 2 I[(E- - |xi-|) + (E+ - xi+)]
    density        n = 2 I[(1 - xi-/E-) - (1 - xi+/E+)]
    energy density rho = mu n - P;   w = P/rho
(A) FLRW: H^2 = (kappa/3) rho and n a^3 = constant, so a = (n_ref/n)^(1/3) and the
    time between two values of mu is  t = Int (dn/dmu)/(3 n) / sqrt(rho/3) dmu
    (unit 1/(sqrt(kappa) k_max^2)).
(B) the static ball: dm/dr = 4 pi r^2 rho, dmu/dr = -mu (m + 4 pi r^3 P)/(r (r - 2 m))
    (units r: 1/(sqrt(G) k_max^2), m: 1/(G^(3/2) k_max^2)); with mu as independent
    variable, mu(s) = m_star + (mu_c - m_star)(1 - s^2)^2, and x = r^2, y = m/r^3:
    dx/dmu = -2 (1 - 2xy)/(mu (y + 4 pi P)),
    dy/dmu = -(4 pi rho - 3y)(1 - 2xy)/(mu x (y + 4 pi P)),
    centre: x = 0, y = (4 pi/3) rho_c, dy/dmu = (4 pi/5) mu_c dn/dmu.

METHODS, CHOSEN TO DIFFER FROM THE RUST PROGRAM
    quadrature     Gauss-Legendre, 96 nodes on each side of the Fermi momentum, in
                   the variable tau with k = k_F -+ (Delta/v_F) sinh(tau), which
                   resolves the Fermi surface for any gap (Rust: Simpson's rule in
                   the same variable, 4000 intervals)
    table          uniform in u = sqrt(mu - m_star) with 240 intervals, cubic
                   Hermite interpolation; the derivative of P is exact,
                   dP/du = 2 u n (Rust: 600 intervals, four-point polynomial)
    time (A)       Gauss-Legendre in mu, with dn/dmu from differences of direct
                   evaluations (Rust: Simpson's rule on its table)
    ball (B)       the trapezoidal rule (the implicit second-order Adams-Moulton
                   method), each step solved by Newton's method, with N and 2N
                   steps and extrapolation (Rust: BDF2).  No Runge-Kutta method.
USE:    python3 code/python/gravity.py          (standard library only)
        Run the Rust program first: this program reads reports/gravity/results_rust.tsv
        and compares its own numbers with it.
OUTPUT: reports/gravity/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

M_STAR, G_PAIR, MU_MAX, MU_REF = 0.428345287865, 12.0, 0.9, 0.6
NT = 240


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


XS, WS = gauss_legendre(96)
XT, WT = gauss_legendre(24)


def integral3(f, mu, d=0.0):
    """(1/(2 pi^2)) Int_0^1 k^2 f(k) dk, split at the Fermi momentum k_F.

    For a gap d > 0 the integrand varies within |k - k_F| ~ d/v_F (v_F = k_F/mu); the rule is then applied in the
    variable tau with k = k_F -+ width sinh(tau), width = d/v_F, in which the integrand is smooth for any d.
    The integrand f receives k and xi- = eps(k) - mu; xi- is computed without loss of digits near k_F from
    eps(k) - mu = (k - k_F)(k + k_F)/(eps(k) + mu), with k - k_F taken directly from the integration variable.
    """
    kf = math.sqrt(max(mu * mu - M_STAR ** 2, 0.0))
    width = d * mu / kf if d > 0.0 and kf > 0.0 else math.inf
    total = 0.0
    for length, sign in ((kf, -1.0), (1.0 - kf, 1.0)):
        if length <= 0.0:
            continue
        if math.isinf(width) or length / width < 1e-3:          # equal steps in k
            half = 0.5 * length
            for x, w in zip(XS, WS):
                dk = sign * half * (1 + x)
                k = kf + dk
                total += half * w * k * k * f(k, dk * (k + kf) / (eps(k) + mu) if kf > 0.0 else eps(k) - mu)
        else:
            half = 0.5 * math.asinh(length / width)
            for x, w in zip(XS, WS):
                tau = half * (1 + x)
                dk = sign * width * math.sinh(tau)
                k = kf + dk
                total += half * w * k * k * f(k, dk * (k + kf) / (eps(k) + mu)) * width * math.cosh(tau)
    return total / (2.0 * math.pi ** 2)


def eps(k):
    return math.hypot(k, M_STAR)


def gap(mu):
    """Root of the gap equation by bisection (0 if there is none above 1e-12)."""
    def rhs(d):
        return integral3(lambda k, xm: 1.0 / math.hypot(xm, d) + 1.0 / math.hypot(eps(k) + mu, d), mu, d)
    lo, hi = 1e-14, 2.0
    if rhs(lo) < 1.0 / G_PAIR:
        return 0.0
    for _ in range(100):
        mid = 0.5 * (lo + hi)
        if rhs(mid) > 1.0 / G_PAIR:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def micro(mu):
    """(gap, pressure, density) of the superfluid at the chemical potential mu."""
    if mu <= M_STAR:
        return 0.0, 0.0, 0.0
    d = gap(mu)
    kf = math.sqrt(mu * mu - M_STAR ** 2)
    p = 4.0 * integral3(lambda k, xm: -xm if xm < 0.0 else 0.0, mu)
    if d > 0.0:
        p -= d * d / G_PAIR - 2.0 * integral3(
            lambda k, xm: (math.hypot(xm, d) - abs(xm)) + (math.hypot(eps(k) + mu, d) - (eps(k) + mu)), mu, d)
        n = 2.0 * integral3(
            lambda k, xm: (1 - xm / math.hypot(xm, d)) - (1 - (eps(k) + mu) / math.hypot(eps(k) + mu, d)), mu, d)
    else:
        n = 2.0 * kf ** 3 / (3.0 * math.pi ** 2)
    return d, p, n


class Table:
    """The equation of state on a uniform grid of u = sqrt(mu - m_star), with cubic Hermite interpolation."""

    def __init__(self):
        self.du = math.sqrt(MU_MAX - M_STAR) / NT
        self.p, self.n = [], []
        for i in range(NT + 1):
            u = i * self.du
            _, p, n = micro(M_STAR + u * u)
            self.p.append(p)
            self.n.append(n)
        self.dp = [2.0 * i * self.du * self.n[i] for i in range(NT + 1)]            # dP/du = 2 u n, exact
        f, h = self.n, self.du
        self.dn = []                                                                # dn/du, five-point differences
        for i in range(NT + 1):
            j = min(max(i, 2), NT - 2)
            c = {0: (1, -8, 0, 8, -1), -1: (-3, -10, 18, -6, 1), -2: (-25, 48, -36, 16, -3),
                 1: (-1, 6, -18, 10, 3), 2: (3, -16, 36, -48, 25)}[i - j]
            self.dn.append(sum(ck * f[j - 2 + k] for k, ck in enumerate(c)) / (12.0 * h))

    def _hermite(self, v, dv, u):
        x = min(max(u / self.du, 0.0), float(NT))
        i = min(int(x), NT - 1)
        t = x - i
        h00, h10, h01, h11 = (1 + 2 * t) * (1 - t) ** 2, t * (1 - t) ** 2, t * t * (3 - 2 * t), t * t * (t - 1)
        val = h00 * v[i] + h10 * self.du * dv[i] + h01 * v[i + 1] + h11 * self.du * dv[i + 1]
        # derivative of the interpolant with respect to u
        d00, d10, d01, d11 = 6 * t * (t - 1), (1 - t) * (1 - 3 * t), 6 * t * (1 - t), t * (3 * t - 2)
        der = (d00 * v[i] + d01 * v[i + 1]) / self.du + d10 * dv[i] + d11 * dv[i + 1]
        return val, der

    def at(self, mu):
        """(P, n, dn/dmu) at mu."""
        u = math.sqrt(max(mu - M_STAR, 0.0))
        p, _ = self._hermite(self.p, self.dp, u)
        n, dndu = self._hermite(self.n, self.dn, u)
        return p, n, (dndu / (2.0 * u) if u > 1e-9 else 0.0)


def rhs(tab, mu_c, s, x, y):
    """Derivative of (x, y) = (r^2, m/r^3) with respect to s."""
    q = 1.0 - s * s
    mu = M_STAR + (mu_c - M_STAR) * q * q
    dmuds = -4.0 * (mu_c - M_STAR) * s * q
    if dmuds == 0.0:
        return 0.0, 0.0
    p, n, dndmu = tab.at(mu)
    rho = mu * n - p
    den = mu * (y + 4.0 * math.pi * p)
    dxdmu = -2.0 * (1.0 - 2.0 * x * y) / den
    dydmu = -(4.0 * math.pi * rho - 3.0 * y) * (1.0 - 2.0 * x * y) / (den * x) if x > 1e-14 else 0.8 * math.pi * mu * dndmu
    return dxdmu * dmuds, dydmu * dmuds


def ball(tab, mu_c, nsteps):
    """Radius and mass of the ball with central chemical potential mu_c: trapezoidal rule with Newton's method."""
    h = 1.0 / nsteps
    pc, nc, dndmu_c = tab.at(mu_c)
    x, y = 0.0, 4.0 * math.pi * (mu_c * nc - pc) / 3.0
    fx, fy = 0.0, 0.0                                   # derivative at s = 0
    for i in range(1, nsteps + 1):
        s = i * h
        if i == 1:                                      # first guess from the series at the centre
            dmu = (mu_c - M_STAR) * ((1.0 - s * s) ** 2 - 1.0)
            xn, yn = -2.0 / (mu_c * (y + 4.0 * math.pi * pc)) * dmu, y + 0.8 * math.pi * mu_c * dndmu_c * dmu
        else:
            xn, yn = x + h * fx, y + h * fy
        for _ in range(60):                             # Newton: z = z_old + (h/2)(F_old + F(z))
            gx, gy = rhs(tab, mu_c, s, xn, yn)
            r0, r1 = xn - x - 0.5 * h * (fx + gx), yn - y - 0.5 * h * (fy + gy)
            hx, hy = 1e-7 * (abs(xn) + 1e-6), 1e-7 * (abs(yn) + 1e-6)
            ax, ay = rhs(tab, mu_c, s, xn + hx, yn)
            bx, by = rhs(tab, mu_c, s, xn, yn + hy)
            j00, j10 = 1.0 - 0.5 * h * (ax - gx) / hx, -0.5 * h * (ay - gy) / hx
            j01, j11 = -0.5 * h * (bx - gx) / hy, 1.0 - 0.5 * h * (by - gy) / hy
            det = j00 * j11 - j01 * j10
            dx, dy = (r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det
            xn, yn = xn - dx, yn - dy
            if abs(dx) <= 1e-15 * (abs(xn) + 1e-12) and abs(dy) <= 1e-15 * (abs(yn) + 1e-12):
                break
        x, y = xn, yn
        fx, fy = rhs(tab, mu_c, s, x, y)
    r = math.sqrt(x)
    return r, y * r ** 3


def ball_extrapolated(tab, mu_c, n0=400):
    r1, m1 = ball(tab, mu_c, n0)
    r2, m2 = ball(tab, mu_c, 2 * n0)
    return (4.0 * r2 - r1) / 3.0, (4.0 * m2 - m1) / 3.0


def flrw_time(mu_a, mu_b):
    """Time from mu_a down to mu_b < mu_a, by Gauss-Legendre in mu with direct evaluations of the equation of state."""
    half, mid = 0.5 * (mu_a - mu_b), 0.5 * (mu_a + mu_b)
    h = 2e-4
    total = 0.0
    for x, w in zip(XT, WT):
        mu = mid + half * x
        _, p, n = micro(mu)
        dndmu = (micro(mu + h)[2] - micro(mu - h)[2]) / (2.0 * h)
        total += w * (dndmu / (3.0 * n)) / math.sqrt((mu * n - p) / 3.0)
    return half * total


def main():
    root = Path(__file__).resolve().parents[2] / "reports" / "gravity"
    rust = {}
    with open(root / "results_rust.tsv", encoding="utf-8") as fh:
        for line in fh.read().splitlines()[1:]:
            k, v = line.split("\t")
            rust[k] = float(v)
    rows, worst = [], 0.0

    def compare(name, value, rust_name, tol):
        nonlocal worst
        rel = abs(value / rust[rust_name] - 1.0)
        worst = max(worst, rel / tol)
        rows.append((name, value))
        rows.append((name + ": relative difference from the Rust program", rel))

    # (A) FLRW
    _, p_ref, n_ref = micro(MU_REF)
    for mu in (0.9, 0.8, 0.7, 0.5, 0.45, 0.435):
        _, p, n = micro(mu)
        compare(f"FLRW: scale factor a at mu_N = {mu}", (n_ref / n) ** (1.0 / 3.0), f"FLRW: scale factor a at mu_N = {mu}", 1e-7)
        compare(f"FLRW: w_E at mu_N = {mu}", p / (mu * n - p), f"FLRW: w_E at mu_N = {mu}", 1e-6)
    compare("FLRW: time from mu_N = 0.8 to 0.6", flrw_time(0.8, 0.6), "FLRW: time from mu_N = 0.8 to 0.6 (unit 1/(sqrt(kappa) k_max^2))", 1e-5)
    compare("FLRW: time from mu_N = 0.6 to 0.5", flrw_time(0.6, 0.5), "FLRW: time from mu_N = 0.6 to 0.5", 1e-5)
    compare("FLRW: time from mu_N = 0.5 to 0.45", flrw_time(0.5, 0.45), "FLRW: time from mu_N = 0.5 to 0.45", 1e-5)
    # (B) the static ball
    tab = Table()
    for mu_c in (0.5, 0.6, 0.7):
        r, m = ball_extrapolated(tab, mu_c)
        compare(f"ball, mu_c = {mu_c}: radius R", r, f"ball, paired, mu_c = {mu_c}: radius R (unit 1/(sqrt(G) k_max^2))", 1e-6)
        compare(f"ball, mu_c = {mu_c}: mass M", m, f"ball, paired, mu_c = {mu_c}: mass M (unit 1/(G^(3/2) k_max^2))", 1e-6)
    # the maximum mass: golden-section search for the largest M(mu_c) in [0.45, 0.9]
    lo, hi, gr = 0.45, 0.9, (math.sqrt(5.0) - 1.0) / 2.0
    c, d = hi - gr * (hi - lo), lo + gr * (hi - lo)
    fc, fd = ball_extrapolated(tab, c, 200)[1], ball_extrapolated(tab, d, 200)[1]
    for _ in range(40):
        if fc > fd:
            hi, d, fd = d, c, fc
            c = hi - gr * (hi - lo)
            fc = ball_extrapolated(tab, c, 200)[1]
        else:
            lo, c, fc = c, d, fd
            d = lo + gr * (hi - lo)
            fd = ball_extrapolated(tab, d, 200)[1]
    mu_top = 0.5 * (lo + hi)
    r_top, m_top = ball_extrapolated(tab, mu_top, 400)
    compare("maximum mass, paired: M_max", m_top, "maximum mass, paired: M_max", 1e-7)
    compare("maximum mass, paired: radius", r_top, "maximum mass, paired: radius", 1e-5)
    rows.append(("maximum mass, paired: central mu_c", mu_top))
    rows.append(("maximum mass, paired: central mu_c, difference from the Rust program", abs(mu_top - rust["maximum mass, paired: central mu_c"])))

    # the units of the tables in ordinary units, for the example k_max = 1 GeV (everything scales as 1/k_max^2).
    # Constants (standard values): hbar c = 1.973269804e-16 GeV m; hbar = 6.582119569e-25 GeV s; 1 GeV/c^2 =
    # 1.78266192e-27 kg; Planck mass M_Pl = G_Newton^(-1/2) = 1.220890e19 GeV; solar mass 1.98841e30 kg.
    hbar_c_m, hbar_s, gev_kg, m_pl, m_sun = 1.973269804e-16, 6.582119569e-25, 1.78266192e-27, 1.220890e19, 1.98841e30
    unit_mass = m_pl ** 3 * gev_kg / m_sun                    # M_Pl^3/k_max^2 in solar masses, k_max = 1 GeV
    unit_len = m_pl * hbar_c_m / 1000.0                       # M_Pl/k_max^2 in km
    unit_time = m_pl / math.sqrt(8.0 * math.pi) * hbar_s      # 1/(sqrt(kappa_E) k_max^2) in seconds
    rows.append(("units for k_max = 1 GeV: unit of mass M_Pl^3/k_max^2 in solar masses", unit_mass))
    rows.append(("units for k_max = 1 GeV: unit of length M_Pl/k_max^2 in km", unit_len))
    rows.append(("units for k_max = 1 GeV: unit of time 1/(sqrt(kappa_E) k_max^2) in seconds", unit_time))
    rows.append(("for k_max = 1 GeV: maximum mass of the superfluid ball in solar masses", m_top * unit_mass))
    rows.append(("for k_max = 1 GeV: its radius in km", r_top * unit_len))

    ok = worst <= 1.0
    with open(root / "results_python.tsv", "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:86s} {v:.10f}" if abs(v) >= 1e-3 else f"{k:86s} {v:.4e}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"agrees with the Rust values within the stated tolerances (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN gravity_python -->
Execution record of the program `gravity_python`:

```
program         gravity_python
language        Python
command         timeout -k 10 360 python3 code/python/gravity.py
started (UTC)   2026-12-05T13:47:44Z
run time        3 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    54
output sha256   09fca6654e49176e0d68f6298db0d2b7c6a5fff72450b106da48f0748a6a44da
```

Complete output of this execution (standard output and error output):

~~~~
FLRW: scale factor a at mu_N = 0.9                                                     0.5845336400
FLRW: scale factor a at mu_N = 0.9: relative difference from the Rust program          6.8723e-13
FLRW: w_E at mu_N = 0.9                                                                0.2575524009
FLRW: w_E at mu_N = 0.9: relative difference from the Rust program                     8.7708e-14
FLRW: scale factor a at mu_N = 0.8                                                     0.6582755038
FLRW: scale factor a at mu_N = 0.8: relative difference from the Rust program          2.9865e-13
FLRW: w_E at mu_N = 0.8                                                                0.2160470919
FLRW: w_E at mu_N = 0.8: relative difference from the Rust program                     3.0778e-11
FLRW: scale factor a at mu_N = 0.7                                                     0.7751049399
FLRW: scale factor a at mu_N = 0.7: relative difference from the Rust program          1.3700e-13
FLRW: w_E at mu_N = 0.7                                                                0.1687325292
FLRW: w_E at mu_N = 0.7: relative difference from the Rust program                     6.4621e-11
FLRW: scale factor a at mu_N = 0.5                                                     1.6880597995
FLRW: scale factor a at mu_N = 0.5: relative difference from the Rust program          1.8691e-11
FLRW: w_E at mu_N = 0.5                                                                0.0544367390
FLRW: w_E at mu_N = 0.5: relative difference from the Rust program                     9.6127e-10
FLRW: scale factor a at mu_N = 0.45                                                    3.3703468037
FLRW: scale factor a at mu_N = 0.45: relative difference from the Rust program         5.8155e-10
FLRW: w_E at mu_N = 0.45                                                               0.0190615582
FLRW: w_E at mu_N = 0.45: relative difference from the Rust program                    1.5229e-08
FLRW: scale factor a at mu_N = 0.435                                                   6.2059618245
FLRW: scale factor a at mu_N = 0.435: relative difference from the Rust program        1.3553e-09
FLRW: w_E at mu_N = 0.435                                                              0.0061323507
FLRW: w_E at mu_N = 0.435: relative difference from the Rust program                   8.8725e-08
FLRW: time from mu_N = 0.8 to 0.6                                                      8.4036362866
FLRW: time from mu_N = 0.8 to 0.6: relative difference from the Rust program           7.0694e-08
FLRW: time from mu_N = 0.6 to 0.5                                                      23.2939651064
FLRW: time from mu_N = 0.6 to 0.5: relative difference from the Rust program           3.0195e-07
FLRW: time from mu_N = 0.5 to 0.45                                                     81.7583099508
FLRW: time from mu_N = 0.5 to 0.45: relative difference from the Rust program          2.8358e-07
ball, mu_c = 0.5: radius R                                                             15.9657625719
ball, mu_c = 0.5: radius R: relative difference from the Rust program                  8.8514e-10
ball, mu_c = 0.5: mass M                                                               1.2155212984
ball, mu_c = 0.5: mass M: relative difference from the Rust program                    5.4487e-10
ball, mu_c = 0.6: radius R                                                             10.2341551831
ball, mu_c = 0.6: radius R: relative difference from the Rust program                  8.5443e-11
ball, mu_c = 0.6: mass M                                                               1.1913306720
ball, mu_c = 0.6: mass M: relative difference from the Rust program                    1.2927e-09
ball, mu_c = 0.7: radius R                                                             7.9737173229
ball, mu_c = 0.7: radius R: relative difference from the Rust program                  1.0903e-10
ball, mu_c = 0.7: mass M                                                               1.0844288090
ball, mu_c = 0.7: mass M: relative difference from the Rust program                    1.8377e-09
maximum mass, paired: M_max                                                            1.2406911107
maximum mass, paired: M_max: relative difference from the Rust program                 7.4182e-10
maximum mass, paired: radius                                                           13.4863973762
maximum mass, paired: radius: relative difference from the Rust program                4.4499e-08
maximum mass, paired: central mu_c                                                     0.5300513559
maximum mass, paired: central mu_c, difference from the Rust program                   9.0817e-09
units for k_max = 1 GeV: unit of mass M_Pl^3/k_max^2 in solar masses                   1.6315209639
units for k_max = 1 GeV: unit of length M_Pl/k_max^2 in km                             2.4091453710
units for k_max = 1 GeV: unit of time 1/(sqrt(kappa_E) k_max^2) in seconds             1.6030e-06
for k_max = 1 GeV: maximum mass of the superfluid ball in solar masses                 2.0242135569
for k_max = 1 GeV: its radius in km                                                    32.4906918103
AGREES WITH THE RUST PROGRAM: True
~~~~
<!-- GQ:END -->

### 6.8 The Wolfram program `gravity.wls` (the IDA solver and the figures)

<!-- GQ:FILE code/wolfram/gravity.wls -->
File `code/wolfram/gravity.wls`:

```
lines    170
bytes    15568
sha256   f1aa5da0fe3b74daeb59779c95eb0edffb29c4b6d5461ea9c5d9c9f0a0f9640f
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
   gravity.wls -- PROJECT gq, item [7](v): third, independent computation of the
   superfluid of pairs of dark spinors in the flat FLRW universe and in a static
   ball, and the three figures of this part of the project.

   THE MATTER (units c = hbar = 1, k_max = 1).  eps(k) = Sqrt[k^2 + mstar^2];
   xi-+ = eps -+ mu;  E-+ = Sqrt[xi-+^2 + Delta^2];  I[f] = (1/(2 Pi^2)) Int_0^1 k^2 f dk;
     gap equation  1/gpair = I[1/E- + 1/E+]                              -> Delta_0(mu)
     pressure      P = 4 I[theta(kF - k)(mu - eps)] - VHS(Delta_0),
                   VHS = Delta^2/gpair - 2 I[(E- - |xi-|) + (E+ - xi+)]
     density       n = 2 I[(1 - xi-/E-) - (1 - xi+/E+)];   energy density rho = mu n - P.
   The integrals are taken with NIntegrate.  Each is split into a part that is concentrated near the Fermi
   momentum kF, taken in the variable tau with k = kF -+ (Delta/vF) Sinh[tau], vF = kF/mu, on the two sides of
   kF (in this variable the integrand is smooth and bounded for any gap), and a smooth remainder taken in k.
   xi- = eps(k) - mu is computed without loss of digits from (k - kF)(k + kF)/(eps(k) + mu).
   (This arrangement differs from the Rust and Python programs, which integrate the whole integrand in tau.)
   (A) FLRW: a = (n_ref/n)^(1/3), a = 1 at mu = 0.6; time between two values of mu
       t = Int (dn/dmu)/(3 n) / Sqrt[rho/3] dmu   (unit 1/(Sqrt[kappa] k_max^2)).
   (B) The static ball (units r: 1/(Sqrt[G] k_max^2), m: 1/(G^(3/2) k_max^2)), with the independent variable s,
       mu(s) = mstar + (muc - mstar)(1 - s^2)^2, and the unknowns x = r^2, y = m/r^3:
       dx/dmu = -2 (1 - 2 x y)/(mu (y + 4 Pi P)),  dy/dmu = -(4 Pi rho - 3 y)(1 - 2 x y)/(mu x (y + 4 Pi P)).
       METHOD: NDSolve with Method -> "IDA", the variable-order, variable-step backward differentiation
       solver of the SUNDIALS library.  The integration starts at s = 0.002 with the series at the centre
       (x = x1 dmu, y = yc + y1 dmu; x1 = -2/(muc (yc + 4 Pi Pc)), yc = (4 Pi/3) rhoc, y1 = (4 Pi/5) muc dn/dmu).
   THE EQUATION OF STATE is tabulated by this program itself (61 points, uniform in u = Sqrt[mu - mstar]) and
   interpolated; nothing is taken from the other programs except, at the end, their results for the comparison
   and their tables for the curves of the figures.
   OUTPUT: reports/gravity/results_wolfram.tsv; figures/fig_flrw_superfluid.pdf (.png),
           figures/fig_mass_radius.pdf (.png), figures/fig_ball_profile.pdf (.png)
   RUN (after the Rust program, whose tables it reads for the curves):
        code/scripts/wolfram_run.sh code/wolfram/gravity.wls   (from the top folder of the repository)
   =========================================================================== *)
mstar = 0.428345287865; gpair = 12.; muMax = 0.9; muRef = 0.6;
eps[k_] := Sqrt[k^2 + mstar^2]; en[x_, d_] := Sqrt[x^2 + d^2];
kF[mu_] := Sqrt[mu^2 - mstar^2];
(* Each integral is split into a part that varies near the Fermi momentum and a smooth remainder.
   intTau[f, mu, d]: (1/(2 Pi^2)) Int_0^1 k^2 f[k, xi-] dk for an integrand that is concentrated near kF, taken in the
   variable tau with k = kF -+ w Sinh[tau], w = d/vF, on the two sides of kF (xi- from the identity given above);
   intK[f]: (1/(2 Pi^2)) Int_0^1 k^2 f[k] dk for a smooth integrand, taken in k. *)
intTau[f_, mu_, d_] := Module[{kf = kF[mu], w, side},
   w = d mu/kf;
   side[len_, sgn_] := NIntegrate[With[{dk = sgn w Sinh[tau]}, With[{k = kf + dk}, k^2 f[k, dk (k + kf)/(eps[k] + mu)] w Cosh[tau]]], {tau, 0, ArcSinh[len/w]},
      PrecisionGoal -> 11, AccuracyGoal -> Infinity, MaxRecursion -> 30, Method -> {"GlobalAdaptive", Method -> "GaussKronrodRule", "SymbolicProcessing" -> 0}];
   (side[kf, -1] + side[1 - kf, 1])/(2 Pi^2)];
intK[f_] := NIntegrate[k^2 f[k], {k, 0, 1}, PrecisionGoal -> 12, AccuracyGoal -> Infinity, Method -> {"GlobalAdaptive", "SymbolicProcessing" -> 0}]/(2 Pi^2);
(* gap equation: 1/E- is concentrated near kF, 1/E+ is smooth *)
gapRhs[d_?NumericQ, mu_] := intTau[Function[{k, xm}, 1/en[xm, d]], mu, d] + intK[Function[k, 1/en[eps[k] + mu, d]]];
(* the root is searched in the logarithm of the gap, because the gap spans many orders of magnitude *)
gapOf[mu_] := Module[{ld}, If[gapRhs[10.^-14, mu] < 1/gpair, 0.,
    Exp[ld /. FindRoot[gapRhs[Exp[ld], mu] == 1/gpair, {ld, Log[10.^-14], Log[2.]}, Method -> "Brent", AccuracyGoal -> 9, PrecisionGoal -> 12]]]];
pFree[mu_] := With[{kf = kF[mu]}, 4 NIntegrate[k^2 (mu - eps[k]), {k, 0, kf}, PrecisionGoal -> 13]/(2 Pi^2)];
micro[mu_] := Module[{d, p, n},
   If[mu <= mstar, Return[{0., 0., 0.}]];
   d = gapOf[mu];
   If[d > 0.,
    (* VHS = d^2/g - 2 I[(E- - |xi-|) + (E+ - xi+)]: the first term is concentrated near kF, the second is smooth *)
    (* E - |xi| is written as d^2/(E + |xi|), which is the same number without the loss of digits of a difference *)
    p = pFree[mu] - (d^2/gpair - 2 (intTau[Function[{k, xm}, d^2/(en[xm, d] + Abs[xm])], mu, d] + intK[Function[k, d^2/(en[eps[k] + mu, d] + eps[k] + mu)]]));
    (* n = 2 I[(1 - xi-/E-) - (1 - xi+/E+)] = 2 kF^3/(3 Pi^2) + 2 I[(1 - xi-/E-) - 2 theta(kF - k)] - 2 I[1 - xi+/E+] *)
    (* (1 - xi/E) - 2 theta(-xi) = sign(xi) (1 - |xi|/E) = sign(xi) d^2/(E (E + |xi|));  1 - xi+/E+ = d^2/(E+ (E+ + xi+)).
       (A first version of this line had the opposite sign; the comparison with the Rust program showed it at once.) *)
    n = 2 kF[mu]^3/(3 Pi^2) + 2 intTau[Function[{k, xm}, Sign[xm] d^2/(en[xm, d] (en[xm, d] + Abs[xm]))], mu, d] -
       2 intK[Function[k, With[{xp = eps[k] + mu}, d^2/(en[xp, d] (en[xp, d] + xp))]]],
    p = pFree[mu]; n = 2 kF[mu]^3/(3 Pi^2)];
   {d, p, n}];

(* ---- the table of the equation of state and its interpolation ---- *)
nT = 60; uMax = Sqrt[muMax - mstar];
tabEos = Table[With[{u = uMax i/nT}, Prepend[micro[mstar + u^2], u]], {i, 0, nT}];          (* {u, gap, P, n} *)
pInt = Interpolation[tabEos[[All, {1, 3}]], InterpolationOrder -> 5];
nInt = Interpolation[tabEos[[All, {1, 4}]], InterpolationOrder -> 5];
dInt = Interpolation[tabEos[[All, {1, 2}]], InterpolationOrder -> 3];
uOf[mu_] := Sqrt[Max[mu - mstar, 0.]];
pOf[mu_] := pInt[uOf[mu]]; nOf[mu_] := nInt[uOf[mu]]; dndmuOf[mu_] := nInt'[uOf[mu]]/(2 uOf[mu]);
rhoOf[mu_] := mu nOf[mu] - pOf[mu];
Print["equation of state tabulated: ", Length[tabEos], " points"];

(* ---- the results of the Rust program, for the comparison ---- *)
rust = Association[Rule @@@ Rest[Import["reports/gravity/results_rust.tsv", "TSV"]]];
rows = {}; worst = 0.;
compare[name_, value_, rustName_, tol_] := Module[{rel = Abs[value/rust[rustName] - 1]},
   worst = Max[worst, rel/tol]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": relative difference from the Rust program", rel}];
   Print[StringPadRight[name, 46], StringPadRight[ToString[value, InputForm], 22], " relative difference from the Rust program: ", ToString[rel, InputForm]]];

(* ---- (A) FLRW ---- *)
{dRef, pRef, nRef} = micro[muRef];
Do[Module[{d, p, n}, {d, p, n} = micro[mu];
   compare["FLRW: scale factor a at mu_N = " <> ToString[mu], (nRef/n)^(1/3), "FLRW: scale factor a at mu_N = " <> ToString[mu], 10.^-7];
   compare["FLRW: w_E at mu_N = " <> ToString[mu], p/(mu n - p), "FLRW: w_E at mu_N = " <> ToString[mu], 10.^-6]], {mu, {0.9, 0.8, 0.7, 0.5, 0.45, 0.435}}];
timeBetween[muA_, muB_] := NIntegrate[(dndmuOf[mu]/(3 nOf[mu]))/Sqrt[rhoOf[mu]/3], {mu, muB, muA}, PrecisionGoal -> 9];
compare["FLRW: time from mu_N = 0.8 to 0.6", timeBetween[0.8, 0.6], "FLRW: time from mu_N = 0.8 to 0.6 (unit 1/(sqrt(kappa) k_max^2))", 10.^-5];
compare["FLRW: time from mu_N = 0.6 to 0.5", timeBetween[0.6, 0.5], "FLRW: time from mu_N = 0.6 to 0.5", 10.^-5];
compare["FLRW: time from mu_N = 0.5 to 0.45", timeBetween[0.5, 0.45], "FLRW: time from mu_N = 0.5 to 0.45", 10.^-5];

(* ---- (B) the static ball with IDA ---- *)
ball[muc_?NumericQ] := Module[{pc = pOf[muc], nc = nOf[muc], dnc = dndmuOf[muc], rhoc, yc, x1, y1, s0 = 0.002, dmu0, muS, dmuS, sol, xx, yy, s, fx, fy},
   rhoc = muc nc - pc; yc = 4 Pi rhoc/3; x1 = -2/(muc (yc + 4 Pi pc)); y1 = (4 Pi/5) muc dnc;
   muS[sv_] := mstar + (muc - mstar) (1 - sv^2)^2; dmuS[sv_] := -4 (muc - mstar) sv (1 - sv^2);
   dmu0 = muS[s0] - muc;
   fx[sv_?NumericQ, xv_?NumericQ, yv_?NumericQ] := With[{mu = muS[sv]}, -2 (1 - 2 xv yv)/(mu (yv + 4 Pi pOf[mu])) dmuS[sv]];
   fy[sv_?NumericQ, xv_?NumericQ, yv_?NumericQ] := With[{mu = muS[sv]}, -(4 Pi rhoOf[mu] - 3 yv) (1 - 2 xv yv)/(mu xv (yv + 4 Pi pOf[mu])) dmuS[sv]];
   sol = NDSolve[{xx'[s] == fx[s, xx[s], yy[s]], yy'[s] == fy[s, xx[s], yy[s]], xx[s0] == x1 dmu0, yy[s0] == yc + y1 dmu0}, {xx, yy}, {s, s0, 1},
      Method -> "IDA", AccuracyGoal -> 12, PrecisionGoal -> 11, MaxSteps -> 200000];
   {Sqrt[xx[1.] /. First[sol]], (yy[1.] (xx[1.])^(3/2)) /. First[sol]}];
Do[Module[{r, m}, {r, m} = ball[muc];
   compare["ball, mu_c = " <> ToString[muc] <> ": radius R", r, "ball, paired, mu_c = " <> ToString[muc] <> ": radius R (unit 1/(sqrt(G) k_max^2))", 10.^-6];
   compare["ball, mu_c = " <> ToString[muc] <> ": mass M", m, "ball, paired, mu_c = " <> ToString[muc] <> ": mass M (unit 1/(G^(3/2) k_max^2))", 10.^-6]], {muc, {0.5, 0.6, 0.7}}];
massOf[muc_?NumericQ] := ball[muc][[2]];
Module[{mumax, mmax, muc},
  {mmax, mumax} = {#[[1]], muc /. #[[2]]} &[FindMaximum[massOf[muc], {muc, 0.51, 0.55}, AccuracyGoal -> 7, PrecisionGoal -> 7]];
  compare["maximum mass, paired: M_max", mmax, "maximum mass, paired: M_max", 10.^-6];
  AppendTo[rows, {"maximum mass, paired: central mu_c", mumax}];
  Print["maximum mass at mu_c = ", mumax]];
ok = worst <= 1.;
Print["AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/gravity/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"agrees with the Rust values within the stated tolerances (1 = yes)", If[ok, 1, 0]}}], "TSV"];

(* ---- the figures ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451];   (* colours that colour-blind readers can tell apart *)
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
(* figure 1: the equation of state along the expansion *)
flrw = numeric[Import["reports/gravity/flrw_superfluid_rust.tsv", "TSV"]];              (* mu, a, t, Delta, rho, P, w, cs2, ... *)
own = Table[Module[{d, p, n}, {d, p, n} = micro[mu]; {(nRef/n)^(1/3), p/(mu n - p)}], {mu, {0.9, 0.8, 0.7, 0.6, 0.5, 0.45, 0.435}}];
fig1 = Show[
   ListLogLinearPlot[{flrw[[All, {2, 7}]], flrw[[All, {2, 8}]]}, Joined -> True,
    PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed]},
    Frame -> True, PlotRange -> {{0.55, 12}, {0, 0.38}},
    FrameLabel -> {lab[Row[{"scale factor ", Subscript[it["a"], "FL"], "  (", Subscript[it["a"], "FL"], " = 1 at ", Subscript["\[Mu]", "N"], " = 0.6 ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], ")"}]], lab["equation of state and squared speed of sound"]},
    PlotLegends -> Placed[LineLegend[{lab[Row[{"equation of state ", Subscript[it["w"], "E"], " = ", Subscript[it["P"], "E"], "/", Subscript["\[Rho]", "E"]}]],
        lab[Row[{"squared speed of sound ", Subscript[it["c"], "s"]^2}]]}], {0.67, 0.8}], LabelStyle -> Directive[Black, 12], ImageSize -> 520],
   ListLogLinearPlot[own, PlotStyle -> Directive[Black, PointSize[0.018]], PlotMarkers -> {Automatic, 9}]];
Export["figures/fig_flrw_superfluid.pdf", fig1]; Export["figures/fig_flrw_superfluid.png", fig1, ImageResolution -> 200];
(* figure 2: mass and radius of the static balls *)
seq = numeric[Import["reports/gravity/tov_sequence_rust.tsv", "TSV"]];                  (* mu_c, rho_c, R, M, 2M/R, e^Phi_c, R_unp, M_unp, ... *)
ownBalls = Table[ball[muc], {muc, {0.5, 0.6, 0.7}}];
fig2 = Show[
   ListLinePlot[{seq[[All, {3, 4}]], seq[[All, {7, 8}]]}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed]},
    Frame -> True, PlotRange -> {{5, 30}, {0, 1.6}},
    FrameLabel -> {lab[Row[{"radius ", Subscript[it["R"], "ball"], "  [ ", Subscript[it["M"], "Pl"], "/", Subscript[Style["k", FontFamily -> "Helvetica"], "max"]^2, " ]"}]],
      lab[Row[{"mass ", Subscript[it["M"], "ball"], "  [ ", Subscript[it["M"], "Pl"]^3, "/", Subscript[Style["k", FontFamily -> "Helvetica"], "max"]^2, " ]"}]]},
    PlotLegends -> Placed[LineLegend[{lab["superfluid (paired)"], lab["unpaired gas of the same particles"]}], {0.42, 0.22}], LabelStyle -> Directive[Black, 12], ImageSize -> 520],
   ListPlot[ownBalls, PlotStyle -> Directive[Black, PointSize[0.018]]],
   (* the two maxima: open circles, each with its value *)
   Graphics[{Black, AbsoluteThickness[1.5], Circle[{rust["maximum mass, paired: radius"], rust["maximum mass, paired: M_max"]}, {0.32, 0.02}],
     Circle[{rust["maximum mass, unpaired: radius"], rust["maximum mass, unpaired: M_max"]}, {0.32, 0.02}],
     Text[lab["maximum " <> ToString[NumberForm[rust["maximum mass, paired: M_max"], {4, 3}]]], {rust["maximum mass, paired: radius"], rust["maximum mass, paired: M_max"] - 0.09}],
     Text[lab["maximum " <> ToString[NumberForm[rust["maximum mass, unpaired: M_max"], {4, 3}]]], {rust["maximum mass, unpaired: radius"], rust["maximum mass, unpaired: M_max"] + 0.075}]}]];
Export["figures/fig_mass_radius.pdf", fig2]; Export["figures/fig_mass_radius.png", fig2, ImageResolution -> 200];
(* figure 3: the inside of the benchmark ball (mu_c = 0.6) *)
prof = numeric[Import["reports/gravity/tov_profile_rust.tsv", "TSV"]];                  (* s, r, m, mu, Delta, P, rho *)
rB = prof[[-1, 2]]; mB = prof[[-1, 3]];
fig3 = ListLinePlot[{Transpose[{prof[[All, 2]]/rB, prof[[All, 5]]/prof[[1, 5]]}], Transpose[{prof[[All, 2]]/rB, prof[[All, 7]]/prof[[1, 7]]}], Transpose[{prof[[All, 2]]/rB, prof[[All, 3]]/mB}]},
   PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed]},
   Frame -> True, PlotRange -> {{0, 1}, {0, 1.05}},
   FrameLabel -> {lab[Row[{"radius ", it["r"], " / ", Subscript[it["R"], "ball"]}]], lab["fraction of the central (or total) value"]},
   PlotLegends -> Placed[LineLegend[{lab[Row[{"gap ", Subscript["\[CapitalDelta]", "0"], "(", it["r"], ") / ", Subscript["\[CapitalDelta]", "0"], "(0)"}]],
       lab[Row[{"energy density ", Subscript["\[Rho]", "E"], "(", it["r"], ") / ", Subscript["\[Rho]", "E"], "(0)"}]],
       lab[Row[{"enclosed mass ", Subscript[it["m"], "gr"], "(", it["r"], ") / ", Subscript[it["M"], "ball"]}]]}], {0.74, 0.5}], LabelStyle -> Directive[Black, 12], ImageSize -> 520];
Export["figures/fig_ball_profile.pdf", fig3]; Export["figures/fig_ball_profile.png", fig3, ImageResolution -> 200];
Print["written figures/fig_flrw_superfluid, fig_mass_radius, fig_ball_profile (.pdf and .png)"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN gravity_wolfram -->
Execution record of the program `gravity_wolfram`:

```
program         gravity_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/gravity.wls
started (UTC)   2026-12-05T13:47:47Z
run time        6 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    28
output sha256   96d70f05b3e6bbe3dda259afde4b217366accdeb9b794e7af96942271a39485c
```

Complete output of this execution (standard output and error output):

~~~~
equation of state tabulated: 61 points
FLRW: scale factor a at mu_N = 0.9            0.5845336399586989     relative difference from the Rust program: 6.862288515208093*^-13
FLRW: w_E at mu_N = 0.9                       0.25755240085062314    relative difference from the Rust program: 8.992806499463768*^-14
FLRW: scale factor a at mu_N = 0.8            0.658275503833104      relative difference from the Rust program: 2.978728375069295*^-13
FLRW: w_E at mu_N = 0.8                       0.21604709194635       relative difference from the Rust program: 3.078026722391769*^-11
FLRW: scale factor a at mu_N = 0.7            0.7751049398651064     relative difference from the Rust program: 1.3744561044859438*^-13
FLRW: w_E at mu_N = 0.7                       0.16873252921380405    relative difference from the Rust program: 6.462341772817126*^-11
FLRW: scale factor a at mu_N = 0.5            1.6880597995475513     relative difference from the Rust program: 1.8690826664169435*^-11
FLRW: w_E at mu_N = 0.5                       0.05443673902659816    relative difference from the Rust program: 9.61265289589619*^-10
FLRW: scale factor a at mu_N = 0.45           3.370346803717979      relative difference from the Rust program: 5.815488091087673*^-10
FLRW: w_E at mu_N = 0.45                      0.01906155823582082    relative difference from the Rust program: 1.5228598826411144*^-8
FLRW: scale factor a at mu_N = 0.435          6.205961824502685      relative difference from the Rust program: 1.3553603794846936*^-9
FLRW: w_E at mu_N = 0.435                     0.006132350652491055   relative difference from the Rust program: 8.872374301915897*^-8
FLRW: time from mu_N = 0.8 to 0.6             8.403636882967717      relative difference from the Rust program: 2.738953508441*^-10
FLRW: time from mu_N = 0.6 to 0.5             23.29397183131983      relative difference from the Rust program: 1.325064558077571*^-8
FLRW: time from mu_N = 0.5 to 0.45            81.7582921981355       relative difference from the Rust program: 6.64432404651194*^-8
ball, mu_c = 0.5: radius R                    15.965762878315294     relative difference from the Rust program: 2.0078921636468294*^-8
ball, mu_c = 0.5: mass M                      1.2155212787678946     relative difference from the Rust program: 1.5588460189341902*^-8
ball, mu_c = 0.6: radius R                    10.234155188840086     relative difference from the Rust program: 6.468618973798357*^-10
ball, mu_c = 0.6: mass M                      1.1913306636598706     relative difference from the Rust program: 5.716405571121186*^-9
ball, mu_c = 0.7: radius R                    7.973717324861048      relative difference from the Rust program: 1.3921330754840255*^-10
ball, mu_c = 0.7: mass M                      1.0844288057620426     relative difference from the Rust program: 1.1922935971853121*^-9
maximum mass, paired: M_max                   1.2406910899440684     relative difference from the Rust program: 1.600715238136985*^-8
maximum mass at mu_c = 0.5300507438060598
AGREES WITH THE RUST PROGRAM: True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_flrw_superfluid, fig_mass_radius, fig_ball_profile (.pdf and .png)
~~~~
<!-- GQ:END -->

**The message in this output.** When the kernel writes a PNG file of a figure it prints the message
"RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed." The kernel wants to
fetch an add-on for the metadata of images from the internet, and on the computer of the project the kernel is not
allowed to use the internet. The PNG files are written all the same; they and the PDF files of the three figures were
inspected by eye (the second and third figure were drawn again after the first inspection, because a legend covered
part of the curves). The numbers of the program are computed and printed before the message.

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

<!-- GQ:FILE code/python/md2tex.py -->
File `code/python/md2tex.py`:

```
lines    484
bytes    21866
sha256   ea54a98dbfa1b8e7992e734fcfd41439ab519225a42f142af241d107d478b18e
```

~~~~
#!/usr/bin/env python3
"""
md2tex.py  --  PROJECT gq: convert the Markdown of a gq document into LaTeX.

WHY THIS PROGRAM EXISTS
    Every document of project gq exists in three versions: Markdown (.md, the
    source that is written by hand), LaTeX (.tex) and PDF (.pdf, compiled from
    the .tex).  The converter pandoc is not installed on the project computer,
    so this small program does the conversion for the restricted Markdown that
    the gq documents use.  It uses the Python standard library only.

THE MARKDOWN THAT IS UNDERSTOOD (everything else is an error or plain text)
    line 1                 "# Title"                    -> the title
    lines "Author: ..."    and "Date: ..." right after  -> \\author, \\date
    "## ", "### ", "#### ", "##### "                    -> \\section ... \\paragraph
    a blank line                                        -> new paragraph
    $...$                  inline mathematics            (copied unchanged)
    $$ ... $$              displayed mathematics         -> \\[ ... \\]
                           (may span several lines; "$$" must start a line)
    \\begin{...} ... \\end{...} on lines of their own     (copied unchanged:
                           used for numbered or aligned equations)
    **bold**, *italic*, `code`   (a bold passage may contain $mathematics$ and `code`)
    "- " or "* " items     -> itemize (two-space indent = next level)
    "1. " items            -> enumerate
    pipe tables            | a | b |  with the line |---|---| under the header
                                                         -> longtable
    ``` fenced code ```    -> verbatim (short commands and outputs)
    ~~~~ fenced listing ~~~~  (four tildes, alone on the line, to open and to
                           close) -> a listing in small type with numbered
                           lines; lines that are too long are broken, and the
                           continuation is marked.  Used for the complete
                           source code of the programs and for their outputs.
    <!-- a comment -->     on a line of its own: left out (the program
                           fill_blocks.py uses such lines as markers)
    > quoted text          -> quote environment
    [text](url)            -> "text (url)"

    In ordinary text the characters  & % # _ { } ~ ^ \\  are escaped; inside
    mathematics nothing is changed.  Non-ASCII characters are allowed only if
    they are in the table UNICODE below, which maps them to LaTeX; any other
    non-ASCII character stops the conversion with an error message, so that
    nothing is silently lost.

USE
    python3 code/python/md2tex.py  input.md  output.tex
    Then compile with:  latexmk -pdf -interaction=nonstopmode output.tex
    (code/scripts/build_doc.sh does both and checks the log.)
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

PREAMBLE = r"""\documentclass[11pt,a4paper]{article}
\usepackage[T1]{fontenc}
\usepackage[utf8]{inputenc}
\usepackage{lmodern}
\usepackage[margin=2.2cm]{geometry}
\usepackage{amsmath,amssymb,amsfonts,mathrsfs,bm}
\usepackage{longtable,booktabs,array}
\usepackage{graphicx}
\usepackage{caption}
\usepackage{xcolor}
\usepackage[colorlinks=true,linkcolor=blue!50!black,urlcolor=blue!50!black]{hyperref}
\usepackage{fancyvrb}
\usepackage{fvextra}
\DefineVerbatimEnvironment{GQListing}{Verbatim}{fontsize=\footnotesize,frame=single,numbers=left,numbersep=4pt,xleftmargin=7mm,breaklines=true,breakanywhere=true}
\setlength{\parskip}{0.5ex}
\setlength{\parindent}{0pt}
\setlength{\emergencystretch}{3em}
\setcounter{tocdepth}{2}
\renewcommand{\arraystretch}{1.25}
"""

# Non-ASCII characters that may appear in ordinary text, and their LaTeX.
UNICODE = {
    "\u2014": "---", "\u2013": "--", "\u2019": "'", "\u2018": "`", "\u201c": "``", "\u201d": "''",
    "\u00d7": r"$\times$", "\u2192": r"$\to$", "\u2264": r"$\le$", "\u2265": r"$\ge$", "\u2248": r"$\approx$",
    "\u2026": r"\ldots{}", "\u00e9": r"\'e", "\u00e8": r"\`e", "\u00f6": r"\"o", "\u00fc": r"\"u", "\u00e4": r"\"a",
    "\u0141": r"\L{}", "\u0142": r"\l{}", "\u0144": r"\'n", "\u00f3": r"\'o", "\u00b0": r"$^\circ$", "\u00b1": r"$\pm$",
}

TEXT_ESCAPES = {
    "\\": r"\textbackslash{}", "&": r"\&", "%": r"\%", "#": r"\#", "_": r"\_",
    "{": r"\{", "}": r"\}", "~": r"\textasciitilde{}", "^": r"\textasciicircum{}",
}


class ConversionError(Exception):
    """Raised for Markdown that this converter does not understand."""


def escape_text(s: str, where: str) -> str:
    """Escape LaTeX specials in ordinary text and translate allowed Unicode."""
    out = []
    for ch in s:
        if ch in TEXT_ESCAPES:
            out.append(TEXT_ESCAPES[ch])
        elif ord(ch) < 128:
            out.append(ch)
        elif ch in UNICODE:
            out.append(UNICODE[ch])
        else:
            raise ConversionError(f"non-ASCII character {ch!r} (U+{ord(ch):04X}) in text at {where}; "
                                  "write it in LaTeX or add it to UNICODE")
    return "".join(out)


def inline(s: str, where: str) -> str:
    """Convert inline Markdown to LaTeX.

    The text is cut into pieces: inline mathematics $...$ and code `...` are
    copied (code is escaped and put in \\texttt); the rest is ordinary text in
    which **bold**, *italic* and [text](url) are translated and specials are
    escaped.
    """
    # A displayed formula $$...$$ that stands inside an item of a list reaches this function as part of the
    # text of the item.  It must be taken as one piece: if only $...$ were looked for, the second dollar sign
    # of its opening would be paired with the first of its closing, and every formula after it in the same
    # item would be taken for text and escaped (this happened in one item of one document until 5 December 2026).
    pieces = re.split(r"(\$\$.+?\$\$|\$[^$]+\$|`[^`]+`)", s)
    out = []
    bold = False        # ** ... ** may enclose mathematics and code, so the state is kept across the pieces
    for p in pieces:
        if not p:
            continue
        if p.startswith("$") and p.endswith("$") and len(p) >= 2:
            out.append(p)                                   # mathematics: unchanged
        elif p.startswith("`") and p.endswith("`"):
            # code (file names, commands): allow a line break after "_" and "/"
            # inside code a dollar sign is a literal character (as in "$InstallationDirectory"), never mathematics;
            # two hyphens stay two hyphens (as in "--release") and are not joined into a dash
            code = (escape_text(p[1:-1], where).replace("$", r"\$").replace("--", "-{}-")
                    .replace(r"\_", r"\_\allowbreak{}").replace("/", r"/\allowbreak{}"))
            out.append(r"\texttt{" + code + "}")
        else:
            for i, seg in enumerate(p.split("**")):
                if i > 0:
                    out.append("}" if bold else r"\textbf{")
                    bold = not bold
                out.append(text_markup(seg, where))
    if bold:
        raise ConversionError(f"a bold passage is opened with ** and not closed at {where}: {s[:80]}")
    return "".join(out)


def text_markup(p: str, where: str) -> str:
    """Bold, italic and links in a piece of text that has no math or code."""
    parts = re.split(r"(\[[^\]]+\]\([^)]+\))", p)
    out = []
    for q in parts:
        m = re.fullmatch(r"\[([^\]]+)\]\(([^)]+)\)", q)
        # a link only if the target looks like an address (as "https://..." or "docs/x.pdf");
        # text such as "item [7](iv)" is not a link
        if m and not re.search(r"://|/|\.[A-Za-z]{2,4}$", m.group(2)):
            m = None
        if m:
            out.append(text_markup(m.group(1), where) + r" (\url{" + m.group(2) + "})")
            continue
        # mark ** ** and * * with private characters, then escape and expand them
        q = re.sub(r"\*\*(.+?)\*\*", lambda mm: "\x01" + mm.group(1) + "\x02", q)
        q = re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", lambda mm: "\x03" + mm.group(1) + "\x04", q)
        out.append(escape_marked(q, where))
    return "".join(out)


def escape_marked(q: str, where: str) -> str:
    """Escape text that contains the private markers \\x01..\\x04 for bold/italic."""
    out = []
    for ch in q:
        if ch == "\x01":
            out.append(r"\textbf{")
        elif ch == "\x03":
            out.append(r"\emph{")
        elif ch in ("\x02", "\x04"):
            out.append("}")
        else:
            out.append(escape_text(ch, where))
    return "".join(out)


def table_to_latex(rows: list[str], where: str) -> str:
    """A pipe table (header, rule, body rows) -> a longtable with wrapped columns."""
    cells = [split_row(r) for r in rows]
    header, body = cells[0], cells[2:]
    n = len(header)
    for r in body:
        if len(r) != n:
            raise ConversionError(f"table row with {len(r)} cells instead of {n} at {where}: {r}")
    # Column widths: each column gets at least the width of its longest word
    # that cannot be broken (about 105 characters fill a line in \small type),
    # and the rest of the line is shared in proportion to the amount of text.
    def math_width(m: str) -> str:
        # an estimate of the printed width of a formula, as a word of x's:
        # font commands print nothing, other commands print about one glyph,
        # braces, ^ and _ print nothing, sub- and superscripts are small
        v = re.sub(r"\\(rm|mathbf|mathsf|mathcal|mathfrak|mathbb|mathrm|bm|left|right|begin\{pmatrix\}|end\{pmatrix\})", "", m)
        v = re.sub(r"\\[a-zA-Z]+", "x", v)
        v = re.sub(r"[{}^_\\&]", "", v)
        return "x" * max(1, int(0.85 * len(v)))

    def plain(c: str) -> str:
        return re.sub(r"\$([^$]*)\$", lambda mm: math_width(mm.group(1)), c)
    lengths = [max([len(plain(header[j]))] + [len(plain(r[j])) for r in body]) for j in range(n)]
    def words(c: str) -> list[str]:
        # the pieces between which LaTeX may break the line: spaces always; in a
        # cell without mathematics also hyphens and underscores (see cell() below)
        sep = r"\s+" if "$" in c else r"[\s\-_]+"
        return [w for w in re.split(sep, plain(c)) if w] or [""]
    longest = [max(len(w) for c in [header[j]] + [r[j] for r in body] for w in words(c)) for j in range(n)]
    # about 90 characters fill a line in \small type; 0.03 of the line is the column padding
    min_frac = [min(0.45, (w + 1) / 90.0 + 0.03) for w in longest]
    total = sum(lengths) or 1
    spare = 1.0 - sum(min_frac)
    if spare > 0:
        # every column gets its minimum; the rest of the line is shared in
        # proportion to the amount of text in each column
        widths = [min_frac[j] + spare * lengths[j] / total for j in range(n)]
    else:
        widths = list(min_frac)          # too many wide words: shrink all alike
    scale = 1.0 / sum(widths)
    # each column: its share of the line, minus the space LaTeX puts on both sides of it,
    # so that the table is exactly as wide as the line
    spec = "".join(r">{\raggedright\arraybackslash}p{\dimexpr " + f"{w * scale:.3f}"
                   + r"\linewidth-2\tabcolsep\relax}" for w in widths)

    def cell(c: str) -> str:
        # allow a line break after an underscore in long file names, and after a
        # hyphen in cells without mathematics (in mathematics "-" is a minus sign)
        out = inline(c, where).replace(r"\_", r"\_\allowbreak{}")
        if "$" not in c:
            out = out.replace("-", r"-\allowbreak{}")
        return out

    lines = [r"{\small", r"\begin{longtable}{" + spec + "}", r"\toprule"]
    lines.append(" & ".join(r"\textbf{" + cell(h) + "}" for h in header) + r" \\")
    lines.append(r"\midrule\endhead")
    for r in body:
        # "{}" in front of every row: a row that began with "[" would otherwise be
        # read by LaTeX as the optional argument of the "\\" that ends the row before
        lines.append("{}" + " & ".join(cell(c) for c in r) + r" \\")
    lines.append(r"\bottomrule")
    lines.append(r"\end{longtable}}")
    return "\n".join(lines)


def split_row(r: str) -> list[str]:
    """Split a table row at the bars that are not inside $...$ mathematics."""
    r = r.strip()
    if r.startswith("|"):
        r = r[1:]
    if r.endswith("|"):
        r = r[:-1]
    cells, cur, in_math = [], [], False
    for ch in r:
        if ch == "$":
            in_math = not in_math
        if ch == "|" and not in_math:
            cells.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    cells.append("".join(cur).strip())
    return cells


def convert(md: str, name: str) -> str:
    lines = md.splitlines()
    if not lines or not lines[0].startswith("# "):
        raise ConversionError(f"{name}: the first line must be '# Title'")
    title = lines[0][2:].strip()
    author, date = "", ""
    i = 1
    while i < len(lines) and (not lines[i].strip() or lines[i].startswith(("Author:", "Date:"))):
        if lines[i].startswith("Author:"):
            author = lines[i][7:].strip()
        elif lines[i].startswith("Date:"):
            date = lines[i][5:].strip()
        i += 1

    body: list[str] = []
    para: list[str] = []
    list_stack: list[str] = []

    def flush_para(where: str) -> None:
        if para:
            body.append(inline(" ".join(para), where) + "\n")
            para.clear()

    def close_lists(level: int = 0) -> None:
        while len(list_stack) > level:
            body.append(r"\end{" + list_stack.pop() + "}")

    sect = {"## ": "section", "### ": "subsection", "#### ": "subsubsection", "##### ": "paragraph"}

    while i < len(lines):
        line = lines[i]
        where = f"{name}:{i + 1}"
        stripped = line.strip()

        if re.fullmatch(r"<!--.*-->", stripped):                        # a comment line (marker): left out
            flush_para(where); close_lists()
            i += 1
            continue

        if re.fullmatch(r"~~~~+", stripped):                            # fenced listing (programs, outputs)
            flush_para(where); close_lists()
            j = i + 1
            code = []
            while j < len(lines) and lines[j].strip() != stripped:
                code.append(lines[j])
                j += 1
            if j == len(lines):
                raise ConversionError(f"unclosed listing at {where}")
            # The listing environment GQListing (defined in the preamble) numbers the lines;
            # a line that is too long is broken and continued after an arrow.  The words that
            # close the environment are put together from two pieces here, so that this program
            # can itself be printed in a listing; a listing must not contain them.
            closing = "\\end{" + "GQListing}"
            for c in code:
                if any(ord(ch) >= 128 for ch in c) or "\t" in c:
                    raise ConversionError(f"non-ASCII character or tab in listing at {where}: {c!r}")
                if closing in c:
                    raise ConversionError(f"a listing must not contain the words that close it, at {where}")
            body.append("\\begin{" + "GQListing}")
            body.extend(code)
            body.append(closing)
            i = j + 1
            continue

        if stripped.startswith("```"):                                  # fenced code
            flush_para(where); close_lists()
            j = i + 1
            code = []
            while j < len(lines) and not lines[j].strip().startswith("```"):
                code.append(lines[j])
                j += 1
            if j == len(lines):
                raise ConversionError(f"unclosed code block at {where}")
            for c in code:
                if any(ord(ch) >= 128 for ch in c):
                    raise ConversionError(f"non-ASCII character in code block at {where}: {c!r}")
                if "\\end{" + "Verbatim}" in c:
                    raise ConversionError(f"a code block must not contain the words that close it, at {where}")
            body.append("\\begin{" + "Verbatim}" + r"[fontsize=\small,frame=single,breaklines=true,breakanywhere=true]")
            body.extend(code)
            body.append("\\end{" + "Verbatim}")
            i = j + 1
            continue

        if stripped.startswith("$$"):                                   # displayed math
            flush_para(where); close_lists()
            content = stripped[2:]
            if content.endswith("$$") and len(content) >= 2:
                math, j = content[:-2], i
            else:
                buf = [content]
                j = i + 1
                while j < len(lines) and not lines[j].strip().endswith("$$"):
                    buf.append(lines[j])
                    j += 1
                if j == len(lines):
                    raise ConversionError(f"unclosed $$ at {where}")
                buf.append(lines[j].strip()[:-2])
                math = "\n".join(buf)
            body.append(r"\[" + math.strip() + r"\]")
            i = j + 1
            continue

        m = re.fullmatch(r"!\[(.*)\]\(([^)]+)\)", stripped)             # a figure: ![caption](path)
        if m:
            flush_para(where); close_lists()
            body.append(r"\begin{figure}[htbp]\centering")
            body.append(r"\includegraphics[width=0.82\linewidth]{" + m.group(2) + "}")
            body.append(r"\caption*{" + inline(m.group(1), where) + "}")
            body.append(r"\end{figure}")
            i += 1
            continue

        m = re.match(r"\\begin\{([a-zA-Z*]+)\}", stripped)              # raw LaTeX environment
        if m:
            flush_para(where); close_lists()
            env = m.group(1)
            j = i
            while j < len(lines) and not lines[j].strip().startswith(r"\end{" + env + "}"):
                body.append(lines[j])
                j += 1
            if j == len(lines):
                raise ConversionError(f"unclosed environment {env} at {where}")
            body.append(lines[j])
            i = j + 1
            continue

        mark = next((mk for mk in ("##### ", "#### ", "### ", "## ") if line.startswith(mk)), None)
        if mark:                                                        # headings
            # The gq documents number their sections by hand ("## 3. The input
            # files"), and the text refers to these numbers; so LaTeX must not
            # number them again: a starred section, entered in the contents by hand.
            flush_para(where); close_lists()
            head_tex = inline(line[len(mark):].strip(), where)
            body.append("\\" + sect[mark] + "*{" + head_tex + "}")
            if sect[mark] in ("section", "subsection"):
                body.append(r"\addcontentsline{toc}{" + sect[mark] + "}{" + head_tex + "}")
            i += 1
            continue
        if line.startswith("# "):
            raise ConversionError(f"a second '# ' title at {where}; use '## ' for sections")

        if stripped.startswith("|") and i + 1 < len(lines) and re.match(r"^\s*\|[\s:|-]+\|\s*$", lines[i + 1]):
            flush_para(where); close_lists()                            # tables
            j = i
            rows = []
            while j < len(lines) and lines[j].strip().startswith("|"):
                rows.append(lines[j])
                j += 1
            body.append(table_to_latex(rows, where))
            i = j
            continue

        if stripped.startswith("> "):                                   # quotes
            flush_para(where); close_lists()
            j = i
            q = []
            while j < len(lines) and lines[j].strip().startswith("> "):
                q.append(lines[j].strip()[2:])
                j += 1
            body.append(r"\begin{quote}" + inline(" ".join(q), where) + r"\end{quote}")
            i = j
            continue

        m = re.match(r"^( *)([-*]|\d+\.) (.*)$", line)                 # list items
        if m:
            flush_para(where)
            level = len(m.group(1)) // 2 + 1
            kind = "enumerate" if m.group(2)[0].isdigit() else "itemize"
            while len(list_stack) > level:
                body.append(r"\end{" + list_stack.pop() + "}")
            if len(list_stack) == level and list_stack[-1] != kind:
                body.append(r"\end{" + list_stack.pop() + "}")
            while len(list_stack) < level:
                body.append(r"\begin{" + kind + "}")
                list_stack.append(kind)
            text = [m.group(3)]
            j = i + 1
            while j < len(lines) and lines[j].startswith(" " * (2 * level)) and lines[j].strip() \
                    and not re.match(r"^ *([-*]|\d+\.) ", lines[j]):
                text.append(lines[j].strip())
                j += 1
            body.append(r"\item " + inline(" ".join(text), where))
            i = j
            continue

        if not stripped:
            flush_para(where); close_lists()
            i += 1
            continue

        para.append(stripped)
        i += 1

    flush_para(f"{name}:end"); close_lists()
    head = PREAMBLE + r"\title{" + inline(title, name + ":1") + "}\n"
    head += r"\author{" + inline(author, name) + "}\n" + r"\date{" + inline(date, name) + "}\n"
    return head + "\\begin{document}\n\\maketitle\n\\tableofcontents\n\\bigskip\n\n" + "\n".join(body) + "\n\\end{document}\n"


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    try:
        tex = convert(src.read_text(encoding="utf-8"), src.name)
    except ConversionError as e:
        print(f"md2tex: {e}", file=sys.stderr)
        return 1
    dst.write_text(tex, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

## 7. What is not verified by a program, said plainly

1. **The general field equation** (Section 3 of the document) is derived by hand; the programs verify the form of the
   Dirac operator in the two space-times, not the variation of the action.
2. **The general formula for the energy-momentum tensor of the dark spinor** is the standard symmetric tensor of a Dirac
   field with the potential added; it is quoted. The programs verify it only for a field that depends on time alone in
   the expanding universe.
3. **The perfect-fluid form for the condensate** rests on the Lagrangian of the phase of a superfluid (the pressure
   evaluated at the local chemical potential), taken from the literature and written from the assistant's knowledge.
4. **The model of the superfluid**: a reduced pairing interaction with a constant coupling and a sharp cutoff, at zero
   temperature. The expansion history and the balls are results *of this model*.
5. **The stability** of the balls is not analysed; the statement that the falling branch is unstable is the standard
   criterion, quoted.
6. **The value $0.384$** of Oppenheimer and Volkoff is quoted from the assistant's knowledge of the literature, to three
   digits; it serves only as a check, and the program's own value agrees with it to 7 parts in $10^4$.
7. **The coefficient of Hehl and Datta.** The document says that the coefficient $\tfrac{3}{16}$ is the one of Hehl and
   Datta (1971); their paper was not opened. The coefficient and the sign in the document are the result of check T5.
8. **Wick's theorem and first-order perturbation theory** in Section 9.3 are applied by hand; the program verifies the
   traces. The result depends on the cutoff.
9. **The relation $G_{\rm pair}=-V_{\rm c}/2$** between a contact potential $V_{\rm c}\,\delta^3(\vec r)$ in the spin singlet and the coupling of
   the reduced pairing interaction (Section 10) is derived by hand: the potential is
   $V_{\rm c}\int d^3x\,\hat S^\dagger\hat S$ with $\hat S=(\hat\psi^{(-)}_\downarrow\hat\psi^{(+)}_\uparrow-\hat\psi^{(-)}_\uparrow\hat\psi^{(+)}_\downarrow)/\sqrt2$, the operator that removes a pair of spin zero at one point ($\hat\psi^{(\pm)}_\uparrow$, $\hat\psi^{(\pm)}_\downarrow$ remove a slow member $(\pm)$ with spin up or down), and its part with zero total
   momentum is $\frac{V_{\rm c}}{2\,{\rm Vol}}\hat P^\dagger\hat P$. The non-relativistic limit is assumed, so the number is an estimate.
10. **The constants** used for the values in ordinary units (Planck mass, solar mass, conversion factors) are standard
    values typed from the assistant's knowledge; they are printed in the source of the Python program.

## 8. Corrections and incidents

| date (UTC) | what happened | what was done |
|:--|:--|:--|
| 5 December 2026 | **a program exceeded the time limit of 360 seconds.** The first version of `check_gravity_metrics.wls` used the names `r` and `m` for the variables of sums, and `r` is also the radial coordinate of the static metric; inside the sums the derivative with respect to `r` became a derivative with respect to a number. The kernel printed the error "D::ivar: 2 is not a valid variable", a false verdict "FAILS", and then did not finish; the starting script stopped it at 360 seconds (total 6 minutes 10 seconds). The command was `code/scripts/wolfram_run.sh code/wolfram/check_gravity_metrics.wls` | as the rules of the project require: no result of the run was used; a provenance note and a handoff note were written; the author was told. The variables were renamed, each check was given its own limit of 60 seconds, and the corrected program ends in about 2 seconds with all checks verified |
| 5 December 2026 | check G3 first stated $\Omega_j$ with the matrices in the order $\gamma^j\gamma^0$ and failed | the hand formula was wrong; the correct order $\gamma^0\gamma^j$ is in the program and the document |
| 5 December 2026 | check T4 reported "FAILS" on its first run | an error of the checking code (a search function matched the head of a list instead of an entry); corrected; the result itself had been right, as check T5b showed at once |
| 5 December 2026 | **the sign of the torsion contact term.** Before the program existed, the assistant had written in the working notes of the project, from memory, the term with the coefficient $-\tfrac{3}{16}$, and had drawn two conclusions from it: a positive vacuum energy from torsion, and a repulsion in the spin-zero pair | check T5 gives $+\tfrac{3}{16}$ for the conventions of the project; both conclusions are reversed; the notes were corrected, and the document says so |
| 5 December 2026 | the first versions of the Rust and Python programs disagreed in the sixth digit of the density of a dilute, weakly paired gas, and by one part in $10^5$ in the mass of a ball | cause: integration with equal steps in the momentum does not resolve the narrow region around the Fermi momentum when the gap is small. Both programs now integrate in a new variable in which the momentum is the Fermi momentum $\mathsf k_{\rm F}$ plus or minus the gap, divided by the velocity at the Fermi surface, times the hyperbolic sine of the variable, and compute $\epsilon_k-\mu_{\rm N}$ without loss of digits; they agree to nine digits. The numbers that the project had computed earlier with equal steps, for chemical potentials of $0.44$ and above, were compared with the new integration: gap, density and pressure agree to better than 3 parts in $10^8$ at all seven chemical potentials of the earlier table, so nothing printed earlier changes |
| 5 December 2026 | the first complete run of the Wolfram program `gravity.wls` took 344 seconds, close to the limit | the integrals were rearranged (each split into a part near the Fermi momentum and a smooth remainder, with differences of nearly equal numbers rewritten); the program now runs in about 7 seconds |
| 5 December 2026 | in that rearrangement one formula for the density had the wrong sign | the comparison with the Rust program showed it at once (largest mass 2.02 instead of 1.24); corrected before any result was used |
| 5 December 2026 | the first version of the table of the expansion history had the time with the wrong sign | found on reading the table (the time must grow with the scale factor); corrected in the Rust program |
| 5 December 2026 | two comments in programs mentioned other documents of the project | reworded |
| 5 December 2026 | **the meaning of XXX.** Version 1 of the document read the placeholder XXX of the task as the compact gauge group. The author of the task corrected this in a message written at 01:10 UTC: XXX is the gauge group with ${\rm SL}(2,\mathbb C)$ taken out; and he ordered the correction before anything else. The assistant received the message only at 04:37 UTC, because its work had run in one uninterrupted step since before the message was written, and a message is delivered to it only between steps | corrected at once on receipt: two new exact checks (C7: the structure of the gauge group; C8: the full derivative with all gauge fields, translations included); Section 2.6 of the document extended; version 2. No formula of version 1 had to be changed, because version 1 already contained the translation field through the tetrad; what was wrong was the stated meaning of XXX, and what was missing was the statement and the check of the derivative with all gauge fields |

**The letters of the document (rule 8 of the project), 5 December 2026.** Rule 8 of the project asks that no symbol
stand for two different objects anywhere in the project. To apply it to this document, a program of the project
(`manuscript_symbols.py`, printed below) listed every letter of the mathematics of the document: each Greek letter, each
Latin letter in a special font and each italic Latin letter, with the accents and signs in front of it, its labels, its
subscripts and its superscripts, and, for a letter that stands inside a subscript or a superscript, the symbol that
carries it. The list was read letter by letter against the registry of the symbols of the project, and every letter
that stood for a second thing was changed: the coordinate indices are $\mu,\nu,\rho,\kappa,\lambda$ and the frame indices $I,J,K,L$ only; an element of the Lorentz group is a unit bi-quaternion $\mathbf g$ with its matrix $M_{\rm LL}(\mathbf g)$; the objects of Lord's paper carry the label Lord; the pseudoscalar densities are $P_\iota$; a two-component spinor is $\zeta$; the two angles of the static space-time are $\theta_{\rm sph}$, $\phi_{\rm sph}$; the pressure of the unpaired gas is written with a maximum; the action has no letter; the mass matrix and the numerator of the propagator are $\mathsf M_{\rm op}$ and $\mathsf C$; the strength of a contact potential is $V_{\rm c}$; the strength of the zeugon force is $\alpha_{\mathcal Z}$; the time of the expanding universe is an integral over the density; a second vector, two Hubble rates and two variables with hats no longer have letters. The same letters were changed in this file. In the three figures of the document the scale factor, the radius and the mass of a ball and the mass enclosed now carry their labels. The two largest masses that are printed inside one figure are now written by the program (they had been typed by hand and agreed with its output). The document says the same in the note of its version 3, in
the section that says how its results were obtained; that note quotes the former letters, which is why some of them
still stand in the list below. Two faults of the printed form of the document were found on the pages that were looked at after the change, and repaired: a line of the source that began with a year and a full stop had been printed as an item of a list, and the last formula of one item of a list had been printed as raw LaTeX code, a fault of the converter `md2tex.py` with a displayed formula inside an item of a list. The converter was corrected, and its output for every document of the project was compared before and after: only that item changed. No statement and no number of the document changed.

**A fault of the first form of that program, said plainly.** The program was first written, on the same day, for the
manuscript of the project. In that form it listed an italic Latin letter only if no other letter stood directly in front
of it or behind it, and it did not list the letters inside subscripts and superscripts at all, although its description
claimed more. The assistant found this when it applied the program to the earlier documents of the project: a letter
that it had just read in a formula was missing from the list. The program was completed, and all lists were made and
read again; the list below is that of the completed program.

The list of the letters of the document as it now is (the file `reports/symbols/S8_gravity.txt`, written by the program):

<!-- GQ:FILE reports/symbols/S8_gravity.txt -->
File `reports/symbols/S8_gravity.txt`:

```
lines    264
bytes    17950
sha256   2dc0f84cb49343bf3434a5dfd4b72acbd0995726eefd16fab0212a4dff80afa8
```

~~~~
The letters of the mathematics of the document docs/S8_gravity.md
89 letters; 393 forms at the base level, 329 forms inside subscripts and superscripts.
Each entry: the form, and in brackets how often it occurs.
'base': the letter with what stands in front of it and behind it.
'script': the letter stands inside the subscript or superscript shown.

Greek alpha, base: \alpha_{\mathcal Z} [5]   \alpha_{\rm g} [2]
Greek alpha, script: e^{i\alpha_{\rm g}(x)} [1]
Greek Delta, base: \Delta_0 [7]   \Delta_0^2 [2]
Greek Delta, script: \varphi_\Delta [9]
Greek delta, base: \delta [6]   \delta^3 [5]
Greek epsilon, base: \epsilon_k [4]
Greek eta, base: \eta_{IJ} [7]   \eta^{IJ} [2]   \eta_{IK} [2]   \eta^{IK} [1]   \eta^{JK}
      [1]
Greek Gamma, base: \Gamma^\rho{}_{\mu\nu} [4]   \Gamma^{\rm Lord}_\mu [4]   \Gamma^{\rm
      Lord}_I [3]   \Gamma^\rho{}_{\nu\mu} [2]   \Gamma^\lambda{}_{\nu\mu} [1]
      \Gamma^\mu{}_{\lambda\mu} [1]   \Gamma^\nu{}_{\lambda\mu} [1]   \Gamma_a [1]
Greek gamma, base: \gamma^\mu [36]   \gamma^I [21]   \gamma^J [16]   \gamma^{\rm ch} [13]
      \gamma^K [12]   \gamma^\nu [10]   \gamma^0 [9]   \gamma_I [4]   \gamma^j [3]
      \gamma^{JK}_{\rm Lord} [3]   \gamma_\mu [3]   \gamma^1 [2]   \gamma^2 [2]   \gamma^3
      [2]   \gamma^\kappa [2]   \gamma^\rho [2]   \gamma_\nu [2]   \gamma^0_{\rm LL} [1]
      \gamma^I_{\rm LL} [1]   \gamma^J_{\rm LL} [1]   \gamma^\lambda [1]   \gamma^j_{\rm LL}
      [1]   \gamma_L [1]
Greek iota, base: \iota [2]   \iota' [1]   \iota'' [1]
Greek iota, script: \mathcal Y^\iota [11]   P_\iota [6]   \tau_\iota [5]   T^\iota [4]
      \sum_\iota [4]   X_\iota [1]   \mathcal Y^{\iota''} [1]   \mathcal Y^{\iota'} [1]
      \mathcal Y^{\iota\,\mu\nu} [1]
Greek kappa, base: \kappa_{\rm E} [30]   \kappa [2]
Greek kappa, script: R_{\kappa\nu} [2]   \gamma^\kappa [2]   R^\rho{}_{\kappa\mu\nu} [1]
      R^\rho{}_{\kappa\rho\nu} [1]   R_{\mu\nu\rho\kappa} [1]   R_{\rho\kappa\mu\nu} [1]
      \mathfrak e^J{}_\kappa [1]   \partial_\kappa [1]   g^{\kappa\nu} [1]   g^{\rho\kappa}
      [1]   g_{\kappa\mu} [1]   g_{\kappa\nu} [1]
Greek lambda, base: \lambda [2]   \lambda_{\rm gr} [1]
Greek lambda, script: e^{-\lambda_{\rm gr}} [3]   \Gamma^\lambda [1]
      \Gamma^\mu{}_{\lambda\mu} [1]   \Gamma^\nu{}_{\lambda\mu} [1]   \gamma^\lambda [1]
      \mathcal D_\lambda [1]   \partial_\lambda [1]
Greek mu, base: \mu_{\rm N} [32]   \mu_{\rm c} [10]   \mu [4]   \mu_{\rm ref} [3]   \mu_{\rm
      N}' [1]   \mu_{\rm N}^2 [1]   \partial\mu_{\rm N} [1]
Greek mu, script: \partial_\mu [48]   \gamma^\mu [36]   \Omega_\mu [28]   \mathcal D_\mu
      [23]   g_{\mu\nu} [12]   \mathfrak e^I{}_\mu [10]   D_\mu [9]   \mathfrak b^I{}_\mu
      [9]   \mathfrak e_I{}^\mu [9]   \Theta_{\mu\nu} [8]   \mathcal A_\mu [8]
      \omega^I{}_{J\mu} [8]   \mathcal B_\mu [7]   \omega_{IJ\mu} [7]   \omega^K{}_{J\mu}
      [6]   g^{\mu\nu} [6]   \mathcal B_{\mu\nu} [5]   \mathcal Y^\iota_\mu [5]   \mathcal
      Y^\iota_{\mu\nu} [5]   \nabla_\mu [5]   R^I{}_{J\mu\nu} [4]   \Gamma^\rho{}_{\mu\nu}
      [4]   \Gamma^{\rm Lord}_\mu [4]   k_\mu [4]   \Omega'_\mu [3]   \gamma_\mu [3]   u_\mu
      [3]   v^\mu [3]   R_{IJ\mu\nu} [2]   \Gamma^\rho{}_{\nu\mu} [2]   \delta g^{\mu\nu}
      [2]   \mathcal A'_\mu [2]   \mathfrak e^J{}_\mu [2]   \mathfrak e_K{}^\mu [2]
      \omega^{\rm LC}_{IJ\mu} [2]   \omega_{JI\mu} [2]   u^\mu [2]   x^\mu [2]   D'_\mu [1]
      R^K{}_{J\mu\nu} [1]   R^\rho{}_{\kappa\mu\nu} [1]   R_{\mu\nu\rho\kappa} [1]
      R_{\mu\nu} [1]   R_{\rho\kappa\mu\nu} [1]   \Gamma^\lambda{}_{\nu\mu} [1]   \Gamma^\mu
      [1]   \Gamma^\mu{}_{\lambda\mu} [1]   \Gamma^\nu{}_{\lambda\mu} [1]   \int_{n_{\rm
      N}(\mu_{\rm N})} [1]   \int_{n_{\rm N}(\mu_{\rm N})}^{n_{\rm N}(\mu_{\rm ref})} [1]
      \mathcal B'_\mu [1]   \mathcal B^{\mu\nu} [1]   \mathcal D'_\mu [1]   \mathcal
      T^\rho{}_{\mu\nu} [1]   \mathcal T^\rho{}_{\nu\mu} [1]   \mathcal Y^3_\mu [1]
      \mathcal Y^{\iota'}_\mu [1]   \mathcal Y^{\iota\,\mu\nu} [1]   \mathcal Z_\mu [1]
      \mathfrak e'^I{}_\mu [1]   \mathfrak e^K{}_\mu [1]   \omega'^I{}_{J\mu} [1]
      \omega^I{}_{K\mu} [1]   \omega^K{}_{L\mu} [1]   \omega_I{}^K{}_\mu [1]   \partial
      g^{\mu\nu} [1]   \partial x^\mu [1]   a^{\rm Lord}_{\mu IJ} [1]   g_{\kappa\mu} [1]
Greek nu, base: \nu [2]
Greek nu, script: g_{\mu\nu} [12]   \gamma^\nu [10]   \mathcal D_\nu [10]   \Theta_{\mu\nu}
      [8]   \partial_\nu [7]   g^{\mu\nu} [6]   \mathcal B_{\mu\nu} [5]   \mathcal
      Y^\iota_{\mu\nu} [5]   R^I{}_{J\mu\nu} [4]   \Gamma^\rho{}_{\mu\nu} [4]   \mathfrak
      e^I{}_\nu [3]   \mathfrak e^J{}_\nu [3]   D_\nu [2]   R_{IJ\mu\nu} [2]   R_{\kappa\nu}
      [2]   \Gamma^\rho{}_{\nu\mu} [2]   \delta g^{\mu\nu} [2]   \gamma_\nu [2]
      \omega^I{}_{J\nu} [2]   R^K{}_{J\mu\nu} [1]   R^\rho{}_{\kappa\mu\nu} [1]
      R^\rho{}_{\kappa\rho\nu} [1]   R_{\mu\nu\rho\kappa} [1]   R_{\mu\nu} [1]
      R_{\rho\kappa\mu\nu} [1]   \Gamma^\lambda{}_{\nu\mu} [1]   \Gamma^\nu [1]   \mathcal
      B^{\mu\nu} [1]   \mathcal B_\nu [1]   \mathcal T^\rho{}_{\mu\nu} [1]   \mathcal
      T^\rho{}_{\nu\mu} [1]   \mathcal Y^\iota_\nu [1]   \mathcal Y^{\iota''}_\nu [1]
      \mathcal Y^{\iota\,\mu\nu} [1]   \mathfrak b^I{}_\nu [1]   \omega^I{}_{K\nu} [1]
      \omega^K{}_{J\nu} [1]   \partial g^{\mu\nu} [1]   g^{\kappa\nu} [1]   g_{\kappa\nu}
      [1]   u_\nu [1]   x^\nu [1]
Greek Omega, base: \Omega_\mu [27]   \Omega_K [4]   \Omega'_\mu [3]   \Omega_j [2]
      \Omega_\mu^\dagger [1]   \Omega_t [1]
Greek omega, base: \omega^I{}_{J\mu} [8]   \omega [7]   \omega_{IJ\mu} [7]
      \omega^K{}_{J\mu} [6]   \omega' [3]   \omega_{IJK} [3]   \omega^I{}_{J\nu} [2]
      \omega^{\rm LC}_{IJ\mu} [2]   \omega_{JI\mu} [2]   \omega'^I{}_{J\mu} [1]
      \omega^0{}_{jj} [1]   \omega^I{}_{K\mu} [1]   \omega^I{}_{K\nu} [1]
      \omega^K{}_{J\nu} [1]   \omega^K{}_{L\mu} [1]   \omega^j{}_{0j} [1]
      \omega_I{}^K{}_\mu [1]
Greek Phi, base: \Phi_{\rm gr}' [4]   \Phi_{\rm gr} [1]
Greek Phi, script: e^{-\Phi_{\rm gr}} [2]   e^{\Phi_{\rm gr}(0)} [2]   e^{-\Phi_{\rm gr}(r)}
      [1]   e^{2\Phi_{\rm gr}(r)} [1]   e^{\Phi_{\rm gr}(r)} [1]   e^{\Phi_{\rm gr}} [1]
Greek phi, base: \phi_{\rm sph} [3]   \partial\phi_{\rm sph} [1]   \phi [1]   \phi_{\rm
      sph}^2 [1]
Greek pi, base: \pi [12]   \pi^2 [2]
Greek Psi, base: \Psi [66]   \bar\Psi [23]   \partial\bar\Psi [6]   \Psi' [5]   \Psi^\dagger
      [3]   \delta\bar\Psi [2]   \hat\Psi_{\rm ds} [1]
Greek Psi, script: \mathcal L_\Psi [4]
Greek psi, base: \psi [10]   \bar\psi [2]
Greek rho, base: \rho_{\rm E} [23]   \rho_{\rm vac} [4]   \delta\rho_{\rm vac} [2]
      \dot\rho_{\rm E} [2]   \rho [2]
Greek rho, script: \Gamma^\rho [6]   \mathfrak e^I{}_\rho [3]   R^\rho [2]   \gamma^\rho [2]
      \mathcal T^\rho [2]   R^\rho{}_{\kappa\rho\nu} [1]   R_{\mu\nu\rho\kappa} [1]
      R_{\rho\kappa\mu\nu} [1]   \mathfrak e_I{}^\rho [1]   g^{\rho\kappa} [1]
Greek sigma, base: \sigma_j [4]   \vec\sigma_{(+)} [3]   \vec\sigma_{(-)} [3]   \sigma [1]
      \sigma_0 [1]   \sigma_1 [1]   \sigma_2 [1]   \sigma_3 [1]   \sigma_I [1]   \sigma_J
      [1]   \vec\sigma [1]   \vec\sigma_{(\pm)} [1]
Greek tau, base: \tau_\iota [5]   \tau_3 [3]
Greek Theta, base: \Theta_{\mu\nu} [8]   \Theta_{tt} [1]
Greek theta, base: \theta_{\rm sph} [7]   \partial\theta_{\rm sph} [1]   \theta [1]
      \theta_{\rm sph}^2 [1]
Greek upsilon, base: \upsilon_\star [5]   \upsilon_\star^2 [1]
Greek varepsilon, base: \varepsilon_{\rm LC}^{IJKL} [4]   \varepsilon_{{\rm LC}\,IJKL} [2]
      \varepsilon_{\rm LC}^{0123} [1]   \varepsilon_{{\rm LC}\,0123} [1]
Greek varphi, base: \varphi_\Delta [9]
Greek xi, base: \xi^\mp_k [3]   \xi^+_k [2]   \xi^-_k [2]
Greek zeta, base: \zeta [7]   \zeta^\dagger [2]
sign hbar, base: \hbar [2]
sign nabla, base: \nabla_\mu [5]
italic a, base: a_{\rm FL} [16]   \dot a_{\rm FL} [3]   a^{\rm Lord}_{IJK} [3]   \ddot
      a_{\rm FL} [2]   a_{\rm FL}^3 [2]   a_{\rm FL}^{-2} [2]   a [1]   a^{\rm Lord}_{IKJ}
      [1]   a^{\rm Lord}_{\mu IJ} [1]   a_{\rm FL}^{-3/2} [1]   a_{\rm FL}^{-3} [1]
      a_{abc} [1]
italic a, script: \Gamma_a [1]   a_{abc} [1]
italic b, base: b [1]
italic b, script: a_{abc} [1]
italic c, base: \hat c^{(\pm)}_{\vec k,s} [2]   c [2]   c_{\rm s}^2 [2]   \hat c^{(+)}_{\vec
      k,\downarrow} [1]   \hat c^{(+)}_{\vec k,\uparrow} [1]   \hat c^{(-)}_{-\vec
      k,\downarrow} [1]   \hat c^{(-)}_{-\vec k,\uparrow} [1]   c_{\rm s} [1]
italic c, script: a_{abc} [1]
italic D, base: D_\mu [9]   D_I [2]   D_\nu [2]   D'_\mu [1]
italic d, base: d [42]   d^4 [5]   d_I [3]
italic E, base: E [4]   E^+_k [3]   E^-_k [3]   E^\mp_k [2]
italic E, script: e^{-iEt} [1]
italic e, base: e^{-\lambda_{\rm gr}} [3]   e^{-\Phi_{\rm gr}} [2]   e^{\Phi_{\rm gr}(0)}
      [2]   e^{-0.5\,\mathsf k_{\max}/\mathsf k_{\rm F}} [1]   e^{-\Phi_{\rm gr}(r)} [1]
      e^{-iEt} [1]   e^{2\Phi_{\rm gr}(r)} [1]   e^{\Phi_{\rm gr}(r)} [1]   e^{\Phi_{\rm
      gr}} [1]   e^{i\alpha_{\rm g}(x)} [1]
italic G, base: G_{\rm Newton} [16]   G_{\rm P} [8]   G_{\rm gq} [8]   G_{\rm XXX} [7]
      G_{\rm pair} [5]   G_{\rm pair}^{\rm torsion} [2]   G^{\rm torsion}_{\rm pair} [1]
      G_{\rm Newton}^{-1/2} [1]   G_{\rm P}^2 [1]
italic g, base: g_{\mu\nu} [12]   g_{\rm N} [8]   g^{\mu\nu} [6]   g_{\rm I} [6]   g_{\rm
      Lord} [4]   \delta g^{\mu\nu} [2]   g_{\rm I}^2 [2]   g_{\rm N}^2 [2]   \partial
      g^{\mu\nu} [1]   g [1]   g^{\kappa\nu} [1]   g^{\rho\kappa} [1]   g_{\kappa\mu} [1]
      g_{\kappa\nu} [1]
italic H, base: H_{\rm FL} [10]   H_{\rm FL}^2 [4]   H_1 [1]   H_2 [1]
italic I, base: I [4]   I_1 [4]   I_1^2 [4]
italic I, script: \gamma^I [22]   \mathfrak e^I [16]   \omega^I [12]   \mathfrak b^I [10]
      \mathfrak e_I [10]   \mathcal X^I [8]   \mathfrak K_{IJK} [8]   \eta_{IJ} [7]
      \mathsf L^I [7]   \omega_{IJ\mu} [7]   v^I [7]   \mathcal J_{\rm ax}^I [6]   \mathcal
      D_I [5]   \mathcal J_{{\rm ax}\,I} [5]   R^I [4]   \gamma_I [4]   \mathsf a^I [4]
      \varepsilon_{\rm LC}^{IJKL} [4]   \Gamma^{\rm Lord}_I [3]   \omega_{IJK} [3]   a^{\rm
      Lord}_{IJK} [3]   d_I [3]   D_I [2]   R_{IJ\mu\nu} [2]   \eta^{IJ} [2]   \eta_{IK} [2]
      \mathcal D'_I [2]   \mathcal T_{IJK} [2]   \mathfrak K^I [2]   \omega^{\rm LC}_{IJ\mu}
      [2]   \omega_{JI\mu} [2]   \varepsilon_{{\rm LC}\,IJKL} [2]   v'^I [2]   )^J{}_I [1]
      \eta^{IK} [1]   \mathcal J^I [1]   \mathfrak K^I{}_{LI} [1]   \mathfrak K^{IJK} [1]
      \mathfrak K^{LJ}{}_I [1]   \mathfrak K_{IKJ} [1]   \mathfrak K_{JIK} [1]   \mathfrak
      e'^I [1]   \omega'^I [1]   \omega_I [1]   \sigma_I [1]   a^{\rm Lord}_{IKJ} [1]
      a^{\rm Lord}_{\mu IJ} [1]
italic i, base: i [37]
italic i, script: e^{-iEt} [1]   e^{i\alpha_{\rm g}(x)} [1]
italic J, base: J [4]
italic J, script: \gamma^J [17]   \mathfrak K_{IJK} [8]   \omega^I{}_{J\mu} [8]   \eta_{IJ}
      [7]   \omega_{IJ\mu} [7]   \mathfrak e^J [6]   \omega^K{}_{J\mu} [6]   v^J [6]
      \mathsf L^I{}_J [5]   R^I{}_{J\mu\nu} [4]   \varepsilon_{\rm LC}^{IJKL} [4]
      \gamma^{JK} [3]   \mathcal X^J [3]   \omega_{IJK} [3]   a^{\rm Lord}_{IJK} [3]
      R_{IJ\mu\nu} [2]   \eta^{IJ} [2]   \mathcal T_{IJK} [2]   \mathfrak K^{LJ} [2]
      \omega^I{}_{J\nu} [2]   \omega^{\rm LC}_{IJ\mu} [2]   \omega_{JI\mu} [2]
      \varepsilon_{{\rm LC}\,IJKL} [2]   )^J [1]   )^K{}_J [1]   )^L{}_J [1]
      R^K{}_{J\mu\nu} [1]   \eta^{JK} [1]   \mathcal D_J [1]   \mathfrak K^I{}_{LJ} [1]
      \mathfrak K^{IJK} [1]   \mathfrak K^{LJ}{}_J [1]   \mathfrak K_{IKJ} [1]   \mathfrak
      K_{JIK} [1]   \mathsf a^J [1]   \omega'^I{}_{J\mu} [1]   \omega^K{}_{J\nu} [1]
      \sigma_J [1]   a^{\rm Lord}_{IKJ} [1]   a^{\rm Lord}_{\mu IJ} [1]
italic j, base: j [1]
italic j, script: \gamma^j [4]   \sigma_j [4]   \Omega_j [2]   \omega^0{}_{jj} [2]   \mathbf
      e_j [1]   \mathfrak e^j [1]   \mathfrak e^j{}_j [1]   \omega^j [1]   \omega^j{}_{0j}
      [1]   \partial_j [1]   x_j [1]
italic K, base: K [3]
italic K, script: \gamma^K [12]   \mathfrak K_{IJK} [8]   \omega^K [8]   \Omega_K [4]
      \varepsilon_{\rm LC}^{IJKL} [4]   \gamma^{JK} [3]   \omega_{IJK} [3]   a^{\rm
      Lord}_{IJK} [3]   \eta_{IK} [2]   \mathcal T_{IJK} [2]   \mathfrak e_K [2]   \mathsf
      L^I{}_K [2]   \varepsilon_{{\rm LC}\,IJKL} [2]   )^K [1]   R^K [1]   \eta^{IK} [1]
      \eta^{JK} [1]   \mathfrak K^{IJK} [1]   \mathfrak K_{IKJ} [1]   \mathfrak K_{JIK} [1]
      \mathfrak e^K [1]   \omega^I{}_{K\mu} [1]   \omega^I{}_{K\nu} [1]   \omega_I{}^K [1]
      a^{\rm Lord}_{IKJ} [1]
italic k, base: k [6]   k^2 [4]   k_\mu [4]   \vec k [2]
italic k, script: \int_k [6]   \epsilon_k [4]   E^+_k [3]   E^-_k [3]   \xi^\mp_k [3]
      E^\mp_k [2]   \hat c^{(\pm)}_{\vec k,s} [2]   \xi^+_k [2]   \xi^-_k [2]   \hat
      c^{(+)}_{\vec k,\downarrow} [1]   \hat c^{(+)}_{\vec k,\uparrow} [1]   \hat
      c^{(-)}_{-\vec k,\downarrow} [1]   \hat c^{(-)}_{-\vec k,\uparrow} [1]   \sum_{\vec k}
      [1]
italic L, base: L [2]
italic L, script: \varepsilon_{\rm LC}^{IJKL} [4]   \mathcal J_{\rm ax}^L [2]   \mathcal
      J_{{\rm ax}\,L} [2]   \mathfrak K^{LJ} [2]   \varepsilon_{{\rm LC}\,IJKL} [2]   )^L
      [1]   \gamma_L [1]   \mathfrak K^I{}_{LI} [1]   \mathfrak K^I{}_{LJ} [1]
      \omega^K{}_{L\mu} [1]
italic M, base: M_{\rm LL} [14]   M_{\rm Pl} [11]   M_{\rm ball} [9]   M_{\rm Pl}^3 [8]
      M_{\max} [3]   M [2]   M_{\rm Pl}^2 [1]
italic m, base: m_\star^2 [18]   m_\star [11]   m_{\rm gr} [11]   m_{\rm ds} [8]   m^2 [1]
      m_{\rm ds}^2 [1]   m_{\rm gr}' [1]
italic N, base: N [1]
italic n, base: n_{\rm N} [19]   n [2]
italic n, script: 1_n [1]   \int_{n_{\rm N}(\mu_{\rm N})} [1]   \int_{n_{\rm N}(\mu_{\rm
      N})}^{n_{\rm N}(\mu_{\rm ref})} [1]
italic P, base: P_{\rm E} [28]   P_\iota [3]   P_\iota^2 [3]   \hat P [3]   P_{\rm E}' [1]
      \hat P^\dagger [1]
italic R, base: R [16]   R_{\rm ball} [6]   R^I{}_{J\mu\nu} [4]   R_{IJ\mu\nu} [2]
      R_{\kappa\nu} [2]   R_{\rm ball}^3 [2]   R^K{}_{J\mu\nu} [1]   R^\rho{}_{\kappa\mu\nu}
      [1]   R^\rho{}_{\kappa\rho\nu} [1]   R_{\mu\nu\rho\kappa} [1]   R_{\mu\nu} [1]
      R_{\rho\kappa\mu\nu} [1]
italic r, base: r [28]   \vec r [7]   r^2 [4]   r^3 [2]
italic r, script: \partial_r [1]   e^{-\Phi_{\rm gr}(r)} [1]   e^{2\Phi_{\rm gr}(r)} [1]
      e^{\Phi_{\rm gr}(r)} [1]
italic S, base: S [2]   S_{\rm Lord} [2]
italic s, base: s^2 [3]   s [1]
italic s, script: \hat c^{(\pm)}_{\vec k,s} [2]
italic T, base: T^\iota_{\rm I} [4]   T [1]
italic t, base: t [10]   t^2 [2]
italic t, script: \partial_t [4]   \Theta_{tt} [2]   \Omega_t [1]   \mathfrak e^0{}_t [1]
      e^{-iEt} [1]
italic u, base: u_\mu [3]   u^\mu [2]   u_\nu [1]
italic V, base: V_{\rm ds} [9]   \partial V_{\rm ds} [6]   V_{\rm c} [4]   V_{\rm torsion}
      [2]
italic v, base: v [7]   v^I [7]   v^J [6]   v^\mu [3]   v'^I [2]
italic w, base: w_{\rm E} [8]   w [1]
italic X, base: X [8]   X^\dagger [1]   X_\iota [1]
italic x, base: x [15]   x^\mu [2]   \partial x^\mu [1]   x^\nu [1]   x_1^2 [1]   x_2^2 [1]
      x_3^2 [1]   x_j [1]
italic x, script: e^{i\alpha_{\rm g}(x)} [1]
italic Y, base: Y [7]
mathbf e, base: \mathbf e_0 [7]   \mathbf e_1 [1]   \mathbf e_2 [1]   \mathbf e_3 [1]
      \mathbf e_j [1]
mathbf g, base: \mathbf g [29]   \tilde{\mathbf g} [6]   \mathbf g_1 [3]   \mathbf g_2 [2]
mathsf a, base: \mathsf a [5]   \mathsf a^I [4]   \mathsf a_1 [2]   \mathsf a_2 [2]
      \mathsf a^J [1]
mathsf C, base: \mathsf C [7]
mathsf k, base: \mathsf k_{\max}^2 [19]   \mathsf k_{\max} [18]   \mathsf k_{\max}^4 [4]
      \mathsf k_{\rm F} [2]   \mathsf k_{\max}^6 [1]   \mathsf k_{\rm F}^2 [1]
mathsf k, script: e^{-0.5\,\mathsf k_{\max}/\mathsf k_{\rm F}} [2]   \int_0^{\mathsf
      k_{\max}} [1]
mathsf L, base: \mathsf L [12]   \mathsf L^I{}_J [5]   \mathsf L^{-1} [5]   \mathsf L_{\rm
      LL} [5]   \mathsf L^I{}_K [2]   \partial\mathsf L [1]
mathsf M, base: \mathsf M_{\rm op} [4]
mathsf S, base: \mathsf S [19]   \mathsf S^{-1} [8]   \mathsf S_{\rm LL} [4]
mathsf U, base: \mathsf U [20]   \mathsf U^{-1} [2]   \mathsf U_1 [2]   \mathsf U_2 [2]
mathcal A, base: \mathcal A_\mu [8]   \mathcal A'_\mu [2]
mathcal B, base: \mathcal B_\mu [7]   \mathcal B_{\mu\nu} [5]   \mathcal B [1]   \mathcal
      B'_\mu [1]   \mathcal B^{\mu\nu} [1]   \mathcal B_\nu [1]
mathcal D, base: \mathcal D_\mu [23]   \mathcal D_\nu [10]   \mathcal D_I [5]   \mathcal
      D'_I [2]   \mathcal D'_\mu [1]   \mathcal D_J [1]   \mathcal D_\lambda [1]
mathcal J, base: \mathcal J_{\rm ax}^I [6]   \mathcal J_{{\rm ax}\,I} [5]   \mathcal J_{\rm
      ax}^L [2]   \mathcal J_{{\rm ax}\,L} [2]   \mathcal J^I_{\rm ax} [1]
mathcal L, base: \mathcal L_\Psi [4]   \mathcal L_{\rm dark} [4]   \mathcal L_{\rm torsion}
      [4]   \mathcal L_{\rm matter} [3]   \mathcal L [1]
mathcal T, base: \mathcal T_{IJK} [2]   \mathcal T^\rho{}_{\mu\nu} [1]   \mathcal
      T^\rho{}_{\nu\mu} [1]
mathcal X, base: \mathcal X^I [8]   \mathcal X^J [3]
mathcal Y, base: \mathcal Y^\iota_\mu [5]   \mathcal Y^\iota_{\mu\nu} [5]   \mathcal Y [1]
      \mathcal Y^3_\mu [1]   \mathcal Y^\iota_\nu [1]   \mathcal Y^{\iota''}_\nu [1]
      \mathcal Y^{\iota'}_\mu [1]   \mathcal Y^{\iota\,\mu\nu} [1]
mathcal Z, base: \mathcal Z_\mu [1]
mathcal Z, script: \alpha_{\mathcal Z} [5]
mathfrak b, base: \mathfrak b^I{}_\mu [9]   \mathfrak b [1]   \mathfrak b^I{}_\nu [1]
mathfrak e, base: \mathfrak e [14]   \mathfrak e^I{}_\mu [10]   \mathfrak e_I{}^\mu [9]
      \mathfrak e^I{}_\nu [3]   \mathfrak e^I{}_\rho [3]   \mathfrak e^J{}_\nu [3]
      \mathfrak e^J{}_\mu [2]   \mathfrak e_K{}^\mu [2]   \mathfrak e'^I{}_\mu [1]
      \mathfrak e^0{}_t [1]   \mathfrak e^J{}_\kappa [1]   \mathfrak e^K{}_\mu [1]
      \mathfrak e^j{}_j [1]   \mathfrak e_I{}^\rho [1]
mathfrak K, base: \mathfrak K_{IJK} [8]   \mathfrak K [1]   \mathfrak K^I{}_{LI} [1]
      \mathfrak K^I{}_{LJ} [1]   \mathfrak K^{IJK} [1]   \mathfrak K^{LJ}{}_I [1]
      \mathfrak K^{LJ}{}_J [1]   \mathfrak K_{IKJ} [1]   \mathfrak K_{JIK} [1]
mathbb C, base: \mathbb C [24]
mathbb R, base: \mathbb R^{3,1} [3]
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
| 0: the Wolfram applications of the folder `/Applications`; this computer; no stage longer than 360 seconds | every Wolfram program was started by the script that names the two applications; one run exceeded the limit and was handled as the rule requires (Section 8); the longest program now takes about 17 seconds |
| 1: written for first-year Ph.D. students; a provenance file | every term is defined in Section 1 of the document; every derivation is given in steps; this file is the provenance |
| 2: nothing invented; no shortcut | every check and number is the output of a program printed here; what is quoted or estimated is listed in Section 7 and in Section 13 of the document |
| 3: Markdown, LaTeX and PDF versions | the document and this file each exist as `.md`, `.tex` and `.pdf` |
| 4 and 10: complete in itself, no reference to other files | the document defines every symbol it uses, restates what it takes from the rest of the project, and mentions no other document |
| 5: pushed at once | committed and pushed to the repository of the project when made |
| 8: unique symbols | new symbols are distinct from all others of the project: $\Theta_{\mu\nu}$ for the energy-momentum tensor (the letter $T$ is kept for the generators of dark isospin), $\mathfrak K$ for the contortion (the calligraphic $\mathcal K$ with a hat is the pair operator), $\mathcal J_{\rm ax}$ for the axial current, $\mathsf L$ for a Lorentz matrix ($\Lambda$ is kept for the cosmological constant), $\Phi_{\rm gr}$ and $m_{\rm gr}$ for the functions of the static metric. On 5 December 2026 every letter of the document was listed by a program and read against the registry; the letters that stood for a second thing were changed (Section 8 of this file, last part) |
| 9: commented source code, instructions, execution, figures | seven programs in three languages; three figures, one for each prediction that has a curve (the expansion history, the masses and radii, the inside of a ball), each made by a program; the preference of the author for the SUNDIALS solvers over Runge-Kutta methods is met (IDA in the Wolfram program, backward differentiation and the trapezoidal rule in the others) |
