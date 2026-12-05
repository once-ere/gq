# Restart symbol provenance and source scope
Author: PROJECT gq

This is the namespace record for the checked restart calculation. It distinguishes the source verification, the symbols actually used, and the remaining project-wide audit.

## 1. Source boundary

The original input set consists of the M31 context in three formats, its worked-check provenance in three formats, scanned papers, Mathematica notebooks and local prompt records. A read-only SHA-256 and length audit verified the archived research inputs; the active local prompt is an expected revision rather than a byte-for-byte archive match. The unchecked prompt archives are recorded as present and ignored. Fingerprinting is identity verification, not symbol review.

The direct notation sources for these restart reports are the M31 context and E. A. Lord's 1971 paper. The first supplies the Hermitian matrix coordinates, the chiral Dirac normalization and the label for the spinor charge representation. The second supplies local representation transformations, its opposite sign convention for the spinor derivative, and its coordinate index order for torsion and curvature. The other Clifford, octonion, calibration, higher-dimensional Lovelock, Bessel and universe wave-function sources are not used as evidence for the computed restart claims. Their project-wide symbol reconciliation is not established by this record.

## 2. Conventions used here

| Source ambiguity | Restart resolution |
|:--|:--|
| Interval versus a coordinate norm | `eta` is the flat Minkowski metric. The curved metric carries two coordinate indices. A positive Euclidean norm of relative momentum is used only in the cutoff calculation. |
| Original local Clifford and spin matrices | The Dirac matrices carry a vector index; the Pauli matrices of spin and of the compact internal factor are separate. `gamma_ch` is the chirality matrix. |
| Lorentz action on points versus a change of spin frame | `A` in the gravity study is the determinant-one matrix acting directly on the Hermitian point. The four-component `S_f` lifts the frame congruence by the inverse Hermitian adjoint of `A`. The adjoint Higgs `Phi` is unrelated to either. |
| Lord's two connections | `Gamma_L` with the Lord label is the spinor connection in his subtraction convention; `Omega` is the spin connection in the addition convention. The two-lower-index coordinate connection reserves its second slot for the derivative in the study. |
| Lord's torsion and curvature versus metric convention | `T_L` and `R_L` retain the explicit Lord label, index order and signs defined in the gravity calculation. The Ricci scalar without that label belongs to the metric convention. |
| Couplings and masses | `g_L` is Lord's coefficient, `g_d` the compact dark gauge coupling, and `G_N` Newton's constant. `m` is the fermion mass; `M_Z` and `M_W` are the gauge-vector masses; `M_geom` is the static gravitational length. |
| Cutoff versus cosmological constant | `k_max` is the momentum cutoff. The capital Greek lambda is reserved for the cosmological constant. The lower-case lambda with a qualifier is a potential coefficient. |
| Spin labels, orbital labels and frequency | Total pair spin is a representation label, `ell` is orbital angular momentum, and the dimensionless pair-mode frequency is `omega` without a frame index. The indexed `omega_abmu` is the Lorentz connection. |
| Potential, kinetic matrices, pressure | A Legendre polynomial carries its orbital index. `K_ell` is an attraction kernel using the specified radial measure. The stand-alone `P` in the cosmology calculation is pressure. |
| Normalization of energy and density | `E_star` is cutoff squared divided by fermion mass. The one-particle chemical potential in the pairing calculation excludes the rest energy. In cosmology, densities instead use the stated reference Hubble rate and reduced Planck mass. |
| Temperature, torsion and the cosmic scale | `mathcal T` with the chemical potential is normalized temperature, the torsion and stress tensors carry indices, and `a_sc` alone denotes cosmological scale factor. `v_h` is a Higgs scale and is never the cosmic scale. |
| Polarization and response functions | `chi_0` with the momentum transfer is the static density response of the normal gas; the indexed `chi_11`, `chi_22`, `chi_12` are the amplitude, phase and mixed pair responses at the saddle. `C_scr` converts the density response into the squared-mass shift `delta(q)`. |
| Retardation and currents | `q_0` is the energy transfer in the relativistic tree amplitude, distinct from the spatial transfer `q`; `u` with a momentum is a positive-energy Dirac spinor and `E_p` its one-particle energy. |
| Expansion and sphere constants | `A` and `B` are the rest and quartic coefficients of the pair-fluid density in the expansion; `K` is the polytropic coefficient, `rho_c` the central rest-mass density, and the index-one Lane-Emden length is the inverse square root of two pi times Newton's constant over `K`. |

## 3. Status and reproduction

The inventory is regenerated locally by `python3 sol/source_inventory.py` from the restart root. The manifest is read-only. The frame and matrix conventions were exercised by `sol/model.wls`, `sol/gravity.wls`, `sol/lord_torsion.wls` and `sol/independent.py`; the continuation symbols above are exercised by `sol/relativistic.py`, `sol/screening.py`, `sol/modes.py` and `sol/sourced_gravity.py` with their twins. This scope record does not claim to be a complete symbol crosswalk for all original notebooks and papers. That broader reconciliation remains an unmet project requirement.
