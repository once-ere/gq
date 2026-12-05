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

To reproduce, start in the project restart root. Use only the launcher that explicitly selects the authorized WolframScript executable and the authorized Mathematica kernel. A successful run prints the installation path and the check IDs; failures give nonzero exit status.

~~~~
timeout -k 5 340 code/scripts/check_wolfram_lock.sh
timeout -k 5 340 code/scripts/wolfram_run.sh sol/gravity.wls
timeout -k 5 340 code/scripts/wolfram_run.sh sol/lord_torsion.wls
timeout -k 5 340 python3 sol/independent.py
python3 code/python/claims_gate.py sol/sol_lord_study.md
timeout -k 5 340 code/scripts/build_doc.sh sol/sol_lord_study.md
~~~~

The evidence revision is `c9cd1757ba0f26b9f1f6411e302f3483aec6f1bd`; the claims for the study are derived after that revision. Their coverage is the explicitly listed families or counterexamples, not unrelated formulas. [[n]]NOT COMPUTED: several printed steps in the Bargmann--Wigner equivalence, the complete finite affine and Lorentz transformations and the interacting spinor-condensate source. A checked vacuum metric is not a sourced solution for this project.[[/n]]
