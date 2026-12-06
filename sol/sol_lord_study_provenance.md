# Provenance of the independent Lord and gravity checks
Author: PROJECT gq

## 1. Primary source

The local copy of E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Phil. Soc. 69, 423 (1971), matched the requested SHA-256:

~~~~
c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275
~~~~

The paper was read in the authorized project folder through its local text layer. The Section 4 pages with ambiguous mathematical extraction were rendered locally for inspection, inside the restart build area. The equation page numbers are the journal's printed pagination. The copy of the paper and the rendered pages are private inputs, not publication assets. The local M31 context supplied the Hermitian-coordinate and spin-matrix conventions, which were checked by new programs. No earlier project's Lord verdicts are used as evidence.

## 2. Execution design

One Wolfram program uses a symbolic determinant-one two-by-two shear family and explicitly transforms the Clifford basis and connection. It also computes the Einstein tensors from the torsion-free Christoffel construction. A second Wolfram program uses polynomial metric-compatible connections with torsion to test curvature and cyclic identities. The independent Python program uses a different constant metric-compatible family for the curvature and cyclic checks, a separate simple shear for the representation-change sign, and exact rational radial points for the static vacuum check.

The additional checks of the differential and finite transformations test, respectively, a polynomial torsionful
family at an exact rational point and a position-dependent frame with a boost and a quarter-turn. The constant
torsionful Python family independently distinguishes the differential identity's sign, and the independent Python
shear check compares the corrected and printed transformed potentials at one sampled point.

The twisted Dirac-square checks use different spin representations, non-Abelian internal field configurations,
and spinor samples in flat expanding spacetime. Wolfram directly applies the symbolic Dirac operator twice
and then evaluates exactly; Python builds the local derivatives and geometric connection at its sample.
Both separately evaluate the covariant Laplacian, curvature contraction, and internal field strength. The
phase-fluid source check compares the derivative of the determinant-weighted pressure to the predicted
stress contraction. Wolfram differentiates symbolically in the mixed metric parameters; Python varies one
mixed direction numerically. The free-plane-wave stress normalization check concerns a free on-shell
sample, not the interacting spinor stress.

To reproduce, start in the project root. Use only `/Applications/WolframScript.app` and `/Applications/Wolfram.app`
through the guarded launcher. These are algebraic checks; the project's differential-equation rule is IDA in
Wolfram NDSolve and the owner's pure-Rust CVODE or IDA for Rust and Python, never RK4.

~~~~
timeout -k 5 340 code/scripts/check_wolfram_lock.sh
timeout -k 5 340 code/scripts/wolfram_run.sh sol/gravity.wls
timeout -k 5 340 code/scripts/wolfram_run.sh sol/lord_torsion.wls
timeout -k 5 340 python3 sol/independent.py
timeout -k 5 340 code/scripts/wolfram_run.sh sol/lord_rest.wls
timeout -k 5 340 python3 sol/lord_rest.py
timeout -k 5 340 code/scripts/wolfram_run.sh sol/coupled_source.wls
timeout -k 5 340 python3 sol/coupled_source.py
python3 code/python/claims_gate.py sol/sol_lord_study.md
timeout -k 5 340 code/scripts/build_doc.sh sol/sol_lord_study.md
~~~~

The original checks use `39150b2a9afd835a76e791f5e4d68a6d3b21c16e`. The two new sets use
`ba06d3b4471b69b1c99120698d08c2cae6cb64b8`, which also holds the coupled-source checks.
Coverage is the explicitly tested families or counterexamples.
[[n]]NOT COMPUTED: the spin-one and spin-two Bargmann--Wigner equivalences, the general affine transformation
and the interacting spinor-condensate source. A checked vacuum metric is not a sourced solution.[[/n]]
