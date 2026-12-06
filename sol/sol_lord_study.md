# Local spin frames and gravity: independent checks of Lord's Section 4
Author: PROJECT gq

This is a partial re-derivation with independent programs. The primary source is E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Phil. Soc. 69, 423 (1971), in particular printed pages 433--438. The equation numbers below identify tests of the printed paper. The paper's prose is paraphrased; the algebra uses notation defined here.

## 1. Fixed metric and spin-frame dictionary

[[d]]Let $\eta={\rm diag}(1,-1,-1,-1)$ and let $x^\mu$ be four real coordinates. Set $\sigma_0=1_2$, the two-by-two identity, and set $\sigma_1,\sigma_2,\sigma_3$ to the Pauli matrices with rows $(0,1),(1,0)$; $(0,-i),(i,0)$; and $(1,0),(0,-1)$, respectively. A point of M31 is the Hermitian matrix $X=x^\mu\sigma_\mu$. The dagger means complex conjugation followed by transpose. An element $A$ of ${\rm SL}(2,\mathbb C)$ is a complex two-by-two matrix of determinant one. The spin-frame matrix built from $A$ is $S_{\rm f}={\rm diag}((A^\dagger)^{-1},A)$. Lord's two-by-two representation-change matrix in this dictionary is $(A^\dagger)^{-1}$.[[/d]]

[[c:SRD-LFRAME]]The determinant of $X$ is $\eta_{\mu\nu}x^\mu x^\nu$, and the congruence $X\mapsto AXA^\dagger$ preserves it. To lift the change of frame to four-component spinors, put a frame matrix $\sigma$ in the upper off-diagonal block of a Clifford matrix and its adjugate in the lower block. For the tested determinant-one family the change of the Pauli frame by Lord's two-by-two congruence and the change of the Clifford matrices by $S_{\rm f}$ similarity agree. This checks the matrix dictionary for (4.1)--(4.5).[[/c]]

[[c:SRD-LCLIFF]]Fixed-metric compatibility requires more than linear independence of the Hermitian frame in (4.2): doubling only the time basis preserves independence but changes the square of the time Clifford matrix from $1_4$ to $4\,1_4$, where $1_4$ is the four-by-four identity.[[/c]]

## 2. Signs in the representation change

[[d]]Write $d_a$ for a frame directional derivative, $\psi$ for a four-component column, $\Gamma_a^{\rm L}$ for Lord's spinor connection, $\gamma^a$ for a Clifford matrix, and $D_a\psi=d_a\psi-\Gamma_a^{\rm L}\psi$ for his derivative on a lower spinor index. Latin frame indices run over the four directions. For tensor products the derivative acts on each slot and obeys the product rule. Let $\gamma_{bc}=[\gamma_b,\gamma_c]/2$ with indices lowered by $\eta$, and write $g_{\rm L}$ and $a^{\rm L}_{abc}$ for the coupling and the antisymmetric-last-two-index potential in $\Gamma^{\rm L}_a=(g_{\rm L}/2)a^{\rm L}_{abc}\gamma^{bc}$. A bracket is a matrix commutator.[[/d]]

[[c:SRD-LSIGN]]At fixed $d_a$, expand $(d_a-\Gamma_a^{\rm L\prime})(S_{\rm f}\psi)$. The coefficient of $\psi$ agrees with $S_{\rm f}(d_a-\Gamma_a^{\rm L})\psi$ when $\Gamma_a^{\rm L\prime}=S_{\rm f}\Gamma_a^{\rm L}S_{\rm f}^{-1}+(d_aS_{\rm f})S_{\rm f}^{-1}$. The printed derivative order in (4.31) leaves a nonzero error in a local shear; differentiating $S_{\rm f}S_{\rm f}^{-1}=1_4$ reverses the sign of that printed term.[[/c]]

[[c:SRD-LPROJ]]Use the fixed Clifford normalization ${\rm tr}(\gamma_b\gamma^e)=4\delta_b^e$, with $\delta_b^e$ the Kronecker delta. If $C_{ba}{}^e$ is the vector-frame connection in $D_a\gamma_b=d_a\gamma_b-[\Gamma_a^{\rm L},\gamma_b]-C_{ba}{}^e\gamma_e$, project the condition $D_a\gamma_b=0$ against $\gamma^e$ and divide the trace by four. The tested result for (4.20) is $C_{ba}{}^e=2g_{\rm L}a^{\rm L}_{ab}{}^e+\tfrac14{\rm tr}[(d_a\gamma_b)\gamma^e]$. Both implementations distinguish it from the printed coefficients.[[/c]]

[[c:SRD-LPOT]]The inhomogeneous matrix $\delta\Gamma_a=(d_a S_{\rm f})S_{\rm f}^{-1}$ projects to $\delta a^{\rm L}_{abc}=-{\rm tr}(\gamma'_{bc}\delta\Gamma_a)/(4g_{\rm L})$ in the changed bivector basis. Substituting it back into the connection recovers the matrix inhomogeneity. The tested coefficient and derivative order in (4.32) differ from the printed ones.[[/c]]

## 3. Affine geometry, torsion and the spin lift

[[d]]Write $\Gamma_{\rho\mu}{}^\sigma$ for the coordinate connection with the derivative index $\mu$ second in this notation. $D_\mu$ acts on an upper vector index by adding $\Gamma_{\rho\mu}{}^\sigma$, and on a lower one by subtracting it with the corresponding contraction. Define Lord's torsion $T^{\rm L}_{\mu\nu}{}^\sigma=\Gamma_{\mu\nu}{}^\sigma-\Gamma_{\nu\mu}{}^\sigma$ and his curvature $R^{\rm L}_{\mu\nu\rho}{}^\sigma=\partial_\nu\Gamma_{\rho\mu}{}^\sigma-\partial_\mu\Gamma_{\rho\nu}{}^\sigma+\Gamma_{\lambda\nu}{}^\sigma\Gamma_{\rho\mu}{}^\lambda-\Gamma_{\lambda\mu}{}^\sigma\Gamma_{\rho\nu}{}^\lambda$. The coordinate derivative is $\partial_\mu$. In the conventions of this study for metrics, $R^\sigma{}_{\rho\mu\nu}=-R^{\rm L}_{\mu\nu\rho}{}^\sigma$. The symbol $\sum_{\rm cyc}$ means the sum over the three cyclic orders of the first three named indices.[[/d]]

[[c:SRD-LHESS]]For the metric-connection samples, the covector Hessian obeys $[D_\mu,D_\nu]v_\rho=R^{\rm L}_{\mu\nu\rho}{}^\sigma v_\sigma+T^{\rm L}_{\mu\nu}{}^\sigma D_\sigma v_\rho$, when the inner derivative's index is also covariantly differentiated. The torsion terms in the symmetric connection part in (4.43) are reproduced for the constant-metric samples.[[/c]]

[[c:SRD-LBIANCHI]]The checked cyclic identity for the conventions above is $\sum_{\rm cyc} R^{\rm L}_{\mu\nu\rho}{}^\sigma=\sum_{\rm cyc}(D_\mu T^{\rm L}_{\nu\rho}{}^\sigma+T^{\rm L}_{\mu\nu}{}^\lambda T^{\rm L}_{\rho\lambda}{}^\sigma)$. The two nonzero-test families distinguish it from the opposite right-hand sign printed in (4.51).[[/c]]

[[c:SRD-L450]]The differential identity (4.50) holds exactly as printed in these conventions: the cyclic covariant derivative of Lord's curvature equals minus the cyclic contraction of his torsion with the curvature, verified on the polynomial family at an exact rational point and on an independent constant torsionful family in exact rational arithmetic, where the opposite sign fails in both.[[/c]]

[[c:SRD-L416]]The finite Lorentz transformation (4.16) of the potentials holds in the corrected form: with the position-dependent Clifford frame of a determinant-one shear and the combined spinor action of a boost composed with a quarter-turn, exactly one lower-index contraction convention reproduces the projected conjugated tensor part, and the inhomogeneous term carries the coefficient $-1/(4g_{\rm L})$ with the transformed derivation acting on $L$. The printed coefficient and derivative order fail, in exact algebra and in an independent numerical construction.[[/c]]

[[d]]Let $\omega_{ab\mu}$ be the metric Lorentz connection with both frame indices lowered, let $\Omega_\mu=\omega_{ab\mu}\gamma^a\gamma^b/4$, and write the spin derivative as $\partial_\mu+\Omega_\mu$. Thus the dictionary for the spinor-connection sign is $\Gamma^{\rm L}_\mu=-\Omega_\mu$. A tetrad $e^a{}_\mu$ is an invertible matrix of local covectors, with metric $g_{\mu\nu}=\eta_{ab}e^a{}_\mu e^b{}_\nu$ and inverse frame $e_a{}^\mu$.[[/d]]

[[c:SRD-LSPIN]]For the tested metric-compatible families the spin curvature of $\partial+\Omega$ is the vector curvature lowered on its frame indices and contracted with $\gamma^a\gamma^b/4$. With the corrected vector-connection normalization, the extra factor of two printed in (4.48) gives a mismatch. In the constant sectional curvature sample, its contraction in the square of the torsion-free slashed derivative gives $-R/4$, where $R=g^{\mu\nu}R^\rho{}_{\mu\rho\nu}$ is the Ricci scalar with the metric convention defined above.[[/c]]

[[c:SRD-LFRAMEOPS]]An explicit non-coordinate frame verifies the bracket-of-derivations form (4.7) and a nontrivial operator Jacobi check. A unit-determinant coordinate shear supplies an example of the integrability condition in (4.41) and the nonzero affine inhomogeneity in (4.42).[[/c]]

## 4. Two metric tests and scope of coupling

[[d]]The minimally coupled dark-spinor derivative is chosen as $\partial_\mu+\Omega_\mu-i g_{\rm d} A^j_\mu\tau_j/2$, where $A^j_\mu$ are the three dark internal vector fields, $\tau_j$ are the Pauli matrices on the dark doublet and $g_{\rm d}$ is their coupling. Define $\not D=e_a{}^\mu\gamma^a D_\mu$. The Einstein tensor notation is $G_{\mu\nu}=R_{\mu\nu}-g_{\mu\nu}R/2$. A classical stress tensor $T_{\mu\nu}$ would be computed from the variation of the full curved-space matter action with respect to the metric or tetrad, with the sign fixed consistently with the gravitational action.[[/d]]

[[c:SRD-LFRW]]The torsion-free flat expanding metric ${\rm diag}(1,-a_{\rm sc}^2,-a_{\rm sc}^2,-a_{\rm sc}^2)$ has time entry $G_{00}=3(\dot a_{\rm sc}/a_{\rm sc})^2$ and spatial diagonal entries $-(2a_{\rm sc}\ddot a_{\rm sc}+\dot a_{\rm sc}^2)$. Here $a_{\rm sc}$ is the scale factor and dots are proper-time derivatives.[[/c]]

[[c:SRD-LSTATIC]]For the vacuum static example the metric in $(t,r,\theta,\phi)$ coordinates is ${\rm diag}(f,-1/f,-r^2,-r^2\sin^2\theta)$, with $f=1-2M_{\rm geom}/r$ and exterior radius $r>2M_{\rm geom}$. $M_{\rm geom}$ is the mass in length units, and $\theta,\phi$ are spherical angles. The general symbolic Ricci tensor is zero in this exterior; independently the radial Ricci combinations are zero at three rational exterior points.[[/c]]

[[n]]NOT COMPUTED: the curved-space stress tensor of the interacting condensate, the torsion contribution to its binding, a sourced static solution for the dark fluid, and a full curved-space operator check with the dark internal fields turned on. These metrics are tests of conventions rather than gravitating solutions for the new pair.[[/n]]

## 5. Coverage of the printed argument

| Printed material | Independent coverage in this study |
|:--|:--|
| (4.1)--(4.5) | Chiral-frame dictionary and a fixed-metric counterexample. |
| (4.6)--(4.16) | Non-coordinate bracket, the connection sign in the fixed-frame gauge transformation, and the full finite potential transformation (4.16) in its corrected form. |
| (4.17)--(4.25) | Clifford projection in (4.19)--(4.20). [[n]]NOT COMPUTED: a line-by-line audit of the finite frame-change trace and volume-form steps.[[/n]] |
| (4.26)--(4.29) | [[n]]NOT COMPUTED: the spin-one and spin-two Bargmann--Wigner tensor equivalences.[[/n]] |
| (4.30)--(4.32) | Direct tests of the spinor derivative and bivector coefficient. |
| (4.33)--(4.44) | Coordinate shear and special metric-connection checks. [[n]]NOT COMPUTED: every tetrad index conversion and the general affine transformation law.[[/n]] |
| (4.45)--(4.51) | Covector commutator, spin lift, the cyclic torsion identity, and the differential identity (4.50), which holds as printed. [[n]]NOT COMPUTED: every spinor Hessian index step.[[/n]] |
| Section 5 | Source attribution (printed p. 442): Lord treats setting torsion to zero as essential to his proposal. [[n]]NOT COMPUTED: a re-derivation of the paper's full interacting spin-two system.[[/n]] |

To reproduce the exact algebra, use the project's guarded Wolfram launcher for `sol/gravity.wls`, `sol/lord_torsion.wls` and `sol/lord_rest.wls` from the project root. Run the independent sample checks with `python3 sol/independent.py` and `python3 sol/lord_rest.py`. The programs print the verdict of each test.
