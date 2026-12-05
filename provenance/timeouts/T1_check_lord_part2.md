# Provenance note T1: the run of check_lord_part2.wls exceeded 360 seconds
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 4 December 2026

## 1. What happened

Rule 0 of PROJECT gq says: if any agent or stage takes more than 360 seconds, stop it, write a provenance note that
states the text of the command and why it is important, write a named handoff file for possibly continuing the stage,
notify the author, and continue with the other stages. This note is that provenance note. The handoff file is
`HANDOFF_T1_check_lord_part2.md` in the same folder.

**The command** (run from the top folder of the repository on the computer M5MAX, 4 December 2026):

```
time timeout 360 wolframscript -file code/wolfram/check_lord_part2.wls 2>&1 | tail -25
```

**Warning added on 5 December 2026: this command is printed as the record of what was run; it must never be run
again.** The bare command `wolframscript`, without the name of a kernel, chooses a kernel by itself, and on the computer
of the project it started a copy of the Wolfram application that is not licensed and that the owner of the computer has
declared off limits. Wolfram programs of the project are started only with `code/scripts/wolfram_run.sh`.

**What it should have done.** The program `code/wolfram/check_lord_part2.wls` (Wolfram Language, run by WolframScript
1.14.0 with Mathematica 15.0.1) checks, in exact arithmetic, the equations of Section 4 of E. A. Lord, "General
relativity from gauge invariance", Proc. Camb. Phil. Soc. 69, 423 (1971) that involve fields varying in space-time:
the Jacobi identity (4.7a); the metric relations (4.34) to (4.36); the commutator coefficients (4.39); their transformation
(4.40) and (4.41); the definition of the affine connection (4.37), (4.38) and its transformation law (4.42); the
symmetric and skew parts (4.43), (4.44); the commutator of covariant derivatives on vectors and on spinors (4.45) to
(4.48); and the Bianchi identities with torsion (4.49) to (4.51).

**Why it is important.** Item [7](ii) of the author's task requires that every equation of Lord's Section 4 be checked
against Lord's own definitions by programs. The first program (`check_lord_part1.wls`, 29 checks, 2.4 seconds) covered
the equations with first derivatives only; this second program covers the rest, and in particular the coefficient in
(4.48), which fixes how the curvature of the spinor connection is related to the Riemann tensor.

**What happened.** The program printed nothing within 360 seconds (its output was buffered by `tail`). The `timeout`
command sent its stop signal at 360 seconds, but the Wolfram kernel started by WolframScript did not stop; it was
found still running after 7 minutes and 3 seconds and was then stopped by hand (`kill -9` of the three processes:
`timeout`, `wolframscript`, `WolframKernel`). No result of this run exists, and none is claimed.

## 2. Diagnosis

The program represents fields by polynomials in the four coordinates and, in several places, inverts $4\times4$
matrices whose entries are polynomials (the frame $h_a{}^\mu$, the matrix $G^\mu{}_\nu$, and the matrix of the operators
$d_\rho$). The inverse of such a matrix is a matrix of rational functions whose numerators and denominators have high
degree; the program then differentiates these rational functions up to three times and multiplies them in sums of up
to $4^5$ terms before it evaluates them at the point $x=0$. This growth of intermediate expressions is the likely cause
of the long run time. Nothing indicates an error in the mathematics of the program, but this is a judgement, not a
measured fact: the run produced no output.

**Remedy.** Only the values at $x=0$ of the fields and of their first three derivatives are needed. All quantities can
therefore be replaced by their Taylor polynomials of total degree at most 3 about $x=0$, and every product and every
inverse can be truncated at degree 3 (the inverse by the finite series
$h^{-1}=h_0^{-1}\sum_{n=0}^{3}(-\delta h\,h_0^{-1})^n$, where $h_0$ is the value at $0$ and $\delta h=h-h_0$). This keeps
every intermediate expression a polynomial of degree at most 3 in four variables, and gives exactly the same values at
$x=0$ of all derivatives of order at most 3 (the dropped terms have degree at least 4).

**A second remedy, for the rule itself.** Every long computation of PROJECT gq is from now on run through
`timeout -k 10 360`, which sends the stop signal at 360 seconds and the kill signal ten seconds later, so that a kernel
that ignores the stop signal is ended as well.

## 3. What is done next

The program is rewritten with the truncated Taylor arithmetic of Section 2 (same checks, same random seed, same verdict
rules) and run again as a new run, with the command given in the handoff file; its result will be reported in the
document of the Lord study and in `reports/lord/checks_part2_wolfram.tsv`. This note is not changed by that new run: it
records only the run that exceeded the limit.
