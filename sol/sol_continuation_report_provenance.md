# Provenance of the continuation report
Author: PROJECT gq

## 1. Order and scope

The owner ordered the work continued to completion after the model change ("go", then "rebuild everything, correctly; do not stop", 5 December 2026). The restart began in the isolated `sol-restart` worktree. At the owner's direction the later work, including the Section F solver migration, was committed and pushed from the primary checkout on `main`.

Before the continuation, the complete committed pipeline was re-run from scratch with `sol/reproduce.sh`, and the comparison was made with the version control system: every numerical result file, every ledger row and every LaTeX source reproduced byte-for-byte, and the PDF documents and figures were compared after rasterization and differed only in embedded compile timestamps, so the committed bytes were kept and the pinned evidence revisions remained valid. The pipeline now ends with a permanent reproducibility gate: it fails unless every tracked result table matches the committed state exactly.

## 2. How each stage was computed

**Relativistic bound.** The full positive-energy Dirac current-current tree amplitude, with retardation in the propagator, was evaluated over all sixteen spin channels at several fermion masses in Python floating point, the inverse-squared-mass scaling of its deviation from the static amplitude was measured, and the benchmark bound followed from the measured constant with a ten percent allowance. Wolfram evaluated the same deviation in exact arithmetic directly at the benchmark mass and confirmed the scaling across three decades of mass. The conclusion for the channel ordering uses only entrywise Perron-root monotonicity against the committed channel margins.

**Screening.** The finite-temperature static polarization was computed by an exact one-dimensional reduction derived in the program's commentary and verified in-code against the direct two-dimensional integral, the degenerate Lindhard limit and the zero-momentum compressibility limit. A regression identity checks that zero polarization reproduces the committed unscreened kernel. The screened onset is self-consistent: the polarization is evaluated at the bisected temperature. Python with Gauss quadratures and Rust with midpoint quadratures agree on the onset to better than one part in a thousand. During development a factor-of-two error in the angular average of the screened kernel builder was caught by exactly this zero-polarization regression identity before any result was committed; the identity is kept as a permanent check.

**Collective response.** The two-level response matrices were derived from the exact matrix elements of a split two-level system, with the normalization fixed by the requirement that the static phase response reproduce the gap equation. The decoupled amplitude scan detects a sub-threshold crossing; the coupled amplitude-phase scan has one sign at the sampled nonzero frequencies. The two computations use Python elimination and inverse iteration and Wolfram built-in determinants and singular values. The samples are a check of signs on the grid, not an analytic exclusion of other roots. A conditioning message from evaluating a determinant at its own zero was suppressed after confirming it is expected.

**Correction.** The first committed real form of the coupled operator placed the amplitude-phase cross blocks antisymmetrically, which flips the sign of the coupling contribution to the determinant; both languages carried the same error, so their mutual agreement did not catch it. It was caught when the finite-momentum Goldstone branch failed to appear where the exact closed identity requires it. Both programs were corrected to the symmetric real form, the zero-momentum scans were re-run, and the committed conclusion there (one sign on the sampled window, no sub-threshold crossing beyond the Goldstone) survives with new recorded determinant magnitudes. The correction and the re-verification were committed before any text relied on finite-momentum results.

**Finite-momentum sound.** At total pair momentum the quasiparticle-pair responses use the exact coherence combinations and an angular average that is closed because the kernel is an S-wave function of the relative momenta alone; a recorded check verifies that as the total momentum is taken to zero they reduce to the committed zero-momentum forms, and the saddle gap at arbitrary momentum is evaluated through the gap equation itself and verified against the saddle on the grid. The branch frequency is the determinant zero below the continuum, bisected after a scan; the two implementations agree on the extrapolated speed to better than one part in a thousand. The comparison with the leading projected-action prediction is a measured relative difference, and the trend check verifies that it is smaller at a thinner condensate.

**Maximum mass.** The Python scan brackets the peak of the CVODE mass curve and refines it by golden-section search. Wolfram independently maximizes the IDA mass curve. The cross-check compares the mass, central density and radius at the peak across the implementations, and the CVODE stage tightens its own tolerances to check stability.

**Sourced gravity.** Both integrators were tested against the exact expanding solution. The static sphere was integrated in the square root of the pressure, which keeps the surface regular; both implementations use the same small fraction of central density as the surface threshold. The weak-field solution was tested against the exact index-one Lane-Emden radius and mass, and a hundredfold-density solution recorded the relativistic deviation. Python now calls a pure-Rust CVODE executable from the owner's SUNDIALS port, pinned at `f656982a9eed262f5d99a7dba1753f3f19171f87`. Wolfram uses IDA under the guarded launcher. This replaces the earlier hand-written Python integrator; archived results remain at their original revisions.

**Turning-point comparison.** The proper rest-mass count was integrated alongside the mass. The CVODE stage locates two close extrema using quadratic fits to sampled equilibria; the IDA stage uses separate direct maximizations. The mass is below the proper rest-mass count at each CVODE sample and at one IDA density. This comparison does not test the radial dynamics by itself.

**Radial dynamics.** At a density below and another above the mass peak, CVODE evolves the Sturm--Liouville displacement and its flux alongside the equilibrium variables, while Wolfram IDA evolves relative displacement and Lagrangian pressure. The pressure boundary condition is approached from positive surface densities. Each calculation checks the sampled number of interior nodes; CVODE also varies the cutoff and integration tolerance. A separate zero-frequency root versus central density is compared with the earlier static mass peak.

**Remaining printed equations of the source.** The differential identity of its Section 4 was verified as printed on the polynomial symbolic family at an exact rational point and on an independent constant family in exact rational arithmetic; the finite potential transformation was verified in its corrected form on a position-dependent frame, with an internal calibration check that fixes the transcription of the lower-index Lorentz factors before the inhomogeneous term is tested, in exact algebra and in an independent numerical construction. These claims and their checks live in the source study document.

**Medium frequency dependence.** The first-transfer calculation replaces the static kernel as a sensitivity test. The subsequent frequency-coupled calculation includes the absolute difference and sum transfer indices obtained by folding positive and negative frequencies. Python uses Gauss--Legendre momentum and angle quadratures; Rust uses midpoint quadratures. The finite core supplies a lower bound and the analytic thermal weight and interaction norm control the infinite-frequency tail on each radial grid. Both codes repeat the endpoint verdicts at another resolution. The uniform singlet bound follows from the screened denominator shift being nonnegative: while the signed singlet is positive it decreases with the shift, and when negative its magnitude is at most the charged strength. In the triplet the monotone exchange part is bounded between zero and its unscreened zero-momentum value, before subtracting the contact. These bounds concern the stated projected kernel, without normal self-energy feedback.

**Relic benchmark.** The cross-section times relative velocity at threshold is checked at two mass ratios by comparing numerical extrapolation with exact threshold algebra. The freeze-out calculation uses CVODE with a relative yield tolerance check. At the same mass and physical inputs, Wolfram independently integrates the logarithm of the yield with IDA. The log variable and a short starting step let machine-arithmetic IDA resolve the small late-time yield; the calculation checks that it reaches the endpoint before reading the yield. The cosmological constants, bath and annihilation channel are stated inputs.

**Population and association.** Python uses the fitted mass and the vacuum binding to convert the assumed mean
and halo densities into number densities and to evaluate the association threshold. Wolfram checks the energy
inequality with exact inputs and independently computes the ideal-gas ratios. The direct on-shell radiation
threshold only excludes the one-real-zeugon channel within the regulated momentum support. The density and
ideal-gas temperature comparisons do not solve a population evolution.

## 3. Evidence, ledger and gating

The current continuation ledger pins `ba06d3b4471b69b1c99120698d08c2cae6cb64b8`, which contains the updated checks as well as the earlier continuation evidence. Claim identifiers of this report begin `SRD2-` and cite checks `SR2-*`. The scalar table is produced by a program that fails if any cross-implementation comparison exceeds its tolerance. The claims gate verifies the regenerated ledger before LaTeX compilation. A separate audit of the preceding continuation identified scope and metrics that needed qualification; its findings and the author's response are recorded separately. The gate is not an independent reading.

## 4. Reproduction

Run from the primary project checkout. Use `/Applications/WolframScript.app` and `/Applications/Wolfram.app`
through the launcher and IDA in Wolfram NDSolve. The pipeline builds the owner's pure-Rust CVODE for the
Python differential-equation stages; RK4 is prohibited.

~~~~
bash sol/reproduce.sh
python3 sol/update_ledger.py
python3 code/python/claims_gate.py sol/sol_continuation_report.md
timeout -k 10 350 code/scripts/build_doc.sh sol/sol_continuation_report.md
~~~~

## 5. Limits

These stages test the benchmark within stated truncations. [[n]]NOT COMPUTED: loop corrections and crossed topologies; the nonlinear frequency-dependent gap, vertex corrections and condensate feedback; damping of the collective branch beyond the collisionless truncation; higher radial overtones and the microscopic equation of state at the mass-peak densities; the remaining annihilation channels, the dark-sector temperature and observational constraints on the relic benchmark; and the full relativistic many-body theory underlying the projected truncations.[[/n]] The project-wide requirements beyond these stages remain open, and no manuscript is represented as finished.
