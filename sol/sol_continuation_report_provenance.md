# Provenance of the continuation report
Author: PROJECT gq

## 1. Order and scope

The owner ordered the work continued to completion after the model change ("go", then "rebuild everything, correctly; do not stop", 5 December 2026). This provenance records how the continuation stages were computed and verified, and what their scope is. The work stayed in the isolated restart worktree on the `sol-restart` branch; the original branch was not modified, no history was rewritten, and nothing was tagged, released or submitted.

Before the continuation, the complete committed pipeline was re-run from scratch with `sol/reproduce.sh`, and the comparison was made with the version control system: every numerical result file, every ledger row and every LaTeX source reproduced byte-for-byte, and the PDF documents and figures were compared after rasterization and differed only in embedded compile timestamps, so the committed bytes were kept and the pinned evidence revisions remained valid. The pipeline now ends with a permanent reproducibility gate: it fails unless every tracked result table matches the committed state exactly.

## 2. How each stage was computed

**Relativistic bound.** The full positive-energy Dirac current-current tree amplitude, with retardation in the propagator, was evaluated over all sixteen spin channels at several fermion masses in Python floating point, the inverse-squared-mass scaling of its deviation from the static amplitude was measured, and the benchmark bound followed from the measured constant with a ten percent allowance. Wolfram evaluated the same deviation in exact arithmetic directly at the benchmark mass and confirmed the scaling across three decades of mass. The conclusion for the channel ordering uses only entrywise Perron-root monotonicity against the committed channel margins.

**Screening.** The finite-temperature static polarization was computed by an exact one-dimensional reduction derived in the program's commentary and verified in-code against the direct two-dimensional integral, the degenerate Lindhard limit and the zero-momentum compressibility limit. A regression identity checks that zero polarization reproduces the committed unscreened kernel. The screened onset is self-consistent: the polarization is evaluated at the bisected temperature. Python with Gauss quadratures and Rust with midpoint quadratures agree on the onset to better than one part in a thousand. During development a factor-of-two error in the angular average of the screened kernel builder was caught by exactly this zero-polarization regression identity before any result was committed; the identity is kept as a permanent check.

**Collective response.** The two-level response matrices were derived from the exact matrix elements of a split two-level system, with the normalization fixed by the requirement that the static phase response reproduce the gap equation. The initial decoupled amplitude scan showed a sub-threshold crossing; the coupled amplitude-phase operator, which is exact at this projection, removes it. Both the coupled scan and the located decoupled crossing were verified independently in Python (hand-written elimination and inverse iteration) and Wolfram (built-in determinants and singular values). A conditioning message from evaluating a determinant at its own zero was suppressed with an explanatory comment after confirming it is expected.

**Correction.** The first committed real form of the coupled operator placed the amplitude-phase cross blocks antisymmetrically, which flips the sign of the coupling contribution to the determinant; both languages carried the same error, so their mutual agreement did not catch it. It was caught when the finite-momentum Goldstone branch failed to appear where the exact closed identity requires it. Both programs were corrected to the symmetric real form, the zero-momentum scans were re-run, and the committed conclusion there (one sign on the sampled window, no sub-threshold crossing beyond the Goldstone) survives with new recorded determinant magnitudes. The correction and the re-verification were committed before any text relied on finite-momentum results.

**Finite-momentum sound.** At total pair momentum the quasiparticle-pair responses use the exact coherence combinations and an angular average that is closed because the kernel is an S-wave function of the relative momenta alone; a recorded check verifies that as the total momentum is taken to zero they reduce to the committed zero-momentum forms, and the saddle gap at arbitrary momentum is evaluated through the gap equation itself and verified against the saddle on the grid. The branch frequency is the determinant zero below the continuum, bisected after a scan; the two implementations agree on the extrapolated speed to better than one part in a thousand. The comparison with the leading projected-action prediction is a measured relative difference, and the trend check verifies that it is smaller at a thinner condensate.

**Maximum mass.** The mass curve reuses the committed regular-variable integrators; the Python scan brackets the peak and refines it by golden-section search, and Wolfram refines it independently with its own maximizer on the IDA integrations. The peak mass agrees across the implementations to one part in ten thousand, with the recorded peak densities differing by about one part in ten thousand as well, and the dilute-validity caveat at the peak is stated in the report.

**Sourced gravity.** The pair-fluid expansion has a closed form derived in the program's commentary, so both integrators were tested against an exact solution rather than against each other alone. The static sphere was integrated in the variable equal to the square root of the pressure, which keeps the surface regular; the weak-field solution was tested against the exact index-one Lane-Emden radius and mass, and a hundredfold-density solution recorded the relativistic deviation. Wolfram used the IDA solver and Python an implicit trapezoid scheme with surface-adaptive step halving; no classical fourth-order Runge-Kutta scheme was used anywhere.

## 3. Evidence, ledger and gating

The check outputs were committed before the report text was written, at the evidence revision `acc14bb413939c5a3ff680aa10509dc18b578f0a`; the checks strengthened in response to the independent review, the corrected coupled operator with the finite-momentum sound stage, and the maximum-mass stage were each committed before the statements that rely on them, and the ledger pins the revision `efd346ec4da694e8ea896bc83f10af15bd82d4ba` that contains them all. The earlier documents keep their original evidence revision. Claim identifiers of this report begin `SRD2-` and cite checks `SR2-*`. The cross-language scalar table was produced by a program that fails if any cross-implementation comparison exceeds its stated tolerance. The claims gate validated every claim against the regenerated ledger before the LaTeX build, and the earlier documents were re-gated against the same regenerated ledger. A passing gate is mechanical and is not a substitute for the separate review, whose report and disposition are kept beside this document.

## 4. Reproduction

Run from the restart worktree root on the project computer:

~~~~
bash sol/reproduce.sh
python3 sol/update_ledger.py
python3 code/python/claims_gate.py sol/sol_continuation_report.md
timeout -k 10 350 code/scripts/build_doc.sh sol/sol_continuation_report.md
~~~~

## 5. Limits

These stages test the committed static benchmark against specific corrections, each within a stated truncation. [[n]]NOT COMPUTED: loop corrections and crossed topologies; dynamic screening, vertex corrections and condensate feedback; damping of the collective branch beyond the collisionless truncation; the applicability conditions of the static turning-point criterion, the microscopic equation of state at the mass-peak densities, and any observational comparison; and the full relativistic many-body theory underlying the projected truncations.[[/n]] The project-wide requirements beyond these stages remain open, and no manuscript is represented as finished.
