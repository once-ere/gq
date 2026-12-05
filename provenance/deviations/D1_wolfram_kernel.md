# Provenance note D1: the Wolfram kernel used before 5 December 2026 was not the one of /Applications/Wolfram.app
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026

## 1. The rule, and what was found

Rule 0 of PROJECT gq says that the local applications `/Applications/WolframScript.app` and `/Applications/Wolfram.app`
must be used for every Wolfram computation. On 5 December 2026 the assistant re-read the rules line by line and checked
which applications its runs had really used. Result:

1. The command `wolframscript` that was used in every run is a link to
   `/Applications/WolframScript.app/Contents/MacOS/wolframscript`. This part of the rule was met from the start.
2. That program, called without further options, started the Wolfram kernel of a **second installation**, located at
   `/Users/nsh/Documents/Wolfram/15.0.1/Wolfram App 15.0 and English Documentation/Wolfram.app`, and not the kernel of
   `/Applications/Wolfram.app`. This part of the rule was therefore **not met** in any Wolfram run of 4 and 5 December
   before this note: the checks of Lord's paper (parts 1 and 2 and the dictionary), the algebra of the dark sector, the
   first symmetry breaking, the superfluid, and the first check of gravity.

The evidence: the list of processes taken on 4 December when a run had to be stopped shows the kernel under
`/Users/nsh/Documents/Wolfram/15.0.1/...`; and on 5 December the expression `$InstallationDirectory`, evaluated by a
plain call of `wolframscript`, returned that same folder. Both installations report the same version, 15.0.1 for Mac OS X
ARM (64-bit), of 2 July 2026.

## 2. Why it happened

The assistant verified at the start that `wolframscript` existed and worked, and that it belonged to
`/Applications/WolframScript.app`, but did not verify which kernel it starts. That check was omitted; it is the
assistant's error, not a limitation of the computer.

## 3. What was done

1. A script `code/scripts/wolfram_run.sh` now runs every Wolfram program with
   `/Applications/WolframScript.app/Contents/MacOS/wolframscript -local /Applications/Wolfram.app/Contents/MacOS/WolframKernel`,
   under the time limit of rule 0 (stop signal at 360 seconds, kill signal 10 seconds later).
2. Every Wolfram program of the repository now begins with a test of `$InstallationDirectory` and stops with exit code 3
   if the kernel is not the one of `/Applications/Wolfram.app`.
3. All seven Wolfram programs were run again on the prescribed kernel, together with all other programs of the project,
   by `code/scripts/run_all.sh`; the record of these runs is the table `reports/runs/RUNS.tsv` and the output files beside it.

## 4. Result of the repetition

Every one of the 13 programs ended with exit code 0. The tables of results written by the Wolfram programs
(`reports/lord/checks_part1_wolfram.tsv`, `checks_part2_wolfram.tsv`, `dictionary_wolfram.tsv`, `reports/dark/algebra_wolfram.tsv`,
`first_breaking_wolfram.tsv`, `reports/superfluid/results_wolfram.tsv`, `reports/gravity/flrw_wolfram.tsv`) are **identical, byte for
byte**, to the tables committed from the earlier runs (the version control system reports no change in them). No verdict
and no number of the project changes. The two figures were made again by the prescribed kernel.

## 5. What this means for the earlier documents

Statements in documents written before this note that the Wolfram programs were run with "Mathematica 15.0.1 with
WolframScript 1.14.0" are true, but they did not say that the kernel was not the one of `/Applications/Wolfram.app`. From
this note on, every execution record of the project is made with the two applications of `/Applications`.
