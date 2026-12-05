# Lord's gauge theory of gravitation, read and understood
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 3

## 0. What this document is

**The paper.** E. A. Lord, "General relativity from gauge invariance", Proceedings of the Cambridge Philosophical
Society 69 (1971) 423-442. In this document it is called *Lord's paper*, and an equation number in square brackets,
such as [4.14], is the number that the equation carries in Lord's paper. The paper is not reproduced here; every
equation that PROJECT gq uses is written again, derived step by step, in the symbols of PROJECT gq, so that a reader can
follow the argument without the paper.

**The idea of the paper, in one paragraph.** The equations of free particles with spin can be written with the
$2\times2$ Pauli matrices. These matrices are not unique: any other set obtained from them by
$\sigma^\mu\mapsto S_{\rm Lord}\sigma^\mu S_{\rm Lord}^\dagger$, with a complex $2\times2$ matrix $S_{\rm Lord}$ of determinant 1, serves equally well (the label
Lord marks an object of his paper; he writes the matrix $S$). Lord calls this freedom the group of the
*changes of representation*. He lets $S_{\rm Lord}$ depend on the point of space-time (he makes the group *local*, as in a
Yang-Mills theory) and asks what auxiliary fields are then needed to keep the equations invariant. The auxiliary fields
turn out to be a connection for spinors, a connection for vectors and a field of frames; he shows that, when their
coupling constant tends to zero, they become the potentials of a free field of spin 2, and that with the coupling they
obey Einstein's equations. Gravitation thus appears as the gauge theory of the local changes of representation of the
Pauli algebra.

**What PROJECT gq adds.** (1) Every equation of Lord's Section 4 was checked against Lord's own definitions by two
independent programs (Section 7). Ten statements do not hold as printed; for each, the correct form is derived and
verified. Four further slips of a sign or of an index, which do not change any result, are noted where they occur (in
[4.12], [4.14], [4.25] and [4.37]). (2) The group of Lord's local changes of representation is identified, element by element, with the group of
the unit bi-quaternions of PROJECT gq, which is the ${\rm SL}(2,\mathbb C)$ of the Lorentz super-loop (Section 8).
(3) A short record of what must be remembered (Section 9).

**How to read.** Section 1 defines every symbol. Section 2 re-derives Lord's Section 1 (two-component spinors and the
Lorentz group). Section 3 summarizes Lord's Sections 2 and 3 (the free field of spin 2). Section 4 is the heart:
Lord's Section 4, step by step. Section 5 describes Lord's Section 5 (Einstein's theory). Section 6 compares with the
Lagrangian gauge theories of Utiyama, Kibble and Sciama. Section 7 lists the results of the programs; Section 8 gives
the dictionary; Section 9 the summary; Section 10 says how the results were obtained; Appendix A prints the complete
source code of the four programs, the commands that run them and their complete outputs.

## 1. Symbols and conventions used in this document

**Units.** $c=\hbar=1$.

**Indices.** Greek letters $\mu,\nu,\rho,\kappa,\lambda$ run over $0,1,2,3$ and label the coordinates $x^\mu$ of space-time. Capital
Latin letters $I,J,K,L$ run over $0,1,2,3$ and label the four vectors of a *frame* (Lord's small Latin letters
$a,b,c,e,f,\dots$ from his Section 4 on). Where a formula needs more indices than these, the same letters are used with a
prime ($\mu',\nu'$; $I',J',K'$); a prime on an index has no other meaning. Latin $j,k,l$ run over $1,2,3$. The small
letters $a,b$ with a number, as in $a_1$, label the four components of a Dirac spinor. A repeated index, once up and
once down, is summed. Round brackets around three indices mean the sum of the three cyclic orders of these indices,
for example $d_{(I}X_{JK)}{}^L=d_IX_{JK}{}^L+d_JX_{KI}{}^L+d_KX_{IJ}{}^L$ (Lord's notation, kept).

**Lord's letters.** An object of Lord's paper with which this document computes carries the label Lord
($S_{\rm Lord}$, $L_{\rm Lord}$, $\Gamma^{\rm Lord}_I$, and so on; the table at the end of this section lists them). Where the document
reports what is *printed* in the paper, for example a misprint, the printed formula is quoted in Lord's own letters,
and the sentence says so ("Lord prints", "the printed [4.14]"); the same table gives the name that PROJECT gq uses for
each of these letters.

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
Lord's fifth matrix, written $\gamma^5_{\rm Lord}$ here, is ${\rm diag}(1,1,-1,-1)=-\gamma^{\rm ch}_{\rm LL}$ (check D5 of Section 8). The
charge-conjugation matrix is $C_{\rm LL}={\rm diag}(\mathsf E_{\rm LL},-\mathsf E_{\rm LL})$ (the matrix that Lord writes $C$ is the same matrix). The products
$$\gamma^{\mu\nu}_{\rm Lord}=\tfrac12(\gamma^\mu\gamma^\nu-\gamma^\nu\gamma^\mu),\qquad
\sigma^{\mu\nu}_{\rm Lord}=\tfrac12(\sigma^\mu\bar\sigma^\nu-\sigma^\nu\bar\sigma^\mu)\qquad[1.15],[1.4]$$
are called the *pair matrices* here (the decoration "Lord" marks them as Lord's objects). With frame indices they are
written $\gamma^{IJ}_{\rm Lord}$; indices are lowered with $\eta$.

**Levi-Civita symbol.** Lord uses a totally antisymmetric symbol with the *lower* value $+1$ for the indices $0123$;
it is written $\epsilon^{\rm Lord}_{\mu\nu\rho\kappa}$ here, so $\epsilon^{\rm Lord}_{0123}=+1$. PROJECT gq uses $\varepsilon_{\rm LC}^{\mu\nu\rho\kappa}$ with the
*upper* value $+1$, so $\varepsilon_{{\rm LC}\,0123}=-1$ and $\epsilon^{\rm Lord}_{\mu\nu\rho\kappa}=-\varepsilon_{{\rm LC}\,\mu\nu\rho\kappa}$.

**Bi-quaternions.** The units are $\mathbf e_0,\mathbf e_1,\mathbf e_2,\mathbf e_3$, with $\mathbf e_0$ the identity and
$\mathbf e_j\mathbf e_k=-\delta_{jk}\mathbf e_0+{\rm sgn}(j,k,l)\mathbf e_l$, where ${\rm sgn}(j,k,l)$ is the sign of the permutation
$(j,k,l)$ of $(1,2,3)$ and $0$ if two indices are equal. A bi-quaternion is $\mathbf b=\sum_{p=0}^3\xi_p\mathbf e_p$ with complex
coefficients $\xi_p$; the imaginary unit $i$ commutes with every $\mathbf e_p$. Its *conjugate* is $\bar{\mathbf b}$ (signs of
$\xi_1,\xi_2,\xi_3$ changed), its *complex conjugate* $\mathbf b^*$ (every $\xi_p$ conjugated; for a unit bi-quaternion $\mathbf g$ it is
written $\tilde{\mathbf g}$), its *Hermitian conjugate* $\mathbf b^\dagger=(\bar{\mathbf b})^*$. The norm is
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
is $\mathbf f_0=\mathbf e_0$, $\mathbf f_j=i\mathbf e_j$, so $M_{\rm LL}(\mathbf f_\mu)=\sigma_\mu$. A unit bi-quaternion $\mathbf h$ *turns* a frame
by $\mathbf f_\mu\mapsto\mathbf h\,\mathbf f_\mu\,\mathbf h^\dagger$.

**Names given in PROJECT gq to Lord's objects** (so that no gq symbol is overloaded):

| Lord's letter | meaning | in this document |
|:--|:--|:--|
| $S$, $S(x)$ | a unimodular $2\times2$ matrix of a change of representation | $S_{\rm Lord}$; it is $M_{\rm LL}(\tilde{\mathbf g}(x))$, with a unit bi-quaternion field $\mathbf g(x)$ |
| $S$ ($4\times4$) | the block-diagonal matrix of $S$ and $(S^\dagger)^{-1}$ | $\mathsf S_{\rm LL}(\mathbf g(x))$ |
| $L$, $L(x)$ | the ${\rm SL}(2,\mathbb C)$ matrix of a Lorentz rotation | $L_{\rm Lord}$; it is $M_{\rm LL}(\tilde{\mathbf h}(x))$, with a unit bi-quaternion field $\mathbf h(x)$ |
| $L$ ($4\times4$) | the block-diagonal matrix of $L$ and $(L^\dagger)^{-1}$ | $\mathsf S$ (in Sections 4.3 and 4.4); $\mathsf S_{\rm LL}(\mathbf h(x))$ |
| $\Lambda_\nu{}^\mu$ | the coefficients of a Lorentz transformation | the entry $[\mathsf L]_{\nu\mu}$ of the Lorentz matrix $\mathsf L$; it equals $[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}$ (check D6) |
| $\phi$, $\chi$ | the upper and the lower half of a Dirac spinor | $\psi_{\rm L}$, $\psi_{\rm R}$ |
| $\gamma^5$ | his fifth Dirac matrix, ${\rm diag}(1,1,-1,-1)$ | $\gamma^5_{\rm Lord}=-\gamma^{\rm ch}_{\rm LL}$ |
| $\epsilon$ ($2\times2$); $\epsilon_{\mu\nu\rho\sigma}$ | the spinor metric; his Levi-Civita symbol | $\mathsf E_{\rm LL}$; $\epsilon^{\rm Lord}_{\mu\nu\rho\kappa}$ |
| $C$ ($4\times4$) | the charge-conjugation matrix | $C_{\rm LL}$ |
| $\psi_{A_1\cdots A_{2s}}$ | a symmetric spinor with $2s$ Dirac indices, for a particle of spin $s$ | $\psi_{a_1\cdots a_n}$ with $n$ Dirac indices, for the spin $\tfrac n2$ |
| $A_{\mu\nu\rho\sigma}$, $A_{\mu\nu}$; $f_{\mu\nu}$; $j_{\nu\rho\sigma}$, $j_{\mu\nu}$, $j$ | the field tensor of spin 2 and its potential; the field tensor of spin 1; the sources | $A^{\rm Lord}_{\mu\nu\rho\kappa}$, $A^{\rm Lord}_{\mu\nu}$; $f^{\rm Lord}_{\mu\nu}$; $j^{\rm Lord}_{\nu\rho\kappa}$, $j^{\rm Lord}_{\mu\nu}$, $j^{\rm Lord}$ |
| $\sigma^a(x)$, $\gamma^a(x)$ | local Pauli and Dirac matrices | $\sigma^I(x)$, $\gamma^I(x)$ |
| $d_a$, $X_{ab}{}^c$ | derivations and their commutator coefficients | $d_I$, $X_{IJ}{}^K$ |
| $\Gamma_a$ | auxiliary fields (spinor connection) | $\Gamma^{\rm Lord}_I$; after a transformation, $\Gamma^{{\rm Lord}\,\prime}_I$ |
| $g$ | coupling constant | $g_{\rm Lord}$ |
| $a_{abc}$; $a_a{}^\rho$ | potentials; the deviation of the frame of his equation [5.3] | $a^{\rm Lord}_{IJK}$; $a^{\rm Lord}_I{}^\rho$ |
| $C_{ba}{}^e$ | connection coefficients of vectors | $C^{\rm Lord}_{JI}{}^K$ |
| $h_a{}^\mu$ | reference vectors (vierbein) | the frame $\mathfrak e_I{}^\mu$ |
| $\Gamma_{\mu\nu}{}^\rho$ | affine connection | $\Gamma^\rho{}_{\mu\nu}$ (same order of the lower indices; the second, $\nu$, is the derivative index) |
| $T_{\mu\nu}{}^\rho$ | torsion | $\mathcal T^\rho{}_{\mu\nu}=\Gamma^\rho{}_{\mu\nu}-\Gamma^\rho{}_{\nu\mu}$ |
| $R_{\mu\nu\rho}{}^\sigma$ | curvature, with Lord's index order and sign | $R^{\rm Lord}{}^\kappa{}_{\rho\mu\nu}$; with the indices in his order, $R^{\rm Lord}_{\mu\nu\rho}{}^\kappa$ |
| $Y_{\mu\nu}{}^\rho$ | commutator coefficients of the $d_\mu$ | $Y_{\mu\nu}{}^\rho$ |
| $G^\mu{}_\nu$ | a general linear transformation of the frame | $G^{\rm Lord}{}^\mu{}_\nu$; in Section 4.8, where no other $G$ occurs, the label is left out |

Lord's curvature $R^{\rm Lord}$ has the opposite overall sign to the convention of Misner, Thorne and Wheeler, which
PROJECT gq uses for its own curvature tensor; the superscript "Lord" keeps the two apart.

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
$\sigma_{\mu\nu,{\rm Lord}}=\tfrac i2\epsilon^{\rm Lord}_{\mu\nu\rho\kappa}\sigma^{\rho\kappa}_{\rm Lord}$ [1.6], [1.7].
(Program checks S1-3 and S1-4 of Section 7.)

**2.3 Lorentz transformations of two-component spinors.** Given a Lorentz matrix $\mathsf L$, Lord finds a unimodular $2\times2$
matrix, written $L_{\rm Lord}$ here, with
$$\textstyle\sum_\nu[\mathsf L]_{\nu\mu}\,L_{\rm Lord}\,\sigma^\nu L_{\rm Lord}^\dagger=\sigma^\mu.\qquad[1.8]$$
(The entry $[\mathsf L]_{\nu\mu}$, in row $\nu$ and column $\mu$, is the coefficient that Lord writes $\Lambda_\nu{}^\mu$.) For the infinitesimal
Lorentz matrix $[\mathsf L]_{\mu\nu}=\delta_\mu^\nu+\eta^{\nu\rho}\varpi_{\rho\mu}$ with small antisymmetric
$\varpi_{\rho\mu}=-\varpi_{\mu\rho}$, the solution is $L_{\rm Lord}=1_2+\tfrac14\varpi_{\mu\nu}\sigma^{\mu\nu}_{\rm Lord}$ to first order (check S1-5). A
column of two complex numbers that is multiplied by $L_{\rm Lord}$ is a spinor of type $(\tfrac12,0)$; a column that is
multiplied by $(L_{\rm Lord}^\dagger)^{-1}$ is of type $(0,\tfrac12)$. A Dirac spinor $\psi$ is a column of four numbers: its upper half
$\psi_{\rm L}$ is of the first type and its lower half $\psi_{\rm R}$ of the second (Lord writes $\phi$ and $\chi$ for the two halves). It
changes by the $4\times4$ matrix ${\rm diag}(L_{\rm Lord},(L_{\rm Lord}^\dagger)^{-1})$, and [1.8] becomes
$$\textstyle\sum_\nu[\mathsf L]_{\nu\mu}\,{\rm diag}(L_{\rm Lord},(L_{\rm Lord}^\dagger)^{-1})\,\gamma^\nu\,{\rm diag}(L_{\rm Lord},(L_{\rm Lord}^\dagger)^{-1})^{-1}=\gamma^\mu .\qquad[1.16]$$
*In gq symbols* (checks D2, D6): with $L_{\rm Lord}=M_{\rm LL}(\tilde{\mathbf h})$ for a unit bi-quaternion $\mathbf h$, the
block-diagonal matrix of [1.16] is $\mathsf S_{\rm LL}(\mathbf h)$, and $[\mathsf L]_{\nu\mu}=[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}$; [1.16] becomes
$[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}\mathsf S_{\rm LL}(\mathbf h)\gamma^\nu_{\rm LL}\mathsf S_{\rm LL}(\mathbf h)^{-1}=\gamma^\mu_{\rm LL}$, which is the
covariance of the Dirac matrices stated in Section 1. Note: the upper half $\psi_{\rm L}$, of Lord's type $(\tfrac12,0)$, changes by
$M_{\rm LL}(\tilde{\mathbf h})$; in gq this is called a *left-handed* spinor.

**2.4 Further identities** (all verified, checks S1-6 to S1-11): $\gamma^\mu\gamma^5_{\rm Lord}+\gamma^5_{\rm Lord}\gamma^\mu=0$ and
$(\gamma^5_{\rm Lord})^2=1_4$ [1.11], [1.12]; $\gamma^5_{\rm Lord}=-i\gamma^0\gamma^1\gamma^2\gamma^3=-\tfrac{i}{24}\epsilon^{\rm Lord}_{\mu\nu\rho\kappa}\gamma^\mu\gamma^\nu\gamma^\rho\gamma^\kappa$ [1.13];
$C_{\rm LL}\gamma^\mu C_{\rm LL}^{-1}=-(\gamma^\mu)^{\mathsf T}$ [1.14]; $\gamma^{\mu\nu}_{\rm Lord}={\rm diag}(\sigma^{\mu\nu}_{\rm Lord},-(\sigma^{\mu\nu}_{\rm Lord})^\dagger)$
[1.15]; $\gamma^5_{\rm Lord}\gamma_{\mu\nu,{\rm Lord}}=\gamma_{\mu\nu,{\rm Lord}}\gamma^5_{\rm Lord}=$ the dual of $\gamma_{\mu\nu,{\rm Lord}}$ [1.17].

**2.5 The changes of representation.** The free equations keep their form when the Dirac matrices are replaced by
$\gamma^\mu\mapsto X\gamma^\mu X^{-1}$ and the spinors by $\psi\mapsto X\psi$ for any invertible $4\times4$ matrix
$X$ [1.21]. Lord keeps only the subgroup that preserves the block form [1.9]: a unimodular $2\times2$ matrix $S_{\rm Lord}$ acts by
$$\sigma^\mu\mapsto S_{\rm Lord}\sigma^\mu S_{\rm Lord}^\dagger,\qquad\psi_{\rm L}\mapsto S_{\rm Lord}\psi_{\rm L},\qquad\psi_{\rm R}\mapsto(S_{\rm Lord}^\dagger)^{-1}\psi_{\rm R} .\qquad[1.22]$$
For every $2\times2$ matrix $X$ the matrix $X^{\mathsf T}\mathsf E_{\rm LL}X$ is antisymmetric, and its one independent entry is $\det X$, so
$X^{\mathsf T}\mathsf E_{\rm LL}X=\det X\,\mathsf E_{\rm LL}$; for the unimodular $S_{\rm Lord}$ this gives $\mathsf E_{\rm LL}S_{\rm Lord}=(S_{\rm Lord}^{\mathsf T})^{-1}\mathsf E_{\rm LL}$. Hence
the partners change by
$$\bar\sigma^\mu\mapsto(S_{\rm Lord}^\dagger)^{-1}\bar\sigma^\mu S_{\rm Lord}^{-1},\qquad[1.23]$$
and so $\gamma^\mu\mapsto{\rm diag}(S_{\rm Lord},(S_{\rm Lord}^\dagger)^{-1})\,\gamma^\mu\,{\rm diag}(S_{\rm Lord},(S_{\rm Lord}^\dagger)^{-1})^{-1}$ (check S1-12). In gq symbols (Section 8):
$S_{\rm Lord}=M_{\rm LL}(\tilde{\mathbf g})$, ${\rm diag}(S_{\rm Lord},(S_{\rm Lord}^\dagger)^{-1})=\mathsf S_{\rm LL}(\mathbf g)$, and $\sigma^\mu\mapsto S_{\rm Lord}\sigma^\mu S_{\rm Lord}^\dagger$ is the
turning of the canonical frame by $\tilde{\mathbf g}$.

## 3. Lord's Sections 2 and 3 in brief: the field of spin 2

Lord describes a free particle of spin $\tfrac n2$ by a completely symmetric spinor $\psi_{a_1\cdots a_n}$ with $n$ Dirac indices,
each with the values $1,2,3,4$ (the *Bargmann-Wigner* (BW) formulation): each index obeys a Dirac equation,
$\gamma^{\mu}{}_{a_1}{}^{b}\partial_\mu\psi_{ba_2\cdots a_n}=m\psi_{a_1\cdots a_n}$ [1.18], and for mass $m=0$ also
$\gamma^5_{\rm Lord}{}_{a_1}{}^b\psi_{ba_2\cdots a_n}=\psi_{a_1a_2\cdots a_n}$ [1.19]. For spin 1 ($n=2$) and $m=0$ the spinor is equivalent to a complex self-dual
antisymmetric tensor whose real and imaginary parts obey Maxwell's equations [2.1]-[2.5]. For spin 2 ($n=4$) and $m=0$ the spinor
is equivalent to a real tensor $A^{\rm Lord}_{\mu\nu\rho\kappa}$ with the symmetries of a Riemann tensor (antisymmetric in each pair,
symmetric under exchange of the pairs, cyclic identity, and traceless) [2.19]-[2.22]; the BW equation says that this
tensor obeys the analogue of Maxwell's equations [2.24], [2.25]. Lord then introduces potentials: the tensor is a
curl-like derivative of a three-index potential [2.26], which in turn is built from a symmetric two-index potential $A^{\rm Lord}_{\mu\nu}$ (after
a choice of gauge) [2.28]-[2.36]; the traceless condition then becomes [2.37], which is *exactly the linearized form of
Einstein's equations*, here holding exactly for a field in flat space-time. In Section 3 the spin-2 field is coupled to a
source $j^{\rm Lord}_{\nu\rho\kappa}$ [3.1], and the potentials are rebuilt in the presence of the source [3.6]-[3.22]. PROJECT gq does not
use these sections beyond this summary; it uses the statement that the free spin-2 field and linearized gravity are the
same equations, which is standard.

## 4. Lord's Section 4 in gq symbols, step by step

In each step Lord's statement is given first, in gq symbols, then the derivation, then the verdict of the programs
(Section 7). "Corrected" means: the printed equation does not follow from Lord's definitions; the correct equation is
derived here and verified by both programs.

### 4.1 Local changes of representation [4.1]-[4.5]

Let $\mathbf g(x)$ be a field of unit bi-quaternions on space-time and $S_{\rm Lord}(x)=M_{\rm LL}(\tilde{\mathbf g}(x))$. Lord replaces the
constant Pauli matrices by four fields of Hermitian matrices $\sigma^I(x)$ that change by
$$\begin{aligned}&\sigma^I(x)\mapsto S_{\rm Lord}(x)\,\sigma^I(x)\,S_{\rm Lord}(x)^\dagger,&&[4.2]\\
&\bar\sigma^I(x)=-\mathsf E_{\rm LL}\,\sigma^I(x)^{\mathsf T}\mathsf E_{\rm LL}\mapsto(S_{\rm Lord}(x)^\dagger)^{-1}\bar\sigma^I(x)S_{\rm Lord}(x)^{-1},&&[4.3],[4.4]\end{aligned}$$
and forms $\gamma^I(x)$ from them by [1.9]; then $\gamma^I(x)\mapsto\mathsf S_{\rm LL}(\mathbf g(x))\gamma^I(x)\mathsf S_{\rm LL}(\mathbf g(x))^{-1}$ [4.5]
(check S4-1). The derivation is that of Section 2.5, applied at each point.

**A restriction that Lord does not state (check S4-2).** Lord says that the $\sigma^I(x)$ may be *any* four linearly
independent Hermitian matrices. Then, however, the Clifford relation $\tfrac12(\gamma^I\gamma^J+\gamma^J\gamma^I)=\eta^{IJ}1_4$ with the
constant $\eta$ fails: for a random Hermitian set the programs find residuals of order 1. Lord uses this relation later
(for example in [4.24], where he uses that the metric of the frame is constant). The relation holds exactly when
$$\tfrac12\big(\sigma^I(x)\bar\sigma^J(x)+\sigma^J(x)\bar\sigma^I(x)\big)=\eta^{IJ}1_2 ,$$
that is, when the $\sigma^I(x)$ are the matrices of a *frame* of M31 (four points $\mathbf f_I(x)$ with
$N_{\rm LL}(\mathbf f_I,\mathbf f_J)=\eta_{IJ}$, where $N_{\rm LL}(\mathbf a,\mathbf b)$ is the polarization of the norm). Such frames are, up to a
constant Lorentz matrix and up to the discrete reflections, the frames $\tilde{\mathbf g}(x)\mathbf f_I\tilde{\mathbf g}(x)^\dagger$ obtained
from the canonical frame by a field $\mathbf g(x)$; their matrices are $S_{\rm Lord}(x)\sigma_IS_{\rm Lord}(x)^\dagger$. *Derivation.* For a
$2\times2$ matrix $X$, $\bar X$ is its adjugate, so $X\bar X=\det X\,1_2$; for Hermitian $X=x^\mu\sigma_\mu$, $\det X=\eta_{\mu\nu}x^\mu x^\nu$.
The left side above is therefore the polarization of the Minkowski interval of the points with the matrices $\sigma^I$,
$\sigma^J$. This is the precise form of Lord's statement used in all that follows.

### 4.2 Derivations and their commutators [4.6], [4.7], [4.7a]

The derivative $\partial_\mu$ in the free equations appears in the combination $\gamma^\mu\partial_\mu$; Lord replaces it by
$\gamma^I(x)d_I$, where the four operators $d_I$ act on all fields, obey the product rule
$d_I(XY)=(d_IX)Y+X(d_IY)$ and annihilate constants [4.6], but need not commute:
$$[d_I,d_J]=X_{IJ}{}^K\,d_K .\qquad[4.7]$$
The Jacobi identity of commutators, $[d_I,[d_J,d_K]]+[d_J,[d_K,d_I]]+[d_K,[d_I,d_J]]=0$, then gives
$$d_{(I}X_{JK)}{}^L+X_{(JK}{}^{I'} X_{I)I'}{}^L=0 .\qquad[4.7a]$$
*Derivation.* $[d_I,X_{JK}{}^{I'}d_{I'}]=(d_IX_{JK}{}^{I'})d_{I'}+X_{JK}{}^{I'}X_{II'}{}^Ld_L$; sum the three cyclic orders. Verified (check
S4-18) with $d_I=\mathfrak e_I{}^\mu(x)\partial_\mu$ for a random frame $\mathfrak e_I{}^\mu(x)$ whose components are polynomials.

### 4.3 The Lorentz rotation with variable representation [4.8]-[4.12]

With variable $\sigma^I(x)$, the matrix $L_{\rm Lord}$ of a Lorentz rotation with a *constant* Lorentz matrix $\mathsf L$ becomes variable:
$$\textstyle\sum_J[\mathsf L]_{JI}\,L_{\rm Lord}(x)\,\sigma^J(x)\,L_{\rm Lord}(x)^\dagger=\sigma^I(x).\qquad[4.8]$$
(Lord prints the coefficient of [4.8] as $\Lambda^a{}_b$; it is read as the $\Lambda_b{}^a$ of [1.8], that is, as $[\mathsf L]_{JI}$.) The rotation is
generated by $\tfrac12\sigma^{IJ}_{\rm Lord}(x)=\tfrac14(\sigma^I(x)\bar\sigma^J(x)-\sigma^J(x)\bar\sigma^I(x))$ [4.9]. If
$\sigma^I(x)=S_{\rm Lord}(x)\sigma_IS_{\rm Lord}(x)^\dagger$, then $L_{\rm Lord}(x)=S_{\rm Lord}(x)\,L_{{\rm Lord},0}\,S_{\rm Lord}(x)^{-1}$, where the constant matrix
$L_{{\rm Lord},0}$ belongs to $\mathsf L$ by [1.8] (checks S4-3, S4-4). The
Dirac equation $\gamma^I(x)d_I\psi=m\psi$ [4.11] is *not* invariant under
$$\psi\mapsto\mathsf S(x)\psi,\qquad\gamma^I\mapsto\gamma^I,\qquad d_I\mapsto d'_I=\textstyle\sum_J[\mathsf L^{-1}]_{JI}\,d_J ,\qquad[4.12]$$
where $\mathsf S(x)={\rm diag}(L_{\rm Lord}(x),(L_{\rm Lord}(x)^\dagger)^{-1})$: $d'_I(\mathsf S\psi)$ contains the extra term
$\sum_J[\mathsf L^{-1}]_{JI}(d_J\mathsf S)\psi$ (check S4-5). (In [4.12] Lord writes $(\Lambda^{-1})^b{}_a d_b$; with $\mathsf L$ the matrix
whose entry in row $\nu$ and column $\mu$ is Lord's $\Lambda_\nu{}^\mu$, this is $d'_I=\sum_J[\mathsf L^{-1}]_{JI}d_J$. The
second line of the printed [4.12] adds in parentheses that $\gamma^a$ equals $\Lambda^a{}_bL\gamma^aL^{-1}$; the summed index
shows that $\gamma^b$ is meant between $L$ and $L^{-1}$, as in the printed [4.22].)

### 4.4 The spinor connection [4.13]-[4.16] (corrected)

Lord introduces the generalized derivative
$$D_I\psi=d_I\psi-\Gamma^{\rm Lord}_I\psi\qquad[4.13]$$
with a $4\times4$ matrix field $\Gamma^{\rm Lord}_I$, and asks how $\Gamma^{\rm Lord}_I$ must change so that $D_I\psi$ changes like
$d_I\psi$ without the extra term: $D'_I\psi'=\sum_J[\mathsf L^{-1}]_{JI}\,\mathsf S\,D_J\psi$. *Derivation.*
$d'_I(\mathsf S\psi)=\sum_J[\mathsf L^{-1}]_{JI}\big((d_J\mathsf S)\psi+\mathsf S d_J\psi\big)$, and the requirement
$d'_I(\mathsf S\psi)-\Gamma^{{\rm Lord}\,\prime}_I\mathsf S\psi=\sum_J[\mathsf L^{-1}]_{JI}\mathsf S(d_J\psi-\Gamma^{\rm Lord}_J\psi)$ for every $\psi$, where the prime marks the transformed field, gives
$$\Gamma^{{\rm Lord}\,\prime}_I=\sum_J[\mathsf L^{-1}]_{JI}\Big(\mathsf S\,\Gamma^{\rm Lord}_J\,\mathsf S^{-1}+(d_J\mathsf S)\,\mathsf S^{-1}\Big).\qquad[4.14],\ \text{corrected}$$
Lord prints $\Gamma_a\to(\Lambda^{-1})^b{}_aL\Gamma_aL^{-1}+Ld_aL^{-1}$; the summed index $b$ shows that $\Gamma_b$ is meant
between $L$ and $L^{-1}$ (an index misprint), and the law is read so here. Since $L(d_aL^{-1})=-(d_aL)L^{-1}$, the printed
inhomogeneous term has the **opposite sign**, and it carries the old derivative $d_a$ instead of $d'_a$. Both programs find
that every reading of the printed law fails and that the corrected law holds (checks S4-6, R4; residual of the corrected
law $2\times10^{-11}$ in floating point, exactly zero in exact arithmetic). The printed sign would be right for the opposite
convention $D_I=d_I+\Gamma^{\rm Lord}_I$; Lord's [4.13] has the minus sign.

Lord then takes $\Gamma^{\rm Lord}_I$ in the span of the pair matrices,
$$\Gamma^{\rm Lord}_I=\tfrac12\,g_{\rm Lord}\,a^{\rm Lord}_{IJK}\,\gamma^{JK}_{\rm Lord},\qquad[4.15]$$
with a coupling constant $g_{\rm Lord}$ and potentials $a^{\rm Lord}_{IJK}=-a^{\rm Lord}_{IKJ}$. This is consistent because
$(d_J\mathsf S)\mathsf S^{-1}$ lies in that span (check S4-7). To read the potentials off, one needs (check S4-8)
$${\rm tr}\big(\gamma_{JK,{\rm Lord}}\,\gamma^{J'K'}_{\rm Lord}\big)=-4\big(\delta_J^{J'}\delta_K^{K'}-\delta_J^{K'}\delta_K^{J'}\big),\qquad
\text{hence}\qquad a^{\rm Lord}_{IJK}=-\frac{1}{4g_{\rm Lord}}\,{\rm tr}\big(\gamma_{JK,{\rm Lord}}\,\Gamma^{\rm Lord}_I\big).$$
*Derivation of the trace.* For $J\ne K$, $\gamma_{JK,{\rm Lord}}=\gamma_J\gamma_K$; ${\rm tr}(\gamma_J\gamma_K\gamma^{J'}\gamma^{K'})=4(\eta_{JK}\eta^{J'K'}-\delta_J^{J'}\delta_K^{K'}+\delta_J^{K'}\delta_K^{J'})$
by the Clifford relation, and the first term vanishes for $J\ne K$. With [4.14] (corrected) the potentials change as
$$\begin{aligned}a^{\rm Lord}_{IJK}\mapsto{}&\sum_{I'J'K'}[\mathsf L^{-1}]_{I'I}[\mathsf L^{-1}]_{J'J}[\mathsf L^{-1}]_{K'K}\,a^{\rm Lord}_{I'J'K'}\\
&-\frac{1}{4g_{\rm Lord}}\sum_{I'}[\mathsf L^{-1}]_{I'I}\,{\rm tr}\big(\gamma_{JK,{\rm Lord}}(d_{I'}\mathsf S)\mathsf S^{-1}\big).\qquad[4.16],\ \text{corrected}\end{aligned}$$
The printed [4.16] has three defects: only two factors of the inverse Lorentz matrix for three indices (its left side
carries one index letter, its right side another), the coefficient $1/g_{\rm Lord}$ instead of $1/(4g_{\rm Lord})$, and the inhomogeneous term with the sign of the
printed [4.14] (check S4-9).

### 4.5 The connection for vectors [4.17]-[4.25] (corrected)

For a vector with frame components $v_J$ Lord defines
$$D_Iv_J=d_Iv_J-C^{\rm Lord}_{JI}{}^K v_K,\qquad D_Iv^J=d_Iv^J+C^{\rm Lord}_{KI}{}^J v^K,\qquad[4.17],[4.18]$$
and chooses $C^{\rm Lord}$ so that the Dirac matrices are constant under $D$:
$$D_I\gamma_J=d_I\gamma_J-[\Gamma^{\rm Lord}_I,\gamma_J]-C^{\rm Lord}_{JI}{}^K\gamma_K=0.\qquad[4.19]$$
This is possible (check S4-10): $d_I\gamma_J$ and $[\Gamma^{\rm Lord}_I,\gamma_J]$ are combinations of the $\gamma_K$. *Derivation of
$C^{\rm Lord}$.* From the Clifford relation, $[\gamma^{KL}_{\rm Lord},\gamma_J]=2(\delta^L_J\gamma^K-\delta^K_J\gamma^L)$; with [4.15],
$[\Gamma^{\rm Lord}_I,\gamma_J]=\tfrac12g_{\rm Lord}a^{\rm Lord}_{IKL}\cdot2(\delta^L_J\gamma^K-\delta^K_J\gamma^L)=-2g_{\rm Lord}\,a^{\rm Lord}_{IJ}{}^K\gamma_K$
(antisymmetry of $a^{\rm Lord}$ in its last two indices). Projecting [4.19] with ${\rm tr}(\gamma_K\gamma^L)=4\delta_K^L$:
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
$$\begin{aligned}D_K\epsilon^{\rm Lord}_{IJI'J'}&=-\big(C^{\rm Lord}_{IK}{}^L\epsilon^{\rm Lord}_{LJI'J'}+C^{\rm Lord}_{JK}{}^L\epsilon^{\rm Lord}_{ILI'J'}+C^{\rm Lord}_{I'K}{}^L\epsilon^{\rm Lord}_{IJLJ'}+C^{\rm Lord}_{J'K}{}^L\epsilon^{\rm Lord}_{IJI'L}\big)\\&=-C^{\rm Lord}_{LK}{}^L\epsilon^{\rm Lord}_{IJI'J'}=0,\qquad[4.25]\end{aligned}$$
because in four dimensions the sum in the first line equals the symbol itself times the trace $C^{\rm Lord}_{LK}{}^L$ of the
connection coefficients over their first and last index, and $C^{\rm Lord}_{LK}{}^L=0$ by [4.24]. Lord prints the first line with plus signs (a sign slip that does not change the result; check
S4-14).

### 4.6 The tensor form of the equations [4.26]-[4.29]

Since $D_I$ annihilates $\gamma_J$, $\gamma^5_{\rm Lord}$, $C_{\rm LL}$, $\eta_{IJ}$ and $\epsilon^{\rm Lord}_{IJKL}$ (checks S4-10, S4-14, S4-32), the
translation of Section 2 between the BW spinor $\psi_{a_1a_2a_3a_4}$ and the tensor $A^{\rm Lord}_{IJKL}$ commutes with $D_I$; so the generalized
BW equation $\gamma^{I}{}_{a_1}{}^bD_I\psi_{ba_2a_3a_4}=0$ [4.26] is equivalent to $D^IA^{\rm Lord}_{IJKL}=0$ [4.27], or $D_{(I}A^{\rm Lord}_{JK)LI'}=0$ [4.28], and
the spin-1 analogue is $D_{(I}f^{\rm Lord}_{JK)}=0$ [4.29]. The flat-space equivalence of Section 2 itself was not re-derived by the
programs of gq (Section 7).

### 4.7 Gauge invariance under the local changes of representation [4.30]-[4.32] (corrected)

With $\psi\mapsto\mathsf S_{\rm LL}(\mathbf g)\psi$, $\gamma^I\mapsto\mathsf S_{\rm LL}(\mathbf g)\gamma^I\mathsf S_{\rm LL}(\mathbf g)^{-1}$, $\gamma^5_{\rm Lord}\mapsto\gamma^5_{\rm Lord}$ and
$d_I\mapsto d_I$ [4.30], the derivation of Section 4.4 (without $\mathsf L$) gives
$$\Gamma^{\rm Lord}_I\mapsto\mathsf S_{\rm LL}(\mathbf g)\,\Gamma^{\rm Lord}_I\,\mathsf S_{\rm LL}(\mathbf g)^{-1}+\big(d_I\mathsf S_{\rm LL}(\mathbf g)\big)\mathsf S_{\rm LL}(\mathbf g)^{-1},\qquad[4.31],\ \text{corrected}$$
$$a^{\rm Lord}_{IJK}\mapsto a^{\rm Lord}_{IJK}-\frac{1}{4g_{\rm Lord}}{\rm tr}\big(\gamma'_{JK,{\rm Lord}}\,(d_I\mathsf S_{\rm LL}(\mathbf g))\mathsf S_{\rm LL}(\mathbf g)^{-1}\big),\qquad[4.32],\ \text{corrected}$$
where $\gamma'_{JK,{\rm Lord}}$ is formed from the transformed matrices. The printed laws have the sign of the printed [4.14] and the coefficient
$1/g_{\rm Lord}$ (checks S4-15, S4-16, R5, R7; the Rust program fits the coefficient as $-0.1923076923=-1/(4g_{\rm Lord})$ for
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
(check S4-22). (The first term of [4.37] is printed as $d_ah_a{}^\rho$; the left side, $D_ah_b{}^\rho$, shows that
$d_ah_b{}^\rho$ is meant.) For a vector
$$D_Iv^\rho=d_Iv^\rho+\Gamma^\rho{}_{\mu I}v^\mu .\qquad[4.38],\ \text{corrected}$$
The printed [4.38] has the free index $\mu$ on the left and $\rho$ on the right (a misprint; check S4-23). The Greek operators
$d_\mu=\mathfrak e^I{}_\mu d_I$ obey $[d_\mu,d_\nu]=Y_{\mu\nu}{}^\rho d_\rho$ with
$$Y_{\mu\nu}{}^\rho=X_{\mu\nu}{}^\rho+\big(d_\mu\mathfrak e^I{}_\nu-d_\nu\mathfrak e^I{}_\mu\big)\mathfrak e_I{}^\rho,\qquad X_{\mu\nu}{}^\rho=\mathfrak e^I{}_\mu\mathfrak e^J{}_\nu X_{IJ}{}^K\mathfrak e_K{}^\rho\qquad[4.39]$$
(check S4-20). Under $\mathfrak e_I{}^\mu\mapsto G^{\rm Lord}{}^\mu{}_\nu\mathfrak e_I{}^\nu$ [4.40], writing $G$ for $G^{\rm Lord}$, one finds the exact identity
$$Y'_{\mu\nu}{}^\rho=[G^{-1}]^{\mu'}{}_\mu[G^{-1}]^{\nu'}{}_\nu G^\rho{}_\kappa Y_{\mu'\nu'}{}^\kappa-[G^{-1}]^{\mu'}{}_\mu[G^{-1}]^{\nu'}{}_\nu\big(d_{\mu'}G^\rho{}_{\nu'}-d_{\nu'}G^\rho{}_{\mu'}\big),$$
so $Y$ is a tensor exactly when $d_\rho G^\mu{}_\nu-d_\nu G^\mu{}_\rho=0$ [4.41] (check S4-21). If then $Y=0$, the $d_\mu$ commute,
they are coordinate derivatives $\partial_\mu$, $G^\mu{}_\nu=\partial_\nu x'^\mu$ is the Jacobian of a change of coordinates from $x^\mu$ to $x'^\mu$, and
$$\Gamma^\rho{}_{\mu\nu}\mapsto[G^{-1}]^{\nu'}{}_\nu\Big([G^{-1}]^{\mu'}{}_\mu\Gamma^\kappa{}_{\mu'\nu'}G^\rho{}_\kappa+G^\rho{}_{\mu'}\,\partial_{\nu'}[G^{-1}]^{\mu'}{}_\mu\Big),\qquad[4.42]$$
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
$$\partial_\nu\Gamma^{\rm Lord}_\mu-\partial_\mu\Gamma^{\rm Lord}_\nu+[\Gamma^{\rm Lord}_\mu,\Gamma^{\rm Lord}_\nu]=\tfrac14\,R^{\rm Lord}_{\mu\nu\rho\kappa}\,\gamma^{\rho\kappa}_{\rm Lord},\qquad
R^{\rm Lord}_{\mu\nu\rho\kappa}=R^{\rm Lord}{}^\lambda{}_{\rho\mu\nu}g_{\lambda\kappa}.\qquad[4.48],\ \text{corrected}$$
Lord prints the coefficient $\tfrac12$. Both programs find the coefficient $\tfrac14$ (check S4-31: the exact solution for the
coefficient is $1/4$; check R17: $0.2500000000$, relative residual $2.5\times10^{-12}$). With Lord's printed $C^{\rm Lord}$ no coefficient
makes the relation hold (the best fit is about $0.49$ with a relative residual of 7 per cent), which may be how the value
$\tfrac12$ arose. The coefficient $\tfrac14$ is the standard one: on Dirac spinors the generators of the Lorentz group are
$\tfrac14\gamma^{\rho\kappa}_{\rm Lord}$, as the first-order form $L_{\rm Lord}=1_2+\tfrac14\varpi_{\mu\nu}\sigma^{\mu\nu}_{\rm Lord}$ of Section 2.3 shows.

The Jacobi identity of the $D_\mu$ [4.49] gives two identities (cyclic sums over $\lambda,\mu,\nu$; the indices are written in
Lord's order, $R^{\rm Lord}_{\mu\nu\rho}{}^\kappa=R^{\rm Lord}{}^\kappa{}_{\rho\mu\nu}$ and $\mathcal T_{\mu\nu}{}^\rho=\mathcal T^\rho{}_{\mu\nu}$):
$$D_{(\lambda}R^{\rm Lord}_{\mu\nu)\rho}{}^\kappa=-\mathcal T_{(\lambda\mu}{}^{\mu'}R^{\rm Lord}_{\nu)\mu'\rho}{}^\kappa,\qquad[4.50]$$
$$R^{\rm Lord}_{(\lambda\mu\nu)}{}^\kappa=+D_{(\lambda}\mathcal T_{\mu\nu)}{}^\kappa+\mathcal T_{(\lambda\mu}{}^{\mu'}\mathcal T_{\nu)\mu'}{}^\kappa.\qquad[4.51],\ \text{corrected}$$
[4.50] holds as printed (checks S4-29, R13). [4.51] holds with the **opposite sign** of the whole right side (checks S4-30,
R14: relative residual of the printed sign 2.00, of the corrected sign $9\times10^{-15}$). In the absence of torsion both
reduce to the familiar Bianchi identities.

## 5. Lord's Section 5 in brief: Einstein's theory

Lord fixes a particular gauge in which the $\gamma_I$ are constant, so that $d_I\gamma_J=0$ and, by [4.20],
$C^{\rm Lord}_{JIK}$ is proportional to $g_{\rm Lord}a^{\rm Lord}_{IJK}$ [5.2] (with the corrected [4.20] the factor is $2g_{\rm Lord}$, not
$g_{\rm Lord}$). He accompanies a change of the coupling constant by a change of the frame,
$\mathfrak e_I{}^\rho=\delta_I^\rho+g_{\rm Lord}a^{\rm Lord}_I{}^\rho$ [5.3], and lets $g_{\rm Lord}\to0$: the space-time becomes flat, the frame
becomes the coordinate basis, the $\gamma$'s become constant, and $D\to\partial$ [5.1]-[5.7]. The metric is
$g_{\mu\nu}=\eta_{\mu\nu}+g_{\rm Lord}A^{\rm Lord}_{\mu\nu}$ [5.6], where $A^{\rm Lord}_{\mu\nu}$ stays finite in the limit and becomes the symmetric potential of the
free spin-2 field of Section 3. The curvature divided by the coupling, $A^{\rm Lord}_{\mu\nu\rho\kappa}=(2/g_{\rm Lord})R^{\rm Lord}_{\mu\nu\rho\kappa}$ [5.13], has a
finite limit and becomes the spin-2 field tensor of Section 2. Its tracelessness, which the BW spin-2 equation imposes,
becomes Einstein's equations in empty space, the vanishing of the Ricci tensor [5.17], and Lord remarks that they follow from the chirality
condition [5.18], the analogue of the condition that makes neutrinos left-handed. With a source, the traceless part of
the curvature is the Weyl tensor $C^{\rm Weyl}_{\mu\nu\rho\kappa}$ [5.29], and the trace part gives an equation of the form
(Ricci tensor) $-\tfrac12g_{\mu\nu}\,$(scalar curvature) $=-g_{\rm Lord}^2(j^{\rm Lord}_{\mu\nu}-g_{\mu\nu}j^{\rm Lord})$ [5.24], with the curvature in Lord's convention, which is
Einstein's equation when $j^{\rm Lord}_{\mu\nu}-g_{\mu\nu}j^{\rm Lord}$ is identified
with a multiple of the energy-momentum tensor of matter [5.25]. All of this requires zero torsion; Lord stresses that
the vanishing of the torsion is essential to his formulation [5.8]-[5.11].

**What gq takes from Section 5.** The *logic* (gravity as the gauge field of the local ${\rm SL}(2,\mathbb C)$, the frame as an
auxiliary field, Einstein's equations from the gauge construction). The *normalizations* of Section 5 inherit the
factor-2 problems of [4.20] and [4.48]; PROJECT gq did not check Section 5 by program and does not use its numerical
factors. The coupling of the dark spinor to gravity in gq is therefore not taken from Lord's Section 5; it has to be
built from the tetrad and the spin connection, with the corrected relations of Section 4 of this document.

## 6. Comparison with the Lagrangian gauge theories

Lord's Lorentz group in [4.8] has constant parameters (the matrix $\mathsf L$ is constant) but variable generators; this
is "not really a Yang-Mills group", as he says. In the theories of Utiyama (1956) and Kibble (1961) the Lorentz group is
made local in the usual way, with parameters that depend on the point, and a Lagrangian is given for the auxiliary fields.
Sciama (1962) takes the rotations of the vierbein as the gauge group and varies the action $\int|\mathfrak e|R$ with respect to
the frame and the spin connection independently; the equation for the spin connection then ties the torsion to the
spin density of matter: matter with spin produces torsion (this is the Einstein-Cartan theory). Lord avoids a Lagrangian,
uses the BW equations instead, and needs zero torsion. For PROJECT gq this is the central difference: the dark spinor has
spin, and in a Lagrangian gauge theory of the Poincare group its spin density is a source of torsion. Lord's
formulation, which has no Lagrangian and assumes zero torsion, cannot say whether that torsion is present or what it
does; this document does not treat that question.

## 7. Results of the programs

Two independent programs checked Lord's Sections 1 and 4: (A) Wolfram Language, exact rational arithmetic
(`check_lord_part1.wls`, 29 checks; `check_lord_part2.wls`, 15 checks); (B) Rust, floating point, standard library only
(`lord_check`, 17 checks). All are printed in Appendix A with their outputs. Every quantity that the definitions leave free is drawn at random with a
fixed seed. Every verdict of (B) agrees with the corresponding verdict of (A). In the table the statements are named in the letters of Lord's paper, because the verdicts are verdicts on the equations as they are printed there; the table of Section 1 gives the name of each letter in PROJECT gq.

| Lord's equation | statement, in the letters of Lord's paper | verdict | checks |
|:--|:--|:--|:--|
| [1.2]-[1.17], [1.22], [1.23] | Section 1 identities | hold as printed | S1-1 to S1-12, R2, R3 |
| [4.2] text | the local $\sigma^a$ may be any four linearly independent Hermitian matrices | needs the restriction of Section 4.1 | S4-2, R1 |
| [4.2]-[4.5] | change of representation of $\sigma,\bar\sigma,\gamma$ | holds | S4-1 |
| [4.7a] | Jacobi identity | holds | S4-18 |
| [4.8], [4.9] | variable $L(x)$ and its generators | hold | S4-3, S4-4 |
| [4.11], [4.12] | non-invariance of the free equation | holds | S4-5 |
| [4.11], [4.12] parenthesis | $\gamma^a=\Lambda^a{}_bL\gamma^aL^{-1}$ | index misprint ($\gamma^b$ is meant, as in [4.22]) | read from the page |
| [4.14] | law of $\Gamma_a$ under Lorentz rotations | **fails; corrected** (sign, $d'$); also an index misprint ($\Gamma_b$ is meant on the right) | S4-6, R4 |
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
| [4.37] | definition of $\Gamma_{\mu\nu}{}^\rho$ | holds (index misprint in the first term: $d_ah_b{}^\rho$ is meant) | S4-22 |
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

**The two groups.** (A) Lord's group: the unimodular $2\times2$ matrices $S_{\rm Lord}(x)$, acting by $\sigma^I\mapsto S_{\rm Lord}\sigma^IS_{\rm Lord}^\dagger$ on the
local Pauli matrices and by ${\rm diag}(S_{\rm Lord},(S_{\rm Lord}^\dagger)^{-1})$ on Dirac spinors, made local. (B) The group of PROJECT gq: the
unit bi-quaternions $\mathbf g(x)$, the Lorentz part of the Lorentz super-loop $\mathbb L_{\rm LL}$ (the bi-octonions of norm 1;
a bi-octonion is a pair $\mathbf a+\mathbf b\mathbf e_4$ of bi-quaternions $\mathbf a$, $\mathbf b$, and its *spinor charges* are the elements
$\mathbf b\mathbf e_4$), acting on the points of M31 by $\mathbf x\mapsto\mathbf g\mathbf x\mathbf g^\dagger$, on frames by
$\mathbf f\mapsto\tilde{\mathbf g}\mathbf f\tilde{\mathbf g}^\dagger$, on Dirac spinors by $\mathsf S_{\rm LL}(\mathbf g)$, and on the spinor charges by the
automorphism $\mathbf b\mathbf e_4\mapsto(\mathbf b\bar{\mathbf g})\mathbf e_4$ of the bi-octonions.

**The map.** $\mathbf g\mapsto S_{\rm Lord}=M_{\rm LL}(\tilde{\mathbf g})$.

**Statements and proofs.** Each statement below was verified in exact arithmetic (checks D0 to D7) by the
program `check_lord_dictionary.wls`, printed in Appendix A.4 with its output.

1. *(D1) The map is an isomorphism of groups onto ${\rm SL}(2,\mathbb C)$.* $M_{\rm LL}$ is multiplicative and one-to-one from the unit
   bi-quaternions onto ${\rm SL}(2,\mathbb C)$; complex conjugation $\mathbf g\mapsto\tilde{\mathbf g}$ is multiplicative (it conjugates the
   coefficients and keeps the products of the units, which are real) and is its own inverse. The composition is therefore an
   isomorphism.
2. *(D2) The spinor actions agree:* ${\rm diag}(S_{\rm Lord},(S_{\rm Lord}^\dagger)^{-1})=\mathsf S_{\rm LL}(\mathbf g)$, because
   $(M_{\rm LL}(\tilde{\mathbf g})^\dagger)^{-1}=M_{\rm LL}(\mathbf g)$.
3. *(D3) The actions on the Pauli matrices agree:* $S_{\rm Lord}\sigma^\mu S_{\rm Lord}^\dagger=M_{\rm LL}(\tilde{\mathbf g}\mathbf f_\mu\tilde{\mathbf g}^\dagger)$, since
   $M_{\rm LL}(\mathbf f_\mu)=\sigma_\mu$ and $M_{\rm LL}(\mathbf b^\dagger)=M_{\rm LL}(\mathbf b)^\dagger$. Lord's change of representation is the
   turning of the canonical frame of M31 by $\tilde{\mathbf g}$; a *local* change of representation is a field of frames
   $\mathbf f_I(x)=\tilde{\mathbf g}(x)\mathbf f_I\tilde{\mathbf g}(x)^\dagger$, that is, a local Lorentz rotation of a frame.
4. *(D4) The partners:* $\bar\sigma^\mu$ is the matrix of the conjugate point $\bar{\mathbf f}_\mu$, and changes by
   $(S_{\rm Lord}^\dagger)^{-1}\bar\sigma^\mu S_{\rm Lord}^{-1}=M_{\rm LL}(\mathbf g)\bar\sigma^\mu M_{\rm LL}(\mathbf g)^\dagger$.
5. *(D5) The Dirac matrices* of Lord are those of gq; his fifth matrix is $\gamma^5_{\rm Lord}=-\gamma^{\rm ch}_{\rm LL}$.
6. *(D6) The Lorentz matrices:* for $L_{\rm Lord}=M_{\rm LL}(\tilde{\mathbf h})$, the coefficient of [1.8] that Lord writes $\Lambda_\nu{}^\mu$ equals $[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}$.
7. *(D7) The spinor charges of the super-loop:* under the automorphism with $(\mathbf g,\mathbf v=\mathbf e_0)$, a spinor charge
   $\mathbf b\mathbf e_4$ goes to $(\mathbf b\bar{\mathbf g})\mathbf e_4$, and its Weyl isodoublet $\psi'_{\rm LL}(\mathbf b)=\mathsf E_{\rm LL}^{-1}M_{\rm LL}(\mathbf b)^{\mathsf T}$
   goes to $M_{\rm LL}(\mathbf g)\psi'_{\rm LL}(\mathbf b)$: each column is a right-handed spinor, transformed by the lower block of
   $\mathsf S_{\rm LL}(\mathbf g)$, which is Lord's $(S_{\rm Lord}^\dagger)^{-1}$. *Proof:* $M_{\rm LL}(\mathbf b\bar{\mathbf g})^{\mathsf T}=M_{\rm LL}(\bar{\mathbf g})^{\mathsf T}M_{\rm LL}(\mathbf b)^{\mathsf T}$,
   and $\mathsf E_{\rm LL}^{-1}Y^{\mathsf T}\mathsf E_{\rm LL}=Y^{-1}$ for every $2\times2$ matrix $Y$ of determinant 1, applied to
   $Y=M_{\rm LL}(\bar{\mathbf g})=M_{\rm LL}(\mathbf g)^{-1}$.

**Conclusion.** Lord's group of the local changes of representation of the Pauli algebra is, element by element and in
all its actions, the group of the local unit bi-quaternions of PROJECT gq, the ${\rm SL}(2,\mathbb C)$ contained in the Lorentz
super-loop. Its gauge field is the spin connection; Lord's reference vectors are the frame field of gq.

## 9. What must be remembered (the record of this study)

1. Conventions: Lord's metric and Dirac matrices are those of gq; $\gamma^5_{\rm Lord}=-\gamma^{\rm ch}_{\rm LL}$;
   $\epsilon^{\rm Lord}_{0123}=+1$ against gq's $\varepsilon_{\rm LC}^{0123}=+1$; Lord's affine connection has the derivative as its second lower
   index; Lord's curvature has the opposite sign to the Misner-Thorne-Wheeler convention.
2. Dictionary: $S_{\rm Lord}=M_{\rm LL}(\tilde{\mathbf g})$ and ${\rm diag}(S_{\rm Lord},(S_{\rm Lord}^\dagger)^{-1})=\mathsf S_{\rm LL}(\mathbf g)$; the coefficient that Lord
   writes $\Lambda_\nu{}^\mu$ is $[\mathsf L_{\rm LL}(\mathbf h)]_{\mu\nu}$ for $L_{\rm Lord}=M_{\rm LL}(\tilde{\mathbf h})$; a change of representation is the turning of frames
   by $\tilde{\mathbf g}$.
3. Corrected equations: [4.14] and [4.31] (sign of the inhomogeneous term; transformed derivative); [4.16] and [4.32]
   (coefficient $1/(4g_{\rm Lord})$; three factors $\mathsf L^{-1}$); [4.20] ($C^{\rm Lord}=2g_{\rm Lord}a^{\rm Lord}+\tfrac14{\rm tr}$); [4.23]; [4.38] (index); [4.48]
   (coefficient $\tfrac14$); [4.51] (sign). Restriction on the local Pauli matrices $\sigma^I(x)$: they must be the matrices of a frame. Slips that
   change nothing (in Lord's letters): the parenthesis of [4.12] and the right side of [4.14] ($\gamma^b$, $\Gamma_b$ are meant), the signs of
   the first line of [4.25], the first term of [4.37] ($d_ah_b{}^\rho$ is meant).
4. Lord's theory needs zero torsion; a Lagrangian gauge theory of the Poincare group with spinning matter (Sciama, Kibble)
   has torsion sourced by spin.

## 10. How the results of this document were obtained

| item | value |
|:--|:--|
| the source | Lord's paper, a PDF file in the project folder with the SHA-256 fingerprint given below (it is copyrighted and is not in the repository); its Sections 1, 3, 4 and 5 were read from images of the pages, rendered at 150 and 160 dots per inch, because the file is a scan |
| programs | four programs, printed in full in Appendix A: `check_lord_part1.wls` (Wolfram Language, 29 exact checks), `check_lord_part2.wls` (Wolfram Language, 15 exact checks), `lord_check` (Rust, 17 checks in floating point), `check_lord_dictionary.wls` (Wolfram Language, 8 exact checks) |
| the verdicts of Sections 4, 7 and 8 | the outputs printed in Appendix A.2 to A.5 |
| independence | the checks were designed and written for PROJECT gq from Lord's definitions; no earlier check of the paper was copied |
| an incident | the first version of `check_lord_part2.wls` computed with symbolic functions of the coordinates and had not finished after 360 seconds; it was stopped, as the rules of the project require, and the incident was recorded in a provenance note of its own. The program was rewritten with exact arithmetic on polynomials truncated at a fixed degree and now finishes in about 18 seconds |
| an error of the checker, corrected | the first version of check S4-21 tested the tensor law of $Y$ with a matrix $G$ that does not satisfy the condition [4.41] when the operators $d_\rho$ do not commute; the check was replaced by the exact identity printed in Section 4.8 |
| a deviation from a rule of the project, corrected | until 5 December 2026 the three Wolfram programs were executed on the kernel of a second Wolfram installation of the computer and not, as the project requires, on the kernel of the application Wolfram of the folder `/Applications`; each program now refuses any other kernel; all three were executed again on the required kernel and printed the same verdicts |
| not done | Lord's Sections 2, 3 and 5 were not checked by program; Section 4.6 relies on the flat-space equivalence of Lord's Section 2, which was not re-derived |
| a second reading of the scan | on 5 December 2026 every equation of Lord's Section 4 that the document reports as failing was read again from images of the pages at 200 dots per inch, and [4.14] and [4.37] at 400 dots per inch. Every transcription was confirmed, with one exception: version 1 had written the right side of the printed [4.14] with $\Gamma_b$, which is what is meant, where the page has $\Gamma_a$. The second reading also found the index misprints in the parenthesis of [4.12] and in the first term of [4.37] |
| version 2 of this document | removes every mention of other documents of the project; prints the programs and their outputs in Appendix A; records the three index misprints found in the second reading; quotes one phrase of the paper instead of four. No corrected equation and no verdict of a program was changed |
| version 3 of this document (5 December 2026) | letters, so that no letter stands for two things in the project (its rule 8). A program listed every letter of the mathematics of this document with its decorations, and the list was read. Changed: Lord's two $2\times2$ matrices are $S_{\rm Lord}$ and $L_{\rm Lord}$ (they were $S$ and $L$); the coefficients of his Lorentz transformation are written as entries of the Lorentz matrix $\mathsf L$ (they were written with the letter $\Lambda$, which is the cosmological constant in the project); the two halves of a Dirac spinor are $\psi_{\rm L}$, $\psi_{\rm R}$ (they were $\phi$, $\chi$); his fifth matrix, his Levi-Civita symbol, his field tensors and his sources carry the label Lord; the coordinate indices are $\mu,\nu,\rho,\kappa,\lambda$ and the frame indices $I,J,K,L$ only, with primes where more are needed (the indices $\alpha,\beta,\sigma$ and $P,Q$ are gone); the Dirac indices are $a_1,a_2,\dots$ and $b$; a second unit bi-quaternion is $\mathbf h$ (it was $\mathbf k$), a general matrix is $X$ (it was a calligraphic S), new coordinates are $x'^\mu$ (they were $y^\mu$), a random frame is $\mathfrak e_I{}^\mu$ (it was $k_I{}^\mu$); the entries of a matrix, a fitted coefficient, the spin and a generic tensor no longer have letters. Formulas that are printed in Lord's paper are still quoted in his letters where a misprint is reported; Section 1 now says so. No corrected equation, no verdict and no number changed |
| written by | the assistant of PROJECT gq (an artificial-intelligence model), for Patrick Lee Nash, Ph.D.; 5 December 2026 |

The SHA-256 fingerprint of the PDF file of Lord's paper that was read:

```
c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275
```

**References** (for credit). E. A. Lord, Proc. Camb. Phil. Soc. 69, 423 (1971). V. Bargmann and E. P. Wigner, Proc. Nat.
Acad. Sci. USA 34, 211 (1948). R. Utiyama, Phys. Rev. 101, 1597 (1956). T. W. B. Kibble, J. Math. Phys. 2, 212 (1961).
D. W. Sciama, in *Recent Developments in General Relativity* (Pergamon, 1962), p. 415. C. W. Misner, K. S. Thorne and
J. A. Wheeler, *Gravitation* (Freeman, 1973). Of these works only Lord's paper was read during this work; what Section 6
says about the others is written from the assistant's knowledge of the literature.

## Appendix A. The programs of this document: complete source code, how to run them, and their complete output

Every verdict quoted in this document was produced by one of the four programs printed here. Each subsection gives the
purpose of the program, its complete source code, and the record and the complete output of its last execution on the
computer of the project. In a listing the numbers at the left are line numbers and are not part of the program; a line
that is too long for the page is continued on the next line.

### A.1 Tools, and how to compile and run

The programs were executed with these tools:

<!-- GQ:TOOLS -->
```
operating system
    version  macOS 27.2.1, Darwin 27.2.0, arm64
    path     -
WolframScript
    version  WolframScript 1.14.0 for Mac OS X ARM (64-bit)
    path     /Applications/WolframScript.app/Contents/MacOS/wolframscript
Wolfram kernel
    version  15.0.1 for Mac OS X ARM (64-bit) (July 2, 2026)
    path     /Applications/Wolfram.app/Contents/MacOS/WolframKernel
Rust compiler
    version  rustc 1.100.1 (20ddd0171 2026-11-25)
    path     /Users/nsh/.cargo/bin/rustc
Cargo
    version  cargo 1.100.1 (3acc79c0c 2026-11-05)
    path     /Users/nsh/.cargo/bin/cargo
Python
    version  Python 3.15.2
    path     /opt/homebrew/bin/python3
pdfTeX
    version  pdfTeX 3.141592653-2.6-1.40.29 (TeX Live 2026)
    path     /Library/TeX/texbin/pdflatex
latexmk
    version  Latexmk, John Collins, 9 March 2026. Version 4.88
    path     /Library/TeX/texbin/latexmk
timeout
    version  timeout (GNU coreutils) 9.12
    path     /opt/homebrew/opt/coreutils/libexec/gnubin/timeout
```
<!-- GQ:END -->

The commands, given from the top folder of the repository of the project (the folder that contains the folder `code`):

```
code/scripts/wolfram_run.sh code/wolfram/check_lord_part1.wls
code/scripts/wolfram_run.sh code/wolfram/check_lord_part2.wls
(cd code/rust/lord_check && cargo run --release)
code/scripts/wolfram_run.sh code/wolfram/check_lord_dictionary.wls
```

The Rust program needs only the Rust standard library; `cargo run --release` compiles it and runs it. The three Wolfram
programs must be started with the script `wolfram_run.sh`, printed next. As the project requires, it uses the two
applications WolframScript and Wolfram of the folder `/Applications` (the program `wolframscript` of the first, the kernel
of the second), and it stops a program that runs longer than 360 seconds. Each Wolfram program checks the kernel itself
and refuses to run on any other.

<!-- GQ:FILE code/scripts/wolfram_run.sh -->
File `code/scripts/wolfram_run.sh`:

```
lines    31
bytes    1832
sha256   19135d1cdde239282877d98cf596ca225b59bc05ffade2e5c3cb52602296d948
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# wolfram_run.sh -- PROJECT gq: run a Wolfram Language program with exactly the
# applications that rule 0 of the project prescribes:
#     /Applications/WolframScript.app   (the program wolframscript)
#     /Applications/Wolfram.app         (the Wolfram kernel)
# and with the time limit of the same rule: the stop signal after 360 seconds
# and the kill signal 10 seconds later (a kernel can ignore the stop signal).
#
# WHY THIS SCRIPT EXISTS.  The program wolframscript, called without the name
# of a kernel, chooses a kernel by itself (its help text: "the most recent
# version of the Wolfram Language found on the local system").  On the project
# computer that choice does not fall on /Applications/Wolfram.app but on another
# copy, which the owner of the computer has declared off limits: it must never
# be started, read or listed.  So the bare command "wolframscript" must NEVER be
# used in this project.  This script names both applications by their full
# paths: the option -local with the path of the kernel selects the kernel of
# /Applications/Wolfram.app.  Every Wolfram program of the project also checks
# $InstallationDirectory and stops if it is not "/Applications/Wolfram.app/Contents".
#
# USE (from any folder):   code/scripts/wolfram_run.sh code/wolfram/NAME.wls
# -----------------------------------------------------------------------------
set -euo pipefail
WS="/Applications/WolframScript.app/Contents/MacOS/wolframscript"
WK="/Applications/Wolfram.app/Contents/MacOS/WolframKernel"
if [ ! -x "$WS" ] || [ ! -x "$WK" ]; then
  echo "wolfram_run: $WS or $WK is missing; rule 0 of PROJECT gq cannot be met" >&2
  exit 4
fi
cd "$(dirname "$0")/../.."
exec timeout -k 10 360 "$WS" -local "$WK" -file "$1"
~~~~
<!-- GQ:END -->

### A.2 Lord's Section 1 and the algebraic part of Section 4: the Wolfram program `check_lord_part1.wls`

Exact arithmetic with matrices whose entries are rational numbers or polynomials. The checks are named S1-1 to S1-12
(Lord's Section 1) and S4-1 to S4-17 (Lord's equations [4.1] to [4.32]).

<!-- GQ:FILE code/wolfram/check_lord_part1.wls -->
File `code/wolfram/check_lord_part1.wls`:

```
lines    366
bytes    27199
sha256   a3ecdafe5a184b5b5fb47dd014ebfacf5c376339102fdabb494bf83176b4d219
```

~~~~
(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_lord_part1.wls  --  PROJECT gq, item [7](ii)

   Checks of E. A. Lord, "General relativity from gauge invariance",
   Proc. Camb. Phil. Soc. 69, 423 (1971): the definitions of his Section 1
   that Section 4 uses, and the equations of Section 4 that involve only
   first derivatives at one point, namely (4.2)-(4.5), (4.8)-(4.16),
   (4.19)-(4.25), (4.30)-(4.32).  (The equations with second derivatives,
   (4.7a), (4.36)-(4.51), are checked in check_lord_part2.wls.)

   METHOD.  Every check is made in EXACT arithmetic (rational and complex
   rational numbers): no rounding enters.  A first derivative at a point,
   d_a F, is a matrix that is independent of F itself; a field is therefore
   represented at the point by its value and by the four matrices d_a F,
   chosen at random (with a fixed seed, so that the run is reproducible)
   inside the set that Lord's definitions allow.  Each check is run on
   NTRIALS independent random draws.

   LORD'S CONVENTIONS, used here exactly as printed (his symbol -> name in
   this program):
     eta = diag(1,-1,-1,-1)                         (1.1)        eta
     sigma^mu = (1, Pauli), upper index              (1.1)        sStd
     sigmabar^mu = -epsilon sigma^mu^T epsilon       (1.2)        sbar[]
     epsilon = {{0,1},{-1,0}}                        (1.22),(4.3) eps
     gamma^mu = {{0,sigma^mu},{sigmabar^mu,0}}       (1.9)        gamU[]
     gamma^5 = diag(1,1,-1,-1)                       (1.9)        g5
     C = diag(epsilon, -epsilon)                     (1.14)       Cc
     gamma^{mu nu} = (gamma^mu gamma^nu - gamma^nu gamma^mu)/2   (1.15)
     sigma^{mu nu} = (sigma^mu sigmabar^nu - sigma^nu sigmabar^mu)/2 (1.4)
     e_{mu nu rho sigma} totally skew, e_{0123} = +1 (lower)      (1.6)
     L (2x2, unimodular), L4 = diag(L, (L^dagger)^-1)             (1.16),(4.10)
     S (2x2, unimodular), S4 = diag(S, (S^dagger)^-1)             (1.21),(4.1)
     D_a psi = d_a psi - Gamma_a psi                              (4.13)
     Gamma_a = (1/2) g a_{abc} gamma^{bc}                         (4.15)
   Indices of arrays run 1..4 for Lord's 0..3.

   NAMES IN PROJECT gq (MASTER provenance, Section 5.1): Lord's g is
   g_Lord; his C_{ba}^e is C^Lord; his Gamma_a is Gamma^Lord_I; his a_{abc}
   is a^Lord_{IJK}; his Lambda is a Lorentz matrix (gq: L_LL(g)).

   OUTPUT: one line per check on standard output and the table
   reports/lord/checks_part1_wolfram.tsv
   columns: id, Lord equation, what is checked, verdict, detail

   RUN (from the top folder of the repository):
       code/scripts/wolfram_run.sh code/wolfram/check_lord_part1.wls   (from the top folder of the repository)
   =========================================================================== *)

SeedRandom[20261204];
NTRIALS = 3;
results = {};
record[id_, eq_, what_, verdict_, detail_] := (
   AppendTo[results, {id, eq, what, verdict, detail}];
   Print[StringPadRight[id, 6], StringPadRight[eq, 14], StringPadRight[verdict, 44], what]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};
allTrials[f_] := AllTrue[Table[f[], {NTRIALS}], TrueQ];

(* ---------- exact random numbers and matrices ---------- *)
rq[] := RandomInteger[{-5, 5}]/RandomInteger[{1, 4}];
rc[] := rq[] + I rq[];
nonzero[f_] := Module[{v = f[]}, While[v === 0, v = f[]]; v];
randSL2[] := Module[{a = nonzero[rc], b = rc[], c = rc[]}, {{a, b}, {c, (1 + b c)/a}}];
randsl2[] := Module[{p = rc[], q = rc[], r = rc[]}, {{p, q}, {r, -p}}];
randHerm2[] := Module[{a = rq[], d = rq[], b = rc[]}, {{a, b}, {Conjugate[b], d}}];
dag[m_] := ConjugateTranspose[m];
blk[a_, b_] := ArrayFlatten[{{a, 0}, {0, b}}];
four[L_] := blk[L, Inverse[dag[L]]];                     (* L4 of (1.16), S4 of (4.1) *)
dfour[L4_] := Module[{Z = randsl2[]}, L4 . blk[Z, -dag[Z]]];   (* a derivative d L4 allowed by L4 = diag(L,(L^dag)^-1) *)

(* ---------- Lord's conventions ---------- *)
eta = DiagonalMatrix[{1, -1, -1, -1}];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4];
sStd = {id2, PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};     (* sigma^mu, upper *)
eps = {{0, 1}, {-1, 0}};
sbar[m_] := -eps . Transpose[m] . eps;                              (* (1.2), (4.3) *)
gamU[sig_] := Table[ArrayFlatten[{{0, sig[[a]]}, {sbar[sig[[a]]], 0}}], {a, 4}];  (* (1.9), (4.5) *)
lowerV[list_] := Table[Sum[eta[[a, b]] list[[b]], {b, 4}], {a, 4}];
g5 = DiagonalMatrix[{1, 1, -1, -1}];
Cc = blk[eps, -eps];
pairG[gU_] := Table[(gU[[a]] . gU[[b]] - gU[[b]] . gU[[a]])/2, {a, 4}, {b, 4}];   (* gamma^{ab} *)
pairS[sU_] := Table[(sU[[a]] . sbar[sU[[b]]] - sU[[b]] . sbar[sU[[a]]])/2, {a, 4}, {b, 4}]; (* (1.4) *)
eL = LeviCivitaTensor[4];          (* e_{mu nu rho sigma}, lower indices, e_{0123} = +1 as Lord (1.6) *)
lowerT2[t_] := Table[Sum[eta[[a, c]] eta[[b, d]] t[[c, d]], {c, 4}, {d, 4}], {a, 4}, {b, 4}];
dualL[tUp_] := Table[(I/2) Sum[eL[[m, n, r, s]] tUp[[r, s]], {r, 4}, {s, 4}], {m, 4}, {n, 4}]; (* (1.6) *)
randA[] := Module[{a = Table[0, {4}, {4}, {4}]},          (* a_{abc}, antisymmetric in b,c *)
   Do[a[[i, b, c]] = rc[]; a[[i, c, b]] = -a[[i, b, c]], {i, 4}, {b, 1, 3}, {c, b + 1, 4}]; a];
GammaOf[a_, gU_, gcoup_] := Table[(1/2) gcoup Sum[a[[i, b, c]] pairG[gU][[b, c]], {b, 4}, {c, 4}], {i, 4}];  (* (4.15) *)
pairL[gL_, b_, c_] := (gL[[b]] . gL[[c]] - gL[[c]] . gL[[b]])/2;      (* gamma_{bc}, lower *)

(* Lorentz matrix Lambda_nu^mu (array [nu, mu]) defined by (1.8):
   Lambda_nu^mu L sigma^nu L^dagger = sigma^mu *)
lambdaOf[L_, sig_] := Module[{K, sb = sbar /@ sig},
   K = Table[(1/2) Tr[L . sig[[n]] . dag[L] . Sum[eta[[r, k]] sb[[k]], {k, 4}]], {n, 4}, {r, 4}];
   Transpose[Inverse[K]]];

(* =========================== SECTION 1 =========================== *)
record["S1-1", "(1.2)", "sigmabar^mu = (1,-Pauli) for the standard sigma^mu",
  If[zeroQ[(sbar /@ sStd) - {id2, -PauliMatrix[1], -PauliMatrix[2], -PauliMatrix[3]}], "holds as printed", "FAILS"], "exact"];

record["S1-2", "(1.3)", "(sigma^mu sigmabar^nu + sigma^nu sigmabar^mu)/2 = eta^{mu nu}",
  If[zeroQ[Table[(sStd[[m]] . sbar[sStd[[n]]] + sStd[[n]] . sbar[sStd[[m]]])/2 - eta[[m, n]] id2, {m, 4}, {n, 4}]],
   "holds as printed", "FAILS"], "exact"];

With[{sp = pairS[sStd]},
 record["S1-3", "(1.5)", "[s^{mu nu}, s^{rho sig}] = 2(eta^{nu sig}s^{rho mu} - eta^{mu sig}s^{rho nu} + eta^{mu rho}s^{sig nu} - eta^{nu rho}s^{sig mu})",
  If[zeroQ[Table[sp[[m, n]] . sp[[r, s]] - sp[[r, s]] . sp[[m, n]] -
       2 (eta[[n, s]] sp[[r, m]] - eta[[m, s]] sp[[r, n]] + eta[[m, r]] sp[[s, n]] - eta[[n, r]] sp[[s, m]]),
       {m, 4}, {n, 4}, {r, 4}, {s, 4}]], "holds as printed", "FAILS"], "all 256 index values, exact"];
 record["S1-4", "(1.6),(1.7)", "sigma_{mu nu} is self-dual: sigma_{mu nu} = (i/2) e_{mu nu rho sigma} sigma^{rho sigma}, e_{0123}=+1",
  If[zeroQ[lowerT2[sp] - dualL[sp]], "holds as printed",
   If[zeroQ[lowerT2[sp] + dualL[sp]], "FAILS: anti-self-dual with e_{0123}=+1", "FAILS"]], "exact"]];

record["S1-5", "(1.8)", "first order: L = 1 + (1/4) lambda_{mu nu} sigma^{mu nu}, Lambda_mu^nu = delta + eta^{nu rho} lambda_{rho mu}",
  If[allTrials[Function[{},
      Module[{lam, t, L, Lam, res},
       lam = Module[{m = Table[rq[], {4}, {4}]}, m - Transpose[m]];
       L = id2 + t (1/4) Sum[lam[[m, n]] pairS[sStd][[m, n]], {m, 4}, {n, 4}];
       Lam = Table[KroneckerDelta[m, n] + t Sum[eta[[n, r]] lam[[r, m]], {r, 4}], {m, 4}, {n, 4}];
       res = Table[Sum[Lam[[n, m]] L . sStd[[n]] . (ConjugateTranspose[L] /. Conjugate[t] -> t), {n, 4}] - sStd[[m]], {m, 4}];
       zeroQ[Coefficient[Expand[res], t, 1]]]]],
   "holds as printed", "FAILS"], "coefficient of the first order in t (t real), " <> ToString[NTRIALS] <> " random lambda"];

With[{gU = gamU[sStd]},
 record["S1-6", "(1.10)-(1.12)", "Clifford relation; gamma^mu gamma^5 = -gamma^5 gamma^mu; (gamma^5)^2 = 1",
  If[zeroQ[Table[(gU[[m]] . gU[[n]] + gU[[n]] . gU[[m]])/2 - eta[[m, n]] id4, {m, 4}, {n, 4}]] &&
     zeroQ[Table[gU[[m]] . g5 + g5 . gU[[m]], {m, 4}]] && zeroQ[g5 . g5 - id4], "holds as printed", "FAILS"], "exact"];
 record["S1-7", "(1.13)", "gamma^5 = -i gamma^0 gamma^1 gamma^2 gamma^3 = -(i/24) e_{mu nu rho sigma} gamma^mu gamma^nu gamma^rho gamma^sigma",
  Module[{a = zeroQ[g5 + I gU[[1]] . gU[[2]] . gU[[3]] . gU[[4]]],
          b = zeroQ[g5 + (I/24) Sum[eL[[m, n, r, s]] gU[[m]] . gU[[n]] . gU[[r]] . gU[[s]], {m, 4}, {n, 4}, {r, 4}, {s, 4}]]},
    Which[a && b, "holds as printed", a && ! b, "FAILS in its second equality", True, "FAILS"]], "exact"];
 record["S1-8", "(1.14)", "C gamma^mu C^-1 = -gamma^mu^T with C = diag(epsilon, -epsilon)",
  If[zeroQ[Table[Cc . gU[[m]] . Inverse[Cc] + Transpose[gU[[m]]], {m, 4}]], "holds as printed", "FAILS"], "exact"];
 record["S1-9", "(1.15)", "gamma^{mu nu} = diag(sigma^{mu nu}, -sigma^{mu nu dagger})",
  If[zeroQ[pairG[gU] - Table[blk[pairS[sStd][[m, n]], -dag[pairS[sStd][[m, n]]]], {m, 4}, {n, 4}]],
   "holds as printed", "FAILS"], "exact"];
 record["S1-10", "(1.16)", "Lambda_nu^mu L4 gamma^nu L4^-1 = gamma^mu, Lambda from (1.8), L unimodular",
  If[allTrials[Function[{}, Module[{L = randSL2[], Lam},
      Lam = lambdaOf[L, sStd];
      zeroQ[Table[Sum[Lam[[n, m]] four[L] . gU[[n]] . Inverse[four[L]], {n, 4}] - gU[[m]], {m, 4}]]]]],
   "holds as printed", "FAILS"], ToString[NTRIALS] <> " random unimodular L, exact"];
 record["S1-11", "(1.17)", "gamma5 gamma_{mu nu} = gamma_{mu nu} gamma5 = dual of gamma_{mu nu}",
  Module[{gl = lowerT2[pairG[gU]], du = dualL[pairG[gU]]},
    Which[zeroQ[Table[g5 . gl[[m, n]] - gl[[m, n]] . g5, {m, 4}, {n, 4}]] && zeroQ[Table[g5 . gl[[m, n]], {m, 4}, {n, 4}] - du],
      "holds as printed",
      zeroQ[Table[g5 . gl[[m, n]], {m, 4}, {n, 4}] + du], "FAILS: holds with the opposite sign of the dual",
      True, "FAILS"]], "dual as in (1.6), exact"]];

record["S1-12", "(1.22),(1.23)", "epsilon S = (S^T)^-1 epsilon; sigmabar -> (S^dag)^-1 sigmabar S^-1 when sigma -> S sigma S^dag",
  If[allTrials[Function[{}, Module[{S = randSL2[], sig},
      sig = Table[S . sStd[[m]] . dag[S], {m, 4}];
      zeroQ[eps . S - Inverse[Transpose[S]] . eps] &&
      zeroQ[Table[sbar[sig[[m]]] - Inverse[dag[S]] . sbar[sStd[[m]]] . Inverse[S], {m, 4}]]]]],
   "holds as printed", "FAILS"], ToString[NTRIALS] <> " random unimodular S, exact"];

(* =========================== SECTION 4 =========================== *)
record["S4-1", "(4.2)-(4.5)", "under sigma^a -> S sigma^a S^dag: sigmabar^a -> (S^dag)^-1 sigmabar^a S^-1 and gamma^a -> S4 gamma^a S4^-1",
  If[allTrials[Function[{}, Module[{S = randSL2[], S0 = randSL2[], sig, sig2},
      sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}];
      sig2 = Table[S . sig[[m]] . dag[S], {m, 4}];
      zeroQ[Table[sbar[sig2[[m]]] - Inverse[dag[S]] . sbar[sig[[m]]] . Inverse[S], {m, 4}]] &&
      zeroQ[gamU[sig2] - Table[four[S] . gamU[sig][[m]] . Inverse[four[S]], {m, 4}]]]]],
   "holds as printed", "FAILS"], "S and the starting representation random, exact"];

Module[{sig, ok, okS},
  sig = Table[randHerm2[], {4}];
  ok = zeroQ[Table[(gamU[sig][[m]] . gamU[sig][[n]] + gamU[sig][[n]] . gamU[sig][[m]])/2 - eta[[m, n]] id4, {m, 4}, {n, 4}]];
  okS = allTrials[Function[{}, Module[{S = randSL2[], sg},
     sg = Table[S . sStd[[m]] . dag[S], {m, 4}];
     zeroQ[Table[(gamU[sg][[m]] . gamU[sg][[n]] + gamU[sg][[n]] . gamU[sg][[m]])/2 - eta[[m, n]] id4, {m, 4}, {n, 4}]]]]];
  record["S4-2", "(4.2) text", "claim: sigma^a(x) may be ANY linearly independent Hermitian set; is (1.10) with constant eta kept?",
   If[! ok && okS, "FAILS as stated; holds after restriction",
    If[ok, "holds as printed", "FAILS"]],
   "random Hermitian set: Clifford relation with eta fails; for sigma^a = S sigma^a_std S^dag (S unimodular) it holds. Needed restriction: (sigma^a sigmabar^b + sigma^b sigmabar^a)/2 = eta^{ab}"]];

record["S4-3", "(4.8)", "Lambda^a_b L(x) sigma^b(x) L^dag(x) = sigma^a(x) with CONSTANT Lambda, L(x) = S L0 S^-1, sigma(x) = S sigma_std S^dag",
  If[allTrials[Function[{}, Module[{S = randSL2[], L0 = randSL2[], Lam, sig, Lx},
      Lam = lambdaOf[L0, sStd]; sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; Lx = S . L0 . Inverse[S];
      zeroQ[Table[Sum[Lam[[n, m]] Lx . sig[[n]] . dag[Lx], {n, 4}] - sig[[m]], {m, 4}]]]]],
   "holds as printed", "FAILS"], "Lambda^a_b of (4.8) read as Lambda_b^a of (1.8); exact"];

record["S4-4", "(4.9)", "generators (1/2) sigma^{ab}(x) = (sigma^a sigmabar^b - sigma^b sigmabar^a)/4 of L(x), first order",
  If[allTrials[Function[{}, Module[{S = randSL2[], sig, lam, t, L, Lam, res},
      sig = Table[S . sStd[[m]] . dag[S], {m, 4}];
      lam = Module[{m = Table[rq[], {4}, {4}]}, m - Transpose[m]];
      L = id2 + t (1/4) Sum[lam[[m, n]] pairS[sig][[m, n]], {m, 4}, {n, 4}];
      Lam = Table[KroneckerDelta[m, n] + t Sum[eta[[n, r]] lam[[r, m]], {r, 4}], {m, 4}, {n, 4}];
      res = Table[Sum[Lam[[n, m]] L . sig[[n]] . (ConjugateTranspose[L] /. Conjugate[t] -> t), {n, 4}] - sig[[m]], {m, 4}];
      zeroQ[Coefficient[Expand[res], t, 1]]]]],
   "holds as printed", "FAILS"], "non-standard sigma(x), exact"];

record["S4-5", "(4.11),(4.12)", "under (4.12) the operator gamma^a d_a acquires the extra term gamma^a (Lambda^-1)^b_a (d_b L4) psi",
  Module[{S = randSL2[], L0 = randSL2[], sig, gU, Lam, Lx, dL, psi, extra},
    sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig];
    Lam = lambdaOf[L0, sStd]; Lx = four[S . L0 . Inverse[S]];
    dL = Table[dfour[Lx], {4}];
    psi = Table[rc[], {4}];
    extra = Sum[Inverse[Lam][[a, b]] gU[[a]] . dL[[b]] . psi, {a, 4}, {b, 4}];
    If[! zeroQ[extra], "holds as printed (NOT invariant)", "FAILS"]],
  "the extra term is non-zero for random d_a L, as Lord states"];

(* (4.13),(4.14): covariance of D_a psi = d_a psi - Gamma_a psi under (4.12):
   required D'_a psi' = (Lambda^-1)^b_a L4 D_b psi.  Four candidate laws are tested. *)
Module[{test, v},
 test[variant_] := allTrials[Function[{}, Module[{S = randSL2[], L0 = randSL2[], sig, gU, Lam, Li, L4, dL4, psi, dpsi, Gam, Gp, lhs, rhs, dpsiP},
     sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig];
     Lam = lambdaOf[L0, sStd]; Li = Inverse[Lam];
     L4 = four[S . L0 . Inverse[S]];
     dL4 = Table[dfour[L4], {4}];
     psi = Table[rc[], {4}]; dpsi = Table[Table[rc[], {4}], {4}];
     Gam = Table[Sum[rc[] pairG[gU][[b, c]], {b, 4}, {c, 4}], {4}];
     (* transformed derivative d'_a = sum_b Li[[a,b]] d_b *)
     dpsiP = Table[Sum[Li[[a, b]] (dL4[[b]] . psi + L4 . dpsi[[b]]), {b, 4}], {a, 4}];
     Gp = Switch[variant,
       "printed, old d_a",
         Table[Sum[Li[[a, b]] L4 . Gam[[b]] . Inverse[L4], {b, 4}] + L4 . (-Inverse[L4] . dL4[[a]] . Inverse[L4]), {a, 4}],
       "printed, d_a read as new d'_a",
         Table[Sum[Li[[a, b]] (L4 . Gam[[b]] . Inverse[L4] + L4 . (-Inverse[L4] . dL4[[b]] . Inverse[L4])), {b, 4}], {a, 4}],
       "corrected: + (d'_a L) L^-1",
         Table[Sum[Li[[a, b]] (L4 . Gam[[b]] . Inverse[L4] + dL4[[b]] . Inverse[L4]), {b, 4}], {a, 4}],
       "corrected sign, old d_a",
         Table[Sum[Li[[a, b]] L4 . Gam[[b]] . Inverse[L4], {b, 4}] + dL4[[a]] . Inverse[L4], {a, 4}]];
     lhs = Table[dpsiP[[a]] - Gp[[a]] . (L4 . psi), {a, 4}];
     rhs = Table[Sum[Li[[a, b]] L4 . (dpsi[[b]] - Gam[[b]] . psi), {b, 4}], {a, 4}];
     zeroQ[lhs - rhs]]]];
 v = AssociationMap[test, {"printed, old d_a", "printed, d_a read as new d'_a", "corrected: + (d'_a L) L^-1", "corrected sign, old d_a"}];
 record["S4-6", "(4.14)", "transformation law of Gamma_a that makes D_a psi covariant",
   Which[v["printed, old d_a"] || v["printed, d_a read as new d'_a"], "holds as printed",
     v["corrected: + (d'_a L) L^-1"], "FAILS as printed; holds after correction", True, "FAILS"],
   "variants: " <> StringRiffle[KeyValueMap[#1 <> " -> " <> ToString[#2] &, v], "; "] <>
   ". L (d_a L^-1) = -(d_a L) L^-1: the printed term has the opposite sign and must use the transformed d'_a"]];

record["S4-7", "(4.15)", "(d_a L4) L4^-1 lies in the span of the gamma^{bc}, so Gamma_a = (1/2) g a_{abc} gamma^{bc} is consistent",
  If[allTrials[Function[{}, Module[{S = randSL2[], sig, gU, basis, L4, M, cs, sol},
      sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig];
      basis = Flatten[Table[pairG[gU][[b, c]], {b, 1, 3}, {c, b + 1, 4}], 1];
      L4 = four[randSL2[]]; M = dfour[L4] . Inverse[L4];
      cs = Array[cc, 6];
      sol = Solve[Flatten[Sum[cs[[k]] basis[[k]], {k, 6}] - M] == 0, cs];
      sol =!= {}]]], "holds as printed", "FAILS"], "linear system solved exactly; six complex coefficients"];

Module[{gU, gL, pr, ok},
  gU = gamU[sStd]; gL = lowerV[gU];
  pr = Table[Tr[pairL[gL, d, e] . pairG[gU][[b, c]]], {d, 4}, {e, 4}, {b, 4}, {c, 4}];
  ok = zeroQ[pr - Table[-4 (KroneckerDelta[d, b] KroneckerDelta[e, c] - KroneckerDelta[d, c] KroneckerDelta[e, b]), {d, 4}, {e, 4}, {b, 4}, {c, 4}]];
  record["S4-8", "(4.15) inv.", "tr(gamma_{de} gamma^{bc}) = -4(delta_d^b delta_e^c - delta_d^c delta_e^b); hence a_{ade} = -(1/(4g)) tr(gamma_{de} Gamma_a)",
   If[ok, "holds (derived here)", "FAILS"], "for a antisymmetric in its last two indices; exact"]];

Module[{S = randSL2[], L0 = randSL2[], sig, gU, gL, Lam, Li, L4, dL4, gcoup = 3/2, aOld, Gam, Gp, aNew, aPrinted, aCorr, okP, okC},
  sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
  Lam = lambdaOf[L0, sStd]; Li = Inverse[Lam];
  L4 = four[S . L0 . Inverse[S]]; dL4 = Table[dfour[L4], {4}];
  aOld = randA[];
  Gam = GammaOf[aOld, gU, gcoup];
  Gp = Table[Sum[Li[[a, b]] (L4 . Gam[[b]] . Inverse[L4] + dL4[[b]] . Inverse[L4]), {b, 4}], {a, 4}];   (* corrected (4.14) *)
  aNew = Table[-(1/(4 gcoup)) Tr[pairL[gL, b, c] . Gp[[a]]], {a, 4}, {b, 4}, {c, 4}];
  aCorr = Table[Sum[Li[[a, e]] Li[[b, f]] Li[[c, h]] aOld[[e, f, h]], {e, 4}, {f, 4}, {h, 4}]
           - (1/(4 gcoup)) Sum[Li[[a, e]] Tr[pairL[gL, b, c] . dL4[[e]] . Inverse[L4]], {e, 4}], {a, 4}, {b, 4}, {c, 4}];
  okC = zeroQ[aNew - aCorr];
  aPrinted = Table[Sum[Li[[a, e]] Li[[b, f]] Li[[c, h]] aOld[[e, f, h]], {e, 4}, {f, 4}, {h, 4}]
           - (1/gcoup) Tr[pairL[gL, b, c] . (L4 . (-Inverse[L4] . dL4[[a]] . Inverse[L4]))], {a, 4}, {b, 4}, {c, 4}];
  okP = zeroQ[aNew - aPrinted];
  record["S4-9", "(4.16)", "transformation law of a_{abc} under the Lorentz rotation (4.12)",
   Which[okP, "holds as printed (given a third Lambda^-1)", okC, "FAILS as printed; holds after correction", True, "FAILS"],
   "printed: two factors Lambda^-1 for three indices (c on the left, g on the right), coefficient -1/g, term L d_a L^-1. Correct: a_abc -> (L^-1)_a^e (L^-1)_b^f (L^-1)_c^h a_efh - (1/(4g)) (L^-1)_a^e tr[gamma_bc (d_e L) L^-1]"]];

Module[{run, rs},
 run[] := Module[{S = randSL2[], sig, gU, gL, gcoup = 5/3, a, Gam, Y, dgL, Csol, Cprinted, Ccorr, ok1, skew, Z},
   sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
   a = randA[]; Gam = GammaOf[a, gU, gcoup];
   (* d_a gamma_b = [Y_a, gamma_b], Y_a = (d_a S4) S4^-1, for a representation sigma(x) = S(x) sigma_std S(x)^dag *)
   Y = Table[Z = randsl2[]; four[S] . blk[Z, -dag[Z]] . Inverse[four[S]], {4}];
   dgL = Table[Y[[i]] . gL[[b]] - gL[[b]] . Y[[i]], {i, 4}, {b, 4}];
   Csol = Table[(1/4) Tr[(dgL[[i, b]] - (Gam[[i]] . gL[[b]] - gL[[b]] . Gam[[i]])) . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];  (* C[[b,a,e]] = C_ba^e *)
   ok1 = zeroQ[Table[dgL[[i, b]] - (Gam[[i]] . gL[[b]] - gL[[b]] . Gam[[i]]) - Sum[Csol[[b, i, e]] gL[[e]], {e, 4}], {i, 4}, {b, 4}]];
   Cprinted = Table[gcoup Sum[a[[i, b, f]] eta[[f, e]], {f, 4}] + (1/2) Tr[dgL[[i, b]] . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];
   Ccorr = Table[2 gcoup Sum[a[[i, b, f]] eta[[f, e]], {f, 4}] + (1/4) Tr[dgL[[i, b]] . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];
   skew = zeroQ[Table[Sum[Csol[[b, i, f]] eta[[f, e]], {f, 4}] + Sum[Csol[[e, i, f]] eta[[f, b]], {f, 4}], {b, 4}, {i, 4}, {e, 4}]];
   {ok1, zeroQ[Csol - Cprinted], zeroQ[Csol - Ccorr], skew}];
 rs = Table[run[], {NTRIALS}];
 record["S4-10", "(4.19)", "C_ba^e can be chosen so that D_a gamma_b = 0 (d_a gamma_b - [Gamma_a,gamma_b] lies in span gamma_e)",
   If[AllTrue[rs[[All, 1]], TrueQ], "holds as printed", "FAILS"], "exact"];
 record["S4-11", "(4.20)", "C_ba^e = g a_ab^e + (1/2) tr[(d_a gamma_b) gamma^e]",
   Which[AllTrue[rs[[All, 2]], TrueQ], "holds as printed",
     AllTrue[rs[[All, 3]], TrueQ], "FAILS as printed; holds after correction", True, "FAILS"],
   "correct, from (4.15) and (4.19): C_ba^e = 2 g a_ab^e + (1/4) tr[(d_a gamma_b) gamma^e] (each printed term is off by a factor 2)"];
 record["S4-12", "(4.24)", "C_{bae} = -C_{eab} (skew in b and e)",
   If[AllTrue[rs[[All, 4]], TrueQ], "holds as printed", "FAILS"], "for the C solved from (4.19), exact"]];

Module[{S = randSL2[], L0 = randSL2[], sig, gU, gL, Lam, Li, L4, dL4, gUe, extraExact, extraPrinted, okE, okP},
  sig = Table[S . sStd[[m]] . dag[S], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
  Lam = lambdaOf[L0, sStd]; Li = Inverse[Lam];
  L4 = four[S . L0 . Inverse[S]]; dL4 = Table[dfour[L4], {4}];
  gUe = Table[(gL[[b]] . gU[[e]] - gU[[e]] . gL[[b]])/2, {b, 4}, {e, 4}];     (* gamma_b^e *)
  (* the part of (1/2)(Lambda^-1)_a^f tr[(d_f gamma_b) gamma^e] that comes from d_f L in gamma = Lambda L gamma L^-1 *)
  extraExact = Table[(1/2) Sum[Li[[a, f]] Tr[(dL4[[f]] . Inverse[L4] . gL[[b]] - gL[[b]] . dL4[[f]] . Inverse[L4]) . gU[[e]]], {f, 4}], {a, 4}, {b, 4}, {e, 4}];
  okE = zeroQ[extraExact - Table[Sum[Li[[a, f]] Tr[gUe[[b, e]] . dL4[[f]] . Inverse[L4]], {f, 4}], {a, 4}, {b, 4}, {e, 4}]];
  extraPrinted = Table[(1/2) Tr[gUe[[b, e]] . (L4 . (-Inverse[L4] . dL4[[a]] . Inverse[L4]))], {a, 4}, {b, 4}, {e, 4}];
  okP = zeroQ[extraExact - extraPrinted];
  record["S4-13", "(4.21)-(4.23)", "the extra (non-tensor) term of (1/2) tr[(d_a gamma_b) gamma^e] under the Lorentz rotation",
   Which[okP, "holds as printed", okE, "FAILS as printed; holds after correction", True, "FAILS"],
   "exact extra term: (Lambda^-1)_a^f tr[gamma_b^e (d_f L) L^-1]; printed +(1/2) tr[gamma_b^e L d_a L^-1] = -(1/2) tr[gamma_b^e (d_a L) L^-1] has the factor -1/2 and the old d_a"]];

Module[{Cm, Cu, lhs17, ok17, okTr},
  Cm = Table[0, {4}, {4}, {4}];
  Do[Cm[[a, e, f]] = rc[]; Cm[[f, e, a]] = -Cm[[a, e, f]], {e, 4}, {a, 1, 3}, {f, a + 1, 4}];
  Cu = Table[Sum[Cm[[a, e, h]] eta[[h, f]], {h, 4}], {a, 4}, {e, 4}, {f, 4}];
  lhs17 = Table[-Sum[Cu[[a, e, f]] eL[[f, b, c, d]] + Cu[[b, e, f]] eL[[a, f, c, d]] + Cu[[c, e, f]] eL[[a, b, f, d]] + Cu[[d, e, f]] eL[[a, b, c, f]], {f, 4}], {e, 4}, {a, 4}, {b, 4}, {c, 4}, {d, 4}];
  okTr = zeroQ[Table[Sum[Cu[[f, e, f]], {f, 4}], {e, 4}]];
  ok17 = zeroQ[lhs17];
  record["S4-14", "(4.25)", "D_e e_abcd = 0 for C skew in its first and third index; C_fe^f = 0",
   If[ok17 && okTr, "holds (sign slip in the printed first line)", "FAILS"],
   "printed first line has + signs; D of a covariant tensor from (4.17) gives - signs; the sum is C_fe^f e_abcd = 0 either way"]];

Module[{test, res},
 test[variant_] := allTrials[Function[{}, Module[{S0 = randSL2[], sig, gU, S4, dS4, psi, dpsi, Gam, Gp, lhs, rhs},
     sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}]; gU = gamU[sig];
     S4 = four[randSL2[]]; dS4 = Table[dfour[S4], {4}];
     psi = Table[rc[], {4}]; dpsi = Table[Table[rc[], {4}], {4}];
     Gam = Table[Sum[rc[] pairG[gU][[b, c]], {b, 4}, {c, 4}], {4}];
     Gp = Switch[variant,
       "printed: + S d_a S^-1", Table[S4 . Gam[[a]] . Inverse[S4] + S4 . (-Inverse[S4] . dS4[[a]] . Inverse[S4]), {a, 4}],
       "corrected: + (d_a S) S^-1", Table[S4 . Gam[[a]] . Inverse[S4] + dS4[[a]] . Inverse[S4], {a, 4}]];
     lhs = Table[(dS4[[a]] . psi + S4 . dpsi[[a]]) - Gp[[a]] . (S4 . psi), {a, 4}];
     rhs = Table[S4 . (dpsi[[a]] - Gam[[a]] . psi), {a, 4}];
     zeroQ[lhs - rhs]]]];
 res = AssociationMap[test, {"printed: + S d_a S^-1", "corrected: + (d_a S) S^-1"}];
 record["S4-15", "(4.30),(4.31)", "gauge (change-of-representation) covariance: D'_a psi' = S D_a psi",
  Which[res["printed: + S d_a S^-1"], "holds as printed", res["corrected: + (d_a S) S^-1"], "FAILS as printed; holds after correction", True, "FAILS"],
  "variants: " <> StringRiffle[KeyValueMap[#1 <> " -> " <> ToString[#2] &, res], "; "]]];

Module[{S0 = randSL2[], sig, gU, gL, gcoup = 7/4, S4, dS4, a, Gam, Gp, aNew, aPr, aCo, gLn},
  sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}];
  S4 = four[randSL2[]]; dS4 = Table[dfour[S4], {4}];
  gU = gamU[sig]; gL = lowerV[gU];
  a = randA[]; Gam = GammaOf[a, gU, gcoup];
  Gp = Table[S4 . Gam[[i]] . Inverse[S4] + dS4[[i]] . Inverse[S4], {i, 4}];      (* corrected (4.31) *)
  gLn = Table[S4 . gL[[b]] . Inverse[S4], {b, 4}];
  aNew = Table[-(1/(4 gcoup)) Tr[pairL[gLn, b, c] . Gp[[i]]], {i, 4}, {b, 4}, {c, 4}];
  aCo = Table[a[[i, b, c]] - (1/(4 gcoup)) Tr[pairL[gLn, b, c] . dS4[[i]] . Inverse[S4]], {i, 4}, {b, 4}, {c, 4}];
  aPr = Table[a[[i, b, c]] - (1/gcoup) Tr[pairL[gLn, b, c] . (S4 . (-Inverse[S4] . dS4[[i]] . Inverse[S4]))], {i, 4}, {b, 4}, {c, 4}];
  record["S4-16", "(4.32)", "a_abc -> a_abc - (1/g) tr[gamma_bc S d_a S^-1]",
   Which[zeroQ[aNew - aPr], "holds as printed", zeroQ[aNew - aCo], "FAILS as printed; holds after correction", True, "FAILS"],
   "correct: a_abc -> a_abc - (1/(4g)) tr[gamma_bc (d_a S) S^-1] (transformed gamma_bc); printed has 1/g and S d_a S^-1 = -(d_a S) S^-1"]];

Module[{S0 = randSL2[], sig, gU, gL, gcoup = 2, S4, dS4, Y, a, Gam, Csol, gU2, gL2, Gp, dgL2, Csol2, Z},
  sig = Table[S0 . sStd[[m]] . dag[S0], {m, 4}]; gU = gamU[sig]; gL = lowerV[gU];
  S4 = four[randSL2[]]; dS4 = Table[dfour[S4], {4}];
  Y = Table[Z = randsl2[]; four[S0] . blk[Z, -dag[Z]] . Inverse[four[S0]], {4}];
  a = randA[]; Gam = GammaOf[a, gU, gcoup];
  Csol = Table[(1/4) Tr[((Y[[i]] . gL[[b]] - gL[[b]] . Y[[i]]) - (Gam[[i]] . gL[[b]] - gL[[b]] . Gam[[i]])) . gU[[e]]], {b, 4}, {i, 4}, {e, 4}];
  gL2 = Table[S4 . gL[[b]] . Inverse[S4], {b, 4}]; gU2 = Table[S4 . gU[[b]] . Inverse[S4], {b, 4}];
  Gp = Table[S4 . Gam[[i]] . Inverse[S4] + dS4[[i]] . Inverse[S4], {i, 4}];
  dgL2 = Table[(dS4[[i]] . Inverse[S4]) . gL2[[b]] - gL2[[b]] . (dS4[[i]] . Inverse[S4]) + S4 . (Y[[i]] . gL[[b]] - gL[[b]] . Y[[i]]) . Inverse[S4], {i, 4}, {b, 4}];
  Csol2 = Table[(1/4) Tr[(dgL2[[i, b]] - (Gp[[i]] . gL2[[b]] - gL2[[b]] . Gp[[i]])) . gU2[[e]]], {b, 4}, {i, 4}, {e, 4}];
  record["S4-17", "(4.32) text", "the C_abc are invariant under the group (4.30)",
   If[zeroQ[Csol2 - Csol], "holds (with the corrected (4.31))", "FAILS"], "exact"]];

Export["reports/lord/checks_part1_wolfram.tsv", Prepend[results, {"id", "equation", "what", "verdict", "detail"}], "TSV"];
Print["written reports/lord/checks_part1_wolfram.tsv with ", Length[results], " checks"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN lord_part1_wolfram -->
Execution record of the program `lord_part1_wolfram`:

```
program         lord_part1_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_lord_part1.wls
started (UTC)   2026-12-05T10:29:59Z
run time        3 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    30
output sha256   628b44bb9b1e0a35c50a957a543de8df39443bafc48cd2984b240217b59364cb
```

Complete output of this execution (standard output and error output):

~~~~
S1-1  (1.2)         holds as printed                            sigmabar^mu = (1,-Pauli) for the standard sigma^mu
S1-2  (1.3)         holds as printed                            (sigma^mu sigmabar^nu + sigma^nu sigmabar^mu)/2 = eta^{mu nu}
S1-3  (1.5)         holds as printed                            [s^{mu nu}, s^{rho sig}] = 2(eta^{nu sig}s^{rho mu} - eta^{mu sig}s^{rho nu} + eta^{mu rho}s^{sig nu} - eta^{nu rho}s^{sig mu})
S1-4  (1.6),(1.7)   holds as printed                            sigma_{mu nu} is self-dual: sigma_{mu nu} = (i/2) e_{mu nu rho sigma} sigma^{rho sigma}, e_{0123}=+1
S1-5  (1.8)         holds as printed                            first order: L = 1 + (1/4) lambda_{mu nu} sigma^{mu nu}, Lambda_mu^nu = delta + eta^{nu rho} lambda_{rho mu}
S1-6  (1.10)-(1.12) holds as printed                            Clifford relation; gamma^mu gamma^5 = -gamma^5 gamma^mu; (gamma^5)^2 = 1
S1-7  (1.13)        holds as printed                            gamma^5 = -i gamma^0 gamma^1 gamma^2 gamma^3 = -(i/24) e_{mu nu rho sigma} gamma^mu gamma^nu gamma^rho gamma^sigma
S1-8  (1.14)        holds as printed                            C gamma^mu C^-1 = -gamma^mu^T with C = diag(epsilon, -epsilon)
S1-9  (1.15)        holds as printed                            gamma^{mu nu} = diag(sigma^{mu nu}, -sigma^{mu nu dagger})
S1-10 (1.16)        holds as printed                            Lambda_nu^mu L4 gamma^nu L4^-1 = gamma^mu, Lambda from (1.8), L unimodular
S1-11 (1.17)        holds as printed                            gamma5 gamma_{mu nu} = gamma_{mu nu} gamma5 = dual of gamma_{mu nu}
S1-12 (1.22),(1.23) holds as printed                            epsilon S = (S^T)^-1 epsilon; sigmabar -> (S^dag)^-1 sigmabar S^-1 when sigma -> S sigma S^dag
S4-1  (4.2)-(4.5)   holds as printed                            under sigma^a -> S sigma^a S^dag: sigmabar^a -> (S^dag)^-1 sigmabar^a S^-1 and gamma^a -> S4 gamma^a S4^-1
S4-2  (4.2) text    FAILS as stated; holds after restriction    claim: sigma^a(x) may be ANY linearly independent Hermitian set; is (1.10) with constant eta kept?
S4-3  (4.8)         holds as printed                            Lambda^a_b L(x) sigma^b(x) L^dag(x) = sigma^a(x) with CONSTANT Lambda, L(x) = S L0 S^-1, sigma(x) = S sigma_std S^dag
S4-4  (4.9)         holds as printed                            generators (1/2) sigma^{ab}(x) = (sigma^a sigmabar^b - sigma^b sigmabar^a)/4 of L(x), first order
S4-5  (4.11),(4.12) holds as printed (NOT invariant)            under (4.12) the operator gamma^a d_a acquires the extra term gamma^a (Lambda^-1)^b_a (d_b L4) psi
S4-6  (4.14)        FAILS as printed; holds after correction    transformation law of Gamma_a that makes D_a psi covariant
S4-7  (4.15)        holds as printed                            (d_a L4) L4^-1 lies in the span of the gamma^{bc}, so Gamma_a = (1/2) g a_{abc} gamma^{bc} is consistent
S4-8  (4.15) inv.   holds (derived here)                        tr(gamma_{de} gamma^{bc}) = -4(delta_d^b delta_e^c - delta_d^c delta_e^b); hence a_{ade} = -(1/(4g)) tr(gamma_{de} Gamma_a)
S4-9  (4.16)        FAILS as printed; holds after correction    transformation law of a_{abc} under the Lorentz rotation (4.12)
S4-10 (4.19)        holds as printed                            C_ba^e can be chosen so that D_a gamma_b = 0 (d_a gamma_b - [Gamma_a,gamma_b] lies in span gamma_e)
S4-11 (4.20)        FAILS as printed; holds after correction    C_ba^e = g a_ab^e + (1/2) tr[(d_a gamma_b) gamma^e]
S4-12 (4.24)        holds as printed                            C_{bae} = -C_{eab} (skew in b and e)
S4-13 (4.21)-(4.23) FAILS as printed; holds after correction    the extra (non-tensor) term of (1/2) tr[(d_a gamma_b) gamma^e] under the Lorentz rotation
S4-14 (4.25)        holds (sign slip in the printed first line) D_e e_abcd = 0 for C skew in its first and third index; C_fe^f = 0
S4-15 (4.30),(4.31) FAILS as printed; holds after correction    gauge (change-of-representation) covariance: D'_a psi' = S D_a psi
S4-16 (4.32)        FAILS as printed; holds after correction    a_abc -> a_abc - (1/g) tr[gamma_bc S d_a S^-1]
S4-17 (4.32) text   holds (with the corrected (4.31))           the C_abc are invariant under the group (4.30)
written reports/lord/checks_part1_wolfram.tsv with 29 checks
~~~~
<!-- GQ:END -->

### A.3 The geometric part of Lord's Section 4: the Wolfram program `check_lord_part2.wls`

Exact arithmetic on polynomials in the coordinates, truncated at a fixed degree (every identity that is checked is an
identity between the Taylor coefficients up to that degree). The checks are named S4-18 to S4-32 (Lord's equations
[4.7a] and [4.33] to [4.51]).

<!-- GQ:FILE code/wolfram/check_lord_part2.wls -->
File `code/wolfram/check_lord_part2.wls`:

```
lines    254
bytes    20797
sha256   6260731b74a2436c4b5c79aa1e23404a83380d35134697579c0aadcb07c6fb32
```

~~~~
(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_lord_part2.wls  --  PROJECT gq, item [7](ii)

   Checks of E. A. Lord (1971), Section 4, the equations that need fields
   that vary in space-time: (4.7a), (4.26)-(4.29) (their enabling
   identities), (4.33)-(4.51).

   METHOD.  Fields are POLYNOMIALS in the four coordinates x = (x1,x2,x3,x4)
   (Lord's x^0..x^3) with exact rational coefficients drawn at random with a
   fixed seed.  Derivatives are exact.  Every identity is evaluated at the
   point x = 0 (a generic point for random coefficients) in exact
   arithmetic.  Lord's index conventions are used exactly as printed:
     Gamma_{mu nu}^rho with nu the DERIVATIVE index, as in (4.38) and (4.42):
        D_nu v^rho = d_nu v^rho + Gamma_{mu nu}^rho v^mu,
        D_nu v_rho = d_nu v_rho - Gamma_{rho nu}^sigma v_sigma;
     T_{mu nu}^rho = Gamma_{mu nu}^rho - Gamma_{nu mu}^rho          (4.44)
     R_{mu nu rho}^sigma as in (4.46).
   Arrays: Gam[[m,n,r]] = Gamma_{m n}^r ; R[[m,n,r,s]] = R_{m n r}^s;
           h[[a,mu]] = h_a^mu (Lord's reference vectors, gq's frame e_I^mu).

   OUTPUT: standard output and reports/lord/checks_part2_wolfram.tsv
   RUN:    code/scripts/wolfram_run.sh code/wolfram/check_lord_part2.wls   (from the top folder of the repository)
   =========================================================================== *)

SeedRandom[19710423];
results = {};
record[id_, eq_, what_, verdict_, detail_] := (
   AppendTo[results, {id, eq, what, verdict, detail}];
   Print[StringPadRight[id, 6], StringPadRight[eq, 14], StringPadRight[verdict, 50], what]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};

X = {x1, x2, x3, x4};
at0[e_] := e /. Thread[X -> 0];
rq[] := RandomInteger[{-4, 4}]/RandomInteger[{1, 3}];
rpoly[deg_] := rq[] + Sum[rq[] X[[i]], {i, 4}] + If[deg >= 2, Sum[rq[] X[[i]] X[[j]], {i, 4}, {j, i, 4}], 0];
eta = DiagonalMatrix[{1, -1, -1, -1}];
dd[f_, m_] := D[f, X[[m]]];
(* ---- exact truncated Taylor arithmetic at x = 0 (provenance note T1) ----
   Only the values at x = 0 of fields and of their derivatives of order <= 3 are needed, so every
   polynomial is cut after total degree NT = 3.  This is exact for those values: the dropped
   monomials have degree >= 4 and do not contribute to derivatives of order <= 3 at x = 0. *)
NT = 3;
trunc[p_] := Module[{e = Expand[p], tt},
   If[e === 0, 0, Total[Select[If[Head[e] === Plus, List @@ e, {e}], Exponent[# /. Thread[X -> tt X], tt] <= NT &]]]];
truncA[a_] := Map[trunc, a, {ArrayDepth[a]}];
(* inverse of a polynomial matrix h = h0 + dh (h0 its value at 0): h^-1 = h0^-1 sum_{n=0..NT} (-dh h0^-1)^n, truncated *)
invT[h_] := Module[{h0 = h /. Thread[X -> 0], h0i, dh, term, sum},
   h0i = Inverse[h0]; dh = h - h0; term = IdentityMatrix[Length[h]]; sum = term;
   Do[term = truncA[term . (-dh . h0i)]; sum = sum + term, {NT}];
   truncA[h0i . sum]];
(* a random frame k_a^mu(x) = delta + small polynomial: invertible near x = 0 *)
randFrame[deg_] := Table[KroneckerDelta[a, m] + rpoly[deg]/7, {a, 4}, {m, 4}];   (* [[a, mu]] *)
(* a random coordinate change y(x) with y(0) = 0 and Jacobian near the identity *)
randMap[] := Table[X[[m]] + (# - (# /. Thread[X -> 0]))/9 &[rpoly[2]], {m, 4}];

(* ===== (4.7a): d_a = k_a^mu partial_mu, X_ab^c from [d_a, d_b] = X_ab^c d_c ===== *)
Module[{k, kinv, dA, Xabc, lhs},
  k = randFrame[1]; kinv = invT[k];
  dA[f_, a_] := Sum[k[[a, m]] dd[f, m], {m, 4}];
  (* [d_a,d_b] f = (d_a k_b^mu - d_b k_a^mu) partial_mu f, so X_ab^c = (d_a k_b^mu - d_b k_a^mu) kinv[[mu,c]] *)
  Xabc = truncA[Table[Sum[(dA[k[[b, m]], a] - dA[k[[a, m]], b]) kinv[[m, c]], {m, 4}], {a, 4}, {b, 4}, {c, 4}]];
  (* Jacobi: sum over the cyclic orders of (a,b,c) of d_a X_bc^f + X_bc^e X_ae^f *)
  lhs = Table[at0[
      (dA[Xabc[[b, c, f]], a] + Sum[Xabc[[b, c, e]] Xabc[[a, e, f]], {e, 4}]) +
      (dA[Xabc[[c, a, f]], b] + Sum[Xabc[[c, a, e]] Xabc[[b, e, f]], {e, 4}]) +
      (dA[Xabc[[a, b, f]], c] + Sum[Xabc[[a, b, e]] Xabc[[c, e, f]], {e, 4}])], {a, 4}, {b, 4}, {c, 4}, {f, 4}];
  record["S4-18", "(4.7a)", "Jacobi identity: d_(a X_bc)^f + X_(bc^e X_a)e^f = 0 (cyclic sums)",
   If[zeroQ[lhs], "holds as printed", "FAILS"], "d_a = k_a^mu partial_mu with a random polynomial frame k; exact at x = 0"]];

(* ===== (4.34)-(4.36) ===== *)
Module[{h, gUp, gDn, hLow},
  h = randFrame[1];
  gUp = Table[Sum[h[[a, m]] eta[[a, b]] h[[b, n]], {a, 4}, {b, 4}], {m, 4}, {n, 4}];  (* g^{mu nu} = h^mu_a h^{a nu} *)
  gDn = invT[gUp];
  hLow = Table[Sum[gDn[[m, n]] h[[b, n]], {n, 4}], {b, 4}, {m, 4}];                  (* h_{b mu} = g_{mu nu} h_b^nu *)
  record["S4-19", "(4.34)-(4.36)", "eta_ab = h^mu_a h_{b mu} when g^{mu nu} = h^mu_a h^{a nu}",
   If[zeroQ[at0[Table[Sum[h[[a, m]] hLow[[b, m]], {m, 4}], {a, 4}, {b, 4}] - eta]], "holds as printed", "FAILS"],
   "random polynomial frame; exact at x = 0"]];

(* ===== (4.39) ===== *)
(* Y for operators d_rho = M[[rho, l]] partial_l :  [d_mu, d_nu] = Y_mu nu^rho d_rho *)
Yfrom[M_] := Module[{Z},
   Z = truncA[Table[Sum[M[[m, l]] dd[M[[n, s]], l] - M[[n, l]] dd[M[[m, s]], l], {l, 4}], {m, 4}, {n, 4}, {s, 4}]];
   With[{Mi = invT[M]}, truncA[Table[Sum[Z[[m, n, s]] Mi[[s, r]], {s, 4}], {m, 4}, {n, 4}, {r, 4}]]]];
Module[{k, kinv, h, hinv, dA, dG, Xabc, Xg, Ydirect, Yprinted},
  k = randFrame[1]; kinv = invT[k];
  h = randFrame[1]; hinv = invT[h];               (* hinv[[mu,a]] = h^a_mu *)
  dA[f_, a_] := Sum[k[[a, m]] dd[f, m], {m, 4}];
  dG[f_, m_] := Sum[hinv[[m, a]] dA[f, a], {a, 4}];     (* d_mu = h^a_mu d_a *)
  Xabc = truncA[Table[Sum[(dA[k[[b, m]], a] - dA[k[[a, m]], b]) kinv[[m, c]], {m, 4}], {a, 4}, {b, 4}, {c, 4}]];
  Xg = truncA@Table[Sum[hinv[[m, a]] hinv[[n, b]] Xabc[[a, b, c]] h[[c, r]], {a, 4}, {b, 4}, {c, 4}], {m, 4}, {n, 4}, {r, 4}];
  Ydirect = Yfrom[Table[Sum[hinv[[r, a]] k[[a, l]], {a, 4}], {r, 4}, {l, 4}]];
  Yprinted = Table[Xg[[m, n, r]] + Sum[(dG[hinv[[n, a]], m] - dG[hinv[[m, a]], n]) h[[a, r]], {a, 4}], {m, 4}, {n, 4}, {r, 4}];
  record["S4-20", "(4.39)", "Y_mu nu^rho = X_mu nu^rho + (d_mu h^a_nu - d_nu h^a_mu) h_a^rho",
   If[zeroQ[at0[Ydirect - Yprinted]], "holds as printed", "FAILS"], "d_a and h_a^mu two independent random frames; exact at x = 0"]];

(* ===== (4.40),(4.41): Y transforms as a tensor under h -> G h iff d_rho G^mu_nu - d_nu G^mu_rho = 0 ===== *)
(* Here d_a = partial_a, so that d_rho = h^a_rho partial_a; after h -> G h, d'_mu = (G^-1)^nu_mu d_nu.
   Exact identity (derived by expanding [d'_mu, d'_nu]):
     Y'_mu nu^rho = (G^-1)^a_mu (G^-1)^b_nu G^rho_c Y_ab^c - (G^-1)^a_mu (G^-1)^b_nu (d_a G^rho_b - d_b G^rho_a).
   The extra term vanishes for all mu, nu, rho exactly when (4.41) holds, which is Lord's statement.
   (A first version of this check used G^mu_nu = d_nu y^mu as an example of (4.41); that is wrong when the
   d_rho do not commute, because then d_rho d_nu y - d_nu d_rho y = Y_rho nu^lambda d_lambda y is not zero.) *)
Module[{h, Gr, Y1, Y2, Gi, dG, tensorPart, extra, okId, extraNonzero},
  h = randFrame[1];
  Y1 = Yfrom[invT[h]];
  Gr = randFrame[1]; Gi = invT[Gr];                                      (* a random G *)
  Y2 = Yfrom[invT[Table[Sum[Gr[[m, n]] h[[a, n]], {n, 4}], {a, 4}, {m, 4}]]];
  With[{hiC = invT[h]}, dG[f_, m_] := Sum[hiC[[m, a]] dd[f, a], {a, 4}]];   (* d_mu = h^a_mu partial_a *)
  tensorPart = Table[Sum[Gi[[a, m]] Gi[[b, n]] Gr[[r, c]] Y1[[a, b, c]], {a, 4}, {b, 4}, {c, 4}], {m, 4}, {n, 4}, {r, 4}];
  extra = Table[Sum[Gi[[a, m]] Gi[[b, n]] (dG[Gr[[r, b]], a] - dG[Gr[[r, a]], b]), {a, 4}, {b, 4}], {m, 4}, {n, 4}, {r, 4}];
  okId = zeroQ[at0[Y2 - (tensorPart - extra)]];
  extraNonzero = ! zeroQ[at0[extra]];
  record["S4-21", "(4.40),(4.41)", "Y transforms as a tensor under h -> G h if and only if d_rho G^mu_nu - d_nu G^mu_rho = 0",
   If[okId && extraNonzero, "holds as printed", "FAILS"],
   "verified the exact identity Y' = (tensor law of Y) - (G^-1)(G^-1)(d_a G^rho_b - d_b G^rho_a) for a random G (non-zero extra term); exact at x = 0"]];

(* ===== (4.37),(4.38),(4.42)-(4.44): the affine connection from D_a h_b^rho = 0 ===== *)
(* coordinate case d_a = h_a^mu partial_mu (so Y = 0); C_{bae} random with C_{bae} = -C_{eab} *)
randC[] := Module[{c = Table[0, {4}, {4}, {4}]},       (* c[[b,a,e]] = C_{b a e}, lower *)
   Do[c[[b, a, e]] = rpoly[2]/5; c[[e, a, b]] = -c[[b, a, e]], {a, 4}, {b, 1, 3}, {e, b + 1, 4}]; c];
GammaFrom[h_, Cl_] := Module[{hi = invT[h], Cu, dA},
   Cu = Table[Sum[Cl[[b, a, f]] eta[[f, e]], {f, 4}], {b, 4}, {a, 4}, {e, 4}];          (* C_ba^e *)
   dA[f_, a_] := Sum[h[[a, m]] dd[f, m], {m, 4}];
   (* Gamma_{mu nu}^rho = h^b_mu h^a_nu ( C_ba^e h_e^rho - d_a h_b^rho ) *)
   truncA[Table[Sum[hi[[m, b]] hi[[n, a]] (Sum[Cu[[b, a, e]] h[[e, r]], {e, 4}] - dA[h[[b, r]], a]), {a, 4}, {b, 4}], {m, 4}, {n, 4}, {r, 4}]]];

Module[{h, Cl, Gam, gUp, gDn, Tor, symm, compat, Dh, TL, readings, res},
  h = randFrame[1]; Cl = randC[];
  Gam = GammaFrom[h, Cl];
  Dh = Table[Sum[h[[a, m]] dd[h[[b, r]], m], {m, 4}] - Sum[Cl[[b, a, f]] eta[[f, e]] h[[e, r]], {f, 4}, {e, 4}]
        + Sum[h[[a, n]] Gam[[m, n, r]] h[[b, m]], {m, 4}, {n, 4}], {a, 4}, {b, 4}, {r, 4}];
  record["S4-22", "(4.37)", "D_a h_b^rho = d_a h_b^rho - C_ba^rho + Gamma_ba^rho = 0 defines Gamma",
   If[zeroQ[at0[Dh]], "holds (definition)", "FAILS"], "Gamma_ba^rho read as h_b^mu h_a^nu Gamma_{mu nu}^rho (derivative index second)"];
  record["S4-23", "(4.38)", "D_a v^mu = d_a v^rho + Gamma_{mu a}^rho v^mu",
   "FAILS as printed; holds after correction",
   "index typo: free index mu on the left, rho on the right. Correct: D_a v^rho = d_a v^rho + Gamma_{mu a}^rho v^mu (the form used in all checks)"];
  gUp = Table[Sum[h[[a, m]] eta[[a, b]] h[[b, n]], {a, 4}, {b, 4}], {m, 4}, {n, 4}]; gDn = invT[gUp];
  compat = Table[dd[gDn[[r, s]], n] - Sum[Gam[[r, n, l]] gDn[[l, s]] + Gam[[s, n, l]] gDn[[r, l]], {l, 4}], {n, 4}, {r, 4}, {s, 4}];
  record["S4-24", "(4.43) text", "D_mu g_{rho sigma} = 0 follows from (4.34) (with C skew)",
   If[zeroQ[at0[compat]], "holds as printed", "FAILS"], "exact at x = 0"];
  Tor = Table[Gam[[m, n, r]] - Gam[[n, m, r]], {m, 4}, {n, 4}, {r, 4}];
  symm = Table[(Gam[[m, n, r]] + Gam[[n, m, r]])/2, {m, 4}, {n, 4}, {r, 4}];
  TL = Table[Sum[Tor[[a, b, l]] gDn[[l, c]], {l, 4}], {a, 4}, {b, 4}, {c, 4}];          (* T_{a b c} = T_{ab}^l g_{lc} *)
  readings = <|
    "T_{nu sig mu} = T_{nu sig}^l g_{l mu}, as printed" -> Table[(1/2) Sum[gUp[[r, s]] (dd[gDn[[s, m]], n] + dd[gDn[[n, s]], m] - dd[gDn[[m, n]], s] + TL[[n, s, m]] + TL[[m, s, n]]), {s, 4}], {m, 4}, {n, 4}, {r, 4}],
    "opposite sign of the torsion terms" -> Table[(1/2) Sum[gUp[[r, s]] (dd[gDn[[s, m]], n] + dd[gDn[[n, s]], m] - dd[gDn[[m, n]], s] - TL[[n, s, m]] - TL[[m, s, n]]), {s, 4}], {m, 4}, {n, 4}, {r, 4}]|>;
  res = Map[zeroQ[at0[symm - #]] &, readings];
  record["S4-25", "(4.43)", "symmetric part of Gamma = Christoffel symbol + torsion terms (T_{nu sigma mu} + T_{mu sigma nu})",
   Which[res["T_{nu sig mu} = T_{nu sig}^l g_{l mu}, as printed"], "holds as printed",
     res["opposite sign of the torsion terms"], "FAILS as printed; holds after correction", True, "FAILS"],
   "readings: " <> StringRiffle[KeyValueMap[#1 <> " -> " <> ToString[#2] &, res], "; "]];
  record["S4-26", "(4.44)", "skew part (Gamma_mu nu^rho - Gamma_nu mu^rho)/2 = T_mu nu^rho / 2, a tensor",
   "holds (definition)", "the tensor character follows from (4.42), checked in S4-27"]];

Module[{h, Cl, Gam1, Gam2, Gp, y, G, Gi, hp, hpi, Cu, dAp},
  h = randFrame[1]; Cl = randC[];
  y = randMap[];
  (* coordinate case: d_mu = partial_mu, G^mu_nu = partial_nu y^mu; new frame h'_a^mu = G^mu_nu h_a^nu,
     new derivative d'_mu = (G^-1)^nu_mu partial_nu.  Gamma' is computed from the definition with h' *)
  G = Table[dd[y[[m]], n], {m, 4}, {n, 4}]; Gi = invT[G];
  Gam1 = GammaFrom[h, Cl];
  hp = Table[Sum[G[[m, n]] h[[a, n]], {n, 4}], {a, 4}, {m, 4}]; hpi = invT[hp];
  Cu = Table[Sum[Cl[[b, a, f]] eta[[f, e]], {f, 4}], {b, 4}, {a, 4}, {e, 4}];
  dAp[f_, a_] := Sum[h[[a, m]] dd[f, m], {m, 4}];          (* d_a is unchanged: d_a = h_a^mu partial_mu = h'_a^mu d'_mu *)
  Gam2 = truncA@Table[Sum[hpi[[m, b]] hpi[[n, a]] (Sum[Cu[[b, a, e]] hp[[e, r]], {e, 4}] - dAp[hp[[b, r]], a]), {a, 4}, {b, 4}], {m, 4}, {n, 4}, {r, 4}];
  (* printed (4.42): Gamma'_{mu nu}^rho = (G^-1)^beta_nu [ (G^-1)^alpha_mu Gamma_{alpha beta}^gamma G^rho_gamma + G^rho_alpha d_beta (G^-1)^alpha_mu ] *)
  Gp = truncA@Table[Sum[Gi[[b, n]] (Sum[Gi[[a, m]] Gam1[[a, b, c]] G[[r, c]], {a, 4}, {c, 4}] + Sum[G[[r, a]] dd[Gi[[a, m]], b], {a, 4}]), {b, 4}], {m, 4}, {n, 4}, {r, 4}];
  record["S4-27", "(4.42)", "transformation law of Gamma_mu nu^rho under the general coordinate transformation",
   If[zeroQ[at0[Gam2 - Gp]], "holds as printed", "FAILS"], "Gamma' computed from the definition (4.37) with the new frame; exact at x = 0"]];

(* ===== (4.45),(4.46),(4.49)-(4.51) for an ARBITRARY connection ===== *)
Module[{Gam, v, Dv, DDv, comm, R, Tor, rhs, DR, DT, lhs50, rhs50, lhs51, rhs51, alt51},
  Gam = Table[rpoly[2]/3, {4}, {4}, {4}];
  v = Table[rpoly[2], {4}];
  Dv = Table[dd[v[[r]], n] - Sum[Gam[[r, n, s]] v[[s]], {s, 4}], {n, 4}, {r, 4}];        (* D_nu v_rho *)
  DDv = Table[dd[Dv[[n, r]], m] - Sum[Gam[[n, m, s]] Dv[[s, r]] + Gam[[r, m, s]] Dv[[n, s]], {s, 4}], {m, 4}, {n, 4}, {r, 4}];
  comm = Table[DDv[[m, n, r]] - DDv[[n, m, r]], {m, 4}, {n, 4}, {r, 4}];
  R = truncA@Table[dd[Gam[[r, m, s]], n] - dd[Gam[[r, n, s]], m] + Sum[Gam[[r, m, l]] Gam[[l, n, s]] - Gam[[r, n, l]] Gam[[l, m, s]], {l, 4}], {m, 4}, {n, 4}, {r, 4}, {s, 4}];
  Tor = Table[Gam[[m, n, r]] - Gam[[n, m, r]], {m, 4}, {n, 4}, {r, 4}];
  rhs = Table[Sum[R[[m, n, r, s]] v[[s]] + Tor[[m, n, s]] Dv[[s, r]], {s, 4}], {m, 4}, {n, 4}, {r, 4}];
  record["S4-28", "(4.45),(4.46)", "[D_mu,D_nu] v_rho = R_mu nu rho^sigma v_sigma + T_mu nu^sigma D_sigma v_rho with R of (4.46)",
   Which[zeroQ[at0[comm - rhs]], "holds as printed", zeroQ[at0[comm + rhs]], "FAILS: opposite overall sign", True, "FAILS"],
   "arbitrary polynomial connection (not metric); exact at x = 0"];
  DR = Table[dd[R[[m, n, r, s]], l] - Sum[Gam[[m, l, p]] R[[p, n, r, s]] + Gam[[n, l, p]] R[[m, p, r, s]] + Gam[[r, l, p]] R[[m, n, p, s]] - Gam[[p, l, s]] R[[m, n, r, p]], {p, 4}],
     {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];                                               (* D_l R_{m n r}^s *)
  DT = Table[dd[Tor[[m, n, r]], l] - Sum[Gam[[m, l, p]] Tor[[p, n, r]] + Gam[[n, l, p]] Tor[[m, p, r]] - Gam[[p, l, r]] Tor[[m, n, p]], {p, 4}],
     {l, 4}, {m, 4}, {n, 4}, {r, 4}];                                                        (* D_l T_{m n}^r *)
  lhs50 = Table[DR[[l, m, n, r, s]] + DR[[m, n, l, r, s]] + DR[[n, l, m, r, s]], {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];
  rhs50 = Table[-Sum[Tor[[l, m, a]] R[[n, a, r, s]] + Tor[[m, n, a]] R[[l, a, r, s]] + Tor[[n, l, a]] R[[m, a, r, s]], {a, 4}], {l, 4}, {m, 4}, {n, 4}, {r, 4}, {s, 4}];
  record["S4-29", "(4.49),(4.50)", "D_(lambda R_mu nu) rho^sigma = -T_(lambda mu^alpha R_nu) alpha rho^sigma",
   Which[zeroQ[at0[lhs50 - rhs50]], "holds as printed", zeroQ[at0[lhs50 + rhs50]], "FAILS as printed; holds after correction (sign)", True, "FAILS"],
   "cyclic sums over (lambda, mu, nu); arbitrary connection; exact at x = 0"];
  lhs51 = Table[R[[l, m, n, s]] + R[[m, n, l, s]] + R[[n, l, m, s]], {l, 4}, {m, 4}, {n, 4}, {s, 4}];
  rhs51 = Table[-(DT[[l, m, n, s]] + DT[[m, n, l, s]] + DT[[n, l, m, s]]) - Sum[Tor[[l, m, a]] Tor[[n, a, s]] + Tor[[m, n, a]] Tor[[l, a, s]] + Tor[[n, l, a]] Tor[[m, a, s]], {a, 4}], {l, 4}, {m, 4}, {n, 4}, {s, 4}];
  alt51 = -rhs51;
  record["S4-30", "(4.51)", "R_(lambda mu nu)^sigma = -D_(lambda T_mu nu)^sigma - T_(lambda mu^alpha T_nu) alpha^sigma",
   Which[zeroQ[at0[lhs51 - rhs51]], "holds as printed", zeroQ[at0[lhs51 - alt51]], "FAILS as printed; holds after correction (sign)", True, "FAILS"],
   "cyclic sums; arbitrary connection; exact at x = 0"]];

(* ===== (4.47),(4.48): spinor commutator; the coefficient of R gamma^{alpha beta} ===== *)
(* Consistent fields: special gauge gamma_a constant, d_a = h_a^mu partial_mu, a_abc random polynomial
   (antisymmetric in b,c), Gamma_a = (1/2) g a_abc gamma^{bc} (4.15); C_bae from (4.19) with d_a gamma_b = 0.
   factor 2: C_{bae} = 2 g a_{abe} (the correct value, check S4-11); factor 1: Lord's printed C = g a. *)
Module[{sStd, eps, sbar, gU, pairG, gcoup = 3/5, h, hi, a, Gam4, kOf, kCorrect, kPrinted},
  sStd = {IdentityMatrix[2], PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
  eps = {{0, 1}, {-1, 0}}; sbar[m_] := -eps . Transpose[m] . eps;
  gU = Table[ArrayFlatten[{{0, sStd[[c]]}, {sbar[sStd[[c]]], 0}}], {c, 4}];
  pairG = Table[(gU[[b]] . gU[[c]] - gU[[c]] . gU[[b]])/2, {b, 4}, {c, 4}];
  h = randFrame[1]; hi = invT[h];
  a = Table[0, {4}, {4}, {4}];
  Do[a[[i, b, c]] = rpoly[2]/5; a[[i, c, b]] = -a[[i, b, c]], {i, 4}, {b, 1, 3}, {c, b + 1, 4}];
  Gam4 = Table[(1/2) gcoup Sum[a[[i, b, c]] pairG[[b, c]], {b, 4}, {c, 4}], {i, 4}];           (* Gamma_a *)
  kOf[factor_] := Module[{Cl2, GamAff2, GamSp2, F2, R2, gUp, gDn, RL2, gG, comb2, sol2},
    Cl2 = Table[factor gcoup a[[i, b, e]], {b, 4}, {i, 4}, {e, 4}];                 (* C_{b a e} = factor g a_{a b e} *)
    GamAff2 = GammaFrom[h, Cl2];
    GamSp2 = truncA@Table[Sum[hi[[m, i]] Gam4[[i]], {i, 4}], {m, 4}];                       (* Gamma_mu = h^a_mu Gamma_a *)
    F2 = Table[dd[GamSp2[[m]], n] - dd[GamSp2[[n]], m] + GamSp2[[m]] . GamSp2[[n]] - GamSp2[[n]] . GamSp2[[m]], {m, 4}, {n, 4}];
    R2 = truncA@Table[dd[GamAff2[[r, m, s]], n] - dd[GamAff2[[r, n, s]], m] + Sum[GamAff2[[r, m, l]] GamAff2[[l, n, s]] - GamAff2[[r, n, l]] GamAff2[[l, m, s]], {l, 4}], {m, 4}, {n, 4}, {r, 4}, {s, 4}];
    gUp = Table[Sum[h[[c, m]] eta[[c, d]] h[[d, n]], {c, 4}, {d, 4}], {m, 4}, {n, 4}]; gDn = invT[gUp];
    RL2 = Table[Sum[R2[[m, n, r, s]] gDn[[s, t]], {s, 4}], {m, 4}, {n, 4}, {r, 4}, {t, 4}];          (* R_{mu nu alpha beta} *)
    gG = Table[Sum[h[[c, al]] h[[d, be]] pairG[[c, d]], {c, 4}, {d, 4}], {al, 4}, {be, 4}];        (* gamma^{alpha beta} *)
    comb2 = Table[Sum[RL2[[m, n, al, be]] gG[[al, be]], {al, 4}, {be, 4}], {m, 4}, {n, 4}];
    sol2 = Solve[Flatten[at0[F2 - kk comb2]] == 0, kk];
    If[sol2 === {}, "none", kk /. First[sol2]]];
  kCorrect = kOf[2]; kPrinted = kOf[1];
  record["S4-31", "(4.47),(4.48)", "(1/2) R_mu nu alpha beta gamma^{alpha beta} = d_nu Gamma_mu - d_mu Gamma_nu + [Gamma_mu, Gamma_nu]",
   Which[kCorrect === 1/2, "holds as printed (with the corrected C)",
     NumericQ[kCorrect], "FAILS as printed; holds after correction", True, "FAILS"],
   "with C = 2 g a (correct, S4-11) the spinor curvature is k R_{mu nu alpha beta} gamma^{alpha beta} with k = " <> ToString[kCorrect, InputForm] <>
    "; with the printed C = g a: " <> If[kPrinted === "none", "no such k exists", "k = " <> ToString[kPrinted, InputForm]] <>
    ". The commutator (4.47) with its torsion term follows from the definitions as in S4-28"]];

(* ===== (4.26)-(4.29): the identities that let d_a be replaced by D_a in the tensor formulation ===== *)
Module[{sStd, eps, sbar, gU, pairG, g5, Cc, Gam},
  sStd = {IdentityMatrix[2], PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
  eps = {{0, 1}, {-1, 0}}; sbar[m_] := -eps . Transpose[m] . eps;
  gU = Table[ArrayFlatten[{{0, sStd[[c]]}, {sbar[sStd[[c]]], 0}}], {c, 4}];
  pairG = Table[(gU[[b]] . gU[[c]] - gU[[c]] . gU[[b]])/2, {b, 4}, {c, 4}];
  g5 = DiagonalMatrix[{1, 1, -1, -1}]; Cc = ArrayFlatten[{{eps, 0}, {0, -eps}}];
  Gam = Sum[(rq[] + I rq[]) pairG[[b, c]], {b, 4}, {c, 4}];
  record["S4-32", "(4.26)-(4.29)", "D_a gamma^5 = 0 and D_a C = 0 (with D_a gamma_b = 0, D_a eta_ab = 0, D_a e_abcd = 0 they let d_a be replaced by D_a)",
   If[zeroQ[Gam . g5 - g5 . Gam] && zeroQ[Transpose[Gam] . Cc + Cc . Gam], "enabling identities hold", "FAILS"],
   "the remaining step, the flat-space equivalence of the spinor and the tensor forms, belongs to Section 2 and is not re-derived by this program"]];

Export["reports/lord/checks_part2_wolfram.tsv", Prepend[results, {"id", "equation", "what", "verdict", "detail"}], "TSV"];
Print["written reports/lord/checks_part2_wolfram.tsv with ", Length[results], " checks"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN lord_part2_wolfram -->
Execution record of the program `lord_part2_wolfram`:

```
program         lord_part2_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_lord_part2.wls
started (UTC)   2026-12-05T10:30:02Z
run time        17 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    16
output sha256   1ba56cdf4d4e9ef7a8b8fa31fa7ccd567d2a963e1515e43aa4f4eee5f6e71326
```

Complete output of this execution (standard output and error output):

~~~~
S4-18 (4.7a)        holds as printed                                  Jacobi identity: d_(a X_bc)^f + X_(bc^e X_a)e^f = 0 (cyclic sums)
S4-19 (4.34)-(4.36) holds as printed                                  eta_ab = h^mu_a h_{b mu} when g^{mu nu} = h^mu_a h^{a nu}
S4-20 (4.39)        holds as printed                                  Y_mu nu^rho = X_mu nu^rho + (d_mu h^a_nu - d_nu h^a_mu) h_a^rho
S4-21 (4.40),(4.41) holds as printed                                  Y transforms as a tensor under h -> G h if and only if d_rho G^mu_nu - d_nu G^mu_rho = 0
S4-22 (4.37)        holds (definition)                                D_a h_b^rho = d_a h_b^rho - C_ba^rho + Gamma_ba^rho = 0 defines Gamma
S4-23 (4.38)        FAILS as printed; holds after correction          D_a v^mu = d_a v^rho + Gamma_{mu a}^rho v^mu
S4-24 (4.43) text   holds as printed                                  D_mu g_{rho sigma} = 0 follows from (4.34) (with C skew)
S4-25 (4.43)        holds as printed                                  symmetric part of Gamma = Christoffel symbol + torsion terms (T_{nu sigma mu} + T_{mu sigma nu})
S4-26 (4.44)        holds (definition)                                skew part (Gamma_mu nu^rho - Gamma_nu mu^rho)/2 = T_mu nu^rho / 2, a tensor
S4-27 (4.42)        holds as printed                                  transformation law of Gamma_mu nu^rho under the general coordinate transformation
S4-28 (4.45),(4.46) holds as printed                                  [D_mu,D_nu] v_rho = R_mu nu rho^sigma v_sigma + T_mu nu^sigma D_sigma v_rho with R of (4.46)
S4-29 (4.49),(4.50) holds as printed                                  D_(lambda R_mu nu) rho^sigma = -T_(lambda mu^alpha R_nu) alpha rho^sigma
S4-30 (4.51)        FAILS as printed; holds after correction (sign)   R_(lambda mu nu)^sigma = -D_(lambda T_mu nu)^sigma - T_(lambda mu^alpha T_nu) alpha^sigma
S4-31 (4.47),(4.48) FAILS as printed; holds after correction          (1/2) R_mu nu alpha beta gamma^{alpha beta} = d_nu Gamma_mu - d_mu Gamma_nu + [Gamma_mu, Gamma_nu]
S4-32 (4.26)-(4.29) enabling identities hold                          D_a gamma^5 = 0 and D_a C = 0 (with D_a gamma_b = 0, D_a eta_ab = 0, D_a e_abcd = 0 they let d_a be replaced by D_a)
written reports/lord/checks_part2_wolfram.tsv with 15 checks
~~~~
<!-- GQ:END -->

### A.4 The dictionary: the Wolfram program `check_lord_dictionary.wls`

Exact arithmetic with unit bi-quaternions whose coefficients are complex rational numbers. The checks are named D0 to D7
(Section 8).

<!-- GQ:FILE code/wolfram/check_lord_dictionary.wls -->
File `code/wolfram/check_lord_dictionary.wls`:

```
lines    107
bytes    7902
sha256   733531091ff9f4918b1dce4bb24704acf44056816ad8f513b756135906e5f7a7
```

~~~~
(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_lord_dictionary.wls  --  PROJECT gq, item [7](iv)

   The dictionary between (A) Lord's group of the changes of representation
   of the Pauli algebra, made local, and (B) the SL(2,C) of PROJECT gq: the
   unit bi-quaternions g, acting on the space-time M31, on Dirac spinors and
   on the spinor charges of the Lorentz super-loop.  The program checks, in
   exact arithmetic, every statement of the dictionary:

   D1  M_LL is a homomorphism: M(g h) = M(g) M(h); g -> g~ (complex conjugate)
       is an automorphism of the unit bi-quaternions; so g -> S := M(g~) is an
       isomorphism of groups onto SL(2,C) (Lord's group of the S).
   D2  Lord's 4x4 matrix diag(S, (S^dag)^-1) of (1.22),(4.1) equals the gq
       spinor matrix S_LL(g) = diag(M(g~), M(g)).
   D3  Lord's change of representation sigma^mu -> S sigma^mu S^dag is the
       turning of the canonical frame of M31 by g~:  f_mu -> g~ f_mu g~^dag,
       M(f_mu) = sigma_mu  (context M31, Definition 7.11).
   D4  Lord's partner sigmabar^mu = -eps sigma^mu^T eps is the matrix of the
       conjugate point, and transforms as (S^dag)^-1 sigmabar S^-1.
   D5  Lord's gamma^mu (1.9) equal gq's gamma^mu_LL; Lord's gamma^5 = -gamma^ch_LL.
   D6  Lord's Lorentz matrix Lambda of (1.8) for L = M(g~), in terms of gq's
       L_LL (the relation is found by the program and printed).
   D7  On the spinor charges b e4 of the super-loop, the automorphism with
       (g, v = e0) acts on the Weyl isodoublet psi'_LL(b) = E^-1 M(b)^T by M(g):
       the lower (right-handed) block of S_LL(g), which is Lord's (S^dag)^-1.

   Conventions of gq (context M31): M(e0) = sigma0, M(ej) = -i sigma_j;
   a bi-quaternion b = sum xi_p e_p <-> M(b) = xi0 sigma0 - i xi_j sigma_j.
   Exact unit bi-quaternions are built as products of elements
   ((1-z^2)/(1+z^2)) e0 + (2z/(1+z^2)) ej with complex rational z.
   OUTPUT: standard output and reports/lord/dictionary_wolfram.tsv
   RUN:    code/scripts/wolfram_run.sh code/wolfram/check_lord_dictionary.wls   (from the top folder of the repository)
   =========================================================================== *)

SeedRandom[20261205];
results = {};
record[id_, what_, verdict_, detail_] := (AppendTo[results, {id, what, verdict, detail}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 12], what, "  | ", detail]);
zeroQ[x_] := Union[Flatten[{Together[x]}]] === {0};
rq[] := RandomInteger[{-5, 5}]/RandomInteger[{1, 4}];
rc[] := rq[] + I rq[];
dag[m_] := ConjugateTranspose[m];
s0 = IdentityMatrix[2]; sP = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
sStd = Prepend[sP, s0];
eps = {{0, 1}, {-1, 0}};
eta = DiagonalMatrix[{1, -1, -1, -1}];

(* bi-quaternions as coefficient lists {xi0, xi1, xi2, xi3}; product from e_j e_k = -delta_jk e0 + sgn(j,k,l) e_l *)
qmul[{a0_, a1_, a2_, a3_}, {b0_, b1_, b2_, b3_}] := {a0 b0 - a1 b1 - a2 b2 - a3 b3,
   a0 b1 + a1 b0 + a2 b3 - a3 b2, a0 b2 - a1 b3 + a2 b0 + a3 b1, a0 b3 + a1 b2 - a2 b1 + a3 b0};
Mll[{x0_, x1_, x2_, x3_}] := x0 s0 - I (x1 sP[[1]] + x2 sP[[2]] + x3 sP[[3]]);
qbar[{x0_, x1_, x2_, x3_}] := {x0, -x1, -x2, -x3};          (* conjugate *)
qstar[x_] := Conjugate[x];                                   (* complex conjugate: g~ = g* *)
qdag[x_] := Conjugate[qbar[x]];                              (* Hermitian conjugate *)
norm[x_] := Total[x^2];
unit1[z_, axis_] := Module[{v = {(1 - z^2)/(1 + z^2), 0, 0, 0}}, v[[axis + 1]] = 2 z/(1 + z^2); v];
randUnitExact[] := Fold[qmul, {unit1[rc[], 1], unit1[rc[], 2], unit1[rc[], 3], unit1[rc[], 1]}];
blk[a_, b_] := ArrayFlatten[{{a, 0}, {0, b}}];
Sll[g_] := blk[Mll[qstar[g]], Mll[g]];                       (* gq spinor matrix S_LL(g) *)
gammaLL = Table[ArrayFlatten[{{0, sStd[[m]]}, {If[m == 1, s0, -sStd[[m]]], 0}}], {m, 4}];
gammaCh = I gammaLL[[1]] . gammaLL[[2]] . gammaLL[[3]] . gammaLL[[4]];
sbar[m_] := -eps . Transpose[m] . eps;
LordGamma = Table[ArrayFlatten[{{0, sStd[[m]]}, {sbar[sStd[[m]]], 0}}], {m, 4}];
LordG5 = DiagonalMatrix[{1, 1, -1, -1}];
LllC[g_] := Table[(1/2) Tr[sStd[[m]] . Mll[g] . sStd[[n]] . dag[Mll[g]]], {m, 4}, {n, 4}];   (* [L_LL(g)]_{mu nu} *)
lambdaOf[L_] := Module[{K}, K = Table[(1/2) Tr[L . sStd[[n]] . dag[L] . Sum[eta[[r, k]] sbar[sStd[[k]]], {k, 4}]], {n, 4}, {r, 4}];
   Transpose[Inverse[K]]];                                    (* Lambda[[nu, mu]] = Lambda_nu^mu of (1.8) *)

Module[{g = randUnitExact[], h = randUnitExact[], S},
  record["D0", "the random elements are unit bi-quaternions", If[norm[g] == 1 && norm[h] == 1, "verified", "FAILS"], "exact rational coefficients"];
  record["D1", "M(gh) = M(g)M(h); (gh)~ = g~ h~; det M(g~) = 1",
   If[zeroQ[Mll[qmul[g, h]] - Mll[g] . Mll[h]] && zeroQ[qstar[qmul[g, h]] - qmul[qstar[g], qstar[h]]] && Det[Mll[qstar[g]]] == 1, "verified", "FAILS"],
   "so g -> S = M(g~) is a group isomorphism onto SL(2,C)"];
  S = Mll[qstar[g]];
  record["D2", "Lord's diag(S, (S^dag)^-1) = S_LL(g)", If[zeroQ[blk[S, Inverse[dag[S]]] - Sll[g]], "verified", "FAILS"], "with S = M(g~)"];
  Module[{f = {{1, 0, 0, 0}, {0, I, 0, 0}, {0, 0, I, 0}, {0, 0, 0, I}}, turned},
   turned = Table[Mll[qmul[qmul[qstar[g], f[[m]]], qdag[qstar[g]]]], {m, 4}];
   record["D3", "Lord's sigma^mu -> S sigma^mu S^dag is the turning of the canonical frame by g~",
    If[zeroQ[Table[Mll[f[[m]]] - sStd[[m]], {m, 4}]] && zeroQ[turned - Table[S . sStd[[m]] . dag[S], {m, 4}]], "verified", "FAILS"], "M(f_mu) = sigma_mu checked too"];
   record["D4", "sigmabar^mu = M(conjugate of f_mu); it transforms as (S^dag)^-1 sigmabar S^-1",
    If[zeroQ[Table[Mll[qbar[f[[m]]]] - sbar[sStd[[m]]], {m, 4}]] &&
       zeroQ[Table[sbar[S . sStd[[m]] . dag[S]] - Inverse[dag[S]] . sbar[sStd[[m]]] . Inverse[S], {m, 4}]], "verified", "FAILS"], "exact"]];
  record["D5", "Lord's gamma^mu = gq gamma^mu_LL; Lord's gamma^5 = -gamma^ch_LL",
   If[zeroQ[LordGamma - gammaLL] && zeroQ[LordG5 + gammaCh], "verified", "FAILS"], "exact"];
  Module[{Lam = lambdaOf[Mll[qstar[g]]], LL = LllC[g], LLt = LllC[qstar[g]], cands},
   cands = <|"Lambda_nu^mu = [L_LL(g~)]_{mu nu}" -> zeroQ[Lam - Transpose[LLt]],
     "Lambda_nu^mu = [L_LL(g~)]_{nu mu}" -> zeroQ[Lam - LLt],
     "Lambda_nu^mu = [L_LL(g~)^-1]_{mu nu}" -> zeroQ[Lam - Transpose[Inverse[LLt]]],
     "Lambda_nu^mu = [L_LL(g~)^-1]_{nu mu}" -> zeroQ[Lam - Inverse[LLt]],
     "Lambda_nu^mu = [L_LL(g)]_{mu nu}" -> zeroQ[Lam - Transpose[LL]],
     "Lambda_nu^mu = [L_LL(g)^-1]_{nu mu}" -> zeroQ[Lam - Inverse[LL]]|>;
   record["D6", "Lord's Lambda (1.8) for L = M(g~), in terms of gq's L_LL",
    If[Or @@ Values[cands], "found", "FAILS"], "relations that hold: " <> StringRiffle[Keys[Select[cands, TrueQ]], "; "]]];
  Module[{b = {rc[], rc[], rc[], rc[]}, Ell = I PauliMatrix[2], psi},
   psi[x_] := Inverse[Ell] . Transpose[Mll[x]];
   record["D7", "spinor charges: psi'(b gbar) = M(g) psi'(b), the right-handed block of S_LL(g) = Lord's (S^dag)^-1",
    If[zeroQ[psi[qmul[b, qbar[g]]] - Mll[g] . psi[b]] && zeroQ[Mll[g] - Inverse[dag[S]]], "verified", "FAILS"], "exact, random b"]]];

Export["reports/lord/dictionary_wolfram.tsv", Prepend[results, {"id", "what", "verdict", "detail"}], "TSV"];
Print["written reports/lord/dictionary_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN lord_dictionary_wolfram -->
Execution record of the program `lord_dictionary_wolfram`:

```
program         lord_dictionary_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_lord_dictionary.wls
started (UTC)   2026-12-05T10:30:19Z
run time        2 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    9
output sha256   838ae6c5984818a45a9122c4d12e07d53caaeb7092476ede6b8df88c11a9c2ac
```

Complete output of this execution (standard output and error output):

~~~~
D0   verified    the random elements are unit bi-quaternions  | exact rational coefficients
D1   verified    M(gh) = M(g)M(h); (gh)~ = g~ h~; det M(g~) = 1  | so g -> S = M(g~) is a group isomorphism onto SL(2,C)
D2   verified    Lord's diag(S, (S^dag)^-1) = S_LL(g)  | with S = M(g~)
D3   verified    Lord's sigma^mu -> S sigma^mu S^dag is the turning of the canonical frame by g~  | M(f_mu) = sigma_mu checked too
D4   verified    sigmabar^mu = M(conjugate of f_mu); it transforms as (S^dag)^-1 sigmabar S^-1  | exact
D5   verified    Lord's gamma^mu = gq gamma^mu_LL; Lord's gamma^5 = -gamma^ch_LL  | exact
D6   found       Lord's Lambda (1.8) for L = M(g~), in terms of gq's L_LL  | relations that hold: Lambda_nu^mu = [L_LL(g~)^-1]_{nu mu}; Lambda_nu^mu = [L_LL(g)]_{mu nu}
D7   verified    spinor charges: psi'(b gbar) = M(g) psi'(b), the right-handed block of S_LL(g) = Lord's (S^dag)^-1  | exact, random b
written reports/lord/dictionary_wolfram.tsv
~~~~
<!-- GQ:END -->

### A.5 The independent check in Rust: the program `lord_check`

Floating-point arithmetic, with its own types for complex numbers and matrices and derivatives by five-point
differences; it uses nothing but the Rust standard library. The checks are named R1 to R17. It consists of the two files
printed here.

<!-- GQ:FILE code/rust/lord_check/Cargo.toml -->
File `code/rust/lord_check/Cargo.toml`:

```
lines    15
bytes    392
sha256   17bc665ea0aab225747b9aa7f92681117a2bc4e22800597a7789733c75d5bd85
```

~~~~
[package]
name = "lord_check"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, item [7](ii): independent floating-point check of E. A. Lord (1971), Section 4 (standard library only)"
publish = false

[dependencies]

# This crate is its own workspace, so that cargo does not look for a workspace
# in the folders above the repository.
[workspace]

[profile.release]
opt-level = 3
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/lord_check/src/main.rs -->
File `code/rust/lord_check/src/main.rs`:

```
lines    1007
bytes    40979
sha256   a05c4b478a5ecccaa76bee38d510e2b0308707528c806da4992c6a0edfafb558
```

~~~~
//! lord_check -- PROJECT gq, item [7](ii).
//!
//! An INDEPENDENT check, in floating point, of the equations of Section 4 of
//! E. A. Lord, "General relativity from gauge invariance", Proc. Camb. Phil.
//! Soc. 69, 423 (1971).  It repeats, with a different method and a different
//! language, the exact checks of the Wolfram programs
//! code/wolfram/check_lord_part1.wls and check_lord_part2.wls, and must reach
//! the same verdicts.  It shares no code with them.
//!
//! METHOD.  Complex double-precision numbers, written here from scratch (the
//! standard library only, no external crates).  Quantities at a point are
//! random (a fixed seed, so every run is the same).  A first derivative of a
//! field at the point is an independent random matrix inside the set that
//! Lord's definitions allow.  Where fields must vary in space-time, they are
//! polynomials in the coordinates and derivatives are taken by the five-point
//! central difference, which is exact (up to rounding) for polynomials of
//! degree at most 4 and accurate to about 1e-11 for the smooth rational
//! functions that occur.  A relation "holds" if its largest residual (divided
//! by the size of its terms where finite differences are used) is below the
//! tolerance; it "fails" if it is above 1e-3.  Anything in between is
//! reported as "undecided".
//!
//! LORD'S CONVENTIONS (his symbol -> name here): eta = diag(1,-1,-1,-1) -> ETA;
//! sigma^mu = (1, Pauli) -> sigma_std(); sigmabar = -eps sigma^T eps -> sbar();
//! eps = {{0,1},{-1,0}} -> eps(); gamma^mu = {{0,sigma},{sigmabar,0}} -> gam_up();
//! L4 = diag(L, (L^dag)^-1) -> four(); D_a psi = d_a psi - Gamma_a psi;
//! Gamma_a = (1/2) g a_abc gamma^{bc}; Gamma_{mu nu}^rho with nu the derivative
//! index; T_{mu nu}^rho = Gamma_{mu nu}^rho - Gamma_{nu mu}^rho; R as (4.46).
//! In PROJECT gq: g -> g_Lord, C_ba^e -> C^Lord, Gamma_a -> Gamma^Lord, a_abc -> a^Lord.
//!
//! BUILD AND RUN (from code/rust/lord_check):
//!     cargo run --release
//! OUTPUT: standard output, and reports/lord/checks_rust.tsv of the repository
//! (columns: id, equation, verdict, relative_residual, detail).

use std::fmt::Write as _;
use std::ops::{Add, Mul, Neg, Sub};

const TOL: f64 = 1e-8;
const TOL_FD: f64 = 1e-6; // for checks that use finite differences

// ---------------------------------------------------------------- complex numbers
#[derive(Clone, Copy, Debug, PartialEq)]
struct C {
    re: f64,
    im: f64,
}
impl C {
    const fn new(re: f64, im: f64) -> C {
        C { re, im }
    }
    fn r(x: f64) -> C {
        C::new(x, 0.0)
    }
    fn conj(self) -> C {
        C::new(self.re, -self.im)
    }
    fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    fn inv(self) -> C {
        let d = self.re * self.re + self.im * self.im;
        C::new(self.re / d, -self.im / d)
    }
}
impl Add for C {
    type Output = C;
    fn add(self, o: C) -> C {
        C::new(self.re + o.re, self.im + o.im)
    }
}
impl Sub for C {
    type Output = C;
    fn sub(self, o: C) -> C {
        C::new(self.re - o.re, self.im - o.im)
    }
}
impl Mul for C {
    type Output = C;
    fn mul(self, o: C) -> C {
        C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}
impl Neg for C {
    type Output = C;
    fn neg(self) -> C {
        C::new(-self.re, -self.im)
    }
}
const ZERO: C = C::new(0.0, 0.0);
const ONE: C = C::new(1.0, 0.0);
const I: C = C::new(0.0, 1.0);

// ---------------------------------------------------------------- square complex matrices
#[derive(Clone, Debug)]
struct M {
    n: usize,
    a: Vec<C>, // row-major
}
impl M {
    fn zeros(n: usize) -> M {
        M { n, a: vec![ZERO; n * n] }
    }
    fn id(n: usize) -> M {
        let mut m = M::zeros(n);
        for i in 0..n {
            m.a[i * n + i] = ONE;
        }
        m
    }
    fn from(n: usize, v: &[C]) -> M {
        M { n, a: v.to_vec() }
    }
    fn g(&self, i: usize, j: usize) -> C {
        self.a[i * self.n + j]
    }
    fn s(&mut self, i: usize, j: usize, v: C) {
        self.a[i * self.n + j] = v;
    }
    fn mul(&self, o: &M) -> M {
        let n = self.n;
        let mut r = M::zeros(n);
        for i in 0..n {
            for k in 0..n {
                let x = self.g(i, k);
                if x == ZERO {
                    continue;
                }
                for j in 0..n {
                    r.a[i * n + j] = r.a[i * n + j] + x * o.g(k, j);
                }
            }
        }
        r
    }
    fn add(&self, o: &M) -> M {
        M { n: self.n, a: self.a.iter().zip(&o.a).map(|(x, y)| *x + *y).collect() }
    }
    fn sub(&self, o: &M) -> M {
        M { n: self.n, a: self.a.iter().zip(&o.a).map(|(x, y)| *x - *y).collect() }
    }
    fn sc(&self, c: C) -> M {
        M { n: self.n, a: self.a.iter().map(|x| *x * c).collect() }
    }
    fn dag(&self) -> M {
        let n = self.n;
        let mut r = M::zeros(n);
        for i in 0..n {
            for j in 0..n {
                r.s(i, j, self.g(j, i).conj());
            }
        }
        r
    }
    fn tr_(&self) -> M {
        let n = self.n;
        let mut r = M::zeros(n);
        for i in 0..n {
            for j in 0..n {
                r.s(i, j, self.g(j, i));
            }
        }
        r
    }
    fn trace(&self) -> C {
        (0..self.n).fold(ZERO, |s, i| s + self.g(i, i))
    }
    fn maxabs(&self) -> f64 {
        self.a.iter().fold(0.0, |m, x| m.max(x.abs()))
    }
    /// inverse by Gauss-Jordan elimination with partial pivoting
    fn inv(&self) -> M {
        let n = self.n;
        let mut a = self.clone();
        let mut b = M::id(n);
        for c in 0..n {
            let p = (c..n).max_by(|&i, &j| a.g(i, c).abs().partial_cmp(&a.g(j, c).abs()).unwrap()).unwrap();
            for j in 0..n {
                a.a.swap(c * n + j, p * n + j);
                b.a.swap(c * n + j, p * n + j);
            }
            let d = a.g(c, c).inv();
            for j in 0..n {
                a.s(c, j, a.g(c, j) * d);
                b.s(c, j, b.g(c, j) * d);
            }
            for i in 0..n {
                if i != c {
                    let f = a.g(i, c);
                    for j in 0..n {
                        a.s(i, j, a.g(i, j) - f * a.g(c, j));
                        b.s(i, j, b.g(i, j) - f * b.g(c, j));
                    }
                }
            }
        }
        b
    }
}
fn comm(x: &M, y: &M) -> M {
    x.mul(y).sub(&y.mul(x))
}
/// block-diagonal 4x4 matrix diag(a, b) of two 2x2 matrices
fn blk(a: &M, b: &M) -> M {
    let mut m = M::zeros(4);
    for i in 0..2 {
        for j in 0..2 {
            m.s(i, j, a.g(i, j));
            m.s(i + 2, j + 2, b.g(i, j));
        }
    }
    m
}

// ---------------------------------------------------------------- reproducible random numbers
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64* generator
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0 // uniform in [-1, 1)
    }
    fn c(&mut self) -> C {
        C::new(self.f(), self.f())
    }
}

// ---------------------------------------------------------------- Lord's objects
const ETA: [f64; 4] = [1.0, -1.0, -1.0, -1.0];
fn sigma_std() -> [M; 4] {
    [
        M::id(2),
        M::from(2, &[ZERO, ONE, ONE, ZERO]),
        M::from(2, &[ZERO, -I, I, ZERO]),
        M::from(2, &[ONE, ZERO, ZERO, -ONE]),
    ]
}
fn eps() -> M {
    M::from(2, &[ZERO, ONE, -ONE, ZERO])
}
fn sbar(s: &M) -> M {
    eps().mul(&s.tr_()).mul(&eps()).sc(-ONE) // (1.2)
}
fn gam_up(sig: &[M; 4]) -> [M; 4] {
    let mk = |a: usize| {
        let mut m = M::zeros(4);
        let sb = sbar(&sig[a]);
        for i in 0..2 {
            for j in 0..2 {
                m.s(i, j + 2, sig[a].g(i, j));
                m.s(i + 2, j, sb.g(i, j));
            }
        }
        m
    };
    [mk(0), mk(1), mk(2), mk(3)]
}
fn lower(g: &[M; 4]) -> [M; 4] {
    [g[0].sc(C::r(ETA[0])), g[1].sc(C::r(ETA[1])), g[2].sc(C::r(ETA[2])), g[3].sc(C::r(ETA[3]))]
}
/// gamma^{ab} = (gamma^a gamma^b - gamma^b gamma^a)/2
fn pair(g: &[M; 4], a: usize, b: usize) -> M {
    comm(&g[a], &g[b]).sc(C::r(0.5))
}
fn rand_sl2(r: &mut Rng) -> M {
    loop {
        let (a, b, c) = (r.c(), r.c(), r.c());
        if a.abs() > 0.2 {
            let d = (ONE + b * c) * a.inv();
            return M::from(2, &[a, b, c, d]);
        }
    }
}
fn rand_sl2alg(r: &mut Rng) -> M {
    let (p, q, s) = (r.c(), r.c(), r.c());
    M::from(2, &[p, q, s, -p])
}
fn four(l: &M) -> M {
    blk(l, &l.dag().inv())
}
/// a derivative d L4 allowed by L4 = diag(L, (L^dag)^-1): L4 diag(Z, -Z^dag), Z traceless
fn dfour(l4: &M, r: &mut Rng) -> M {
    let z = rand_sl2alg(r);
    l4.mul(&blk(&z, &z.dag().sc(-ONE)))
}
fn conj_sig(s: &M, sig: &[M; 4]) -> [M; 4] {
    let f = |a: usize| s.mul(&sig[a]).mul(&s.dag());
    [f(0), f(1), f(2), f(3)]
}
/// Lambda_nu^mu from (1.8): sum_nu Lambda_nu^mu L sigma^nu L^dag = sigma^mu; returned as lam[nu][mu]
fn lambda_of(l: &M, sig: &[M; 4]) -> [[f64; 4]; 4] {
    // K[nu][rho] = (1/2) tr(L sigma^nu L^dag sigmabar_rho), sigmabar_rho = eta_rho sigmabar^rho
    let mut k = M::zeros(4);
    for nu in 0..4 {
        let x = l.mul(&sig[nu]).mul(&l.dag());
        for rho in 0..4 {
            k.s(nu, rho, x.mul(&sbar(&sig[rho])).trace() * C::r(0.5 * ETA[rho]));
        }
    }
    let ki = k.inv();
    let mut lam = [[0.0; 4]; 4];
    for nu in 0..4 {
        for mu in 0..4 {
            lam[nu][mu] = ki.g(mu, nu).re; // Lambda = (K^-1)^T
        }
    }
    lam
}
fn inv4(m: &[[f64; 4]; 4]) -> [[f64; 4]; 4] {
    let mut x = M::zeros(4);
    for i in 0..4 {
        for j in 0..4 {
            x.s(i, j, C::r(m[i][j]));
        }
    }
    let y = x.inv();
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = y.g(i, j).re;
        }
    }
    r
}

// ---------------------------------------------------------------- reporting
struct Report {
    rows: Vec<(String, String, String, f64, String)>,
}
impl Report {
    fn add(&mut self, id: &str, eq: &str, verdict: &str, res: f64, detail: &str) {
        println!("{:7}{:15}{:44}{:10.2e}  {}", id, eq, verdict, res, detail);
        self.rows.push((id.into(), eq.into(), verdict.into(), res, detail.into()));
    }
}
fn rel(res: f64, scale: f64) -> f64 {
    res / scale.max(1e-300)
}
fn verdict(printed: f64, corrected: Option<f64>, tol: f64) -> String {
    if printed < tol {
        "holds as printed".into()
    } else if printed > 1e-3 {
        match corrected {
            Some(c) if c < tol => "FAILS as printed; holds after correction".into(),
            _ => "FAILS".into(),
        }
    } else {
        "undecided".into()
    }
}

// ---------------------------------------------------------------- polynomial fields in 4 variables
/// a real polynomial of degree <= 2: c0 + c1.x + x.c2.x
#[derive(Clone)]
struct P2 {
    c0: f64,
    c1: [f64; 4],
    c2: [[f64; 4]; 4],
}
impl P2 {
    fn rand(r: &mut Rng, s: f64) -> P2 {
        let mut c2 = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in i..4 {
                c2[i][j] = r.f() * s;
            }
        }
        P2 { c0: r.f() * s, c1: [r.f() * s, r.f() * s, r.f() * s, r.f() * s], c2 }
    }
    fn at(&self, x: &[f64; 4]) -> f64 {
        let mut v = self.c0;
        for i in 0..4 {
            v += self.c1[i] * x[i];
            for j in 0..4 {
                v += self.c2[i][j] * x[i] * x[j];
            }
        }
        v
    }
}
/// five-point central difference of a vector-valued function along coordinate k at the point x
fn d5<F: Fn(&[f64; 4]) -> Vec<f64>>(f: &F, x: &[f64; 4], k: usize, h: f64) -> Vec<f64> {
    let sh = |t: f64| {
        let mut y = *x;
        y[k] += t;
        f(&y)
    };
    let (a, b, c, d) = (sh(-2.0 * h), sh(-h), sh(h), sh(2.0 * h));
    (0..a.len()).map(|i| (a[i] - 8.0 * b[i] + 8.0 * c[i] - d[i]) / (12.0 * h)).collect()
}

fn main() {
    let mut rep = Report { rows: vec![] };
    let mut r = Rng(0x9E3779B97F4A7C15 ^ 19711971);
    let ss = sigma_std();
    let gstd = gam_up(&ss);
    let mv = |m: &M, v: &[C]| -> Vec<C> { (0..4).map(|i| (0..4).fold(ZERO, |s, j| s + m.g(i, j) * v[j])).collect() };

    // ---------------- the restriction on sigma^a(x), and (1.14), (1.16)
    {
        let clifford_res = |g: &[M; 4]| -> f64 {
            let mut res = 0.0_f64;
            for a in 0..4 {
                for b in 0..4 {
                    let e = if a == b { ETA[a] } else { 0.0 };
                    let x = g[a].mul(&g[b]).add(&g[b].mul(&g[a])).sc(C::r(0.5)).sub(&M::id(4).sc(C::r(e)));
                    res = res.max(x.maxabs());
                }
            }
            res
        };
        let s = rand_sl2(&mut r);
        let res = clifford_res(&gam_up(&conj_sig(&s, &ss)));
        let mut hs: Vec<M> = vec![];
        for _ in 0..4 {
            let (p, q, b) = (r.f(), r.f(), r.c());
            hs.push(M::from(2, &[C::r(p), b, b.conj(), C::r(q)]));
        }
        let resh = clifford_res(&gam_up(&[hs[0].clone(), hs[1].clone(), hs[2].clone(), hs[3].clone()]));
        let v = if res < TOL && resh > 1e-3 { "FAILS as stated; holds after restriction" } else { "undecided" };
        rep.add("R1", "(4.2) text", v, resh, &format!("random Hermitian set: Clifford residual {:.2e}; sigma = S sigma_std S^dag: {:.2e}", resh, res));

        let cc = blk(&eps(), &eps().sc(-ONE));
        let mut res = 0.0_f64;
        for a in 0..4 {
            res = res.max(cc.mul(&gstd[a]).mul(&cc.inv()).add(&gstd[a].tr_()).maxabs());
        }
        rep.add("R2", "(1.14)", &verdict(res, None, TOL), res, "C gamma C^-1 = -gamma^T");
        let l = rand_sl2(&mut r);
        let lam = lambda_of(&l, &ss);
        let l4 = four(&l);
        let mut res = 0.0_f64;
        for mu in 0..4 {
            let mut s = M::zeros(4);
            for nu in 0..4 {
                s = s.add(&l4.mul(&gstd[nu]).mul(&l4.inv()).sc(C::r(lam[nu][mu])));
            }
            res = res.max(s.sub(&gstd[mu]).maxabs());
        }
        rep.add("R3", "(1.16)", &verdict(res, None, TOL), res, "Lambda L4 gamma L4^-1 = gamma");
    }

    // ---------------- (4.14): candidate laws for Gamma_a under the Lorentz rotation
    {
        let s = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s, &ss));
        let l0 = rand_sl2(&mut r);
        let li = inv4(&lambda_of(&l0, &ss)); // d'_a = sum_b li[a][b] d_b
        let l4 = four(&s.mul(&l0).mul(&s.inv()));
        let l4i = l4.inv();
        let dl4: Vec<M> = (0..4).map(|_| dfour(&l4, &mut r)).collect();
        let psi: Vec<C> = (0..4).map(|_| r.c()).collect();
        let dpsi: Vec<Vec<C>> = (0..4).map(|_| (0..4).map(|_| r.c()).collect()).collect();
        let gam: Vec<M> = (0..4).map(|_| (0..16).fold(M::zeros(4), |m, k| m.add(&pair(&gu, k / 4, k % 4).sc(r.c())))).collect();
        let lpsi = mv(&l4, &psi);
        let dpsip: Vec<Vec<C>> = (0..4)
            .map(|a| {
                let mut v = vec![ZERO; 4];
                for b in 0..4 {
                    let (t1, t2) = (mv(&dl4[b], &psi), mv(&l4, &dpsi[b]));
                    for i in 0..4 {
                        v[i] = v[i] + (t1[i] + t2[i]) * C::r(li[a][b]);
                    }
                }
                v
            })
            .collect();
        let rhs: Vec<Vec<C>> = (0..4)
            .map(|a| {
                let mut v = vec![ZERO; 4];
                for b in 0..4 {
                    let gp = mv(&gam[b], &psi);
                    let t = mv(&l4, &(0..4).map(|i| dpsi[b][i] - gp[i]).collect::<Vec<C>>());
                    for i in 0..4 {
                        v[i] = v[i] + t[i] * C::r(li[a][b]);
                    }
                }
                v
            })
            .collect();
        let residual = |gp: &Vec<M>| -> f64 {
            let mut m = 0.0_f64;
            for a in 0..4 {
                let t = mv(&gp[a], &lpsi);
                for i in 0..4 {
                    m = m.max((dpsip[a][i] - t[i] - rhs[a][i]).abs());
                }
            }
            m
        };
        let rot = |b: usize| l4.mul(&gam[b]).mul(&l4i);
        let lterm = |b: usize| l4.mul(&l4i.mul(&dl4[b]).mul(&l4i).sc(-ONE)); // L (d_b L^-1)
        let dterm = |b: usize| dl4[b].mul(&l4i); // (d_b L) L^-1
        let sum_li = |a: usize, f: &dyn Fn(usize) -> M| -> M { (0..4).fold(M::zeros(4), |s, b| s.add(&f(b).sc(C::r(li[a][b])))) };
        let printed_old: Vec<M> = (0..4).map(|a| sum_li(a, &rot).add(&lterm(a))).collect();
        let printed_new: Vec<M> = (0..4).map(|a| sum_li(a, &|b| rot(b).add(&lterm(b)))).collect();
        let corrected: Vec<M> = (0..4).map(|a| sum_li(a, &|b| rot(b).add(&dterm(b)))).collect();
        let (r1, r2, r3) = (residual(&printed_old), residual(&printed_new), residual(&corrected));
        rep.add("R4", "(4.14)", &verdict(r1.min(r2), Some(r3), TOL), r1.min(r2),
            &format!("printed (old d_a) {:.2e}; printed (new d'_a) {:.2e}; corrected +(d'_a L)L^-1 {:.2e}", r1, r2, r3));
    }

    // ---------------- (4.31): local change of representation
    {
        let s0 = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s0, &ss));
        let s4 = four(&rand_sl2(&mut r));
        let s4i = s4.inv();
        let ds: Vec<M> = (0..4).map(|_| dfour(&s4, &mut r)).collect();
        let psi: Vec<C> = (0..4).map(|_| r.c()).collect();
        let dpsi: Vec<Vec<C>> = (0..4).map(|_| (0..4).map(|_| r.c()).collect()).collect();
        let gam: Vec<M> = (0..4).map(|_| (0..16).fold(M::zeros(4), |m, k| m.add(&pair(&gu, k / 4, k % 4).sc(r.c())))).collect();
        let res = |sign: f64| -> f64 {
            // sign = +1: corrected +(d S) S^-1 ; sign = -1: printed + S d S^-1 = -(d S) S^-1
            let mut m = 0.0_f64;
            for a in 0..4 {
                let gp = s4.mul(&gam[a]).mul(&s4i).add(&ds[a].mul(&s4i).sc(C::r(sign)));
                let (l1, l2, l3) = (mv(&ds[a], &psi), mv(&s4, &dpsi[a]), mv(&gp, &mv(&s4, &psi)));
                let gpsi = mv(&gam[a], &psi);
                let rhs = mv(&s4, &(0..4).map(|i| dpsi[a][i] - gpsi[i]).collect::<Vec<C>>());
                for i in 0..4 {
                    m = m.max((l1[i] + l2[i] - l3[i] - rhs[i]).abs());
                }
            }
            m
        };
        let (rp, rc) = (res(-1.0), res(1.0));
        rep.add("R5", "(4.31)", &verdict(rp, Some(rc), TOL), rp, &format!("printed +S d_a S^-1 {:.2e}; corrected +(d_a S)S^-1 {:.2e}", rp, rc));
    }

    // ---------------- (4.15) inversion, (4.32) coefficient, (4.19), (4.20), (4.24)
    {
        let gcoup = 1.3;
        let s0 = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s0, &ss));
        let gl = lower(&gu);
        let mut a = [[[ZERO; 4]; 4]; 4]; // a_{abc}, antisymmetric in b, c
        for i in 0..4 {
            for b in 0..4 {
                for c in (b + 1)..4 {
                    let v = r.c();
                    a[i][b][c] = v;
                    a[i][c][b] = -v;
                }
            }
        }
        let gam: Vec<M> = (0..4)
            .map(|i| (0..16).fold(M::zeros(4), |m, k| m.add(&pair(&gu, k / 4, k % 4).sc(a[i][k / 4][k % 4] * C::r(0.5 * gcoup)))))
            .collect();
        let mut res = 0.0_f64;
        for i in 0..4 {
            for d in 0..4 {
                for e in 0..4 {
                    let p = pair(&gl, d, e).mul(&gam[i]).trace() * C::r(-1.0 / (4.0 * gcoup));
                    res = res.max((p - a[i][d][e]).abs());
                }
            }
        }
        rep.add("R6", "(4.15) inv.", &verdict(res, None, TOL), res, "a_ade = -(1/(4g)) tr(gamma_de Gamma_a)");

        // (4.32): with the corrected (4.31), fit c in delta a_ibc = c tr[gamma'_bc (d_i S) S^-1]
        let s4 = four(&rand_sl2(&mut r));
        let s4i = s4.inv();
        let ds: Vec<M> = (0..4).map(|_| dfour(&s4, &mut r)).collect();
        let gln = [s4.mul(&gl[0]).mul(&s4i), s4.mul(&gl[1]).mul(&s4i), s4.mul(&gl[2]).mul(&s4i), s4.mul(&gl[3]).mul(&s4i)];
        let (mut num, mut den) = (ZERO, 0.0);
        let mut pairs_db = vec![];
        for i in 0..4 {
            let gp = s4.mul(&gam[i]).mul(&s4i).add(&ds[i].mul(&s4i));
            for b in 0..4 {
                for c in 0..4 {
                    let delta = pair(&gln, b, c).mul(&gp).trace() * C::r(-1.0 / (4.0 * gcoup)) - a[i][b][c];
                    let basis = pair(&gln, b, c).mul(&ds[i]).mul(&s4i).trace();
                    num = num + delta * basis.conj();
                    den += basis.abs().powi(2);
                    pairs_db.push((delta, basis));
                }
            }
        }
        let cfit = C::new(num.re / den, num.im / den);
        let fit_res = pairs_db.iter().fold(0.0_f64, |m, (d, b)| m.max((*d - cfit * *b).abs()));
        // printed: delta a = -(1/g) tr[gamma (S d S^-1)] = +(1/g) tr[gamma (d S) S^-1]
        let (printed_c, corr_c) = (1.0 / gcoup, -1.0 / (4.0 * gcoup));
        let (rp, rcor) = ((cfit - C::r(printed_c)).abs(), (cfit - C::r(corr_c)).abs().max(fit_res));
        rep.add("R7", "(4.32)", &verdict(rp, Some(rcor), TOL), rp,
            &format!("fitted coefficient of tr[gamma_bc (d_a S)S^-1] = {:.10} {:+.1e}i (fit residual {:.1e}); printed means +1/g = {:.10}; correct -1/(4g) = {:.10}", cfit.re, cfit.im, fit_res, printed_c, corr_c));

        // (4.19), (4.20), (4.24) with d_a gamma_b = [Y_a, gamma_b]
        let y: Vec<M> = (0..4)
            .map(|_| {
                let z = rand_sl2alg(&mut r);
                four(&s0).mul(&blk(&z, &z.dag().sc(-ONE))).mul(&four(&s0).inv())
            })
            .collect();
        let mut csol = [[[ZERO; 4]; 4]; 4]; // [b][a][e] = C_ba^e
        let mut res19 = 0.0_f64;
        for i in 0..4 {
            for b in 0..4 {
                let x = comm(&y[i], &gl[b]).sub(&comm(&gam[i], &gl[b]));
                for e in 0..4 {
                    csol[b][i][e] = x.mul(&gu[e]).trace() * C::r(0.25);
                }
                let recon = (0..4).fold(M::zeros(4), |m, e| m.add(&gl[e].sc(csol[b][i][e])));
                res19 = res19.max(x.sub(&recon).maxabs());
            }
        }
        rep.add("R8", "(4.19)", &verdict(res19, None, TOL), res19, "C chosen so that D_a gamma_b = 0");
        let (mut rp20, mut rc20, mut r24) = (0.0_f64, 0.0_f64, 0.0_f64);
        for b in 0..4 {
            for i in 0..4 {
                for e in 0..4 {
                    let tr = comm(&y[i], &gl[b]).mul(&gu[e]).trace();
                    let ae = a[i][b][e] * C::r(ETA[e]); // a_ib^e
                    rp20 = rp20.max((csol[b][i][e] - (ae * C::r(gcoup) + tr * C::r(0.5))).abs());
                    rc20 = rc20.max((csol[b][i][e] - (ae * C::r(2.0 * gcoup) + tr * C::r(0.25))).abs());
                    r24 = r24.max((csol[b][i][e] * C::r(ETA[e]) + csol[e][i][b] * C::r(ETA[b])).abs());
                }
            }
        }
        rep.add("R9", "(4.20)", &verdict(rp20, Some(rc20), TOL), rp20, &format!("printed g a + (1/2)tr {:.2e}; corrected 2 g a + (1/4)tr {:.2e}", rp20, rc20));
        rep.add("R10", "(4.24)", &verdict(r24, None, TOL), r24, "C_bae = -C_eab");
    }

    // ---------------- (4.21)-(4.23): the non-tensor term under the Lorentz rotation
    {
        let s = rand_sl2(&mut r);
        let gu = gam_up(&conj_sig(&s, &ss));
        let gl = lower(&gu);
        let l0 = rand_sl2(&mut r);
        let li = inv4(&lambda_of(&l0, &ss));
        let l4 = four(&s.mul(&l0).mul(&s.inv()));
        let l4i = l4.inv();
        let dl: Vec<M> = (0..4).map(|_| dfour(&l4, &mut r)).collect();
        let (mut rp, mut rc) = (0.0_f64, 0.0_f64);
        for a in 0..4 {
            for b in 0..4 {
                for e in 0..4 {
                    let gbe = comm(&gl[b], &gu[e]).sc(C::r(0.5));
                    let exact = (0..4).fold(ZERO, |sm, f| sm + comm(&dl[f].mul(&l4i), &gl[b]).mul(&gu[e]).trace() * C::r(0.5 * li[a][f]));
                    let corrected = (0..4).fold(ZERO, |sm, f| sm + gbe.mul(&dl[f]).mul(&l4i).trace() * C::r(li[a][f]));
                    let printed = gbe.mul(&l4.mul(&l4i.mul(&dl[a]).mul(&l4i).sc(-ONE))).trace() * C::r(0.5);
                    rp = rp.max((exact - printed).abs());
                    rc = rc.max((exact - corrected).abs());
                }
            }
        }
        rep.add("R11", "(4.23)", &verdict(rp, Some(rc), TOL), rp, &format!("printed +(1/2)tr[gamma_b^e L d_a L^-1] {:.2e}; corrected (L^-1)_a^f tr[gamma_b^e (d_f L)L^-1] {:.2e}", rp, rc));
    }

    // ---------------- (4.45),(4.46),(4.50),(4.51): an arbitrary quadratic connection (real)
    {
        let gp: Vec<P2> = (0..64).map(|_| P2::rand(&mut r, 0.5)).collect();
        let gam = |x: &[f64; 4]| -> Vec<f64> { gp.iter().map(|p| p.at(x)).collect() }; // index m*16+n*4+r
        let gi = |m: usize, n: usize, rr: usize| m * 16 + n * 4 + rr;
        let h = 1e-2;
        let riem = |x: &[f64; 4]| -> Vec<f64> {
            let g = gam(x);
            let dg: Vec<Vec<f64>> = (0..4).map(|k| d5(&gam, x, k, h)).collect();
            let mut out = vec![0.0; 256];
            for m in 0..4 {
                for n in 0..4 {
                    for rr in 0..4 {
                        for s in 0..4 {
                            let mut v = dg[n][gi(rr, m, s)] - dg[m][gi(rr, n, s)];
                            for l in 0..4 {
                                v += g[gi(rr, m, l)] * g[gi(l, n, s)] - g[gi(rr, n, l)] * g[gi(l, m, s)];
                            }
                            out[m * 64 + n * 16 + rr * 4 + s] = v;
                        }
                    }
                }
            }
            out
        };
        let tor = |x: &[f64; 4]| -> Vec<f64> {
            let g = gam(x);
            let mut out = vec![0.0; 64];
            for m in 0..4 {
                for n in 0..4 {
                    for rr in 0..4 {
                        out[gi(m, n, rr)] = g[gi(m, n, rr)] - g[gi(n, m, rr)];
                    }
                }
            }
            out
        };
        let x0 = [0.0; 4];
        let (g0, rr0, t0) = (gam(&x0), riem(&x0), tor(&x0));
        let vp: Vec<P2> = (0..4).map(|_| P2::rand(&mut r, 0.7)).collect();
        let vfun = |y: &[f64; 4]| -> Vec<f64> { vp.iter().map(|p| p.at(y)).collect() };
        let dv = |x: &[f64; 4]| -> Vec<f64> {
            let g = gam(x);
            let v = vfun(x);
            let mut out = vec![0.0; 16];
            for n in 0..4 {
                let dvn = d5(&vfun, x, n, h);
                for rr in 0..4 {
                    let mut s = dvn[rr];
                    for sg in 0..4 {
                        s -= g[gi(rr, n, sg)] * v[sg];
                    }
                    out[n * 4 + rr] = s;
                }
            }
            out
        };
        let dv0 = dv(&x0);
        let ddv: Vec<Vec<f64>> = (0..4).map(|m| d5(&dv, &x0, m, h)).collect();
        let v0 = vfun(&x0);
        let (mut res, mut scale) = (0.0_f64, 0.0_f64);
        for m in 0..4 {
            for n in 0..4 {
                for rr in 0..4 {
                    let covd = |mm: usize, nn: usize| -> f64 {
                        let mut s = ddv[mm][nn * 4 + rr];
                        for sg in 0..4 {
                            s -= g0[gi(nn, mm, sg)] * dv0[sg * 4 + rr] + g0[gi(rr, mm, sg)] * dv0[nn * 4 + sg];
                        }
                        s
                    };
                    let lhs = covd(m, n) - covd(n, m);
                    let rhs: f64 = (0..4).map(|s| rr0[m * 64 + n * 16 + rr * 4 + s] * v0[s] + t0[gi(m, n, s)] * dv0[s * 4 + rr]).sum();
                    res = res.max((lhs - rhs).abs());
                    scale = scale.max(lhs.abs());
                }
            }
        }
        rep.add("R12", "(4.45),(4.46)", &verdict(rel(res, scale), None, TOL_FD), rel(res, scale), "commutator on a covector, arbitrary connection");
        let dr: Vec<Vec<f64>> = (0..4).map(|l| d5(&riem, &x0, l, h)).collect();
        let dt: Vec<Vec<f64>> = (0..4).map(|l| d5(&tor, &x0, l, h)).collect();
        let ri = |m: usize, n: usize, rr: usize, s: usize| m * 64 + n * 16 + rr * 4 + s;
        let cov_r = |l: usize, m: usize, n: usize, rr: usize, s: usize| -> f64 {
            let mut v = dr[l][ri(m, n, rr, s)];
            for p in 0..4 {
                v -= g0[gi(m, l, p)] * rr0[ri(p, n, rr, s)] + g0[gi(n, l, p)] * rr0[ri(m, p, rr, s)] + g0[gi(rr, l, p)] * rr0[ri(m, n, p, s)]
                    - g0[gi(p, l, s)] * rr0[ri(m, n, rr, p)];
            }
            v
        };
        let cov_t = |l: usize, m: usize, n: usize, rr: usize| -> f64 {
            let mut v = dt[l][gi(m, n, rr)];
            for p in 0..4 {
                v -= g0[gi(m, l, p)] * t0[gi(p, n, rr)] + g0[gi(n, l, p)] * t0[gi(m, p, rr)] - g0[gi(p, l, rr)] * t0[gi(m, n, p)];
            }
            v
        };
        let (mut r50p, mut r50c, mut s50, mut r51p, mut r51c, mut s51) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for l in 0..4 {
            for m in 0..4 {
                for n in 0..4 {
                    for s in 0..4 {
                        for rr in 0..4 {
                            let lhs = cov_r(l, m, n, rr, s) + cov_r(m, n, l, rr, s) + cov_r(n, l, m, rr, s);
                            let tr_: f64 = (0..4)
                                .map(|a| t0[gi(l, m, a)] * rr0[ri(n, a, rr, s)] + t0[gi(m, n, a)] * rr0[ri(l, a, rr, s)] + t0[gi(n, l, a)] * rr0[ri(m, a, rr, s)])
                                .sum();
                            r50p = r50p.max((lhs + tr_).abs());
                            r50c = r50c.max((lhs - tr_).abs());
                            s50 = s50.max(lhs.abs());
                        }
                        let lhs51 = rr0[ri(l, m, n, s)] + rr0[ri(m, n, l, s)] + rr0[ri(n, l, m, s)];
                        let tt: f64 = (0..4)
                            .map(|a| t0[gi(l, m, a)] * t0[gi(n, a, s)] + t0[gi(m, n, a)] * t0[gi(l, a, s)] + t0[gi(n, l, a)] * t0[gi(m, a, s)])
                            .sum();
                        let dts = cov_t(l, m, n, s) + cov_t(m, n, l, s) + cov_t(n, l, m, s);
                        r51p = r51p.max((lhs51 + dts + tt).abs());
                        r51c = r51c.max((lhs51 - dts - tt).abs());
                        s51 = s51.max(lhs51.abs());
                    }
                }
            }
        }
        rep.add("R13", "(4.50)", &verdict(rel(r50p, s50), Some(rel(r50c, s50)), TOL_FD), rel(r50p, s50),
            &format!("printed sign {:.2e}; opposite sign {:.2e}", rel(r50p, s50), rel(r50c, s50)));
        rep.add("R14", "(4.51)", &verdict(rel(r51p, s51), Some(rel(r51c, s51)), TOL_FD), rel(r51p, s51),
            &format!("printed sign {:.2e}; opposite sign {:.2e}", rel(r51p, s51), rel(r51c, s51)));
    }

    // ---------------- (4.43) and (4.48): a frame h(x), and C(x) or a(x); the affine connection of (4.37)
    {
        let hp: Vec<P2> = (0..16).map(|_| P2::rand(&mut r, 0.08)).collect();
        let hmat = |x: &[f64; 4]| -> [[f64; 4]; 4] {
            let mut m = [[0.0; 4]; 4];
            for a in 0..4 {
                for mu in 0..4 {
                    m[a][mu] = (if a == mu { 1.0 } else { 0.0 }) + hp[a * 4 + mu].at(x);
                }
            }
            m
        };
        let hvec = |x: &[f64; 4]| -> Vec<f64> { hmat(x).iter().flatten().copied().collect() };
        let h = 1e-3;
        // Gamma_{mu nu}^rho = h^b_mu h^a_nu (C_ba^e h_e^rho - h_a^l partial_l h_b^rho); c[b*16+a*4+e] = C_{bae}
        let gamma_aff = |x: &[f64; 4], cfun: &dyn Fn(&[f64; 4]) -> Vec<f64>| -> Vec<f64> {
            let hm = hmat(x);
            let hi = inv4(&hm); // hi[mu][a] = h^a_mu
            let dh: Vec<Vec<f64>> = (0..4).map(|l| d5(&hvec, x, l, h)).collect();
            let c = cfun(x);
            let mut out = vec![0.0; 64];
            for m in 0..4 {
                for n in 0..4 {
                    for rr in 0..4 {
                        let mut s = 0.0;
                        for a in 0..4 {
                            for b in 0..4 {
                                let mut inner = 0.0;
                                for e in 0..4 {
                                    inner += c[b * 16 + a * 4 + e] * ETA[e] * hm[e][rr];
                                }
                                for l in 0..4 {
                                    inner -= hm[a][l] * dh[l][b * 4 + rr];
                                }
                                s += hi[m][b] * hi[n][a] * inner;
                            }
                        }
                        out[m * 16 + n * 4 + rr] = s;
                    }
                }
            }
            out
        };
        let cp: Vec<P2> = (0..64).map(|_| P2::rand(&mut r, 0.3)).collect();
        let cfun = |x: &[f64; 4]| -> Vec<f64> {
            let mut c = vec![0.0; 64];
            for b in 0..4 {
                for a in 0..4 {
                    for e in (b + 1)..4 {
                        let v = cp[b * 16 + a * 4 + e].at(x);
                        c[b * 16 + a * 4 + e] = v;
                        c[e * 16 + a * 4 + b] = -v;
                    }
                }
            }
            c
        };
        let x0 = [0.0; 4];
        let g0 = gamma_aff(&x0, &cfun);
        let gdn = |x: &[f64; 4]| -> Vec<f64> {
            let hm = hmat(x);
            let mut gup = [[0.0; 4]; 4];
            for m in 0..4 {
                for n in 0..4 {
                    for a in 0..4 {
                        gup[m][n] += hm[a][m] * ETA[a] * hm[a][n];
                    }
                }
            }
            inv4(&gup).iter().flatten().copied().collect()
        };
        let gd0 = gdn(&x0);
        let dgd: Vec<Vec<f64>> = (0..4).map(|l| d5(&gdn, &x0, l, h)).collect();
        let gup0 = inv4(&{
            let mut m = [[0.0; 4]; 4];
            for i in 0..4 {
                for j in 0..4 {
                    m[i][j] = gd0[i * 4 + j];
                }
            }
            m
        });
        let (mut rc, mut r43, mut r43o, mut sc) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for n in 0..4 {
            for rr in 0..4 {
                for s in 0..4 {
                    let mut v = dgd[n][rr * 4 + s];
                    for l in 0..4 {
                        v -= g0[rr * 16 + n * 4 + l] * gd0[l * 4 + s] + g0[s * 16 + n * 4 + l] * gd0[rr * 4 + l];
                    }
                    rc = rc.max(v.abs());
                }
            }
        }
        let tl = |a: usize, b: usize, c: usize| -> f64 { (0..4).map(|l| (g0[a * 16 + b * 4 + l] - g0[b * 16 + a * 4 + l]) * gd0[l * 4 + c]).sum() };
        for m in 0..4 {
            for n in 0..4 {
                for rr in 0..4 {
                    let sym = 0.5 * (g0[m * 16 + n * 4 + rr] + g0[n * 16 + m * 4 + rr]);
                    let (mut p, mut o) = (0.0, 0.0);
                    for s in 0..4 {
                        let ch = dgd[n][s * 4 + m] + dgd[m][n * 4 + s] - dgd[s][m * 4 + n];
                        p += 0.5 * gup0[rr][s] * (ch + tl(n, s, m) + tl(m, s, n));
                        o += 0.5 * gup0[rr][s] * (ch - tl(n, s, m) - tl(m, s, n));
                    }
                    r43 = r43.max((sym - p).abs());
                    r43o = r43o.max((sym - o).abs());
                    sc = sc.max(sym.abs());
                }
            }
        }
        rep.add("R15", "(4.43) text", &verdict(rc, None, TOL_FD), rc, "D_mu g_{rho sigma} = 0 for C skew");
        rep.add("R16", "(4.43)", &verdict(rel(r43, sc), Some(rel(r43o, sc)), TOL_FD), rel(r43, sc),
            &format!("printed torsion terms {:.2e}; opposite sign {:.2e}", rel(r43, sc), rel(r43o, sc)));

        // (4.48): gamma constant, a(x) random, Gamma_a = (1/2) g a_abc gamma^{bc}, C_{bae} = factor g a_{abe}
        let gcoup = 0.7;
        let ap: Vec<P2> = (0..64).map(|_| P2::rand(&mut r, 0.3)).collect();
        let afun = |x: &[f64; 4]| -> Vec<f64> {
            let mut a = vec![0.0; 64];
            for i in 0..4 {
                for b in 0..4 {
                    for c in (b + 1)..4 {
                        let v = ap[i * 16 + b * 4 + c].at(x);
                        a[i * 16 + b * 4 + c] = v;
                        a[i * 16 + c * 4 + b] = -v;
                    }
                }
            }
            a
        };
        let pairs: Vec<M> = (0..16).map(|k| pair(&gstd, k / 4, k % 4)).collect();
        let gsp = |x: &[f64; 4]| -> Vec<f64> {
            let a = afun(x);
            let hi = inv4(&hmat(x));
            let mut out = vec![0.0; 4 * 32];
            for mu in 0..4 {
                let mut m = M::zeros(4);
                for i in 0..4 {
                    let gi_ = (0..16).fold(M::zeros(4), |acc, k| acc.add(&pairs[k].sc(C::r(0.5 * gcoup * a[i * 16 + k]))));
                    m = m.add(&gi_.sc(C::r(hi[mu][i])));
                }
                for k in 0..16 {
                    out[mu * 32 + 2 * k] = m.a[k].re;
                    out[mu * 32 + 2 * k + 1] = m.a[k].im;
                }
            }
            out
        };
        let tomat = |v: &[f64], mu: usize| -> M { M { n: 4, a: (0..16).map(|k| C::new(v[mu * 32 + 2 * k], v[mu * 32 + 2 * k + 1])).collect() } };
        let gs0 = gsp(&x0);
        let dgs: Vec<Vec<f64>> = (0..4).map(|l| d5(&gsp, &x0, l, h)).collect();
        let fmn = |m: usize, n: usize| -> M { tomat(&dgs[n], m).sub(&tomat(&dgs[m], n)).add(&comm(&tomat(&gs0, m), &tomat(&gs0, n))) };
        let hm0 = hmat(&x0);
        let kfit = |factor: f64| -> (f64, f64) {
            let cf = |x: &[f64; 4]| -> Vec<f64> {
                let a = afun(x);
                let mut c = vec![0.0; 64];
                for b in 0..4 {
                    for i in 0..4 {
                        for e in 0..4 {
                            c[b * 16 + i * 4 + e] = factor * gcoup * a[i * 16 + b * 4 + e];
                        }
                    }
                }
                c
            };
            let gaff = |x: &[f64; 4]| gamma_aff(x, &cf);
            let ga0 = gaff(&x0);
            let dga: Vec<Vec<f64>> = (0..4).map(|l| d5(&gaff, &x0, l, h)).collect();
            let (mut num, mut den) = (0.0, 0.0);
            let mut terms = vec![];
            for m in 0..4 {
                for n in 0..4 {
                    let mut comb = M::zeros(4);
                    for al in 0..4 {
                        for be in 0..4 {
                            let mut rl = 0.0;
                            for s in 0..4 {
                                let mut rv = dga[n][al * 16 + m * 4 + s] - dga[m][al * 16 + n * 4 + s];
                                for l in 0..4 {
                                    rv += ga0[al * 16 + m * 4 + l] * ga0[l * 16 + n * 4 + s] - ga0[al * 16 + n * 4 + l] * ga0[l * 16 + m * 4 + s];
                                }
                                rl += rv * gd0[s * 4 + be];
                            }
                            let gab = (0..16).fold(M::zeros(4), |acc, k| acc.add(&pairs[k].sc(C::r(hm0[k / 4][al] * hm0[k % 4][be]))));
                            comb = comb.add(&gab.sc(C::r(rl)));
                        }
                    }
                    let f = fmn(m, n);
                    for k in 0..16 {
                        num += f.a[k].re * comb.a[k].re + f.a[k].im * comb.a[k].im;
                        den += comb.a[k].abs().powi(2);
                    }
                    terms.push((f, comb));
                }
            }
            let k = num / den;
            let res = terms.iter().fold(0.0_f64, |mx, (f, c)| mx.max(f.sub(&c.sc(C::r(k))).maxabs()));
            let scale = terms.iter().fold(0.0_f64, |mx, (f, _)| mx.max(f.maxabs()));
            (k, res / scale)
        };
        let (kc, rcor) = kfit(2.0);
        let (kp, rpr) = kfit(1.0);
        let v = if rcor < TOL_FD && (kc - 0.5).abs() > 1e-3 {
            "FAILS as printed; holds after correction"
        } else if rcor < TOL_FD {
            "holds as printed"
        } else {
            "undecided"
        };
        rep.add("R17", "(4.48)", v, (kc - 0.5).abs(),
            &format!("with C = 2 g a: best k = {:.10} (relative residual {:.1e}); with the printed C = g a: best k = {:.6}, relative residual {:.2e} (no exact k)", kc, rcor, kp, rpr));
    }

    // ---------------- write the table
    let mut out = String::from("id\tequation\tverdict\trelative_residual\tdetail\n");
    for (id, eq, v, res, d) in &rep.rows {
        let _ = writeln!(out, "{}\t{}\t{}\t{:.3e}\t{}", id, eq, v, res, d);
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/lord/checks_rust.tsv");
    std::fs::write(path, out).expect("cannot write the report");
    println!("written reports/lord/checks_rust.tsv with {} checks", rep.rows.len());
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN lord_check_rust -->
Execution record of the program `lord_check_rust`:

```
program         lord_check_rust
language        Rust
command         cd code/rust/lord_check && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T10:30:21Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    18
output sha256   f2e53e90c059026d3989b95165b8cce7f1938460d600d9ef09dcb9157f5f3a4f
```

Complete output of this execution (standard output and error output):

~~~~
R1     (4.2) text     FAILS as stated; holds after restriction        1.03e0  random Hermitian set: Clifford residual 1.03e0; sigma = S sigma_std S^dag: 2.22e-16
R2     (1.14)         holds as printed                                0.00e0  C gamma C^-1 = -gamma^T
R3     (1.16)         holds as printed                              8.65e-16  Lambda L4 gamma L4^-1 = gamma
R4     (4.14)         FAILS as printed; holds after correction        9.11e1  printed (old d_a) 9.11e1; printed (new d'_a) 1.80e2; corrected +(d'_a L)L^-1 2.06e-11
R5     (4.31)         FAILS as printed; holds after correction        7.37e0  printed +S d_a S^-1 7.37e0; corrected +(d_a S)S^-1 1.07e-14
R6     (4.15) inv.    holds as printed                              4.97e-16  a_ade = -(1/(4g)) tr(gamma_de Gamma_a)
R7     (4.32)         FAILS as printed; holds after correction       9.62e-1  fitted coefficient of tr[gamma_bc (d_a S)S^-1] = -0.1923076923 +8.8e-17i (fit residual 1.1e-15); printed means +1/g = 0.7692307692; correct -1/(4g) = -0.1923076923
R8     (4.19)         holds as printed                              1.99e-15  C chosen so that D_a gamma_b = 0
R9     (4.20)         FAILS as printed; holds after correction        2.71e0  printed g a + (1/2)tr 2.71e0; corrected 2 g a + (1/4)tr 1.90e-15
R10    (4.24)         holds as printed                              1.26e-15  C_bae = -C_eab
R11    (4.23)         FAILS as printed; holds after correction        8.69e1  printed +(1/2)tr[gamma_b^e L d_a L^-1] 8.69e1; corrected (L^-1)_a^f tr[gamma_b^e (d_f L)L^-1] 9.58e-14
R12    (4.45),(4.46)  holds as printed                              2.35e-13  commutator on a covector, arbitrary connection
R13    (4.50)         holds as printed                              4.55e-13  printed sign 4.55e-13; opposite sign 2.00e0
R14    (4.51)         FAILS as printed; holds after correction        2.00e0  printed sign 2.00e0; opposite sign 8.71e-15
R15    (4.43) text    holds as printed                              3.28e-13  D_mu g_{rho sigma} = 0 for C skew
R16    (4.43)         holds as printed                              5.75e-13  printed torsion terms 5.75e-13; opposite sign 2.13e0
R17    (4.48)         FAILS as printed; holds after correction       2.50e-1  with C = 2 g a: best k = 0.2500000000 (relative residual 2.5e-12); with the printed C = g a: best k = 0.492588, relative residual 7.10e-2 (no exact k)
written reports/lord/checks_rust.tsv with 17 checks
~~~~
<!-- GQ:END -->
