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

[[c:SRD-L450]]The printed minus sign of the differential identity (4.50) passes two exact tests in these conventions: one rational point of the polynomial connection and an independent constant torsionful connection. In both, the cyclic covariant derivative of Lord's curvature equals minus the cyclic contraction of his torsion with the curvature, and the opposite sign fails.[[/c]]

[[c:SRD-L416]]For the position-dependent Clifford frame of a determinant-one shear and the spinor action of a boost composed with a quarter-turn, one of the tested lower-index contractions reproduces the projected conjugated tensor part. The corrected (4.16), with coefficient $-1/(4g_{\rm L})$ and the transformed derivation acting on $L$, passes the exact rational-point test and matches at the independently sampled numerical shear point. The unmodified printed combination fails in both tests.[[/c]]

[[d]]Let $\omega_{ab\mu}$ be the metric Lorentz connection with both frame indices lowered, let $\Omega_\mu=\omega_{ab\mu}\gamma^a\gamma^b/4$, and write the spin derivative as $\partial_\mu+\Omega_\mu$. Thus the dictionary for the spinor-connection sign is $\Gamma^{\rm L}_\mu=-\Omega_\mu$. A tetrad $e^a{}_\mu$ is an invertible matrix of local covectors, with metric $g_{\mu\nu}=\eta_{ab}e^a{}_\mu e^b{}_\nu$ and inverse frame $e_a{}^\mu$.[[/d]]

[[c:SRD-LSPIN]]For the tested metric-compatible families the spin curvature of $\partial+\Omega$ is the vector curvature lowered on its frame indices and contracted with $\gamma^a\gamma^b/4$. With the corrected vector-connection normalization, the extra factor of two printed in (4.48) gives a mismatch. In the constant sectional curvature sample, its contraction in the square of the torsion-free slashed derivative gives $-R/4$, where $R=g^{\mu\nu}R^\rho{}_{\mu\rho\nu}$ is the Ricci scalar with the metric convention defined above.[[/c]]

[[c:SRD-LFRAMEOPS]]An explicit non-coordinate frame verifies the bracket-of-derivations form (4.7) and a nontrivial operator Jacobi check. A unit-determinant coordinate shear supplies an example of the integrability condition in (4.41) and the nonzero affine inhomogeneity in (4.42).[[/c]]

## 4. Two metric tests and scope of coupling

[[d]]The minimally coupled dark-spinor derivative is chosen as $\partial_\mu+\Omega_\mu-i g_{\rm d} A^j_\mu\tau_j/2$, where $A^j_\mu$ are the three dark internal vector fields, $\tau_j$ are the Pauli matrices on the dark doublet and $g_{\rm d}$ is their coupling. Define $\not D=e_a{}^\mu\gamma^a D_\mu$. The Einstein tensor notation is $G_{\mu\nu}=R_{\mu\nu}-g_{\mu\nu}R/2$. A classical stress tensor $T_{\mu\nu}$ would be computed from the variation of the full curved-space matter action with respect to the metric or tetrad, with the sign fixed consistently with the gravitational action.[[/d]]

[[c:SRD-LFRW]]The torsion-free flat expanding metric ${\rm diag}(1,-a_{\rm sc}^2,-a_{\rm sc}^2,-a_{\rm sc}^2)$ has time entry $G_{00}=3(\dot a_{\rm sc}/a_{\rm sc})^2$ and spatial diagonal entries $-(2a_{\rm sc}\ddot a_{\rm sc}+\dot a_{\rm sc}^2)$. Here $a_{\rm sc}$ is the scale factor and dots are proper-time derivatives.[[/c]]

[[c:SRD-LSTATIC]]For the vacuum static example the metric in $(t,r,\theta,\phi)$ coordinates is ${\rm diag}(f,-1/f,-r^2,-r^2\sin^2\theta)$, with $f=1-2M_{\rm geom}/r$ and exterior radius $r>2M_{\rm geom}$. $M_{\rm geom}$ is the mass in length units, and $\theta,\phi$ are spherical angles. The general symbolic Ricci tensor is zero in this exterior; independently the radial Ricci combinations are zero at three rational exterior points.[[/c]]

### 4.1 Internal gauge curvature and the source action

[[d]]Write $\mathcal A_\mu=-ig_{\rm d}A^j_\mu\tau_j/2$ for the internal connection and $D_\mu=\partial_\mu+\Omega_\mu+\mathcal A_\mu$ for the product spin and internal derivative. The two connection terms act on different factors of the spinor's vector space. For local internal rotation $U$ and frame lift $S$, the product $SU$ acts on the spinor and the transformed connection is $\mathcal K'_\mu=SU\,\mathcal K_\mu(SU)^{-1}-(\partial_\mu(SU))(SU)^{-1}$ for $\mathcal K_\mu=\Omega_\mu+\mathcal A_\mu$. The minimally coupled equation for spinor $\Psi_{\rm d}$ of mass $m$ is $(i\not D-m)\Psi_{\rm d}=\delta V_{\rm int}/\delta\bar\Psi_{\rm d}$ for a local singlet interaction energy $V_{\rm int}$. Define $\gamma^\mu=e_a{}^\mu\gamma^a$, $\gamma^{\mu\nu}=[\gamma^\mu,\gamma^\nu]/2$, and $\mathcal F_{\mu\nu}=\partial_\mu\mathcal A_\nu-\partial_\nu\mathcal A_\mu+[\mathcal A_\mu,\mathcal A_\nu]$. Write $D^2=g^{\mu\nu}(D_\mu D_\nu-\Gamma_{\nu\mu}{}^\sigma D_\sigma)$, where the subtraction differentiates the covector index of the inner derivative.[[/d]]

[[c:SRD-LCOUP]]For torsion-free flat FLRW with time-dependent scale factors and non-Abelian internal fields, the direct squared Dirac operator on the two tested spinor samples agrees with $D^2-R/4+\gamma^{\mu\nu}\mathcal F_{\mu\nu}/2$. An exact rational calculation and an independent floating-point calculation use different backgrounds and spinor samples. Dropping the gauge-curvature term gives a nonzero residual in each.[[/c]]

[[d]]The free on-shell symmetric spinor stress in flat spacetime is $T_{\mu\nu}^{\rm D}=(i/4)\bar\Psi_{\rm d}(\gamma_\mu\overleftrightarrow{\partial_\nu}+\gamma_\nu\overleftrightarrow{\partial_\mu})\Psi_{\rm d}$, where the double arrow subtracts the derivative acting on the left. The separate low-density pair-fluid source uses a real phase $\varphi$, its timelike gradient $q_\mu=\partial_\mu\varphi$, and $X=\sqrt{g^{\mu\nu}q_\mu q_\nu}$. For $X>m_{\rm B}$, the pressure action is $\int d^4x\sqrt{-g}\,P(X)$ with $P(X)=(X-m_{\rm B})^2/(4\lambda_{\rm B})$, positive quartic $\lambda_{\rm B}$ and pair rest energy $m_{\rm B}$. Define $u_\mu=q_\mu/X$ as the unit flow covector and $n=P'(X)$ as the rest pair number density. Varying $\varphi$ gives $\nabla_\mu(nu^\mu)=0$. With gravitational action $-\int d^4x\sqrt{-g}\,R/(16\pi G_{\rm N})$ in the metric convention used here, the effective Einstein source equation is $G_{\mu\nu}=8\pi G_{\rm N}T_{\mu\nu}$, where $G_{\rm N}$ is Newton's constant.[[/d]]

[[c:SRD-LFREE]]For the sampled free plane wave with $\bar u u=2m$, the symmetric spinor stress gives $2p_\mu p_\nu$ in a numerical Dirac spinor check, where $p_\mu$ is the wave's covariant momentum.[[/c]]

[[c:SRD-LFLUID]]Differentiating the pair-fluid pressure action with respect to the inverse metric reproduces $T_{\mu\nu}=(\rho+P)u_\mu u_\nu-Pg_{\mu\nu}$ in two mixed-metric tests. The Legendre relation $\rho=Xn-P$ gives $\rho=m_{\rm B}n+\lambda_{\rm B}n^2$ and $P=\lambda_{\rm B}n^2$, the form of the effective pair source used for static spheres and homogeneous expansion.[[/c]]

[[n]]NOT COMPUTED: the metric variation of the full microscopic interacting spinor and scalar sector, a propagating torsion contribution to pair binding, and the consistency of the pair-fluid truncation at high density. The pressure-action source is a classical fluid model matched to a projected quantum pair calculation, not an interacting quantum stress expectation value.[[/n]]

## 5. Coverage of the printed argument

| Printed material | Independent coverage in this study |
|:--|:--|
| (4.1)--(4.5) | Chiral-frame dictionary and a fixed-metric counterexample. |
| (4.6)--(4.16) | Non-coordinate bracket, the connection sign in the fixed-frame gauge transformation, and sampled tests of the corrected finite potential transformation (claim SRD-L416). |
| (4.17)--(4.25) | Clifford projection in (4.19)--(4.20). [[n]]NOT COMPUTED: a line-by-line audit of the finite frame-change trace and volume-form steps.[[/n]] |
| (4.26)--(4.29) | [[n]]NOT COMPUTED: the spin-one and spin-two Bargmann--Wigner tensor equivalences.[[/n]] |
| (4.30)--(4.32) | Direct tests of the spinor derivative and bivector coefficient. |
| (4.33)--(4.44) | Coordinate shear and special metric-connection checks. [[n]]NOT COMPUTED: every tetrad index conversion and the general affine transformation law.[[/n]] |
| (4.45)--(4.51) | Covector commutator, spin lift, the cyclic torsion identity, and two exact tests of the printed differential-identity sign (claim SRD-L450). [[n]]NOT COMPUTED: every spinor Hessian index step.[[/n]] |
| Section 5 | Source attribution (printed p. 442): Lord treats setting torsion to zero as essential to his proposal. [[n]]NOT COMPUTED: a re-derivation of the paper's full interacting spin-two system.[[/n]] |

To reproduce the algebra, use the guarded launcher for `sol/gravity.wls`, `sol/lord_torsion.wls`,
`sol/lord_rest.wls` and `sol/coupled_source.wls` from the project root. Run the independent
Python samples with `python3 sol/independent.py`, `python3 sol/lord_rest.py` and `python3 sol/coupled_source.py`.
