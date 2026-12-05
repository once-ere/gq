# Provenance of the document "Lord's gauge theory of gravitation, read and understood"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 2

## 0. What this file is

This is the provenance file of one document of PROJECT gq: the document with the title above, whose three versions are
the files `docs/S7_Lord_gauge_theory.md`, `docs/S7_Lord_gauge_theory.tex` and `docs/S7_Lord_gauge_theory.pdf`. A
*provenance file* is the record of how a document came to be: who wrote it, when, from which inputs and with which tools;
where each of its statements comes from (a program, a derivation by hand, or the published literature); the complete
source code of every program, the command that runs it, and the complete output of its execution; and what went wrong on
the way and how it was corrected. This file is complete in itself: every symbol it uses is defined in Section 4, and
every program and output it speaks of is printed in Section 6.

## 1. The document

| item | value |
|:--|:--|
| title | Lord's gauge theory of gravitation, read and understood |
| what it answers | item [7], parts (i) to (iv), of the task of PROJECT gq (Section 2 of this file states them) |
| version described here | version 3, of 5 December 2026 (version 3 changed letters only; see the last part of Section 8 of this file) |
| author of the task and of its rules | Patrick Lee Nash, Ph.D. |
| writer of the text and of the programs | the assistant of PROJECT gq, an artificial-intelligence model (Claude, made by Anthropic), working on the author's computer at his request |
| how the three versions are made | the Markdown file is written by hand; the LaTeX file is made from it by the program `md2tex.py` of the project; the PDF file is made from the LaTeX file by pdfLaTeX, run by `latexmk` |

The files of the document and the tables written by its programs, as they were when this provenance was made (SHA-256 is
a fingerprint of the content of a file: two files with the same SHA-256 have the same content). The PDF file of the
document is not in the list, because it carries the date and time at which it was made and so changes its fingerprint
each time it is made again, although its content stays the same.

<!-- GQ:HASH docs/S7_Lord_gauge_theory.md docs/S7_Lord_gauge_theory.tex reports/lord/checks_part1_wolfram.tsv reports/lord/checks_part2_wolfram.tsv reports/lord/dictionary_wolfram.tsv reports/lord/checks_rust.tsv -->
```
docs/S7_Lord_gauge_theory.md   (174565 bytes)
    sha256 d9320f64a6f6bdb330d289139c274433fc3fe481a3639866aa9715459cc77a53
docs/S7_Lord_gauge_theory.tex   (182128 bytes)
    sha256 5397b97976ee357f2b8d7f34470644238e3b19d6aec2ef9146a30d74cd91ad13
reports/lord/checks_part1_wolfram.tsv   (5703 bytes)
    sha256 e121fb0d0ca5fc4f2a27272a4602b4f8ee72f066570a9416a96568bf77545213
reports/lord/checks_part2_wolfram.tsv   (3328 bytes)
    sha256 55b1c2e651415019a1299418ca6628a592e367447ce7db9e087df73bf54cc2d1
reports/lord/dictionary_wolfram.tsv   (942 bytes)
    sha256 f9d53904116ec40e89fa4d58e042fd0dbb933cb350a2a97ae3fde1dce5ecf8f9
reports/lord/checks_rust.tsv   (1955 bytes)
    sha256 892b8e8094bc9790b93d3a463d9c80b5eed2eb83f86c8287a6c436c4bcedae4d
```
<!-- GQ:END -->

The command that makes the `.tex` and the `.pdf` from the `.md` (given from the top folder of the repository):

```
code/scripts/build_doc.sh docs/S7_Lord_gauge_theory.md
```

It first makes the listings and outputs printed inside the document identical to the files of the repository (program
`fill_blocks.py`), then converts the Markdown to LaTeX (program `md2tex.py`), then runs `latexmk -pdf` with a time limit of
360 seconds, and reports errors, undefined references and lines that are too wide.

## 2. What was asked (the parts of the task that the document answers)

In the words of this file, not of the task. The task names one paper, E. A. Lord, "General relativity from gauge
invariance", Proc. Camb. Phil. Soc. 69, 423 (1971), gives the SHA-256 fingerprint of its PDF file, and says that the
paper is copyrighted: it must never be put into the repository, no long passage of it may be copied, at most a short
phrase may be quoted, and everything else must be written in the assistant's own words and in the symbols of the
project. It then asks for: **(i)** a supplementary document that derives again every equation of the paper that the
project uses, with Lord's equation numbers; **(ii)** a check, by programs written for this purpose and not copied from
earlier work, of every equation of Lord's Section 4 against his own definitions; **(iii)** a record of what was
understood, in the task record, in the handoff file and in a memory note; **(iv)** the dictionary between Lord's group
of the local changes of representation and the ${\rm SL}(2,\mathbb C)$ of the project (the unit bi-quaternions, acting on the
space-time M31 and on the spinors of the super-loop), proved object by object.

**How the conditions on the copyrighted paper were met.** The PDF file was read on the author's computer and is not in
the repository (the list of files that the repository ignores names it). Its fingerprint was computed and agrees with the
one in the task; it is printed in Section 3. The document does not reproduce the paper: it states each equation in the
symbols of the project and derives it. The document quotes one phrase of five words from the paper, in quotation marks,
in its Section 6; version 1 quoted three more short phrases, which version 2 replaced by paraphrases.

## 3. Inputs

| input | what it was used for |
|:--|:--|
| the task of PROJECT gq, a message of the author of 4 December 2026 | what is asked; the rules |
| the PDF file of Lord's paper in the project folder | the subject of the document. The file is a scan without a text layer; its Sections 1, 3, 4 and 5 were read from images of the pages rendered at 150 and 160 dots per inch, and Sections 2 and 3 were read for the summary of Section 3 of the document |
| `context_M31.md`, a file of the author in the project folder (the base vocabulary of the project: quaternions, octonions, the Lorentz super-loop, the space-time M31, spinors) | the definitions of the bi-quaternions, of their matrices $M_{\rm LL}$, of the spinor matrix $\mathsf S_{\rm LL}$ and the Lorentz matrix $\mathsf L_{\rm LL}$, of the canonical frame of M31, and of the action of the unit bi-quaternions on the spinor charges of the super-loop, which Section 8 of the document compares with Lord's objects |

The SHA-256 fingerprints of the two input files, as they stood in the project folder when they were read:

```
c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275  General relativity from gauge invariance.pdf
4126ae868a40d43849cd32f415ca4cc29a73b0b98ca16cab202310d5e83ead28  context_M31.md
```

The other works that the document lists under "References" (Bargmann and Wigner; Utiyama; Kibble; Sciama; Misner, Thorne
and Wheeler) were **not opened** during this work. What Section 6 of the document says about them is written from the
assistant's knowledge of the literature.

## 4. Symbols used in this file

| symbol | meaning |
|:--|:--|
| [4.14] | an equation number in square brackets is the number that the equation carries in Lord's paper |
| S1-1 to S1-12, S4-1 to S4-32 | names of the checks made by the two Wolfram programs of Sections 6.2 and 6.3 (exact arithmetic) |
| R1 to R17 | names of the checks made by the Rust program of Section 6.5 (floating-point arithmetic) |
| D0 to D7 | names of the checks of the dictionary made by the Wolfram program of Section 6.4 (exact arithmetic) |
| $\sigma_0,\sigma_1,\sigma_2,\sigma_3$ | the unit matrix $1_2$ and the Pauli matrices $\begin{pmatrix}0&1\\1&0\end{pmatrix}$, $\begin{pmatrix}0&-i\\i&0\end{pmatrix}$, $\begin{pmatrix}1&0\\0&-1\end{pmatrix}$ |
| $\eta$ | the Minkowski metric ${\rm diag}(1,-1,-1,-1)$ |
| $\gamma^\mu$, $\gamma^5$, $C$ | Lord's Dirac matrices, chirality matrix and charge-conjugation matrix, in his letters (in the document: $\gamma^\mu$, $\gamma^5_{\rm Lord}$, $C_{\rm LL}$) |
| $S$ | in Lord's letters, a complex $2\times2$ matrix of determinant 1: a change of representation, $\sigma^\mu\mapsto S\sigma^\mu S^\dagger$ (the dagger is the Hermitian conjugate). In the document it is $S_{\rm Lord}$ |
| $L$, $\Lambda$ | in Lord's letters, the $2\times2$ matrix of determinant 1 of a Lorentz rotation and the coefficients of its Lorentz transformation. In the document they are $L_{\rm Lord}$ and the entries of the Lorentz matrix $\mathsf L$ |
| $d_a$ | Lord's four derivations (operators that obey the product rule and need not commute); in the document $d_I$. This file quotes Lord's equations in his own letters, with his frame indices $a,b,c,e,f$ and his Greek indices, because its tables report what is printed in his paper |
| $\Gamma_a$, $g$, $a_{abc}$ | Lord's spinor connection, his coupling constant, his potentials, $\Gamma_a=\tfrac12g\,a_{abc}\gamma^{bc}$ with $\gamma^{bc}=\tfrac12(\gamma^b\gamma^c-\gamma^c\gamma^b)$ |
| $C_{ba}{}^e$ | Lord's connection coefficients for vectors |
| $h_a{}^\mu$, $\Gamma_{\mu\nu}{}^\rho$, $T_{\mu\nu}{}^\rho$, $R_{\mu\nu\rho}{}^\sigma$ | Lord's reference vectors (the frame), affine connection, torsion and curvature |
| $\mathbf g$, $\tilde{\mathbf g}$ | a unit bi-quaternion (a quaternion with complex coefficients and norm 1); its complex conjugate |
| $M_{\rm LL}(\mathbf g)$ | the $2\times2$ matrix of $\mathbf g$: for $\mathbf g=\xi_0\mathbf e_0+\xi_1\mathbf e_1+\xi_2\mathbf e_2+\xi_3\mathbf e_3$ it is $\xi_0\sigma_0-i(\xi_1\sigma_1+\xi_2\sigma_2+\xi_3\sigma_3)$ |
| $\mathsf S_{\rm LL}(\mathbf g)$, $\mathsf L_{\rm LL}(\mathbf g)$ | the $4\times4$ spinor matrix ${\rm diag}(M_{\rm LL}(\tilde{\mathbf g}),M_{\rm LL}(\mathbf g))$; the Lorentz matrix with the entries $\tfrac12{\rm tr}(\sigma_\mu M_{\rm LL}(\mathbf g)\sigma_\nu M_{\rm LL}(\mathbf g)^\dagger)$ |

## 5. Every statement of the document and the evidence for it

| part of the document | content | evidence |
|:--|:--|:--|
| Section 1 | conventions and the names given to Lord's objects | definitions; the facts stated about bi-quaternions are checked by D0, D1 and D2, the relation between Lord's $\gamma^5$ and the chirality matrix of the project by D5 |
| Section 2.1 | [1.3], [1.10] | derived in the text; checks S1-2, S1-6 |
| Section 2.2 | [1.5], [1.6], [1.7] | checks S1-3, S1-4 |
| Section 2.3 | [1.8] to first order, [1.16], and their form in the symbols of the project | checks S1-5, S1-10, R3; D2, D6 |
| Section 2.4 | [1.11] to [1.15], [1.17] | checks S1-6 to S1-11, R2 |
| Section 2.5 | [1.21] to [1.23] | derived in the text; check S1-12 |
| Section 3 | summary of Lord's Sections 2 and 3 | read from the paper; **not checked by a program** |
| Section 4.1 | [4.1] to [4.5]; the restriction that the local Pauli matrices must be those of a frame | check S4-1; the restriction: checks S4-2, R1 (a random Hermitian set violates the Clifford relation by a residual of order 1) and the derivation in the text |
| Section 4.2 | [4.6], [4.7], [4.7a] | derived in the text; check S4-18 |
| Section 4.3 | [4.8] to [4.12] | checks S4-3, S4-4, S4-5 |
| Section 4.4 | [4.13] to [4.16], two of them corrected | derived in the text; checks S4-6, S4-7, S4-8, S4-9, R4, R6 |
| Section 4.5 | [4.17] to [4.25]; [4.20] and [4.21] to [4.23] corrected | derived in the text; checks S4-10 to S4-14, R8 to R11 |
| Section 4.6 | [4.26] to [4.29] | check S4-32 for the identities that allow the replacement of $d_a$ by $D_a$; the equivalence of the spinor and tensor forms in flat space-time is Lord's Section 2 and was **not re-derived** |
| Section 4.7 | [4.30] to [4.32], two corrected | checks S4-15, S4-16, S4-17, R5, R7 |
| Section 4.8 | [4.33] to [4.44]; the misprint in [4.38] | checks S4-19 to S4-27, R15, R16 |
| Section 4.9 | [4.45] to [4.51]; [4.48] and [4.51] corrected | checks S4-28 to S4-31, R12, R13, R14, R17 |
| Section 5 | summary of Lord's Section 5 | read from the paper; **not checked by a program**; the document says that the numerical factors of that section are not used |
| Section 6 | comparison with the theories of Utiyama, Kibble and Sciama | written from the assistant's knowledge of the literature; those works were not opened |
| Section 7 | the table of verdicts | the outputs of Sections 6.2, 6.3 and 6.5 of this file; each verdict of the Rust program agrees with the verdict of the Wolfram program for the same equation |
| Section 8 | the dictionary, statements D1 to D7 | each proved in the text and checked in exact arithmetic (checks D0 to D7) |
| Section 9 | the record of what must be remembered | a summary of the above |

**The equations of Lord's Section 4 that do not hold as printed**, each with the form that the programs verify (in
Lord's symbols):

| equation | as printed | what holds |
|:--|:--|:--|
| [4.2], text | the local $\sigma^a$ may be any four linearly independent Hermitian matrices | they must be the matrices of a frame: $\tfrac12(\sigma^a\bar\sigma^b+\sigma^b\bar\sigma^a)=\eta^{ab}$ |
| [4.14], [4.31] | inhomogeneous term $L\,d_aL^{-1}$ (respectively $S\,d_aS^{-1}$) | the term is $+(d_aL)L^{-1}$, the opposite sign, and in [4.14] with the transformed derivative |
| [4.16], [4.32] | coefficient $1/g$; in [4.16] two factors $\Lambda^{-1}$ | coefficient $1/(4g)$; three factors $\Lambda^{-1}$; the sign that follows from the corrected [4.14] |
| [4.20] | $C_{ba}{}^e=g\,a_{ab}{}^e+\tfrac12{\rm tr}[(d_a\gamma_b)\gamma^e]$ | $C_{ba}{}^e=2g\,a_{ab}{}^e+\tfrac14{\rm tr}[(d_a\gamma_b)\gamma^e]$ |
| [4.21] to [4.23] | extra term $+\tfrac12{\rm tr}[\gamma_b{}^eL\,d_aL^{-1}]$ | extra term $(\Lambda^{-1})_a{}^f\,{\rm tr}[\gamma_b{}^e(d_fL)L^{-1}]$ |
| [4.12], parenthesis | $\gamma^a=\Lambda^a{}_bL\gamma^aL^{-1}$ | $\gamma^b$ is meant between $L$ and $L^{-1}$ (an index misprint; [4.22] is printed correctly) |
| [4.14], index | $L\Gamma_aL^{-1}$ on the right | $L\Gamma_bL^{-1}$ is meant, summed with $(\Lambda^{-1})^b{}_a$ (an index misprint, apart from the sign above) |
| [4.25] | first line with plus signs | minus signs; the result, zero, is unchanged |
| [4.37] | first term $d_ah_a{}^\rho$ | $d_ah_b{}^\rho$ is meant (an index misprint) |
| [4.38] | the free index differs on the two sides | $D_av^\rho=d_av^\rho+\Gamma_{\mu a}{}^\rho v^\mu$ |
| [4.48] | coefficient $\tfrac12$ | coefficient $\tfrac14$ |
| [4.51] | $R_{(\lambda\mu\nu)}{}^\sigma=-D_{(\lambda}T_{\mu\nu)}{}^\sigma-T_{(\lambda\mu}{}^\alpha T_{\nu)\alpha}{}^\sigma$ | the right side with the opposite sign |

These are findings of the programs of this project about the printed text. Whether any of them is a misprint of the
journal or a slip of the author of the paper cannot be decided from the paper alone, and the document does not claim to.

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
code/scripts/wolfram_run.sh code/wolfram/check_lord_part1.wls
code/scripts/wolfram_run.sh code/wolfram/check_lord_part2.wls
(cd code/rust/lord_check && cargo run --release)
code/scripts/wolfram_run.sh code/wolfram/check_lord_dictionary.wls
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

### 6.2 The Wolfram program `check_lord_part1.wls` (checks S1-1 to S1-12 and S4-1 to S4-17)

<!-- GQ:FILE code/wolfram/check_lord_part1.wls -->
File `code/wolfram/check_lord_part1.wls`:

```
lines    366
bytes    27199
sha256   a3ecdafe5a184b5b5fb47dd014ebfacf5c376339102fdabb494bf83176b4d219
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
   check_lord_part1.wls  --  PROJECT gq, item [7](ii)

   Checks of E. A. Lord, "General relativity from gauge invariance",
   Proc. Camb. Phil. Soc. 69, 423 (1971): the definitions of his Section 1
   that Section 4 uses, and the equations of Section 4 that involve only
   first derivatives at one point, namely (4.2)-(4.5), (4.8)-(4.16),
   (4.19)-(4.25), (4.30)-(4.32).  (The equations with second derivatives,
   (4.7a), (4.36)-(4.51), are checked in check_lord_part2.wls.)

   METHOD.  Every check is made in EXACT arithmetic (rational and complex
   rational numbers): no rounding enters.  A first derivative at a point,
   d_a F, is a matrix that is independent of F itself; a field is therefore
   represented at the point by its value and by the four matrices d_a F,
   chosen at random (with a fixed seed, so that the run is reproducible)
   inside the set that Lord's definitions allow.  Each check is run on
   NTRIALS independent random draws.

   LORD'S CONVENTIONS, used here exactly as printed (his symbol -> name in
   this program):
     eta = diag(1,-1,-1,-1)                         (1.1)        eta
     sigma^mu = (1, Pauli), upper index              (1.1)        sStd
     sigmabar^mu = -epsilon sigma^mu^T epsilon       (1.2)        sbar[]
     epsilon = {{0,1},{-1,0}}                        (1.22),(4.3) eps
     gamma^mu = {{0,sigma^mu},{sigmabar^mu,0}}       (1.9)        gamU[]
     gamma^5 = diag(1,1,-1,-1)                       (1.9)        g5
     C = diag(epsilon, -epsilon)                     (1.14)       Cc
     gamma^{mu nu} = (gamma^mu gamma^nu - gamma^nu gamma^mu)/2   (1.15)
     sigma^{mu nu} = (sigma^mu sigmabar^nu - sigma^nu sigmabar^mu)/2 (1.4)
     e_{mu nu rho sigma} totally skew, e_{0123} = +1 (lower)      (1.6)
     L (2x2, unimodular), L4 = diag(L, (L^dagger)^-1)             (1.16),(4.10)
     S (2x2, unimodular), S4 = diag(S, (S^dagger)^-1)             (1.21),(4.1)
     D_a psi = d_a psi - Gamma_a psi                              (4.13)
     Gamma_a = (1/2) g a_{abc} gamma^{bc}                         (4.15)
   Indices of arrays run 1..4 for Lord's 0..3.

   NAMES IN PROJECT gq (MASTER provenance, Section 5.1): Lord's g is
   g_Lord; his C_{ba}^e is C^Lord; his Gamma_a is Gamma^Lord_I; his a_{abc}
   is a^Lord_{IJK}; his Lambda is a Lorentz matrix (gq: L_LL(g)).

   OUTPUT: one line per check on standard output and the table
   reports/lord/checks_part1_wolfram.tsv
   columns: id, Lord equation, what is checked, verdict, detail

   RUN (from the top folder of the repository):
       code/scripts/wolfram_run.sh code/wolfram/check_lord_part1.wls   (from the top folder of the repository)
   =========================================================================== *)

SeedRandom[20261204];
NTRIALS = 3;
results = {};
record[id_, eq_, what_, verdict_, detail_] := (
   AppendTo[results, {id, eq, what, verdict, detail}];
   Print[StringPadRight[id, 6], StringPadRight[eq, 14], StringPadRight[verdict, 44], what]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};
allTrials[f_] := AllTrue[Table[f[], {NTRIALS}], TrueQ];

(* ---------- exact random numbers and matrices ---------- *)
rq[] := RandomInteger[{-5, 5}]/RandomInteger[{1, 4}];
rc[] := rq[] + I rq[];
nonzero[f_] := Module[{v = f[]}, While[v === 0, v = f[]]; v];
randSL2[] := Module[{a = nonzero[rc], b = rc[], c = rc[]}, {{a, b}, {c, (1 + b c)/a}}];
randsl2[] := Module[{p = rc[], q = rc[], r = rc[]}, {{p, q}, {r, -p}}];
randHerm2[] := Module[{a = rq[], d = rq[], b = rc[]}, {{a, b}, {Conjugate[b], d}}];
dag[m_] := ConjugateTranspose[m];
blk[a_, b_] := ArrayFlatten[{{a, 0}, {0, b}}];
four[L_] := blk[L, Inverse[dag[L]]];                     (* L4 of (1.16), S4 of (4.1) *)
dfour[L4_] := Module[{Z = randsl2[]}, L4 . blk[Z, -dag[Z]]];   (* a derivative d L4 allowed by L4 = diag(L,(L^dag)^-1) *)

(* ---------- Lord's conventions ---------- *)
eta = DiagonalMatrix[{1, -1, -1, -1}];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4];
sStd = {id2, PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};     (* sigma^mu, upper *)
eps = {{0, 1}, {-1, 0}};
sbar[m_] := -eps . Transpose[m] . eps;                              (* (1.2), (4.3) *)
gamU[sig_] := Table[ArrayFlatten[{{0, sig[[a]]}, {sbar[sig[[a]]], 0}}], {a, 4}];  (* (1.9), (4.5) *)
lowerV[list_] := Table[Sum[eta[[a, b]] list[[b]], {b, 4}], {a, 4}];
g5 = DiagonalMatrix[{1, 1, -1, -1}];
Cc = blk[eps, -eps];
pairG[gU_] := Table[(gU[[a]] . gU[[b]] - gU[[b]] . gU[[a]])/2, {a, 4}, {b, 4}];   (* gamma^{ab} *)
pairS[sU_] := Table[(sU[[a]] . sbar[sU[[b]]] - sU[[b]] . sbar[sU[[a]]])/2, {a, 4}, {b, 4}]; (* (1.4) *)
eL = LeviCivitaTensor[4];          (* e_{mu nu rho sigma}, lower indices, e_{0123} = +1 as Lord (1.6) *)
lowerT2[t_] := Table[Sum[eta[[a, c]] eta[[b, d]] t[[c, d]], {c, 4}, {d, 4}], {a, 4}, {b, 4}];
dualL[tUp_] := Table[(I/2) Sum[eL[[m, n, r, s]] tUp[[r, s]], {r, 4}, {s, 4}], {m, 4}, {n, 4}]; (* (1.6) *)
randA[] := Module[{a = Table[0, {4}, {4}, {4}]},          (* a_{abc}, antisymmetric in b,c *)
   Do[a[[i, b, c]] = rc[]; a[[i, c, b]] = -a[[i, b, c]], {i, 4}, {b, 1, 3}, {c, b + 1, 4}]; a];
GammaOf[a_, gU_, gcoup_] := Table[(1/2) gcoup Sum[a[[i, b, c]] pairG[gU][[b, c]], {b, 4}, {c, 4}], {i, 4}];  (* (4.15) *)
pairL[gL_, b_, c_] := (gL[[b]] . gL[[c]] - gL[[c]] . gL[[b]])/2;      (* gamma_{bc}, lower *)

(* Lorentz matrix Lambda_nu^mu (array [nu, mu]) defined by (1.8):
   Lambda_nu^mu L sigma^nu L^dagger = sigma^mu *)
lambdaOf[L_, sig_] := Module[{K, sb = sbar /@ sig},
   K = Table[(1/2) Tr[L . sig[[n]] . dag[L] . Sum[eta[[r, k]] sb[[k]], {k, 4}]], {n, 4}, {r, 4}];
   Transpose[Inverse[K]]];

(* =========================== SECTION 1 =========================== *)
record["S1-1", "(1.2)", "sigmabar^mu = (1,-Pauli) for the standard sigma^mu",
  If[zeroQ[(sbar /@ sStd) - {id2, -PauliMatrix[1], -PauliMatrix[2], -PauliMatrix[3]}], "holds as printed", "FAILS"], "exact"];

record["S1-2", "(1.3)", "(sigma^mu sigmabar^nu + sigma^nu sigmabar^mu)/2 = eta^{mu nu}",
  If[zeroQ[Table[(sStd[[m]] . sbar[sStd[[n]]] + sStd[[n]] . sbar[sStd[[m]]])/2 - eta[[m, n]] id2, {m, 4}, {n, 4}]],
   "holds as printed", "FAILS"], "exact"];

With[{sp = pairS[sStd]},
 record["S1-3", "(1.5)", "[s^{mu nu}, s^{rho sig}] = 2(eta^{nu sig}s^{rho mu} - eta^{mu sig}s^{rho nu} + eta^{mu rho}s^{sig nu} - eta^{nu rho}s^{sig mu})",
  If[zeroQ[Table[sp[[m, n]] . sp[[r, s]] - sp[[r, s]] . sp[[m, n]] -
       2 (eta[[n, s]] sp[[r, m]] - eta[[m, s]] sp[[r, n]] + eta[[m, r]] sp[[s, n]] - eta[[n, r]] sp[[s, m]]),
       {m, 4}, {n, 4}, {r, 4}, {s, 4}]], "holds as printed", "FAILS"], "all 256 index values, exact"];
 record["S1-4", "(1.6),(1.7)", "sigma_{mu nu} is self-dual: sigma_{mu nu} = (i/2) e_{mu nu rho sigma} sigma^{rho sigma}, e_{0123}=+1",
  If[zeroQ[lowerT2[sp] - dualL[sp]], "holds as printed",
   If[zeroQ[lowerT2[sp] + dualL[sp]], "FAILS: anti-self-dual with e_{0123}=+1", "FAILS"]], "exact"]];

record["S1-5", "(1.8)", "first order: L = 1 + (1/4) lambda_{mu nu} sigma^{mu nu}, Lambda_mu^nu = delta + eta^{nu rho} lambda_{rho mu}",
  If[allTrials[Function[{},
      Module[{lam, t, L, Lam, res},
       lam = Module[{m = Table[rq[], {4}, {4}]}, m - Transpose[m]];
       L = id2 + t (1/4) Sum[lam[[m, n]] pairS[sStd][[m, n]], {m, 4}, {n, 4}];
       Lam = Table[KroneckerDelta[m, n] + t Sum[eta[[n, r]] lam[[r, m]], {r, 4}], {m, 4}, {n, 4}];
       res = Table[Sum[Lam[[n, m]] L . sStd[[n]] . (ConjugateTranspose[L] /. Conjugate[t] -> t), {n, 4}] - sStd[[m]], {m, 4}];
       zeroQ[Coefficient[Expand[res], t, 1]]]]],
   "holds as printed", "FAILS"], "coefficient of the first order in t (t real), " <> ToString[NTRIALS] <> " random lambda"];

With[{gU = gamU[sStd]},
 record["S1-6", "(1.10)-(1.12)", "Clifford relation; gamma^mu gamma^5 = -gamma^5 gamma^mu; (gamma^5)^2 = 1",
  If[zeroQ[Table[(gU[[m]] . gU[[n]] + gU[[n]] . gU[[m]])/2 - eta[[m, n]] id4, {m, 4}, {n, 4}]] &&
     zeroQ[Table[gU[[m]] . g5 + g5 . gU[[m]], {m, 4}]] && zeroQ[g5 . g5 - id4], "holds as printed", "FAILS"], "exact"];
 record["S1-7", "(1.13)", "gamma^5 = -i gamma^0 gamma^1 gamma^2 gamma^3 = -(i/24) e_{mu nu rho sigma} gamma^mu gamma^nu gamma^rho gamma^sigma",
  Module[{a = zeroQ[g5 + I gU[[1]] . gU[[2]] . gU[[3]] . gU[[4]]],
          b = zeroQ[g5 + (I/24) Sum[eL[[m, n, r, s]] gU[[m]] . gU[[n]] . gU[[r]] . gU[[s]], {m, 4}, {n, 4}, {r, 4}, {s, 4}]]},
    Which[a && b, "holds as printed", a && ! b, "FAILS in its second equality", True, "FAILS"]], "exact"];
 record["S1-8", "(1.14)", "C gamma^mu C^-1 = -gamma^mu^T with C = diag(epsilon, -epsilon)",
  If[zeroQ[Table[Cc . gU[[m]] . Inverse[Cc] + Transpose[gU[[m]]], {m, 4}]], "holds as printed", "FAILS"], "exact"];
 record["S1-9", "(1.15)", "gamma^{mu nu} = diag(sigma^{mu nu}, -sigma^{mu nu dagger})",
  If[zeroQ[pairG[gU] - Table[blk[pairS[sStd][[m, n]], -dag[pairS[sStd][[m, n]]]], {m, 4}, {n, 4}]],
   "holds as printed", "FAILS"], "exact"];
 record["S1-10", "(1.16)", "Lambda_nu^mu L4 gamma^nu L4^-1 = gamma^mu, Lambda from (1.8), L unimodular",
  If[allTrials[Function[{}, Module[{L = randSL2[], Lam},
      Lam = lambdaOf[L, sStd];
      zeroQ[Table[Sum[Lam[[n, m]] four[L] . gU[[n]] . Inverse[four[L]], {n, 4}] - gU[[m]], {m, 4}]]]]],
   "holds as printed", "FAILS"], ToString[NTRIALS] <> " random unimodular L, exact"];
 record["S1-11", "(1.17)", "gamma5 gamma_{mu nu} = gamma_{mu nu} gamma5 = dual of gamma_{mu nu}",
  Module[{gl = lowerT2[pairG[gU]], du = dualL[pairG[gU]]},
    Which[zeroQ[Table[g5 . gl[[m, n]] - gl[[m, n]] . g5, {m, 4}, {n, 4}]] && zeroQ[Table[g5 . gl[[m, n]], {m, 4}, {n, 4}] - du],
      "holds as printed",
      zeroQ[Table[g5 . gl[[m, n]], {m, 4}, {n, 4}] + du], "FAILS: holds with the opposite sign of the dual",
      True, "FAILS"]], "dual as in (1.6), exact"]];

record["S1-12", "(1.22),(1.23)", "epsilon S = (S^T)^-1 epsilon; sigmabar -> (S^dag)^-1 sigmabar S^-1 when sigma -> S sigma S^dag",
  If[allTrials[Function[{}, Module[{S = randSL2[], sig},
      sig = Table[S . sStd[[m]] . dag[S], {m, 4}];
      zeroQ[eps . S - Inverse[Transpose[S]] . eps] &&
      zeroQ[Table[sbar[sig[[m]]] - Inverse[dag[S]] . sbar[sStd[[m]]] . Inverse[S], {m, 4}]]]]],
   "holds as printed", "FAILS"], ToString[NTRIALS] <> " random unimodular S, exact"];

(* =========================== SECTION 4 =========================== *)
record["S4-1", "(4.2)-(4.5)", "under sigma^a -> S sigma^a S^dag: sigmabar^a -> (S^dag)^-1 sigmabar^a S^-1 and gamma^a -> S4 gamma^a S4^-1",
  If[allTrials[Function[{}, Module[{S = randSL2[], S0 = randSL2[], sig, sig2},
      sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}];
      sig2 = Table[S . sig[[m]] . dag[S], {m, 4}];
      zeroQ[Table[sbar[sig2[[m]]] - Inverse[dag[S]] . sbar[sig[[m]]] . Inverse[S], {m, 4}]] &&
      zeroQ[gamU[sig2] - Table[four[S] . gamU[sig][[m]] . Inverse[four[S]], {m, 4}]]]]],
   "holds as printed", "FAILS"], "S and the starting representation random, exact"];

Module[{sig, ok, okS},
  sig = Table[randHerm2[], {4}];
  ok = zeroQ[Table[(gamU[sig][[m]] . gamU[sig][[n]] + gamU[sig][[n]] . gamU[sig][[m]])/2 - eta[[m, n]] id4, {m, 4}, {n, 4}]];
  okS = allTrials[Function[{}, Module[{S = randSL2[], sg},
     sg = Table[S . sStd[[m]] . dag[S], {m, 4}];
     zeroQ[Table[(gamU[sg][[m]] . gamU[sg][[n]] + gamU[sg][[n]] . gamU[sg][[m]])/2 - eta[[m, n]] id4, {m, 4}, {n, 4}]]]]];
  record["S4-2", "(4.2) text", "claim: sigma^a(x) may be ANY linearly independent Hermitian set; is (1.10) with constant eta kept?",
   If[! ok && okS, "FAILS as stated; holds after restriction",
    If[ok, "holds as printed", "FAILS"]],
   "random Hermitian set: Clifford relation with eta fails; for sigma^a = S sigma^a_std S^dag (S unimodular) it holds. Needed restriction: (sigma^a sigmabar^b + sigma^b sigmabar^a)/2 = eta^{ab}"]];

record["S4-3", "(4.8)", "Lambda^a_b L(x) sigma^b(x) L^dag(x) = sigma^a(x) with CONSTANT Lambda, L(x) = S L0 S^-1, sigma(x) = S sigma_std S^dag",
  If[allTrials[Function[{}, Module[{S = randSL2[], L0 = randSL2[], Lam, sig, Lx},
      Lam = lambdaOf[L0, sStd]; sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; Lx = S . L0 . Inverse[S];
      zeroQ[Table[Sum[Lam[[n, m]] Lx . sig[[n]] . dag[Lx], {n, 4}] - sig[[m]], {m, 4}]]]]],
   "holds as printed", "FAILS"], "Lambda^a_b of (4.8) read as Lambda_b^a of (1.8); exact"];

record["S4-4", "(4.9)", "generators (1/2) sigma^{ab}(x) = (sigma^a sigmabar^b - sigma^b sigmabar^a)/4 of L(x), first order",
  If[allTrials[Function[{}, Module[{S = randSL2[], sig, lam, t, L, Lam, res},
      sig = Table[S . sStd[[m]] . dag[S], {m, 4}];
      lam = Module[{m = Table[rq[], {4}, {4}]}, m - Transpose[m]];
      L = id2 + t (1/4) Sum[lam[[m, n]] pairS[sig][[m, n]], {m, 4}, {n, 4}];
      Lam = Table[KroneckerDelta[m, n] + t Sum[eta[[n, r]] lam[[r, m]], {r, 4}], {m, 4}, {n, 4}];
      res = Table[Sum[Lam[[n, m]] L . sig[[n]] . (ConjugateTranspose[L] /. Conjugate[t] -> t), {n, 4}] - sig[[m]], {m, 4}];
      zeroQ[Coefficient[Expand[res], t, 1]]]]],
   "holds as printed", "FAILS"], "non-standard sigma(x), exact"];

record["S4-5", "(4.11),(4.12)", "under (4.12) the operator gamma^a d_a acquires the extra term gamma^a (Lambda^-1)^b_a (d_b L4) psi",
  Module[{S = randSL2[], L0 = randSL2[], sig, gU, Lam, Lx, dL, psi, extra},
    sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig];
    Lam = lambdaOf[L0, sStd]; Lx = four[S . L0 . Inverse[S]];
    dL = Table[dfour[Lx], {4}];
    psi = Table[rc[], {4}];
    extra = Sum[Inverse[Lam][[a, b]] gU[[a]] . dL[[b]] . psi, {a, 4}, {b, 4}];
    If[! zeroQ[extra], "holds as printed (NOT invariant)", "FAILS"]],
  "the extra term is non-zero for random d_a L, as Lord states"];

(* (4.13),(4.14): covariance of D_a psi = d_a psi - Gamma_a psi under (4.12):
   required D'_a psi' = (Lambda^-1)^b_a L4 D_b psi.  Four candidate laws are tested. *)
Module[{test, v},
 test[variant_] := allTrials[Function[{}, Module[{S = randSL2[], L0 = randSL2[], sig, gU, Lam, Li, L4, dL4, psi, dpsi, Gam, Gp, lhs, rhs, dpsiP},
     sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig];
     Lam = lambdaOf[L0, sStd]; Li = Inverse[Lam];
     L4 = four[S . L0 . Inverse[S]];
     dL4 = Table[dfour[L4], {4}];
     psi = Table[rc[], {4}]; dpsi = Table[Table[rc[], {4}], {4}];
     Gam = Table[Sum[rc[] pairG[gU][[b, c]], {b, 4}, {c, 4}], {4}];
     (* transformed derivative d'_a = sum_b Li[[a,b]] d_b *)
     dpsiP = Table[Sum[Li[[a, b]] (dL4[[b]] . psi + L4 . dpsi[[b]]), {b, 4}], {a, 4}];
     Gp = Switch[variant,
       "printed, old d_a",
         Table[Sum[Li[[a, b]] L4 . Gam[[b]] . Inverse[L4], {b, 4}] + L4 . (-Inverse[L4] . dL4[[a]] . Inverse[L4]), {a, 4}],
       "printed, d_a read as new d'_a",
         Table[Sum[Li[[a, b]] (L4 . Gam[[b]] . Inverse[L4] + L4 . (-Inverse[L4] . dL4[[b]] . Inverse[L4])), {b, 4}], {a, 4}],
       "corrected: + (d'_a L) L^-1",
         Table[Sum[Li[[a, b]] (L4 . Gam[[b]] . Inverse[L4] + dL4[[b]] . Inverse[L4]), {b, 4}], {a, 4}],
       "corrected sign, old d_a",
         Table[Sum[Li[[a, b]] L4 . Gam[[b]] . Inverse[L4], {b, 4}] + dL4[[a]] . Inverse[L4], {a, 4}]];
     lhs = Table[dpsiP[[a]] - Gp[[a]] . (L4 . psi), {a, 4}];
     rhs = Table[Sum[Li[[a, b]] L4 . (dpsi[[b]] - Gam[[b]] . psi), {b, 4}], {a, 4}];
     zeroQ[lhs - rhs]]]];
 v = AssociationMap[test, {"printed, old d_a", "printed, d_a read as new d'_a", "corrected: + (d'_a L) L^-1", "corrected sign, old d_a"}];
 record["S4-6", "(4.14)", "transformation law of Gamma_a that makes D_a psi covariant",
   Which[v["printed, old d_a"] || v["printed, d_a read as new d'_a"], "holds as printed",
     v["corrected: + (d'_a L) L^-1"], "FAILS as printed; holds after correction", True, "FAILS"],
   "variants: " <> StringRiffle[KeyValueMap[#1 <> " -> " <> ToString[#2] &, v], "; "] <>
   ". L (d_a L^-1) = -(d_a L) L^-1: the printed term has the opposite sign and must use the transformed d'_a"]];

record["S4-7", "(4.15)", "(d_a L4) L4^-1 lies in the span of the gamma^{bc}, so Gamma_a = (1/2) g a_{abc} gamma^{bc} is consistent",
  If[allTrials[Function[{}, Module[{S = randSL2[], sig, gU, basis, L4, M, cs, sol},
      sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig];
      basis = Flatten[Table[pairG[gU][[b, c]], {b, 1, 3}, {c, b + 1, 4}], 1];
      L4 = four[randSL2[]]; M = dfour[L4] . Inverse[L4];
      cs = Array[cc, 6];
      sol = Solve[Flatten[Sum[cs[[k]] basis[[k]], {k, 6}] - M] == 0, cs];
      sol =!= {}]]], "holds as printed", "FAILS"], "linear system solved exactly; six complex coefficients"];

Module[{gU, gL, pr, ok},
  gU = gamU[sStd]; gL = lowerV[gU];
  pr = Table[Tr[pairL[gL, d, e] . pairG[gU][[b, c]]], {d, 4}, {e, 4}, {b, 4}, {c, 4}];
  ok = zeroQ[pr - Table[-4 (KroneckerDelta[d, b] KroneckerDelta[e, c] - KroneckerDelta[d, c] KroneckerDelta[e, b]), {d, 4}, {e, 4}, {b, 4}, {c, 4}]];
  record["S4-8", "(4.15) inv.", "tr(gamma_{de} gamma^{bc}) = -4(delta_d^b delta_e^c - delta_d^c delta_e^b); hence a_{ade} = -(1/(4g)) tr(gamma_{de} Gamma_a)",
   If[ok, "holds (derived here)", "FAILS"], "for a antisymmetric in its last two indices; exact"]];

Module[{S = randSL2[], L0 = randSL2[], sig, gU, gL, Lam, Li, L4, dL4, gcoup = 3/2, aOld, Gam, Gp, aNew, aPrinted, aCorr, okP, okC},
  sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
  Lam = lambdaOf[L0, sStd]; Li = Inverse[Lam];
  L4 = four[S . L0 . Inverse[S]]; dL4 = Table[dfour[L4], {4}];
  aOld = randA[];
  Gam = GammaOf[aOld, gU, gcoup];
  Gp = Table[Sum[Li[[a, b]] (L4 . Gam[[b]] . Inverse[L4] + dL4[[b]] . Inverse[L4]), {b, 4}], {a, 4}];   (* corrected (4.14) *)
  aNew = Table[-(1/(4 gcoup)) Tr[pairL[gL, b, c] . Gp[[a]]], {a, 4}, {b, 4}, {c, 4}];
  aCorr = Table[Sum[Li[[a, e]] Li[[b, f]] Li[[c, h]] aOld[[e, f, h]], {e, 4}, {f, 4}, {h, 4}]
           - (1/(4 gcoup)) Sum[Li[[a, e]] Tr[pairL[gL, b, c] . dL4[[e]] . Inverse[L4]], {e, 4}], {a, 4}, {b, 4}, {c, 4}];
  okC = zeroQ[aNew - aCorr];
  aPrinted = Table[Sum[Li[[a, e]] Li[[b, f]] Li[[c, h]] aOld[[e, f, h]], {e, 4}, {f, 4}, {h, 4}]
           - (1/gcoup) Tr[pairL[gL, b, c] . (L4 . (-Inverse[L4] . dL4[[a]] . Inverse[L4]))], {a, 4}, {b, 4}, {c, 4}];
  okP = zeroQ[aNew - aPrinted];
  record["S4-9", "(4.16)", "transformation law of a_{abc} under the Lorentz rotation (4.12)",
   Which[okP, "holds as printed (given a third Lambda^-1)", okC, "FAILS as printed; holds after correction", True, "FAILS"],
   "printed: two factors Lambda^-1 for three indices (c on the left, g on the right), coefficient -1/g, term L d_a L^-1. Correct: a_abc -> (L^-1)_a^e (L^-1)_b^f (L^-1)_c^h a_efh - (1/(4g)) (L^-1)_a^e tr[gamma_bc (d_e L) L^-1]"]];

Module[{run, rs},
 run[] := Module[{S = randSL2[], sig, gU, gL, gcoup = 5/3, a, Gam, Y, dgL, Csol, Cprinted, Ccorr, ok1, skew, Z},
   sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
   a = randA[]; Gam = GammaOf[a, gU, gcoup];
   (* d_a gamma_b = [Y_a, gamma_b], Y_a = (d_a S4) S4^-1, for a representation sigma(x) = S(x) sigma_std S(x)^dag *)
   Y = Table[Z = randsl2[]; four[S] . blk[Z, -dag[Z]] . Inverse[four[S]], {4}];
   dgL = Table[Y[[i]] . gL[[b]] - gL[[b]] . Y[[i]], {i, 4}, {b, 4}];
   Csol = Table[(1/4) Tr[(dgL[[i, b]] - (Gam[[i]] . gL[[b]] - gL[[b]] . Gam[[i]])) . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];  (* C[[b,a,e]] = C_ba^e *)
   ok1 = zeroQ[Table[dgL[[i, b]] - (Gam[[i]] . gL[[b]] - gL[[b]] . Gam[[i]]) - Sum[Csol[[b, i, e]] gL[[e]], {e, 4}], {i, 4}, {b, 4}]];
   Cprinted = Table[gcoup Sum[a[[i, b, f]] eta[[f, e]], {f, 4}] + (1/2) Tr[dgL[[i, b]] . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];
   Ccorr = Table[2 gcoup Sum[a[[i, b, f]] eta[[f, e]], {f, 4}] + (1/4) Tr[dgL[[i, b]] . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];
   skew = zeroQ[Table[Sum[Csol[[b, i, f]] eta[[f, e]], {f, 4}] + Sum[Csol[[e, i, f]] eta[[f, b]], {f, 4}], {b, 4}, {i, 4}, {e, 4}]];
   {ok1, zeroQ[Csol - Cprinted], zeroQ[Csol - Ccorr], skew}];
 rs = Table[run[], {NTRIALS}];
 record["S4-10", "(4.19)", "C_ba^e can be chosen so that D_a gamma_b = 0 (d_a gamma_b - [Gamma_a,gamma_b] lies in span gamma_e)",
   If[AllTrue[rs[[All, 1]], TrueQ], "holds as printed", "FAILS"], "exact"];
 record["S4-11", "(4.20)", "C_ba^e = g a_ab^e + (1/2) tr[(d_a gamma_b) gamma^e]",
   Which[AllTrue[rs[[All, 2]], TrueQ], "holds as printed",
     AllTrue[rs[[All, 3]], TrueQ], "FAILS as printed; holds after correction", True, "FAILS"],
   "correct, from (4.15) and (4.19): C_ba^e = 2 g a_ab^e + (1/4) tr[(d_a gamma_b) gamma^e] (each printed term is off by a factor 2)"];
 record["S4-12", "(4.24)", "C_{bae} = -C_{eab} (skew in b and e)",
   If[AllTrue[rs[[All, 4]], TrueQ], "holds as printed", "FAILS"], "for the C solved from (4.19), exact"]];

Module[{S = randSL2[], L0 = randSL2[], sig, gU, gL, Lam, Li, L4, dL4, gUe, extraExact, extraPrinted, okE, okP},
  sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
  Lam = lambdaOf[L0, sStd]; Li = Inverse[Lam];
  L4 = four[S . L0 . Inverse[S]]; dL4 = Table[dfour[L4], {4}];
  gUe = Table[(gL[[b]] . gU[[e]] - gU[[e]] . gL[[b]])/2, {b, 4}, {e, 4}];     (* gamma_b^e *)
  (* the part of (1/2)(Lambda^-1)_a^f tr[(d_f gamma_b) gamma^e] that comes from d_f L in gamma = Lambda L gamma L^-1 *)
  extraExact = Table[(1/2) Sum[Li[[a, f]] Tr[(dL4[[f]] . Inverse[L4] . gL[[b]] - gL[[b]] . dL4[[f]] . Inverse[L4]) . gU[[e]]], {f, 4}], {a, 4}, {b, 4}, {e, 4}];
  okE = zeroQ[extraExact - Table[Sum[Li[[a, f]] Tr[gUe[[b, e]] . dL4[[f]] . Inverse[L4]], {f, 4}], {a, 4}, {b, 4}, {e, 4}]];
  extraPrinted = Table[(1/2) Tr[gUe[[b, e]] . (L4 . (-Inverse[L4] . dL4[[a]] . Inverse[L4]))], {a, 4}, {b, 4}, {e, 4}];
  okP = zeroQ[extraExact - extraPrinted];
  record["S4-13", "(4.21)-(4.23)", "the extra (non-tensor) term of (1/2) tr[(d_a gamma_b) gamma^e] under the Lorentz rotation",
   Which[okP, "holds as printed", okE, "FAILS as printed; holds after correction", True, "FAILS"],
   "exact extra term: (Lambda^-1)_a^f tr[gamma_b^e (d_f L) L^-1]; printed +(1/2) tr[gamma_b^e L d_a L^-1] = -(1/2) tr[gamma_b^e (d_a L) L^-1] has the factor -1/2 and the old d_a"]];

Module[{Cm, Cu, lhs17, ok17, okTr},
  Cm = Table[0, {4}, {4}, {4}];
  Do[Cm[[a, e, f]] = rc[]; Cm[[f, e, a]] = -Cm[[a, e, f]], {e, 4}, {a, 1, 3}, {f, a + 1, 4}];
  Cu = Table[Sum[Cm[[a, e, h]] eta[[h, f]], {h, 4}], {a, 4}, {e, 4}, {f, 4}];
  lhs17 = Table[-Sum[Cu[[a, e, f]] eL[[f, b, c, d]] + Cu[[b, e, f]] eL[[a, f, c, d]] + Cu[[c, e, f]] eL[[a, b, f, d]] + Cu[[d, e, f]] eL[[a, b, c, f]], {f, 4}], {e, 4}, {a, 4}, {b, 4}, {c, 4}, {d, 4}];
  okTr = zeroQ[Table[Sum[Cu[[f, e, f]], {f, 4}], {e, 4}]];
  ok17 = zeroQ[lhs17];
  record["S4-14", "(4.25)", "D_e e_abcd = 0 for C skew in its first and third index; C_fe^f = 0",
   If[ok17 && okTr, "holds (sign slip in the printed first line)", "FAILS"],
   "printed first line has + signs; D of a covariant tensor from (4.17) gives - signs; the sum is C_fe^f e_abcd = 0 either way"]];

Module[{test, res},
 test[variant_] := allTrials[Function[{}, Module[{S0 = randSL2[], sig, gU, S4, dS4, psi, dpsi, Gam, Gp, lhs, rhs},
     sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}]; gU = gamU[sig];
     S4 = four[randSL2[]]; dS4 = Table[dfour[S4], {4}];
     psi = Table[rc[], {4}]; dpsi = Table[Table[rc[], {4}], {4}];
     Gam = Table[Sum[rc[] pairG[gU][[b, c]], {b, 4}, {c, 4}], {4}];
     Gp = Switch[variant,
       "printed: + S d_a S^-1", Table[S4 . Gam[[a]] . Inverse[S4] + S4 . (-Inverse[S4] . dS4[[a]] . Inverse[S4]), {a, 4}],
       "corrected: + (d_a S) S^-1", Table[S4 . Gam[[a]] . Inverse[S4] + dS4[[a]] . Inverse[S4], {a, 4}]];
     lhs = Table[(dS4[[a]] . psi + S4 . dpsi[[a]]) - Gp[[a]] . (S4 . psi), {a, 4}];
     rhs = Table[S4 . (dpsi[[a]] - Gam[[a]] . psi), {a, 4}];
     zeroQ[lhs - rhs]]]];
 res = AssociationMap[test, {"printed: + S d_a S^-1", "corrected: + (d_a S) S^-1"}];
 record["S4-15", "(4.30),(4.31)", "gauge (change-of-representation) covariance: D'_a psi' = S D_a psi",
  Which[res["printed: + S d_a S^-1"], "holds as printed", res["corrected: + (d_a S) S^-1"], "FAILS as printed; holds after correction", True, "FAILS"],
  "variants: " <> StringRiffle[KeyValueMap[#1 <> " -> " <> ToString[#2] &, res], "; "]]];

Module[{S0 = randSL2[], sig, gU, gL, gcoup = 7/4, S4, dS4, a, Gam, Gp, aNew, aPr, aCo, gLn},
  sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}];
  S4 = four[randSL2[]]; dS4 = Table[dfour[S4], {4}];
  gU = gamU[sig]; gL = lowerV[gU];
  a = randA[]; Gam = GammaOf[a, gU, gcoup];
  Gp = Table[S4 . Gam[[i]] . Inverse[S4] + dS4[[i]] . Inverse[S4], {i, 4}];      (* corrected (4.31) *)
  gLn = Table[S4 . gL[[b]] . Inverse[S4], {b, 4}];
  aNew = Table[-(1/(4 gcoup)) Tr[pairL[gLn, b, c] . Gp[[i]]], {i, 4}, {b, 4}, {c, 4}];
  aCo = Table[a[[i, b, c]] - (1/(4 gcoup)) Tr[pairL[gLn, b, c] . dS4[[i]] . Inverse[S4]], {i, 4}, {b, 4}, {c, 4}];
  aPr = Table[a[[i, b, c]] - (1/gcoup) Tr[pairL[gLn, b, c] . (S4 . (-Inverse[S4] . dS4[[i]] . Inverse[S4]))], {i, 4}, {b, 4}, {c, 4}];
  record["S4-16", "(4.32)", "a_abc -> a_abc - (1/g) tr[gamma_bc S d_a S^-1]",
   Which[zeroQ[aNew - aPr], "holds as printed", zeroQ[aNew - aCo], "FAILS as printed; holds after correction", True, "FAILS"],
   "correct: a_abc -> a_abc - (1/(4g)) tr[gamma_bc (d_a S) S^-1] (transformed gamma_bc); printed has 1/g and S d_a S^-1 = -(d_a S) S^-1"]];

Module[{S0 = randSL2[], sig, gU, gL, gcoup = 2, S4, dS4, Y, a, Gam, Csol, gU2, gL2, Gp, dgL2, Csol2, Z},
  sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
  S4 = four[randSL2[]]; dS4 = Table[dfour[S4], {4}];
  Y = Table[Z = randsl2[]; four[S0] . blk[Z, -dag[Z]] . Inverse[four[S0]], {4}];
  a = randA[]; Gam = GammaOf[a, gU, gcoup];
  Csol = Table[(1/4) Tr[((Y[[i]] . gL[[b]] - gL[[b]] . Y[[i]]) - (Gam[[i]] . gL[[b]] - gL[[b]] . Gam[[i]])) . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];
  gL2 = Table[S4 . gL[[b]] . Inverse[S4], {b, 4}]; gU2 = Table[S4 . gU[[b]] . Inverse[S4], {b, 4}];
  Gp = Table[S4 . Gam[[i]] . Inverse[S4] + dS4[[i]] . Inverse[S4], {i, 4}];
  dgL2 = Table[(dS4[[i]] . Inverse[S4]) . gL2[[b]] - gL2[[b]] . (dS4[[i]] . Inverse[S4]) + S4 . (Y[[i]] . gL[[b]] - gL[[b]] . Y[[i]]) . Inverse[S4], {i, 4}, {b, 4}];
  Csol2 = Table[(1/4) Tr[(dgL2[[i, b]] - (Gp[[i]] . gL2[[b]] - gL2[[b]] . Gp[[i]])) . gU2[[e]]], {b, 4}, {i, 4}, {e, 4}];
  record["S4-17", "(4.32) text", "the C_abc are invariant under the group (4.30)",
   If[zeroQ[Csol2 - Csol], "holds (with the corrected (4.31))", "FAILS"], "exact"]];

Export["reports/lord/checks_part1_wolfram.tsv", Prepend[results, {"id", "equation", "what", "verdict", "detail"}], "TSV"];
Print["written reports/lord/checks_part1_wolfram.tsv with ", Length[results], " checks"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN lord_part1_wolfram -->
Execution record of the program `lord_part1_wolfram`:

```
program         lord_part1_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_lord_part1.wls
started (UTC)   2026-12-05T13:35:10Z
run time        3 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    30
output sha256   628b44bb9b1e0a35c50a957a543de8df39443bafc48cd2984b240217b59364cb
```

Complete output of this execution (standard output and error output):

~~~~
S1-1  (1.2)         holds as printed                            sigmabar^mu = (1,-Pauli) for the standard sigma^mu
S1-2  (1.3)         holds as printed                            (sigma^mu sigmabar^nu + sigma^nu sigmabar^mu)/2 = eta^{mu nu}
S1-3  (1.5)         holds as printed                            [s^{mu nu}, s^{rho sig}] = 2(eta^{nu sig}s^{rho mu} - eta^{mu sig}s^{rho nu} + eta^{mu rho}s^{sig nu} - eta^{nu rho}s^{sig mu})
S1-4  (1.6),(1.7)   holds as printed                            sigma_{mu nu} is self-dual: sigma_{mu nu} = (i/2) e_{mu nu rho sigma} sigma^{rho sigma}, e_{0123}=+1
S1-5  (1.8)         holds as printed                            first order: L = 1 + (1/4) lambda_{mu nu} sigma^{mu nu}, Lambda_mu^nu = delta + eta^{nu rho} lambda_{rho mu}
S1-6  (1.10)-(1.12) holds as printed                            Clifford relation; gamma^mu gamma^5 = -gamma^5 gamma^mu; (gamma^5)^2 = 1
S1-7  (1.13)        holds as printed                            gamma^5 = -i gamma^0 gamma^1 gamma^2 gamma^3 = -(i/24) e_{mu nu rho sigma} gamma^mu gamma^nu gamma^rho gamma^sigma
S1-8  (1.14)        holds as printed                            C gamma^mu C^-1 = -gamma^mu^T with C = diag(epsilon, -epsilon)
S1-9  (1.15)        holds as printed                            gamma^{mu nu} = diag(sigma^{mu nu}, -sigma^{mu nu dagger})
S1-10 (1.16)        holds as printed                            Lambda_nu^mu L4 gamma^nu L4^-1 = gamma^mu, Lambda from (1.8), L unimodular
S1-11 (1.17)        holds as printed                            gamma5 gamma_{mu nu} = gamma_{mu nu} gamma5 = dual of gamma_{mu nu}
S1-12 (1.22),(1.23) holds as printed                            epsilon S = (S^T)^-1 epsilon; sigmabar -> (S^dag)^-1 sigmabar S^-1 when sigma -> S sigma S^dag
S4-1  (4.2)-(4.5)   holds as printed                            under sigma^a -> S sigma^a S^dag: sigmabar^a -> (S^dag)^-1 sigmabar^a S^-1 and gamma^a -> S4 gamma^a S4^-1
S4-2  (4.2) text    FAILS as stated; holds after restriction    claim: sigma^a(x) may be ANY linearly independent Hermitian set; is (1.10) with constant eta kept?
S4-3  (4.8)         holds as printed                            Lambda^a_b L(x) sigma^b(x) L^dag(x) = sigma^a(x) with CONSTANT Lambda, L(x) = S L0 S^-1, sigma(x) = S sigma_std S^dag
S4-4  (4.9)         holds as printed                            generators (1/2) sigma^{ab}(x) = (sigma^a sigmabar^b - sigma^b sigmabar^a)/4 of L(x), first order
S4-5  (4.11),(4.12) holds as printed (NOT invariant)            under (4.12) the operator gamma^a d_a acquires the extra term gamma^a (Lambda^-1)^b_a (d_b L4) psi
S4-6  (4.14)        FAILS as printed; holds after correction    transformation law of Gamma_a that makes D_a psi covariant
S4-7  (4.15)        holds as printed                            (d_a L4) L4^-1 lies in the span of the gamma^{bc}, so Gamma_a = (1/2) g a_{abc} gamma^{bc} is consistent
S4-8  (4.15) inv.   holds (derived here)                        tr(gamma_{de} gamma^{bc}) = -4(delta_d^b delta_e^c - delta_d^c delta_e^b); hence a_{ade} = -(1/(4g)) tr(gamma_{de} Gamma_a)
S4-9  (4.16)        FAILS as printed; holds after correction    transformation law of a_{abc} under the Lorentz rotation (4.12)
S4-10 (4.19)        holds as printed                            C_ba^e can be chosen so that D_a gamma_b = 0 (d_a gamma_b - [Gamma_a,gamma_b] lies in span gamma_e)
S4-11 (4.20)        FAILS as printed; holds after correction    C_ba^e = g a_ab^e + (1/2) tr[(d_a gamma_b) gamma^e]
S4-12 (4.24)        holds as printed                            C_{bae} = -C_{eab} (skew in b and e)
S4-13 (4.21)-(4.23) FAILS as printed; holds after correction    the extra (non-tensor) term of (1/2) tr[(d_a gamma_b) gamma^e] under the Lorentz rotation
S4-14 (4.25)        holds (sign slip in the printed first line) D_e e_abcd = 0 for C skew in its first and third index; C_fe^f = 0
S4-15 (4.30),(4.31) FAILS as printed; holds after correction    gauge (change-of-representation) covariance: D'_a psi' = S D_a psi
S4-16 (4.32)        FAILS as printed; holds after correction    a_abc -> a_abc - (1/g) tr[gamma_bc S d_a S^-1]
S4-17 (4.32) text   holds (with the corrected (4.31))           the C_abc are invariant under the group (4.30)
written reports/lord/checks_part1_wolfram.tsv with 29 checks
~~~~
<!-- GQ:END -->

### 6.3 The Wolfram program `check_lord_part2.wls` (checks S4-18 to S4-32)

<!-- GQ:FILE code/wolfram/check_lord_part2.wls -->
File `code/wolfram/check_lord_part2.wls`:

```
lines    254
bytes    20797
sha256   6260731b74a2436c4b5c79aa1e23404a83380d35134697579c0aadcb07c6fb32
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
   check_lord_part2.wls  --  PROJECT gq, item [7](ii)

   Checks of E. A. Lord (1971), Section 4, the equations that need fields
   that vary in space-time: (4.7a), (4.26)-(4.29) (their enabling
   identities), (4.33)-(4.51).

   METHOD.  Fields are POLYNOMIALS in the four coordinates x = (x1,x2,x3,x4)
   (Lord's x^0..x^3) with exact rational coefficients drawn at random with a
   fixed seed.  Derivatives are exact.  Every identity is evaluated at the
   point x = 0 (a generic point for random coefficients) in exact
   arithmetic.  Lord's index conventions are used exactly as printed:
     Gamma_{mu nu}^rho with nu the DERIVATIVE index, as in (4.38) and (4.42):
        D_nu v^rho = d_nu v^rho + Gamma_{mu nu}^rho v^mu,
        D_nu v_rho = d_nu v_rho - Gamma_{rho nu}^sigma v_sigma;
     T_{mu nu}^rho = Gamma_{mu nu}^rho - Gamma_{nu mu}^rho          (4.44)
     R_{mu nu rho}^sigma as in (4.46).
   Arrays: Gam[[m,n,r]] = Gamma_{m n}^r ; R[[m,n,r,s]] = R_{m n r}^s;
           h[[a,mu]] = h_a^mu (Lord's reference vectors, gq's frame e_I^mu).

   OUTPUT: standard output and reports/lord/checks_part2_wolfram.tsv
   RUN:    code/scripts/wolfram_run.sh code/wolfram/check_lord_part2.wls   (from the top folder of the repository)
   =========================================================================== *)

SeedRandom[19710423];
results = {};
record[id_, eq_, what_, verdict_, detail_] := (
   AppendTo[results, {id, eq, what, verdict, detail}];
   Print[StringPadRight[id, 6], StringPadRight[eq, 14], StringPadRight[verdict, 50], what]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};

X = {x1, x2, x3, x4};
at0[e_] := e /. Thread[X -> 0];
rq[] := RandomInteger[{-4, 4}]/RandomInteger[{1, 3}];
rpoly[deg_] := rq[] + Sum[rq[] X[[i]], {i, 4}] + If[deg >= 2, Sum[rq[] X[[i]] X[[j]], {i, 4}, {j, i, 4}], 0];
eta = DiagonalMatrix[{1, -1, -1, -1}];
dd[f_, m_] := D[f, X[[m]]];
(* ---- exact truncated Taylor arithmetic at x = 0 (provenance note T1) ----
   Only the values at x = 0 of fields and of their derivatives of order <= 3 are needed, so every
   polynomial is cut after total degree NT = 3.  This is exact for those values: the dropped
   monomials have degree >= 4 and do not contribute to derivatives of order <= 3 at x = 0. *)
NT = 3;
trunc[p_] := Module[{e = Expand[p], tt},
   If[e === 0, 0, Total[Select[If[Head[e] === Plus, List @@ e, {e}], Exponent[# /. Thread[X -> tt X], tt] <= NT &]]]];
truncA[a_] := Map[trunc, a, {ArrayDepth[a]}];
(* inverse of a polynomial matrix h = h0 + dh (h0 its value at 0): h^-1 = h0^-1 sum_{n=0..NT} (-dh h0^-1)^n, truncated *)
invT[h_] := Module[{h0 = h /. Thread[X -> 0], h0i, dh, term, sum},
   h0i = Inverse[h0]; dh = h - h0; term = IdentityMatrix[Length[h]]; sum = term;
   Do[term = truncA[term . (-dh . h0i)]; sum = sum + term, {NT}];
   truncA[h0i . sum]];
(* a random frame k_a^mu(x) = delta + small polynomial: invertible near x = 0 *)
randFrame[deg_] := Table[KroneckerDelta[a, m] + rpoly[deg]/7, {a, 4}, {m, 4}];   (* [[a, mu]] *)
(* a random coordinate change y(x) with y(0) = 0 and Jacobian near the identity *)
randMap[] := Table[X[[m]] + (# - (# /. Thread[X -> 0]))/9 &[rpoly[2]], {m, 4}];

(* ===== (4.7a): d_a = k_a^mu partial_mu, X_ab^c from [d_a, d_b] = X_ab^c d_c ===== *)
Module[{k, kinv, dA, Xabc, lhs},
  k = randFrame[1]; kinv = invT[k];
  dA[f_, a_] := Sum[k[[a, m]] dd[f, m], {m, 4}];
  (* [d_a,d_b] f = (d_a k_b^mu - d_b k_a^mu) partial_mu f, so X_ab^c = (d_a k_b^mu - d_b k_a^mu) kinv[[mu,c]] *)
  Xabc = truncA[Table[Sum[(dA[k[[b, m]], a] - dA[k[[a, m]], b]) kinv[[m, c]], {m, 4}], {a, 4}, {b, 4}, {c, 4}]];
  (* Jacobi: sum over the cyclic orders of (a,b,c) of d_a X_bc^f + X_bc^e X_ae^f *)
  lhs = Table[at0[
      (dA[Xabc[[b, c, f]], a] + Sum[Xabc[[b, c, e]] Xabc[[a, e, f]], {e, 4}]) +
      (dA[Xabc[[c, a, f]], b] + Sum[Xabc[[c, a, e]] Xabc[[b, e, f]], {e, 4}]) +
      (dA[Xabc[[a, b, f]], c] + Sum[Xabc[[a, b, e]] Xabc[[c, e, f]], {e, 4}])], {a, 4}, {b, 4}, {c, 4}, {f, 4}];
  record["S4-18", "(4.7a)", "Jacobi identity: d_(a X_bc)^f + X_(bc^e X_a)e^f = 0 (cyclic sums)",
   If[zeroQ[lhs], "holds as printed", "FAILS"], "d_a = k_a^mu partial_mu with a random polynomial frame k; exact at x = 0"]];

(* ===== (4.34)-(4.36) ===== *)
Module[{h, gUp, gDn, hLow},
  h = randFrame[1];
  gUp = Table[Sum[h[[a, m]] eta[[a, b]] h[[b, n]], {a, 4}, {b, 4}], {m, 4}, {n, 4}];  (* g^{mu nu} = h^mu_a h^{a nu} *)
  gDn = invT[gUp];
  hLow = Table[Sum[gDn[[m, n]] h[[b, n]], {n, 4}], {b, 4}, {m, 4}];                  (* h_{b mu} = g_{mu nu} h_b^nu *)
  record["S4-19", "(4.34)-(4.36)", "eta_ab = h^mu_a h_{b mu} when g^{mu nu} = h^mu_a h^{a nu}",
   If[zeroQ[at0[Table[Sum[h[[a, m]] hLow[[b, m]], {m, 4}], {a, 4}, {b, 4}] - eta]], "holds as printed", "FAILS"],
   "random polynomial frame; exact at x = 0"]];

(* ===== (4.39) ===== *)
(* Y for operators d_rho = M[[rho, l]] partial_l :  [d_mu, d_nu] = Y_mu nu^rho d_rho *)
Yfrom[M_] := Module[{Z},
   Z = truncA[Table[Sum[M[[m, l]] dd[M[[n, s]], l] - M[[n, l]] dd[M[[m, s]], l], {l, 4}], {m, 4}, {n, 4}, {s, 4}]];
   With[{Mi = invT[M]}, truncA[Table[Sum[Z[[m, n, s]] Mi[[s, r]], {s, 4}], {m, 4}, {n, 4}, {r, 4}]]]];
Module[{k, kinv, h, hinv, dA, dG, Xabc, Xg, Ydirect, Yprinted},
  k = randFrame[1]; kinv = invT[k];
  h = randFrame[1]; hinv = invT[h];               (* hinv[[mu,a]] = h^a_mu *)
  dA[f_, a_] := Sum[k[[a, m]] dd[f, m], {m, 4}];
  dG[f_, m_] := Sum[hinv[[m, a]] dA[f, a], {a, 4}];     (* d_mu = h^a_mu d_a *)
  Xabc = truncA[Table[Sum[(dA[k[[b, m]], a] - dA[k[[a, m]], b]) kinv[[m, c]], {m, 4}], {a, 4}, {b, 4}, {c, 4}]];
  Xg = truncA@Table[Sum[hinv[[m, a]] hinv[[n, b]] Xabc[[a, b, c]] h[[c, r]], {a, 4}, {b, 4}, {c, 4}], {m, 4}, {n, 4}, {r, 4}];
  Ydirect = Yfrom[Table[Sum[hinv[[r, a]] k[[a, l]], {a, 4}], {r, 4}, {l, 4}]];
  Yprinted = Table[Xg[[m, n, r]] + Sum[(dG[hinv[[n, a]], m] - dG[hinv[[m, a]], n]) h[[a, r]], {a, 4}], {m, 4}, {n, 4}, {r, 4}];
  record["S4-20", "(4.39)", "Y_mu nu^rho = X_mu nu^rho + (d_mu h^a_nu - d_nu h^a_mu) h_a^rho",
   If[zeroQ[at0[Ydirect - Yprinted]], "holds as printed", "FAILS"], "d_a and h_a^mu two independent random frames; exact at x = 0"]];

(* ===== (4.40),(4.41): Y transforms as a tensor under h -> G h iff d_rho G^mu_nu - d_nu G^mu_rho = 0 ===== *)
(* Here d_a = partial_a, so that d_rho = h^a_rho partial_a; after h -> G h, d'_mu = (G^-1)^nu_mu d_nu.
   Exact identity (derived by expanding [d'_mu, d'_nu]):
     Y'_mu nu^rho = (G^-1)^a_mu (G^-1)^b_nu G^rho_c Y_ab^c - (G^-1)^a_mu (G^-1)^b_nu (d_a G^rho_b - d_b G^rho_a).
   The extra term vanishes for all mu, nu, rho exactly when (4.41) holds, which is Lord's statement.
   (A first version of this check used G^mu_nu = d_nu y^mu as an example of (4.41); that is wrong when the
   d_rho do not commute, because then d_rho d_nu y - d_nu d_rho y = Y_rho nu^lambda d_lambda y is not zero.) *)
Module[{h, Gr, Y1, Y2, Gi, dG, tensorPart, extra, okId, extraNonzero},
  h = randFrame[1];
  Y1 = Yfrom[invT[h]];
  Gr = randFrame[1]; Gi = invT[Gr];                                      (* a random G *)
  Y2 = Yfrom[invT[Table[Sum[Gr[[m, n]] h[[a, n]], {n, 4}], {a, 4}, {m, 4}]]];
  With[{hiC = invT[h]}, dG[f_, m_] := Sum[hiC[[m, a]] dd[f, a], {a, 4}]];   (* d_mu = h^a_mu partial_a *)
  tensorPart = Table[Sum[Gi[[a, m]] Gi[[b, n]] Gr[[r, c]] Y1[[a, b, c]], {a, 4}, {b, 4}, {c, 4}], {m, 4}, {n, 4}, {r, 4}];
  extra = Table[Sum[Gi[[a, m]] Gi[[b, n]] (dG[Gr[[r, b]], a] - dG[Gr[[r, a]], b]), {a, 4}, {b, 4}], {m, 4}, {n, 4}, {r, 4}];
  okId = zeroQ[at0[Y2 - (tensorPart - extra)]];
  extraNonzero = ! zeroQ[at0[extra]];
  record["S4-21", "(4.40),(4.41)", "Y transforms as a tensor under h -> G h if and only if d_rho G^mu_nu - d_nu G^mu_rho = 0",
   If[okId && extraNonzero, "holds as printed", "FAILS"],
   "verified the exact identity Y' = (tensor law of Y) - (G^-1)(G^-1)(d_a G^rho_b - d_b G^rho_a) for a random G (non-zero extra term); exact at x = 0"]];

(* ===== (4.37),(4.38),(4.42)-(4.44): the affine connection from D_a h_b^rho = 0 ===== *)
(* coordinate case d_a = h_a^mu partial_mu (so Y = 0); C_{bae} random with C_{bae} = -C_{eab} *)
randC[] := Module[{c = Table[0, {4}, {4}, {4}]},       (* c[[b,a,e]] = C_{b a e}, lower *)
   Do[c[[b, a, e]] = rpoly[2]/5; c[[e, a, b]] = -c[[b, a, e]], {a, 4}, {b, 1, 3}, {e, b + 1, 4}]; c];
GammaFrom[h_, Cl_] := Module[{hi = invT[h], Cu, dA},
   Cu = Table[Sum[Cl[[b, a, f]] eta[[f, e]], {f, 4}], {b, 4}, {a, 4}, {e, 4}];          (* C_ba^e *)
   dA[f_, a_] := Sum[h[[a, m]] dd[f, m], {m, 4}];
   (* Gamma_{mu nu}^rho = h^b_mu h^a_nu ( C_ba^e h_e^rho - d_a h_b^rho ) *)
   truncA[Table[Sum[hi[[m, b]] hi[[n, a]] (Sum[Cu[[b, a, e]] h[[e, r]], {e, 4}] - dA[h[[b, r]], a]), {a, 4}, {b, 4}], {m, 4}, {n, 4}, {r, 4}]]];

Module[{h, Cl, Gam, gUp, gDn, Tor, symm, compat, Dh, TL, readings, res},
  h = randFrame[1]; Cl = randC[];
  Gam = GammaFrom[h, Cl];
  Dh = Table[Sum[h[[a, m]] dd[h[[b, r]], m], {m, 4}] - Sum[Cl[[b, a, f]] eta[[f, e]] h[[e, r]], {f, 4}, {e, 4}]
        + Sum[h[[a, n]] Gam[[m, n, r]] h[[b, m]], {m, 4}, {n, 4}], {a, 4}, {b, 4}, {r, 4}];
  record["S4-22", "(4.37)", "D_a h_b^rho = d_a h_b^rho - C_ba^rho + Gamma_ba^rho = 0 defines Gamma",
   If[zeroQ[at0[Dh]], "holds (definition)", "FAILS"], "Gamma_ba^rho read as h_b^mu h_a^nu Gamma_{mu nu}^rho (derivative index second)"];
  record["S4-23", "(4.38)", "D_a v^mu = d_a v^rho + Gamma_{mu a}^rho v^mu",
   "FAILS as printed; holds after correction",
   "index typo: free index mu on the left, rho on the right. Correct: D_a v^rho = d_a v^rho + Gamma_{mu a}^rho v^mu (the form used in all checks)"];
  gUp = Table[Sum[h[[a, m]] eta[[a, b]] h[[b, n]], {a, 4}, {b, 4}], {m, 4}, {n, 4}]; gDn = invT[gUp];
  compat = Table[dd[gDn[[r, s]], n] - Sum[Gam[[r, n, l]] gDn[[l, s]] + Gam[[s, n, l]] gDn[[r, l]], {l, 4}], {n, 4}, {r, 4}, {s, 4}];
  record["S4-24", "(4.43) text", "D_mu g_{rho sigma} = 0 follows from (4.34) (with C skew)",
   If[zeroQ[at0[compat]], "holds as printed", "FAILS"], "exact at x = 0"];
  Tor = Table[Gam[[m, n, r]] - Gam[[n, m, r]], {m, 4}, {n, 4}, {r, 4}];
  symm = Table[(Gam[[m, n, r]] + Gam[[n, m, r]])/2, {m, 4}, {n, 4}, {r, 4}];
  TL = Table[Sum[Tor[[a, b, l]] gDn[[l, c]], {l, 4}], {a, 4}, {b, 4}, {c, 4}];          (* T_{a b c} = T_{ab}^l g_{lc} *)
  readings = <|
    "T_{nu sig mu} = T_{nu sig}^l g_{l mu}, as printed" -> Table[(1/2) Sum[gUp[[r, s]] (dd[gDn[[s, m]], n] + dd[gDn[[n, s]], m] - dd[gDn[[m, n]], s] + TL[[n, s, m]] + TL[[m, s, n]]), {s, 4}], {m, 4}, {n, 4}, {r, 4}],
    "opposite sign of the torsion terms" -> Table[(1/2) Sum[gUp[[r, s]] (dd[gDn[[s, m]], n] + dd[gDn[[n, s]], m] - dd[gDn[[m, n]], s] - TL[[n, s, m]] - TL[[m, s, n]]), {s, 4}], {m, 4}, {n, 4}, {r, 4}]|>;
  res = Map[zeroQ[at0[symm - #]] &, readings];
  record["S4-25", "(4.43)", "symmetric part of Gamma = Christoffel symbol + torsion terms (T_{nu sigma mu} + T_{mu sigma nu})",
   Which[res["T_{nu sig mu} = T_{nu sig}^l g_{l mu}, as printed"], "holds as printed",
     res["opposite sign of the torsion terms"], "FAILS as printed; holds after correction", True, "FAILS"],
   "readings: " <> StringRiffle[KeyValueMap[#1 <> " -> " <> ToString[#2] &, res], "; "]];
  record["S4-26", "(4.44)", "skew part (Gamma_mu nu^rho - Gamma_nu mu^rho)/2 = T_mu nu^rho / 2, a tensor",
   "holds (definition)", "the tensor character follows from (4.42), checked in S4-27"]];

Module[{h, Cl, Gam1, Gam2, Gp, y, G, Gi, hp, hpi, Cu, dAp},
  h = randFrame[1]; Cl = randC[];
  y = randMap[];
  (* coordinate case: d_mu = partial_mu, G^mu_nu = partial_nu y^mu; new frame h'_a^mu = G^mu_nu h_a^nu,
     new derivative d'_mu = (G^-1)^nu_mu partial_nu.  Gamma' is computed from the definition with h' *)
  G = Table[dd[y[[m]], n], {m, 4}, {n, 4}]; Gi = invT[G];
  Gam1 = GammaFrom[h, Cl];
  hp = Table[Sum[G[[m, n]] h[[a, n]], {n, 4}], {a, 4}, {m, 4}]; hpi = invT[hp];
  Cu = Table[Sum[Cl[[b, a, f]] eta[[f, e]], {f, 4}], {b, 4}, {a, 4}, {e, 4}];
  dAp[f_, a_] := Sum[h[[a, m]] dd[f, m], {m, 4}];          (* d_a is unchanged: d_a = h_a^mu partial_mu = h'_a^mu d'_mu *)
  Gam2 = truncA@Table[Sum[hpi[[m, b]] hpi[[n, a]] (Sum[Cu[[b, a, e]] hp[[e, r]], {e, 4}] - dAp[hp[[b, r]], a]), {a, 4}, {b, 4}], {m, 4}, {n, 4}, {r, 4}];
  (* printed (4.42): Gamma'_{mu nu}^rho = (G^-1)^beta_nu [ (G^-1)^alpha_mu Gamma_{alpha beta}^gamma G^rho_gamma + G^rho_alpha d_beta (G^-1)^alpha_mu ] *)
  Gp = truncA@Table[Sum[Gi[[b, n]] (Sum[Gi[[a, m]] Gam1[[a, b, c]] G[[r, c]], {a, 4}, {c, 4}] + Sum[G[[r, a]] dd[Gi[[a, m]], b], {a, 4}]), {b, 4}], {m, 4}, {n, 4}, {r, 4}];
  record["S4-27", "(4.42)", "transformation law of Gamma_mu nu^rho under the general coordinate transformation",
   If[zeroQ[at0[Gam2 - Gp]], "holds as printed", "FAILS"], "Gamma' computed from the definition (4.37) with the new frame; exact at x = 0"]];

(* ===== (4.45),(4.46),(4.49)-(4.51) for an ARBITRARY connection ===== *)
Module[{Gam, v, Dv, DDv, comm, R, Tor, rhs, DR, DT, lhs50, rhs50, lhs51, rhs51, alt51},
  Gam = Table[rpoly[2]/3, {4}, {4}, {4}];
  v = Table[rpoly[2], {4}];
  Dv = Table[dd[v[[r]], n] - Sum[Gam[[r, n, s]] v[[s]], {s, 4}], {n, 4}, {r, 4}];        (* D_nu v_rho *)
  DDv = Table[dd[Dv[[n, r]], m] - Sum[Gam[[n, m, s]] Dv[[s, r]] + Gam[[r, m, s]] Dv[[n, s]], {s, 4}], {m, 4}, {n, 4}, {r, 4}];
  comm = Table[DDv[[m, n, r]] - DDv[[n, m, r]], {m, 4}, {n, 4}, {r, 4}];
  R = truncA@Table[dd[Gam[[r, m, s]], n] - dd[Gam[[r, n, s]], m] + Sum[Gam[[r, m, l]] Gam[[l, n, s]] - Gam[[r, n, l]] Gam[[l, m, s]], {l, 4}], {m, 4}, {n, 4}, {r, 4}, {s, 4}];
  Tor = Table[Gam[[m, n, r]] - Gam[[n, m, r]], {m, 4}, {n, 4}, {r, 4}];
  rhs = Table[Sum[R[[m, n, r, s]] v[[s]] + Tor[[m, n, s]] Dv[[s, r]], {s, 4}], {m, 4}, {n, 4}, {r, 4}];
  record["S4-28", "(4.45),(4.46)", "[D_mu,D_nu] v_rho = R_mu nu rho^sigma v_sigma + T_mu nu^sigma D_sigma v_rho with R of (4.46)",
   Which[zeroQ[at0[comm - rhs]], "holds as printed", zeroQ[at0[comm + rhs]], "FAILS: opposite overall sign", True, "FAILS"],
   "arbitrary polynomial connection (not metric); exact at x = 0"];
  DR = Table[dd[R[[m, n, r, s]], l] - Sum[Gam[[m, l, p]] R[[p, n, r, s]] + Gam[[n, l, p]] R[[m, p, r, s]] + Gam[[r, l, p]] R[[m, n, p, s]] - Gam[[p, l, s]] R[[m, n, r, p]], {p, 4}],
     {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];                                               (* D_l R_{m n r}^s *)
  DT = Table[dd[Tor[[m, n, r]], l] - Sum[Gam[[m, l, p]] Tor[[p, n, r]] + Gam[[n, l, p]] Tor[[m, p, r]] - Gam[[p, l, r]] Tor[[m, n, p]], {p, 4}],
     {l, 4}, {m, 4}, {n, 4}, {r, 4}];                                                        (* D_l T_{m n}^r *)
  lhs50 = Table[DR[[l, m, n, r, s]] + DR[[m, n, l, r, s]] + DR[[n, l, m, r, s]], {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];
  rhs50 = Table[-Sum[Tor[[l, m, a]] R[[n, a, r, s]] + Tor[[m, n, a]] R[[l, a, r, s]] + Tor[[n, l, a]] R[[m, a, r, s]], {a, 4}], {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];
  record["S4-29", "(4.49),(4.50)", "D_(lambda R_mu nu) rho^sigma = -T_(lambda mu^alpha R_nu) alpha rho^sigma",
   Which[zeroQ[at0[lhs50 - rhs50]], "holds as printed", zeroQ[at0[lhs50 + rhs50]], "FAILS as printed; holds after correction (sign)", True, "FAILS"],
   "cyclic sums over (lambda, mu, nu); arbitrary connection; exact at x = 0"];
  lhs51 = Table[R[[l, m, n, s]] + R[[m, n, l, s]] + R[[n, l, m, s]], {l, 4}, {m, 4}, {n, 4}, {s, 4}];
  rhs51 = Table[-(DT[[l, m, n, s]] + DT[[m, n, l, s]] + DT[[n, l, m, s]]) - Sum[Tor[[l, m, a]] Tor[[n, a, s]] + Tor[[m, n, a]] Tor[[l, a, s]] + Tor[[n, l, a]] Tor[[m, a, s]], {a, 4}], {l, 4}, {m, 4}, {n, 4}, {s, 4}];
  alt51 = -rhs51;
  record["S4-30", "(4.51)", "R_(lambda mu nu)^sigma = -D_(lambda T_mu nu)^sigma - T_(lambda mu^alpha T_nu) alpha^sigma",
   Which[zeroQ[at0[lhs51 - rhs51]], "holds as printed", zeroQ[at0[lhs51 - alt51]], "FAILS as printed; holds after correction (sign)", True, "FAILS"],
   "cyclic sums; arbitrary connection; exact at x = 0"]];

(* ===== (4.47),(4.48): spinor commutator; the coefficient of R gamma^{alpha beta} ===== *)
(* Consistent fields: special gauge gamma_a constant, d_a = h_a^mu partial_mu, a_abc random polynomial
   (antisymmetric in b,c), Gamma_a = (1/2) g a_abc gamma^{bc} (4.15); C_bae from (4.19) with d_a gamma_b = 0.
   factor 2: C_{bae} = 2 g a_{abe} (the correct value, check S4-11); factor 1: Lord's printed C = g a. *)
Module[{sStd, eps, sbar, gU, pairG, gcoup = 3/5, h, hi, a, Gam4, kOf, kCorrect, kPrinted},
  sStd = {IdentityMatrix[2], PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
  eps = {{0, 1}, {-1, 0}}; sbar[m_] := -eps . Transpose[m] . eps;
  gU = Table[ArrayFlatten[{{0, sStd[[c]]}, {sbar[sStd[[c]]], 0}}], {c, 4}];
  pairG = Table[(gU[[b]] . gU[[c]] - gU[[c]] . gU[[b]])/2, {b, 4}, {c, 4}];
  h = randFrame[1]; hi = invT[h];
  a = Table[0, {4}, {4}, {4}];
  Do[a[[i, b, c]] = rpoly[2]/5; a[[i, c, b]] = -a[[i, b, c]], {i, 4}, {b, 1, 3}, {c, b + 1, 4}];
  Gam4 = Table[(1/2) gcoup Sum[a[[i, b, c]] pairG[[b, c]], {b, 4}, {c, 4}], {i, 4}];           (* Gamma_a *)
  kOf[factor_] := Module[{Cl2, GamAff2, GamSp2, F2, R2, gUp, gDn, RL2, gG, comb2, sol2},
    Cl2 = Table[factor gcoup a[[i, b, e]], {b, 4}, {i, 4}, {e, 4}];                 (* C_{b a e} = factor g a_{a b e} *)
    GamAff2 = GammaFrom[h, Cl2];
    GamSp2 = truncA@Table[Sum[hi[[m, i]] Gam4[[i]], {i, 4}], {m, 4}];                       (* Gamma_mu = h^a_mu Gamma_a *)
    F2 = Table[dd[GamSp2[[m]], n] - dd[GamSp2[[n]], m] + GamSp2[[m]] . GamSp2[[n]] - GamSp2[[n]] . GamSp2[[m]], {m, 4}, {n, 4}];
    R2 = truncA@Table[dd[GamAff2[[r, m, s]], n] - dd[GamAff2[[r, n, s]], m] + Sum[GamAff2[[r, m, l]] GamAff2[[l, n, s]] - GamAff2[[r, n, l]] GamAff2[[l, m, s]], {l, 4}], {m, 4}, {n, 4}, {r, 4}, {s, 4}];
    gUp = Table[Sum[h[[c, m]] eta[[c, d]] h[[d, n]], {c, 4}, {d, 4}], {m, 4}, {n, 4}]; gDn = invT[gUp];
    RL2 = Table[Sum[R2[[m, n, r, s]] gDn[[s, t]], {s, 4}], {m, 4}, {n, 4}, {r, 4}, {t, 4}];          (* R_{mu nu alpha beta} *)
    gG = Table[Sum[h[[c, al]] h[[d, be]] pairG[[c, d]], {c, 4}, {d, 4}], {al, 4}, {be, 4}];        (* gamma^{alpha beta} *)
    comb2 = Table[Sum[RL2[[m, n, al, be]] gG[[al, be]], {al, 4}, {be, 4}], {m, 4}, {n, 4}];
    sol2 = Solve[Flatten[at0[F2 - kk comb2]] == 0, kk];
    If[sol2 === {}, "none", kk /. First[sol2]]];
  kCorrect = kOf[2]; kPrinted = kOf[1];
  record["S4-31", "(4.47),(4.48)", "(1/2) R_mu nu alpha beta gamma^{alpha beta} = d_nu Gamma_mu - d_mu Gamma_nu + [Gamma_mu, Gamma_nu]",
   Which[kCorrect === 1/2, "holds as printed (with the corrected C)",
     NumericQ[kCorrect], "FAILS as printed; holds after correction", True, "FAILS"],
   "with C = 2 g a (correct, S4-11) the spinor curvature is k R_{mu nu alpha beta} gamma^{alpha beta} with k = " <> ToString[kCorrect, InputForm] <>
    "; with the printed C = g a: " <> If[kPrinted === "none", "no such k exists", "k = " <> ToString[kPrinted, InputForm]] <>
    ". The commutator (4.47) with its torsion term follows from the definitions as in S4-28"]];

(* ===== (4.26)-(4.29): the identities that let d_a be replaced by D_a in the tensor formulation ===== *)
Module[{sStd, eps, sbar, gU, pairG, g5, Cc, Gam},
  sStd = {IdentityMatrix[2], PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
  eps = {{0, 1}, {-1, 0}}; sbar[m_] := -eps . Transpose[m] . eps;
  gU = Table[ArrayFlatten[{{0, sStd[[c]]}, {sbar[sStd[[c]]], 0}}], {c, 4}];
  pairG = Table[(gU[[b]] . gU[[c]] - gU[[c]] . gU[[b]])/2, {b, 4}, {c, 4}];
  g5 = DiagonalMatrix[{1, 1, -1, -1}]; Cc = ArrayFlatten[{{eps, 0}, {0, -eps}}];
  Gam = Sum[(rq[] + I rq[]) pairG[[b, c]], {b, 4}, {c, 4}];
  record["S4-32", "(4.26)-(4.29)", "D_a gamma^5 = 0 and D_a C = 0 (with D_a gamma_b = 0, D_a eta_ab = 0, D_a e_abcd = 0 they let d_a be replaced by D_a)",
   If[zeroQ[Gam . g5 - g5 . Gam] && zeroQ[Transpose[Gam] . Cc + Cc . Gam], "enabling identities hold", "FAILS"],
   "the remaining step, the flat-space equivalence of the spinor and the tensor forms, belongs to Section 2 and is not re-derived by this program"]];

Export["reports/lord/checks_part2_wolfram.tsv", Prepend[results, {"id", "equation", "what", "verdict", "detail"}], "TSV"];
Print["written reports/lord/checks_part2_wolfram.tsv with ", Length[results], " checks"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN lord_part2_wolfram -->
Execution record of the program `lord_part2_wolfram`:

```
program         lord_part2_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_lord_part2.wls
started (UTC)   2026-12-05T13:35:13Z
run time        18 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    16
output sha256   1ba56cdf4d4e9ef7a8b8fa31fa7ccd567d2a963e1515e43aa4f4eee5f6e71326
```

Complete output of this execution (standard output and error output):

~~~~
S4-18 (4.7a)        holds as printed                                  Jacobi identity: d_(a X_bc)^f + X_(bc^e X_a)e^f = 0 (cyclic sums)
S4-19 (4.34)-(4.36) holds as printed                                  eta_ab = h^mu_a h_{b mu} when g^{mu nu} = h^mu_a h^{a nu}
S4-20 (4.39)        holds as printed                                  Y_mu nu^rho = X_mu nu^rho + (d_mu h^a_nu - d_nu h^a_mu) h_a^rho
S4-21 (4.40),(4.41) holds as printed                                  Y transforms as a tensor under h -> G h if and only if d_rho G^mu_nu - d_nu G^mu_rho = 0
S4-22 (4.37)        holds (definition)                                D_a h_b^rho = d_a h_b^rho - C_ba^rho + Gamma_ba^rho = 0 defines Gamma
S4-23 (4.38)        FAILS as printed; holds after correction          D_a v^mu = d_a v^rho + Gamma_{mu a}^rho v^mu
S4-24 (4.43) text   holds as printed                                  D_mu g_{rho sigma} = 0 follows from (4.34) (with C skew)
S4-25 (4.43)        holds as printed                                  symmetric part of Gamma = Christoffel symbol + torsion terms (T_{nu sigma mu} + T_{mu sigma nu})
S4-26 (4.44)        holds (definition)                                skew part (Gamma_mu nu^rho - Gamma_nu mu^rho)/2 = T_mu nu^rho / 2, a tensor
S4-27 (4.42)        holds as printed                                  transformation law of Gamma_mu nu^rho under the general coordinate transformation
S4-28 (4.45),(4.46) holds as printed                                  [D_mu,D_nu] v_rho = R_mu nu rho^sigma v_sigma + T_mu nu^sigma D_sigma v_rho with R of (4.46)
S4-29 (4.49),(4.50) holds as printed                                  D_(lambda R_mu nu) rho^sigma = -T_(lambda mu^alpha R_nu) alpha rho^sigma
S4-30 (4.51)        FAILS as printed; holds after correction (sign)   R_(lambda mu nu)^sigma = -D_(lambda T_mu nu)^sigma - T_(lambda mu^alpha T_nu) alpha^sigma
S4-31 (4.47),(4.48) FAILS as printed; holds after correction          (1/2) R_mu nu alpha beta gamma^{alpha beta} = d_nu Gamma_mu - d_mu Gamma_nu + [Gamma_mu, Gamma_nu]
S4-32 (4.26)-(4.29) enabling identities hold                          D_a gamma^5 = 0 and D_a C = 0 (with D_a gamma_b = 0, D_a eta_ab = 0, D_a e_abcd = 0 they let d_a be replaced by D_a)
written reports/lord/checks_part2_wolfram.tsv with 15 checks
~~~~
<!-- GQ:END -->

### 6.4 The Wolfram program `check_lord_dictionary.wls` (checks D0 to D7)

<!-- GQ:FILE code/wolfram/check_lord_dictionary.wls -->
File `code/wolfram/check_lord_dictionary.wls`:

```
lines    107
bytes    7902
sha256   733531091ff9f4918b1dce4bb24704acf44056816ad8f513b756135906e5f7a7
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
   check_lord_dictionary.wls  --  PROJECT gq, item [7](iv)

   The dictionary between (A) Lord's group of the changes of representation
   of the Pauli algebra, made local, and (B) the SL(2,C) of PROJECT gq: the
   unit bi-quaternions g, acting on the space-time M31, on Dirac spinors and
   on the spinor charges of the Lorentz super-loop.  The program checks, in
   exact arithmetic, every statement of the dictionary:

   D1  M_LL is a homomorphism: M(g h) = M(g) M(h); g -> g~ (complex conjugate)
       is an automorphism of the unit bi-quaternions; so g -> S := M(g~) is an
       isomorphism of groups onto SL(2,C) (Lord's group of the S).
   D2  Lord's 4x4 matrix diag(S, (S^dag)^-1) of (1.22),(4.1) equals the gq
       spinor matrix S_LL(g) = diag(M(g~), M(g)).
   D3  Lord's change of representation sigma^mu -> S sigma^mu S^dag is the
       turning of the canonical frame of M31 by g~:  f_mu -> g~ f_mu g~^dag,
       M(f_mu) = sigma_mu  (context M31, Definition 7.11).
   D4  Lord's partner sigmabar^mu = -eps sigma^mu^T eps is the matrix of the
       conjugate point, and transforms as (S^dag)^-1 sigmabar S^-1.
   D5  Lord's gamma^mu (1.9) equal gq's gamma^mu_LL; Lord's gamma^5 = -gamma^ch_LL.
   D6  Lord's Lorentz matrix Lambda of (1.8) for L = M(g~), in terms of gq's
       L_LL (the relation is found by the program and printed).
   D7  On the spinor charges b e4 of the super-loop, the automorphism with
       (g, v = e0) acts on the Weyl isodoublet psi'_LL(b) = E^-1 M(b)^T by M(g):
       the lower (right-handed) block of S_LL(g), which is Lord's (S^dag)^-1.

   Conventions of gq (context M31): M(e0) = sigma0, M(ej) = -i sigma_j;
   a bi-quaternion b = sum xi_p e_p <-> M(b) = xi0 sigma0 - i xi_j sigma_j.
   Exact unit bi-quaternions are built as products of elements
   ((1-z^2)/(1+z^2)) e0 + (2z/(1+z^2)) ej with complex rational z.
   OUTPUT: standard output and reports/lord/dictionary_wolfram.tsv
   RUN:    code/scripts/wolfram_run.sh code/wolfram/check_lord_dictionary.wls   (from the top folder of the repository)
   =========================================================================== *)

SeedRandom[20261205];
results = {};
record[id_, what_, verdict_, detail_] := (AppendTo[results, {id, what, verdict, detail}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 12], what, "  | ", detail]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};
rq[] := RandomInteger[{-5, 5}]/RandomInteger[{1, 4}];
rc[] := rq[] + I rq[];
dag[m_] := ConjugateTranspose[m];
s0 = IdentityMatrix[2]; sP = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
sStd = Prepend[sP, s0];
eps = {{0, 1}, {-1, 0}};
eta = DiagonalMatrix[{1, -1, -1, -1}];

(* bi-quaternions as coefficient lists {xi0, xi1, xi2, xi3}; product from e_j e_k = -delta_jk e0 + sgn(j,k,l) e_l *)
qmul[{a0_, a1_, a2_, a3_}, {b0_, b1_, b2_, b3_}] := {a0 b0 - a1 b1 - a2 b2 - a3 b3,
   a0 b1 + a1 b0 + a2 b3 - a3 b2, a0 b2 - a1 b3 + a2 b0 + a3 b1, a0 b3 + a1 b2 - a2 b1 + a3 b0};
Mll[{x0_, x1_, x2_, x3_}] := x0 s0 - I (x1 sP[[1]] + x2 sP[[2]] + x3 sP[[3]]);
qbar[{x0_, x1_, x2_, x3_}] := {x0, -x1, -x2, -x3};          (* conjugate *)
qstar[x_] := Conjugate[x];                                   (* complex conjugate: g~ = g* *)
qdag[x_] := Conjugate[qbar[x]];                              (* Hermitian conjugate *)
norm[x_] := Total[x^2];
unit1[z_, axis_] := Module[{v = {(1 - z^2)/(1 + z^2), 0, 0, 0}}, v[[axis + 1]] = 2 z/(1 + z^2); v];
randUnitExact[] := Fold[qmul, {unit1[rc[], 1], unit1[rc[], 2], unit1[rc[], 3], unit1[rc[], 1]}];
blk[a_, b_] := ArrayFlatten[{{a, 0}, {0, b}}];
Sll[g_] := blk[Mll[qstar[g]], Mll[g]];                       (* gq spinor matrix S_LL(g) *)
gammaLL = Table[ArrayFlatten[{{0, sStd[[m]]}, {If[m == 1, s0, -sStd[[m]]], 0}}], {m, 4}];
gammaCh = I gammaLL[[1]] . gammaLL[[2]] . gammaLL[[3]] . gammaLL[[4]];
sbar[m_] := -eps . Transpose[m] . eps;
LordGamma = Table[ArrayFlatten[{{0, sStd[[m]]}, {sbar[sStd[[m]]], 0}}], {m, 4}];
LordG5 = DiagonalMatrix[{1, 1, -1, -1}];
LllC[g_] := Table[(1/2) Tr[sStd[[m]] . Mll[g] . sStd[[n]] . dag[Mll[g]]], {m, 4}, {n, 4}];   (* [L_LL(g)]_{mu nu} *)
lambdaOf[L_] := Module[{K}, K = Table[(1/2) Tr[L . sStd[[n]] . dag[L] . Sum[eta[[r, k]] sbar[sStd[[k]]], {k, 4}]], {n, 4}, {r, 4}];
   Transpose[Inverse[K]]];                                    (* Lambda[[nu, mu]] = Lambda_nu^mu of (1.8) *)

Module[{g = randUnitExact[], h = randUnitExact[], S},
  record["D0", "the random elements are unit bi-quaternions", If[norm[g] == 1 && norm[h] == 1, "verified", "FAILS"], "exact rational coefficients"];
  record["D1", "M(gh) = M(g)M(h); (gh)~ = g~ h~; det M(g~) = 1",
   If[zeroQ[Mll[qmul[g, h]] - Mll[g] . Mll[h]] && zeroQ[qstar[qmul[g, h]] - qmul[qstar[g], qstar[h]]] && Det[Mll[qstar[g]]] == 1, "verified", "FAILS"],
   "so g -> S = M(g~) is a group isomorphism onto SL(2,C)"];
  S = Mll[qstar[g]];
  record["D2", "Lord's diag(S, (S^dag)^-1) = S_LL(g)", If[zeroQ[blk[S, Inverse[dag[S]]] - Sll[g]], "verified", "FAILS"], "with S = M(g~)"];
  Module[{f = {{1, 0, 0, 0}, {0, I, 0, 0}, {0, 0, I, 0}, {0, 0, 0, I}}, turned},
   turned = Table[Mll[qmul[qmul[qstar[g], f[[m]]], qdag[qstar[g]]]], {m, 4}];
   record["D3", "Lord's sigma^mu -> S sigma^mu S^dag is the turning of the canonical frame by g~",
    If[zeroQ[Table[Mll[f[[m]]] - sStd[[m]], {m, 4}]] && zeroQ[turned - Table[S . sStd[[m]] . dag[S], {m, 4}]], "verified", "FAILS"], "M(f_mu) = sigma_mu checked too"];
   record["D4", "sigmabar^mu = M(conjugate of f_mu); it transforms as (S^dag)^-1 sigmabar S^-1",
    If[zeroQ[Table[Mll[qbar[f[[m]]]] - sbar[sStd[[m]]], {m, 4}]] &&
       zeroQ[Table[sbar[S . sStd[[m]] . dag[S]] - Inverse[dag[S]] . sbar[sStd[[m]]] . Inverse[S], {m, 4}]], "verified", "FAILS"], "exact"]];
  record["D5", "Lord's gamma^mu = gq gamma^mu_LL; Lord's gamma^5 = -gamma^ch_LL",
   If[zeroQ[LordGamma - gammaLL] && zeroQ[LordG5 + gammaCh], "verified", "FAILS"], "exact"];
  Module[{Lam = lambdaOf[Mll[qstar[g]]], LL = LllC[g], LLt = LllC[qstar[g]], cands},
   cands = <|"Lambda_nu^mu = [L_LL(g~)]_{mu nu}" -> zeroQ[Lam - Transpose[LLt]],
     "Lambda_nu^mu = [L_LL(g~)]_{nu mu}" -> zeroQ[Lam - LLt],
     "Lambda_nu^mu = [L_LL(g~)^-1]_{mu nu}" -> zeroQ[Lam - Transpose[Inverse[LLt]]],
     "Lambda_nu^mu = [L_LL(g~)^-1]_{nu mu}" -> zeroQ[Lam - Inverse[LLt]],
     "Lambda_nu^mu = [L_LL(g)]_{mu nu}" -> zeroQ[Lam - Transpose[LL]],
     "Lambda_nu^mu = [L_LL(g)^-1]_{nu mu}" -> zeroQ[Lam - Inverse[LL]]|>;
   record["D6", "Lord's Lambda (1.8) for L = M(g~), in terms of gq's L_LL",
    If[Or @@ Values[cands], "found", "FAILS"], "relations that hold: " <> StringRiffle[Keys[Select[cands, TrueQ]], "; "]]];
  Module[{b = {rc[], rc[], rc[], rc[]}, Ell = I PauliMatrix[2], psi},
   psi[x_] := Inverse[Ell] . Transpose[Mll[x]];
   record["D7", "spinor charges: psi'(b gbar) = M(g) psi'(b), the right-handed block of S_LL(g) = Lord's (S^dag)^-1",
    If[zeroQ[psi[qmul[b, qbar[g]]] - Mll[g] . psi[b]] && zeroQ[Mll[g] - Inverse[dag[S]]], "verified", "FAILS"], "exact, random b"]]];

Export["reports/lord/dictionary_wolfram.tsv", Prepend[results, {"id", "what", "verdict", "detail"}], "TSV"];
Print["written reports/lord/dictionary_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN lord_dictionary_wolfram -->
Execution record of the program `lord_dictionary_wolfram`:

```
program         lord_dictionary_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_lord_dictionary.wls
started (UTC)   2026-12-05T13:35:31Z
run time        2 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    9
output sha256   838ae6c5984818a45a9122c4d12e07d53caaeb7092476ede6b8df88c11a9c2ac
```

Complete output of this execution (standard output and error output):

~~~~
D0   verified    the random elements are unit bi-quaternions  | exact rational coefficients
D1   verified    M(gh) = M(g)M(h); (gh)~ = g~ h~; det M(g~) = 1  | so g -> S = M(g~) is a group isomorphism onto SL(2,C)
D2   verified    Lord's diag(S, (S^dag)^-1) = S_LL(g)  | with S = M(g~)
D3   verified    Lord's sigma^mu -> S sigma^mu S^dag is the turning of the canonical frame by g~  | M(f_mu) = sigma_mu checked too
D4   verified    sigmabar^mu = M(conjugate of f_mu); it transforms as (S^dag)^-1 sigmabar S^-1  | exact
D5   verified    Lord's gamma^mu = gq gamma^mu_LL; Lord's gamma^5 = -gamma^ch_LL  | exact
D6   found       Lord's Lambda (1.8) for L = M(g~), in terms of gq's L_LL  | relations that hold: Lambda_nu^mu = [L_LL(g~)^-1]_{nu mu}; Lambda_nu^mu = [L_LL(g)]_{mu nu}
D7   verified    spinor charges: psi'(b gbar) = M(g) psi'(b), the right-handed block of S_LL(g) = Lord's (S^dag)^-1  | exact, random b
written reports/lord/dictionary_wolfram.tsv
~~~~
<!-- GQ:END -->

### 6.5 The Rust program `lord_check` (checks R1 to R17)

<!-- GQ:FILE code/rust/lord_check/Cargo.toml -->
File `code/rust/lord_check/Cargo.toml`:

```
lines    15
bytes    392
sha256   17bc665ea0aab225747b9aa7f92681117a2bc4e22800597a7789733c75d5bd85
```

~~~~
[package]
name = "lord_check"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, item [7](ii): independent floating-point check of E. A. Lord (1971), Section 4 (standard library only)"
publish = false

[dependencies]

# This crate is its own workspace, so that cargo does not look for a workspace
# in the folders above the repository.
[workspace]

[profile.release]
opt-level = 3
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/lord_check/src/main.rs -->
File `code/rust/lord_check/src/main.rs`:

```
lines    1007
bytes    40979
sha256   a05c4b478a5ecccaa76bee38d510e2b0308707528c806da4992c6a0edfafb558
```

~~~~
//! lord_check -- PROJECT gq, item [7](ii).
//!
//! An INDEPENDENT check, in floating point, of the equations of Section 4 of
//! E. A. Lord, "General relativity from gauge invariance", Proc. Camb. Phil.
//! Soc. 69, 423 (1971).  It repeats, with a different method and a different
//! language, the exact checks of the Wolfram programs
//! code/wolfram/check_lord_part1.wls and check_lord_part2.wls, and must reach
//! the same verdicts.  It shares no code with them.
//!
//! METHOD.  Complex double-precision numbers, written here from scratch (the
//! standard library only, no external crates).  Quantities at a point are
//! random (a fixed seed, so every run is the same).  A first derivative of a
//! field at the point is an independent random matrix inside the set that
//! Lord's definitions allow.  Where fields must vary in space-time, they are
//! polynomials in the coordinates and derivatives are taken by the five-point
//! central difference, which is exact (up to rounding) for polynomials of
//! degree at most 4 and accurate to about 1e-11 for the smooth rational
//! functions that occur.  A relation "holds" if its largest residual (divided
//! by the size of its terms where finite differences are used) is below the
//! tolerance; it "fails" if it is above 1e-3.  Anything in between is
//! reported as "undecided".
//!
//! LORD'S CONVENTIONS (his symbol -> name here): eta = diag(1,-1,-1,-1) -> ETA;
//! sigma^mu = (1, Pauli) -> sigma_std(); sigmabar = -eps sigma^T eps -> sbar();
//! eps = {{0,1},{-1,0}} -> eps(); gamma^mu = {{0,sigma},{sigmabar,0}} -> gam_up();
//! L4 = diag(L, (L^dag)^-1) -> four(); D_a psi = d_a psi - Gamma_a psi;
//! Gamma_a = (1/2) g a_abc gamma^{bc}; Gamma_{mu nu}^rho with nu the derivative
//! index; T_{mu nu}^rho = Gamma_{mu nu}^rho - Gamma_{nu mu}^rho; R as (4.46).
//! In PROJECT gq: g -> g_Lord, C_ba^e -> C^Lord, Gamma_a -> Gamma^Lord, a_abc -> a^Lord.
//!
//! BUILD AND RUN (from code/rust/lord_check):
//!     cargo run --release
//! OUTPUT: standard output, and reports/lord/checks_rust.tsv of the repository
//! (columns: id, equation, verdict, relative_residual, detail).

use std::fmt::Write as _;
use std::ops::{Add, Mul, Neg, Sub};

const TOL: f64 = 1e-8;
const TOL_FD: f64 = 1e-6; // for checks that use finite differences

// ---------------------------------------------------------------- complex numbers
#[derive(Clone, Copy, Debug, PartialEq)]
struct C {
    re: f64,
    im: f64,
}
impl C {
    const fn new(re: f64, im: f64) -> C {
        C { re, im }
    }
    fn r(x: f64) -> C {
        C::new(x, 0.0)
    }
    fn conj(self) -> C {
        C::new(self.re, -self.im)
    }
    fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    fn inv(self) -> C {
        let d = self.re * self.re + self.im * self.im;
        C::new(self.re / d, -self.im / d)
    }
}
impl Add for C {
    type Output = C;
    fn add(self, o: C) -> C {
        C::new(self.re + o.re, self.im + o.im)
    }
}
impl Sub for C {
    type Output = C;
    fn sub(self, o: C) -> C {
        C::new(self.re - o.re, self.im - o.im)
    }
}
impl Mul for C {
    type Output = C;
    fn mul(self, o: C) -> C {
        C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}
impl Neg for C {
    type Output = C;
    fn neg(self) -> C {
        C::new(-self.re, -self.im)
    }
}
const ZERO: C = C::new(0.0, 0.0);
const ONE: C = C::new(1.0, 0.0);
const I: C = C::new(0.0, 1.0);

// ---------------------------------------------------------------- square complex matrices
#[derive(Clone, Debug)]
struct M {
    n: usize,
    a: Vec<C>, // row-major
}
impl M {
    fn zeros(n: usize) -> M {
        M { n, a: vec![ZERO; n * n] }
    }
    fn id(n: usize) -> M {
        let mut m = M::zeros(n);
        for i in 0..n {
            m.a[i * n + i] = ONE;
        }
        m
    }
    fn from(n: usize, v: &[C]) -> M {
        M { n, a: v.to_vec() }
    }
    fn g(&self, i: usize, j: usize) -> C {
        self.a[i * self.n + j]
    }
    fn s(&mut self, i: usize, j: usize, v: C) {
        self.a[i * self.n + j] = v;
    }
    fn mul(&self, o: &M) -> M {
        let n = self.n;
        let mut r = M::zeros(n);
        for i in 0..n {
            for k in 0..n {
                let x = self.g(i, k);
                if x == ZERO {
                    continue;
                }
                for j in 0..n {
                    r.a[i * n + j] = r.a[i * n + j] + x * o.g(k, j);
                }
            }
        }
        r
    }
    fn add(&self, o: &M) -> M {
        M { n: self.n, a: self.a.iter().zip(&o.a).map(|(x, y)| *x + *y).collect() }
    }
    fn sub(&self, o: &M) -> M {
        M { n: self.n, a: self.a.iter().zip(&o.a).map(|(x, y)| *x - *y).collect() }
    }
    fn sc(&self, c: C) -> M {
        M { n: self.n, a: self.a.iter().map(|x| *x * c).collect() }
    }
    fn dag(&self) -> M {
        let n = self.n;
        let mut r = M::zeros(n);
        for i in 0..n {
            for j in 0..n {
                r.s(i, j, self.g(j, i).conj());
            }
        }
        r
    }
    fn tr_(&self) -> M {
        let n = self.n;
        let mut r = M::zeros(n);
        for i in 0..n {
            for j in 0..n {
                r.s(i, j, self.g(j, i));
            }
        }
        r
    }
    fn trace(&self) -> C {
        (0..self.n).fold(ZERO, |s, i| s + self.g(i, i))
    }
    fn maxabs(&self) -> f64 {
        self.a.iter().fold(0.0, |m, x| m.max(x.abs()))
    }
    /// inverse by Gauss-Jordan elimination with partial pivoting
    fn inv(&self) -> M {
        let n = self.n;
        let mut a = self.clone();
        let mut b = M::id(n);
        for c in 0..n {
            let p = (c..n).max_by(|&i, &j| a.g(i, c).abs().partial_cmp(&a.g(j, c).abs()).unwrap()).unwrap();
            for j in 0..n {
                a.a.swap(c * n + j, p * n + j);
                b.a.swap(c * n + j, p * n + j);
            }
            let d = a.g(c, c).inv();
            for j in 0..n {
                a.s(c, j, a.g(c, j) * d);
                b.s(c, j, b.g(c, j) * d);
            }
            for i in 0..n {
                if i != c {
                    let f = a.g(i, c);
                    for j in 0..n {
                        a.s(i, j, a.g(i, j) - f * a.g(c, j));
                        b.s(i, j, b.g(i, j) - f * b.g(c, j));
                    }
                }
            }
        }
        b
    }
}
fn comm(x: &M, y: &M) -> M {
    x.mul(y).sub(&y.mul(x))
}
/// block-diagonal 4x4 matrix diag(a, b) of two 2x2 matrices
fn blk(a: &M, b: &M) -> M {
    let mut m = M::zeros(4);
    for i in 0..2 {
        for j in 0..2 {
            m.s(i, j, a.g(i, j));
            m.s(i + 2, j + 2, b.g(i, j));
        }
    }
    m
}

// ---------------------------------------------------------------- reproducible random numbers
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64* generator
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0 // uniform in [-1, 1)
    }
    fn c(&mut self) -> C {
        C::new(self.f(), self.f())
    }
}

// ---------------------------------------------------------------- Lord's objects
const ETA: [f64; 4] = [1.0, -1.0, -1.0, -1.0];
fn sigma_std() -> [M; 4] {
    [
        M::id(2),
        M::from(2, &[ZERO, ONE, ONE, ZERO]),
        M::from(2, &[ZERO, -I, I, ZERO]),
        M::from(2, &[ONE, ZERO, ZERO, -ONE]),
    ]
}
fn eps() -> M {
    M::from(2, &[ZERO, ONE, -ONE, ZERO])
}
fn sbar(s: &M) -> M {
    eps().mul(&s.tr_()).mul(&eps()).sc(-ONE) // (1.2)
}
fn gam_up(sig: &[M; 4]) -> [M; 4] {
    let mk = |a: usize| {
        let mut m = M::zeros(4);
        let sb = sbar(&sig[a]);
        for i in 0..2 {
            for j in 0..2 {
                m.s(i, j + 2, sig[a].g(i, j));
                m.s(i + 2, j, sb.g(i, j));
            }
        }
        m
    };
    [mk(0), mk(1), mk(2), mk(3)]
}
fn lower(g: &[M; 4]) -> [M; 4] {
    [g[0].sc(C::r(ETA[0])), g[1].sc(C::r(ETA[1])), g[2].sc(C::r(ETA[2])), g[3].sc(C::r(ETA[3]))]
}
/// gamma^{ab} = (gamma^a gamma^b - gamma^b gamma^a)/2
fn pair(g: &[M; 4], a: usize, b: usize) -> M {
    comm(&g[a], &g[b]).sc(C::r(0.5))
}
fn rand_sl2(r: &mut Rng) -> M {
    loop {
        let (a, b, c) = (r.c(), r.c(), r.c());
        if a.abs() > 0.2 {
            let d = (ONE + b * c) * a.inv();
            return M::from(2, &[a, b, c, d]);
        }
    }
}
fn rand_sl2alg(r: &mut Rng) -> M {
    let (p, q, s) = (r.c(), r.c(), r.c());
    M::from(2, &[p, q, s, -p])
}
fn four(l: &M) -> M {
    blk(l, &l.dag().inv())
}
/// a derivative d L4 allowed by L4 = diag(L, (L^dag)^-1): L4 diag(Z, -Z^dag), Z traceless
fn dfour(l4: &M, r: &mut Rng) -> M {
    let z = rand_sl2alg(r);
    l4.mul(&blk(&z, &z.dag().sc(-ONE)))
}
fn conj_sig(s: &M, sig: &[M; 4]) -> [M; 4] {
    let f = |a: usize| s.mul(&sig[a]).mul(&s.dag());
    [f(0), f(1), f(2), f(3)]
}
/// Lambda_nu^mu from (1.8): sum_nu Lambda_nu^mu L sigma^nu L^dag = sigma^mu; returned as lam[nu][mu]
fn lambda_of(l: &M, sig: &[M; 4]) -> [[f64; 4]; 4] {
    // K[nu][rho] = (1/2) tr(L sigma^nu L^dag sigmabar_rho), sigmabar_rho = eta_rho sigmabar^rho
    let mut k = M::zeros(4);
    for nu in 0..4 {
        let x = l.mul(&sig[nu]).mul(&l.dag());
        for rho in 0..4 {
            k.s(nu, rho, x.mul(&sbar(&sig[rho])).trace() * C::r(0.5 * ETA[rho]));
        }
    }
    let ki = k.inv();
    let mut lam = [[0.0; 4]; 4];
    for nu in 0..4 {
        for mu in 0..4 {
            lam[nu][mu] = ki.g(mu, nu).re; // Lambda = (K^-1)^T
        }
    }
    lam
}
fn inv4(m: &[[f64; 4]; 4]) -> [[f64; 4]; 4] {
    let mut x = M::zeros(4);
    for i in 0..4 {
        for j in 0..4 {
            x.s(i, j, C::r(m[i][j]));
        }
    }
    let y = x.inv();
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = y.g(i, j).re;
        }
    }
    r
}

// ---------------------------------------------------------------- reporting
struct Report {
    rows: Vec<(String, String, String, f64, String)>,
}
impl Report {
    fn add(&mut self, id: &str, eq: &str, verdict: &str, res: f64, detail: &str) {
        println!("{:7}{:15}{:44}{:10.2e}  {}", id, eq, verdict, res, detail);
        self.rows.push((id.into(), eq.into(), verdict.into(), res, detail.into()));
    }
}
fn rel(res: f64, scale: f64) -> f64 {
    res / scale.max(1e-300)
}
fn verdict(printed: f64, corrected: Option<f64>, tol: f64) -> String {
    if printed < tol {
        "holds as printed".into()
    } else if printed > 1e-3 {
        match corrected {
            Some(c) if c < tol => "FAILS as printed; holds after correction".into(),
            _ => "FAILS".into(),
        }
    } else {
        "undecided".into()
    }
}

// ---------------------------------------------------------------- polynomial fields in 4 variables
/// a real polynomial of degree <= 2: c0 + c1.x + x.c2.x
#[derive(Clone)]
struct P2 {
    c0: f64,
    c1: [f64; 4],
    c2: [[f64; 4]; 4],
}
impl P2 {
    fn rand(r: &mut Rng, s: f64) -> P2 {
        let mut c2 = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in i..4 {
                c2[i][j] = r.f() * s;
            }
        }
        P2 { c0: r.f() * s, c1: [r.f() * s, r.f() * s, r.f() * s, r.f() * s], c2 }
    }
    fn at(&self, x: &[f64; 4]) -> f64 {
        let mut v = self.c0;
        for i in 0..4 {
            v += self.c1[i] * x[i];
            for j in 0..4 {
                v += self.c2[i][j] * x[i] * x[j];
            }
        }
        v
    }
}
/// five-point central difference of a vector-valued function along coordinate k at the point x
fn d5<F: Fn(&[f64; 4]) -> Vec<f64>>(f: &F, x: &[f64; 4], k: usize, h: f64) -> Vec<f64> {
    let sh = |t: f64| {
        let mut y = *x;
        y[k] += t;
        f(&y)
    };
    let (a, b, c, d) = (sh(-2.0 * h), sh(-h), sh(h), sh(2.0 * h));
    (0..a.len()).map(|i| (a[i] - 8.0 * b[i] + 8.0 * c[i] - d[i]) / (12.0 * h)).collect()
}

fn main() {
    let mut rep = Report { rows: vec![] };
    let mut r = Rng(0x9E3779B97F4A7C15 ^ 19711971);
    let ss = sigma_std();
    let gstd = gam_up(&ss);
    let mv = |m: &M, v: &[C]| -> Vec<C> { (0..4).map(|i| (0..4).fold(ZERO, |s, j| s + m.g(i, j) * v[j])).collect() };

    // ---------------- the restriction on sigma^a(x), and (1.14), (1.16)
    {
        let clifford_res = |g: &[M; 4]| -> f64 {
            let mut res = 0.0_f64;
            for a in 0..4 {
                for b in 0..4 {
                    let e = if a == b { ETA[a] } else { 0.0 };
                    let x = g[a].mul(&g[b]).add(&g[b].mul(&g[a])).sc(C::r(0.5)).sub(&M::id(4).sc(C::r(e)));
                    res = res.max(x.maxabs());
                }
            }
            res
        };
        let s = rand_sl2(&mut r);
        let res = clifford_res(&gam_up(&conj_sig(&s, &ss)));
        let mut hs: Vec<M> = vec![];
        for _ in 0..4 {
            let (p, q, b) = (r.f(), r.f(), r.c());
            hs.push(M::from(2, &[C::r(p), b, b.conj(), C::r(q)]));
        }
        let resh = clifford_res(&gam_up(&[hs[0].clone(), hs[1].clone(), hs[2].clone(), hs[3].clone()]));
        let v = if res < TOL && resh > 1e-3 { "FAILS as stated; holds after restriction" } else { "undecided" };
        rep.add("R1", "(4.2) text", v, resh, &format!("random Hermitian set: Clifford residual {:.2e}; sigma = S sigma_std S^dag: {:.2e}", resh, res));

        let cc = blk(&eps(), &eps().sc(-ONE));
        let mut res = 0.0_f64;
        for a in 0..4 {
            res = res.max(cc.mul(&gstd[a]).mul(&cc.inv()).add(&gstd[a].tr_()).maxabs());
        }
        rep.add("R2", "(1.14)", &verdict(res, None, TOL), res, "C gamma C^-1 = -gamma^T");
        let l = rand_sl2(&mut r);
        let lam = lambda_of(&l, &ss);
        let l4 = four(&l);
        let mut res = 0.0_f64;
        for mu in 0..4 {
            let mut s = M::zeros(4);
            for nu in 0..4 {
                s = s.add(&l4.mul(&gstd[nu]).mul(&l4.inv()).sc(C::r(lam[nu][mu])));
            }
            res = res.max(s.sub(&gstd[mu]).maxabs());
        }
        rep.add("R3", "(1.16)", &verdict(res, None, TOL), res, "Lambda L4 gamma L4^-1 = gamma");
    }

    // ---------------- (4.14): candidate laws for Gamma_a under the Lorentz rotation
    {
        let s = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s, &ss));
        let l0 = rand_sl2(&mut r);
        let li = inv4(&lambda_of(&l0, &ss)); // d'_a = sum_b li[a][b] d_b
        let l4 = four(&s.mul(&l0).mul(&s.inv()));
        let l4i = l4.inv();
        let dl4: Vec<M> = (0..4).map(|_| dfour(&l4, &mut r)).collect();
        let psi: Vec<C> = (0..4).map(|_| r.c()).collect();
        let dpsi: Vec<Vec<C>> = (0..4).map(|_| (0..4).map(|_| r.c()).collect()).collect();
        let gam: Vec<M> = (0..4).map(|_| (0..16).fold(M::zeros(4), |m, k| m.add(&pair(&gu, k / 4, k % 4).sc(r.c())))).collect();
        let lpsi = mv(&l4, &psi);
        let dpsip: Vec<Vec<C>> = (0..4)
            .map(|a| {
                let mut v = vec![ZERO; 4];
                for b in 0..4 {
                    let (t1, t2) = (mv(&dl4[b], &psi), mv(&l4, &dpsi[b]));
                    for i in 0..4 {
                        v[i] = v[i] + (t1[i] + t2[i]) * C::r(li[a][b]);
                    }
                }
                v
            })
            .collect();
        let rhs: Vec<Vec<C>> = (0..4)
            .map(|a| {
                let mut v = vec![ZERO; 4];
                for b in 0..4 {
                    let gp = mv(&gam[b], &psi);
                    let t = mv(&l4, &(0..4).map(|i| dpsi[b][i] - gp[i]).collect::<Vec<C>>());
                    for i in 0..4 {
                        v[i] = v[i] + t[i] * C::r(li[a][b]);
                    }
                }
                v
            })
            .collect();
        let residual = |gp: &Vec<M>| -> f64 {
            let mut m = 0.0_f64;
            for a in 0..4 {
                let t = mv(&gp[a], &lpsi);
                for i in 0..4 {
                    m = m.max((dpsip[a][i] - t[i] - rhs[a][i]).abs());
                }
            }
            m
        };
        let rot = |b: usize| l4.mul(&gam[b]).mul(&l4i);
        let lterm = |b: usize| l4.mul(&l4i.mul(&dl4[b]).mul(&l4i).sc(-ONE)); // L (d_b L^-1)
        let dterm = |b: usize| dl4[b].mul(&l4i); // (d_b L) L^-1
        let sum_li = |a: usize, f: &dyn Fn(usize) -> M| -> M { (0..4).fold(M::zeros(4), |s, b| s.add(&f(b).sc(C::r(li[a][b])))) };
        let printed_old: Vec<M> = (0..4).map(|a| sum_li(a, &rot).add(&lterm(a))).collect();
        let printed_new: Vec<M> = (0..4).map(|a| sum_li(a, &|b| rot(b).add(&lterm(b)))).collect();
        let corrected: Vec<M> = (0..4).map(|a| sum_li(a, &|b| rot(b).add(&dterm(b)))).collect();
        let (r1, r2, r3) = (residual(&printed_old), residual(&printed_new), residual(&corrected));
        rep.add("R4", "(4.14)", &verdict(r1.min(r2), Some(r3), TOL), r1.min(r2),
            &format!("printed (old d_a) {:.2e}; printed (new d'_a) {:.2e}; corrected +(d'_a L)L^-1 {:.2e}", r1, r2, r3));
    }

    // ---------------- (4.31): local change of representation
    {
        let s0 = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s0, &ss));
        let s4 = four(&rand_sl2(&mut r));
        let s4i = s4.inv();
        let ds: Vec<M> = (0..4).map(|_| dfour(&s4, &mut r)).collect();
        let psi: Vec<C> = (0..4).map(|_| r.c()).collect();
        let dpsi: Vec<Vec<C>> = (0..4).map(|_| (0..4).map(|_| r.c()).collect()).collect();
        let gam: Vec<M> = (0..4).map(|_| (0..16).fold(M::zeros(4), |m, k| m.add(&pair(&gu, k / 4, k % 4).sc(r.c())))).collect();
        let res = |sign: f64| -> f64 {
            // sign = +1: corrected +(d S) S^-1 ; sign = -1: printed + S d S^-1 = -(d S) S^-1
            let mut m = 0.0_f64;
            for a in 0..4 {
                let gp = s4.mul(&gam[a]).mul(&s4i).add(&ds[a].mul(&s4i).sc(C::r(sign)));
                let (l1, l2, l3) = (mv(&ds[a], &psi), mv(&s4, &dpsi[a]), mv(&gp, &mv(&s4, &psi)));
                let gpsi = mv(&gam[a], &psi);
                let rhs = mv(&s4, &(0..4).map(|i| dpsi[a][i] - gpsi[i]).collect::<Vec<C>>());
                for i in 0..4 {
                    m = m.max((l1[i] + l2[i] - l3[i] - rhs[i]).abs());
                }
            }
            m
        };
        let (rp, rc) = (res(-1.0), res(1.0));
        rep.add("R5", "(4.31)", &verdict(rp, Some(rc), TOL), rp, &format!("printed +S d_a S^-1 {:.2e}; corrected +(d_a S)S^-1 {:.2e}", rp, rc));
    }

    // ---------------- (4.15) inversion, (4.32) coefficient, (4.19), (4.20), (4.24)
    {
        let gcoup = 1.3;
        let s0 = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s0, &ss));
        let gl = lower(&gu);
        let mut a = [[[ZERO; 4]; 4]; 4]; // a_{abc}, antisymmetric in b, c
        for i in 0..4 {
            for b in 0..4 {
                for c in (b + 1)..4 {
                    let v = r.c();
                    a[i][b][c] = v;
                    a[i][c][b] = -v;
                }
            }
        }
        let gam: Vec<M> = (0..4)
            .map(|i| (0..16).fold(M::zeros(4), |m, k| m.add(&pair(&gu, k / 4, k % 4).sc(a[i][k / 4][k % 4] * C::r(0.5 * gcoup)))))
            .collect();
        let mut res = 0.0_f64;
        for i in 0..4 {
            for d in 0..4 {
                for e in 0..4 {
                    let p = pair(&gl, d, e).mul(&gam[i]).trace() * C::r(-1.0 / (4.0 * gcoup));
                    res = res.max((p - a[i][d][e]).abs());
                }
            }
        }
        rep.add("R6", "(4.15) inv.", &verdict(res, None, TOL), res, "a_ade = -(1/(4g)) tr(gamma_de Gamma_a)");

        // (4.32): with the corrected (4.31), fit c in delta a_ibc = c tr[gamma'_bc (d_i S) S^-1]
        let s4 = four(&rand_sl2(&mut r));
        let s4i = s4.inv();
        let ds: Vec<M> = (0..4).map(|_| dfour(&s4, &mut r)).collect();
        let gln = [s4.mul(&gl[0]).mul(&s4i), s4.mul(&gl[1]).mul(&s4i), s4.mul(&gl[2]).mul(&s4i), s4.mul(&gl[3]).mul(&s4i)];
        let (mut num, mut den) = (ZERO, 0.0);
        let mut pairs_db = vec![];
        for i in 0..4 {
            let gp = s4.mul(&gam[i]).mul(&s4i).add(&ds[i].mul(&s4i));
            for b in 0..4 {
                for c in 0..4 {
                    let delta = pair(&gln, b, c).mul(&gp).trace() * C::r(-1.0 / (4.0 * gcoup)) - a[i][b][c];
                    let basis = pair(&gln, b, c).mul(&ds[i]).mul(&s4i).trace();
                    num = num + delta * basis.conj();
                    den += basis.abs().powi(2);
                    pairs_db.push((delta, basis));
                }
            }
        }
        let cfit = C::new(num.re / den, num.im / den);
        let fit_res = pairs_db.iter().fold(0.0_f64, |m, (d, b)| m.max((*d - cfit * *b).abs()));
        // printed: delta a = -(1/g) tr[gamma (S d S^-1)] = +(1/g) tr[gamma (d S) S^-1]
        let (printed_c, corr_c) = (1.0 / gcoup, -1.0 / (4.0 * gcoup));
        let (rp, rcor) = ((cfit - C::r(printed_c)).abs(), (cfit - C::r(corr_c)).abs().max(fit_res));
        rep.add("R7", "(4.32)", &verdict(rp, Some(rcor), TOL), rp,
            &format!("fitted coefficient of tr[gamma_bc (d_a S)S^-1] = {:.10} {:+.1e}i (fit residual {:.1e}); printed means +1/g = {:.10}; correct -1/(4g) = {:.10}", cfit.re, cfit.im, fit_res, printed_c, corr_c));

        // (4.19), (4.20), (4.24) with d_a gamma_b = [Y_a, gamma_b]
        let y: Vec<M> = (0..4)
            .map(|_| {
                let z = rand_sl2alg(&mut r);
                four(&s0).mul(&blk(&z, &z.dag().sc(-ONE))).mul(&four(&s0).inv())
            })
            .collect();
        let mut csol = [[[ZERO; 4]; 4]; 4]; // [b][a][e] = C_ba^e
        let mut res19 = 0.0_f64;
        for i in 0..4 {
            for b in 0..4 {
                let x = comm(&y[i], &gl[b]).sub(&comm(&gam[i], &gl[b]));
                for e in 0..4 {
                    csol[b][i][e] = x.mul(&gu[e]).trace() * C::r(0.25);
                }
                let recon = (0..4).fold(M::zeros(4), |m, e| m.add(&gl[e].sc(csol[b][i][e])));
                res19 = res19.max(x.sub(&recon).maxabs());
            }
        }
        rep.add("R8", "(4.19)", &verdict(res19, None, TOL), res19, "C chosen so that D_a gamma_b = 0");
        let (mut rp20, mut rc20, mut r24) = (0.0_f64, 0.0_f64, 0.0_f64);
        for b in 0..4 {
            for i in 0..4 {
                for e in 0..4 {
                    let tr = comm(&y[i], &gl[b]).mul(&gu[e]).trace();
                    let ae = a[i][b][e] * C::r(ETA[e]); // a_ib^e
                    rp20 = rp20.max((csol[b][i][e] - (ae * C::r(gcoup) + tr * C::r(0.5))).abs());
                    rc20 = rc20.max((csol[b][i][e] - (ae * C::r(2.0 * gcoup) + tr * C::r(0.25))).abs());
                    r24 = r24.max((csol[b][i][e] * C::r(ETA[e]) + csol[e][i][b] * C::r(ETA[b])).abs());
                }
            }
        }
        rep.add("R9", "(4.20)", &verdict(rp20, Some(rc20), TOL), rp20, &format!("printed g a + (1/2)tr {:.2e}; corrected 2 g a + (1/4)tr {:.2e}", rp20, rc20));
        rep.add("R10", "(4.24)", &verdict(r24, None, TOL), r24, "C_bae = -C_eab");
    }

    // ---------------- (4.21)-(4.23): the non-tensor term under the Lorentz rotation
    {
        let s = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s, &ss));
        let gl = lower(&gu);
        let l0 = rand_sl2(&mut r);
        let li = inv4(&lambda_of(&l0, &ss));
        let l4 = four(&s.mul(&l0).mul(&s.inv()));
        let l4i = l4.inv();
        let dl: Vec<M> = (0..4).map(|_| dfour(&l4, &mut r)).collect();
        let (mut rp, mut rc) = (0.0_f64, 0.0_f64);
        for a in 0..4 {
            for b in 0..4 {
                for e in 0..4 {
                    let gbe = comm(&gl[b], &gu[e]).sc(C::r(0.5));
                    let exact = (0..4).fold(ZERO, |sm, f| sm + comm(&dl[f].mul(&l4i), &gl[b]).mul(&gu[e]).trace() * C::r(0.5 * li[a][f]));
                    let corrected = (0..4).fold(ZERO, |sm, f| sm + gbe.mul(&dl[f]).mul(&l4i).trace() * C::r(li[a][f]));
                    let printed = gbe.mul(&l4.mul(&l4i.mul(&dl[a]).mul(&l4i).sc(-ONE))).trace() * C::r(0.5);
                    rp = rp.max((exact - printed).abs());
                    rc = rc.max((exact - corrected).abs());
                }
            }
        }
        rep.add("R11", "(4.23)", &verdict(rp, Some(rc), TOL), rp, &format!("printed +(1/2)tr[gamma_b^e L d_a L^-1] {:.2e}; corrected (L^-1)_a^f tr[gamma_b^e (d_f L)L^-1] {:.2e}", rp, rc));
    }

    // ---------------- (4.45),(4.46),(4.50),(4.51): an arbitrary quadratic connection (real)
    {
        let gp: Vec<P2> = (0..64).map(|_| P2::rand(&mut r, 0.5)).collect();
        let gam = |x: &[f64; 4]| -> Vec<f64> { gp.iter().map(|p| p.at(x)).collect() }; // index m*16+n*4+r
        let gi = |m: usize, n: usize, rr: usize| m * 16 + n * 4 + rr;
        let h = 1e-2;
        let riem = |x: &[f64; 4]| -> Vec<f64> {
            let g = gam(x);
            let dg: Vec<Vec<f64>> = (0..4).map(|k| d5(&gam, x, k, h)).collect();
            let mut out = vec![0.0; 256];
            for m in 0..4 {
                for n in 0..4 {
                    for rr in 0..4 {
                        for s in 0..4 {
                            let mut v = dg[n][gi(rr, m, s)] - dg[m][gi(rr, n, s)];
                            for l in 0..4 {
                                v += g[gi(rr, m, l)] * g[gi(l, n, s)] - g[gi(rr, n, l)] * g[gi(l, m, s)];
                            }
                            out[m * 64 + n * 16 + rr * 4 + s] = v;
                        }
                    }
                }
            }
            out
        };
        let tor = |x: &[f64; 4]| -> Vec<f64> {
            let g = gam(x);
            let mut out = vec![0.0; 64];
            for m in 0..4 {
                for n in 0..4 {
                    for rr in 0..4 {
                        out[gi(m, n, rr)] = g[gi(m, n, rr)] - g[gi(n, m, rr)];
                    }
                }
            }
            out
        };
        let x0 = [0.0; 4];
        let (g0, rr0, t0) = (gam(&x0), riem(&x0), tor(&x0));
        let vp: Vec<P2> = (0..4).map(|_| P2::rand(&mut r, 0.7)).collect();
        let vfun = |y: &[f64; 4]| -> Vec<f64> { vp.iter().map(|p| p.at(y)).collect() };
        let dv = |x: &[f64; 4]| -> Vec<f64> {
            let g = gam(x);
            let v = vfun(x);
            let mut out = vec![0.0; 16];
            for n in 0..4 {
                let dvn = d5(&vfun, x, n, h);
                for rr in 0..4 {
                    let mut s = dvn[rr];
                    for sg in 0..4 {
                        s -= g[gi(rr, n, sg)] * v[sg];
                    }
                    out[n * 4 + rr] = s;
                }
            }
            out
        };
        let dv0 = dv(&x0);
        let ddv: Vec<Vec<f64>> = (0..4).map(|m| d5(&dv, &x0, m, h)).collect();
        let v0 = vfun(&x0);
        let (mut res, mut scale) = (0.0_f64, 0.0_f64);
        for m in 0..4 {
            for n in 0..4 {
                for rr in 0..4 {
                    let covd = |mm: usize, nn: usize| -> f64 {
                        let mut s = ddv[mm][nn * 4 + rr];
                        for sg in 0..4 {
                            s -= g0[gi(nn, mm, sg)] * dv0[sg * 4 + rr] + g0[gi(rr, mm, sg)] * dv0[nn * 4 + sg];
                        }
                        s
                    };
                    let lhs = covd(m, n) - covd(n, m);
                    let rhs: f64 = (0..4).map(|s| rr0[m * 64 + n * 16 + rr * 4 + s] * v0[s] + t0[gi(m, n, s)] * dv0[s * 4 + rr]).sum();
                    res = res.max((lhs - rhs).abs());
                    scale = scale.max(lhs.abs());
                }
            }
        }
        rep.add("R12", "(4.45),(4.46)", &verdict(rel(res, scale), None, TOL_FD), rel(res, scale), "commutator on a covector, arbitrary connection");
        let dr: Vec<Vec<f64>> = (0..4).map(|l| d5(&riem, &x0, l, h)).collect();
        let dt: Vec<Vec<f64>> = (0..4).map(|l| d5(&tor, &x0, l, h)).collect();
        let ri = |m: usize, n: usize, rr: usize, s: usize| m * 64 + n * 16 + rr * 4 + s;
        let cov_r = |l: usize, m: usize, n: usize, rr: usize, s: usize| -> f64 {
            let mut v = dr[l][ri(m, n, rr, s)];
            for p in 0..4 {
                v -= g0[gi(m, l, p)] * rr0[ri(p, n, rr, s)] + g0[gi(n, l, p)] * rr0[ri(m, p, rr, s)] + g0[gi(rr, l, p)] * rr0[ri(m, n, p, s)]
                    - g0[gi(p, l, s)] * rr0[ri(m, n, rr, p)];
            }
            v
        };
        let cov_t = |l: usize, m: usize, n: usize, rr: usize| -> f64 {
            let mut v = dt[l][gi(m, n, rr)];
            for p in 0..4 {
                v -= g0[gi(m, l, p)] * t0[gi(p, n, rr)] + g0[gi(n, l, p)] * t0[gi(m, p, rr)] - g0[gi(p, l, rr)] * t0[gi(m, n, p)];
            }
            v
        };
        let (mut r50p, mut r50c, mut s50, mut r51p, mut r51c, mut s51) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for l in 0..4 {
            for m in 0..4 {
                for n in 0..4 {
                    for s in 0..4 {
                        for rr in 0..4 {
                            let lhs = cov_r(l, m, n, rr, s) + cov_r(m, n, l, rr, s) + cov_r(n, l, m, rr, s);
                            let tr_: f64 = (0..4)
                                .map(|a| t0[gi(l, m, a)] * rr0[ri(n, a, rr, s)] + t0[gi(m, n, a)] * rr0[ri(l, a, rr, s)] + t0[gi(n, l, a)] * rr0[ri(m, a, rr, s)])
                                .sum();
                            r50p = r50p.max((lhs + tr_).abs());
                            r50c = r50c.max((lhs - tr_).abs());
                            s50 = s50.max(lhs.abs());
                        }
                        let lhs51 = rr0[ri(l, m, n, s)] + rr0[ri(m, n, l, s)] + rr0[ri(n, l, m, s)];
                        let tt: f64 = (0..4)
                            .map(|a| t0[gi(l, m, a)] * t0[gi(n, a, s)] + t0[gi(m, n, a)] * t0[gi(l, a, s)] + t0[gi(n, l, a)] * t0[gi(m, a, s)])
                            .sum();
                        let dts = cov_t(l, m, n, s) + cov_t(m, n, l, s) + cov_t(n, l, m, s);
                        r51p = r51p.max((lhs51 + dts + tt).abs());
                        r51c = r51c.max((lhs51 - dts - tt).abs());
                        s51 = s51.max(lhs51.abs());
                    }
                }
            }
        }
        rep.add("R13", "(4.50)", &verdict(rel(r50p, s50), Some(rel(r50c, s50)), TOL_FD), rel(r50p, s50),
            &format!("printed sign {:.2e}; opposite sign {:.2e}", rel(r50p, s50), rel(r50c, s50)));
        rep.add("R14", "(4.51)", &verdict(rel(r51p, s51), Some(rel(r51c, s51)), TOL_FD), rel(r51p, s51),
            &format!("printed sign {:.2e}; opposite sign {:.2e}", rel(r51p, s51), rel(r51c, s51)));
    }

    // ---------------- (4.43) and (4.48): a frame h(x), and C(x) or a(x); the affine connection of (4.37)
    {
        let hp: Vec<P2> = (0..16).map(|_| P2::rand(&mut r, 0.08)).collect();
        let hmat = |x: &[f64; 4]| -> [[f64; 4]; 4] {
            let mut m = [[0.0; 4]; 4];
            for a in 0..4 {
                for mu in 0..4 {
                    m[a][mu] = (if a == mu { 1.0 } else { 0.0 }) + hp[a * 4 + mu].at(x);
                }
            }
            m
        };
        let hvec = |x: &[f64; 4]| -> Vec<f64> { hmat(x).iter().flatten().copied().collect() };
        let h = 1e-3;
        // Gamma_{mu nu}^rho = h^b_mu h^a_nu (C_ba^e h_e^rho - h_a^l partial_l h_b^rho); c[b*16+a*4+e] = C_{bae}
        let gamma_aff = |x: &[f64; 4], cfun: &dyn Fn(&[f64; 4]) -> Vec<f64>| -> Vec<f64> {
            let hm = hmat(x);
            let hi = inv4(&hm); // hi[mu][a] = h^a_mu
            let dh: Vec<Vec<f64>> = (0..4).map(|l| d5(&hvec, x, l, h)).collect();
            let c = cfun(x);
            let mut out = vec![0.0; 64];
            for m in 0..4 {
                for n in 0..4 {
                    for rr in 0..4 {
                        let mut s = 0.0;
                        for a in 0..4 {
                            for b in 0..4 {
                                let mut inner = 0.0;
                                for e in 0..4 {
                                    inner += c[b * 16 + a * 4 + e] * ETA[e] * hm[e][rr];
                                }
                                for l in 0..4 {
                                    inner -= hm[a][l] * dh[l][b * 4 + rr];
                                }
                                s += hi[m][b] * hi[n][a] * inner;
                            }
                        }
                        out[m * 16 + n * 4 + rr] = s;
                    }
                }
            }
            out
        };
        let cp: Vec<P2> = (0..64).map(|_| P2::rand(&mut r, 0.3)).collect();
        let cfun = |x: &[f64; 4]| -> Vec<f64> {
            let mut c = vec![0.0; 64];
            for b in 0..4 {
                for a in 0..4 {
                    for e in (b + 1)..4 {
                        let v = cp[b * 16 + a * 4 + e].at(x);
                        c[b * 16 + a * 4 + e] = v;
                        c[e * 16 + a * 4 + b] = -v;
                    }
                }
            }
            c
        };
        let x0 = [0.0; 4];
        let g0 = gamma_aff(&x0, &cfun);
        let gdn = |x: &[f64; 4]| -> Vec<f64> {
            let hm = hmat(x);
            let mut gup = [[0.0; 4]; 4];
            for m in 0..4 {
                for n in 0..4 {
                    for a in 0..4 {
                        gup[m][n] += hm[a][m] * ETA[a] * hm[a][n];
                    }
                }
            }
            inv4(&gup).iter().flatten().copied().collect()
        };
        let gd0 = gdn(&x0);
        let dgd: Vec<Vec<f64>> = (0..4).map(|l| d5(&gdn, &x0, l, h)).collect();
        let gup0 = inv4(&{
            let mut m = [[0.0; 4]; 4];
            for i in 0..4 {
                for j in 0..4 {
                    m[i][j] = gd0[i * 4 + j];
                }
            }
            m
        });
        let (mut rc, mut r43, mut r43o, mut sc) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for n in 0..4 {
            for rr in 0..4 {
                for s in 0..4 {
                    let mut v = dgd[n][rr * 4 + s];
                    for l in 0..4 {
                        v -= g0[rr * 16 + n * 4 + l] * gd0[l * 4 + s] + g0[s * 16 + n * 4 + l] * gd0[rr * 4 + l];
                    }
                    rc = rc.max(v.abs());
                }
            }
        }
        let tl = |a: usize, b: usize, c: usize| -> f64 { (0..4).map(|l| (g0[a * 16 + b * 4 + l] - g0[b * 16 + a * 4 + l]) * gd0[l * 4 + c]).sum() };
        for m in 0..4 {
            for n in 0..4 {
                for rr in 0..4 {
                    let sym = 0.5 * (g0[m * 16 + n * 4 + rr] + g0[n * 16 + m * 4 + rr]);
                    let (mut p, mut o) = (0.0, 0.0);
                    for s in 0..4 {
                        let ch = dgd[n][s * 4 + m] + dgd[m][n * 4 + s] - dgd[s][m * 4 + n];
                        p += 0.5 * gup0[rr][s] * (ch + tl(n, s, m) + tl(m, s, n));
                        o += 0.5 * gup0[rr][s] * (ch - tl(n, s, m) - tl(m, s, n));
                    }
                    r43 = r43.max((sym - p).abs());
                    r43o = r43o.max((sym - o).abs());
                    sc = sc.max(sym.abs());
                }
            }
        }
        rep.add("R15", "(4.43) text", &verdict(rc, None, TOL_FD), rc, "D_mu g_{rho sigma} = 0 for C skew");
        rep.add("R16", "(4.43)", &verdict(rel(r43, sc), Some(rel(r43o, sc)), TOL_FD), rel(r43, sc),
            &format!("printed torsion terms {:.2e}; opposite sign {:.2e}", rel(r43, sc), rel(r43o, sc)));

        // (4.48): gamma constant, a(x) random, Gamma_a = (1/2) g a_abc gamma^{bc}, C_{bae} = factor g a_{abe}
        let gcoup = 0.7;
        let ap: Vec<P2> = (0..64).map(|_| P2::rand(&mut r, 0.3)).collect();
        let afun = |x: &[f64; 4]| -> Vec<f64> {
            let mut a = vec![0.0; 64];
            for i in 0..4 {
                for b in 0..4 {
                    for c in (b + 1)..4 {
                        let v = ap[i * 16 + b * 4 + c].at(x);
                        a[i * 16 + b * 4 + c] = v;
                        a[i * 16 + c * 4 + b] = -v;
                    }
                }
            }
            a
        };
        let pairs: Vec<M> = (0..16).map(|k| pair(&gstd, k / 4, k % 4)).collect();
        let gsp = |x: &[f64; 4]| -> Vec<f64> {
            let a = afun(x);
            let hi = inv4(&hmat(x));
            let mut out = vec![0.0; 4 * 32];
            for mu in 0..4 {
                let mut m = M::zeros(4);
                for i in 0..4 {
                    let gi_ = (0..16).fold(M::zeros(4), |acc, k| acc.add(&pairs[k].sc(C::r(0.5 * gcoup * a[i * 16 + k]))));
                    m = m.add(&gi_.sc(C::r(hi[mu][i])));
                }
                for k in 0..16 {
                    out[mu * 32 + 2 * k] = m.a[k].re;
                    out[mu * 32 + 2 * k + 1] = m.a[k].im;
                }
            }
            out
        };
        let tomat = |v: &[f64], mu: usize| -> M { M { n: 4, a: (0..16).map(|k| C::new(v[mu * 32 + 2 * k], v[mu * 32 + 2 * k + 1])).collect() } };
        let gs0 = gsp(&x0);
        let dgs: Vec<Vec<f64>> = (0..4).map(|l| d5(&gsp, &x0, l, h)).collect();
        let fmn = |m: usize, n: usize| -> M { tomat(&dgs[n], m).sub(&tomat(&dgs[m], n)).add(&comm(&tomat(&gs0, m), &tomat(&gs0, n))) };
        let hm0 = hmat(&x0);
        let kfit = |factor: f64| -> (f64, f64) {
            let cf = |x: &[f64; 4]| -> Vec<f64> {
                let a = afun(x);
                let mut c = vec![0.0; 64];
                for b in 0..4 {
                    for i in 0..4 {
                        for e in 0..4 {
                            c[b * 16 + i * 4 + e] = factor * gcoup * a[i * 16 + b * 4 + e];
                        }
                    }
                }
                c
            };
            let gaff = |x: &[f64; 4]| gamma_aff(x, &cf);
            let ga0 = gaff(&x0);
            let dga: Vec<Vec<f64>> = (0..4).map(|l| d5(&gaff, &x0, l, h)).collect();
            let (mut num, mut den) = (0.0, 0.0);
            let mut terms = vec![];
            for m in 0..4 {
                for n in 0..4 {
                    let mut comb = M::zeros(4);
                    for al in 0..4 {
                        for be in 0..4 {
                            let mut rl = 0.0;
                            for s in 0..4 {
                                let mut rv = dga[n][al * 16 + m * 4 + s] - dga[m][al * 16 + n * 4 + s];
                                for l in 0..4 {
                                    rv += ga0[al * 16 + m * 4 + l] * ga0[l * 16 + n * 4 + s] - ga0[al * 16 + n * 4 + l] * ga0[l * 16 + m * 4 + s];
                                }
                                rl += rv * gd0[s * 4 + be];
                            }
                            let gab = (0..16).fold(M::zeros(4), |acc, k| acc.add(&pairs[k].sc(C::r(hm0[k / 4][al] * hm0[k % 4][be]))));
                            comb = comb.add(&gab.sc(C::r(rl)));
                        }
                    }
                    let f = fmn(m, n);
                    for k in 0..16 {
                        num += f.a[k].re * comb.a[k].re + f.a[k].im * comb.a[k].im;
                        den += comb.a[k].abs().powi(2);
                    }
                    terms.push((f, comb));
                }
            }
            let k = num / den;
            let res = terms.iter().fold(0.0_f64, |mx, (f, c)| mx.max(f.sub(&c.sc(C::r(k))).maxabs()));
            let scale = terms.iter().fold(0.0_f64, |mx, (f, _)| mx.max(f.maxabs()));
            (k, res / scale)
        };
        let (kc, rcor) = kfit(2.0);
        let (kp, rpr) = kfit(1.0);
        let v = if rcor < TOL_FD && (kc - 0.5).abs() > 1e-3 {
            "FAILS as printed; holds after correction"
        } else if rcor < TOL_FD {
            "holds as printed"
        } else {
            "undecided"
        };
        rep.add("R17", "(4.48)", v, (kc - 0.5).abs(),
            &format!("with C = 2 g a: best k = {:.10} (relative residual {:.1e}); with the printed C = g a: best k = {:.6}, relative residual {:.2e} (no exact k)", kc, rcor, kp, rpr));
    }

    // ---------------- write the table
    let mut out = String::from("id\tequation\tverdict\trelative_residual\tdetail\n");
    for (id, eq, v, res, d) in &rep.rows {
        let _ = writeln!(out, "{}\t{}\t{}\t{:.3e}\t{}", id, eq, v, res, d);
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/lord/checks_rust.tsv");
    std::fs::write(path, out).expect("cannot write the report");
    println!("written reports/lord/checks_rust.tsv with {} checks", rep.rows.len());
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN lord_check_rust -->
Execution record of the program `lord_check_rust`:

```
program         lord_check_rust
language        Rust
command         cd code/rust/lord_check && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T13:35:33Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    18
output sha256   f2e53e90c059026d3989b95165b8cce7f1938460d600d9ef09dcb9157f5f3a4f
```

Complete output of this execution (standard output and error output):

~~~~
R1     (4.2) text     FAILS as stated; holds after restriction        1.03e0  random Hermitian set: Clifford residual 1.03e0; sigma = S sigma_std S^dag: 2.22e-16
R2     (1.14)         holds as printed                                0.00e0  C gamma C^-1 = -gamma^T
R3     (1.16)         holds as printed                              8.65e-16  Lambda L4 gamma L4^-1 = gamma
R4     (4.14)         FAILS as printed; holds after correction        9.11e1  printed (old d_a) 9.11e1; printed (new d'_a) 1.80e2; corrected +(d'_a L)L^-1 2.06e-11
R5     (4.31)         FAILS as printed; holds after correction        7.37e0  printed +S d_a S^-1 7.37e0; corrected +(d_a S)S^-1 1.07e-14
R6     (4.15) inv.    holds as printed                              4.97e-16  a_ade = -(1/(4g)) tr(gamma_de Gamma_a)
R7     (4.32)         FAILS as printed; holds after correction       9.62e-1  fitted coefficient of tr[gamma_bc (d_a S)S^-1] = -0.1923076923 +8.8e-17i (fit residual 1.1e-15); printed means +1/g = 0.7692307692; correct -1/(4g) = -0.1923076923
R8     (4.19)         holds as printed                              1.99e-15  C chosen so that D_a gamma_b = 0
R9     (4.20)         FAILS as printed; holds after correction        2.71e0  printed g a + (1/2)tr 2.71e0; corrected 2 g a + (1/4)tr 1.90e-15
R10    (4.24)         holds as printed                              1.26e-15  C_bae = -C_eab
R11    (4.23)         FAILS as printed; holds after correction        8.69e1  printed +(1/2)tr[gamma_b^e L d_a L^-1] 8.69e1; corrected (L^-1)_a^f tr[gamma_b^e (d_f L)L^-1] 9.58e-14
R12    (4.45),(4.46)  holds as printed                              2.35e-13  commutator on a covector, arbitrary connection
R13    (4.50)         holds as printed                              4.55e-13  printed sign 4.55e-13; opposite sign 2.00e0
R14    (4.51)         FAILS as printed; holds after correction        2.00e0  printed sign 2.00e0; opposite sign 8.71e-15
R15    (4.43) text    holds as printed                              3.28e-13  D_mu g_{rho sigma} = 0 for C skew
R16    (4.43)         holds as printed                              5.75e-13  printed torsion terms 5.75e-13; opposite sign 2.13e0
R17    (4.48)         FAILS as printed; holds after correction       2.50e-1  with C = 2 g a: best k = 0.2500000000 (relative residual 2.5e-12); with the printed C = g a: best k = 0.492588, relative residual 7.10e-2 (no exact k)
written reports/lord/checks_rust.tsv with 17 checks
~~~~
<!-- GQ:END -->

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

1. **Lord's Sections 2, 3 and 5** were read and are summarized in the document; no equation of them was checked by a
   program. The document uses from them only the standard statement that the free field of spin 2 obeys the linearized
   Einstein equations.
2. **Section 4.6 of the document** (Lord's [4.26] to [4.29]) rests on the equivalence, in flat space-time, between the
   spinor and the tensor form of the field of spin 2, which is Lord's Section 2; the programs checked only the identities
   that allow the ordinary derivations to be replaced by the generalized ones.
3. **What a check proves.** The Wolfram programs test each equation in exact arithmetic for fields chosen at random
   (with a fixed seed) among polynomials; the Rust program tests it in floating-point arithmetic for other random fields.
   An equation that fails for one such choice is false as a general statement. An equation that holds for the random
   choice is not thereby proved for all fields; the document therefore also gives the derivation of each corrected
   equation by hand, and the agreement of derivation, exact check and independent numerical check is the evidence.
4. **The reading of the scan.** The paper was read from page images, by the assistant; no optical character recognition
   was relied on for the equations. A symbol misread from the scan would appear as a false "fails as printed". On
   5 December 2026 the pages 433 to 438 of the paper, which contain Section 4, were therefore read a second time from
   images at 200 dots per inch, and the equations [4.14] and [4.37] at 400 dots per inch. Every equation that the
   document reports as failing was found printed as the document says, with one exception that does not change a
   verdict: version 1 of the document had written the right side of the printed [4.14] with $\Gamma_b$, which is what is
   meant, where the page has $\Gamma_a$. The second reading found two more index misprints of the same harmless kind (in
   the parenthesis of [4.12] and in the first term of [4.37]). The reading remains that of one reader; a person who
   holds the paper should confirm it before the list of Section 5 is published.
5. **Section 6 of the document** is written from knowledge of the literature, not from the cited works.

## 8. Corrections and incidents

| date (UTC) | what happened | what was done |
|:--|:--|:--|
| 4 December 2026 | **a program exceeded the time limit of 360 seconds.** The first version of `check_lord_part2.wls` represented the fields by polynomials and inverted matrices of polynomials, which produced very large rational functions; it had printed nothing after 360 seconds. The command was `time timeout 360 wolframscript -file code/wolfram/check_lord_part2.wls`. The stop signal of `timeout` did not end the Wolfram kernel, which was found still running after 7 minutes and 3 seconds and was ended by hand | as the rules of the project require: the run was abandoned without any result being claimed from it; a provenance note and a handoff note were written for the incident; the author was told. The program was then rewritten so that every quantity is a polynomial truncated at total degree 3 about the origin (only the values of the fields and of their first three derivatives at the origin enter the identities), which finishes in about 18 seconds. Long programs are since run with a kill signal ten seconds after the stop signal |
| 4 December 2026 | an error of the checker: the first version of check S4-21 used a matrix $G$ built as a derivative of functions, which does not satisfy the condition [4.41] when the derivations do not commute, and reported a failure that was not Lord's | the check was replaced by the exact identity for the transformed commutator coefficients that is printed in Section 4.8 of the document |
| 4 December 2026 | a draft of the first program inserted metric factors into Lord's [4.15] that are not there | removed before the first run |
| 5 December 2026 | **deviation from rule 0 of the project.** The rule requires the applications WolframScript and Wolfram of the folder `/Applications`. The command `wolframscript` belongs to the first, but by default it started the kernel of a second Wolfram installation in the home folder of the computer; the three Wolfram programs of this document had been run on that kernel | a script that names the required kernel explicitly; a test at the top of each Wolfram program that stops it on any other kernel; all three programs run again on the required kernel: the tables they write were identical, byte for byte, to those written before |
| 5 December 2026 | version 1 of the document sent the reader to other documents of the project in three places and to a separate note for the incident of 4 December | version 2 states in place what is needed and mentions no other document; it prints the programs and their outputs in an appendix |
| 5 December 2026 | the second reading of the scan (Section 7, point 4) showed that version 1 had silently written $\Gamma_b$ in its transcription of the printed [4.14], where the page has $\Gamma_a$ | version 2 gives the printed form exactly and names the index misprint; it also records the two other index misprints found |
| 5 December 2026 | version 1 quoted four short phrases of the paper | version 2 keeps one (five words) and paraphrases the others |
| 5 December 2026 | in the output of `check_lord_part2.wls` the verdict of check S4-30 was longer than its column and ran into the next column | the column was widened; the verdicts did not change |

**The letters of the document (rule 8 of the project), 5 December 2026.** Rule 8 of the project asks that no symbol
stand for two different objects anywhere in the project. To apply it to this document, a program of the project
(`manuscript_symbols.py`, printed below) listed every letter of the mathematics of the document: each Greek letter, each
Latin letter in a special font and each italic Latin letter, with the accents and signs in front of it, its labels, its
subscripts and its superscripts, and, for a letter that stands inside a subscript or a superscript, the symbol that
carries it. The list was read letter by letter against the registry of the symbols of the project, and every letter
that stood for a second thing was changed: Lord's two $2\times2$ matrices are $S_{\rm Lord}$ and $L_{\rm Lord}$; the coefficients of his Lorentz transformation are entries of the Lorentz matrix $\mathsf L$ (they had the letter of the cosmological constant); the two halves of a Dirac spinor are $\psi_{\rm L}$, $\psi_{\rm R}$ (they had the letters of a scalar field and of the anomalous density); his fifth matrix, his Levi-Civita symbol, his field tensors and his sources carry the label Lord; the indices are $\mu,\nu,\rho,\kappa,\lambda$ and $I,J,K,L$ only, with primes where more are needed; the Dirac indices are $a_1,a_2,\dots$ and $b$; some letters used once (a second unit bi-quaternion, a general matrix, new coordinates, a random frame, the entries of a matrix, a fitted coefficient, the spin) were replaced or removed. The document says the same in the note of its version 3, in
the section that says how its results were obtained; that note quotes the former letters, which is why some of them
still stand in the list below. Formulas that are printed in Lord's paper are still quoted in his own letters where the document, or this file, reports a misprint; the document says so in its Section 1, and these letters stand in the list as well. No statement and no number of the document changed.

**A fault of the first form of that program, said plainly.** The program was first written, on the same day, for the
manuscript of the project. In that form it listed an italic Latin letter only if no other letter stood directly in front
of it or behind it, and it did not list the letters inside subscripts and superscripts at all, although its description
claimed more. The assistant found this when it applied the program to the earlier documents of the project: a letter
that it had just read in a formula was missing from the list. The program was completed, and all lists were made and
read again; the list below is that of the completed program.

The list of the letters of the document as it now is (the file `reports/symbols/S7_Lord_gauge_theory.txt`, written by the program):

<!-- GQ:FILE reports/symbols/S7_Lord_gauge_theory.txt -->
File `reports/symbols/S7_Lord_gauge_theory.txt`:

```
lines    332
bytes    24122
sha256   bf90b94f9d481d2d6b2e044f607b8fe5ba90c9d6a3cddd1377d00330a1b04114
```

~~~~
The letters of the mathematics of the document docs/S7_Lord_gauge_theory.md
75 letters; 420 forms at the base level, 544 forms inside subscripts and superscripts.
Each entry: the form, and in brackets how often it occurs.
'base': the letter with what stands in front of it and behind it.
'script': the letter stands inside the subscript or superscript shown.

Greek alpha, base: \alpha [1]
Greek beta, base: \beta [1]
Greek chi, base: \chi [3]
Greek delta, base: \delta^K_J [2]   \delta^L_J [2]   \delta_J^{J'} [2]   \delta_J^{K'} [2]
      \delta_K^{J'} [2]   \delta_K^{K'} [2]   \delta_{jk} [2]   \delta_I^\rho [1]
      \delta_K^L [1]   \delta_\mu^\nu [1]
Greek epsilon, base: \epsilon^{\rm Lord}_{\mu\nu\rho\kappa} [5]   \epsilon [3]
      \epsilon^{\rm Lord}_{0123} [2]   \epsilon^{\rm Lord}_{IJI'J'} [2]   \epsilon^{\rm
      Lord}_{IJI'L} [1]   \epsilon^{\rm Lord}_{IJKL} [1]   \epsilon^{\rm Lord}_{IJLJ'} [1]
      \epsilon^{\rm Lord}_{ILI'J'} [1]   \epsilon^{\rm Lord}_{LJI'J'} [1]
      \epsilon_{\mu\nu\rho\sigma} [1]
Greek eta, base: \eta_{IJ} [5]   \eta [4]   \eta^{IJ} [4]   \eta^{\mu\nu} [3]
      \eta_{\mu\nu} [3]   \eta^{\nu\rho} [2]   \eta_{JK} [2]   \eta^{J'K'} [1]
      \eta^{\mu\kappa} [1]   \eta^{\mu\rho} [1]   \eta^{\nu\kappa} [1]
Greek Gamma, base: \Gamma^{\rm Lord}_I [15]   \Gamma^\rho{}_{\mu\nu} [7]   \Gamma_a [7]
      \Gamma^{\rm Lord}_\mu [6]   \Gamma^{\rm Lord}_\nu [4]   \Gamma_b [4]
      \Gamma^\rho{}_{\mu I} [3]   \Gamma^\rho{}_{\nu\mu} [3]   \Gamma^{{\rm Lord}\,\prime}_I
      [3]   \Gamma^\kappa{}_{\rho\nu} [2]   \Gamma^{\rm Lord}_J [2]   \Gamma_{\mu\nu}{}^\rho
      [2]   \Gamma^\kappa{}_{\lambda\mu} [1]   \Gamma^\kappa{}_{\lambda\nu} [1]
      \Gamma^\kappa{}_{\mu'\nu'} [1]   \Gamma^\kappa{}_{\rho\mu} [1]
      \Gamma^\lambda{}_{\rho\mu} [1]   \Gamma^\lambda{}_{\rho\nu} [1]
Greek gamma, base: \gamma^\mu [16]   \gamma_J [15]   \gamma^5_{\rm Lord} [13]   \gamma^I
      [12]   \gamma^K [6]   \gamma^\nu [6]   \gamma_K [6]   \gamma [5]   \gamma^a [5]
      \gamma^{\rm ch}_{\rm LL} [5]   \gamma_J{}^K{}_{,\rm Lord} [4]   \gamma_{JK,{\rm Lord}}
      [4]   \gamma^L [3]   \gamma^\mu_{\rm LL} [3]   \gamma^b [3]   \gamma_{\mu\nu,{\rm
      Lord}} [3]   \gamma'_{JK,{\rm Lord}} [2]   \gamma^5 [2]   \gamma^J [2]
      \gamma^\nu_{\rm LL} [2]   \gamma^{\mu\nu}_{\rm Lord} [2]   \gamma^{\rho\kappa}_{\rm
      Lord} [2]   \gamma^0 [1]   \gamma^0_{\rm LL} [1]   \gamma^1 [1]   \gamma^1_{\rm LL}
      [1]   \gamma^2 [1]   \gamma^2_{\rm LL} [1]   \gamma^3 [1]   \gamma^3_{\rm LL} [1]
      \gamma^5_{\rm Lord}{}_{a_1}{}^b [1]   \gamma^\kappa [1]   \gamma^\rho [1]   \gamma^e
      [1]   \gamma^{IJ}_{\rm Lord} [1]   \gamma^{I}{}_{a_1}{}^b [1]   \gamma^{J'K'}_{\rm
      Lord} [1]   \gamma^{J'} [1]   \gamma^{JK}_{\rm Lord} [1]   \gamma^{K'} [1]
      \gamma^{KL}_{\rm Lord} [1]   \gamma^{\mu}{}_{a_1}{}^{b} [1]   \gamma^{bc} [1]
      \gamma_I [1]   \gamma_b [1]   \gamma_b{}^e [1]
Greek kappa, base: \kappa [2]
Greek kappa, script: \Gamma^\kappa [6]   \epsilon^{\rm Lord}_{\mu\nu\rho\kappa} [5]   R^{\rm
      Lord}{}^\kappa [4]   A^{\rm Lord}_{\mu\nu\rho\kappa} [3]   R^{\rm
      Lord}_{\mu\nu\rho\kappa} [3]   D_\kappa [2]   G^\rho{}_\kappa [2]   R^{\rm
      Lord}_{\mu\nu\rho}{}^\kappa [2]   \gamma^{\rho\kappa} [2]   \mathcal T^\kappa [2]
      \mathcal T_{\nu\kappa\mu} [2]   \sigma^{\rho\kappa} [2]   j^{\rm Lord}_{\nu\rho\kappa}
      [2]   v_\kappa [2]   C^{\rm Weyl}_{\mu\nu\rho\kappa} [1]   R^{\rm
      Lord}_{(\lambda\mu\nu)}{}^\kappa [1]   R^{\rm Lord}_{\mu\nu)\rho}{}^\kappa [1]
      R^{\rm Lord}_{\nu)\mu'\rho}{}^\kappa [1]   Y_{\mu'\nu'}{}^\kappa [1]
      \eta^{\mu\kappa} [1]   \eta^{\nu\kappa} [1]   \gamma^\kappa [1]   \mathcal
      T^\lambda{}_{\nu\kappa} [1]   \mathcal T_{\mu\kappa\nu} [1]   \mathcal
      T_{\mu\nu)}{}^\kappa [1]   \mathcal T_{\nu)\mu'}{}^\kappa [1]   \partial_\kappa [1]
      \sigma^{\kappa\mu} [1]   \sigma^{\kappa\nu} [1]   \varepsilon_{\rm
      LC}^{\mu\nu\rho\kappa} [1]   \varepsilon_{{\rm LC}\,\mu\nu\rho\kappa} [1]
      g^{\rho\kappa} [1]   g_{\kappa\mu} [1]   g_{\lambda\kappa} [1]   g_{\nu\kappa} [1]
      g_{\rho\kappa} [1]
Greek Lambda, base: \Lambda_\nu{}^\mu [5]   \Lambda^a{}_b [3]   \Lambda^{-1} [2]   \Lambda
      [1]   \Lambda_b{}^a [1]
Greek lambda, base: \lambda [3]
Greek lambda, script: D_{(\lambda} [2]   \Gamma^\lambda [2]   \mathcal T_{(\lambda\mu} [2]
      R^{\rm Lord}_{(\lambda\mu\nu)} [1]   R^{\rm Lord}{}^\lambda [1]
      \Gamma^\kappa{}_{\lambda\mu} [1]   \Gamma^\kappa{}_{\lambda\nu} [1]   \mathcal
      T^\lambda [1]   g_{\lambda\kappa} [1]   g_{\lambda\mu} [1]
Greek mu, base: \mu [7]   \mu' [1]
Greek mu, script: \gamma^\mu [19]   \sigma^\mu [14]   \bar\sigma^\mu [10]   \partial_\mu
      [10]   \mathfrak e_I{}^\mu [9]   ]_{\mu\nu} [9]   \Gamma^\rho{}_{\mu\nu} [7]
      \sigma^{\mu\nu} [7]   \Gamma^{\rm Lord}_\mu [6]   \mathfrak e^I{}_\mu [6]   \sigma_\mu
      [6]   g_{\mu\nu} [6]   D_\mu [5]   Y_{\mu\nu} [5]   \Lambda_\nu{}^\mu [5]
      \epsilon^{\rm Lord}_{\mu\nu\rho\kappa} [5]   \mathbf f_\mu [5]   ]_{\nu\mu} [5]
      d_\mu [5]   x^\mu [5]   A^{\rm Lord}_{\mu\nu} [4]   G^\mu [4]   R^{\rm
      Lord}{}^\kappa{}_{\rho\mu\nu} [4]   ]^{\mu'} [4]   ]^{\mu'}{}_\mu [4]   A^{\rm
      Lord}_{\mu\nu\rho\kappa} [3]   R^{\rm Lord}_{\mu\nu\rho\kappa} [3]
      \Gamma^\rho{}_{\mu I} [3]   \Gamma^\rho{}_{\nu\mu} [3]   \eta^{\mu\nu} [3]
      \eta_{\mu\nu} [3]   \gamma_{\mu\nu,{\rm Lord}} [3]   \mathcal T^\rho{}_{\mu\nu} [3]
      j^{\rm Lord}_{\mu\nu} [3]   x'^\mu [3]   G^\rho{}_{\mu'} [2]   G^{\rm Lord}{}^\mu [2]
      R^{\rm Lord}_{\mu\nu\rho} [2]   X_{\mu\nu} [2]   \Gamma_{\mu\nu} [2]   \gamma^{\mu\nu}
      [2]   \mathcal T^\kappa{}_{\mu\nu} [2]   \mathcal T_{(\lambda\mu} [2]   \mathcal
      T_{(\lambda\mu}{}^{\mu'} [2]   \mathcal T_{\nu\kappa\mu} [2]   \sigma_{\mu\nu,{\rm
      Lord}} [2]   \varpi_{\mu\nu} [2]   \varpi_{\rho\mu} [2]   v^\mu [2]
      A_{\mu\nu\rho\sigma} [1]   A_{\mu\nu} [1]   C^{\rm Weyl}_{\mu\nu\rho\kappa} [1]
      R^{\rm Lord}_{(\lambda\mu\nu)} [1]   R^{\rm Lord}_{\mu\nu)\rho} [1]   R^{\rm
      Lord}_{\nu)\mu'\rho} [1]   R^{\rm Lord}{}^\lambda{}_{\rho\mu\nu} [1]   R_{\mu\nu\rho}
      [1]   T_{\mu\nu} [1]   Y'_{\mu\nu} [1]   Y_{\mu'\nu'} [1]
      \Gamma^\kappa{}_{\lambda\mu} [1]   \Gamma^\kappa{}_{\mu'\nu'} [1]
      \Gamma^\kappa{}_{\rho\mu} [1]   \Gamma^\lambda{}_{\rho\mu} [1]   \bar{\mathbf f}_\mu
      [1]   \delta_\mu [1]   \epsilon_{\mu\nu\rho\sigma} [1]   \eta^{\mu\kappa} [1]
      \eta^{\mu\rho} [1]   \gamma^{\mu} [1]   \mathcal T_{\mu\kappa\nu} [1]   \mathcal
      T_{\mu\nu)} [1]   \mathcal T_{\mu\nu} [1]   \mathcal T_{\nu)\mu'} [1]   \mathfrak
      e^J{}_\mu [1]   \mathfrak e_J{}^\mu [1]   \mathfrak e_{J\mu} [1]   \sigma^{\kappa\mu}
      [1]   \sigma^{\rho\mu} [1]   \varepsilon_{\rm LC}^{\mu\nu\rho\kappa} [1]
      \varepsilon_{{\rm LC}\,\mu\nu\rho\kappa} [1]   \varpi_{\mu\rho} [1]   d_{\mu'} [1]
      f^{\rm Lord}_{\mu\nu} [1]   f_{\mu\nu} [1]   g^{\mu\nu} [1]   g_{\kappa\mu} [1]
      g_{\lambda\mu} [1]   h_a{}^\mu [1]   j_{\mu\nu} [1]   k_I{}^\mu [1]   v_\mu [1]
      y^\mu [1]
Greek nu, base: \nu [7]   \nu' [1]
Greek nu, script: ]_{\mu\nu} [9]   \gamma^\nu [8]   \Gamma^\rho{}_{\mu\nu} [7]
      \sigma^{\mu\nu} [7]   \partial_\nu [6]   g_{\mu\nu} [6]   Y_{\mu\nu} [5]   \Lambda_\nu
      [5]   \epsilon^{\rm Lord}_{\mu\nu\rho\kappa} [5]   ]_{\nu\mu} [5]   A^{\rm
      Lord}_{\mu\nu} [4]   R^{\rm Lord}{}^\kappa{}_{\rho\mu\nu} [4]   \Gamma^{\rm Lord}_\nu
      [4]   \sigma^\nu [4]   A^{\rm Lord}_{\mu\nu\rho\kappa} [3]   D_\nu [3]   G^\mu{}_\nu
      [3]   R^{\rm Lord}_{\mu\nu\rho\kappa} [3]   \Gamma^\rho{}_{\nu\mu} [3]
      \bar\sigma^\nu [3]   \eta^{\mu\nu} [3]   \eta_{\mu\nu} [3]   \gamma_{\mu\nu,{\rm
      Lord}} [3]   \mathcal T^\rho{}_{\mu\nu} [3]   ]^{\nu'} [3]   ]^{\nu'}{}_\nu [3]
      d_\nu [3]   j^{\rm Lord}_{\mu\nu} [3]   G^{\rm Lord}{}^\mu{}_\nu [2]   R^{\rm
      Lord}_{\mu\nu\rho} [2]   X_{\mu\nu} [2]   \Gamma^\kappa{}_{\rho\nu} [2]
      \Gamma_{\mu\nu} [2]   \eta^{\nu\rho} [2]   \gamma^{\mu\nu} [2]   \mathcal
      T^\kappa{}_{\mu\nu} [2]   \mathcal T_{\nu\kappa\mu} [2]   \mathfrak e^I{}_\nu [2]
      \mathfrak e^J{}_\nu [2]   \mathfrak e_I{}^\nu [2]   \sigma_{\mu\nu,{\rm Lord}} [2]
      \sum_\nu [2]   \varpi_{\mu\nu} [2]   j^{\rm Lord}_{\nu\rho\kappa} [2]
      A_{\mu\nu\rho\sigma} [1]   A_{\mu\nu} [1]   C^{\rm Weyl}_{\mu\nu\rho\kappa} [1]
      G^\rho{}_{\nu'} [1]   R^{\rm Lord}_{(\lambda\mu\nu)} [1]   R^{\rm Lord}_{\mu\nu)\rho}
      [1]   R^{\rm Lord}_{\nu)\mu'\rho} [1]   R^{\rm Lord}{}^\lambda{}_{\rho\mu\nu} [1]
      R_{\mu\nu\rho} [1]   T_{\mu\nu} [1]   Y'_{\mu\nu} [1]   Y_{\mu'\nu'} [1]
      \Gamma^\kappa{}_{\lambda\nu} [1]   \Gamma^\kappa{}_{\mu'\nu'} [1]
      \Gamma^\lambda{}_{\rho\nu} [1]   \delta_\mu^\nu [1]   \epsilon_{\mu\nu\rho\sigma} [1]
      \eta^{\nu\kappa} [1]   \mathcal T^\lambda{}_{\nu\kappa} [1]   \mathcal
      T_{\mu\kappa\nu} [1]   \mathcal T_{\mu\nu)} [1]   \mathcal T_{\mu\nu} [1]   \mathcal
      T_{\nu)\mu'} [1]   \mathfrak e_J{}^\nu [1]   \partial_{\nu'} [1]   \sigma^{\kappa\nu}
      [1]   \sigma^{\rho\nu} [1]   \sigma_\nu [1]   \varepsilon_{\rm LC}^{\mu\nu\rho\kappa}
      [1]   \varepsilon_{{\rm LC}\,\mu\nu\rho\kappa} [1]   d_{\nu'} [1]   f^{\rm
      Lord}_{\mu\nu} [1]   f_{\mu\nu} [1]   g^{\mu\nu} [1]   g_{\nu\kappa} [1]   j_{\mu\nu}
      [1]   j_{\nu\rho\sigma} [1]   x^\nu [1]
Greek phi, base: \phi [3]
Greek psi, base: \psi [31]   \psi_{\rm L} [6]   \psi_{\rm R} [5]   \psi_{a_1\cdots a_n} [3]
      \psi'_{\rm LL} [2]   \psi_{ba_2\cdots a_n} [2]   \psi' [1]   \psi_{A_1\cdots A_{2s}}
      [1]   \psi_{a_1a_2\cdots a_n} [1]   \psi_{a_1a_2a_3a_4} [1]   \psi_{ba_2a_3a_4} [1]
Greek rho, base: \rho [3]
Greek rho, script: \Gamma^\rho [13]   G^\rho [5]   Y_{\mu\nu}{}^\rho [5]   \epsilon^{\rm
      Lord}_{\mu\nu\rho\kappa} [5]   R^{\rm Lord}{}^\kappa{}_{\rho\mu\nu} [4]   h_b{}^\rho
      [4]   v_\rho [4]   A^{\rm Lord}_{\mu\nu\rho\kappa} [3]   R^{\rm
      Lord}_{\mu\nu\rho\kappa} [3]   \mathcal T^\rho [3]   \mathfrak e_J{}^\rho [3]
      \mathfrak e_K{}^\rho [3]   d_\rho [3]   R^{\rm Lord}_{\mu\nu\rho} [2]
      X_{\mu\nu}{}^\rho [2]   \Gamma^\kappa{}_{\rho\nu} [2]   \Gamma_{\mu\nu}{}^\rho [2]
      \eta^{\nu\rho} [2]   \gamma^{\rho\kappa} [2]   \mathfrak e_I{}^\rho [2]
      \sigma^{\rho\kappa} [2]   \varpi_{\rho\mu} [2]   a^{\rm Lord}_I{}^\rho [2]   j^{\rm
      Lord}_{\nu\rho\kappa} [2]   v^\rho [2]   A_{\mu\nu\rho\sigma} [1]   C^{\rm
      Weyl}_{\mu\nu\rho\kappa} [1]   G^\mu{}_\rho [1]   R^{\rm Lord}_{\mu\nu)\rho} [1]
      R^{\rm Lord}_{\nu)\mu'\rho} [1]   R^{\rm Lord}{}^\lambda{}_{\rho\mu\nu} [1]
      R_{\mu\nu\rho} [1]   T_{\mu\nu}{}^\rho [1]   Y'_{\mu\nu}{}^\rho [1]
      \Gamma^\kappa{}_{\rho\mu} [1]   \Gamma^\lambda{}_{\rho\mu} [1]
      \Gamma^\lambda{}_{\rho\nu} [1]   \delta_I^\rho [1]   \epsilon_{\mu\nu\rho\sigma} [1]
      \eta^{\mu\rho} [1]   \gamma^\rho [1]   \mathcal T_{\mu\nu}{}^\rho [1]
      \sigma^{\rho\mu} [1]   \sigma^{\rho\nu} [1]   \varepsilon_{\rm LC}^{\mu\nu\rho\kappa}
      [1]   \varepsilon_{{\rm LC}\,\mu\nu\rho\kappa} [1]   \varpi_{\mu\rho} [1]   a_a{}^\rho
      [1]   g^{\rho\kappa} [1]   g_{\rho\kappa} [1]   h_a{}^\rho [1]   j_{\nu\rho\sigma} [1]
Greek sigma, base: \sigma^I [16]   \sigma^\mu [14]   \bar\sigma^\mu [10]
      \sigma^{\mu\nu}_{\rm Lord} [7]   \sigma_\mu [6]   \bar\sigma^I [4]   \sigma^J [4]
      \sigma^\nu [4]   \sigma_j [4]   \bar\sigma^\nu [3]   \sigma_0 [3]   \sigma_1 [3]
      \sigma_2 [3]   \sigma_3 [3]   \bar\sigma^0 [2]   \bar\sigma^J [2]   \bar\sigma^j [2]
      \sigma [2]   \sigma^0 [2]   \sigma^a [2]   \sigma^j [2]   \sigma^{\rho\kappa}_{\rm
      Lord} [2]   \sigma_I [2]   \sigma_k [2]   \sigma_{\mu\nu,{\rm Lord}} [2]   \bar\sigma
      [1]   \bar\sigma^k [1]   \sigma^k [1]   \sigma^{IJ}_{\rm Lord} [1]
      \sigma^{\kappa\mu}_{\rm Lord} [1]   \sigma^{\kappa\nu}_{\rm Lord} [1]
      \sigma^{\rho\mu}_{\rm Lord} [1]   \sigma^{\rho\nu}_{\rm Lord} [1]   \sigma_\nu [1]
Greek sigma, script: A_{\mu\nu\rho\sigma} [1]   R_{\mu\nu\rho}{}^\sigma [1]
      \epsilon_{\mu\nu\rho\sigma} [1]   j_{\nu\rho\sigma} [1]
Greek varepsilon, base: \varepsilon_{\rm LC}^{0123} [1]   \varepsilon_{\rm
      LC}^{\mu\nu\rho\kappa} [1]   \varepsilon_{{\rm LC}\,0123} [1]   \varepsilon_{{\rm
      LC}\,\mu\nu\rho\kappa} [1]
Greek varpi, base: \varpi_{\mu\nu} [2]   \varpi_{\rho\mu} [2]   \varpi_{\mu\rho} [1]
Greek xi, base: \xi_p [3]   \xi_1 [2]   \xi_2 [2]   \xi_3 [2]   \xi_0 [1]   \xi_p^2 [1]
sign hbar, base: \hbar [1]
italic A, base: A^{\rm Lord}_{\mu\nu} [4]   A^{\rm Lord}_{\mu\nu\rho\kappa} [3]   A^{\rm
      Lord}_{IJKL} [2]   A^{\rm Lord}_{JK)LI'} [1]   A_{\mu\nu\rho\sigma} [1]   A_{\mu\nu}
      [1]
italic A, script: \psi_{A_1\cdots A_{2s}} [2]
italic a, base: a^{\rm Lord}_{IJK} [8]   a [3]   a^{\rm Lord}_{IJ}{}^K [3]   a_{abc} [3]
      a^{\rm Lord} [2]   a^{\rm Lord}_I{}^\rho [2]   a_1 [2]   a^{\rm Lord}_{I'J'K'} [1]
      a^{\rm Lord}_{IKJ} [1]   a^{\rm Lord}_{IKL} [1]   a_2 [1]   a_a{}^\rho [1]
      a_{ab}{}^e [1]
italic a, script: d_a [11]   \Gamma_a [7]   \psi_{a_1\cdots a_n} [6]   \gamma^a [5]
      \psi_{a_1a_2a_3a_4} [4]   \psi_{ba_2\cdots a_n} [4]   \Lambda^a [3]
      \psi_{a_1a_2\cdots a_n} [3]   \psi_{ba_2a_3a_4} [3]   a_{abc} [3]   )^b{}_a [2]
      C_{ba} [2]   D_a [2]   \sigma^a [2]   h_a [2]   C_{abc} [1]   C_{bae} [1]   C_{eab}
      [1]   X_{ab} [1]   \Lambda_b{}^a [1]   \gamma^5_{\rm Lord}{}_{a_1} [1]
      \gamma^{I}{}_{a_1} [1]   \gamma^{\mu}{}_{a_1} [1]   a_a [1]   a_{ab} [1]   d'_a [1]
italic b, base: b [4]
italic b, script: \Gamma_b [4]   h_b [4]   \Lambda^a{}_b [3]   \gamma^b [3]   a_{abc} [3]
      )^b [2]   C_{ba} [2]   \gamma_b [2]   \psi_{ba_2\cdots a_n} [2]   C_{abc} [1]
      C_{bae} [1]   C_{eab} [1]   X_{ab} [1]   \Lambda_b [1]   \gamma^5_{\rm
      Lord}{}_{a_1}{}^b [1]   \gamma^{I}{}_{a_1}{}^b [1]   \gamma^{\mu}{}_{a_1}{}^{b} [1]
      \gamma^{bc} [1]   \psi_{ba_2a_3a_4} [1]   a_{ab} [1]   d_b [1]
italic C, base: C^{\rm Lord} [7]   C^{\rm Lord}_{JI}{}^K [6]   C [4]   C_{\rm LL} [4]
      C^{\rm Lord}_{LK}{}^L [3]   C^{\rm Lord}_{JIK} [2]   C_{ba}{}^e [2]   C^{\rm
      Lord}_{I'K}{}^L [1]   C^{\rm Lord}_{IJK} [1]   C^{\rm Lord}_{IK}{}^L [1]   C^{\rm
      Lord}_{J'K}{}^L [1]   C^{\rm Lord}_{JK}{}^L [1]   C^{\rm Lord}_{KIJ} [1]   C^{\rm
      Lord}_{KI}{}^J [1]   C^{\rm Weyl}_{\mu\nu\rho\kappa} [1]   C_{\rm LL}^{-1} [1]
      C_{abc} [1]   C_{bae} [1]   C_{eab} [1]
italic c, base: c [2]
italic c, script: a_{abc} [3]   C_{abc} [1]   X_{ab}{}^c [1]   \gamma^{bc} [1]
italic D, base: D_I [11]   D [6]   D_\mu [5]   D_\nu [3]   D_\kappa [2]   D_a [2]   D_{(I}
      [2]   D_{(\lambda} [2]   D'_I [1]   D^I [1]   D_J [1]   D_K [1]
italic d, base: d_I [34]   d_J [13]   d_a [11]   d_{I'} [6]   d'_I [5]   d_K [5]   d_\mu [5]
      d_\nu [3]   d_\rho [3]   d_{(I} [2]   d [1]   d' [1]   d'_a [1]   d_L [1]   d_b [1]
      d_{\mu'} [1]   d_{\nu'} [1]
italic e, base: e [1]
italic e, script: C_{ba}{}^e [2]   C_{bae} [1]   C_{eab} [1]   \gamma^e [1]   \gamma_b{}^e
      [1]   a_{ab}{}^e [1]
italic f, base: f [1]   f^{\rm Lord}_{JK)} [1]   f^{\rm Lord}_{\mu\nu} [1]   f_{\mu\nu} [1]
italic G, base: G^{-1} [7]   G [3]   G^\mu{}_\nu [3]   G^\rho{}_\kappa [2]   G^\rho{}_{\mu'}
      [2]   G^{\rm Lord}{}^\mu{}_\nu [2]   G^\mu{}_\rho [1]   G^\rho{}_{\nu'} [1]   G^{\rm
      Lord} [1]
italic g, base: g_{\rm Lord} [24]   g_{\mu\nu} [6]   g [4]   g^{\mu\nu} [1]   g^{\rho\kappa}
      [1]   g_{\kappa\mu} [1]   g_{\lambda\kappa} [1]   g_{\lambda\mu} [1]   g_{\nu\kappa}
      [1]   g_{\rho\kappa} [1]   g_{\rm Lord}^2 [1]
italic h, base: h_b{}^\rho [4]   h_a{}^\mu [1]   h_a{}^\rho [1]
italic I, base: I [2]   I' [1]
italic I, script: d_I [34]   \sigma^I [16]   \Gamma^{\rm Lord}_I [15]   \mathfrak e_I [13]
      \gamma^I [12]   D_I [11]   ]_{I'I} [10]   ]_{JI} [9]   \mathfrak e^I [8]   a^{\rm
      Lord}_{IJK} [8]   C^{\rm Lord}_{JI} [6]   d_{I'} [6]   \eta_{IJ} [5]   \mathbf f_I [5]
      d'_I [5]   X_{IJ} [4]   \bar\sigma^I [4]   \epsilon^{\rm Lord}_{IJI'J'} [4]
      \eta^{IJ} [4]   \sum_{I'} [4]   X_{JK}{}^{I'} [3]   \Gamma^\rho{}_{\mu I} [3]
      \Gamma^{{\rm Lord}\,\prime}_I [3]   a^{\rm Lord}_{IJ} [3]   A^{\rm Lord}_{IJKL} [2]
      C^{\rm Lord}_{JIK} [2]   D_{(I} [2]   X_{I)I'} [2]   X_{II'} [2]   \epsilon^{\rm
      Lord}_{IJI'L} [2]   \epsilon^{\rm Lord}_{ILI'J'} [2]   \sigma_I [2]   a^{\rm Lord}_I
      [2]   d_{(I} [2]   A^{\rm Lord}_{JK)LI'} [1]   C^{\rm Lord}_{I'K} [1]   C^{\rm
      Lord}_{IJK} [1]   C^{\rm Lord}_{IK} [1]   C^{\rm Lord}_{KIJ} [1]   C^{\rm Lord}_{KI}
      [1]   D'_I [1]   D^I [1]   X_{(JK}{}^{I'} [1]   X_{KI} [1]   \delta_I [1]
      \epsilon^{\rm Lord}_{IJKL} [1]   \epsilon^{\rm Lord}_{IJLJ'} [1]   \epsilon^{\rm
      Lord}_{LJI'J'} [1]   \gamma^{IJ} [1]   \gamma^{I} [1]   \gamma_I [1]   \sigma^{IJ} [1]
      \sum_{I'J'K'} [1]   a^{\rm Lord}_{I'J'K'} [1]   a^{\rm Lord}_{IKJ} [1]   a^{\rm
      Lord}_{IKL} [1]   k_I [1]   v_I [1]
italic i, base: i [10]
italic J, base: J [4]   J' [1]
italic J, script: \gamma_J [19]   d_J [13]   ]_{JI} [9]   \sum_J [8]   a^{\rm Lord}_{IJK}
      [8]   C^{\rm Lord}_{JI} [6]   \eta_{IJ} [5]   \mathfrak e_J [5]   X_{IJ} [4]   X_{JK}
      [4]   \delta_J [4]   \epsilon^{\rm Lord}_{IJI'J'} [4]   \eta^{IJ} [4]
      \gamma_{JK,{\rm Lord}} [4]   \sigma^J [4]   \mathfrak e^J [3]   a^{\rm Lord}_{IJ} [3]
      v_J [3]   A^{\rm Lord}_{IJKL} [2]   C^{\rm Lord}_{JIK} [2]   X_{JK)} [2]   \Gamma^{\rm
      Lord}_J [2]   \bar\sigma^J [2]   \delta^K_J [2]   \delta^L_J [2]   \delta_J^{J'} [2]
      \delta_K^{J'} [2]   \epsilon^{\rm Lord}_{IJLJ'} [2]   \epsilon^{\rm Lord}_{LJI'J'} [2]
      \eta_{JK} [2]   \gamma'_{JK,{\rm Lord}} [2]   \gamma^J [2]   ]_{J'J} [2]   v^J [2]
      A^{\rm Lord}_{JK)LI'} [1]   C^{\rm Lord}_{IJK} [1]   C^{\rm Lord}_{J'K} [1]   C^{\rm
      Lord}_{JK} [1]   C^{\rm Lord}_{KIJ} [1]   C^{\rm Lord}_{KI}{}^J [1]   D_J [1]
      X_{(JK} [1]   \epsilon^{\rm Lord}_{IJI'L} [1]   \epsilon^{\rm Lord}_{IJKL} [1]
      \epsilon^{\rm Lord}_{ILI'J'} [1]   \eta^{J'K'} [1]   \gamma^{IJ} [1]   \gamma^{J'K'}
      [1]   \gamma^{J'} [1]   \gamma^{JK} [1]   \mathbf f_J [1]   \mathfrak e_{J\mu} [1]
      \sigma^{IJ} [1]   \sum_{I'J'K'} [1]   a^{\rm Lord}_{I'J'K'} [1]   a^{\rm Lord}_{IKJ}
      [1]   f^{\rm Lord}_{JK)} [1]
italic j, base: j [5]   j^{\rm Lord} [3]   j^{\rm Lord}_{\mu\nu} [3]   j^{\rm
      Lord}_{\nu\rho\kappa} [2]   j_{\mu\nu} [1]   j_{\nu\rho\sigma} [1]
italic j, script: \sigma_j [4]   \bar\sigma^j [2]   \delta_{jk} [2]   \mathbf e_j [2]
      \sigma^j [2]   \mathbf f_j [1]
italic K, base: K [4]   K' [1]
italic K, script: a^{\rm Lord}_{IJK} [8]   C^{\rm Lord}_{JI}{}^K [6]   \gamma^K [6]
      \gamma_K [6]   \delta_K [5]   d_K [5]   X_{JK} [4]   \gamma_J{}^K [4]
      \gamma_{JK,{\rm Lord}} [4]   C^{\rm Lord}_{LK} [3]   X_{IJ}{}^K [3]   \mathfrak e_K
      [3]   a^{\rm Lord}_{IJ}{}^K [3]   A^{\rm Lord}_{IJKL} [2]   C^{\rm Lord}_{JIK} [2]
      X_{JK)} [2]   \delta^K [2]   \delta_J^{K'} [2]   \delta_K^{K'} [2]   \eta_{JK} [2]
      \gamma'_{JK,{\rm Lord}} [2]   ]_{K'K} [2]   A^{\rm Lord}_{JK)LI'} [1]   C^{\rm
      Lord}_{I'K} [1]   C^{\rm Lord}_{IJK} [1]   C^{\rm Lord}_{IK} [1]   C^{\rm Lord}_{J'K}
      [1]   C^{\rm Lord}_{JK} [1]   C^{\rm Lord}_{KIJ} [1]   C^{\rm Lord}_{KI} [1]   D_K [1]
      X_{(JK} [1]   X_{KI} [1]   \epsilon^{\rm Lord}_{IJKL} [1]   \eta^{J'K'} [1]
      \gamma^{J'K'} [1]   \gamma^{JK} [1]   \gamma^{K'} [1]   \gamma^{KL} [1]
      \sum_{I'J'K'} [1]   a^{\rm Lord}_{I'J'K'} [1]   a^{\rm Lord}_{IKJ} [1]   a^{\rm
      Lord}_{IKL} [1]   f^{\rm Lord}_{JK)} [1]   v^K [1]   v_K [1]
italic k, base: k [4]   k_I{}^\mu [1]
italic k, script: \delta_{jk} [2]   \sigma_k [2]   \bar\sigma^k [1]   \mathbf e_k [1]
      \sigma^k [1]
italic L, base: L_{\rm Lord} [20]   L [17]   L^{-1} [9]   L_{\rm Lord}^\dagger [5]   L_{{\rm
      Lord},0} [2]   L^\dagger [1]
italic L, script: C^{\rm Lord}_{LK} [3]   C^{\rm Lord}_{LK}{}^L [3]   \gamma^L [3]   A^{\rm
      Lord}_{IJKL} [2]   X_{JK)}{}^L [2]   \delta^L [2]   A^{\rm Lord}_{JK)LI'} [1]   C^{\rm
      Lord}_{I'K}{}^L [1]   C^{\rm Lord}_{IK}{}^L [1]   C^{\rm Lord}_{J'K}{}^L [1]   C^{\rm
      Lord}_{JK}{}^L [1]   X_{I)I'}{}^L [1]   X_{II'}{}^L [1]   X_{IJ}{}^L [1]   X_{JK}{}^L
      [1]   X_{KI}{}^L [1]   \delta_K^L [1]   \epsilon^{\rm Lord}_{IJI'L} [1]
      \epsilon^{\rm Lord}_{IJKL} [1]   \epsilon^{\rm Lord}_{IJLJ'} [1]   \epsilon^{\rm
      Lord}_{ILI'J'} [1]   \epsilon^{\rm Lord}_{LJI'J'} [1]   \gamma^{KL} [1]   a^{\rm
      Lord}_{IKL} [1]   d_L [1]
italic l, base: l [4]
italic l, script: \mathbf e_l [1]
italic M, base: M_{\rm LL} [40]
italic m, base: m [5]
italic N, base: N_{\rm LL} [5]
italic n, base: n [8]
italic n, script: a_n [6]   1_n [1]
italic P, base: P [1]
italic p, script: \xi_p [4]   \mathbf e_p [2]   \sum_p [1]   \sum_{p=0} [1]
italic Q, base: Q [1]
italic R, base: R^{\rm Lord}{}^\kappa{}_{\rho\mu\nu} [4]   R^{\rm Lord}_{\mu\nu\rho\kappa}
      [3]   R^{\rm Lord}_{\mu\nu\rho}{}^\kappa [2]   R [1]   R^{\rm Lord} [1]   R^{\rm
      Lord}_{(\lambda\mu\nu)}{}^\kappa [1]   R^{\rm Lord}_{\mu\nu)\rho}{}^\kappa [1]
      R^{\rm Lord}_{\nu)\mu'\rho}{}^\kappa [1]   R^{\rm Lord}{}^\lambda{}_{\rho\mu\nu} [1]
      R_{\mu\nu\rho}{}^\sigma [1]
italic S, base: S_{\rm Lord} [35]   S_{\rm Lord}^\dagger [15]   S [6]   S_{\rm Lord}^{-1}
      [2]   S^\dagger [1]   S_{\rm Lord}^{\mathsf T} [1]
italic s, base: s [2]
italic s, script: A_{2s} [1]
italic T, base: T_{\mu\nu}{}^\rho [1]
italic v, base: v_\rho [4]   v_J [3]   v^J [2]   v^\mu [2]   v^\rho [2]   v_\kappa [2]   v^K
      [1]   v_I [1]   v_K [1]   v_\mu [1]
italic X, base: X [22]   X^{\mathsf T} [5]   X_{IJ}{}^K [3]   X_{JK}{}^{I'} [3]   \bar X [3]
      X_{JK)}{}^L [2]   X_{\mu\nu}{}^\rho [2]   X^* [1]   X^\dagger [1]   X^{-1} [1]
      X_{(JK}{}^{I'} [1]   X_{I)I'}{}^L [1]   X_{II'}{}^L [1]   X_{IJ}{}^L [1]   X_{JK}{}^L
      [1]   X_{KI}{}^L [1]   X_{ab}{}^c [1]
italic x, base: x [74]   x^\mu [5]   x'^\mu [3]   x^0 [1]   x^1 [1]   x^2 [1]   x^3 [1]
      x^\nu [1]
italic Y, base: Y [11]   Y_{\mu\nu}{}^\rho [5]   Y'_{\mu\nu}{}^\rho [1]   Y^{-1} [1]
      Y^{\mathsf T} [1]   Y_{\mu'\nu'}{}^\kappa [1]
italic y, base: y^\mu [1]
mathbf a, base: \mathbf a [3]
mathbf b, base: \mathbf b [22]   \bar{\mathbf b} [2]   \mathbf b^\dagger [2]   \mathbf b^*
      [1]
mathbf c, base: \mathbf c [2]
mathbf e, base: \mathbf e_0 [6]   \mathbf e_4 [6]   \mathbf e_1 [2]   \mathbf e_2 [2]
      \mathbf e_3 [2]   \mathbf e_j [2]   \mathbf e_p [2]   \mathbf e_k [1]   \mathbf e_l
      [1]
mathbf f, base: \mathbf f_I [5]   \mathbf f_\mu [5]   \mathbf f [2]   \bar{\mathbf f}_\mu
      [1]   \mathbf f_0 [1]   \mathbf f_J [1]   \mathbf f_j [1]
mathbf g, base: \mathbf g [43]   \tilde{\mathbf g} [19]   \bar{\mathbf g} [5]
      \tilde{\mathbf g}^\dagger [2]   \mathbf g^\dagger [1]
mathbf h, base: \mathbf h [14]   \tilde{\mathbf h} [5]   \mathbf h^\dagger [1]
mathbf k, base: \mathbf k [1]
mathbf v, base: \mathbf v [1]
mathbf x, base: \mathbf x [4]
mathsf E, base: \mathsf E_{\rm LL} [14]   \mathsf E_{\rm LL}^{-1} [2]
mathsf L, base: \mathsf L [16]   \mathsf L^{-1} [15]   \mathsf L_{\rm LL} [8]
mathsf S, base: \mathsf S_{\rm LL} [24]   \mathsf S [19]   \mathsf S^{-1} [7]
mathsf T, script: )^{\mathsf T} [6]   X^{\mathsf T} [5]   S_{\rm Lord}^{\mathsf T} [1]
      Y^{\mathsf T} [1]
mathcal T, base: \mathcal T^\rho{}_{\mu\nu} [3]   \mathcal T^\kappa{}_{\mu\nu} [2]
      \mathcal T_{(\lambda\mu}{}^{\mu'} [2]   \mathcal T_{\nu\kappa\mu} [2]   \mathcal
      T^\lambda{}_{\nu\kappa} [1]   \mathcal T_{\mu\kappa\nu} [1]   \mathcal
      T_{\mu\nu)}{}^\kappa [1]   \mathcal T_{\mu\nu}{}^\rho [1]   \mathcal
      T_{\nu)\mu'}{}^\kappa [1]
mathfrak e, base: \mathfrak e_I{}^\mu [9]   \mathfrak e^I{}_\mu [6]   \mathfrak e_J{}^\rho
      [3]   \mathfrak e_K{}^\rho [3]   \mathfrak e^I{}_\nu [2]   \mathfrak e^J{}_\nu [2]
      \mathfrak e_I{}^\nu [2]   \mathfrak e_I{}^\rho [2]   \mathfrak e [1]   \mathfrak
      e^J{}_\mu [1]   \mathfrak e_J{}^\mu [1]   \mathfrak e_J{}^\nu [1]   \mathfrak e_{J\mu}
      [1]
mathbb C, base: \mathbb C [7]
mathbb L, base: \mathbb L_{\rm LL} [1]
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
started (UTC)   2026-12-05T13:40:28Z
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
| 0: the Wolfram applications of the folder `/Applications`; this computer; no stage longer than 360 seconds | met since the corrections of Section 8; the longest program of this document runs about 18 seconds |
| 1: written for first-year Ph.D. students; a provenance file | every symbol is defined in Section 1 of the document and every step is derived; this file is the provenance |
| 2: nothing invented; no shortcut | every verdict is the output of a program printed here; what is not verified is listed in Section 7 |
| 3: Markdown, LaTeX and PDF versions | the document and this file each exist as `.md`, `.tex` and `.pdf` |
| 4 and 10: complete in itself, no reference to other files | version 2 of the document defines every symbol it uses and mentions no other document of the project; it necessarily names Lord's paper, which is its subject, and derives again every equation it uses |
| 5: pushed at once | committed and pushed to the repository of the project when made |
| 8: unique symbols | Lord's symbols that collide with symbols of the project are renamed (the table at the end of Section 1 of the document); the decoration "Lord" marks his objects. On 5 December 2026 every letter of the document was listed by a program and read against the registry; the letters that stood for a second thing were changed (Section 8 of this file, last part) |
| 9: commented source code, instructions, execution | four programs in two languages (Wolfram, Rust), each printed with its command and its output; the document has no prediction and therefore no figure |
| the conditions on the copyrighted paper | met (Section 2 of this file) |
