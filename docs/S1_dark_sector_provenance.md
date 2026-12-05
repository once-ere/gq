# Provenance of the document "The dark spinor, its gauge group, its potential, and the two symmetry breakings"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 4

## 0. What this file is

This is the provenance file of one document of PROJECT gq: the document with the title above, whose three versions are
the files `docs/S1_dark_sector.md`, `docs/S1_dark_sector.tex` and `docs/S1_dark_sector.pdf`. A *provenance file* is the
record of how a document came to be: who wrote it, when, from which inputs and with which tools; where each of its
statements comes from (a program, a derivation by hand, or the published literature); the complete source code of every
program, the command that runs it, and the complete output of its execution; and what went wrong on the way and how it
was corrected. This file is complete in itself: every symbol it uses is defined in Section 4, and every program and
output it speaks of is printed in Section 6.

## 1. The document

| item | value |
|:--|:--|
| title | The dark spinor, its gauge group, its potential, and the two symmetry breakings |
| what it answers | items [1], [2] and [3] of the task of PROJECT gq, as far as they concern flat space-time (Section 2 of this file states the items) |
| version described here | version 6, of 5 December 2026 |
| author of the task and of its rules | Patrick Lee Nash, Ph.D. |
| writer of the text and of the programs | the assistant of PROJECT gq, an artificial-intelligence model (Claude, made by Anthropic), working on the author's computer at his request |
| how the three versions are made | the Markdown file is written by hand; the LaTeX file is made from it by the program `md2tex.py` of the project; the PDF file is made from the LaTeX file by pdfLaTeX, run by `latexmk` |

The files of the document and the tables written by its programs, as they were when this provenance was made (SHA-256 is
a fingerprint of the content of a file: two files with the same SHA-256 have the same content). The PDF file of the
document and the two files of its figure (`figures/fig_first_breaking.pdf` and `.png`) are not in the list, because each
carries the date and time at which it was made and so changes its fingerprint each time it is made again, although its
content stays the same.

<!-- GQ:HASH docs/S1_dark_sector.md docs/S1_dark_sector.tex reports/dark/algebra_wolfram.tsv reports/dark/first_breaking_rust.tsv reports/dark/first_breaking_python.tsv reports/dark/first_breaking_wolfram.tsv reports/dark/potential_rust.tsv -->
```
docs/S1_dark_sector.md   (83180 bytes)
    sha256 776812640d3148590aa23561d1da6593e2b402fe38d86647e77178c52f480ea0
docs/S1_dark_sector.tex   (89309 bytes)
    sha256 f248a38958dee79ee8215e5b6e742d9751ac7f90c3511f47fbccf75811a2014c
reports/dark/algebra_wolfram.tsv   (1560 bytes)
    sha256 9aff9f7a6419a4e293e53292240d7d8d0737796919dc11ab63e295460d26fbb8
reports/dark/first_breaking_rust.tsv   (647 bytes)
    sha256 11edb00394bcc86e20234af071db4952c42a6b892844023ac05a7620ad080630
reports/dark/first_breaking_python.tsv   (459 bytes)
    sha256 75839d5a27b7c006928567e1f54f0bcdebc8ca49c8b63da901f1c20ba07e18ca
reports/dark/first_breaking_wolfram.tsv   (538 bytes)
    sha256 e80aa162a994a22473d62a9f1824c84c87bf4c96fa79ca8f9b33d3685968b35e
reports/dark/potential_rust.tsv   (4861 bytes)
    sha256 f441ecbca159507d547cee6364d2afcf5ed4c831b1e2b79db71dae0e077b689e
```
<!-- GQ:END -->

The command that makes the `.tex` and the `.pdf` from the `.md` (given from the top folder of the repository):

```
code/scripts/build_doc.sh docs/S1_dark_sector.md
```

It first makes the listings and outputs printed inside the document identical to the files of the repository (program
`fill_blocks.py`), then converts the Markdown to LaTeX (program `md2tex.py`), then runs `latexmk -pdf` with a time limit of
360 seconds, and reports errors, undefined references and lines that are too wide.

## 2. What was asked (the items of the task that the document answers)

In the words of this file, not of the task: **[1]** define the *dark spinor*, a quantized fermion field with four
spinor components whose components are anticommuting operators; it may have a mass (possibly zero); it interacts with
itself and with gravity; it has no charge of the Standard Model, and it carries new charges of new gauge interactions.
**[2]** give a gauge group that is the product of a compact Lie group and of a non-compact, non-unitary Lie group that
contains the Poincare group. **[3]** find these two groups and a potential, with terms quadratic and quartic in the
field, that breaks the symmetry spontaneously, leaving a product that contains ${\rm SL}(2,\mathbb C)$ and a custodial
${\rm U}(1)$; the custodial ${\rm U}(1)$ protects the mass of a new gauge boson of spin 1, the *zeugon*, which appears through a
Higgs mechanism and which must bind two dark spinors into a pair of spin zero.

**How the document reads two points of the task** (both readings are stated in the document as readings). (a) "A
four-component spinor field that carries charges of a non-abelian gauge group" is read as a four-component Dirac field
that also carries a two-valued label of the gauge group: eight components in all. (b) "The custodial ${\rm U}(1)$ protects the
mass of the zeugon" is read as: the zeugon is the gauge boson of the ${\rm U}(1)$ that survives the breaking, and the
surviving gauge invariance keeps its mass at zero, while the two other gauge bosons become massive through the Higgs
mechanism. If the author meant a different reading, the document must be revised.

**The group XXX.** In another item the task names "the gauge fields of XXX", and on 5 December 2026 its author defined
XXX: the whole gauge group is ${\rm SL}(2,\mathbb C)$ combined, as a semidirect product, with XXX. Version 4 of the document
states what this means for the gauge group chosen in it (XXX is the group of the translations together with the
compact group) and proves it with exact numbers (check X1).

## 3. Inputs

| input | what it was used for |
|:--|:--|
| the task of PROJECT gq, a message of the author of 4 December 2026 | what is asked; the rules |
| `context_M31.md`, a file of the author in the project folder (the base vocabulary of the project: quaternions, octonions, the Lorentz super-loop, the space-time M31, spinors) | the conventions for the Dirac matrices, the pairing matrix and the matrix $\mathsf E_{\rm LL}$; its statement that the spin-zero pairs of an isodoublet form an isovector, which the document derives again and the program checks (check P1) |
| E. A. Lord, "General relativity from gauge invariance", Proc. Camb. Phil. Soc. 69, 423 (1971), a PDF file in the project folder | the remark in Section 3 of the document that the Lorentz part of the non-compact group is Lord's group |

The SHA-256 fingerprints of the two input files, as they stood in the project folder when they were read:

```
4126ae868a40d43849cd32f415ca4cc29a73b0b98ca16cab202310d5e83ead28  context_M31.md
c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275  General relativity from gauge invariance.pdf
```

Neither input file is in the repository: the first is the author's working file, the second is copyrighted. The other
works that the document lists under "References" were **not opened** during this work; what the document says about them
comes from the assistant's knowledge of the literature and is marked as such in Section 7 of this file.

## 4. Symbols used in this file

Units: $c=\hbar=1$; masses and momenta in units of the momentum cutoff $\mathsf k_{\max}$.

| symbol | meaning |
|:--|:--|
| $\sigma_1,\sigma_2,\sigma_3$; $\tau_\iota$ | the Pauli matrices $\begin{pmatrix}0&1\\1&0\end{pmatrix}$, $\begin{pmatrix}0&-i\\i&0\end{pmatrix}$, $\begin{pmatrix}1&0\\0&-1\end{pmatrix}$; the same matrices acting on the dark-isospin label, $\iota=1,2,3$ |
| $1_n$, $\otimes$ | the $n\times n$ unit matrix; the Kronecker product (the index of the left factor runs slower) |
| $\gamma^\mu_{\rm LL}$, $\mu=0,1,2,3$ | the Dirac matrices in the chiral basis: $\gamma^0_{\rm LL}=\begin{pmatrix}0&1_2\\1_2&0\end{pmatrix}$, $\gamma^j_{\rm LL}=\begin{pmatrix}0&\sigma_j\\-\sigma_j&0\end{pmatrix}$ |
| $\gamma^{\rm ch}_{\rm LL}$ | the chirality matrix $i\gamma^0_{\rm LL}\gamma^1_{\rm LL}\gamma^2_{\rm LL}\gamma^3_{\rm LL}$ |
| $\mathsf E_{\rm LL}$, $C_{\rm LL}$, $\mathsf{Sing}$ | $\begin{pmatrix}0&1\\-1&0\end{pmatrix}$; the charge-conjugation matrix $i\gamma^2_{\rm LL}\gamma^0_{\rm LL}$; the pairing matrix $C_{\rm LL}\gamma^{\rm ch}_{\rm LL}$ |
| $\hat\Psi_{\rm ds}$ | the dark spinor: a quantized field with eight anticommuting components, a Dirac spinor (four components) that is also a doublet of dark isospin (two members, called $(+)$ and $(-)$) |
| ${\rm SU}(2)_{\rm I}$, ${\rm U}(1)_{\rm N}$, ${\rm U}(1)_{\rm cust}$ | the gauge group of dark isospin; that of dark fermion number; the subgroup of ${\rm SU}(2)_{\rm I}$ generated by $T^3_{\rm I}$ |
| $T^\iota_{\rm I}$, $N_{\rm f}$ | the generators $1_4\otimes\tfrac12\tau_\iota$ of dark isospin; the dark fermion number ($+1$ on $\hat\Psi_{\rm ds}$) |
| $g_{\rm I}$, $g_{\rm N}$ | the gauge couplings of ${\rm SU}(2)_{\rm I}$ and ${\rm U}(1)_{\rm N}$ |
| $\mathcal Y^\iota_\mu$, $\mathcal Z_\mu$, $\mathcal B_\mu$ | the three gauge fields of ${\rm SU}(2)_{\rm I}$; the zeugon $\mathcal Z_\mu=\mathcal Y^3_\mu$; the gauge field of ${\rm U}(1)_{\rm N}$ |
| $m_{\rm ds}$, $G_{\rm P}$ | the mass parameter and the quartic coupling of the potential $V_{\rm ds}=m_{\rm ds}\bar{\hat\Psi}_{\rm ds}\hat\Psi_{\rm ds}-\tfrac12G_{\rm P}\sum_\iota(\bar{\hat\Psi}_{\rm ds}\,i\gamma^{\rm ch}_{\rm LL}\tau_\iota\,\hat\Psi_{\rm ds})^2$, with $\bar{\hat\Psi}_{\rm ds}=\hat\Psi_{\rm ds}^\dagger(\gamma^0_{\rm LL}\otimes1_2)$ |
| $\upsilon$, $\upsilon_\star$ | the magnitude of the order parameter of the first breaking; its value at the minimum of the effective potential $V(\upsilon)$ |
| $m_\star$ | $\sqrt{m_{\rm ds}^2+\upsilon_\star^2}$, the mass of the dark spinor after the first breaking |
| $G_{\rm crit}$ | the value of $G_{\rm P}$ above which the symmetry breaks |
| $f$, $m_{\mathcal Y}$ | the decay constant of the first breaking; the mass of $\mathcal Y^1_\mu$ and $\mathcal Y^2_\mu$ |
| $k$ | a Euclidean four-momentum, or its magnitude |

## 5. Every statement of the document and the evidence for it

"Check" names a line of the output of the Wolfram program of Section 6.2; "three programs" means the programs of
Sections 6.3, 6.4 and 6.5, which use three different numerical methods.

| statement of the document | section | evidence |
|:--|:--|:--|
| $\gamma^{\rm ch}_{\rm LL}={\rm diag}(-1,-1,1,1)$ and $\mathsf{Sing}=-{\rm diag}(\mathsf E_{\rm LL},\mathsf E_{\rm LL})$ | 1 | check P0, exact |
| the definition of the dark spinor, its eight components, its anticommutators | 2 | a definition; nothing to verify |
| the group $G_{\rm gq}$, its product law, that ${\rm ISL}(2,\mathbb C)$ covers the Poincare group twice | 3 | definition and standard mathematics, stated without a program |
| Lord's matrix $S$ is the upper block of the spinor matrix | 3 | comparison of two definitions, made by hand in the text |
| the Lagrangian and the table of charges | 3 | definitions |
| $V_{\rm ds}$ is invariant under the compact group, under Lorentz transformations and under reflection | 4 | argued by hand in the text; not checked by a program |
| the Hubbard-Stratonovich replacement | 4 | completing the square, by hand in the text |
| the gauge group is ${\rm SL}(2,\mathbb C)$ combined, as a semidirect product, with the group XXX of the task; XXX is the translations together with the compact group; ${\rm SL}(2,\mathbb C)$ is not a normal subgroup | 3 | check X1 (exact group elements as $9\times9$ matrices: product law, normal subgroup, unique factorization, action of ${\rm SL}(2,\mathbb C)$) |
| the determinant of the Dirac operator is $(k^2-m_{\rm ds}^2-\upsilon^2)^4$ | 5.1 | check B1, exact |
| the formula for $V(\upsilon)$ | 5.1 | derived by hand; evaluated by three programs that agree (the Rust program compares Simpson's rule with the closed form of the integral) |
| the gap equation and the formula for $G_{\rm crit}$ | 5.2 | derived by hand; the three programs find the minimum of $V$ at the root of the gap equation and the same $G_{\rm crit}$ to 14 digits |
| the six numbers of the table of Section 5.3 | 5.3 | three programs; agreement to nine significant digits |
| the figure | 5.3 | drawn by the program of Section 6.5 from the same function $V(\upsilon)$; inspected by eye |
| $[T^3_{\rm I},\gamma^{\rm ch}_{\rm LL}\otimes\tau_3]=0$ and $T^1_{\rm I}$, $T^2_{\rm I}$ do not commute with it | 5.4 | check B2, exact |
| the axial rotation turns the mass matrix into $m_\star1_8$ | 5.4 | check B3, exact |
| the rotated generator is a mixture of a vector and an axial generator | 5.4 | check B3b, exact |
| $m_{\mathcal Y}=g_{\rm I}(\upsilon_\star/m_\star)f(m_\star)$ and the formula for $f$ | 5.4 | **not verified here**: the standard one-loop estimate, written from knowledge of the literature and only evaluated by the programs (Section 7) |
| the zeugon is massless | 5.4 | follows from the unbroken gauge invariance (check B2); argued in the text |
| the three spin-zero pair matrices are antisymmetric and Lorentz invariant, and the isosinglet pair vanishes | 6 | check P1, exact |
| the pair $\hat{\mathcal K}$ has $T^3_{\rm I}=0$ and $N_{\rm f}=2$ | 6 | check P2, exact |
| the pair is unchanged by the axial rotation | 6 | check B4, exact |
| for slow particles the pair is antisymmetric in the two spins and has total spin zero | 6 | check P4, exact (added in version 3) |
| the Coulomb law for one-boson exchange and its signs; the potential $V_{(+)(-)}(r)$ | 6 | textbook result, used without derivation; the charges that enter are those of the table of charges |
| the values $+\tfrac14$, $-\tfrac34$, $-\tfrac14$, $+\tfrac12$ of the exchange operators in isospin space | 6 | check P3, exact |
| the chain of breakings of Section 7 | 7 | a statement of what follows *if* the pairs condense; the charges are those of check P2 |
| the worked examples | 8 | arithmetic with the formulas above; the numbers $19.739$ and $20.039$ are $2\pi^2$ and the output of the three programs |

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
code/scripts/wolfram_run.sh code/wolfram/check_dark_sector.wls
(cd code/rust/dark_breaking && cargo run --release)
python3 code/python/dark_breaking.py
code/scripts/wolfram_run.sh code/wolfram/dark_breaking.wls
```

All programs of the project are executed together, and their executions recorded, by the script `run_all.sh` printed
here; the execution records of this section were written by it. No program may run longer than 360 seconds.

<!-- GQ:FILE code/scripts/run_all.sh -->
File `code/scripts/run_all.sh`:

```
lines    109
bytes    7379
sha256   fead699b41f74f72e3913a9d70f7d4bd642444c7f7ca4b37088de5b09b1b2781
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
# The order matters in five places: superfluid_wolfram reads the table written
# by superfluid_rust; gravity_python and gravity_wolfram read the results
# written by gravity_rust; darkenergy_python and darkenergy_wolfram read the
# results written by darkenergy_rust; modes_python and modes_wolfram read the
# results written by modes_rust; and the four programs of the manuscript come
# last, in this order: manuscript_numbers reads the result tables of all other
# programs and writes the registry of the numbers of the manuscript,
# manuscript_figures reads the result tables and that registry and draws the
# eleven figures, manuscript_make puts the numbers into the text, and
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
for c in lord_check dark_breaking superfluid eos gravity darkenergy modes algebra_check; do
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
second.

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

### 6.2 The exact algebra: the Wolfram program `check_dark_sector.wls`

<!-- GQ:FILE code/wolfram/check_dark_sector.wls -->
File `code/wolfram/check_dark_sector.wls`:

```
lines    165
bytes    13516
sha256   eaab46775e0773177a760a8f2771c616c5a45a01798247d814c3db0a46028f76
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
   check_dark_sector.wls  --  PROJECT gq, items [1]-[3]: exact algebra of the
   dark spinor, of its spin-zero pairs and of the first symmetry breaking.

   SYMBOLS (registry of the MASTER provenance):
     gamma^mu_LL  chiral Dirac matrices; gammaCh = i g0 g1 g2 g3 = diag(-1,-1,1,1)
     C_LL = i gamma^2 gamma^0;  Sing = C_LL gammaCh  (pairing matrix, 4x4)
     E = {{0,1},{-1,0}};  tau_iota  Pauli matrices on dark isospin
     the dark spinor Psi_ds: 8 components, Dirac index slower, isospin faster
     S_LL(g) = diag(M(g~), M(g))  Lorentz action on Dirac spinors
     T^iota_I = 1_4 (x) tau_iota/2  dark isospin;  N_f = 1  dark fermion number
     first breaking: mass matrix  Mop = m_ds 1_8 + i upsilon (gammaCh (x) tau_3)
   CHECKS
     P1  pair matrices Sing(x)E tau_iota are antisymmetric (a pair of
         anticommuting fields survives) and Lorentz invariant; Sing(x)E is
         symmetric (its pair vanishes identically).
     P2  the iota = 3 pair has T3 charge 0 and fermion number 2; the pairs
         iota = 1, 2 are moved by T3 (the three pairs form an isovector).
     P3  the exchange of one gauge boson of SU(2)_I between two members of the
         doublet has, in the two-particle isospin space C^2 (x) C^2, the
         operator  sum_a (tau_a/2)(x)(tau_a/2)  (its sign is the sign of the
         potential energy: + repels, - attracts).  Its value is +1/4 on the
         three symmetric (isovector) states and -3/4 on the antisymmetric
         (isosinglet) state.  The zeugon alone, (tau_3/2)(x)(tau_3/2), has the
         value -1/4 on both states made of one member (+) and one member (-),
         and +1/4 on (+)(+) and (-)(-); the two bosons Y^1, Y^2 that become
         massive contribute +1/2 on the symmetric (+)(-) state.  So a spin-zero
         pair (necessarily an isovector, check P1) is repelled when SU(2)_I is
         unbroken and attracted by the zeugon, at distances beyond the range of
         Y^1 and Y^2, when SU(2)_I is broken to U(1)_cust.
     B1  det(gamma.k - Mop) = (k^2 - m^2 - upsilon^2)^4: both isospin members
         have the mass sqrt(m^2 + upsilon^2).
     B2  [T^3, gammaCh(x)tau3] = 0, [T^1, .] != 0, [T^2, .] != 0:
         SU(2)_I -> U(1)_cust.
     B3  the axial rotation R = exp(i theta gammaCh tau3 /2), tan theta =
         upsilon/m, turns Mop into sqrt(m^2+upsilon^2) 1_8; it turns T^1 into a
         mixture cos(theta) T^1 +- sin(theta) gammaCh(x)tau2/2 of a vector and
         an axial generator (used for the mass of Y^1, Y^2).
     B4  the iota = 3 pair is invariant under this axial rotation.
     P4  the spin of the pair.  For two slow particles, psi = (phi, phi)/sqrt 2 with two-component phi (the
         form of a Dirac spinor at rest in the chiral basis), psi_+^T Sing psi_- = - phi_+^T E phi_-
         = -(phi_+up phi_-down - phi_+down phi_-up): the pair is antisymmetric in the two spins.  The
         antisymmetric spin state (up down - down up) has total spin 0 (sigma_1.sigma_2 = -3, (S_1 + S_2)^2 = 0);
         the symmetric state (up down + down up) has total spin 1 (sigma_1.sigma_2 = +1, (S_1 + S_2)^2 = 2).
         So the pair operator contains the two spin orders with OPPOSITE signs: it is the spin singlet.
     X1  the structure of the gauge group, and the factor that the task calls XXX.  An element of
         G_gq = [SU(2)_I x U(1)_N] x ISL(2,C) is a triple (M, a, U): M a complex 2x2 matrix of determinant 1,
         a a translation (four real numbers), U a unitary 2x2 matrix (an SU(2) matrix times a phase), with
         the product (M1, a1, U1)(M2, a2, U2) = (M1 M2, L(M1) a2 + a1, U1 U2), L(M) the Lorentz matrix of M.
         The task defines XXX by  cg x| ncg = SL(2,C) x| XXX  (x| : semidirect product).  Checked with exact numbers:
         (a) the triples (1, a, U) form a subgroup that is NORMAL (g n g^-1 is again of this form for every g);
             it is the group R^{3,1} x SU(2)_I x U(1)_N of the translations and the compact group;
         (b) every element is, in exactly one way, the product (1, a, U)(M, 0, 1) of an element of that subgroup
             and an element of SL(2,C);
         (c) SL(2,C) acts on the subgroup by (M,0,1)(1,a,U)(M,0,1)^-1 = (1, L(M) a, U): it Lorentz-transforms
             the translations and leaves the compact part alone;
         (d) SL(2,C) itself is NOT normal: (1,a,1)(M,0,1)(1,a,1)^-1 = (M, a - L(M) a, 1) contains a translation.
         So G_gq = SL(2,C) x| XXX with XXX = R^{3,1} x SU(2)_I x U(1)_N, and each coset g SL(2,C) contains exactly
         one element of XXX: this is the sense of "XXX = (cg x| ncg)/SL(2,C)" for this gauge group.
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_dark_sector.wls   (from the top folder of the repository)
   OUTPUT: reports/dark/algebra_wolfram.tsv  (columns: id, what, verdict)
   =========================================================================== *)

results = {};
record[id_, what_, verdict_] := (AppendTo[results, {id, what, verdict}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]);
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
blk[a_, b_] := ArrayFlatten[{{a, 0}, {0, b}}];
g = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];
gCh = I g[[1]] . g[[2]] . g[[3]] . g[[4]];
CLL = I g[[3]] . g[[1]];
Sing = CLL . gCh;
E2 = {{0, 1}, {-1, 0}};
id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8];
kp = KroneckerProduct;
T[i_] := kp[id4, s[[i]]/2];

SeedRandom[5];
rq[] := RandomInteger[{-4, 4}]/RandomInteger[{1, 3}];
M2 = Module[{a = 2 + I, b = rq[] + I rq[], c = rq[] + I rq[]}, {{a, b}, {c, (1 + b c)/a}}];   (* an exact element of SL(2,C) *)
SL = blk[Inverse[ConjugateTranspose[M2]], M2];                                               (* S_LL *)
record["P0", "gammaCh = diag(-1,-1,1,1); Sing = -diag(E,E)",
  If[zeroQ[gCh - DiagonalMatrix[{-1, -1, 1, 1}]] && zeroQ[Sing + blk[E2, E2]], "verified", "FAILS"]];
Module[{pairs = Table[kp[Sing, E2 . s[[i]]], {i, 3}], singlet = kp[Sing, E2], q3, qN},
  record["P1", "Sing(x)E tau_i antisymmetric and Lorentz invariant; Sing(x)E symmetric (its pair of anticommuting fields vanishes)",
   If[AllTrue[pairs, zeroQ[# + Transpose[#]] &] && AllTrue[pairs, zeroQ[Transpose[kp[SL, s0]] . # . kp[SL, s0] - #] &] &&
      zeroQ[singlet - Transpose[singlet]], "verified", "FAILS"]];
  (* charge of a pair matrix P under a generator X: X^T P + P X *)
  q3 = Transpose[T[3]] . pairs[[3]] + pairs[[3]] . T[3];
  qN = 2 pairs[[3]];
  record["P2", "the iota=3 pair has T3 charge 0 and fermion number 2; the iota=1 pair is moved by T3 (isovector)",
   If[zeroQ[q3] && zeroQ[Transpose[id8] . pairs[[3]] + pairs[[3]] . id8 - qN] &&
      ! zeroQ[Transpose[T[3]] . pairs[[1]] + pairs[[1]] . T[3]], "verified", "FAILS"]]];

Module[{tt = Sum[kp[s[[a]]/2, s[[a]]/2], {a, 3}], t33 = kp[s[[3]]/2, s[[3]]/2],
   sym0 = {0, 1, 1, 0}, anti0 = {0, 1, -1, 0}, pp = {1, 0, 0, 0}, mm = {0, 0, 0, 1}},
  (* basis of C^2 (x) C^2: (+)(+), (+)(-), (-)(+), (-)(-);  sym0 and anti0 are the two states with T3 = 0 *)
  record["P3", "one-boson exchange in isospin space: all three bosons +1/4 (isovector), -3/4 (isosinglet); zeugon alone -1/4 on (+)(-), +1/4 on (+)(+) and (-)(-); Y1 and Y2 give +1/2 on the symmetric (+)(-) state",
   If[tt . sym0 == sym0/4 && tt . pp == pp/4 && tt . mm == mm/4 && tt . anti0 == -3 anti0/4 &&
      t33 . sym0 == -sym0/4 && t33 . anti0 == -anti0/4 && t33 . pp == pp/4 && t33 . mm == mm/4 &&
      (tt - t33) . sym0 == sym0/2, "verified", "FAILS"]]];

Module[{pp = {pu, pd}, qq = {qu, qd}, up, um, ss, stot2, anti = {0, 1, -1, 0}, symm = {0, 1, 1, 0}},
  up = Join[pp, pp]/Sqrt[2]; um = Join[qq, qq]/Sqrt[2];                      (* slow particles of the members (+) and (-) *)
  ss = Sum[kp[s[[j]], s[[j]]], {j, 3}];                                        (* sigma_1 . sigma_2 on the two spins *)
  stot2 = Sum[MatrixPower[(kp[s[[j]], s0] + kp[s0, s[[j]]])/2, 2], {j, 3}];    (* the square of the total spin *)
  record["P4", "slow particles: psi_+^T Sing psi_- = -(phi_+up phi_-down - phi_+down phi_-up); the antisymmetric spin state has total spin 0, the symmetric one total spin 1: the pair is the spin singlet",
   If[zeroQ[up . Sing . um + (pu qd - pd qu)] && zeroQ[ss . anti + 3 anti] && zeroQ[stot2 . anti] &&
      zeroQ[ss . symm - symm] && zeroQ[stot2 . symm - 2 symm], "verified", "FAILS"]]];

Module[{m, u, k0, k1, k2, k3, Mop, Dk, det, A, th, R, newM, t1, P, Msq},
  A = kp[gCh, s[[3]]];
  Mop = m id8 + I u A;
  Dk = Sum[{1, -1, -1, -1}[[mu]] {k0, k1, k2, k3}[[mu]] kp[g[[mu]], s0], {mu, 4}] - Mop;
  det = Factor[Det[Dk]];
  record["B1", "det(gamma.k - Mop) = (k^2 - m^2 - upsilon^2)^4: both isospin members have mass sqrt(m^2+upsilon^2)",
   If[zeroQ[det - (k0^2 - k1^2 - k2^2 - k3^2 - m^2 - u^2)^4], "verified", "FAILS"]];
  record["B2", "[T3, gammaCh(x)tau3] = 0, [T1, .] != 0, [T2, .] != 0  (SU(2)_I -> U(1)_cust)",
   If[zeroQ[T[3] . A - A . T[3]] && ! zeroQ[T[1] . A - A . T[1]] && ! zeroQ[T[2] . A - A . T[2]], "verified", "FAILS"]];
  (* psi = R psi'; psibar Mop psi = psibar' (R Mop R) psi' because A anticommutes with gamma^0 *)
  R = MatrixExp[I th A/2];
  newM = Simplify[R . Mop . R /. {m -> Msq Cos[th], u -> Msq Sin[th]}];
  record["B3", "an axial rotation exp(+-i theta gammaCh tau3/2), tan theta = upsilon/m, turns Mop into sqrt(m^2+upsilon^2) 1_8",
   If[zeroQ[Simplify[newM - Msq id8]] || zeroQ[Simplify[(newM /. th -> -th) /. {Sin[-th] -> -Sin[th]}] - Msq id8] ||
      zeroQ[Simplify[MatrixExp[-I th A/2] . (Msq Cos[th] id8 + I Msq Sin[th] A) . MatrixExp[-I th A/2] - Msq id8]], "verified", "FAILS"]];
  t1 = Simplify[MatrixExp[-I th A/2] . T[1] . MatrixExp[I th A/2]];
  record["B3b", "the rotated T1 is cos(theta) T1 +- sin(theta) gammaCh(x)tau2/2: a vector-axial mixture",
   If[zeroQ[Simplify[t1 - (Cos[th] T[1] + Sin[th] kp[gCh, s[[2]]]/2)]] || zeroQ[Simplify[t1 - (Cos[th] T[1] - Sin[th] kp[gCh, s[[2]]]/2)]], "verified", "FAILS"]];
  P = kp[Sing, E2 . s[[3]]];
  record["B4", "the iota=3 pair is invariant under the axial rotation (pairing compatible with the first breaking)",
   If[zeroQ[Simplify[Transpose[R] . P . R - P]], "verified", "FAILS"]]];

(* ---- X1: the gauge group as SL(2,C) x| XXX ---- *)
Module[{sig = Join[{s0}, s], eta = DiagonalMatrix[{1, -1, -1, -1}], lor, elem, slc, uni, m1, m2, a1, a2, u1, u2, g1, g2, nn, hh, conj, l1},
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
  record["X1", "gauge group: (1,a,U) is a normal subgroup (translations and compact group = the task's XXX); every element is uniquely (1,a,U)(M,0,1); SL(2,C) Lorentz-transforms the translations; SL(2,C) is not normal: G_gq = SL(2,C) x| XXX",
   If[zeroQ[Det[m1] - 1] && zeroQ[Det[m2] - 1] && zeroQ[ConjugateTranspose[u1] . u1 - s0] && zeroQ[ConjugateTranspose[u2] . u2 - s0] &&
      zeroQ[Im[l1]] && zeroQ[Transpose[l1] . eta . l1 - eta] &&                                        (* L(M) is a real Lorentz matrix *)
      zeroQ[g1 . g2 - elem[m1 . m2, l1 . a2 + a1, u1 . u2]] &&                                         (* the product law *)
      zeroQ[conj - elem[s0, l1 . a2, u1 . u2 . Inverse[u1]]] &&                                        (* (a): normal *)
      zeroQ[g1 - elem[s0, a1, u1] . elem[m1, {0, 0, 0, 0}, s0]] &&                                     (* (b): the factorization *)
      zeroQ[hh . elem[s0, a2, u2] . Inverse[hh] - elem[s0, l1 . a2, u2]] &&                            (* (c): the action *)
      zeroQ[elem[s0, a2, s0] . hh . Inverse[elem[s0, a2, s0]] - elem[m1, a2 - l1 . a2, s0]] &&         (* (d) *)
      ! zeroQ[a2 - l1 . a2], "verified", "FAILS"]]];

Export["reports/dark/algebra_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/dark/algebra_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN dark_algebra_wolfram -->
Execution record of the program `dark_algebra_wolfram`:

```
program         dark_algebra_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_dark_sector.wls
started (UTC)   2026-12-05T08:31:50Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    12
output sha256   d9ae752f075183f70c0afa18deeb85db844d1d205da0bee22fea5c868ab6c0dc
```

Complete output of this execution (standard output and error output):

~~~~
P0   verified  gammaCh = diag(-1,-1,1,1); Sing = -diag(E,E)
P1   verified  Sing(x)E tau_i antisymmetric and Lorentz invariant; Sing(x)E symmetric (its pair of anticommuting fields vanishes)
P2   verified  the iota=3 pair has T3 charge 0 and fermion number 2; the iota=1 pair is moved by T3 (isovector)
P3   verified  one-boson exchange in isospin space: all three bosons +1/4 (isovector), -3/4 (isosinglet); zeugon alone -1/4 on (+)(-), +1/4 on (+)(+) and (-)(-); Y1 and Y2 give +1/2 on the symmetric (+)(-) state
P4   verified  slow particles: psi_+^T Sing psi_- = -(phi_+up phi_-down - phi_+down phi_-up); the antisymmetric spin state has total spin 0, the symmetric one total spin 1: the pair is the spin singlet
B1   verified  det(gamma.k - Mop) = (k^2 - m^2 - upsilon^2)^4: both isospin members have mass sqrt(m^2+upsilon^2)
B2   verified  [T3, gammaCh(x)tau3] = 0, [T1, .] != 0, [T2, .] != 0  (SU(2)_I -> U(1)_cust)
B3   verified  an axial rotation exp(+-i theta gammaCh tau3/2), tan theta = upsilon/m, turns Mop into sqrt(m^2+upsilon^2) 1_8
B3b  verified  the rotated T1 is cos(theta) T1 +- sin(theta) gammaCh(x)tau2/2: a vector-axial mixture
B4   verified  the iota=3 pair is invariant under the axial rotation (pairing compatible with the first breaking)
X1   verified  gauge group: (1,a,U) is a normal subgroup (translations and compact group = the task's XXX); every element is uniquely (1,a,U)(M,0,1); SL(2,C) Lorentz-transforms the translations; SL(2,C) is not normal: G_gq = SL(2,C) x| XXX
written reports/dark/algebra_wolfram.tsv
~~~~
<!-- GQ:END -->

### 6.3 The first breaking in Rust: the program `dark_breaking`

<!-- GQ:FILE code/rust/dark_breaking/Cargo.toml -->
File `code/rust/dark_breaking/Cargo.toml`:

```
lines    11
bytes    311
sha256   cc666b9a80fed8a263d6eba464e6fa690115f918763004937e7f632136e34857
```

~~~~
[package]
name = "dark_breaking"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, items [1]-[3]: the first symmetry breaking of the dark spinor (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/dark_breaking/src/main.rs -->
File `code/rust/dark_breaking/src/main.rs`:

```
lines    161
bytes    7343
sha256   a19ddda4f5ffd3c6a797d3408380efbfb3594e6e8642ff0ed3f75efb4074d202
```

~~~~
//! dark_breaking -- PROJECT gq, items [1]-[3]: the first spontaneous symmetry
//! breaking of the dark spinor, SU(2)_I -> U(1)_cust, in the mean-field
//! (Hubbard-Stratonovich) treatment of the potential V_ds.
//!
//! THE MODEL (symbols of the MASTER provenance of gq).
//! The dark spinor Psi_ds is a Dirac field that is a doublet of dark isospin.
//! Its potential is
//!     V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gammaCh tau_iota Psi)^2 ,
//! a quadratic (mass) term and a quartic term in the pseudoscalar, isovector
//! channel (gammaCh: the chirality matrix; tau_iota: Pauli matrices on dark
//! isospin; G_P > 0 has the dimension 1/mass^2).  Writing the quartic term with
//! an auxiliary isovector field Upsilon^iota (the order parameter) and
//! integrating out the dark spinor in a constant Upsilon^iota = (0,0,upsilon)
//! gives the effective potential (Euclidean momenta, cutoff k_max)
//!     V(upsilon) = upsilon^2/(2 G_P)
//!                  - 4 Int d^4k/(2 pi)^4 ln[1 + upsilon^2/(k^2 + m_ds^2)] ,
//! where 4 = (2 isospin members) x (4 Dirac components)/2.  With
//! Int d^4k/(2 pi)^4 = (1/(8 pi^2)) Int k^3 dk, its stationary points obey
//! upsilon = 0 or the GAP EQUATION
//!     1/G_P = (1/(2 pi^2)) [ k_max^2 - M^2 ln(1 + k_max^2/M^2) ],  M^2 = m_ds^2 + upsilon^2.
//! A solution upsilon_star > 0 exists exactly when G_P > G_crit,
//!     G_crit = 2 pi^2 / [ k_max^2 - m_ds^2 ln(1 + k_max^2/m_ds^2) ]   (= 2 pi^2/k_max^2 for m_ds = 0).
//! Then both members of the doublet have the mass m_star = sqrt(m_ds^2 + upsilon_star^2),
//! and the gauge bosons Y^1, Y^2 of the two broken generators get the mass
//!     m_Y = g_I (upsilon_star/m_star) f(m_star),
//!     f(M)^2 = (M^2/(4 pi^2)) [ ln(1 + k_max^2/M^2) - k_max^2/(k_max^2 + M^2) ],
//! (the decay constant of the Nambu-Jona-Lasinio model for one colour, taken
//! from the literature and not re-derived by this program; the factor
//! upsilon/m_star is the sine of the axial angle of check B3b), while the
//! zeugon Z = Y^3 stays massless.
//!
//! UNITS: k_max = 1 (all masses in units of k_max, G_P in units of 1/k_max^2).
//! METHOD: the integral over k is done by composite Simpson quadrature (20000
//! intervals) AND by its closed form; the two must agree.  The gap equation is
//! solved by bisection.  The minimum of V is located independently by a scan.
//! BUILD AND RUN (from code/rust/dark_breaking):  cargo run --release
//! OUTPUT: reports/dark/first_breaking_rust.tsv (quantity, value) and
//!         reports/dark/potential_rust.tsv (upsilon, V for G_P below and above G_crit).

use std::f64::consts::PI;
use std::fmt::Write as _;

const K_MAX: f64 = 1.0;

/// the one-loop integral  I(u) = Int_0^kmax k^3 ln[1 + u^2/(k^2+m^2)] dk  by Simpson's rule
fn loop_integral_simpson(u: f64, m: f64) -> f64 {
    let n = 20000;
    let h = K_MAX / n as f64;
    let f = |k: f64| k * k * k * (1.0 + u * u / (k * k + m * m)).ln();
    let mut s = f(0.0) + f(K_MAX);
    for i in 1..n {
        s += f(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0
}
/// closed form of Int_0^K k^3 ln(k^2 + a) dk = (1/4)[(K^4 - a^2) ln(K^2 + a) + a^2 ln a - K^4/2 + a K^2]
fn j_closed(a: f64) -> f64 {
    let k2 = K_MAX * K_MAX;
    let la = if a > 0.0 { a * a * a.ln() } else { 0.0 };
    0.25 * ((k2 * k2 - a * a) * (k2 + a).ln() + la - k2 * k2 / 2.0 + a * k2)
}
fn loop_integral_closed(u: f64, m: f64) -> f64 {
    j_closed(m * m + u * u) - j_closed(m * m)
}
/// effective potential V(upsilon)
fn v_eff(u: f64, m: f64, g_p: f64) -> f64 {
    u * u / (2.0 * g_p) - loop_integral_closed(u, m) / (2.0 * PI * PI)
}
/// right side of the gap equation as a function of M^2
fn gap_rhs(msq: f64) -> f64 {
    let k2 = K_MAX * K_MAX;
    let l = if msq > 0.0 { msq * (1.0 + k2 / msq).ln() } else { 0.0 };
    (k2 - l) / (2.0 * PI * PI)
}
fn g_crit(m: f64) -> f64 {
    1.0 / gap_rhs(m * m)
}
/// solve 1/G_P = gap_rhs(M^2) for M^2 by bisection (gap_rhs decreases with M^2)
fn solve_gap(m: f64, g_p: f64) -> Option<f64> {
    if g_p <= g_crit(m) {
        return None;
    }
    let (mut lo, mut hi) = (m * m, 100.0);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid) > 1.0 / g_p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}
fn f_decay(msq: f64) -> f64 {
    let k2 = K_MAX * K_MAX;
    (msq / (4.0 * PI * PI) * ((1.0 + k2 / msq).ln() - k2 / (k2 + msq))).sqrt()
}

fn main() {
    // benchmark parameters (units of k_max)
    let m_ds = 0.05;
    let g_above = 30.0; // above the critical coupling: broken phase
    let g_below = 15.0; // below: symmetric phase
    let gc = g_crit(m_ds);
    let msq = solve_gap(m_ds, g_above).expect("no solution above G_crit");
    let m_star = msq.sqrt();
    let ups = (msq - m_ds * m_ds).sqrt();
    // check 1: Simpson against the closed form
    let d_int = (loop_integral_simpson(ups, m_ds) - loop_integral_closed(ups, m_ds)).abs();
    // check 2: the minimum of V found by a scan agrees with the gap equation
    let (mut best_u, mut best_v) = (0.0, f64::INFINITY);
    for i in 0..=200000 {
        let u = i as f64 * 5e-6;
        let v = v_eff(u, m_ds, g_above);
        if v < best_v {
            best_v = v;
            best_u = u;
        }
    }
    // check 3: below G_crit the minimum is at upsilon = 0
    let below_min_at_zero = (1..=1000).all(|i| v_eff(i as f64 * 1e-3, m_ds, g_below) > v_eff(0.0, m_ds, g_below));
    let f = f_decay(msq);
    let depth = v_eff(ups, m_ds, g_above) - v_eff(0.0, m_ds, g_above);

    let rows: Vec<(&str, f64)> = vec![
        ("m_ds", m_ds),
        ("G_crit(m_ds)", gc),
        ("G_crit(0) = 2 pi^2", 2.0 * PI * PI),
        ("G_P (broken benchmark)", g_above),
        ("upsilon_star", ups),
        ("m_star = sqrt(m_ds^2+upsilon_star^2)", m_star),
        ("upsilon_star from the scan of V", best_u),
        ("V(upsilon_star) - V(0)", depth),
        ("f(m_star)", f),
        ("m_Y / g_I = (upsilon_star/m_star) f", ups / m_star * f),
        ("m_Z (zeugon)", 0.0),
        ("check: |Simpson - closed form| of the loop integral", d_int),
        ("check: |upsilon_scan - upsilon_gap|", (best_u - ups).abs()),
        ("check: minimum at 0 for G_P = 15 (1 = yes)", if below_min_at_zero { 1.0 } else { 0.0 }),
    ];
    let mut out = String::from("quantity\tvalue\n");
    for (k, v) in &rows {
        println!("{:55} {:.12}", k, v);
        let _ = writeln!(out, "{}\t{:.12e}", k, v);
    }
    let ok = d_int < 1e-9 && (best_u - ups).abs() < 1e-5 && below_min_at_zero && depth < 0.0;
    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(out, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/dark/");
    std::fs::write(format!("{root}first_breaking_rust.tsv"), out).expect("write");
    // the potential for the figure, relative to V(0)
    let mut pot = String::from("upsilon\tV_below\tV_above\n");
    for i in 0..=120 {
        let u = i as f64 * 0.005;
        let _ = writeln!(pot, "{:.4}\t{:.10e}\t{:.10e}", u, v_eff(u, m_ds, g_below) - v_eff(0.0, m_ds, g_below), v_eff(u, m_ds, g_above) - v_eff(0.0, m_ds, g_above));
    }
    std::fs::write(format!("{root}potential_rust.tsv"), pot).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN dark_breaking_rust -->
Execution record of the program `dark_breaking_rust`:

```
program         dark_breaking_rust
language        Rust
command         cd code/rust/dark_breaking && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T08:31:51Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    15
output sha256   1accc5a24bceeaf460e399abc350a0b7c0bdf13d7b9a49de2d08f14a4088bd51
```

Complete output of this execution (standard output and error output):

~~~~
m_ds                                                    0.050000000000
G_crit(m_ds)                                            20.039498758633
G_crit(0) = 2 pi^2                                      19.739208802179
G_P (broken benchmark)                                  30.000000000000
upsilon_star                                            0.425417072572
m_star = sqrt(m_ds^2+upsilon_star^2)                    0.428345287865
upsilon_star from the scan of V                         0.425415000000
V(upsilon_star) - V(0)                                  -0.000583415496
f(m_star)                                               0.068822744001
m_Y / g_I = (upsilon_star/m_star) f                     0.068352264187
m_Z (zeugon)                                            0.000000000000
check: |Simpson - closed form| of the loop integral     0.000000000000
check: |upsilon_scan - upsilon_gap|                     0.000002072572
check: minimum at 0 for G_P = 15 (1 = yes)              1.000000000000
ALL CHECKS PASS: true
~~~~
<!-- GQ:END -->

### 6.4 The first breaking in Python: the program `dark_breaking.py`

<!-- GQ:FILE code/python/dark_breaking.py -->
File `code/python/dark_breaking.py`:

```
lines    104
bytes    4493
sha256   4273e120e822cc8d6526b8b5a400f32f4a221566a23d65fc7c81849848ffe1c6
```

~~~~
#!/usr/bin/env python3
"""
dark_breaking.py -- PROJECT gq, items [1]-[3]: the first symmetry breaking of
the dark spinor, computed independently of the Rust program dark_breaking.

MODEL.  V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gammaCh tau_iota Psi)^2.
With the order parameter upsilon (the vacuum value of the auxiliary isovector
field) and a Euclidean momentum cutoff k_max = 1 (the unit of mass),

    V(upsilon) = upsilon^2/(2 G_P) - (1/(2 pi^2)) Int_0^1 k^3 ln[1 + upsilon^2/(k^2+m_ds^2)] dk .

METHOD (different from the Rust program on purpose): the integral is done by
Gauss-Legendre quadrature with 64 nodes computed here by Newton iteration; the
minimum of V is found by golden-section search on V itself (the gap equation
is NOT used to find it); the gap equation
    1/G_P = (1/(2 pi^2)) [1 - M^2 ln(1 + 1/M^2)],  M^2 = m_ds^2 + upsilon^2,
is then evaluated at the minimum as a check, and the critical coupling
G_crit = 2 pi^2 / [1 - m_ds^2 ln(1 + 1/m_ds^2)] is found as the coupling at
which the curvature of V at upsilon = 0 changes sign.

USE:    python3 code/python/dark_breaking.py      (standard library only)
OUTPUT: reports/dark/first_breaking_python.tsv  (quantity, value)
NAMES:  m_ds, G_P, upsilon, m_star, G_crit as in the MASTER provenance of gq.
"""
import math
import sys
from pathlib import Path


def gauss_legendre(n: int) -> tuple[list[float], list[float]]:
    """Nodes and weights of the n-point Gauss-Legendre rule on [-1, 1]."""
    xs, ws = [], []
    for i in range(1, n + 1):
        x = math.cos(math.pi * (i - 0.25) / (n + 0.5))      # first guess
        dp = 1.0
        for _ in range(100):
            p0, p1 = 1.0, x
            for k in range(2, n + 1):                       # Legendre recurrence
                p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
            dp = n * (x * p1 - p0) / (x * x - 1.0)
            dx = p1 / dp
            x -= dx
            if abs(dx) < 1e-15:
                break
        xs.append(x)
        ws.append(2.0 / ((1.0 - x * x) * dp * dp))
    return xs, ws


XS, WS = gauss_legendre(64)


def integral(f, a: float, b: float) -> float:
    half, mid = 0.5 * (b - a), 0.5 * (a + b)
    return half * sum(w * f(mid + half * x) for x, w in zip(XS, WS))


def v_eff(u: float, m: float, g_p: float) -> float:
    loop = integral(lambda k: k ** 3 * math.log(1.0 + u * u / (k * k + m * m)), 0.0, 1.0)
    return u * u / (2.0 * g_p) - loop / (2.0 * math.pi ** 2)


def golden_min(f, a: float, b: float) -> float:
    r = (math.sqrt(5.0) - 1.0) / 2.0
    c, d = b - r * (b - a), a + r * (b - a)
    for _ in range(200):
        if f(c) < f(d):
            b, d = d, c
            c = b - r * (b - a)
        else:
            a, c = c, d
            d = a + r * (b - a)
    return 0.5 * (a + b)


def main() -> int:
    m_ds, g_p = 0.05, 30.0
    ups = golden_min(lambda u: v_eff(u, m_ds, g_p), 0.05, 1.0)
    m_star = math.hypot(m_ds, ups)
    gap_residual = 1.0 / g_p - (1.0 - m_star ** 2 * math.log(1.0 + 1.0 / m_star ** 2)) / (2.0 * math.pi ** 2)
    # critical coupling: V''(0) = 1/G - (1/pi^2) Int k^3/(k^2+m^2) dk changes sign at G_crit
    curv_int = integral(lambda k: k ** 3 / (k * k + m_ds * m_ds), 0.0, 1.0) / math.pi ** 2
    g_crit = 1.0 / curv_int
    g_crit_formula = 2.0 * math.pi ** 2 / (1.0 - m_ds ** 2 * math.log(1.0 + 1.0 / m_ds ** 2))
    depth = v_eff(ups, m_ds, g_p) - v_eff(0.0, m_ds, g_p)
    f = math.sqrt(m_star ** 2 / (4 * math.pi ** 2) * (math.log(1 + 1 / m_star ** 2) - 1 / (1 + m_star ** 2)))
    rows = [("m_ds", m_ds), ("G_crit(m_ds) from the curvature of V", g_crit), ("G_crit(m_ds) from the formula", g_crit_formula),
            ("G_P (broken benchmark)", g_p), ("upsilon_star (minimum of V)", ups), ("m_star", m_star),
            ("V(upsilon_star) - V(0)", depth), ("f(m_star)", f), ("m_Y / g_I", ups / m_star * f),
            ("check: residual of the gap equation at the minimum", gap_residual)]
    ok = abs(gap_residual) < 1e-7 and abs(g_crit - g_crit_formula) < 1e-9 and depth < 0
    out = Path(__file__).resolve().parents[2] / "reports" / "dark" / "first_breaking_python.tsv"
    with open(out, "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:55s} {v:.12f}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"all checks pass (1 = yes)\t{1 if ok else 0}\n")
    print("ALL CHECKS PASS:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN dark_breaking_python -->
Execution record of the program `dark_breaking_python`:

```
program         dark_breaking_python
language        Python
command         timeout -k 10 360 python3 code/python/dark_breaking.py
started (UTC)   2026-12-05T08:31:51Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    11
output sha256   1a3a73210a254c27df01d9f094289609e2b0f85addfcfdc47fc91f69b4c6b376
```

Complete output of this execution (standard output and error output):

~~~~
m_ds                                                    0.050000000000
G_crit(m_ds) from the curvature of V                    20.039498758633
G_crit(m_ds) from the formula                           20.039498758633
G_P (broken benchmark)                                  30.000000000000
upsilon_star (minimum of V)                             0.425417071895
m_star                                                  0.428345287192
V(upsilon_star) - V(0)                                  -0.000583415496
f(m_star)                                               0.068822743969
m_Y / g_I                                               0.068352264153
check: residual of the gap equation at the minimum      -0.000000000030
ALL CHECKS PASS: True
~~~~
<!-- GQ:END -->

### 6.5 The first breaking in the Wolfram Language, and the figure: the program `dark_breaking.wls`

<!-- GQ:FILE code/wolfram/dark_breaking.wls -->
File `code/wolfram/dark_breaking.wls`:

```
lines    60
bytes    5245
sha256   62e093da4a394798f46678988e84d39ae5bb7e62be839728a9dceabd8bb60ac2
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
   dark_breaking.wls -- PROJECT gq, items [1]-[3]: the first symmetry breaking
   of the dark spinor; third, independent computation (after Rust and Python)
   and the figure.

   MODEL.  V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gammaCh tau_iota Psi)^2;
   order parameter upsilon; Euclidean cutoff k_max = 1 (unit of mass):
     V(upsilon) = upsilon^2/(2 G_P) - (1/(2 Pi^2)) Integrate[k^3 Log[1 + upsilon^2/(k^2 + m_ds^2)], {k,0,1}].
   METHOD.  The integral is done symbolically by Integrate (exact closed form);
   the stationary point is found with FindRoot on dV/dupsilon; the critical
   coupling from the exact curvature of V at upsilon = 0.
   OUTPUT.  reports/dark/first_breaking_wolfram.tsv (quantity, value);
            figures/fig_first_breaking.pdf and .png: V(upsilon) - V(0) for G_P
            below and above G_crit (solid and dashed lines, readable in black
            and white; the colours are from a colour-blind-safe palette).
   RUN:  code/scripts/wolfram_run.sh code/wolfram/dark_breaking.wls   (from the top folder of the repository)
   =========================================================================== *)
mds = 1/20; gAbove = 30; gBelow = 15;
loop[u_, m_] = Integrate[k^3 Log[1 + u^2/(k^2 + m^2)], {k, 0, 1}, Assumptions -> u > 0 && m > 0];
V[u_, m_, gp_] := u^2/(2 gp) - loop[u, m]/(2 Pi^2);
V0[m_, gp_] := Limit[V[u, m, gp], u -> 0, Direction -> "FromAbove"];
(* curvature at 0: V''(0) = 1/G - (1/Pi^2) Int k^3/(k^2+m^2) dk *)
gcrit = 1/(Integrate[k^3/(k^2 + mds^2), {k, 0, 1}]/Pi^2);
ups = u /. FindRoot[D[V[u, mds, gAbove], u] == 0, {u, 2/5}, WorkingPrecision -> 30];
mstar = Sqrt[mds^2 + ups^2];
depth = V[ups, mds, gAbove] - V0[mds, gAbove];
f = Sqrt[mstar^2/(4 Pi^2) (Log[1 + 1/mstar^2] - 1/(1 + mstar^2))];
gapRes = 1/gAbove - (1 - mstar^2 Log[1 + 1/mstar^2])/(2 Pi^2);
rows = {{"m_ds", N[mds, 12]}, {"G_crit(m_ds)", N[gcrit, 12]}, {"G_P (broken benchmark)", N[gAbove, 12]},
   {"upsilon_star", N[ups, 12]}, {"m_star", N[mstar, 12]}, {"V(upsilon_star) - V(0)", N[depth, 12]},
   {"f(m_star)", N[f, 12]}, {"m_Y / g_I", N[ups/mstar f, 12]}, {"check: residual of the gap equation", N[gapRes, 6]}};
Scan[Print[StringPadRight[#[[1]], 45], ToString[N[#[[2]], 12], InputForm]] &, rows];
ok = Abs[gapRes] < 10^-12 && depth < 0;
Print["ALL CHECKS PASS: ", ok];
Export["reports/dark/first_breaking_wolfram.tsv",
  Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[N[#[[2]], 12], InputForm]} &, rows], {{"all checks pass (1 = yes)", If[ok, 1, 0]}}], "TSV"];
(* figure *)
(* the constants V(0) are computed BEFORE the plot: inside Plot the variable u is a number *)
v0Below = V0[mds, gBelow]; v0Above = V0[mds, gAbove];
(* the labels of the figure are typeset with the symbols of the project: k_max in sans-serif, italic letters with roman labels *)
it[s_] := Style[s, Italic]; kmaxS = Subscript[Style["k", FontFamily -> "Helvetica"], "max"];
fig = Plot[{10^4 (V[u, mds, gBelow] - v0Below), 10^4 (V[u, mds, gAbove] - v0Above)}, {u, 0.001, 0.6},
   PlotStyle -> {Directive[RGBColor[0, 0.447, 0.698], AbsoluteThickness[2]], Directive[RGBColor[0.835, 0.369, 0], AbsoluteThickness[2], Dashed]},
   Frame -> True, FrameLabel -> {Row[{"order parameter  ", "\[Upsilon]", " / ", kmaxS}], Row[{Superscript["10", "4"], " [", it["V"], "(", "\[Upsilon]", ") \[Minus] ", it["V"], "(0)] / ", Superscript[kmaxS, "4"]}]},
   PlotRange -> {{0, 0.6}, {-8, 12}}, LabelStyle -> Directive[Black, 13], ImageSize -> 520,
   PlotLegends -> Placed[LineLegend[{Row[{Subscript[it["G"], "P"], " = ", ToString[gBelow], " / ", Superscript[kmaxS, "2"], ": symmetric"}],
      Row[{Subscript[it["G"], "P"], " = ", ToString[gAbove], " / ", Superscript[kmaxS, "2"], ": broken"}]}, LabelStyle -> 11], {0.78, 0.66}],
   Epilog -> {Black, PointSize[0.018], Point[{N[ups], 10^4 N[depth]}], Text[Style[Row[{"minimum ", Subscript["\[Upsilon]", "\[Star]"], " = ", ToString[NumberForm[N[ups], {3, 3}]], " ", kmaxS}], 11], {N[ups], 10^4 N[depth] - 1.3}],
     Text[Style[Row[{"critical coupling ", Subscript[it["G"], "crit"], " = ", ToString[NumberForm[N[gcrit], {4, 2}]], " / ", Superscript[kmaxS, "2"]}], 11], {0.468, 2.4}]},
   PlotLabel -> Style[Row[{"First breaking: ", Subscript["SU(2)", "I"], " \[Rule] ", Subscript["U(1)", "cust"], "   (", Subscript[it["m"], "ds"], " = ", ToString[N[mds]], " ", kmaxS, ")"}], 13, Black]];
Export["figures/fig_first_breaking.pdf", fig];
Export["figures/fig_first_breaking.png", fig, ImageResolution -> 200];
Print["written figures/fig_first_breaking.pdf and .png"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN dark_breaking_wolfram -->
Execution record of the program `dark_breaking_wolfram`:

```
program         dark_breaking_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/dark_breaking.wls
started (UTC)   2026-12-05T08:31:51Z
run time        7 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    13
output sha256   1dbb0ca8d593874d8ee5669da7bddc1ccecc38c48c69de25e7362186df4c50de
```

Complete output of this execution (standard output and error output):

~~~~
m_ds                                         0.05`12.
G_crit(m_ds)                                 20.03949875863323089274596695947365237485`12.
G_P (broken benchmark)                       30.`12.
upsilon_star                                 0.42541707257245670774191338907247938353`12.
m_star                                       0.42834528786496402549211772716061599343`12.
V(upsilon_star) - V(0)                       -0.00058341549601570918129069396429945144`12.
f(m_star)                                    0.06882274400128679450656689710241544592`12.
m_Y / g_I                                    0.06835226418706641265611696434784214654`12.
check: residual of the gap equation          0``31.303848690722926
ALL CHECKS PASS: True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_first_breaking.pdf and .png
~~~~
<!-- GQ:END -->

**The message in this output.** When the kernel writes the PNG file of the figure it prints the message
"RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed." The kernel wants to
fetch an add-on for the metadata of images from the internet, and on the computer of the project the kernel is not
allowed to use the internet (the setting of its add-on manager that allows the internet is switched off). The PNG file is
written all the same; it and the PDF file of the figure were inspected by eye and show the two curves, the legend, the
marked minimum and the labels. The message appears only at the writing of a PNG file; the numbers of the program are
computed and printed before it.

### 6.6 The programs that make the three versions of the document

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

1. **The decay constant $f$ and the mass $m_{\mathcal Y}$.** The formula $f(M)^2=4M^2\int\frac{d^4k}{(2\pi)^4}(k^2+M^2)^{-2}$ is
   the standard one-loop expression of the model of Nambu and Jona-Lasinio. The assistant wrote it from its knowledge of
   the literature; the review usually cited for it (Klevansky 1992) was not opened. The programs evaluate the formula;
   they do not derive it. Its value depends on the way the integral is cut off. The number
   $m_{\mathcal Y}=0.0684\,g_{\rm I}\mathsf k_{\max}$ is therefore an estimate.
2. **The absence of anomalies** for gauge couplings that treat both chiralities alike is a standard result, quoted without
   derivation.
3. **The Coulomb law** for the exchange of one massless vector boson, with its signs, is a textbook result, quoted without
   derivation. The exchange of the two massive gauge bosons at short distances enters only through its sign and its range.
4. **The mean-field treatment.** The effective potential $V(\upsilon)$ is the result of integrating out the dark spinor for a
   constant order parameter; fluctuations of the order parameter are neglected. This is an approximation of the document,
   not a result.
5. **The invariances of $V_{\rm ds}$** (Section 4 of the document) are argued in the text and were not tested by a program.
6. **The cited works.** Of the works listed in the document under "References", only Lord's paper was read during this work.

## 8. Corrections and incidents

| date (UTC) | what happened | what was done |
|:--|:--|:--|
| 5 December 2026 | the first version of the Wolfram program that draws the figure recomputed a constant inside the plotting command and printed warnings | the constant is computed once, before the plot; the program was run again without warnings; the figure was inspected |
| 5 December 2026 | **deviation from rule 0 of the project.** The rule requires the applications WolframScript and Wolfram of the folder `/Applications`. The command `wolframscript` belongs to the first, but by default it started the kernel of a second Wolfram installation in the home folder of the computer; the two Wolfram programs of this document had been run on that kernel | a script that names the required kernel explicitly; a test at the top of each Wolfram program that stops it on any other kernel; both programs run again on the required kernel: the tables they write were identical, byte for byte, to those written before |
| 5 December 2026 | version 1 of the document sent the reader to other documents of the project in four places, which the rules of the project forbid | version 2 states in place what is needed and mentions no other document; it prints the programs and their outputs in an appendix |
| 5 December 2026 | the message of the kernel at the writing of the PNG file (Section 6.5) | explained in Section 6.5; the figure was inspected |
| 5 December 2026 | version 1 said that the formula for $f$ was "taken from the literature", which could be read as "looked up" | version 2 says that it was written from knowledge of the literature and not looked up |
| 5 December 2026 | the author of the task defined the placeholder XXX of the task (the gauge group with ${\rm SL}(2,\mathbb C)$ taken out) and ordered the correction of the project's wrong reading (XXX = the compact group) before anything else. The document itself had not used the wrong reading, but it had not stated the structure of the gauge group that the definition refers to | version 4 of the document adds the paragraph on XXX in its Section 3 and the exact check that version 4 called G1 and that is called X1 from version 5 on |
| 5 December 2026 | while the manuscript of the project was written, a search of all result tables for labels of checks that occur twice found one: the label G1 named the check of the structure of the gauge group in the program of this document and also the first of the six checks G1 to G6 of the program that checks the spinor connection in an expanding universe | version 5 of the document and its program call the check X1; the program was run again and gives the same result for all eleven checks; no other label occurs in two programs that check different things |

**The letters of the document (rule 8 of the project), 5 December 2026.** Rule 8 of the project asks that no symbol
stand for two different objects anywhere in the project. To apply it to this document, a program of the project
(`manuscript_symbols.py`, printed below) listed every letter of the mathematics of the document: each Greek letter, each
Latin letter in a special font and each italic Latin letter, with the accents and signs in front of it, its labels, its
subscripts and its superscripts, and, for a letter that stands inside a subscript or a superscript, the symbol that
carries it. The list was read letter by letter against the registry of the symbols of the project, and every letter
that stood for a second thing was changed: an element of ${\rm SL}(2,\mathbb C)$ is written with a unit bi-quaternion $\mathbf g$ and its matrix $M_{\rm LL}(\mathbf g)$ (it was a matrix written with the letter of a mass); the matrix of Lord's paper carries the label Lord; the pseudoscalar densities are $P_\iota$ (they were written with the letter that stands for any matrix); a two-component spinor is $\zeta$ (it was written with the letter of a scalar field); the angle of one rotation is given by its cosine and sine; the upper limit of one integral is $\mathsf k_{\max}$. In the figure of the document the labels are now typeset with the symbols of the text, the numbers in them are written by the program (they had been typed by hand and agreed with its output), and the legend no longer covers a curve. The document says the same in the note of its version 6, in
the section that says how its results were obtained; that note quotes the former letters, which is why some of them
still stand in the list below. No statement and no number of the document changed.

**A fault of the first form of that program, said plainly.** The program was first written, on the same day, for the
manuscript of the project. In that form it listed an italic Latin letter only if no other letter stood directly in front
of it or behind it, and it did not list the letters inside subscripts and superscripts at all, although its description
claimed more. The assistant found this when it applied the program to the earlier documents of the project: a letter
that it had just read in a formula was missing from the list. The program was completed, and all lists were made and
read again; the list below is that of the completed program.

The list of the letters of the document as it now is (the file `reports/symbols/S1_dark_sector.txt`, written by the program):

<!-- GQ:FILE reports/symbols/S1_dark_sector.txt -->
File `reports/symbols/S1_dark_sector.txt`:

```
lines    118
bytes    6542
sha256   b8c925fbd609139ca5494fd47ff02b0ed4e70ae7f91eacc4c5444c107abfefbe
```

~~~~
The letters of the mathematics of the document docs/S1_dark_sector.md
65 letters; 170 forms at the base level, 73 forms inside subscripts and superscripts.
Each entry: the form, and in brackets how often it occurs.
'base': the letter with what stands in front of it and behind it.
'script': the letter stands inside the subscript or superscript shown.

Greek alpha, base: \alpha_{\rm g} [1]
Greek alpha, script: e^{i\alpha_{\rm g}} [1]
Greek delta, base: \delta^3 [2]   \delta_{ab} [2]
Greek eta, base: \eta^{\mu\nu} [1]   \eta_{\mu\nu} [1]
Greek gamma, base: \gamma^{\rm ch}_{\rm LL} [14]   \gamma^\mu_{\rm LL} [6]   \gamma^0_{\rm
      LL} [4]   \gamma^2_{\rm LL} [2]   \gamma^\nu_{\rm LL} [2]   \gamma^1_{\rm LL} [1]
      \gamma^3_{\rm LL} [1]   \gamma^j_{\rm LL} [1]
Greek iota, base: \iota [7]   \iota' [1]   \iota'' [1]
Greek iota, script: \Upsilon^\iota [13]   \tau_\iota [12]   P_\iota [9]   \mathcal Y^\iota
      [9]   T^\iota [2]   X_\iota [1]   \mathcal Y^{\iota''} [1]   \mathcal Y^{\iota'} [1]
      \mathcal Y^{\iota\,\mu\nu} [1]   \sum_{\iota=1} [1]   \sum_{\iota} [1]
Greek mu, base: \mu [2]
Greek mu, script: \mathcal B_\mu [7]   \gamma^\mu [6]   \mathcal Y^\iota_\mu [5]
      \partial_\mu [4]   \mathcal B_{\mu\nu} [3]   \mathcal Y^1_\mu [3]   \mathcal Y^2_\mu
      [3]   \mathcal Y^\iota_{\mu\nu} [3]   \mathcal Z_\mu [3]   \sigma_\mu [3]   \mathcal
      D_\mu [2]   \mathcal Y^3_\mu [2]   \mathsf a^\mu [2]   \eta^{\mu\nu} [1]
      \eta_{\mu\nu} [1]   \mathcal B^{\mu\nu} [1]   \mathcal Y^{1,2}_\mu [1]   \mathcal
      Y^{\iota'}_\mu [1]   \mathcal Y^{\iota\,\mu\nu} [1]   \mathcal Z^\mu [1]   \partial
      x^\mu [1]   x^\mu [1]
Greek nu, base: \nu [2]
Greek nu, script: \mathcal B_{\mu\nu} [3]   \mathcal Y^\iota_{\mu\nu} [3]   \gamma^\nu [2]
      \partial_\nu [2]   \eta^{\mu\nu} [1]   \eta_{\mu\nu} [1]   \mathcal B^{\mu\nu} [1]
      \mathcal B_\nu [1]   \mathcal Y^\iota_\nu [1]   \mathcal Y^{\iota''}_\nu [1]
      \mathcal Y^{\iota\,\mu\nu} [1]   \sigma_\nu [1]
Greek phi, base: \phi [1]
Greek pi, base: \pi [11]   \pi^2 [7]
Greek Psi, base: \hat\Psi_{\rm ds} [19]   \bar{\hat\Psi}_{\rm ds} [5]   \Psi_{\rm ds} [3]
      \hat\Psi^{\mathsf T}_{\rm ds} [3]   \hat\Psi_{{\rm ds},a} [3]   \bar\Psi_{\rm ds} [2]
      \hat\Psi_{{\rm ds},b} [2]   \hat\Psi^\dagger_{{\rm ds},b} [1]   \hat\Psi_{\rm
      ds}^\dagger [1]
Greek psi, base: \hat\psi^{(-)}_{\rm ds} [5]   \hat\psi^{(+)}_{\rm ds} [4]   \bar\psi [1]
      \hat\psi^{(+)\mathsf T}_{\rm ds} [1]   \psi [1]   \psi^{(+)\mathsf T} [1]   \psi^{(-)}
      [1]
Greek sigma, base: \sigma_0 [3]   \sigma_\mu [3]   \sigma_1 [2]   \sigma_j [2]   \sigma_2
      [1]   \sigma_3 [1]   \sigma_\nu [1]
Greek tau, base: \tau_\iota [12]   \tau_3 [6]   \tau_2 [2]
Greek theta, base: \theta [1]
Greek Upsilon, base: \Upsilon^\iota [13]   \Upsilon^1 [1]   \Upsilon^2 [1]
Greek upsilon, base: \upsilon [16]   \upsilon_\star [10]   \upsilon^2 [8]
Greek zeta, base: \zeta [5]   \zeta_\downarrow [2]   \zeta_\uparrow [2]
      \zeta^{(+)}_\downarrow [1]   \zeta^{(+)}_\uparrow [1]   \zeta^{(-)}_\downarrow [1]
      \zeta^{(-)}_\uparrow [1]
sign hbar, base: \hbar [1]
italic a, base: a [3]
italic a, script: \hat\Psi_{{\rm ds},a} [3]   \delta_{ab} [2]   \mathsf P_{ab} [1]
      \sum_{a,b} [1]
italic b, base: b [3]
italic b, script: \delta_{ab} [2]   \hat\Psi_{{\rm ds},b} [2]   \hat\Psi^\dagger_{{\rm
      ds},b} [1]   \mathsf P_{ab} [1]   \sum_{a,b} [1]
italic C, base: C_{\rm LL} [4]
italic c, base: c [1]
italic d, base: d [9]   d^4 [4]
italic e, base: e^{-im_\star t} [1]   e^{i\alpha_{\rm g}} [1]
italic f, base: f [8]
italic G, base: G_{\rm P} [15]   G_{\rm gq} [7]   G_{\rm XXX} [6]   G_{\rm crit} [6]
      G_{\rm ncg} [5]   G_{\rm cg} [4]
italic g, base: g_{\rm I} [12]   g_{\rm N} [6]   g_{\rm I}^2 [5]   g_{\rm N}^2 [3]
italic i, base: i [16]
italic i, script: e^{-im_\star t} [1]   e^{i\alpha_{\rm g}} [1]
italic j, base: j [1]
italic j, script: \sigma_j [2]   \gamma^j [1]
italic K, base: K [1]
italic k, base: k [10]   k^2 [8]   k^3 [3]
italic M, base: M_{\rm LL} [16]   M^2 [13]   M [5]
italic m, base: m_{\mathcal Y} [12]   m_\star [11]   m_{\rm ds} [10]   m_{\rm ds}^2 [8]
      m_{\mathcal Z} [2]   m_{\mathcal B} [1]   m_{\mathcal Y^1} [1]   m_{\mathcal Y^2} [1]
      m_{\mathcal Z}^2 [1]
italic m, script: e^{-im_\star t} [1]
italic N, base: N_{\rm f} [5]
italic n, base: n [2]
italic n, script: 1_n [1]
italic P, base: P_\iota [9]
italic q, base: q_1 [3]   q_2 [3]
italic r, base: r [7]
italic S, base: S_{\rm Lord} [6]   S [2]   S_{\rm Lord}^\dagger [2]
italic T, base: T^3_{\rm I} [6]   T^1_{\rm I} [2]   T^\iota_{\rm I} [2]   T^{1}_{\rm I} [1]
      T^{2}_{\rm I} [1]
italic t, base: t [4]
italic t, script: e^{-im_\star t} [1]
italic V, base: V [14]   V_{\rm ds} [5]   V_{(+)(-)} [1]
italic X, base: X [6]   X^\dagger [1]   X^{\mathsf T} [1]   X_\iota [1]
italic x, base: \vec x [3]   \partial x^\mu [1]   x [1]   x^3 [1]   x^\mu [1]
italic Y, base: Y [4]
italic y, base: \vec y [3]
mathbf e, base: \mathbf e_0 [6]
mathbf g, base: \mathbf g [31]   \mathbf g_1 [8]   \mathbf g_2 [6]   \tilde{\mathbf g} [6]
mathsf a, base: \mathsf a [8]   \mathsf a_1 [4]   \mathsf a_2 [4]   \mathsf a^\mu [2]
mathsf E, base: \mathsf E_{\rm LL} [9]
mathsf k, base: \mathsf k_{\max}^2 [15]   \mathsf k_{\max} [12]   \mathsf k_{\max}^4 [1]
mathsf k, script: \int_0^{\mathsf k_{\max}} [2]
mathsf L, base: \mathsf L_{\rm LL} [5]
mathsf P, base: \mathsf P [4]   \mathsf P_{ab} [1]
mathsf S, base: \mathsf S_{\rm LL} [6]
mathsf T, script: \hat\Psi^{\mathsf T} [3]   )^{\mathsf T} [2]   X^{\mathsf T} [1]
      \hat\psi^{(+)\mathsf T} [1]   \psi^{(+)\mathsf T} [1]
mathsf U, base: \mathsf U [11]   \mathsf U_1 [2]   \mathsf U_2 [2]
mathcal B, base: \mathcal B_\mu [7]   \mathcal B_{\mu\nu} [3]   \mathcal B^{\mu\nu} [1]
      \mathcal B_\nu [1]
mathcal B, script: m_{\mathcal B} [1]
mathcal D, base: \mathcal D_\mu [2]
mathcal K, base: \hat{\mathcal K} [5]
mathcal L, base: \mathcal L [1]
mathcal Y, base: \mathcal Y^\iota_\mu [5]   \mathcal Y^1_\mu [3]   \mathcal Y^2_\mu [3]
      \mathcal Y^\iota_{\mu\nu} [3]   \mathcal Y^3_\mu [2]   \mathcal Y^\iota_\nu [1]
      \mathcal Y^{1,2}_\mu [1]   \mathcal Y^{\iota''}_\nu [1]   \mathcal Y^{\iota'}_\mu [1]
      \mathcal Y^{\iota\,\mu\nu} [1]
mathcal Y, script: m_{\mathcal Y} [12]   m_{\mathcal Y^1} [1]   m_{\mathcal Y^2} [1]
mathcal Z, base: \mathcal Z_\mu [3]   \mathcal Z^\mu [1]
mathcal Z, script: m_{\mathcal Z} [3]
mathbb C, base: \mathbb C [23]
mathbb R, base: \mathbb R^{3,1} [3]
word Sing, base: \mathsf{Sing} [9]
~~~~
<!-- GQ:END -->

The program that makes the list, and the record of its last execution:

<!-- GQ:FILE code/python/manuscript_symbols.py -->
File `code/python/manuscript_symbols.py`:

```
lines    450
bytes    20109
sha256   c1285f2bd5fb526fd77a2969fbed2e0aa0a01dce556647e9e718775092b13a4a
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
    "docs/S1_dark_sector_provenance.md",
    "docs/S4_superfluid_provenance.md",
    "docs/S5_superfluid_modes_provenance.md",
    "docs/S6_dark_matter_dark_energy_provenance.md",
    "docs/S7_Lord_gauge_theory_provenance.md",
    "docs/S8_gravity_provenance.md",
    "manuscript/toward_quantum_gravity_provenance.md",
    "manuscript/cover_letter.md",
    "manuscript/cover_letter_provenance.md",
    "manuscript/submission_information.md",
    "manuscript/submission_information_provenance.md",
    "TASK_RECORD.md",
    "HANDOFF.md",
    "provenance/deviations/D1_wolfram_kernel.md",
    "provenance/deviations/D2_made_up_value.md",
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
started (UTC)   2026-12-05T08:33:39Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    28
output sha256   5ffda4a15747d3f13eea9eb90907720082bfa6b933bfac52f26ebaa16bec42fc
```

Complete output of this execution (standard output and error output):

~~~~
manuscript_symbols: version 2: every letter, also next to another letter and inside subscripts and superscripts
manuscript_symbols: manuscript/toward_quantum_gravity.tex                 137 letters   651 base forms   396 script forms
manuscript_symbols: docs/S1_dark_sector.md                                 65 letters   170 base forms    73 script forms
manuscript_symbols: docs/S4_superfluid.md                                  43 letters   106 base forms    35 script forms
manuscript_symbols: docs/S5_superfluid_modes.md                            50 letters   111 base forms    25 script forms
manuscript_symbols: docs/S6_dark_matter_dark_energy.md                     83 letters   252 base forms    60 script forms
manuscript_symbols: docs/S7_Lord_gauge_theory.md                           75 letters   420 base forms   544 script forms
manuscript_symbols: docs/S8_gravity.md                                     89 letters   393 base forms   329 script forms
manuscript_symbols: docs/S1_dark_sector_provenance.md                      38 letters    71 base forms    16 script forms
manuscript_symbols: docs/S4_superfluid_provenance.md                       20 letters    46 base forms    14 script forms
manuscript_symbols: docs/S5_superfluid_modes_provenance.md                 47 letters   112 base forms    24 script forms
manuscript_symbols: docs/S6_dark_matter_dark_energy_provenance.md          57 letters   103 base forms    11 script forms
manuscript_symbols: docs/S7_Lord_gauge_theory_provenance.md                39 letters    93 base forms    73 script forms
manuscript_symbols: docs/S8_gravity_provenance.md                          64 letters   106 base forms    46 script forms
manuscript_symbols: manuscript/toward_quantum_gravity_provenance.md        11 letters    14 base forms     1 script forms
manuscript_symbols: manuscript/cover_letter.md                              0 letters     0 base forms     0 script forms
manuscript_symbols: manuscript/cover_letter_provenance.md                   0 letters     0 base forms     0 script forms
manuscript_symbols: manuscript/submission_information.md                    1 letters     1 base forms     0 script forms
manuscript_symbols: manuscript/submission_information_provenance.md         1 letters     1 base forms     0 script forms
manuscript_symbols: TASK_RECORD.md                                         51 letters    84 base forms    38 script forms
manuscript_symbols: HANDOFF.md                                             90 letters   206 base forms   118 script forms
manuscript_symbols: provenance/deviations/D1_wolfram_kernel.md              0 letters     0 base forms     0 script forms
manuscript_symbols: provenance/deviations/D2_made_up_value.md              10 letters    13 base forms     2 script forms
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
| 0: the Wolfram applications of the folder `/Applications`; this computer; no stage longer than 360 seconds | met since the correction of Section 8; the longest program of this document ran 7 seconds |
| 1: written for first-year Ph.D. students; a provenance file | every term is defined at first use and in Section 1 of the document; this file is the provenance |
| 2: nothing invented; no shortcut | every number is the output of a program printed here; what is not verified is listed in Section 7 |
| 3: Markdown, LaTeX and PDF versions | the document and this file each exist as `.md`, `.tex` and `.pdf` |
| 4 and 10: complete in itself, no reference to other files | version 2 of the document defines every symbol it uses and mentions no other document; literature is cited for credit only |
| 5: pushed at once | committed and pushed to the repository of the project when made |
| 8: unique symbols | the symbols are those of the registry of the project; in particular $\mathsf k_{\max}$ is the cutoff (never $\Lambda$), $\gamma^{\rm ch}_{\rm LL}$ the chirality matrix (never $\gamma^5$), $\tau_\iota$ only for dark isospin. On 5 December 2026 every letter of the document was listed by a program and read against the registry; the letters that stood for a second thing were changed (Section 8 of this file, last part) |
| 9: commented source code, instructions, execution, figures | four programs in three languages (Rust, Python, Wolfram), each printed with its command and its output; one figure, made by a program |
