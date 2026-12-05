# Provenance note T2: the first run of check_gravity_metrics.wls exceeded 360 seconds
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026

## 1. What happened

Rule 0 of PROJECT gq says: if any stage takes more than 360 seconds, stop it, write a provenance note that states the
text of the command and why it is important, write a named handoff file for possibly continuing the stage, notify the
author, and continue with the other stages. This note is that provenance note. The handoff file has the name
`HANDOFF_T2_check_gravity_metrics.md` and lies in the same folder.

**The command** (run from the top folder of the repository on the computer of the project, 5 December 2026, started at
about 02:02 UTC and stopped at about 02:08 UTC):

```
time code/scripts/wolfram_run.sh code/wolfram/check_gravity_metrics.wls 2>&1 | cut -c1-250
```

The script `wolfram_run.sh` starts the program `wolframscript` of the application `/Applications/WolframScript.app` on the
kernel of the application `/Applications/Wolfram.app`, with the limit of rule 0: it sends the stop signal after 360
seconds and the kill signal 10 seconds later.

**What the program is, and why it is important.** Item [7](v) of the author's task asks for the coupling of the dark
spinor to gravity to be worked out in at least two space-times: the spatially flat Friedmann-Lemaitre-Robertson-Walker
universe and one static example. The program `check_gravity_metrics.wls` (Wolfram Language) checks, by symbolic
computation in these two space-times, the statements on which that part of the project rests: that the scalar curvature
computed from the spin connection equals the one computed from the Christoffel symbols; the formula for the square of the
Dirac operator, with its term $-R/4$; the two Friedmann equations; the conservation of the energy-momentum tensor of a
homogeneous dark spinor; the form of the Dirac operator in the static metric; and the equations of hydrostatic
equilibrium that follow from Einstein's equations in the static metric.

**What happened.** Within a few seconds the program printed four lines, each with the verdict "verified", for the four
checks in the Friedmann-Lemaitre-Robertson-Walker universe. It then printed the error message
"D::ivar: 2 is not a valid variable" several times, then the line "M1B FAILS" for the first check in the static metric,
and then nothing more. The script stopped the kernel at the limit; the shell reported a total time of 6 minutes and
10 seconds (360 seconds, plus the 10 seconds before the kill signal). No result of this run is used, and none is claimed.
In particular the verdict "FAILS" of this run is not a finding about physics (Section 2).

## 2. Diagnosis: an error of the program

In the Wolfram Language the variable of a `Sum` or of a `Table` is an ordinary global symbol that is given numerical
values while the sum runs. The first version of the program used the names `r`, `m`, `l` and `n` for such variables inside
the function that computes the Christoffel symbols and the curvature, for example

```
chr = Table[(1/2) Sum[gi[[l, r]] (D[g[[r, m]], X[[n]]] + ...), {r, 4}], {l, 4}, {m, 4}, {n, 4}]
```

and in the static metric the radial coordinate is also called `r` (and the mass function was called `m`). Inside the sum
the coordinate `r` therefore had the value 1, 2, 3 or 4, and the derivative with respect to the coordinate became
"D[..., 2]", which is not a derivative: hence the error messages. The expressions that resulted were wrong and very
large; the command `FullSimplify` applied to them did not return before the limit. In the first space-time the
coordinates are called `t, x1, x2, x3`, no name collides, and the four checks ran correctly.

The cause is thus an error of the assistant in writing the program, not a limitation of the computer and not a property
of the equations.

## 3. Remedy, and the result of the new run

1. Every variable of a sum or table in the program now has a name that is never used for a coordinate or a function
   (`iI`, `iJ`, `iK`, `iL` for frame indices; `mu`, `nu`, `la`, `rh`, `sg` for coordinate indices), and the mass function is
   called `mass`. A comment in the program explains the danger.
2. Each check is now evaluated under a limit of 60 seconds inside the program; a check that does not finish is
   reported as "NOT FINISHED", never as verified, so that the program as a whole cannot approach 360 seconds.
3. The corrected program was run as a new run with the same command. It ended in 2.2 seconds with exit code 0, and all
   eight checks (M1A, M2A, M3, M4, M1B, M2B, M5, M6) have the verdict "verified".

The first version of the program was not committed to the repository; the lines quoted above are from it.
