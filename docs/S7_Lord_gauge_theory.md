# Lord's gauge theory of gravitation, read and understood
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 4 December 2026, version 1

## 0. What this document is

**The paper.** E. A. Lord, "General relativity from gauge invariance", Proceedings of the Cambridge Philosophical
Society 69 (1971) 423-442. In this document it is called *Lord's paper*, and an equation number in square brackets,
such as [4.14], is the number that the equation carries in Lord's paper. The paper is not reproduced here; every
equation that PROJECT gq uses is written again, derived step by step, in the symbols of PROJECT gq, so that a reader can
follow the argument without the paper.

**The idea of the paper, in one paragraph.** The equations of free particles with spin can be written with the
$2\times2$ Pauli matrices. These matrices are not unique: any other set obtained from them by $\sigma^\mu\mapsto S\sigma^\mu S^\dagger$,
with a complex $2\times2$ matrix $S$ of determinant 1, serves equally well. Lord calls this freedom the group of the
*changes of representation*. He lets $S$ depend on the point of space-time (he makes the group *local*, as in a
Yang-Mills theory) and asks what auxiliary fields are then needed to keep the equations invariant. The auxiliary fields
turn out to be a connection for spinors, a connection for vectors and a field of frames; he shows that, when their
coupling constant tends to zero, they become the potentials of a free field of spin 2, and that with the coupling they
obey Einstein's equations. Gravitation thus appears as the gauge theory of the local changes of representation of the
Pauli algebra.

**What PROJECT gq adds.** (1) Every equation of Lord's Section 4 was checked against Lord's own definitions by two
independent programs (Section 7). Ten statements do not hold as printed; for each, the correct form is derived and
verified. (2) The group of Lord's local changes of representation is identified, element by element, with the group of
the unit bi-quaternions of PROJECT gq, which is the ${\rm SL}(2,\mathbb C)$ of the Lorentz super-loop (Section 8).
(3) A short record of what must be remembered (Section 9).

**How to read.** Section 1 defines every symbol. Section 2 re-derives Lord's Section 1 (two-component spinors and the
Lorentz group). Section 3 summarizes Lord's Sections 2 and 3 (the free field of spin 2). Section 4 is the heart:
Lord's Section 4, step by step. Section 5 describes Lord's Section 5 (Einstein's theory). Section 6 compares with the
Lagrangian gauge theories of Utiyama, Kibble and Sciama. Section 7 lists the results of the programs; Section 8 gives
the dictionary; Section 9 the summary; Section 10 the provenance.

## 1. Symbols and conventions used in this document

**Units.** $c=\hbar=1$.

**Indices.** Greek letters $\mu,\nu,\rho,\kappa,\lambda,\alpha,\beta,\sigma$ (in this document only, $\alpha,\beta,\sigma$ are also used
as Greek coordinate indices, as Lord does) run over $0,1,2,3$ and label the coordinates $x^\mu$ of space-time. Capital
Latin letters $I,J,K,L,P,Q$ run over $0,1,2,3$ and label the four vectors of a *frame* (Lord's small Latin letters
$a,b,c,e,f,\dots$ from his Section 4 on). Latin $j,k,l$ run over $1,2,3$. A repeated index, once up and once down, is
summed. Round brackets around three indices, as in $t_{(\lambda\mu\nu)}$, mean the sum of the three cyclic orders:
$t_{(\lambda\mu\nu)}=t_{\lambda\mu\nu}+t_{\mu\nu\lambda}+t_{\nu\lambda\mu}$ (Lord's notation, kept).

**The metric.** $\eta_{\mu\nu}=\eta^{\mu\nu}={\rm diag}(1,-1,-1,-1)$, and the same matrix $\eta_{IJ}$, $\eta^{IJ}$ with frame
indices. This is Lord's convention as well.

**Matrices.** $X^{\mathsf T}$ is the transpose, $X^*$ the complex conjugate, $X^\dagger=(X^{\mathsf T})^*$, ${\rm tr}$ the trace,
$1_n$ the $n\times n$ unit matrix. ${\rm diag}(X,Y)$ is the block-diagonal matrix with blocks $X$ and $Y$. $[X]_{\mu\nu}$ is the
entry of a matrix $X$ in row $\mu$ and column $\nu$ (no index is moved by $\eta$).

**Pauli matrices.** $\sigma_0=1_2$, $\sigma_1=\begin{pmatrix}0&1\\1&0\end{pmatrix}$, $\sigma_2=\begin{pmatrix}0&-i\\i&0\end{pmatrix}$,
$\sigma_3=\begin{pmatrix}1&0\\0&-1\end{pmatrix}$; $\sigma^\mu=\sigma_\mu$ (the index is a label). The
*spinor metric* is $\mathsf E_{\rm LL}=\begin{pmatrix}0&1\\-1&0\end{pmatrix}$ (Lord writes $\epsilon$). The *partner* of a
$2\times2$ matrix $X$ is $\bar X=-\mathsf E_{\rm LL}X^{\mathsf T}\mathsf E_{\rm LL}$; for the Pauli matrices
$\bar\sigma^\mu=(\sigma_0,-\sigma_1,-\sigma_2,-\sigma_3)$ [1.2].

**Dirac matrices.** For any four $2\times2$ matrices $\sigma^\mu$ the four $4\times4$ matrices
$$\gamma^\mu=\begin{pmatrix}0&\sigma^\mu\\ \bar\sigma^\mu&0\end{pmatrix}\qquad[1.9]$$
are formed. For the Pauli matrices they are the Dirac matrices $\gamma^\mu_{\rm LL}$ of PROJECT gq (the chiral basis). The
chirality matrix of gq is $\gamma^{\rm ch}_{\rm LL}=i\gamma^0_{\rm LL}\gamma^1_{\rm LL}\gamma^2_{\rm LL}\gamma^3_{\rm LL}={\rm diag}(-1,-1,1,1)$;
Lord's $\gamma^5={\rm diag}(1,1,-1,-1)$ is $-\gamma^{\rm ch}_{\rm LL}$ (check D5 of Section 8). The charge-conjugation matrix is
$C_{\rm LL}={\rm diag}(\mathsf E_{\rm LL},-\mathsf E_{\rm LL})$ (Lord's $C$ is the same matrix). The products
$$\gamma^{\mu\nu}_{\rm Lord}=\tfrac12(\gamma^\mu\gamma^\nu-\gamma^\nu\gamma^\mu),\qquad
\sigma^{\mu\nu}_{\rm Lord}=\tfrac12(\sigma^\mu\bar\sigma^\nu-\sigma^\nu\bar\sigma^\mu)\qquad[1.15],[1.4]$$
are called the *pair matrices* here (the decoration "Lord" marks them as Lord's objects). With frame indices they are
written $\gamma^{IJ}_{\rm Lord}$; indices are lowered with $\eta$.

**Levi-Civita symbol.** Lord uses $\epsilon_{\mu\nu\rho\sigma}$, totally antisymmetric, with the *lower* value
$\epsilon_{0123}=+1$. PROJECT gq uses $\varepsilon_{\rm LC}^{\mu\nu\rho\kappa}$ with the *upper* value $+1$, so
$\varepsilon_{{\rm LC}\,0123}=-1$: Lord's $\epsilon_{\mu\nu\rho\sigma}=-\varepsilon_{{\rm LC}\,\mu\nu\rho\sigma}$.

**Bi-quaternions.** The units are $\mathbf e_0,\mathbf e_1,\mathbf e_2,\mathbf e_3$, with $\mathbf e_0$ the identity and
$\mathbf e_j\mathbf e_k=-\delta_{jk}\mathbf e_0+{\rm sgn}(j,k,l)\mathbf e_l$, where ${\rm sgn}(j,k,l)$ is the sign of the permutation
$(j,k,l)$ of $(1,2,3)$ and $0$ if two indices are equal. A bi-quaternion is $\mathbf b=\sum_{p=0}^3\xi_p\mathbf e_p$ with complex
coefficients $\xi_p$; the imaginary unit $i$ commutes with every $\mathbf e_p$. Its *conjugate* is $\bar{\mathbf b}$ (signs of
$\xi_1,\xi_2,\xi_3$ changed), its *complex conjugate* $\mathbf b^*$ (every $\xi_p$ conjugated; for a unit bi-quaternion also
written $\tilde{\mathbf b}$), its *Hermitian conjugate* $\mathbf b^\dagger=(\bar{\mathbf b})^*$. The norm is
$N_{\rm LL}(\mathbf b)=\sum_p\xi_p^2$ (squares, not moduli). The matrix of $\mathbf b$ is
$$M_{\rm LL}(\mathbf b)=\xi_0\sigma_0-i(\xi_1\sigma_1+\xi_2\sigma_2+\xi_3\sigma_3),$$
and $M_{\rm LL}(\mathbf b\mathbf c)=M_{\rm LL}(\mathbf b)M_{\rm LL}(\mathbf c)$, $\det M_{\rm LL}(\mathbf b)=N_{\rm LL}(\mathbf b)$. A *unit
bi-quaternion* $\mathbf g$ has $N_{\rm LL}(\mathbf g)=1$; the unit bi-quaternions form a group, and $M_{\rm LL}$ maps it one-to-one
onto ${\rm SL}(2,\mathbb C)$, the complex $2\times2$ matrices of determinant 1. Also $M_{\rm LL}(\tilde{\mathbf g})=(M_{\rm LL}(\mathbf g)^\dagger)^{-1}$.

**The spinor matrix and the Lorentz matrix of a unit bi-quaternion.**
$$\mathsf S_{\rm LL}(\mathbf g)={\rm diag}\big(M_{\rm LL}(\tilde{\mathbf g}),\,M_{\rm LL}(\mathbf g)\big),\qquad
[\mathsf L_{\rm LL}(\mathbf g)]_{\mu\nu}=\tfrac12{\rm tr}\big(\sigma_\mu M_{\rm LL}(\mathbf g)\sigma_\nu M_{\rm LL}(\mathbf g)^\dagger\big).$$
$\mathsf L_{\rm LL}(\mathbf g)$ is a real Lorentz matrix, and
$\mathsf S_{\rm LL}(\mathbf g)^{-1}\gamma^\mu_{\rm LL}\mathsf S_{\rm LL}(\mathbf g)=[\mathsf L_{\rm LL}(\mathbf g)]_{\mu\nu}\gamma^\nu_{\rm LL}$.

**Space-time M31 and frames.** The points of flat space-time are the Hermitian bi-quaternions
$\mathbf x=x^0\mathbf e_0+i(x^1\mathbf e_1+x^2\mathbf e_2+x^3\mathbf e_3)$, with $M_{\rm LL}(\mathbf x)=x^\mu\sigma_\mu$. The *canonical frame*
is $\mathbf f_0=\mathbf e_0$, $\mathbf f_j=i\mathbf e_j$, so $M_{\rm LL}(\mathbf f_\mu)=\sigma_\mu$. A unit bi-quaternion $\mathbf k$ *turns* a frame
by $\mathbf f_\mu\mapsto\mathbf k\,\mathbf f_\mu\,\mathbf k^\dagger$.

**Names given in PROJECT gq to Lord's objects** (so that no gq symbol is overloaded):

| Lord | meaning | in this document |
|:--|:--|:--|
| $S$, $S(x)$ | a unimodular $2\times2$ matrix of a change of representation | $M_{\rm LL}(\tilde{\mathbf g}(x))$, with a unit bi-quaternion field $\mathbf g(x)$ |
| $S$ ($4\times4$) | ${\rm diag}(S,(S^\dagger)^{-1})$ | $\mathsf S_{\rm LL}(\mathbf g(x))$ |
| $L$, $L(x)$ | the ${\rm SL}(2,\mathbb C)$ matrix of a Lorentz rotation | $M_{\rm LL}(\tilde{\mathbf h}(x))$, with a unit bi-quaternion field $\mathbf h(x)$ |
| $L$ ($4\times4$) | ${\rm diag}(L,(L^\dagger)^{-1})$ | $\mathsf S$ (in Section 4.3 and 4.4); $\mathsf S_{\rm LL}(\mathbf h(x))$ |
| $\Lambda^\mu{}_\nu$ | the Lorentz matrix of $L$ | the constant Lorentz matrix $\mathsf L$; $\Lambda_\nu{}^\mu=[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}$ (check D6) |
| $\sigma^a(x)$, $\gamma^a(x)$ | local Pauli and Dirac matrices | $\sigma^I(x)$, $\gamma^I(x)$ |
| $d_a$, $X_{ab}{}^c$ | derivations and their commutator coefficients | $d_I$, $X_{IJ}{}^K$ |
| $\Gamma_a$ | auxiliary fields (spinor connection) | $\Gamma^{\rm Lord}_I$ |
| $g$ | coupling constant | $g_{\rm Lord}$ |
| $a_{abc}$ | potentials | $a^{\rm Lord}_{IJK}$ |
| $C_{ba}{}^e$ | connection coefficients of vectors | $C^{\rm Lord}_{JI}{}^K$ |
| $h_a{}^\mu$ | reference vectors (vierbein) | the frame $\mathfrak e_I{}^\mu$ |
| $\Gamma_{\mu\nu}{}^\rho$ | affine connection | $\Gamma^\rho{}_{\mu\nu}$ (same order of the lower indices; the second, $\nu$, is the derivative index) |
| $T_{\mu\nu}{}^\rho$ | torsion | $\mathcal T^\rho{}_{\mu\nu}=\Gamma^\rho{}_{\mu\nu}-\Gamma^\rho{}_{\nu\mu}$ |
| $R_{\mu\nu\rho}{}^\sigma$ | curvature, with Lord's index order and sign | $R^{\rm Lord}{}^\sigma{}_{\rho\mu\nu}$ |
| $Y_{\mu\nu}{}^\rho$ | commutator coefficients of the $d_\mu$ | $Y_{\mu\nu}{}^\rho$ |
| $G^\mu{}_\nu$ | a general linear transformation of the frame | $G^{\rm Lord}{}^\mu{}_\nu$ |

Lord's curvature $R^{\rm Lord}$ has the opposite overall sign to the convention of Misner, Thorne and Wheeler used in later
documents of PROJECT gq; the superscript "Lord" keeps the two apart.

## 2. Lord's Section 1 in gq symbols: spinors and the Lorentz group

**2.1 The algebra of the partners.** For the Pauli matrices,
$$\tfrac12(\sigma^\mu\bar\sigma^\nu+\sigma^\nu\bar\sigma^\mu)=\eta^{\mu\nu}1_2.\qquad[1.3]$$
*Derivation.* $\sigma^0\bar\sigma^0=1_2$; $\sigma^0\bar\sigma^j+\sigma^j\bar\sigma^0=-\sigma_j+\sigma_j=0$; and
$\sigma^j\bar\sigma^k+\sigma^k\bar\sigma^j=-(\sigma_j\sigma_k+\sigma_k\sigma_j)=-2\delta_{jk}1_2$. Hence the Dirac matrices [1.9] obey
the *Clifford relation* $\tfrac12(\gamma^\mu\gamma^\nu+\gamma^\nu\gamma^\mu)=\eta^{\mu\nu}1_4$ [1.10]: the two off-diagonal blocks
multiply to $\sigma^\mu\bar\sigma^\nu$ and $\bar\sigma^\mu\sigma^\nu$.

**2.2 The generators.** The pair matrices obey
$$[\sigma^{\mu\nu}_{\rm Lord},\sigma^{\rho\kappa}_{\rm Lord}]=2\big(\eta^{\nu\kappa}\sigma^{\rho\mu}_{\rm Lord}-\eta^{\mu\kappa}\sigma^{\rho\nu}_{\rm Lord}+\eta^{\mu\rho}\sigma^{\kappa\nu}_{\rm Lord}-\eta^{\nu\rho}\sigma^{\kappa\mu}_{\rm Lord}\big),\qquad[1.5]$$
the commutation relations of the Lie algebra of the Lorentz group, so $\tfrac12\sigma^{\mu\nu}_{\rm Lord}$ generate a
representation of it. Lowered with $\eta$, $\sigma_{\mu\nu,{\rm Lord}}$ is *self-dual*:
$\sigma_{\mu\nu,{\rm Lord}}=\tfrac i2\epsilon_{\mu\nu\rho\kappa}\sigma^{\rho\kappa}_{\rm Lord}$ with Lord's $\epsilon_{0123}=+1$ [1.6], [1.7].
(Program checks S1-3 and S1-4 of Section 7.)

**2.3 Lorentz transformations of two-component spinors.** Given a Lorentz matrix, Lord finds a unimodular $L$ with
$$\Lambda_\nu{}^\mu\,L\,\sigma^\nu L^\dagger=\sigma^\mu.\qquad[1.8]$$
For the infinitesimal Lorentz matrix $\Lambda_\mu{}^\nu=\delta_\mu^\nu+\eta^{\nu\rho}\varpi_{\rho\mu}$ with small antisymmetric
$\varpi_{\rho\mu}=-\varpi_{\mu\rho}$, the solution is $L=1_2+\tfrac14\varpi_{\mu\nu}\sigma^{\mu\nu}_{\rm Lord}$ to first order (check S1-5). A
column $\phi$ of two complex numbers that changes to $L\phi$ is a spinor of type $(\tfrac12,0)$; a column $\chi$ that changes
to $(L^\dagger)^{-1}\chi$ is of type $(0,\tfrac12)$; a Dirac spinor is the column $\psi=(\phi,\chi)$ of four numbers, which
changes by the $4\times4$ matrix ${\rm diag}(L,(L^\dagger)^{-1})$, and [1.8] becomes
$$\Lambda_\nu{}^\mu\,{\rm diag}(L,(L^\dagger)^{-1})\,\gamma^\nu\,{\rm diag}(L,(L^\dagger)^{-1})^{-1}=\gamma^\mu .\qquad[1.16]$$
*In gq symbols* (checks D2, D6): with $L=M_{\rm LL}(\tilde{\mathbf h})$ for a unit bi-quaternion $\mathbf h$,
${\rm diag}(L,(L^\dagger)^{-1})=\mathsf S_{\rm LL}(\mathbf h)$ and $\Lambda_\nu{}^\mu=[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}$; [1.16] becomes
$[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}\mathsf S_{\rm LL}(\mathbf h)\gamma^\nu_{\rm LL}\mathsf S_{\rm LL}(\mathbf h)^{-1}=\gamma^\mu_{\rm LL}$, which is the
covariance of the Dirac matrices stated in Section 1. Note: Lord's upper block $\phi$, of his type $(\tfrac12,0)$, changes by
$M_{\rm LL}(\tilde{\mathbf h})$; in gq this is called a *left-handed* spinor.

**2.4 Further identities** (all verified, checks S1-6 to S1-11): $\gamma^\mu\gamma^5+\gamma^5\gamma^\mu=0$ and $(\gamma^5)^2=1_4$
[1.11], [1.12]; $\gamma^5=-i\gamma^0\gamma^1\gamma^2\gamma^3=-\tfrac{i}{24}\epsilon_{\mu\nu\rho\kappa}\gamma^\mu\gamma^\nu\gamma^\rho\gamma^\kappa$ [1.13];
$C\gamma^\mu C^{-1}=-(\gamma^\mu)^{\mathsf T}$ [1.14]; $\gamma^{\mu\nu}_{\rm Lord}={\rm diag}(\sigma^{\mu\nu}_{\rm Lord},-(\sigma^{\mu\nu}_{\rm Lord})^\dagger)$
[1.15]; $\gamma^5\gamma_{\mu\nu,{\rm Lord}}=\gamma_{\mu\nu,{\rm Lord}}\gamma^5=$ the dual of $\gamma_{\mu\nu,{\rm Lord}}$ [1.17].

**2.5 The changes of representation.** The free equations keep their form when the Dirac matrices are replaced by
$\gamma^\mu\mapsto\mathcal S\gamma^\mu\mathcal S^{-1}$ and the spinors by $\psi\mapsto\mathcal S\psi$ for any invertible $4\times4$ matrix
$\mathcal S$ [1.21]. Lord keeps only the subgroup that preserves the block form [1.9]: a unimodular $2\times2$ matrix $S$ acts by
$$\sigma^\mu\mapsto S\sigma^\mu S^\dagger,\qquad\phi\mapsto S\phi,\qquad\chi\mapsto(S^\dagger)^{-1}\chi .\qquad[1.22]$$
Since $\mathsf E_{\rm LL}S=(S^{\mathsf T})^{-1}\mathsf E_{\rm LL}$ for every unimodular $S$ (write $S=\begin{pmatrix}s_1&s_2\\s_3&s_4\end{pmatrix}$ with
$s_1s_4-s_2s_3=1$ and multiply out), the partners change by
$$\bar\sigma^\mu\mapsto(S^\dagger)^{-1}\bar\sigma^\mu S^{-1},\qquad[1.23]$$
and so $\gamma^\mu\mapsto{\rm diag}(S,(S^\dagger)^{-1})\,\gamma^\mu\,{\rm diag}(S,(S^\dagger)^{-1})^{-1}$ (check S1-12). In gq symbols (Section 8):
$S=M_{\rm LL}(\tilde{\mathbf g})$, ${\rm diag}(S,(S^\dagger)^{-1})=\mathsf S_{\rm LL}(\mathbf g)$, and $\sigma^\mu\mapsto S\sigma^\mu S^\dagger$ is the
turning of the canonical frame by $\tilde{\mathbf g}$.

## 3. Lord's Sections 2 and 3 in brief: the field of spin 2

Lord describes a free particle of spin $s$ by a completely symmetric spinor $\psi_{A_1\cdots A_{2s}}$ with $2s$ Dirac indices
$A_k\in\{1,2,3,4\}$ (the *Bargmann-Wigner* (BW) formulation): each index obeys a Dirac equation,
$\gamma^{\mu}{}_{A_1}{}^{E}\partial_\mu\psi_{EA_2\cdots A_{2s}}=m\psi_{A_1\cdots A_{2s}}$ [1.18], and for mass $m=0$ also
$\gamma^5{}_{A_1}{}^E\psi_{EA_2\cdots}=\psi_{A_1A_2\cdots}$ [1.19]. For $s=1$ and $m=0$ the spinor is equivalent to a complex self-dual
antisymmetric tensor whose real and imaginary parts obey Maxwell's equations [2.1]-[2.5]. For $s=2$ and $m=0$ the spinor
is equivalent to a real tensor $A_{\mu\nu\rho\kappa}$ with the symmetries of a Riemann tensor (antisymmetric in each pair,
symmetric under exchange of the pairs, cyclic identity, and traceless) [2.19]-[2.22]; the BW equation says that this
tensor obeys the analogue of Maxwell's equations [2.24], [2.25]. Lord then introduces potentials: the tensor is a
"curl" of a three-index potential [2.26], which in turn is built from a symmetric two-index potential $A_{\mu\nu}$ (after
a choice of gauge) [2.28]-[2.36]; the traceless condition then becomes [2.37], which is *exactly the linearized form of
Einstein's equations*, here holding exactly for a field in flat space-time. In Section 3 the spin-2 field is coupled to a
source $j_{\nu\rho\kappa}$ [3.1], and the potentials are rebuilt in the presence of the source [3.6]-[3.22]. PROJECT gq does not
use these sections beyond this summary; it uses the statement that the free spin-2 field and linearized gravity are the
same equations, which is standard.

## 4. Lord's Section 4 in gq symbols, step by step

In each step Lord's statement is given first, in gq symbols, then the derivation, then the verdict of the programs
(Section 7). "Corrected" means: the printed equation does not follow from Lord's definitions; the correct equation is
derived here and verified by both programs.

### 4.1 Local changes of representation [4.1]-[4.5]

Let $\mathbf g(x)$ be a field of unit bi-quaternions on space-time and $S(x)=M_{\rm LL}(\tilde{\mathbf g}(x))$. Lord replaces the
constant Pauli matrices by four fields of Hermitian matrices $\sigma^I(x)$ that change by
$$\begin{aligned}&\sigma^I(x)\mapsto S(x)\,\sigma^I(x)\,S(x)^\dagger,&&[4.2]\\
&\bar\sigma^I(x)=-\mathsf E_{\rm LL}\,\sigma^I(x)^{\mathsf T}\mathsf E_{\rm LL}\mapsto(S(x)^\dagger)^{-1}\bar\sigma^I(x)S(x)^{-1},&&[4.3],[4.4]\end{aligned}$$
and forms $\gamma^I(x)$ from them by [1.9]; then $\gamma^I(x)\mapsto\mathsf S_{\rm LL}(\mathbf g(x))\gamma^I(x)\mathsf S_{\rm LL}(\mathbf g(x))^{-1}$ [4.5]
(check S4-1). The derivation is that of Section 2.5, applied at each point.

**A restriction that Lord does not state (check S4-2).** Lord says that the $\sigma^I(x)$ may be *any* four linearly
independent Hermitian matrices. Then, however, the Clifford relation $\tfrac12(\gamma^I\gamma^J+\gamma^J\gamma^I)=\eta^{IJ}1_4$ with the
constant $\eta$ fails: for a random Hermitian set the programs find residuals of order 1. Lord uses this relation later
(for example in [4.24], where he invokes "the constancy of $\eta_{be}$"). The relation holds exactly when
$$\tfrac12\big(\sigma^I(x)\bar\sigma^J(x)+\sigma^J(x)\bar\sigma^I(x)\big)=\eta^{IJ}1_2 ,$$
that is, when the $\sigma^I(x)$ are the matrices of a *frame* of M31 (four points $\mathbf f_I(x)$ with
$N_{\rm LL}(\mathbf f_I,\mathbf f_J)=\eta_{IJ}$, where $N_{\rm LL}(\mathbf a,\mathbf b)$ is the polarization of the norm). Such frames are, up to a
constant Lorentz matrix and up to the discrete reflections, the frames $\tilde{\mathbf g}(x)\mathbf f_I\tilde{\mathbf g}(x)^\dagger$ obtained
from the canonical frame by a field $\mathbf g(x)$; their matrices are $S(x)\sigma_IS(x)^\dagger$. *Derivation.* For a
$2\times2$ matrix $X$, $\bar X$ is its adjugate, so $X\bar X=\det X\,1_2$; for Hermitian $X=x^\mu\sigma_\mu$, $\det X=\eta_{\mu\nu}x^\mu x^\nu$.
The left side above is therefore the polarization of the Minkowski interval of the points with the matrices $\sigma^I$,
$\sigma^J$. This is the precise form of Lord's statement used in all that follows.

### 4.2 Derivations and their commutators [4.6], [4.7], [4.7a]

The derivative $\partial_\mu$ in the free equations appears in the combination $\gamma^\mu\partial_\mu$; Lord replaces it by
$\gamma^I(x)d_I$, where the four operators $d_I$ act on all fields, obey the product rule
$d_I(XY)=(d_IX)Y+X(d_IY)$ and annihilate constants [4.6], but need not commute:
$$[d_I,d_J]=X_{IJ}{}^K\,d_K .\qquad[4.7]$$
The Jacobi identity of commutators, $[d_I,[d_J,d_K]]+[d_J,[d_K,d_I]]+[d_K,[d_I,d_J]]=0$, then gives
$$d_{(I}X_{JK)}{}^L+X_{(JK}{}^P X_{I)P}{}^L=0 .\qquad[4.7a]$$
*Derivation.* $[d_I,X_{JK}{}^Pd_P]=(d_IX_{JK}{}^P)d_P+X_{JK}{}^PX_{IP}{}^Ld_L$; sum the three cyclic orders. Verified (check
S4-18) with $d_I=k_I{}^\mu(x)\partial_\mu$ for a random polynomial frame $k$.

### 4.3 The Lorentz rotation with variable representation [4.8]-[4.12]

With variable $\sigma^I(x)$, the matrix $L$ of a Lorentz rotation with a *constant* Lorentz matrix $\mathsf L$ becomes variable:
$$\Lambda^I{}_J\,L(x)\,\sigma^J(x)\,L(x)^\dagger=\sigma^I(x),\qquad[4.8]$$
generated by $\tfrac12\sigma^{IJ}_{\rm Lord}(x)=\tfrac14(\sigma^I(x)\bar\sigma^J(x)-\sigma^J(x)\bar\sigma^I(x))$ [4.9]. If
$\sigma^I(x)=S(x)\sigma_IS(x)^\dagger$, then $L(x)=S(x)L_0S(x)^{-1}$, where $L_0$ belongs to $\mathsf L$ by [1.8] (checks S4-3, S4-4). The
Dirac equation $\gamma^I(x)d_I\psi=m\psi$ [4.11] is *not* invariant under
$$\psi\mapsto\mathsf S(x)\psi,\qquad\gamma^I\mapsto\gamma^I,\qquad d_I\mapsto d'_I=\textstyle\sum_J[\mathsf L^{-1}]_{JI}\,d_J ,\qquad[4.12]$$
where $\mathsf S(x)={\rm diag}(L(x),(L(x)^\dagger)^{-1})$: $d'_I(\mathsf S\psi)$ contains the extra term
$\sum_J[\mathsf L^{-1}]_{JI}(d_J\mathsf S)\psi$ (check S4-5). (In [4.12] Lord writes $(\Lambda^{-1})^b{}_a d_b$; with $\mathsf L$ the matrix
whose entry in row $\nu$ and column $\mu$ is Lord's $\Lambda_\nu{}^\mu$, this is $d'_I=\sum_J[\mathsf L^{-1}]_{JI}d_J$.)

### 4.4 The spinor connection [4.13]-[4.16] (corrected)

Lord introduces the generalized derivative
$$D_I\psi=d_I\psi-\Gamma^{\rm Lord}_I\psi\qquad[4.13]$$
with a $4\times4$ matrix field $\Gamma^{\rm Lord}_I$, and asks how $\Gamma^{\rm Lord}_I$ must change so that $D_I\psi$ changes like
$d_I\psi$ without the extra term: $D'_I\psi'=\sum_J[\mathsf L^{-1}]_{JI}\,\mathsf S\,D_J\psi$. *Derivation.*
$d'_I(\mathsf S\psi)=\sum_J[\mathsf L^{-1}]_{JI}\big((d_J\mathsf S)\psi+\mathsf S d_J\psi\big)$, and the requirement
$d'_I(\mathsf S\psi)-\Gamma'_I\mathsf S\psi=\sum_J[\mathsf L^{-1}]_{JI}\mathsf S(d_J\psi-\Gamma^{\rm Lord}_J\psi)$ for every $\psi$ gives
$$\Gamma'_I=\sum_J[\mathsf L^{-1}]_{JI}\Big(\mathsf S\,\Gamma^{\rm Lord}_J\,\mathsf S^{-1}+(d_J\mathsf S)\,\mathsf S^{-1}\Big).\qquad[4.14],\ \text{corrected}$$
Lord prints $\Gamma_a\mapsto(\Lambda^{-1})^b{}_aL\Gamma_bL^{-1}+Ld_aL^{-1}$. Since $L(d_aL^{-1})=-(d_aL)L^{-1}$, the printed
inhomogeneous term has the **opposite sign**, and it carries the old derivative $d_a$ instead of $d'_a$. Both programs find
that every reading of the printed law fails and that the corrected law holds (checks S4-6, R4; residual of the corrected
law $2\times10^{-11}$ in floating point, exactly zero in exact arithmetic). The printed sign would be right for the opposite
convention $D_I=d_I+\Gamma_I$; Lord's [4.13] has the minus sign.

Lord then takes $\Gamma^{\rm Lord}_I$ in the span of the pair matrices,
$$\Gamma^{\rm Lord}_I=\tfrac12\,g_{\rm Lord}\,a^{\rm Lord}_{IJK}\,\gamma^{JK}_{\rm Lord},\qquad[4.15]$$
with a coupling constant $g_{\rm Lord}$ and potentials $a^{\rm Lord}_{IJK}=-a^{\rm Lord}_{IKJ}$. This is consistent because
$(d_J\mathsf S)\mathsf S^{-1}$ lies in that span (check S4-7). To read the potentials off, one needs (check S4-8)
$${\rm tr}\big(\gamma_{JK,{\rm Lord}}\,\gamma^{PQ}_{\rm Lord}\big)=-4\big(\delta_J^P\delta_K^Q-\delta_J^Q\delta_K^P\big),\qquad
\text{hence}\qquad a^{\rm Lord}_{IJK}=-\frac{1}{4g_{\rm Lord}}\,{\rm tr}\big(\gamma_{JK,{\rm Lord}}\,\Gamma^{\rm Lord}_I\big).$$
*Derivation of the trace.* For $J\ne K$, $\gamma_{JK,{\rm Lord}}=\gamma_J\gamma_K$; ${\rm tr}(\gamma_J\gamma_K\gamma^P\gamma^Q)=4(\eta_{JK}\eta^{PQ}-\delta_J^P\delta_K^Q+\delta_J^Q\delta_K^P)$
by the Clifford relation, and the first term vanishes for $J\ne K$. With [4.14] (corrected) the potentials change as
$$\begin{aligned}a^{\rm Lord}_{IJK}\mapsto{}&\sum_{I'J'K'}[\mathsf L^{-1}]_{I'I}[\mathsf L^{-1}]_{J'J}[\mathsf L^{-1}]_{K'K}\,a^{\rm Lord}_{I'J'K'}\\
&-\frac{1}{4g_{\rm Lord}}\sum_{I'}[\mathsf L^{-1}]_{I'I}\,{\rm tr}\big(\gamma_{JK,{\rm Lord}}(d_{I'}\mathsf S)\mathsf S^{-1}\big).\qquad[4.16],\ \text{corrected}\end{aligned}$$
The printed [4.16] has three defects: only two factors $\Lambda^{-1}$ for three indices (its left side carries the index $c$,
its right side the index $g$), the coefficient $1/g$ instead of $1/(4g)$, and the inhomogeneous term with the sign of the
printed [4.14] (check S4-9).

### 4.5 The connection for vectors [4.17]-[4.25] (corrected)

For a vector with frame components $v_J$ Lord defines
$$D_Iv_J=d_Iv_J-C^{\rm Lord}_{JI}{}^K v_K,\qquad D_Iv^J=d_Iv^J+C^{\rm Lord}_{KI}{}^J v^K,\qquad[4.17],[4.18]$$
and chooses $C^{\rm Lord}$ so that the Dirac matrices are constant under $D$:
$$D_I\gamma_J=d_I\gamma_J-[\Gamma^{\rm Lord}_I,\gamma_J]-C^{\rm Lord}_{JI}{}^K\gamma_K=0.\qquad[4.19]$$
This is possible (check S4-10): $d_I\gamma_J$ and $[\Gamma^{\rm Lord}_I,\gamma_J]$ are combinations of the $\gamma_K$. *Derivation of
$C^{\rm Lord}$.* From the Clifford relation, $[\gamma^{PQ}_{\rm Lord},\gamma_J]=2(\delta^Q_J\gamma^P-\delta^P_J\gamma^Q)$; with [4.15],
$[\Gamma^{\rm Lord}_I,\gamma_J]=\tfrac12g_{\rm Lord}a^{\rm Lord}_{IPQ}\cdot2(\delta^Q_J\gamma^P-\delta^P_J\gamma^Q)=-2g_{\rm Lord}\,a^{\rm Lord}_{IJ}{}^K\gamma_K$
(antisymmetry of $a^{\rm Lord}$ in its last two indices). Projecting [4.19] with ${\rm tr}(\gamma_K\gamma^P)=4\delta_K^P$:
$$C^{\rm Lord}_{JI}{}^K=2\,g_{\rm Lord}\,a^{\rm Lord}_{IJ}{}^K+\tfrac14\,{\rm tr}\big[(d_I\gamma_J)\gamma^K\big].\qquad[4.20],\ \text{corrected}$$
Lord prints $g a_{ab}{}^e+\tfrac12{\rm tr}[(d_a\gamma_b)\gamma^e]$: **each term is off by a factor 2** (checks S4-11, R9). Because $\eta_{JK}$ is
constant, $C^{\rm Lord}_{JIK}=-C^{\rm Lord}_{KIJ}$ [4.24] (checks S4-12, R10).

*Lorentz rotations [4.21]-[4.23].* Under the Lorentz rotation of Section 4.3 the second term of [4.20] is not a tensor.
Write $\gamma_J{}^K{}_{,\rm Lord}=\tfrac12(\gamma_J\gamma^K-\gamma^K\gamma_J)$. The programs find, exactly, that
$\tfrac12{\rm tr}[(d_I\gamma_J)\gamma^K]$ changes into its tensor transform plus the extra term
$\sum_{I'}[\mathsf L^{-1}]_{I'I}\,{\rm tr}\big(\gamma_J{}^K{}_{,\rm Lord}\,(d_{I'}\mathsf S)\mathsf S^{-1}\big)$ (checks S4-13, R11), whereas Lord prints
$+\tfrac12{\rm tr}[\gamma_b{}^eLd_aL^{-1}]$, which has the factor $-\tfrac12$ and the old derivative. With the corrected normalization
$\tfrac14{\rm tr}$ of [4.20], the extra term of the second part of $C^{\rm Lord}$ is $+\tfrac12\sum_{I'}[\mathsf L^{-1}]_{I'I}{\rm tr}(\gamma_J{}^K{}_{,\rm Lord}(d_{I'}\mathsf S)\mathsf S^{-1})$,
and by the corrected [4.16] the extra term of the first part, $2g_{\rm Lord}a^{\rm Lord}_{IJ}{}^K$, is
$-\tfrac12\sum_{I'}[\mathsf L^{-1}]_{I'I}{\rm tr}(\gamma_J{}^K{}_{,\rm Lord}(d_{I'}\mathsf S)\mathsf S^{-1})$. The two cancel, and $C^{\rm Lord}$ is a tensor under
the Lorentz rotations, as Lord states.

*The Levi-Civita symbol [4.25].* The generalized derivative of the constant symbol vanishes,
$$D_K\epsilon_{IJPQ}=-\big(C_{IK}{}^L\epsilon_{LJPQ}+C_{JK}{}^L\epsilon_{ILPQ}+C_{PK}{}^L\epsilon_{IJLQ}+C_{QK}{}^L\epsilon_{IJPL}\big)=-C_{LK}{}^L\epsilon_{IJPQ}=0,\qquad[4.25]$$
because in four dimensions the sum on the left equals the trace of the matrix $C_{\cdot K}{}^{\cdot}$ times $\epsilon$, and
$C_{LK}{}^L=0$ by [4.24]. Lord prints the first line with plus signs (a sign slip that does not change the result; check
S4-14).

### 4.6 The tensor form of the equations [4.26]-[4.29]

Since $D_I$ annihilates $\gamma_J$, $\gamma^5$, $C_{\rm LL}$, $\eta_{IJ}$ and $\epsilon_{IJPQ}$ (checks S4-10, S4-14, S4-32), the
translation of Section 2 between the BW spinor $\psi_{ABCD}$ and the tensor $A_{IJPQ}$ commutes with $D_I$; so the generalized
BW equation $\gamma^{I}{}_A{}^ED_I\psi_{EBCD}=0$ [4.26] is equivalent to $D^IA_{IJPQ}=0$ [4.27], or $D_{(I}A_{JK)PQ}=0$ [4.28], and
the spin-1 analogue is $D_{(I}f_{JK)}=0$ [4.29]. The flat-space equivalence of Section 2 itself was not re-derived by the
programs of gq (Section 7).

### 4.7 Gauge invariance under the local changes of representation [4.30]-[4.32] (corrected)

With $\psi\mapsto\mathsf S_{\rm LL}(\mathbf g)\psi$, $\gamma^I\mapsto\mathsf S_{\rm LL}(\mathbf g)\gamma^I\mathsf S_{\rm LL}(\mathbf g)^{-1}$, $\gamma^5\mapsto\gamma^5$ and
$d_I\mapsto d_I$ [4.30], the derivation of Section 4.4 (without $\mathsf L$) gives
$$\Gamma^{\rm Lord}_I\mapsto\mathsf S_{\rm LL}(\mathbf g)\,\Gamma^{\rm Lord}_I\,\mathsf S_{\rm LL}(\mathbf g)^{-1}+\big(d_I\mathsf S_{\rm LL}(\mathbf g)\big)\mathsf S_{\rm LL}(\mathbf g)^{-1},\qquad[4.31],\ \text{corrected}$$
$$a^{\rm Lord}_{IJK}\mapsto a^{\rm Lord}_{IJK}-\frac{1}{4g_{\rm Lord}}{\rm tr}\big(\gamma'_{JK,{\rm Lord}}\,(d_I\mathsf S_{\rm LL}(\mathbf g))\mathsf S_{\rm LL}(\mathbf g)^{-1}\big),\qquad[4.32],\ \text{corrected}$$
where $\gamma'$ are the transformed matrices. The printed laws have the sign of the printed [4.14] and the coefficient
$1/g$ (checks S4-15, S4-16, R5, R7; the Rust program fits the coefficient as $-0.1923076923=-1/(4g_{\rm Lord})$ for
$g_{\rm Lord}=1.3$). With the corrected laws the $C^{\rm Lord}_{IJK}$ are invariant, as Lord states (check S4-17).

### 4.8 Frames, metric and the affine connection [4.33]-[4.44]

Lord introduces four real, linearly independent *reference vectors* at each point, the frame $\mathfrak e_I{}^\mu(x)$ [4.33]; its
inverse is $\mathfrak e^I{}_\mu$. The metric is
$$g^{\mu\nu}=\mathfrak e_I{}^\mu\eta^{IJ}\mathfrak e_J{}^\nu,\qquad g_{\mu\nu}=\mathfrak e^I{}_\mu\eta_{IJ}\mathfrak e^J{}_\nu,\qquad v_I=\mathfrak e_I{}^\mu v_\mu,\qquad
\eta_{IJ}=\mathfrak e_I{}^\mu\mathfrak e_{J\mu}\qquad[4.34]-[4.36]$$
(check S4-19). The generalized derivative is extended to Greek indices by demanding that it annihilate the frame:
$$D_I\mathfrak e_J{}^\rho=d_I\mathfrak e_J{}^\rho-C^{\rm Lord}_{JI}{}^K\mathfrak e_K{}^\rho+\mathfrak e_J{}^\mu\,\Gamma^\rho{}_{\mu I}=0,\qquad
\Gamma^\rho{}_{\mu I}=\mathfrak e_I{}^\nu\Gamma^\rho{}_{\mu\nu},\qquad[4.37]$$
which defines the affine connection $\Gamma^\rho{}_{\mu\nu}=\mathfrak e^J{}_\mu\mathfrak e^I{}_\nu\big(C^{\rm Lord}_{JI}{}^K\mathfrak e_K{}^\rho-d_I\mathfrak e_J{}^\rho\big)$
(check S4-22), and for a vector
$$D_Iv^\rho=d_Iv^\rho+\Gamma^\rho{}_{\mu I}v^\mu .\qquad[4.38],\ \text{corrected}$$
The printed [4.38] has the free index $\mu$ on the left and $\rho$ on the right (a misprint; check S4-23). The Greek operators
$d_\mu=\mathfrak e^I{}_\mu d_I$ obey $[d_\mu,d_\nu]=Y_{\mu\nu}{}^\rho d_\rho$ with
$$Y_{\mu\nu}{}^\rho=X_{\mu\nu}{}^\rho+\big(d_\mu\mathfrak e^I{}_\nu-d_\nu\mathfrak e^I{}_\mu\big)\mathfrak e_I{}^\rho,\qquad X_{\mu\nu}{}^\rho=\mathfrak e^I{}_\mu\mathfrak e^J{}_\nu X_{IJ}{}^K\mathfrak e_K{}^\rho\qquad[4.39]$$
(check S4-20). Under $\mathfrak e_I{}^\mu\mapsto G^{\rm Lord}{}^\mu{}_\nu\mathfrak e_I{}^\nu$ [4.40], writing $G$ for $G^{\rm Lord}$, one finds the exact identity
$$Y'_{\mu\nu}{}^\rho=[G^{-1}]^\alpha{}_\mu[G^{-1}]^\beta{}_\nu G^\rho{}_\kappa Y_{\alpha\beta}{}^\kappa-[G^{-1}]^\alpha{}_\mu[G^{-1}]^\beta{}_\nu\big(d_\alpha G^\rho{}_\beta-d_\beta G^\rho{}_\alpha\big),$$
so $Y$ is a tensor exactly when $d_\rho G^\mu{}_\nu-d_\nu G^\mu{}_\rho=0$ [4.41] (check S4-21). If then $Y=0$, the $d_\mu$ commute,
they are coordinate derivatives $\partial_\mu$, $G^\mu{}_\nu=\partial_\nu y^\mu$ is the Jacobian of a change of coordinates, and
$$\Gamma^\rho{}_{\mu\nu}\mapsto[G^{-1}]^\beta{}_\nu\Big([G^{-1}]^\alpha{}_\mu\Gamma^\kappa{}_{\alpha\beta}G^\rho{}_\kappa+G^\rho{}_\alpha\,\partial_\beta[G^{-1}]^\alpha{}_\mu\Big),\qquad[4.42]$$
the law of an affine connection (check S4-27). From $D_\mu g_{\rho\kappa}=0$ (check S4-24) the symmetric and antisymmetric parts are
$$\begin{aligned}&\tfrac12(\Gamma^\rho{}_{\mu\nu}+\Gamma^\rho{}_{\nu\mu})=\tfrac12g^{\rho\kappa}\big(\partial_\nu g_{\kappa\mu}+\partial_\mu g_{\nu\kappa}-\partial_\kappa g_{\mu\nu}+\mathcal T_{\nu\kappa\mu}+\mathcal T_{\mu\kappa\nu}\big),&&[4.43]\\
&\tfrac12(\Gamma^\rho{}_{\mu\nu}-\Gamma^\rho{}_{\nu\mu})=\tfrac12\mathcal T^\rho{}_{\mu\nu},&&[4.44]\end{aligned}$$
with $\mathcal T_{\nu\kappa\mu}=\mathcal T^\lambda{}_{\nu\kappa}g_{\lambda\mu}$ (checks S4-25, S4-26, R15, R16). The first three terms form the Christoffel symbol.

### 4.9 Curvature, torsion and their identities [4.45]-[4.51] (two corrected)

For a covector, with $D_\nu v_\rho=\partial_\nu v_\rho-\Gamma^\kappa{}_{\rho\nu}v_\kappa$,
$$\begin{aligned}&[D_\mu,D_\nu]v_\rho=R^{\rm Lord}{}^\kappa{}_{\rho\mu\nu}v_\kappa+\mathcal T^\kappa{}_{\mu\nu}D_\kappa v_\rho,&&[4.45]\\
&R^{\rm Lord}{}^\kappa{}_{\rho\mu\nu}=\partial_\nu\Gamma^\kappa{}_{\rho\mu}-\partial_\mu\Gamma^\kappa{}_{\rho\nu}+\Gamma^\lambda{}_{\rho\mu}\Gamma^\kappa{}_{\lambda\nu}-\Gamma^\lambda{}_{\rho\nu}\Gamma^\kappa{}_{\lambda\mu}&&[4.46]\end{aligned}$$
(checks S4-28, R12; for an arbitrary connection). For a spinor, with the spinor connection
$\Gamma^{\rm Lord}_\mu=\mathfrak e^I{}_\mu\Gamma^{\rm Lord}_I$ and $D_\mu\psi=\partial_\mu\psi-\Gamma^{\rm Lord}_\mu\psi$,
$$[D_\mu,D_\nu]\psi=\big(\partial_\nu\Gamma^{\rm Lord}_\mu-\partial_\mu\Gamma^{\rm Lord}_\nu+[\Gamma^{\rm Lord}_\mu,\Gamma^{\rm Lord}_\nu]\big)\psi+\mathcal T^\kappa{}_{\mu\nu}D_\kappa\psi,\qquad[4.47]$$
and, with the corrected $C^{\rm Lord}$ of [4.20],
$$\partial_\nu\Gamma^{\rm Lord}_\mu-\partial_\mu\Gamma^{\rm Lord}_\nu+[\Gamma^{\rm Lord}_\mu,\Gamma^{\rm Lord}_\nu]=\tfrac14\,R^{\rm Lord}_{\mu\nu\alpha\beta}\,\gamma^{\alpha\beta}_{\rm Lord},\qquad
R^{\rm Lord}_{\mu\nu\alpha\beta}=R^{\rm Lord}{}^\kappa{}_{\alpha\mu\nu}g_{\kappa\beta}.\qquad[4.48],\ \text{corrected}$$
Lord prints the coefficient $\tfrac12$. Both programs find the coefficient $\tfrac14$ (check S4-31: the exact solution is
$k=1/4$; check R17: $k=0.2500000000$, relative residual $2.5\times10^{-12}$). With Lord's printed $C^{\rm Lord}$ no coefficient
makes the relation hold (the best fit is $k\approx0.49$ with a relative residual of 7 per cent), which may be how the value
$\tfrac12$ arose. The coefficient $\tfrac14$ is the standard one: on Dirac spinors the generators of the Lorentz group are
$\tfrac14\gamma^{\alpha\beta}_{\rm Lord}$, as the first-order form $L=1_2+\tfrac14\varpi_{\mu\nu}\sigma^{\mu\nu}_{\rm Lord}$ of Section 2.3 shows.

The Jacobi identity of the $D_\mu$ [4.49] gives two identities (cyclic sums over $\lambda,\mu,\nu$; written in Lord's index order
$R_{\mu\nu\rho}{}^\sigma=R^{\rm Lord}{}^\sigma{}_{\rho\mu\nu}$, $T_{\mu\nu}{}^\rho=\mathcal T^\rho{}_{\mu\nu}$):
$$D_{(\lambda}R_{\mu\nu)\rho}{}^\sigma=-T_{(\lambda\mu}{}^\alpha R_{\nu)\alpha\rho}{}^\sigma,\qquad[4.50]$$
$$R_{(\lambda\mu\nu)}{}^\sigma=+D_{(\lambda}T_{\mu\nu)}{}^\sigma+T_{(\lambda\mu}{}^\alpha T_{\nu)\alpha}{}^\sigma.\qquad[4.51],\ \text{corrected}$$
[4.50] holds as printed (checks S4-29, R13). [4.51] holds with the **opposite sign** of the whole right side (checks S4-30,
R14: relative residual of the printed sign 2.00, of the corrected sign $9\times10^{-15}$). In the absence of torsion both
reduce to the familiar Bianchi identities.

## 5. Lord's Section 5 in brief: Einstein's theory

Lord fixes a "special gauge" in which the $\gamma_I$ are constant, so that $d_I\gamma_J=0$ and, by [4.20],
$C^{\rm Lord}_{JIK}$ is proportional to $g_{\rm Lord}a^{\rm Lord}_{IJK}$ [5.2] (with the corrected [4.20] the factor is $2g_{\rm Lord}$, not
$g_{\rm Lord}$). He accompanies a change of the coupling constant by a change of the frame,
$\mathfrak e_I{}^\rho=\delta_I^\rho+g_{\rm Lord}a_I{}^\rho$ [5.3], and lets $g_{\rm Lord}\to0$: the space-time becomes flat, the frame
becomes the coordinate basis, the $\gamma$'s become constant, and $D\to\partial$ [5.1]-[5.7]. The metric is
$g_{\mu\nu}=\eta_{\mu\nu}+g_{\rm Lord}A_{\mu\nu}$ [5.6], where $A_{\mu\nu}$ stays finite in the limit and becomes the symmetric potential of the
free spin-2 field of Section 3. The curvature divided by the coupling, $A_{\mu\nu\rho\kappa}=(2/g_{\rm Lord})R_{\mu\nu\rho\kappa}$ [5.13], has a
finite limit and becomes the spin-2 field tensor of Section 2. Its tracelessness, which the BW spin-2 equation imposes,
becomes Einstein's equations in empty space, $R_{\mu\nu}=0$ [5.17], and Lord remarks that they follow from the chirality
condition [5.18], the analogue of the condition that makes neutrinos left-handed. With a source, the traceless part of
the curvature is the Weyl tensor $C^{\rm Weyl}_{\mu\nu\rho\kappa}$ [5.29], and the trace part gives an equation of the form
$R_{\mu\nu}-\tfrac12g_{\mu\nu}R=-g_{\rm Lord}^2(j_{\mu\nu}-g_{\mu\nu}j)$ [5.24], which is Einstein's equation when $j_{\mu\nu}-g_{\mu\nu}j$ is identified
with a multiple of the energy-momentum tensor of matter [5.25]. All of this requires zero torsion; Lord stresses that
the vanishing of the torsion is essential to his formulation [5.8]-[5.11].

**What gq takes from Section 5.** The *logic* (gravity as the gauge field of the local ${\rm SL}(2,\mathbb C)$, the frame as an
auxiliary field, Einstein's equations from the gauge construction). The *normalizations* of Section 5 inherit the
factor-2 problems of [4.20] and [4.48]; PROJECT gq did not check Section 5 by program and does not use its numerical
factors. The coupling of the dark spinor to gravity in gq is built afresh from the tetrad and the spin connection, with
every factor derived and checked in the gq documents on gravity.

## 6. Comparison with the Lagrangian gauge theories

Lord's Lorentz group in [4.8] has constant parameters (the matrix $\mathsf L$ is constant) but variable generators; this
is "not really a Yang-Mills group", as he says. In the theories of Utiyama (1956) and Kibble (1961) the Lorentz group is
made local in the usual way, with parameters that depend on the point, and a Lagrangian is given for the auxiliary fields.
Sciama (1962) takes the rotations of the vierbein as the gauge group and varies the action $\int|\mathfrak e|R$ with respect to
the frame and the spin connection independently; the equation for the spin connection then ties the torsion to the
spin density of matter: matter with spin produces torsion (this is the Einstein-Cartan theory). Lord avoids a Lagrangian,
uses the BW equations instead, and needs zero torsion. For PROJECT gq this is the central difference: the dark spinor has
spin, and in a Lagrangian gauge theory of the Poincare group its spin density is a source of torsion; whether that
torsion is present and what it does is analysed in the gq document on the coupling to gravity.

## 7. Results of the programs

Two independent programs checked Lord's Sections 1 and 4: (A) Wolfram Language, exact rational arithmetic
(`code/wolfram/check_lord_part1.wls`, 29 checks; `check_lord_part2.wls`, 15 checks); (B) Rust, floating point, standard
library only (`code/rust/lord_check`, 17 checks). Every quantity that the definitions leave free is drawn at random with a
fixed seed. Every verdict of (B) agrees with the corresponding verdict of (A).

| Lord | statement | verdict | checks |
|:--|:--|:--|:--|
| [1.2]-[1.17], [1.22], [1.23] | Section 1 identities | hold as printed | S1-1 to S1-12, R2, R3 |
| [4.2] text | "any linearly independent Hermitian $\sigma^a$" | needs the restriction of Section 4.1 | S4-2, R1 |
| [4.2]-[4.5] | change of representation of $\sigma,\bar\sigma,\gamma$ | holds | S4-1 |
| [4.7a] | Jacobi identity | holds | S4-18 |
| [4.8], [4.9] | variable $L(x)$ and its generators | hold | S4-3, S4-4 |
| [4.11], [4.12] | non-invariance of the free equation | holds | S4-5 |
| [4.14] | law of $\Gamma_a$ under Lorentz rotations | **fails; corrected** (sign, $d'$) | S4-6, R4 |
| [4.15] | $\Gamma_a$ in the span of $\gamma^{bc}$; inversion | holds | S4-7, S4-8, R6 |
| [4.16] | law of $a_{abc}$ | **fails; corrected** (index, $1/(4g)$, sign) | S4-9 |
| [4.19] | $C$ exists with $D\gamma=0$ | holds | S4-10, R8 |
| [4.20] | value of $C_{ba}{}^e$ | **fails; corrected** (both terms $\times2$) | S4-11, R9 |
| [4.21]-[4.23] | extra term of $\tfrac12{\rm tr}[(d\gamma)\gamma]$ | **fails; corrected** | S4-13, R11 |
| [4.24] | $C_{bae}=-C_{eab}$ | holds | S4-12, R10 |
| [4.25] | $D\epsilon=0$ | holds (sign slip in the first line) | S4-14 |
| [4.26]-[4.29] | enabling identities $D\gamma^5=DC=0$ | hold | S4-32 |
| [4.31] | gauge law of $\Gamma_a$ | **fails; corrected** (sign) | S4-15, R5 |
| [4.32] | gauge law of $a_{abc}$ | **fails; corrected** ($1/(4g)$, sign) | S4-16, R7 |
| [4.32] text | $C_{abc}$ invariant | holds (with the corrected laws) | S4-17 |
| [4.34]-[4.36] | metric from the frame | hold | S4-19 |
| [4.37] | definition of $\Gamma_{\mu\nu}{}^\rho$ | holds | S4-22 |
| [4.38] | $D_av^\mu$ | **misprint; corrected** | S4-23 |
| [4.39] | $Y_{\mu\nu}{}^\rho$ | holds | S4-20 |
| [4.40], [4.41] | tensor law of $Y$ iff [4.41] | holds | S4-21 |
| [4.42] | law of the affine connection | holds | S4-27 |
| [4.43], [4.44] | symmetric and skew parts | hold | S4-24 to S4-26, R15, R16 |
| [4.45], [4.46] | commutator on vectors | holds | S4-28, R12 |
| [4.47], [4.48] | commutator on spinors | **[4.48] fails; the coefficient is 1/4** | S4-31, R17 |
| [4.50] | Bianchi identity with torsion | holds | S4-29, R13 |
| [4.51] | cyclic identity with torsion | **fails; corrected** (overall sign) | S4-30, R14 |

## 8. The dictionary: Lord's group and the SL(2,C) of PROJECT gq (item [7](iv))

**The two groups.** (A) Lord's group: the unimodular $2\times2$ matrices $S(x)$, acting by $\sigma^I\mapsto S\sigma^IS^\dagger$ on the
local Pauli matrices and by ${\rm diag}(S,(S^\dagger)^{-1})$ on Dirac spinors, made local. (B) The group of PROJECT gq: the
unit bi-quaternions $\mathbf g(x)$, the Lorentz part of the Lorentz super-loop $\mathbb L_{\rm LL}$ (the bi-octonions of norm 1;
a bi-octonion is a pair $\mathbf a+\mathbf b\mathbf e_4$ of bi-quaternions $\mathbf a$, $\mathbf b$, and its *spinor charges* are the elements
$\mathbf b\mathbf e_4$), acting on the points of M31 by $\mathbf x\mapsto\mathbf g\mathbf x\mathbf g^\dagger$, on frames by
$\mathbf f\mapsto\tilde{\mathbf g}\mathbf f\tilde{\mathbf g}^\dagger$, on Dirac spinors by $\mathsf S_{\rm LL}(\mathbf g)$, and on the spinor charges by the
automorphism $\mathbf b\mathbf e_4\mapsto(\mathbf b\bar{\mathbf g})\mathbf e_4$ of the bi-octonions.

**The map.** $\mathbf g\mapsto S=M_{\rm LL}(\tilde{\mathbf g})$.

**Statements and proofs.** Each statement below was verified in exact arithmetic (checks D0 to D7) by the
program `check_lord_dictionary.wls`, which stands in the folder `code/wolfram` of the repository.

1. *(D1) The map is an isomorphism of groups onto ${\rm SL}(2,\mathbb C)$.* $M_{\rm LL}$ is multiplicative and one-to-one from the unit
   bi-quaternions onto ${\rm SL}(2,\mathbb C)$; complex conjugation $\mathbf g\mapsto\tilde{\mathbf g}$ is multiplicative (it conjugates the
   coefficients and keeps the products of the units, which are real) and is its own inverse. The composition is therefore an
   isomorphism.
2. *(D2) The spinor actions agree:* ${\rm diag}(S,(S^\dagger)^{-1})=\mathsf S_{\rm LL}(\mathbf g)$, because
   $(M_{\rm LL}(\tilde{\mathbf g})^\dagger)^{-1}=M_{\rm LL}(\mathbf g)$.
3. *(D3) The actions on the Pauli matrices agree:* $S\sigma^\mu S^\dagger=M_{\rm LL}(\tilde{\mathbf g}\mathbf f_\mu\tilde{\mathbf g}^\dagger)$, since
   $M_{\rm LL}(\mathbf f_\mu)=\sigma_\mu$ and $M_{\rm LL}(\mathbf b^\dagger)=M_{\rm LL}(\mathbf b)^\dagger$. Lord's change of representation is the
   turning of the canonical frame of M31 by $\tilde{\mathbf g}$; a *local* change of representation is a field of frames
   $\mathbf f_I(x)=\tilde{\mathbf g}(x)\mathbf f_I\tilde{\mathbf g}(x)^\dagger$, that is, a local Lorentz rotation of a frame.
4. *(D4) The partners:* $\bar\sigma^\mu$ is the matrix of the conjugate point $\bar{\mathbf f}_\mu$, and changes by
   $(S^\dagger)^{-1}\bar\sigma^\mu S^{-1}=M_{\rm LL}(\mathbf g)\bar\sigma^\mu M_{\rm LL}(\mathbf g)^\dagger$.
5. *(D5) The Dirac matrices* of Lord are those of gq; Lord's $\gamma^5$ is $-\gamma^{\rm ch}_{\rm LL}$.
6. *(D6) The Lorentz matrices:* for $L=M_{\rm LL}(\tilde{\mathbf h})$, Lord's $\Lambda_\nu{}^\mu$ of [1.8] equals $[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}$.
7. *(D7) The spinor charges of the super-loop:* under the automorphism with $(\mathbf g,\mathbf v=\mathbf e_0)$, a spinor charge
   $\mathbf b\mathbf e_4$ goes to $(\mathbf b\bar{\mathbf g})\mathbf e_4$, and its Weyl isodoublet $\psi'_{\rm LL}(\mathbf b)=\mathsf E_{\rm LL}^{-1}M_{\rm LL}(\mathbf b)^{\mathsf T}$
   goes to $M_{\rm LL}(\mathbf g)\psi'_{\rm LL}(\mathbf b)$: each column is a right-handed spinor, transformed by the lower block of
   $\mathsf S_{\rm LL}(\mathbf g)$, which is Lord's $(S^\dagger)^{-1}$. *Proof:* $M_{\rm LL}(\mathbf b\bar{\mathbf g})^{\mathsf T}=M_{\rm LL}(\bar{\mathbf g})^{\mathsf T}M_{\rm LL}(\mathbf b)^{\mathsf T}$,
   and $\mathsf E_{\rm LL}^{-1}Y^{\mathsf T}\mathsf E_{\rm LL}=Y^{-1}$ for every $2\times2$ matrix $Y$ of determinant 1, applied to
   $Y=M_{\rm LL}(\bar{\mathbf g})=M_{\rm LL}(\mathbf g)^{-1}$.

**Conclusion.** Lord's group of the local changes of representation of the Pauli algebra is, element by element and in
all its actions, the group of the local unit bi-quaternions of PROJECT gq, the ${\rm SL}(2,\mathbb C)$ contained in the Lorentz
super-loop. Its gauge field is the spin connection; Lord's reference vectors are the frame field of gq.

## 9. What must be remembered (the record of this study)

1. Conventions: Lord's metric and Dirac matrices are those of gq; Lord's $\gamma^5=-\gamma^{\rm ch}_{\rm LL}$; Lord's
   $\epsilon_{0123}=+1$ against gq's $\varepsilon_{\rm LC}^{0123}=+1$; Lord's affine connection has the derivative as its second lower
   index; Lord's curvature has the opposite sign to the Misner-Thorne-Wheeler convention.
2. Dictionary: Lord's $S=M_{\rm LL}(\tilde{\mathbf g})$ and ${\rm diag}(S,(S^\dagger)^{-1})=\mathsf S_{\rm LL}(\mathbf g)$; Lord's
   $\Lambda_\nu{}^\mu=[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}$ for $L=M_{\rm LL}(\tilde{\mathbf h})$; a change of representation is the turning of frames
   by $\tilde{\mathbf g}$.
3. Corrected equations: [4.14] and [4.31] (sign of the inhomogeneous term; transformed derivative); [4.16] and [4.32]
   (coefficient $1/(4g)$; three factors $\mathsf L^{-1}$); [4.20] ($C=2ga+\tfrac14{\rm tr}$); [4.23]; [4.38] (index); [4.48]
   (coefficient $\tfrac14$); [4.51] (sign). Restriction on $\sigma^a(x)$: they must be the matrices of a frame.
4. Lord's theory needs zero torsion; a Lagrangian gauge theory of the Poincare group with spinning matter (Sciama, Kibble)
   has torsion sourced by spin.

## 10. Provenance of this document

| item | value |
|:--|:--|
| source | Lord's paper, PDF with SHA-256 c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275 (not committed: copyrighted); Sections 1, 3, 4, 5 read from page images rendered at 150 and 160 dots per inch |
| programs | `code/wolfram/check_lord_part1.wls` (29 checks, 2.4 s), `code/wolfram/check_lord_part2.wls` (15 checks, 17 s), `code/wolfram/check_lord_dictionary.wls` (8 checks, about 2 s), `code/rust/lord_check` (17 checks, under 1 s) |
| how to run | `timeout -k 10 360 wolframscript -file code/wolfram/check_lord_part1.wls` (and part2, dictionary); `cd code/rust/lord_check && cargo run --release` |
| reports | `reports/lord/checks_part1_wolfram.tsv`, `checks_part2_wolfram.tsv`, `dictionary_wolfram.tsv`, `checks_rust.tsv` |
| software | Mathematica 15.0.1 with WolframScript 1.14.0; Rust 1.100.1; on M5MAX (Apple M5 Max, macOS 27.2.1) |
| incident | the first run of `check_lord_part2.wls` exceeded 360 s and was stopped; see `provenance/timeouts/T1_check_lord_part2.md`; the rewritten program uses exact truncated Taylor arithmetic |
| not done | Lord's Sections 2, 3 and 5 were not checked by program; Section 4.6 relies on the flat-space equivalence of Section 2, which was not re-derived |
| written by | the assistant of PROJECT gq, for Patrick Lee Nash, Ph.D.; 4 December 2026 |

**References.** E. A. Lord, Proc. Camb. Phil. Soc. 69, 423 (1971). V. Bargmann and E. P. Wigner, Proc. Nat. Acad. Sci. USA 34,
211 (1948). R. Utiyama, Phys. Rev. 101, 1597 (1956). T. W. B. Kibble, J. Math. Phys. 2, 212 (1961). D. W. Sciama, in *Recent
Developments in General Relativity* (Pergamon, 1962), p. 415. C. W. Misner, K. S. Thorne and J. A. Wheeler, *Gravitation*
(Freeman, 1973).
