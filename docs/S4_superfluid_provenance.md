# Provenance of the document "The condensation of dark spinor pairs into a spin-zero superfluid, by the methods of Hubbard-Stratonovich, Cornwall-Jackiw-Tomboulis and Kohn-Sham"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 2

## 0. What this file is

This is the provenance file of one document of PROJECT gq: the document with the title above, whose three versions are
the files `docs/S4_superfluid.md`, `docs/S4_superfluid.tex` and `docs/S4_superfluid.pdf`. A *provenance file* is the record
of how a document came to be: who wrote it, when, from which inputs and with which tools; where each of its statements
comes from (a program, a derivation by hand, or the published literature); the complete source code of every program,
the command that runs it, and the complete output of its execution; and what went wrong on the way and how it was
corrected. This file is complete in itself: every symbol it uses is defined in Section 4, and every program and output
it speaks of is printed in Section 6.

## 1. The document

| item | value |
|:--|:--|
| title | The condensation of dark spinor pairs into a spin-zero superfluid, by the methods of Hubbard-Stratonovich, Cornwall-Jackiw-Tomboulis and Kohn-Sham |
| what it answers | item [4] and the first part of item [5] of the task of PROJECT gq (Section 2 of this file states them) |
| version described here | version 4, of 5 December 2026 (version 4 changed letters only; see the last part of Section 8 of this file) |
| author of the task and of its rules | Patrick Lee Nash, Ph.D. |
| writer of the text and of the programs | the assistant of PROJECT gq, an artificial-intelligence model (Claude, made by Anthropic), working on the author's computer at his request |
| how the three versions are made | the Markdown file is written by hand; the LaTeX file is made from it by the program `md2tex.py` of the project; the PDF file is made from the LaTeX file by pdfLaTeX, run by `latexmk` |

The files of the document and the tables written by its programs, as they were when this provenance was made (SHA-256 is
a fingerprint of the content of a file: two files with the same SHA-256 have the same content). The PDF file of the
document and the two files of its figure (`figures/fig_superfluid_potentials.pdf` and `.png`) are not in the list,
because each carries the date and time at which it was made and so changes its fingerprint each time it is made again,
although its content stays the same.

<!-- GQ:HASH docs/S4_superfluid.md docs/S4_superfluid.tex reports/superfluid/results_rust.tsv reports/superfluid/recursion_rust.tsv reports/superfluid/potentials_rust.tsv reports/superfluid/results_python.tsv reports/superfluid/results_wolfram.tsv -->
```
docs/S4_superfluid.md   (60224 bytes)
    sha256 cf2ac7bdf5b46feb20df1e72c6e7fee69bdf876aafbe061f1e30b3b2b38a3699
docs/S4_superfluid.tex   (65310 bytes)
    sha256 474de1869d82ec4c92d51f6ea77e72f88d2ce892ca034f879ca3ad141fd0d454
reports/superfluid/results_rust.tsv   (1185 bytes)
    sha256 3b9752235ecd2b7a3763552c1e789d41645a7197e7a4b42357db533ba1b64b98
reports/superfluid/recursion_rust.tsv   (382 bytes)
    sha256 c8260c35f404d29ff498fa242d9010844d21f82dc734035217bfd765dbf27133
reports/superfluid/potentials_rust.tsv   (3093 bytes)
    sha256 e9c75e4680ba013f9cc087a280ebe88e92510597ca6897b4b3d467b0e9e53c98
reports/superfluid/results_python.tsv   (342 bytes)
    sha256 c0bb59d1dd9c903f116a883fd4b7dd5150d37cec9fe54d3a2cb062e2b6e2a359
reports/superfluid/results_wolfram.tsv   (400 bytes)
    sha256 5b48322b02967d8dffe05cc82c2d0ef6539266b2060538191b8ad237471a1a90
```
<!-- GQ:END -->

The command that makes the `.tex` and the `.pdf` from the `.md` (given from the top folder of the repository):

```
code/scripts/build_doc.sh docs/S4_superfluid.md
```

It first makes the listings and outputs printed inside the document identical to the files of the repository (program
`fill_blocks.py`), then converts the Markdown to LaTeX (program `md2tex.py`), then runs `latexmk -pdf` with a time limit of
360 seconds, and reports errors, undefined references and lines that are too wide.

## 2. What was asked (the items of the task that the document answers)

In the words of this file, not of the task: **[4]** analyse the condensation of pairs of dark spinors, mediated by the
zeugon, into a state of spin zero, by three techniques: (a) the effective action of Cornwall, Jackiw and Tomboulis (CJT),
(b) the transformation of Hubbard and Stratonovich (HS), (c) the scheme of Kohn and Sham of density-functional theory
(KS); compute the ground state, the first excited state and the gap. **[5]** derive an effective field equation; change
the potential (or the parameters of the HS field, or the KS potential) step by step until all three methods give a
superfluid solution; then define an effective Lagrangian for each method and split it into a kinetic and a potential
part; compute in the Wolfram Language, in Rust and in Python, with figures and source code.

**What the document does not do of these items** (it says so in its Section 8): it does not derive the strength of the
pairing interaction from the exchange of the zeugon; it does not compute the kinetic term of the amplitude mode, the
masses that the condensate gives to gauge fields, the time evolution, or anything at finite temperature.

## 3. Inputs

| input | what it was used for |
|:--|:--|
| the task of PROJECT gq, a message of the author of 4 December 2026 | what is asked; the rules |
| the result of the mean-field treatment of the self-interaction of the dark spinor, for the mass parameter $0.05\,\mathsf k_{\max}$ and the quartic coupling $30/\mathsf k_{\max}^2$: the mass $m_\star=0.428345287865\,\mathsf k_{\max}$, computed by three programs of the project in agreement | the mass of the two members of the dark spinor in the model of the document; the document states the equation of which it is the root, so that the value can be verified by substitution |

No file of the author and no published work was read for this document. The works that the document lists under
"References" were **not opened** during this work; what the document says about them comes from the assistant's knowledge
of the literature and is marked as such in Section 7 of this file.

## 4. Symbols used in this file

Units: $c=\hbar=1$; masses, energies and momenta in units of the momentum cutoff $\mathsf k_{\max}$.

| symbol | meaning |
|:--|:--|
| $(+)$, $(-)$ | the two members of the dark spinor, a quantized fermion field with eight anticommuting components (a four-component Dirac spinor that is a doublet of the new gauge group of dark isospin); each member is a four-component Dirac field |
| $m_\star$ | the common mass of the two members, $0.428345287865\,\mathsf k_{\max}$ |
| $\mu_{\rm N}$ | the chemical potential of dark fermion number (the energy needed to add one dark spinor); benchmark $0.6\,\mathsf k_{\max}$ |
| $k$, $\int_k$ | the magnitude of a momentum; $\int_k$ stands for $\frac{1}{2\pi^2}\int_0^{\mathsf k_{\max}}k^2\,dk$ |
| $\epsilon_k$, $\xi^\mp_k$ | $\sqrt{k^2+m_\star^2}$; $\epsilon_k\mp\mu_{\rm N}$ (upper sign: particles, lower sign: antiparticles) |
| $\mathsf k_{\rm F}$ | the Fermi momentum $\sqrt{\mu_{\rm N}^2-m_\star^2}$ |
| $G_{\rm pair}$ | the coupling of the pairing interaction (dimension mass$^{-2}$); benchmark $12/\mathsf k_{\max}^2$ |
| $\Delta$, $\Delta_0$ | the pair field (the order parameter of the superfluid, an energy); its value in the ground state |
| $E^\mp_k$ | $\sqrt{(\xi^\mp_k)^2+\Delta^2}$, the energies of the quasi-particles |
| $\chi$ | the anomalous density $\int_k[\Delta/E^-_k+\Delta/E^+_k]$ |
| $n_{\rm N}$ | the density of dark fermion number, $2\int_k[(1-\xi^-_k/E^-_k)-(1-\xi^+_k/E^+_k)]$ |
| $V^{\rm HS}_{\rm eff}$ | $\Delta^2/G_{\rm pair}-2\int_k[(E^-_k-\vert\xi^-_k\vert)+(E^+_k-\xi^+_k)]$ |
| $V^{\rm CJT}_{\rm eff}$ | $2\int_k[\xi^-_k(1-\xi^-_k/E^-_k)-(\xi^-_k-\vert\xi^-_k\vert)+\xi^+_k(1-\xi^+_k/E^+_k)]-G_{\rm pair}\chi^2$ |
| $V^{\rm KS}_{\rm eff}$ | the energy at fixed density $n_{\rm N}$, measured from the normal state at the same density |
| the gap equation | $1/G_{\rm pair}=\int_k[1/E^-_k+1/E^+_k]$ |
| $\Delta_{\rm KS}$, $\mu_{\rm KS}$ | the pairing potential and the chemical potential of the Kohn-Sham scheme |
| $c_{\rm s}$ | the speed of the phase mode, $c_{\rm s}^2=n_{\rm N}/(\mu_{\rm N}\,dn_{\rm N}/d\mu_{\rm N})$ |

## 5. Every statement of the document and the evidence for it

"Rust", "Python" and "Wolfram" name the outputs printed in Sections 6.2, 6.3 and 6.4.

| statement of the document | section | evidence |
|:--|:--|:--|
| what is taken as given about the dark spinor; the root $m_\star$ | 1 | Section 3 of this file; the substitution printed in the document was recomputed with Python: $M^2=0.1834797$, $\ln(1+1/M^2)=1.8641103$, product $0.3420264$, result $0.0333333$ |
| the model: the reduced pairing interaction | 2 | an assumption of the document, stated as such |
| $V^{\rm HS}_{\rm eff}$ and the gap equation | 3.1 | derived by hand in the text; Python finds the minimum of $V^{\rm HS}_{\rm eff}$ at $0.0943713424$ and the residual of the gap equation there is $7\times10^{-10}$; Rust and Wolfram find the root of the gap equation at $0.0943713398$ |
| $V^{\rm CJT}_{\rm eff}$; its stationary point obeys the gap equation | 3.2 | derived by hand in the text; Rust finds the minimum of $V^{\rm CJT}_{\rm eff}$ at $0.0943713427$ (difference from the root: $2.9\times10^{-9}$); Wolfram at $0.0943713281$ (difference $1.2\times10^{-8}$); both differences are of the size expected from the flatness of a minimum |
| the Kohn-Sham equations | 3.3 | the scheme is taken from the literature (Section 7); the iteration of the Rust program converges in 90 steps to $\Delta_{\rm KS}=0.0943713398$ and returns $\mu_{\rm KS}=0.6000000000$ |
| $\mathsf k_{\rm F}=0.4201$ | 4 | Rust: $0.4201432070$ |
| the table of results | 4 | Rust (every row); Python ($\Delta_0$, energy, first excited state, density, $dn_{\rm N}/d\mu_{\rm N}$, $c_{\rm s}$); Wolfram ($\Delta_0$ twice, both energies, first excited state, density) |
| HS and CJT agree on the energy to $10^{-12}$ | 4 | Wolfram: $-0.00011537061124978901$ and $-0.00011537061124979194$; largest difference from the Rust table of the two potentials $3.8\times10^{-12}$ |
| the density of the normal state, $0.00501$ | 4 | Rust: $0.0050095767$ |
| the figure | 4 | drawn by the Wolfram program from the table of the Rust program; inspected by eye |
| the table of the stepwise change of the coupling | 5 | Rust, the seven lines that begin with "G_pair ="; the document rounds them to four digits |
| a solution exists for every positive coupling (Cooper instability) | 5 | a standard result, stated without proof; the programs do not resolve gaps below $10^{-5}$, and the document does not claim those numbers |
| the split into kinetic and potential parts | 6 | a definition |
| the form of the kinetic part of the phase | 6 | taken from the literature (Section 7) |
| $c_{\rm s}^2=0.1659$, $c_{\rm s}=0.407$, and the two coefficients $8.837\times10^{-3}$ and $1.466\times10^{-3}$ | 6 | Rust: $0.1659368188$, $0.4073534323$, $0.0088366487$, $0.0014663254$; Python: $c_{\rm s}^2=0.1659373286$ |
| the worked example | 7 | arithmetic: $m_\star-\mu_{\rm N}=-0.171655$, $\sqrt{0.171655^2+0.094371^2}=0.19589$, $\tfrac12(1+0.171655/0.19589)=0.938$ |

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

The commands, given from the top folder of the repository of the project (the folder that contains the folder `code`), in
this order, because the Wolfram program reads the table of the three potentials that the Rust program writes:

```
(cd code/rust/superfluid && cargo run --release)
python3 code/python/superfluid.py
code/scripts/wolfram_run.sh code/wolfram/superfluid.wls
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

The Wolfram program is started by the script `wolfram_run.sh`. As the project requires, it uses the two applications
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

### 6.2 The three methods in Rust: the program `superfluid`

<!-- GQ:FILE code/rust/superfluid/Cargo.toml -->
File `code/rust/superfluid/Cargo.toml`:

```
lines    11
bytes    337
sha256   4967c6743e09074099cc53a9370f0c9fe348371a9f72ef48f70895fc3f9174a5
```

~~~~
[package]
name = "superfluid"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, items [4],[5]: the spin-zero superfluid of dark spinor pairs by the HS, CJT and KS methods (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/superfluid/src/main.rs -->
File `code/rust/superfluid/src/main.rs`:

```
lines    298
bytes    12475
sha256   0a1525727e40971ec5933fedcf33699c1c58c32076546d50f5c06a7fd6619a19
```

~~~~
//! superfluid -- PROJECT gq, items [4] and [5]: the condensation of pairs of
//! dark spinors into a spin-zero superfluid, by three methods:
//!   HS  (Hubbard-Stratonovich), CJT (Cornwall-Jackiw-Tomboulis), KS (Kohn-Sham).
//!
//! THE MODEL.  After the first breaking the dark spinor has two members, (+)
//! and (-), each a Dirac particle of mass m_star with two spin states.  At the
//! chemical potential mu_N of dark fermion number, a particle of momentum k
//! has the energy xi_-(k) = eps(k) - mu_N measured from mu_N, and an
//! antiparticle xi_+(k) = eps(k) + mu_N, with eps(k) = sqrt(k^2 + m_star^2).
//! The pair operator K of gq pairs a member (+) of momentum k and spin s with
//! a member (-) of momentum -k and spin -s, the two spin orders with opposite
//! signs (the spin singlet: spin zero, T3 = 0, N_f = 2): two pairs for each k
//! among the particles, and two among the antiparticles.
//! The attraction in this channel (zeugon exchange minus the repulsion of the
//! fermion-number boson) is represented by the reduced pairing interaction
//!     H_pair = -(G_pair/Vol) P^dagger P,   P = sum over k of (c_-k,down^(-) c_k,up^(+) - c_-k,up^(-) c_k,down^(+)),
//! with a coupling G_pair > 0 (dimension 1/mass^2) and momenta |k| <= k_max.
//!
//! HS.  Write H_pair with an auxiliary complex pair field Delta and integrate
//! out the fermions.  Result, relative to Delta = 0 (E_-+ = sqrt(xi_-+^2 + Delta^2)):
//!     V_HS(Delta) = Delta^2/G_pair - 2 Int d^3k/(2 pi)^3 [ (E_- - |xi_-|) + (E_+ - xi_+) ].
//! CJT.  The effective action for the composite (anomalous) propagator, with
//! the two-particle-irreducible part at lowest (Hartree-Fock-Bogoliubov)
//! order, evaluated on a propagator with the trial gap Delta, is the
//! variational energy
//!     V_CJT(Delta) = 2 Int [ xi_-(1 - xi_-/E_-) - (xi_- - |xi_-|) + xi_+(1 - xi_+/E_+) ] - G_pair chi(Delta)^2,
//!     chi(Delta) = Int d^3k/(2 pi)^3 [ Delta/E_- + Delta/E_+ ]   (the anomalous density).
//! KS.  Kohn-Sham scheme for superconductors at FIXED density n_N: a system of
//! non-interacting quasi-particles in a pairing potential Delta_KS and with a
//! chemical potential mu_KS chosen so that the density is n_N; the pairing
//! potential is Delta_KS = -dE_xc/dchi with E_xc = -G_pair chi^2, i.e.
//! Delta_KS = G_pair chi; the two equations are iterated to self-consistency.
//! Its potential is the energy at fixed density,
//!     V_KS(Delta) = [kinetic energy - G_pair chi^2 + mu n_N] at mu = mu(Delta; n_N), minus the same at Delta = 0.
//! All three have the stationarity condition (gap equation)
//!     1/G_pair = Int d^3k/(2 pi)^3 [ 1/E_- + 1/E_+ ],
//! and describe the same state at the stationary point, but differ away from it.
//! Density: n_N = 2 Int d^3k/(2 pi)^3 [ (1 - xi_-/E_-) - (1 - xi_+/E_+) ].
//!
//! STATES.  Ground state: the condensate; its energy density relative to the
//! normal state is V(Delta_0) < 0.  First excited state: one broken pair, two
//! quasi-particles, excitation energy 2 min_k E_-(k); the gap of one
//! quasi-particle is min_k E_-(k) (= Delta_0 when mu_N > m_star).
//! PHASE MODE (item [5]).  For Delta = |Delta| exp(i phi) the kinetic part of
//! the effective Lagrangian of the phase is fixed by the pressure P(mu_N):
//!     L_kin = (1/2)(dn/dmu)(d_t phi/2)^2 - (n_N/(2 mu_N)) (grad phi/2)^2,
//! so the speed of the phase mode is  c_s^2 = n_N / (mu_N dn/dmu).
//!
//! UNITS: k_max = 1.   Int d^3k/(2 pi)^3 = (1/(2 pi^2)) Int_0^1 k^2 dk.
//! NUMERICS: Simpson's rule on [0,k_F] and [k_F,1] separately (the integrands
//! have a kink at the Fermi momentum k_F); bisection for the gap equation;
//! golden-section search for the CJT minimum; damped iteration for KS.
//! BUILD AND RUN (from code/rust/superfluid): cargo run --release
//! OUTPUT: reports/superfluid/results_rust.tsv, recursion_rust.tsv, potentials_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865; // from the first breaking (document S1), units of k_max
const NSIMP: usize = 4000;

/// Int d^3k/(2 pi)^3 f(k) for |k| <= 1, with the interval split at ksplit
fn int3<F: Fn(f64) -> f64>(f: F, ksplit: f64) -> f64 {
    let seg = |a: f64, b: f64| -> f64 {
        if b <= a {
            return 0.0;
        }
        let h = (b - a) / NSIMP as f64;
        let g = |k: f64| k * k * f(k);
        let mut s = g(a) + g(b);
        for i in 1..NSIMP {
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
fn e(xi: f64, d: f64) -> f64 {
    (xi * xi + d * d).sqrt()
}
/// right side of the gap equation
fn gap_rhs(d: f64, mu: f64) -> f64 {
    int3(|k| 1.0 / e(eps(k) - mu, d) + 1.0 / e(eps(k) + mu, d), kf(mu))
}
fn v_hs(d: f64, mu: f64, g: f64) -> f64 {
    d * d / g
        - 2.0 * int3(
            |k| {
                let (xm, xp) = (eps(k) - mu, eps(k) + mu);
                (e(xm, d) - xm.abs()) + (e(xp, d) - xp)
            },
            kf(mu),
        )
}
fn chi(d: f64, mu: f64) -> f64 {
    int3(|k| d / e(eps(k) - mu, d) + d / e(eps(k) + mu, d), kf(mu))
}
/// kinetic energy measured from mu: 2 Int [xi_- (1 - xi_-/E_-) + xi_+ (1 - xi_+/E_+)]
fn kin_abs(d: f64, mu: f64) -> f64 {
    2.0 * int3(
        |k| {
            let (xm, xp) = (eps(k) - mu, eps(k) + mu);
            let a = if d > 0.0 { xm * (1.0 - xm / e(xm, d)) } else { xm - xm.abs() };
            let b = if d > 0.0 { xp * (1.0 - xp / e(xp, d)) } else { 0.0 };
            a + b
        },
        kf(mu),
    )
}
fn v_cjt(d: f64, mu: f64, g: f64) -> f64 {
    kin_abs(d, mu) - kin_abs(0.0, mu) - g * chi(d, mu).powi(2)
}
fn density(d: f64, mu: f64) -> f64 {
    2.0 * int3(
        |k| {
            let (xm, xp) = (eps(k) - mu, eps(k) + mu);
            if d > 0.0 {
                (1.0 - xm / e(xm, d)) - (1.0 - xp / e(xp, d))
            } else if xm < 0.0 {
                2.0
            } else {
                0.0
            }
        },
        kf(mu),
    )
}
/// HS: solve the gap equation by bisection (gap_rhs decreases with Delta)
fn solve_hs(mu: f64, g: f64) -> f64 {
    let (mut lo, mut hi) = (1e-12, 2.0);
    if gap_rhs(lo, mu) < 1.0 / g {
        return 0.0;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid, mu) > 1.0 / g {
            lo = mid
        } else {
            hi = mid
        }
    }
    0.5 * (lo + hi)
}
/// CJT: minimize the variational energy directly (golden section on [0, 1])
fn solve_cjt(mu: f64, g: f64) -> f64 {
    let r = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = (0.0, 1.0);
    let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
    let (mut fc, mut fd) = (v_cjt(c, mu, g), v_cjt(d, mu, g));
    for _ in 0..70 {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - r * (b - a);
            fc = v_cjt(c, mu, g);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + r * (b - a);
            fd = v_cjt(d, mu, g);
        }
    }
    0.5 * (a + b)
}
/// the chemical potential that gives the density n at the gap d
fn mu_of_n(n: f64, d: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.5);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if density(d, mid) < n {
            lo = mid
        } else {
            hi = mid
        }
    }
    0.5 * (lo + hi)
}
/// KS: self-consistent iteration at fixed density; returns (Delta_KS, mu_KS, iterations)
fn solve_ks(n: f64, g: f64) -> (f64, f64, usize) {
    let mut d = 0.05; // starting pairing potential
    let mut mu = mu_of_n(n, d);
    for it in 1..=400 {
        let d_next = 0.5 * d + 0.5 * g * chi(d, mu); // Delta_KS = G chi, with damping
        let mu_next = mu_of_n(n, d_next);
        if (d_next - d).abs() < 1e-11 && (mu_next - mu).abs() < 1e-11 {
            return (d_next, mu_next, it);
        }
        d = d_next;
        mu = mu_next;
        if d < 1e-13 {
            return (0.0, mu, it);
        }
    }
    (d, mu, 400)
}
/// energy at fixed density n, relative to the normal state energy f0 at the same density
fn v_ks(d: f64, n: f64, g: f64, f0: f64) -> f64 {
    let mu = mu_of_n(n, d);
    kin_abs(d, mu) - g * chi(d, mu).powi(2) + mu * n - f0
}

fn main() {
    let mu = 0.6; // chemical potential mu_N in units of k_max  (k_F = 0.4201)
    let g = 12.0; // G_pair in units of 1/k_max^2
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/superfluid/");

    let d_hs = solve_hs(mu, g);
    let d_cjt = solve_cjt(mu, g);
    let n = density(d_hs, mu);
    let (d_ks, mu_ks, iters) = solve_ks(n, g);
    let (e_hs, e_cjt) = (v_hs(d_hs, mu, g), v_cjt(d_cjt, mu, g));
    let f0 = {
        let m0 = mu_of_n(n, 0.0);
        kin_abs(0.0, m0) + m0 * n
    };
    let e_ks = v_ks(d_ks, n, g, f0);
    let qp_gap = (0..=20000).map(|i| e(eps(i as f64 / 20000.0) - mu, d_hs)).fold(f64::INFINITY, f64::min);
    let h = 1e-4;
    let dn = (density(solve_hs(mu + h, g), mu + h) - density(solve_hs(mu - h, g), mu - h)) / (2.0 * h);
    let cs2 = n / (mu * dn);
    let n_normal = 4.0 * kf(mu).powi(3) / (6.0 * PI * PI);

    let rows: Vec<(&str, f64)> = vec![
        ("m_star", M_STAR),
        ("mu_N", mu),
        ("k_F = sqrt(mu_N^2 - m_star^2)", kf(mu)),
        ("G_pair", g),
        ("Delta_0 (HS, gap equation)", d_hs),
        ("Delta_0 (CJT, minimum of the variational energy)", d_cjt),
        ("Delta_0 (KS, self-consistent iteration at fixed density)", d_ks),
        ("mu_KS returned by the KS iteration", mu_ks),
        ("KS iterations", iters as f64),
        ("ground state: V_HS(Delta_0) (condensation energy density)", e_hs),
        ("ground state: V_CJT(Delta_0)", e_cjt),
        ("ground state: V_KS(Delta_0) (fixed density)", e_ks),
        ("quasi-particle gap min_k E_-(k)", qp_gap),
        ("first excited state (one broken pair): 2 min_k E_-", 2.0 * qp_gap),
        ("density n_N in the superfluid", n),
        ("density of the normal state at the same mu_N", n_normal),
        ("dn/dmu", dn),
        ("phase stiffness in time (1/8) dn/dmu", dn / 8.0),
        ("phase stiffness in space n/(8 mu)", n / (8.0 * mu)),
        ("c_s^2 = n/(mu dn/dmu)", cs2),
        ("c_s", cs2.sqrt()),
        ("check |Delta_HS - Delta_CJT|", (d_hs - d_cjt).abs()),
        ("check |Delta_HS - Delta_KS|", (d_hs - d_ks).abs()),
        ("check |mu_KS - mu_N|", (mu_ks - mu).abs()),
        ("check |V_HS - V_CJT| at the minimum", (e_hs - e_cjt).abs()),
    ];
    let mut out = String::from("quantity\tvalue\n");
    for (k, v) in &rows {
        println!("{:62} {:.10}", k, v);
        let _ = writeln!(out, "{}\t{:.10e}", k, v);
    }
    let ok = d_hs > 1e-3
        && (d_hs - d_cjt).abs() < 1e-6
        && (d_hs - d_ks).abs() < 1e-6
        && (mu_ks - mu).abs() < 1e-6
        && (e_hs - e_cjt).abs() < 1e-9
        && e_hs < 0.0
        && e_ks < 0.0
        && cs2 > 0.0
        && cs2 < 1.0;
    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(out, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{root}results_rust.tsv"), out).expect("write");

    // the recursion over the potential: raise G_pair until all three methods give a resolved superfluid
    let mut rec = String::from("G_pair\tDelta_HS\tDelta_CJT\tDelta_KS\tall_three_above_1e-4\n");
    for gg in [0.5, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0] {
        let a = solve_hs(mu, gg);
        let b = solve_cjt(mu, gg);
        let (c, _, _) = solve_ks(density(a, mu), gg);
        let all = a > 1e-4 && b > 1e-4 && c > 1e-4;
        println!("G_pair = {:5.1}: Delta HS {:.6e}  CJT {:.6e}  KS {:.6e}  all three above 1e-4: {}", gg, a, b, c, all);
        let _ = writeln!(rec, "{}\t{:.8e}\t{:.8e}\t{:.8e}\t{}", gg, a, b, c, if all { 1 } else { 0 });
    }
    std::fs::write(format!("{root}recursion_rust.tsv"), rec).expect("write");

    let mut pot = String::from("Delta\tV_HS\tV_CJT\tV_KS\n");
    for i in 0..=60 {
        let d = i as f64 * 0.005;
        let _ = writeln!(pot, "{:.4}\t{:.8e}\t{:.8e}\t{:.8e}", d, v_hs(d, mu, g), v_cjt(d, mu, g), v_ks(d, n, g, f0));
    }
    std::fs::write(format!("{root}potentials_rust.tsv"), pot).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN superfluid_rust -->
Execution record of the program `superfluid_rust`:

```
program         superfluid_rust
language        Rust
command         cd code/rust/superfluid && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T09:03:47Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    33
output sha256   07b0ee95a1249d1c4acf167e05d5c5550eb97036e01ad16ed8a88a0d62df7d1a
```

Complete output of this execution (standard output and error output):

~~~~
m_star                                                         0.4283452879
mu_N                                                           0.6000000000
k_F = sqrt(mu_N^2 - m_star^2)                                  0.4201432070
G_pair                                                         12.0000000000
Delta_0 (HS, gap equation)                                     0.0943713398
Delta_0 (CJT, minimum of the variational energy)               0.0943713427
Delta_0 (KS, self-consistent iteration at fixed density)       0.0943713398
mu_KS returned by the KS iteration                             0.6000000000
KS iterations                                                  90.0000000000
ground state: V_HS(Delta_0) (condensation energy density)      -0.0001153706
ground state: V_CJT(Delta_0)                                   -0.0001153706
ground state: V_KS(Delta_0) (fixed density)                    -0.0001532757
quasi-particle gap min_k E_-(k)                                0.0943713399
first excited state (one broken pair): 2 min_k E_-             0.1887426799
density n_N in the superfluid                                  0.0070383618
density of the normal state at the same mu_N                   0.0050095767
dn/dmu                                                         0.0706931892
phase stiffness in time (1/8) dn/dmu                           0.0088366487
phase stiffness in space n/(8 mu)                              0.0014663254
c_s^2 = n/(mu dn/dmu)                                          0.1659368188
c_s                                                            0.4073534323
check |Delta_HS - Delta_CJT|                                   0.0000000029
check |Delta_HS - Delta_KS|                                    0.0000000000
check |mu_KS - mu_N|                                           0.0000000000
check |V_HS - V_CJT| at the minimum                            0.0000000000
ALL CHECKS PASS: true
G_pair =   0.5: Delta HS 4.296194e-7  CJT 4.274596e-7  KS 4.296270e-7  all three above 1e-4: false
G_pair =   2.0: Delta HS 3.176164e-6  CJT 3.173928e-6  KS 3.176193e-6  all three above 1e-4: false
G_pair =   4.0: Delta HS 1.403268e-4  CJT 1.403291e-4  KS 1.403270e-4  all three above 1e-4: true
G_pair =   6.0: Delta HS 3.675402e-3  CJT 3.675399e-3  KS 3.675402e-3  all three above 1e-4: true
G_pair =   8.0: Delta HS 1.875862e-2  CJT 1.875862e-2  KS 1.875862e-2  all three above 1e-4: true
G_pair =  10.0: Delta HS 4.965596e-2  CJT 4.965596e-2  KS 4.965596e-2  all three above 1e-4: true
G_pair =  12.0: Delta HS 9.437134e-2  CJT 9.437134e-2  KS 9.437134e-2  all three above 1e-4: true
~~~~
<!-- GQ:END -->

### 6.3 The independent computation in Python: the program `superfluid.py`

<!-- GQ:FILE code/python/superfluid.py -->
File `code/python/superfluid.py`:

```
lines    121
bytes    4372
sha256   3bccfefb309d7b3af7ef1af6e45d10a7dea74955ca0fd13e04465004b531f320
```

~~~~
#!/usr/bin/env python3
"""
superfluid.py -- PROJECT gq, items [4],[5]: independent check of the Rust
program "superfluid" (the spin-zero superfluid of pairs of dark spinors).

MODEL (as in the Rust program; units k_max = 1).  Two members (+), (-) of mass
m_star, chemical potential mu_N, eps(k) = sqrt(k^2 + m_star^2),
xi_-+ = eps -+ mu_N, E_-+ = sqrt(xi_-+^2 + Delta^2), pairing coupling G_pair:
    gap equation   1/G_pair = I[1/E_- + 1/E_+],   I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk
    V_HS(Delta)  = Delta^2/G_pair - 2 I[(E_- - |xi_-|) + (E_+ - xi_+)]
    n_N          = 2 I[(1 - xi_-/E_-) - (1 - xi_+/E_+)]
    c_s^2        = n_N / (mu_N dn/dmu)
METHOD (different from the Rust program on purpose): Gauss-Legendre quadrature
(96 nodes on each side of the Fermi momentum); the gap is found by minimizing
V_HS with a golden-section search (the Rust program solves the gap equation by
bisection); the gap equation is then evaluated as a check.
USE:    python3 code/python/superfluid.py        (standard library only)
OUTPUT: reports/superfluid/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

M_STAR, MU, G = 0.428345287865, 0.6, 12.0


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


def integral3(f, mu):
    """(1/(2 pi^2)) Int_0^1 k^2 f(k) dk, split at the Fermi momentum."""
    kf = math.sqrt(max(mu * mu - M_STAR ** 2, 0.0))
    total = 0.0
    for a, b in ((0.0, kf), (kf, 1.0)):
        if b > a:
            half, mid = 0.5 * (b - a), 0.5 * (a + b)
            total += half * sum(w * (mid + half * x) ** 2 * f(mid + half * x) for x, w in zip(XS, WS))
    return total / (2.0 * math.pi ** 2)


def eps(k):
    return math.hypot(k, M_STAR)


def v_hs(d, mu):
    return d * d / G - 2.0 * integral3(
        lambda k: (math.hypot(eps(k) - mu, d) - abs(eps(k) - mu)) + (math.hypot(eps(k) + mu, d) - (eps(k) + mu)), mu)


def gap_rhs(d, mu):
    return integral3(lambda k: 1.0 / math.hypot(eps(k) - mu, d) + 1.0 / math.hypot(eps(k) + mu, d), mu)


def density(d, mu):
    return 2.0 * integral3(
        lambda k: (1 - (eps(k) - mu) / math.hypot(eps(k) - mu, d)) - (1 - (eps(k) + mu) / math.hypot(eps(k) + mu, d)), mu)


def golden_min(f, a, b):
    r = (math.sqrt(5.0) - 1.0) / 2.0
    c, d = b - r * (b - a), a + r * (b - a)
    for _ in range(120):
        if f(c) < f(d):
            b, d = d, c
            c = b - r * (b - a)
        else:
            a, c = c, d
            d = a + r * (b - a)
    return 0.5 * (a + b)


def gap(mu):
    return golden_min(lambda d: v_hs(d, mu), 1e-3, 0.5)


def main():
    d0 = gap(MU)
    n = density(d0, MU)
    h = 1e-3
    dn = (density(gap(MU + h), MU + h) - density(gap(MU - h), MU - h)) / (2 * h)
    cs2 = n / (MU * dn)
    res = 1.0 / G - gap_rhs(d0, MU)
    rows = [("Delta_0 (minimum of V_HS)", d0), ("V_HS(Delta_0)", v_hs(d0, MU)), ("first excited state 2 Delta_0", 2 * d0),
            ("density n_N", n), ("dn/dmu", dn), ("c_s^2", cs2), ("c_s", math.sqrt(cs2)),
            ("check: residual of the gap equation at the minimum", res)]
    # comparison with the values printed by the Rust program
    ok = (abs(res) < 1e-6 and abs(d0 - 0.0943713398) < 1e-6 and abs(v_hs(d0, MU) + 1.153706e-4) < 1e-9
          and abs(cs2 - 0.16593682) < 1e-4)
    out = Path(__file__).resolve().parents[2] / "reports" / "superfluid" / "results_python.tsv"
    with open(out, "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:55s} {v:.10f}")
            fh.write(f"{k}\t{v:.10e}\n")
        fh.write(f"agrees with the Rust values (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN superfluid_python -->
Execution record of the program `superfluid_python`:

```
program         superfluid_python
language        Python
command         timeout -k 10 360 python3 code/python/superfluid.py
started (UTC)   2026-12-05T09:03:48Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    9
output sha256   6da3fd8a029c1c3eefee23d9e006ac8253d838d3eb717cc9ac3477f346cbecfc
```

Complete output of this execution (standard output and error output):

~~~~
Delta_0 (minimum of V_HS)                               0.0943713424
V_HS(Delta_0)                                           -0.0001153706
first excited state 2 Delta_0                           0.1887426848
density n_N                                             0.0070383618
dn/dmu                                                  0.0706929728
c_s^2                                                   0.1659373286
c_s                                                     0.4073540581
check: residual of the gap equation at the minimum      0.0000000007
AGREES WITH THE RUST PROGRAM: True
~~~~
<!-- GQ:END -->

### 6.4 The Wolfram program `superfluid.wls`, and the figure

<!-- GQ:FILE code/wolfram/superfluid.wls -->
File `code/wolfram/superfluid.wls`:

```
lines    61
bytes    5810
sha256   51bc23f8db9722b93a3cfb16f338d984e0cb07397243f93b0c73a5ee6659db2e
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
   superfluid.wls -- PROJECT gq, items [4],[5]: third, independent computation
   of the spin-zero superfluid of pairs of dark spinors, and the figure of the
   three effective potentials V_HS, V_CJT, V_KS.

   MODEL (units k_max = 1): eps(k) = Sqrt[k^2 + mstar^2]; xi-+ = eps -+ mu;
   E-+ = Sqrt[xi-+^2 + Delta^2];  I[f] = (1/(2 Pi^2)) Int_0^1 k^2 f dk;
     gap equation  1/G = I[1/E- + 1/E+];
     V_HS(Delta) = Delta^2/G - 2 I[(E- - |xi-|) + (E+ - xi+)];
     V_CJT(Delta) = 2 I[xi-(1 - xi-/E-) - (xi- - |xi-|) + xi+(1 - xi+/E+)] - G chi^2,
     chi = I[Delta/E- + Delta/E+];   n = 2 I[(1 - xi-/E-) - (1 - xi+/E+)].
   METHOD: NIntegrate with the Fermi momentum given as a break point; FindRoot
   on the gap equation; FindMinimum on V_CJT (an independent route to Delta_0).
   The KS curve of the figure is read from the table written by the Rust
   program (reports/superfluid/potentials_rust.tsv); the HS and CJT curves are
   computed here and compared with that table.
   RUN: code/scripts/wolfram_run.sh code/wolfram/superfluid.wls   (from the top folder of the repository)
   OUTPUT: reports/superfluid/results_wolfram.tsv; figures/fig_superfluid_potentials.pdf, .png
   =========================================================================== *)
mstar = 0.428345287865; mu = 0.6; g = 12.; kF = Sqrt[mu^2 - mstar^2];
eps[k_] := Sqrt[k^2 + mstar^2];
int[f_] := NIntegrate[k^2 f[k], {k, 0, kF, 1}, PrecisionGoal -> 11, AccuracyGoal -> 14, MaxRecursion -> 30]/(2 Pi^2);
En[x_, d_] := Sqrt[x^2 + d^2];
gapRhs[d_?NumericQ] := int[Function[k, 1/En[eps[k] - mu, d] + 1/En[eps[k] + mu, d]]];
vHS[d_?NumericQ] := d^2/g - 2 int[Function[k, (En[eps[k] - mu, d] - Abs[eps[k] - mu]) + (En[eps[k] + mu, d] - (eps[k] + mu))]];
chi[d_?NumericQ] := int[Function[k, d/En[eps[k] - mu, d] + d/En[eps[k] + mu, d]]];
vCJT[d_?NumericQ] := 2 int[Function[k, With[{xm = eps[k] - mu, xp = eps[k] + mu},
      xm (1 - xm/En[xm, d]) - (xm - Abs[xm]) + xp (1 - xp/En[xp, d])]]] - g chi[d]^2;
dens[d_?NumericQ] := 2 int[Function[k, (1 - (eps[k] - mu)/En[eps[k] - mu, d]) - (1 - (eps[k] + mu)/En[eps[k] + mu, d])]];
d0 = dd /. FindRoot[gapRhs[dd] == 1/g, {dd, 0.08, 0.12}];
d0cjt = dd /. Last[FindMinimum[vCJT[dd], {dd, 0.08, 0.05, 0.15}]];
rows = {{"Delta_0 (gap equation)", d0}, {"Delta_0 (minimum of V_CJT)", d0cjt}, {"V_HS(Delta_0)", vHS[d0]}, {"V_CJT(Delta_0)", vCJT[d0]},
   {"first excited state 2 Delta_0", 2 d0}, {"density n_N", dens[d0]}};
Scan[Print[StringPadRight[#[[1]], 34], ToString[#[[2]], InputForm]] &, rows];
tab = Select[Import["reports/superfluid/potentials_rust.tsv", "TSV"], Length[#] == 4 && VectorQ[#, NumericQ] &];   (* numeric rows only *)
maxDiff = Max[Table[Max[Abs[vHS[t[[1]]] - t[[2]]], Abs[If[t[[1]] > 0, vCJT[t[[1]]], 0] - t[[3]]]], {t, tab[[1 ;; ;; 6]]}]];
Print["largest difference from the Rust table of V_HS and V_CJT: ", ToString[maxDiff, InputForm]];
ok = Abs[d0 - 0.0943713398] < 10^-7 && Abs[d0cjt - d0] < 10^-5 && Abs[vHS[d0] + 1.153706*^-4] < 10^-9 && maxDiff < 10^-8;
Print["AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/superfluid/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"largest difference from the Rust table", ToString[maxDiff, InputForm]}, {"agrees with the Rust values (1 = yes)", If[ok, 1, 0]}}], "TSV"];
(* the labels of the figure are typeset with the symbols of the project: k_max in sans-serif, italic letters with roman labels *)
it[s_] := Style[s, Italic]; kmaxS = Subscript[Style["k", FontFamily -> "Helvetica"], "max"];
fig = ListLinePlot[{Transpose[{tab[[All, 1]], 10^4 tab[[All, 2]]}], Transpose[{tab[[All, 1]], 10^4 tab[[All, 3]]}], Transpose[{tab[[All, 1]], 10^4 tab[[All, 4]]}]},
   PlotStyle -> {Directive[RGBColor[0, 0.447, 0.698], AbsoluteThickness[2]], Directive[RGBColor[0.835, 0.369, 0], AbsoluteThickness[2], Dashed],
     Directive[RGBColor[0, 0.62, 0.451], AbsoluteThickness[2], DotDashed]},
   Frame -> True, FrameLabel -> {Row[{"pair field  |", "\[CapitalDelta]", "| / ", kmaxS}], Row[{Superscript["10", "4"], " ", Subscript[it["V"], "eff"], "(|", "\[CapitalDelta]", "|) / ", Superscript[kmaxS, "4"]}]},
   PlotRange -> {{0, 0.3}, {-2.5, 6}}, LabelStyle -> Directive[Black, 13], ImageSize -> 520,
   PlotLegends -> Placed[LineLegend[{Row[{"HS (fixed ", Subscript["\[Mu]", "N"], ")"}], Row[{"CJT (fixed ", Subscript["\[Mu]", "N"], ")"}], Row[{"KS (fixed density ", Subscript[it["n"], "N"], ")"}]}, LabelStyle -> 12], {0.3, 0.8}],
   Epilog -> {Black, PointSize[0.016], Point[{d0, 10^4 vHS[d0]}], Text[Style[Row[{"HS and CJT stationary point |", "\[CapitalDelta]", "| = ", ToString[NumberForm[d0, {3, 4}]], " ", kmaxS}], 11], {0.19, -2.1}]},
   PlotLabel -> Style[Row[{"Effective potentials of the pair field (", Subscript[it["G"], "pair"], " = 12/", Superscript[kmaxS, "2"], ", ", Subscript["\[Mu]", "N"], " = 0.6 ", kmaxS, ")"}], 12, Black]];
Export["figures/fig_superfluid_potentials.pdf", fig];
Export["figures/fig_superfluid_potentials.png", fig, ImageResolution -> 200];
Print["written figures/fig_superfluid_potentials.pdf and .png"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN superfluid_wolfram -->
Execution record of the program `superfluid_wolfram`:

```
program         superfluid_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/superfluid.wls
started (UTC)   2026-12-05T09:03:48Z
run time        4 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    11
output sha256   c9134e1f7cb57cb7571cb96e91d43a65d8c7714c835d0ff19c684234abf42d29
```

Complete output of this execution (standard output and error output):

~~~~
Delta_0 (gap equation)            0.0943713398272915
Delta_0 (minimum of V_CJT)        0.09437132809695882
V_HS(Delta_0)                     -0.00011537061124978901
V_CJT(Delta_0)                    -0.00011537061124979194
first excited state 2 Delta_0     0.188742679654583
density n_N                       0.007038361759118488
largest difference from the Rust table of V_HS and V_CJT: 3.784471217307961*^-12
AGREES WITH THE RUST PROGRAM: True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_superfluid_potentials.pdf and .png
~~~~
<!-- GQ:END -->

**The message in this output.** When the kernel writes the PNG file of the figure it prints the message
"RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed." The kernel wants to
fetch an add-on for the metadata of images from the internet, and on the computer of the project the kernel is not
allowed to use the internet (the setting of its add-on manager that allows the internet is switched off). The PNG file is written all the
same; it and the PDF file of the figure were inspected by eye and show the three curves, the legend and the labels. The
message appears only at the writing of a PNG file; the numbers of the program are computed and printed before it.

### 6.5 The programs that make the three versions of the document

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

1. **The model itself.** The reduced pairing interaction with a constant coupling and a sharp cutoff is an assumption.
   The document does not derive it from the exchange of the zeugon, and it says so.
2. **The three effective potentials** are derived by hand in the text. The programs do not derive them; they evaluate
   them, and they confirm two consequences of the derivations: the minimum of each potential lies at the root of the gap
   equation, and the Hubbard-Stratonovich and the Cornwall-Jackiw-Tomboulis potentials are equal at that point.
3. **The Kohn-Sham scheme for superconductors** (a pairing potential equal to minus the derivative of the
   exchange-correlation energy with respect to the anomalous density) is taken from the literature, written from the
   assistant's knowledge; the paper of Oliveira, Gross and Kohn was not opened.
4. **The Lagrangian of the phase mode** (the pressure evaluated at the invariant built from the chemical potential and
   the derivatives of the phase) is taken from the literature, written from the assistant's knowledge; the paper of Son
   was not opened. Its two coefficients were computed by the programs from the density and its derivative.
5. **At this order the three methods are one mean-field theory** written in three ways, which is why they agree. The
   agreement is a check of the programs and of the formulas, not an independent confirmation of the physics.
6. **Small couplings.** Gaps below $10^{-5}\,\mathsf k_{\max}$ are not resolved by the quadrature of the programs.
7. **The cited works.** None of the works listed in the document under "References" was read during this work.

## 8. Corrections and incidents

| date (UTC) | what happened | what was done |
|:--|:--|:--|
| 5 December 2026 | the first run of the Wolfram program compared its values with a row of the table of the Rust program that was not numeric | the import keeps numeric rows only; the program was run again |
| 5 December 2026 | a sentence of the first draft about the Kohn-Sham potential was vague about a factor | the document gives the exchange-correlation energy $-G_{\rm pair}\chi^*\chi$ and the potential $G_{\rm pair}\chi$ explicitly |
| 5 December 2026 | **deviation from rule 0 of the project.** The rule requires the applications WolframScript and Wolfram of the folder `/Applications`. The command `wolframscript` belongs to the first, but by default it started the kernel of a second Wolfram installation in the home folder of the computer; the Wolfram program of this document had been run on that kernel | a script that names the required kernel explicitly; a test at the top of the Wolfram program that stops it on any other kernel; the program run again on the required kernel: the table it writes was identical, byte for byte, to the one written before |
| 5 December 2026 | version 1 of the document used the dark spinor, the pairing matrix and the zeugon without defining them | version 2 states in its Section 1 what is taken as given and defines every symbol; it prints the programs and their outputs in an appendix |
| 5 December 2026 | two rounded numbers in the new paragraph of Section 1 were wrong in the last digit ($1.864106$, $0.342027$) | recomputed with Python and corrected to $1.864110$ and $0.342026$ before the document was committed |
| 5 December 2026 | the message of the kernel at the writing of the PNG file (Section 6.4) | explained in Section 6.4; the figure was inspected |
| 5 December 2026 | **an error in a formula of versions 1 and 2.** The pair operator of the model was printed as a sum over the two spin orders with equal signs. With equal signs the sum is not the pair of total spin zero but the member with zero spin component of the pairs of total spin one. The error was found when the pairing by a spin-dependent contact force was worked out for the coupling to gravity | version 3 prints the operator with the relative minus sign, $\hat P=\sum_{\vec k}(\hat c^{(-)}_{-\vec k,\downarrow}\hat c^{(+)}_{\vec k,\uparrow}-\hat c^{(-)}_{-\vec k,\uparrow}\hat c^{(+)}_{\vec k,\downarrow})$, and explains it. An exact check was added to the algebra program of the project: for slow particles the pairing matrix gives the antisymmetric combination of the two spins, whose total spin is zero. No number changes: the quasi-particle energies and the three effective potentials depend only on the magnitude of the pair field. The comment in the Rust program was corrected in the same way |

**The letters of the document (rule 8 of the project), 5 December 2026.** Rule 8 of the project asks that no symbol
stand for two different objects anywhere in the project. To apply it to this document, a program of the project
(`manuscript_symbols.py`, printed below) listed every letter of the mathematics of the document: each Greek letter, each
Latin letter in a special font and each italic Latin letter, with the accents and signs in front of it, its labels, its
subscripts and its superscripts, and, for a letter that stands inside a subscript or a superscript, the symbol that
carries it. The list was read letter by letter against the registry of the symbols of the project, and every letter
that stood for a second thing was changed: the two components of a two-component spinor are $\zeta_\uparrow$, $\zeta_\downarrow$ (they were written with the letter of a scalar field); the chemical potential of the Kohn-Sham scheme is $\mu_{\rm KS}$ in every formula; the pressure is $P_{\rm E}$; the momentum of a particle is the italic $\vec k$ everywhere (the sans-serif letter is kept for the cutoff $\mathsf k_{\max}$ and the Fermi momentum $\mathsf k_{\rm F}$). In the figure of the document the labels are now typeset with the symbols of the text, and the number in one of them is written by the program (it had been typed by hand and agreed with its output). The document says the same in the note of its version 4, in
the section that says how its results were obtained; that note quotes the former letters, which is why some of them
still stand in the list below. No statement and no number of the document changed.

**A fault of the first form of that program, said plainly.** The program was first written, on the same day, for the
manuscript of the project. In that form it listed an italic Latin letter only if no other letter stood directly in front
of it or behind it, and it did not list the letters inside subscripts and superscripts at all, although its description
claimed more. The assistant found this when it applied the program to the earlier documents of the project: a letter
that it had just read in a formula was missing from the list. The program was completed, and all lists were made and
read again; the list below is that of the completed program.

The list of the letters of the document as it now is (the file `reports/symbols/S4_superfluid.txt`, written by the program):

<!-- GQ:FILE reports/symbols/S4_superfluid.txt -->
File `reports/symbols/S4_superfluid.txt`:

```
lines    75
bytes    4196
sha256   6d76fca1a73d587656936ebf8ef0b59eba5049c151fa8d5b1cde6905905014c2
```

~~~~
The letters of the mathematics of the document docs/S4_superfluid.md
43 letters; 106 forms at the base level, 35 forms inside subscripts and superscripts.
Each entry: the form, and in brackets how often it occurs.
'base': the letter with what stands in front of it and behind it.
'script': the letter stands inside the subscript or superscript shown.

Greek alpha, base: \alpha_{\rm g} [2]
Greek chi, base: \chi [9]   \chi^2 [3]   \chi^* [1]   \partial\chi^* [1]
Greek Delta, base: \Delta [30]   \Delta_0 [18]   \Delta_{\rm KS} [7]   \Delta^* [1]
Greek Delta, script: \varphi_\Delta [13]   ]_{\mu_{\rm KS}=\mu_{\rm
      KS}(\vert\Delta\vert;n_{\rm N})} [1]
Greek epsilon, base: \epsilon_k [3]
Greek Gamma, base: \Gamma_2 [4]
Greek mu, base: \mu_{\rm N} [20]   \mu_{\rm KS} [7]   \mu [1]   \mu_{\rm N}^2 [1]
Greek mu, script: ]_{\mu_{\rm KS}=\mu_{\rm KS}(\vert\Delta\vert;n_{\rm N})} [2]
Greek phi, base: \phi [1]
Greek pi, base: \pi^2 [3]   \pi [1]
Greek Psi, base: \hat\Psi_{\rm ds} [3]   \hat\Psi^{\mathsf T}_{\rm ds} [1]
Greek psi, base: \psi' [2]   \psi [1]   \psi^{(+)\mathsf T} [1]   \psi^{(-)} [1]
      \psi^{\mathsf T} [1]
Greek sigma, base: \sigma_1 [1]
Greek tau, base: \tau_3 [3]
Greek varphi, base: \varphi_\Delta [11]
Greek varphi, script: e^{i\varphi_\Delta(x)} [1]   e^{i\varphi_\Delta} [1]
Greek xi, base: \xi^-_k [11]   \xi^+_k [8]   \xi [3]   \xi^- [3]   \xi^2 [2]   \xi^\mp_k [1]
Greek zeta, base: \zeta_\downarrow [2]   \zeta_\uparrow [2]   \zeta^{(+)}_\downarrow [1]
      \zeta^{(+)}_\uparrow [1]   \zeta^{(-)}_\downarrow [1]   \zeta^{(-)}_\uparrow [1]
sign hbar, base: \hbar [1]
sign nabla, base: \nabla [2]   \nabla^2 [1]
italic c, base: \hat c^{(\pm)}_{\vec k,s} [3]   c_{\rm s} [3]   \hat c [2]   \hat
      c^{(+)}_{\vec k,\downarrow} [1]   \hat c^{(+)}_{\vec k,\uparrow} [1]   \hat
      c^{(-)}_{-\vec k,\downarrow} [1]   \hat c^{(-)}_{-\vec k,\uparrow} [1]   \hat
      c^{(\pm)\dagger}_{\vec k,s} [1]   c [1]   c_{\rm s}^2 [1]
italic d, base: d [13]   d^3 [1]
italic E, base: E^-_k [10]   E^+_k [6]   E^- [4]   E [3]   E^3 [2]   E_{\rm xc} [2]
      E^\mp_k [1]   \partial E_{\rm xc} [1]
italic e, base: e^{i\varphi_\Delta(x)} [1]   e^{i\varphi_\Delta} [1]
italic G, base: G_{\rm pair} [24]   G_{\rm P} [4]
italic g, base: g_{\rm I} [5]   g_{\rm N} [3]
italic H, base: \hat H [1]
italic i, script: e^{i\varphi_\Delta(x)} [1]   e^{i\varphi_\Delta} [1]
italic k, base: \vec k [7]   k [5]   k^2 [2]
italic k, script: \xi^-_k [11]   E^-_k [10]   \int_k [9]   \xi^+_k [8]   E^+_k [6]
      \epsilon_k [3]   \hat c^{(\pm)}_{\vec k,s} [3]   \min_k [2]   E^\mp_k [1]   \hat
      c^{(+)}_{\vec k,\downarrow} [1]   \hat c^{(+)}_{\vec k,\uparrow} [1]   \hat
      c^{(-)}_{-\vec k,\downarrow} [1]   \hat c^{(-)}_{-\vec k,\uparrow} [1]   \hat
      c^{(\pm)\dagger}_{\vec k,s} [1]   \sum_{\vec k,s,\pm} [1]   \sum_{\vec k} [1]
      \xi^\mp_k [1]
italic M, base: M^2 [6]   M [1]
italic m, base: m_\star [8]   m_\star^2 [2]
italic n, base: n_{\rm N} [18]
italic n, script: ]_{\mu_{\rm KS}=\mu_{\rm KS}(\vert\Delta\vert;n_{\rm N})} [1]
italic P, base: \hat P [7]   P_{\rm E} [3]   \hat P^\dagger [3]   P [1]
italic S, base: S [1]
italic s, base: s [4]
italic s, script: \hat c^{(\pm)}_{\vec k,s} [3]   \hat c^{(\pm)\dagger}_{\vec k,s} [1]
      \sum_{\vec k,s,\pm} [1]
italic t, script: \partial_t [5]
italic V, base: V^{\rm CJT}_{\rm eff} [8]   V^{\rm HS}_{\rm eff} [7]   V^{\rm KS}_{\rm eff}
      [3]   V^{\rm X}_{\rm eff} [1]   V_{\rm ds} [1]
italic X, base: X [1]   X^{\mathsf T} [1]
italic x, base: x [2]
italic x, script: e^{i\varphi_\Delta(x)} [1]
mathsf E, base: \mathsf E_{\rm LL} [5]
mathsf k, base: \mathsf k_{\max} [8]   \mathsf k_{\max}^2 [8]   \mathsf k_{\rm F} [3]
      \mathsf k_{\max}^4 [2]
mathsf k, script: \int_0^{\mathsf k_{\max}} [1]
mathsf T, script: X^{\mathsf T} [1]   \hat\Psi^{\mathsf T} [1]   \psi^{(+)\mathsf T} [1]
      \psi^{\mathsf T} [1]
mathcal G, base: \mathcal G [3]
mathcal K, base: \hat{\mathcal K} [2]
mathcal L, base: \mathcal L^{\rm X}_{\rm kin} [2]   \mathcal L^{\rm X}_{\rm pot} [2]
      \mathcal L^{\rm CJT} [1]   \mathcal L^{\rm HS} [1]   \mathcal L^{\rm KS} [1]
      \mathcal L^{\rm X} [1]
word Sing, base: \mathsf{Sing} [5]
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
started (UTC)   2026-12-05T09:05:33Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    28
output sha256   aba196d4a9cf5cc35d2f5e7807379b01d0dd770f64483af1436813e32412b30c
```

Complete output of this execution (standard output and error output):

~~~~
manuscript_symbols: version 2: every letter, also next to another letter and inside subscripts and superscripts
manuscript_symbols: manuscript/toward_quantum_gravity.tex                 137 letters   655 base forms   396 script forms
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
| 0: the Wolfram applications of the folder `/Applications`; this computer; no stage longer than 360 seconds | met since the correction of Section 8; the longest program of this document ran 5 seconds |
| 1: written for first-year Ph.D. students; a provenance file | every term is defined in Section 1 of the document; this file is the provenance |
| 2: nothing invented; no shortcut | every number is the output of a program printed here; what is not verified is listed in Section 7 |
| 3: Markdown, LaTeX and PDF versions | the document and this file each exist as `.md`, `.tex` and `.pdf` |
| 4 and 10: complete in itself, no reference to other files | version 2 of the document defines every symbol it uses and mentions no other document; literature is cited for credit only |
| 5: pushed at once | committed and pushed to the repository of the project when made |
| 8: unique symbols | the symbols are those of the registry of the project; in particular $\mathsf k_{\max}$ is the cutoff (never $\Lambda$) and $\Delta$ is the pair field only. On 5 December 2026 every letter of the document was listed by a program and read against the registry; the letters that stood for a second thing were changed (Section 8 of this file, last part) |
| 9: commented source code, instructions, execution, figures | three programs in three languages (Rust, Python, Wolfram), each printed with its command and its output; one figure, made by a program |
| not yet met | item [5] asks for more than this document contains (Section 2 of this file) |
