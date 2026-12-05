# Handoff T1: how to continue the second check of Lord's Section 4
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 4 December 2026

## 1. The stage

**Stage:** item [7](ii) of PROJECT gq, the program check of the equations of Section 4 of E. A. Lord, "General
relativity from gauge invariance", Proc. Camb. Phil. Soc. 69, 423 (1971), that involve fields varying in space-time:
(4.7a), (4.26) to (4.29) (their enabling identities), and (4.33) to (4.51).

**State when the limit was reached.** The first part of the checks (`code/wolfram/check_lord_part1.wls`, 29 exact
checks of Lord's Section 1 and of the first-derivative equations of Section 4) is complete; its table is
`reports/lord/checks_part1_wolfram.tsv`. The second part (`code/wolfram/check_lord_part2.wls`) is written but its first
run did not finish within 360 seconds (provenance note `T1_check_lord_part2.md` in this folder).

## 2. What to do

1. Replace every polynomial field by its Taylor polynomial of total degree at most 3 at $x=0$, and truncate every
   product and every matrix inverse at degree 3 (a function that drops the monomials of total degree 4 or more,
   applied after each product; the inverse of a matrix $h=h_0+\delta h$ with constant $h_0$ by
   $h_0^{-1}\sum_{n=0}^{3}(-\delta h\,h_0^{-1})^n$, truncated). The values at $x=0$ of all derivatives of order at most 3 are
   then exact and unchanged.
2. Keep the random seed (`SeedRandom[19710423]`), the list of checks (S4-18 to S4-32) and the verdict rules.
3. Run the program with a limit that also ends a kernel that ignores the stop signal. (Corrected on 5 December 2026:
   the first version of this file gave here the bare command `wolframscript`. That command must never be used: without
   the name of a kernel it chooses a kernel by itself, and on the computer of the project it chooses a copy of the
   Wolfram application that is not licensed and is off limits. The script below names the two applications of
   `/Applications` and applies the limit of 360 seconds with a kill signal 10 seconds later.)

```
code/scripts/wolfram_run.sh code/wolfram/check_lord_part2.wls
```

4. Record every verdict in `reports/lord/checks_part2_wolfram.tsv` (columns: id, equation, what, verdict, detail).
5. Check the same equations independently with the Rust program of the Lord study, in floating point at random points,
   and compare the verdicts.

## 3. What must not be done

No verdict of the second part may be stated before a run that finishes has produced it. In particular the
coefficient in Lord's (4.48) (printed as $\tfrac12$) is not yet checked by a program; the hand computation of the gq
assistant suggests that it depends on the factor in (4.20), which the first part found to be off by 2, but this is a
hypothesis until a program confirms it.
