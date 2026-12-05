# Handoff T2: the stage "symbolic checks in the two space-times" after the run that exceeded 360 seconds
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026

## 1. State of the stage

The stage is **finished**. The run that exceeded the limit of 360 seconds was caused by an error in the first version of
the program `code/wolfram/check_gravity_metrics.wls`: variables of sums carried the same names as a coordinate. The
program was corrected and run again; it ends in about 2 seconds and all eight of its checks are verified. Nothing of the
stage remains to be done. This file exists because rule 0 of the project requires a named handoff file for every stage
that exceeded the limit; it tells a later worker how to repeat the stage and what to watch for.

## 2. How to repeat the stage

From the top folder of the repository:

```
code/scripts/wolfram_run.sh code/wolfram/check_gravity_metrics.wls
```

Never start the program in another way: the bare command `wolframscript`, without the name of a kernel, chooses a
kernel by itself, and on the computer of the project it would start a copy of the Wolfram application that is not
licensed and is off limits. The script names the two applications of `/Applications` and applies the limit of 360
seconds, with a kill signal 10 seconds later.

The program prints one line for each check and writes the table `reports/gravity/metrics_wolfram.tsv` with the columns
id, what, verdict. The eight checks are: M1A and M1B (the scalar curvature from the spin connection equals the one from
the Christoffel symbols, in the Friedmann-Lemaitre-Robertson-Walker universe and in the static metric); M2A and M2B (the
square of the Dirac operator, with the term $-R/4$, where $R$ is the scalar curvature); M3 (the two Friedmann
equations); M4 (conservation of the energy-momentum tensor of a homogeneous dark spinor); M5 (the Dirac operator in the
static metric); M6 (the equations of hydrostatic equilibrium from Einstein's equations).

## 3. What to watch for when the program is changed

1. In the Wolfram Language the variable of a `Sum` or a `Table` is a global symbol. Never give such a variable the name
   of a coordinate or of a function of the problem (`r`, `t`, `m`, ...). The program uses `iI`, `iJ`, `iK`, `iL`, `mu`, `nu`, `la`,
   `rh`, `sg` for this purpose.
2. Each check is limited to 60 seconds inside the program. If a new check reports "NOT FINISHED", it has not been
   verified: simplify the check, do not raise the limit beyond what keeps the whole program far below 360 seconds.
3. A verdict "FAILS" that is preceded by an error message of the kernel is an error of the program until shown
   otherwise.
