# The dark spinor, its gauge group, its potential, and the two symmetry breakings
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 6

## 0. What this document is

This document answers items [1], [2] and [3] of the task of PROJECT gq. It defines a new fermion field, the *dark
spinor*; chooses a gauge group for it, the product of a compact group and of a non-compact group that contains the
Poincare group; chooses a self-interaction potential; shows by three independent programs that this potential breaks the
symmetry spontaneously; identifies the new gauge boson that survives, the *zeugon*; and shows which pair of dark spinors
the zeugon attracts. The condensation of these pairs into a superfluid, the coupling to gravity and the questions of dark
matter and dark energy are not treated in this document; Section 9 says plainly what is established here and what is
not. Every symbol used is defined in Section 1. The complete source code of every program whose result is quoted, the
command that runs it and its complete output are printed in Appendix A.

## 1. Symbols and words

**Units.** $c=\hbar=1$. Masses, energies and momenta are measured in units of the momentum cutoff $\mathsf k_{\max}$ (Section 5).

**Indices.** $\mu,\nu=0,1,2,3$ label the coordinates $x^\mu$ of space-time, with the Minkowski metric
$\eta_{\mu\nu}={\rm diag}(1,-1,-1,-1)$; $j=1,2,3$ labels the directions of space; $\iota=1,2,3$ labels the three directions of
dark isospin. A repeated index is summed.

**Matrices.** $1_n$ is the $n\times n$ unit matrix; $X^{\mathsf T}$ the transpose; $X^\dagger$ the Hermitian conjugate;
$X\otimes Y$ the Kronecker product, with the index of $X$ running slower. The Pauli matrices are
$\sigma_0=1_2$, $\sigma_1=\begin{pmatrix}0&1\\1&0\end{pmatrix}$, $\sigma_2=\begin{pmatrix}0&-i\\i&0\end{pmatrix}$, $\sigma_3=\begin{pmatrix}1&0\\0&-1\end{pmatrix}$;
written $\tau_\iota$ they act on a dark-isospin index. $\mathsf E_{\rm LL}=\begin{pmatrix}0&1\\-1&0\end{pmatrix}$.

**Dirac matrices** (chiral basis):
$\gamma^0_{\rm LL}=\begin{pmatrix}0&\sigma_0\\\sigma_0&0\end{pmatrix}$, $\gamma^j_{\rm LL}=\begin{pmatrix}0&\sigma_j\\-\sigma_j&0\end{pmatrix}$, with
$\gamma^\mu_{\rm LL}\gamma^\nu_{\rm LL}+\gamma^\nu_{\rm LL}\gamma^\mu_{\rm LL}=2\eta^{\mu\nu}1_4$. The *chirality matrix* is
$\gamma^{\rm ch}_{\rm LL}=i\gamma^0_{\rm LL}\gamma^1_{\rm LL}\gamma^2_{\rm LL}\gamma^3_{\rm LL}={\rm diag}(-1,-1,1,1)$. The *charge-conjugation matrix* is
$C_{\rm LL}=i\gamma^2_{\rm LL}\gamma^0_{\rm LL}$, and the *pairing matrix* is $\mathsf{Sing}=C_{\rm LL}\gamma^{\rm ch}_{\rm LL}=-{\rm diag}(\mathsf E_{\rm LL},\mathsf E_{\rm LL})$.

**Words.** A *Dirac spinor* is a column of four complex numbers on which a Lorentz transformation acts by a fixed
$4\times4$ matrix (written $\mathsf S_{\rm LL}$ below). A *Grassmann* (anticommuting) quantity obeys $ab=-ba$. A *gauge group* is a
group of transformations of the fields whose parameters may depend on the point of space-time; keeping the theory
unchanged under it requires a *gauge field* (a vector field) for each generator of the group, and the
*gauge-covariant derivative* is the derivative completed by these fields so that it transforms like the field itself. A
group is *compact* if its parameters range over a bounded closed set (as the angles of rotations do), and non-compact
otherwise (as the rapidities of boosts). *Spontaneous symmetry breaking*: the equations have a symmetry that their state of
lowest energy (the vacuum) does not have. An *order parameter* is a quantity that vanishes in the symmetric state and not
in the broken one. A *Goldstone mode* is the massless excitation that appears for each broken continuous symmetry; in a
gauge theory it is absorbed by the gauge field of the broken generator, which becomes massive (the *Higgs mechanism*). A
*custodial symmetry* is a symmetry that survives the breaking and thereby protects a relation among masses; the best
known example is the approximate ${\rm SU}(2)$ of the Standard Model that keeps the ratio of the W and Z masses fixed. A
*mean field* treatment replaces a product of field operators by its average value.

**Symbols of the dark sector.**

| symbol | meaning |
|:--|:--|
| $\hat\Psi_{\rm ds}$ | the dark spinor (Section 2); $\bar{\hat\Psi}_{\rm ds}=\hat\Psi_{\rm ds}^\dagger(\gamma^0_{\rm LL}\otimes1_2)$ |
| $\hat\psi^{(+)}_{\rm ds}$, $\hat\psi^{(-)}_{\rm ds}$ | its two members, with third dark-isospin component $+\tfrac12$ and $-\tfrac12$ |
| $G_{\rm gq}=G_{\rm cg}\times G_{\rm ncg}$ | the gauge group of gq: compact part times non-compact part |
| $G_{\rm XXX}$ | the part of the gauge group that the task calls XXX, defined by $G_{\rm gq}={\rm SL}(2,\mathbb C)\ltimes G_{\rm XXX}$ (a semidirect product in which ${\rm SL}(2,\mathbb C)$ acts on $G_{\rm XXX}$); it is $\mathbb R^{3,1}\times{\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}$, the translations together with the compact group (Section 3) |
| ${\rm SU}(2)_{\rm I}$, ${\rm U}(1)_{\rm N}$ | dark isospin; dark fermion number |
| $T^\iota_{\rm I}=1_4\otimes\tfrac12\tau_\iota$ | generators of dark isospin |
| $N_{\rm f}$ | dark fermion number ($+1$ on $\hat\Psi_{\rm ds}$) |
| $g_{\rm I}$, $g_{\rm N}$ | the two gauge couplings (pure numbers) |
| $\mathcal Y^\iota_\mu$, $\mathcal B_\mu$ | gauge fields of ${\rm SU}(2)_{\rm I}$ and of ${\rm U}(1)_{\rm N}$; $\mathcal Y^\iota_{\mu\nu}$, $\mathcal B_{\mu\nu}$ their field strengths |
| $\mathcal Z_\mu=\mathcal Y^3_\mu$ | the zeugon |
| ${\rm U}(1)_{\rm cust}$ | the subgroup of ${\rm SU}(2)_{\rm I}$ generated by $T^3_{\rm I}$ |
| $V_{\rm ds}$, $m_{\rm ds}$, $G_{\rm P}$ | the potential, its mass parameter, its quartic coupling (dimension mass$^{-2}$) |
| $\Upsilon^\iota$, $\upsilon$, $\upsilon_\star$ | the order parameter of the first breaking, its magnitude, its value at the minimum |
| $m_\star$ | mass of the dark spinor after the first breaking |
| $\mathsf k_{\max}$ | momentum cutoff |
| $G_{\rm crit}$ | critical value of $G_{\rm P}$ |
| $f$ | decay constant of the first breaking (Section 5.4) |
| $m_{\mathcal Y}$, $m_{\mathcal Z}$, $m_{\mathcal B}$ | masses of $\mathcal Y^{1,2}_\mu$, of the zeugon, of $\mathcal B_\mu$ |
| $\hat{\mathcal K}$ | the pair operator (Section 6) |
| $\alpha_{\rm g}$ | the real parameter (or function) of a phase transformation |
| $\mathbf g$, $\tilde{\mathbf g}$, $\mathbf e_0$; $M_{\rm LL}(\mathbf g)$ | a unit bi-quaternion, its complex conjugate, the identity; the complex $2\times2$ matrix of determinant 1 that belongs to $\mathbf g$ (Section 3) |
| $\mathsf L_{\rm LL}(\mathbf g)$, $\mathsf S_{\rm LL}(\mathbf g)$ | the Lorentz matrix of $\mathbf g$; its $4\times4$ matrix on Dirac spinors, ${\rm diag}(M_{\rm LL}(\tilde{\mathbf g}),M_{\rm LL}(\mathbf g))$ |
| $(\mathbf g,\mathsf a,\mathsf U)$ | an element of the gauge group: a unit bi-quaternion, a translation $\mathsf a^\mu$, a unitary matrix $\mathsf U$ of the compact group (Section 3) |
| $S_{\rm Lord}$ | the complex $2\times2$ matrix of determinant 1 of Lord's changes of representation (Section 3) |
| $P_\iota$ | the pseudoscalar densities $\bar\Psi_{\rm ds}i\gamma^{\rm ch}_{\rm LL}\tau_\iota\Psi_{\rm ds}$ of the potential (Section 4) |
| $\zeta$ | a two-component spinor, with the components $\zeta_\uparrow$, $\zeta_\downarrow$ (Section 6) |

## 2. Item [1]: the dark spinor

**Definition.** The *dark spinor* $\hat\Psi_{\rm ds}(x)$ is a quantized field on the space-time M31 (flat Minkowski space-time)
with eight components
$$\hat\Psi_{\rm ds}=\hat\psi^{(+)}_{\rm ds}\otimes\begin{pmatrix}1\\0\end{pmatrix}+\hat\psi^{(-)}_{\rm ds}\otimes\begin{pmatrix}0\\1\end{pmatrix},$$
where each of $\hat\psi^{(+)}_{\rm ds}$ and $\hat\psi^{(-)}_{\rm ds}$ is a four-component Dirac spinor field. Its components are
anticommuting operators: at equal times,
$$\{\hat\Psi_{{\rm ds},a}(t,\vec x),\hat\Psi^\dagger_{{\rm ds},b}(t,\vec y)\}=\delta_{ab}\,\delta^3(\vec x-\vec y),\qquad
\{\hat\Psi_{{\rm ds},a}(t,\vec x),\hat\Psi_{{\rm ds},b}(t,\vec y)\}=0,$$
with $a,b=1,\dots,8$, $\{X,Y\}=XY+YX$, $\delta_{ab}$ the Kronecker symbol and $\delta^3$ the delta function. In functional
integrals the same field without the hat, $\Psi_{\rm ds}$, is a field of Grassmann numbers.

**Why eight components.** The task asks for a four-component fermion spinor field that carries new charges of new gauge
interactions. A non-abelian compact gauge group needs a multiplet; the smallest is a doublet. The dark spinor is therefore
a four-component Dirac spinor that carries, in addition, a two-valued label of *dark isospin*. This is also the structure
that the author's Lorentz super-loop provides: its eight spinor charges form a doublet of an ${\rm SU}(2)$ of two-component
spinors (the author's identification of these charges with anticommuting Dirac fields is a hypothesis, not a theorem).

**Example.** In the basis in which the mass matrix of the dark spinor is the ordinary mass $m_\star$ (Section 5.4), a
particle of the member $(+)$, at rest, with spin up along $x^3$, has the wave function
$\tfrac1{\sqrt2}(1,0,1,0)^{\mathsf T}\otimes(1,0)^{\mathsf T}e^{-im_\star t}$: the first factor is a Dirac spinor at rest (equal left-handed
and right-handed parts), the second says that it is the member $(+)$.

**No Standard-Model charge.** $\hat\Psi_{\rm ds}$ is, by definition, a singlet of the gauge group
${\rm SU}(3)\times{\rm SU}(2)\times{\rm U}(1)$ of the Standard Model: it has no electric charge, no weak isospin, no hypercharge and no
colour, and no term of the Lagrangian of gq couples it to a Standard-Model field. It interacts only through gravitation and
through the dark gauge fields $\mathcal Y^\iota_\mu$ and $\mathcal B_\mu$. "Dark isospin" has nothing to do with the weak isospin of
the Standard Model; the name only says that the group is an ${\rm SU}(2)$ acting on a doublet.

## 3. Item [2]: the gauge group

**The choice.**
$$G_{\rm gq}=G_{\rm cg}\times G_{\rm ncg},\qquad G_{\rm cg}={\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N},\qquad G_{\rm ncg}={\rm ISL}(2,\mathbb C)={\rm SL}(2,\mathbb C)\ltimes\mathbb R^{3,1}.$$

**The compact part.** ${\rm SU}(2)_{\rm I}$ acts on the dark-isospin index, $\hat\Psi_{\rm ds}\mapsto(1_4\otimes\mathsf U)\hat\Psi_{\rm ds}$ with
$\mathsf U$ a unitary $2\times2$ matrix of determinant 1; ${\rm U}(1)_{\rm N}$ multiplies $\hat\Psi_{\rm ds}$ by a phase
$e^{i\alpha_{\rm g}}$. Both are compact.

**The non-compact part.** An element of ${\rm SL}(2,\mathbb C)$ is written $M_{\rm LL}(\mathbf g)$: the complex $2\times2$ matrix of
determinant 1 that belongs to a *unit bi-quaternion* $\mathbf g$ (a quaternion with complex coefficients and norm 1; for this
document it is enough to know that $M_{\rm LL}(\mathbf g)$ runs once over all complex $2\times2$ matrices of determinant 1 as $\mathbf g$
runs over the unit bi-quaternions, that $M_{\rm LL}(\mathbf g_1\mathbf g_2)=M_{\rm LL}(\mathbf g_1)M_{\rm LL}(\mathbf g_2)$, and that $\tilde{\mathbf g}$ denotes the unit
bi-quaternion with $M_{\rm LL}(\tilde{\mathbf g})=(M_{\rm LL}(\mathbf g)^\dagger)^{-1}$). ${\rm ISL}(2,\mathbb C)$ is the set of pairs $(\mathbf g,\mathsf a)$ of such an element
and a translation $\mathsf a^\mu$, with the product $(\mathbf g_1,\mathsf a_1)(\mathbf g_2,\mathsf a_2)=(\mathbf g_1\mathbf g_2,\mathsf L_{\rm LL}(\mathbf g_1)\mathsf a_2+\mathsf a_1)$, where
$\mathsf L_{\rm LL}(\mathbf g)$ is the Lorentz matrix of $\mathbf g$, with the entries $\tfrac12{\rm tr}(\sigma_\mu M_{\rm LL}(\mathbf g)\sigma_\nu M_{\rm LL}(\mathbf g)^\dagger)$ in row $\mu$ and
column $\nu$. It is the covering group of the Poincare group (it covers the connected Poincare group twice, $\mathbf g$ and
$-\mathbf g$ giving the same Lorentz matrix); it is non-compact (boosts, translations) and has no faithful unitary
representation of finite dimension, which is what "non-unitary" means here: on the dark spinor a boost acts by the
non-unitary matrix $\mathsf S_{\rm LL}(\mathbf g)\otimes1_2$ with $\mathsf S_{\rm LL}(\mathbf g)={\rm diag}\big(M_{\rm LL}(\tilde{\mathbf g}),M_{\rm LL}(\mathbf g)\big)$.

**The factor that the task calls XXX.** The author of the task splits the gauge group into the Lorentz group and the
rest: the whole gauge group is ${\rm SL}(2,\mathbb C)$ combined, as a semidirect product, with a group that he calls XXX. For the
group chosen here this fixes XXX (check X1, with exact numbers). Write an element of $G_{\rm gq}$ as a triple
$(\mathbf g,\mathsf a,\mathsf U)$, with $(\mathbf g,\mathsf a)$ in ${\rm ISL}(2,\mathbb C)$ and $\mathsf U$ a unitary $2\times2$ matrix of the compact group (a matrix of
${\rm SU}(2)_{\rm I}$ times a phase of ${\rm U}(1)_{\rm N}$); the product is
$(\mathbf g_1,\mathsf a_1,\mathsf U_1)(\mathbf g_2,\mathsf a_2,\mathsf U_2)=(\mathbf g_1\mathbf g_2,\ \mathsf L_{\rm LL}(\mathbf g_1)\mathsf a_2+\mathsf a_1,\ \mathsf U_1\mathsf U_2)$.
Write $\mathbf e_0$ for the identity of the unit bi-quaternions. Then (a) the triples $(\mathbf e_0,\mathsf a,\mathsf U)$ form a normal subgroup;
(b) every element is, in exactly one way, a product $(\mathbf e_0,\mathsf a,\mathsf U)(\mathbf g,0,1)$; (c) ${\rm SL}(2,\mathbb C)$ acts on that subgroup
by $(\mathbf e_0,\mathsf a,\mathsf U)\mapsto(\mathbf e_0,\mathsf L_{\rm LL}(\mathbf g)\mathsf a,\mathsf U)$. Hence
$$G_{\rm gq}={\rm SL}(2,\mathbb C)\ltimes G_{\rm XXX},\qquad G_{\rm XXX}=\mathbb R^{3,1}\times{\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}:$$
XXX is the group of the translations together with the compact group, and it is the factor on which the other acts.
(d) ${\rm SL}(2,\mathbb C)$ itself is not a normal subgroup of $G_{\rm gq}$, so the quotient $G_{\rm gq}/{\rm SL}(2,\mathbb C)$ is a set of cosets and not
a group; each coset contains exactly one element of $G_{\rm XXX}$. The gauge fields of XXX are the gauge field of the
translations and the gauge fields $\mathcal Y^\iota_\mu$, $\mathcal B_\mu$ of the compact group.

**Its relation to the gauge theory of gravitation of E. A. Lord.** Lord (1971) obtained general relativity by making
local the group that he calls the *changes of representation of the Pauli algebra*: the replacements
$\sigma_\mu\mapsto S_{\rm Lord}\sigma_\mu S_{\rm Lord}^\dagger$ of the four Pauli matrices by a complex $2\times2$ matrix $S_{\rm Lord}$ of determinant 1, which
act on a Dirac spinor by the matrix ${\rm diag}(S_{\rm Lord},(S_{\rm Lord}^\dagger)^{-1})$. Comparison with $\mathsf S_{\rm LL}(\mathbf g)$ shows that this is the
Lorentz part ${\rm SL}(2,\mathbb C)$ of $G_{\rm ncg}$, with Lord's matrix $S_{\rm Lord}$ equal to the upper block $M_{\rm LL}(\tilde{\mathbf g})$ of $\mathsf S_{\rm LL}(\mathbf g)$. The gauge fields of
$G_{\rm ncg}$ are the fields of gravitation: the spin connection for ${\rm SL}(2,\mathbb C)$ and, for the translations, a field that
together with the spin connection builds the tetrad. In this document space-time is flat: these fields have their trivial
values (zero spin connection, unit tetrad) and do not appear in the formulas.

**Why this group and not a larger one.** The task mentions ${\rm SU}(2,2)$ as a possible non-compact group. ${\rm ISL}(2,\mathbb C)$ is
the smallest group that contains (the covering of) the Poincare group, so nothing is added that the task does not ask
for; a gauge theory of it is the Einstein-Cartan theory, for which the coupling to a Dirac field is known completely.
${\rm SU}(2,2)$ would add dilatations and special conformal transformations, which a massive, self-interacting dark spinor
breaks explicitly. If no viable identification of dark matter and dark energy is found with the present choice, the task
prescribes a new choice; ${\rm SU}(2,2)$ is then the first candidate.

**The Lagrangian in flat space-time.**
$$\mathcal L=\bar{\hat\Psi}_{\rm ds}\,i\gamma^\mu_{\rm LL}\mathcal D_\mu\hat\Psi_{\rm ds}-V_{\rm ds}-\tfrac14\mathcal Y^\iota_{\mu\nu}\mathcal Y^{\iota\,\mu\nu}-\tfrac14\mathcal B_{\mu\nu}\mathcal B^{\mu\nu},\qquad
\mathcal D_\mu=\partial_\mu-ig_{\rm I}\mathcal Y^\iota_\mu T^\iota_{\rm I}-ig_{\rm N}\mathcal B_\mu,$$
with $\partial_\mu=\partial/\partial x^\mu$, $\gamma^\mu_{\rm LL}$ standing for $\gamma^\mu_{\rm LL}\otimes1_2$,
$\mathcal Y^\iota_{\mu\nu}=\partial_\mu\mathcal Y^\iota_\nu-\partial_\nu\mathcal Y^\iota_\mu+g_{\rm I}\,{\rm sgn}(\iota,\iota',\iota'')\mathcal Y^{\iota'}_\mu\mathcal Y^{\iota''}_\nu$
(${\rm sgn}$: the sign of the permutation of $(1,2,3)$, zero for equal indices) and
$\mathcal B_{\mu\nu}=\partial_\mu\mathcal B_\nu-\partial_\nu\mathcal B_\mu$. Because both chiralities of $\hat\Psi_{\rm ds}$ couple in the same way (the
couplings are *vector-like*), the gauge symmetries have no anomaly; this is a standard result for vector-like gauge
theories and is not re-derived here.

**Charges.**

| object | third dark-isospin component $T^3_{\rm I}$ | dark fermion number $N_{\rm f}$ | electric charge |
|:--|:--|:--|:--|
| $\hat\psi^{(+)}_{\rm ds}$ | $+\tfrac12$ | $+1$ | 0 |
| $\hat\psi^{(-)}_{\rm ds}$ | $-\tfrac12$ | $+1$ | 0 |
| the pair of Section 6 | $0$ | $+2$ | 0 |

## 4. Item [3]: the potential

$$V_{\rm ds}=m_{\rm ds}\,\bar{\hat\Psi}_{\rm ds}\hat\Psi_{\rm ds}-\frac{G_{\rm P}}{2}\sum_{\iota=1}^{3}\Big(\bar{\hat\Psi}_{\rm ds}\,i\gamma^{\rm ch}_{\rm LL}\tau_\iota\,\hat\Psi_{\rm ds}\Big)^2,\qquad G_{\rm P}>0 ,$$
where $i\gamma^{\rm ch}_{\rm LL}\tau_\iota$ stands for $i\gamma^{\rm ch}_{\rm LL}\otimes\tau_\iota$. It has a term quadratic in the components of the
dark spinor (a mass term; $m_{\rm ds}$ may be set to zero) and a term quartic in them, as the task requires. It is
invariant under $G_{\rm cg}$ (the sum over $\iota$ is the square of an isovector; no phase appears) and under Lorentz
transformations ($\bar\psi i\gamma^{\rm ch}_{\rm LL}\psi$ is a pseudoscalar; its square is a scalar), and under space reflection.
For $G_{\rm P}>0$ the quartic term lowers the energy of states in which the pseudoscalar isovector density is not zero:
it is attractive in that channel.

**How the "Mexican hat" arises.** The potential of the Higgs field is a function of a boson field. $V_{\rm ds}$ is a function
of fermion fields, and a product of four Grassmann fields has no minimum in the ordinary sense. The hat appears for the
*order parameter*. Introduce an auxiliary isovector field $\Upsilon^\iota$ (a *Hubbard-Stratonovich* field) through the
replacement, valid inside the functional integral,
$$+\frac{G_{\rm P}}{2}P_\iota P_\iota\ \longrightarrow\ -\frac{1}{2G_{\rm P}}\Upsilon^\iota\Upsilon^\iota-\Upsilon^\iota P_\iota,\qquad P_\iota=\bar\Psi_{\rm ds}i\gamma^{\rm ch}_{\rm LL}\tau_\iota\Psi_{\rm ds},$$
(complete the square: the right side equals $-\tfrac1{2G_{\rm P}}(\Upsilon^\iota+G_{\rm P}P_\iota)^2+\tfrac{G_{\rm P}}2P_\iota P_\iota$, and the Gaussian
integral over $\Upsilon^\iota$ gives a constant). The Lagrangian becomes quadratic in the dark spinor, with the mass matrix
$m_{\rm ds}1_8+i\gamma^{\rm ch}_{\rm LL}\tau_\iota\Upsilon^\iota$. For a constant $\Upsilon^\iota=(0,0,\upsilon)$ the dark spinor can be
integrated out exactly; the result is a function $V(\upsilon)$, the *effective potential*, and it is this function that has
the shape of a hat.

## 5. The first breaking: SU(2)_I to U(1)_cust

### 5.1 The effective potential

With the mass matrix $m_{\rm ds}1_8+i\upsilon\,\gamma^{\rm ch}_{\rm LL}\otimes\tau_3$ the Dirac operator has the determinant
$(k^2-m_{\rm ds}^2-\upsilon^2)^4$ (check B1): both members of the doublet are particles of the same mass
$\sqrt{m_{\rm ds}^2+\upsilon^2}$. Each Dirac field of mass $M$ contributes $-2\int\frac{d^4k}{(2\pi)^4}\ln(k^2+M^2)$ to the energy
density of the vacuum (Euclidean momentum $k$; the factor 2 is half the number of its components, the sign is that of
fermions), so with two members, a cutoff $|k|\le\mathsf k_{\max}$, and the potential measured from $\upsilon=0$,
$$V(\upsilon)=\frac{\upsilon^2}{2G_{\rm P}}-4\int\frac{d^4k}{(2\pi)^4}\ln\Big(1+\frac{\upsilon^2}{k^2+m_{\rm ds}^2}\Big)
=\frac{\upsilon^2}{2G_{\rm P}}-\frac{1}{2\pi^2}\int_0^{\mathsf k_{\max}}k^3\ln\Big(1+\frac{\upsilon^2}{k^2+m_{\rm ds}^2}\Big)dk ,$$
using $\int\frac{d^4k}{(2\pi)^4}=\frac{1}{8\pi^2}\int k^3dk$ for a function of $|k|$. The first term rises; the second falls.

### 5.2 The gap equation and the critical coupling

$dV/d\upsilon=0$ gives $\upsilon=0$ or
$$\frac{1}{G_{\rm P}}=\frac{1}{2\pi^2}\Big[\mathsf k_{\max}^2-M^2\ln\Big(1+\frac{\mathsf k_{\max}^2}{M^2}\Big)\Big],\qquad M^2=m_{\rm ds}^2+\upsilon^2 .$$
*Derivation.* $\frac{d}{d\upsilon}\ln(1+\frac{\upsilon^2}{k^2+m_{\rm ds}^2})=\frac{2\upsilon}{k^2+M^2}$ and
$\int_0^{\mathsf k_{\max}}\frac{k^3dk}{k^2+M^2}=\tfrac12[\mathsf k_{\max}^2-M^2\ln(1+\mathsf k_{\max}^2/M^2)]$. The right side decreases as $M$ grows, so a solution
$\upsilon_\star>0$ exists exactly when
$$G_{\rm P}>G_{\rm crit}=\frac{2\pi^2}{\mathsf k_{\max}^2-m_{\rm ds}^2\ln(1+\mathsf k_{\max}^2/m_{\rm ds}^2)}\qquad\Big(=\frac{2\pi^2}{\mathsf k_{\max}^2}\ \text{for}\ m_{\rm ds}=0\Big).$$
Below $G_{\rm crit}$ the minimum of $V$ is at $\upsilon=0$ and the symmetry is unbroken; above it, $\upsilon=0$ is a maximum and the
minimum is at $\upsilon_\star$: the potential has the shape of a hat in the three-dimensional space of $\Upsilon^\iota$, and the
vacuum picks a direction, called $\iota=3$.

### 5.3 Numbers and figure

Benchmark: $m_{\rm ds}=0.05\,\mathsf k_{\max}$, $G_{\rm P}=30/\mathsf k_{\max}^2$. Three programs, written independently in Rust
(Simpson's rule and the closed form of the integral; bisection on the gap equation; a scan of $V$), in Python
(Gauss-Legendre quadrature; golden-section search for the minimum of $V$ itself) and in the Wolfram Language (exact
integration; a root of $dV/d\upsilon$), give:

| quantity | Rust | Python | Wolfram |
|:--|:--|:--|:--|
| $G_{\rm crit}\,\mathsf k_{\max}^2$ | 20.039498758633 | 20.039498758633 | 20.039498758633 |
| $\upsilon_\star/\mathsf k_{\max}$ | 0.425417072572 | 0.425417071895 | 0.425417072572 |
| $m_\star/\mathsf k_{\max}$ | 0.428345287865 | 0.428345287192 | 0.428345287865 |
| $[V(\upsilon_\star)-V(0)]/\mathsf k_{\max}^4$ | $-5.83415496\times10^{-4}$ | $-5.83415496\times10^{-4}$ | $-5.83415496\times10^{-4}$ |
| $f/\mathsf k_{\max}$ | 0.068822744001 | 0.068822743969 | 0.068822744001 |
| $m_{\mathcal Y}/(g_{\rm I}\mathsf k_{\max})$ | 0.068352264187 | 0.068352264153 | 0.068352264187 |

The three agree to nine significant digits (the small differences of the Python column come from its direct search for
the minimum, which determines $\upsilon_\star$ to about $10^{-9}$).

![The effective potential of the order parameter of the first breaking, measured from its value at zero, for a coupling below the critical one (solid line: one minimum at zero, symmetric phase) and above it (dashed line: the minimum, marked by the dot, is away from zero, broken phase). Made by the program dark_breaking.wls.](figures/fig_first_breaking.pdf)

### 5.4 What breaks, what survives, and the zeugon

The vacuum value $\Upsilon^\iota=(0,0,\upsilon_\star)$ is unchanged by rotations of dark isospin about the axis 3 and changed by
the others: $[T^3_{\rm I},\gamma^{\rm ch}_{\rm LL}\otimes\tau_3]=0$, while $T^{1}_{\rm I}$ and $T^{2}_{\rm I}$ do not commute with
$\gamma^{\rm ch}_{\rm LL}\otimes\tau_3$ (check B2). So
$${\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}\ \longrightarrow\ {\rm U}(1)_{\rm cust}\times{\rm U}(1)_{\rm N}.$$
Two generators are broken; their two Goldstone modes (the fluctuations of $\Upsilon^1$ and $\Upsilon^2$) are absorbed by
$\mathcal Y^1_\mu$ and $\mathcal Y^2_\mu$, which become massive (Higgs mechanism, here with a composite order parameter). The
fluctuation of the magnitude $\upsilon$ is a massive scalar, the *amplitude mode* of the first breaking.

**The mass of the two broken gauge fields.** An axial rotation about the third axis of isospin (generated by
$\tfrac12\gamma^{\rm ch}_{\rm LL}\otimes\tau_3$), by the angle whose cosine is $m_{\rm ds}/m_\star$ and whose sine is $\upsilon_\star/m_\star$, turns the mass
matrix into the ordinary mass $m_\star1_8$ (check B3) and turns the generator $T^1_{\rm I}$ into
$(m_{\rm ds}/m_\star)\,T^1_{\rm I}\pm(\upsilon_\star/m_\star)\,\tfrac12\gamma^{\rm ch}_{\rm LL}\otimes\tau_2$ (check B3b): a mixture of a vector generator, whose current is
conserved for equal masses and gives no mass, and an axial generator, whose current is not conserved by the mass $m_\star$.
The gauge-boson mass is the coupling times the decay constant of the axial part:
$$m_{\mathcal Y}=g_{\rm I}\frac{\upsilon_\star}{m_\star}f(m_\star),\qquad
f(M)^2=\frac{M^2}{4\pi^2}\Big[\ln\Big(1+\frac{\mathsf k_{\max}^2}{M^2}\Big)-\frac{\mathsf k_{\max}^2}{\mathsf k_{\max}^2+M^2}\Big].$$
The formula for $f$ is the standard one-loop expression for the decay constant in the model of Nambu and Jona-Lasinio,
for one colour and the same cutoff: $f(M)^2=4M^2\int\frac{d^4k}{(2\pi)^4}(k^2+M^2)^{-2}$. It is written here from the
assistant's knowledge of the literature, for which the review of Klevansky (1992) is the usual reference; the review was
not opened during this work, and the programs evaluate the formula without re-deriving it. Its value depends on how the
integral is cut off, so $m_{\mathcal Y}$ is an estimate. For the benchmark,
$m_{\mathcal Y}=0.0684\,g_{\rm I}\mathsf k_{\max}$.

**The zeugon.** The gauge field of the surviving ${\rm U}(1)_{\rm cust}$ is $\mathcal Z_\mu=\mathcal Y^3_\mu$. It stays massless:
a mass term $\tfrac12m_{\mathcal Z}^2\mathcal Z_\mu\mathcal Z^\mu$ is forbidden by the unbroken gauge invariance under ${\rm U}(1)_{\rm cust}$.
It couples to the conserved current $\bar{\hat\Psi}_{\rm ds}\gamma^\mu_{\rm LL}T^3_{\rm I}\hat\Psi_{\rm ds}$ with the charges $\pm\tfrac12g_{\rm I}$ of
the two members.

**In what sense the surviving group is custodial.** It survives the breaking and protects two statements about masses:
(a) $m_{\mathcal Z}=0$; (b) $m_{\mathcal Y^1}=m_{\mathcal Y^2}$, because a rotation of ${\rm U}(1)_{\rm cust}$ turns $\mathcal Y^1_\mu$ into
$\mathcal Y^2_\mu$. The task speaks of a custodial symmetry that protects the mass of the new boson that appears with the Higgs
mechanism; this is the reading adopted here, and it is stated as a reading, not as the only possible one.

## 6. The pair that the zeugon binds

**Which spin-zero pairs exist.** A pair of dark spinors is $\hat\Psi^{\mathsf T}_{\rm ds}\,\mathsf P\,\hat\Psi_{\rm ds}=\sum_{a,b}\mathsf P_{ab}\hat\Psi_{{\rm ds},a}\hat\Psi_{{\rm ds},b}$
with an $8\times8$ matrix $\mathsf P$. Because the components anticommute, only the antisymmetric part of $\mathsf P$ contributes.
Lorentz invariance (spin zero) requires $\mathsf P=\mathsf{Sing}\otimes(\text{a }2\times2\text{ matrix})$ or the same with
$C_{\rm LL}$; $\mathsf{Sing}$ and $C_{\rm LL}$ are antisymmetric. So the $2\times2$ isospin matrix must be *symmetric*:
$\mathsf E_{\rm LL}\tau_\iota$ ($\iota=1,2,3$), an isovector. The isospin singlet $\mathsf E_{\rm LL}$ is antisymmetric, the product
$\mathsf{Sing}\otimes\mathsf E_{\rm LL}$ is symmetric, and its pair vanishes identically (check P1). **A spin-zero pair of the dark
spinor is necessarily an isovector of dark isospin.**

**The pair operator.**
$$\hat{\mathcal K}=\hat\Psi^{\mathsf T}_{\rm ds}\big(\mathsf{Sing}\otimes\mathsf E_{\rm LL}\tau_3\big)\hat\Psi_{\rm ds}=-2\,\hat\psi^{(+)\mathsf T}_{\rm ds}\,\mathsf{Sing}\,\hat\psi^{(-)}_{\rm ds},$$
since $\mathsf E_{\rm LL}\tau_3=-\sigma_1$ pairs the member $(+)$ with the member $(-)$ (the two terms of the sum are equal because
$\mathsf{Sing}$ is antisymmetric and the fields anticommute). It is a Lorentz scalar (spin $S=0$), has $T^3_{\rm I}=0$ and
$N_{\rm f}=2$ (check P2), and is unchanged by the axial rotation of Section 5.4 (check B4), so pairing in this channel is
compatible with the first breaking. For two slow particles, whose Dirac spinors have the form $(\zeta,\zeta)/\sqrt2$ with a
two-component spinor $\zeta=(\zeta_\uparrow,\zeta_\downarrow)$, the pair is
$\psi^{(+)\mathsf T}\mathsf{Sing}\,\psi^{(-)}=-(\zeta^{(+)}_\uparrow\zeta^{(-)}_\downarrow-\zeta^{(+)}_\downarrow\zeta^{(-)}_\uparrow)$: antisymmetric in the
two spins, the state of total spin zero (check P4).

**Why the zeugon attracts this pair.** The exchange of one massless vector boson between two slow particles with charges
$q_1$, $q_2$ under its ${\rm U}(1)$ gives the potential energy $+q_1q_2/(4\pi r)$ at distance $r$: like charges repel, unlike
charges attract (the Coulomb law, derived from one-boson exchange in textbooks of quantum field theory). The members $(+)$
and $(-)$ have the zeugon charges $+\tfrac12g_{\rm I}$ and $-\tfrac12g_{\rm I}$, and both have the charge $g_{\rm N}$ under
${\rm U}(1)_{\rm N}$. Hence, at distances larger than $1/m_{\mathcal Y}$,
$$V_{(+)(-)}(r)=-\frac{g_{\rm I}^2}{16\pi r}+\frac{g_{\rm N}^2}{4\pi r}=-\frac{g_{\rm I}^2/4-g_{\rm N}^2}{4\pi r}:$$
the zeugon attracts the pair $(+)(-)$, the fermion-number boson repels it, and **the net force is attractive exactly when
$g_{\rm N}<g_{\rm I}/2$**. Two members of the same kind, $(+)(+)$ or $(-)(-)$, are repelled by both bosons. The zeugon thus
selects the pair $\hat{\mathcal K}$: it is the gauge boson that yokes the two dark spinors of the pair together.

**Why the first breaking is needed for the pairing (check P3).** For two particles in the doublet of ${\rm SU}(2)_{\rm I}$ the
product $q_1q_2$ of the Coulomb law is replaced by $g_{\rm I}^2$ times the operator
$\sum_{\iota}\tfrac12\tau_\iota\otimes\tfrac12\tau_\iota$ on the four isospin states of the two particles, one term for each of the
three gauge bosons. This operator has the value $+\tfrac14$ on the three symmetric states (the isovector) and $-\tfrac34$ on the
antisymmetric state (the isosinglet). A spin-zero pair of the dark spinor is necessarily an isovector, so as long as
${\rm SU}(2)_{\rm I}$ is unbroken the three gauge bosons together *repel* it, with the potential energy $+g_{\rm I}^2/(16\pi r)$. The
term $\iota=3$ alone, the zeugon, has the value $-\tfrac14$ on the state made of one member $(+)$ and one member $(-)$; the
terms $\iota=1,2$ together have the value $+\tfrac12$ on the symmetric such state. The first breaking gives the mass
$m_{\mathcal Y}$ to $\mathcal Y^1_\mu$ and $\mathcal Y^2_\mu$, so that their repulsion is cut off at the distance $1/m_{\mathcal Y}$, and
leaves the zeugon massless, so that its attraction reaches to all distances. This is the role of the custodial symmetry
in the pairing: by keeping the zeugon massless while its two partners become heavy, it turns the net force on the
spin-zero pair from repulsive to attractive at distances beyond $1/m_{\mathcal Y}$. At shorter distances the pair is
repelled; the size of a pair must therefore be larger than $1/m_{\mathcal Y}$, which this document does not evaluate.

## 7. The second breaking (what follows if the pairs condense; the condensation is not proved in this document)

If the pairs condense, $\langle\hat{\mathcal K}\rangle\ne0$, the vacuum is no longer invariant under ${\rm U}(1)_{\rm N}$ (the pair
has $N_{\rm f}=2$; only the sign change $\hat\Psi_{\rm ds}\mapsto-\hat\Psi_{\rm ds}$ survives), while ${\rm U}(1)_{\rm cust}$ survives (the pair has
$T^3_{\rm I}=0$). The chain of breakings is then
$${\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}\times{\rm ISL}(2,\mathbb C)\ \longrightarrow\ {\rm U}(1)_{\rm cust}\times{\rm U}(1)_{\rm N}\times{\rm ISL}(2,\mathbb C)\ \longrightarrow\ {\rm U}(1)_{\rm cust}\times{\rm ISL}(2,\mathbb C),$$
the first arrow by $\Upsilon^\iota$, the second by $\hat{\mathcal K}$; the breaking of the translations of ${\rm ISL}(2,\mathbb C)$ by the tetrad
(a non-zero tetrad is not invariant under local translations; not treated in this document) leaves ${\rm SL}(2,\mathbb C)\times{\rm U}(1)_{\rm cust}$, with ${\rm U}(1)_{\rm N}$ as the "unknown" factor of the task at the
intermediate stage. In the second breaking $\mathcal B_\mu$ absorbs the phase of the pair field and becomes massive (the
condensate is then a superconductor for the charge $N_{\rm f}$; in the limit $g_{\rm N}\to0$ it is a superfluid with a massless phase
mode). The zeugon remains massless at both stages.

## 8. Worked examples

1. *An isodoublet.* $\hat\Psi_{\rm ds}$ with only the first member non-zero is turned by the isospin rotation
   $\mathsf U=\exp(-\tfrac i2\pi\tau_2)=\begin{pmatrix}0&-1\\1&0\end{pmatrix}$ into a field with only the second member non-zero.
2. *An isovector.* The three pairs $\hat\Psi^{\mathsf T}_{\rm ds}(\mathsf{Sing}\otimes\mathsf E_{\rm LL}\tau_\iota)\hat\Psi_{\rm ds}$; under a rotation about the
   axis 3 the pairs 1 and 2 turn into each other and the pair 3 is unchanged.
3. *The critical coupling for a massless dark spinor.* $G_{\rm crit}=2\pi^2/\mathsf k_{\max}^2=19.739/\mathsf k_{\max}^2$; for
   $m_{\rm ds}=0.05\,\mathsf k_{\max}$ it is $20.039/\mathsf k_{\max}^2$: a mass makes the breaking slightly harder.
4. *Attraction or repulsion.* For $g_{\rm I}=1$ and $g_{\rm N}=0.3$: $g_{\rm I}^2/4-g_{\rm N}^2=0.16>0$, attractive, with the strength
   $0.16/(4\pi)=0.0127$ in the place where electrodynamics has the fine-structure constant.

## 9. What is established here, and what is not

**Established (by exact algebra or by three agreeing programs).** The algebra of the pairs (checks P0-P2, P4); the values of
the one-boson exchange in isospin space (check P3); the spectrum and the pattern of the first breaking (checks B1-B4); the structure of the gauge group as ${\rm SL}(2,\mathbb C)$
combined with the group XXX of the task (check X1);
the gap equation, the critical coupling and the numbers of Section 5.3; the sign of the zeugon force.

**Assumed or taken from the literature.** The mean-field treatment of $V_{\rm ds}$ (fluctuations of $\Upsilon^\iota$ are neglected);
the formula for $f$; the absence of anomalies for vector-like couplings; the Coulomb law for one-boson exchange; that
the coupling $g_{\rm I}$ is small enough for ${\rm SU}(2)_{\rm I}$ to be weakly coupled at the scale $m_{\mathcal Y}$ (a non-abelian
gauge theory with one doublet becomes strongly coupled at low energies if it is not broken first). The four-fermion
potential with a cutoff is an effective description, valid for momenta below $\mathsf k_{\max}$.

**Not done here.** The condensation of the pairs (items [4], [5]); the coupling to gravity and the breaking of the
translations (item [7]); dark matter and dark energy (items [3], [6]); the wave function and the size of a pair, which decide whether the
repulsion at distances below $1/m_{\mathcal Y}$ matters.


## 10. How the results of this document were obtained

| item | value |
|:--|:--|
| programs | four programs, printed in full in Appendix A: `check_dark_sector.wls` (Wolfram Language, 11 exact checks), `dark_breaking` (Rust), `dark_breaking.py` (Python), `dark_breaking.wls` (Wolfram Language; it also draws the figure) |
| the numbers of Section 5.3 | the three columns of the table are the outputs of the three programs of Appendix A.3, A.4 and A.5 |
| the checks P0 to P4, B1 to B4 and X1 | the output of the program of Appendix A.2 |
| added in version 4 (5 December 2026) | the paragraph of Section 3 on the factor that the task calls XXX, and the check of it (called G1 in version 4, X1 from version 5 on). The author of the task defined XXX on 5 December 2026 (the gauge group is ${\rm SL}(2,\mathbb C)$ combined with XXX); versions 1 to 3 of this document did not mention XXX |
| changed in version 5 (5 December 2026) | the label of the check of the structure of the gauge group, from G1 to X1, in the text and in the program. Reason: another program of the project, which checks the spinor connection in an expanding universe, labels its six checks G1 to G6, so that the label G1 named two different checks. The check itself, its program lines and its result are unchanged |
| changed in version 6 (5 December 2026) | letters, so that no letter stands for two things in the project (its rule 8): an element of ${\rm SL}(2,\mathbb C)$ is written with a unit bi-quaternion $\mathbf g$ and its matrix $M_{\rm LL}(\mathbf g)$ (it was a matrix $M$, which is also the letter of a mass); Lord's matrix is $S_{\rm Lord}$ (it was $S$); the pseudoscalar densities are $P_\iota$ (they were $X_\iota$; $X$ is the letter for any matrix); a two-component spinor is $\zeta$ (it was $\phi$, the letter of a scalar field); the angle of the axial rotation of Section 5.4 is given by its cosine and sine (it was $\theta$); the upper limit of one integral is written $\mathsf k_{\max}$ (it was $K$, a frame index). The labels of the figure are now typeset with the symbols of the text (they were plain text), and its legend no longer covers a curve. The numbers that stand inside the figure had been typed by hand in the program (they agreed with its output); the program now writes them itself. No statement and no number changed |
| the figure | drawn by the program of Appendix A.5 |
| derived by hand in the text, not by a program | the formulas for $V(\upsilon)$, for the gap equation and for $G_{\rm crit}$ (the programs evaluate them by three different numerical methods and agree); the Coulomb law and its signs |
| taken from the literature, not re-derived | the formula for the decay constant $f$; the absence of anomalies for vector-like gauge couplings. These, and the works listed under References, are quoted from the assistant's knowledge of the literature; of the works listed only Lord's paper was opened during this work |
| a correction made | the first version of the Wolfram figure recomputed a constant inside the plot and produced warnings; the constant is now computed before the plot, and the figure was inspected |
| a deviation from a rule of the project, corrected | until 5 December 2026 the two Wolfram programs were executed on the kernel of a second Wolfram installation of the computer and not, as the project requires, on the kernel of the application Wolfram of the folder `/Applications`; each program now refuses any other kernel; both were executed again on the required kernel and printed the same results |
| version 2 of this document | adds the paragraph on the role of the first breaking in the pairing (check P3), removes every mention of other documents, and prints the programs and their outputs in Appendix A |
| version 3 of this document | adds the statement that the pair is the spin singlet for slow particles, with check P4 |
| written by | the assistant of PROJECT gq (an artificial-intelligence model), for Patrick Lee Nash, Ph.D.; 5 December 2026 |

**References** (for credit; nothing in this document depends on the reader consulting them). Y. Nambu and G. Jona-Lasinio,
Phys. Rev. 122, 345 (1961). S. P. Klevansky, Rev. Mod. Phys. 64, 649 (1992). M. E. Peskin and D. V. Schroeder, *An
Introduction to Quantum Field Theory* (Addison-Wesley, 1995). T. W. B. Kibble, J. Math. Phys. 2, 212 (1961). E. A. Lord,
Proc. Camb. Phil. Soc. 69, 423 (1971).

## Appendix A. The programs of this document: complete source code, how to run them, and their complete output

Every number and every check quoted in this document was produced by one of the four programs printed here. Each
subsection gives the purpose of the program, the command that runs it, its complete source code, and the record and the
complete output of its last execution on the computer of the project. In a listing the numbers at the left are line
numbers and are not part of the program; a line that is too long for the page is continued on the next line.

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
code/scripts/wolfram_run.sh code/wolfram/check_dark_sector.wls
(cd code/rust/dark_breaking && cargo run --release)
python3 code/python/dark_breaking.py
code/scripts/wolfram_run.sh code/wolfram/dark_breaking.wls
```

The Rust program needs only the Rust standard library; `cargo run --release` compiles it and runs it. The Python program
needs only the Python standard library (version 3.10 or later). The two Wolfram programs must be started with the script
`wolfram_run.sh`, printed next. As the project requires, it uses the two applications WolframScript and Wolfram of the
folder `/Applications` (the program `wolframscript` of the first, the kernel of the second), and it stops a program that
runs longer than 360 seconds. Each Wolfram program checks the kernel itself and refuses to run on any other.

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

### A.2 The exact algebra (checks P0 to P4, B1 to B4, X1): the Wolfram program `check_dark_sector.wls`

The program builds the Dirac matrices, the pairing matrix and the isospin matrices as exact matrices and tests each
statement of Sections 5 and 6 as an exact identity. It prints one line per check, with the verdict.

<!-- GQ:FILE code/wolfram/check_dark_sector.wls -->
File `code/wolfram/check_dark_sector.wls`:

```
lines    165
bytes    13516
sha256   eaab46775e0773177a760a8f2771c616c5a45a01798247d814c3db0a46028f76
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
   check_dark_sector.wls  --  PROJECT gq, items [1]-[3]: exact algebra of the
   dark spinor, of its spin-zero pairs and of the first symmetry breaking.

   SYMBOLS (registry of the MASTER provenance):
     gamma^mu_LL  chiral Dirac matrices; gammaCh = i g0 g1 g2 g3 = diag(-1,-1,1,1)
     C_LL = i gamma^2 gamma^0;  Sing = C_LL gammaCh  (pairing matrix, 4x4)
     E = {{0,1},{-1,0}};  tau_iota  Pauli matrices on dark isospin
     the dark spinor Psi_ds: 8 components, Dirac index slower, isospin faster
     S_LL(g) = diag(M(g~), M(g))  Lorentz action on Dirac spinors
     T^iota_I = 1_4 (x) tau_iota/2  dark isospin;  N_f = 1  dark fermion number
     first breaking: mass matrix  Mop = m_ds 1_8 + i upsilon (gammaCh (x) tau_3)
   CHECKS
     P1  pair matrices Sing(x)E tau_iota are antisymmetric (a pair of
         anticommuting fields survives) and Lorentz invariant; Sing(x)E is
         symmetric (its pair vanishes identically).
     P2  the iota = 3 pair has T3 charge 0 and fermion number 2; the pairs
         iota = 1, 2 are moved by T3 (the three pairs form an isovector).
     P3  the exchange of one gauge boson of SU(2)_I between two members of the
         doublet has, in the two-particle isospin space C^2 (x) C^2, the
         operator  sum_a (tau_a/2)(x)(tau_a/2)  (its sign is the sign of the
         potential energy: + repels, - attracts).  Its value is +1/4 on the
         three symmetric (isovector) states and -3/4 on the antisymmetric
         (isosinglet) state.  The zeugon alone, (tau_3/2)(x)(tau_3/2), has the
         value -1/4 on both states made of one member (+) and one member (-),
         and +1/4 on (+)(+) and (-)(-); the two bosons Y^1, Y^2 that become
         massive contribute +1/2 on the symmetric (+)(-) state.  So a spin-zero
         pair (necessarily an isovector, check P1) is repelled when SU(2)_I is
         unbroken and attracted by the zeugon, at distances beyond the range of
         Y^1 and Y^2, when SU(2)_I is broken to U(1)_cust.
     B1  det(gamma.k - Mop) = (k^2 - m^2 - upsilon^2)^4: both isospin members
         have the mass sqrt(m^2 + upsilon^2).
     B2  [T^3, gammaCh(x)tau3] = 0, [T^1, .] != 0, [T^2, .] != 0:
         SU(2)_I -> U(1)_cust.
     B3  the axial rotation R = exp(i theta gammaCh tau3 /2), tan theta =
         upsilon/m, turns Mop into sqrt(m^2+upsilon^2) 1_8; it turns T^1 into a
         mixture cos(theta) T^1 +- sin(theta) gammaCh(x)tau2/2 of a vector and
         an axial generator (used for the mass of Y^1, Y^2).
     B4  the iota = 3 pair is invariant under this axial rotation.
     P4  the spin of the pair.  For two slow particles, psi = (phi, phi)/sqrt 2 with two-component phi (the
         form of a Dirac spinor at rest in the chiral basis), psi_+^T Sing psi_- = - phi_+^T E phi_-
         = -(phi_+up phi_-down - phi_+down phi_-up): the pair is antisymmetric in the two spins.  The
         antisymmetric spin state (up down - down up) has total spin 0 (sigma_1.sigma_2 = -3, (S_1 + S_2)^2 = 0);
         the symmetric state (up down + down up) has total spin 1 (sigma_1.sigma_2 = +1, (S_1 + S_2)^2 = 2).
         So the pair operator contains the two spin orders with OPPOSITE signs: it is the spin singlet.
     X1  the structure of the gauge group, and the factor that the task calls XXX.  An element of
         G_gq = [SU(2)_I x U(1)_N] x ISL(2,C) is a triple (M, a, U): M a complex 2x2 matrix of determinant 1,
         a a translation (four real numbers), U a unitary 2x2 matrix (an SU(2) matrix times a phase), with
         the product (M1, a1, U1)(M2, a2, U2) = (M1 M2, L(M1) a2 + a1, U1 U2), L(M) the Lorentz matrix of M.
         The task defines XXX by  cg x| ncg = SL(2,C) x| XXX  (x| : semidirect product).  Checked with exact numbers:
         (a) the triples (1, a, U) form a subgroup that is NORMAL (g n g^-1 is again of this form for every g);
             it is the group R^{3,1} x SU(2)_I x U(1)_N of the translations and the compact group;
         (b) every element is, in exactly one way, the product (1, a, U)(M, 0, 1) of an element of that subgroup
             and an element of SL(2,C);
         (c) SL(2,C) acts on the subgroup by (M,0,1)(1,a,U)(M,0,1)^-1 = (1, L(M) a, U): it Lorentz-transforms
             the translations and leaves the compact part alone;
         (d) SL(2,C) itself is NOT normal: (1,a,1)(M,0,1)(1,a,1)^-1 = (M, a - L(M) a, 1) contains a translation.
         So G_gq = SL(2,C) x| XXX with XXX = R^{3,1} x SU(2)_I x U(1)_N, and each coset g SL(2,C) contains exactly
         one element of XXX: this is the sense of "XXX = (cg x| ncg)/SL(2,C)" for this gauge group.
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_dark_sector.wls   (from the top folder of the repository)
   OUTPUT: reports/dark/algebra_wolfram.tsv  (columns: id, what, verdict)
   =========================================================================== *)

results = {};
record[id_, what_, verdict_] := (AppendTo[results, {id, what, verdict}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]);
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
blk[a_, b_] := ArrayFlatten[{{a, 0}, {0, b}}];
g = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];
gCh = I g[[1]] . g[[2]] . g[[3]] . g[[4]];
CLL = I g[[3]] . g[[1]];
Sing = CLL . gCh;
E2 = {{0, 1}, {-1, 0}};
id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8];
kp = KroneckerProduct;
T[i_] := kp[id4, s[[i]]/2];

SeedRandom[5];
rq[] := RandomInteger[{-4, 4}]/RandomInteger[{1, 3}];
M2 = Module[{a = 2 + I, b = rq[] + I rq[], c = rq[] + I rq[]}, {{a, b}, {c, (1 + b c)/a}}];   (* an exact element of SL(2,C) *)
SL = blk[Inverse[ConjugateTranspose[M2]], M2];                                               (* S_LL *)
record["P0", "gammaCh = diag(-1,-1,1,1); Sing = -diag(E,E)",
  If[zeroQ[gCh - DiagonalMatrix[{-1, -1, 1, 1}]] && zeroQ[Sing + blk[E2, E2]], "verified", "FAILS"]];
Module[{pairs = Table[kp[Sing, E2 . s[[i]]], {i, 3}], singlet = kp[Sing, E2], q3, qN},
  record["P1", "Sing(x)E tau_i antisymmetric and Lorentz invariant; Sing(x)E symmetric (its pair of anticommuting fields vanishes)",
   If[AllTrue[pairs, zeroQ[# + Transpose[#]] &] && AllTrue[pairs, zeroQ[Transpose[kp[SL, s0]] . # . kp[SL, s0] - #] &] &&
      zeroQ[singlet - Transpose[singlet]], "verified", "FAILS"]];
  (* charge of a pair matrix P under a generator X: X^T P + P X *)
  q3 = Transpose[T[3]] . pairs[[3]] + pairs[[3]] . T[3];
  qN = 2 pairs[[3]];
  record["P2", "the iota=3 pair has T3 charge 0 and fermion number 2; the iota=1 pair is moved by T3 (isovector)",
   If[zeroQ[q3] && zeroQ[Transpose[id8] . pairs[[3]] + pairs[[3]] . id8 - qN] &&
      ! zeroQ[Transpose[T[3]] . pairs[[1]] + pairs[[1]] . T[3]], "verified", "FAILS"]]];

Module[{tt = Sum[kp[s[[a]]/2, s[[a]]/2], {a, 3}], t33 = kp[s[[3]]/2, s[[3]]/2],
   sym0 = {0, 1, 1, 0}, anti0 = {0, 1, -1, 0}, pp = {1, 0, 0, 0}, mm = {0, 0, 0, 1}},
  (* basis of C^2 (x) C^2: (+)(+), (+)(-), (-)(+), (-)(-);  sym0 and anti0 are the two states with T3 = 0 *)
  record["P3", "one-boson exchange in isospin space: all three bosons +1/4 (isovector), -3/4 (isosinglet); zeugon alone -1/4 on (+)(-), +1/4 on (+)(+) and (-)(-); Y1 and Y2 give +1/2 on the symmetric (+)(-) state",
   If[tt . sym0 == sym0/4 && tt . pp == pp/4 && tt . mm == mm/4 && tt . anti0 == -3 anti0/4 &&
      t33 . sym0 == -sym0/4 && t33 . anti0 == -anti0/4 && t33 . pp == pp/4 && t33 . mm == mm/4 &&
      (tt - t33) . sym0 == sym0/2, "verified", "FAILS"]]];

Module[{pp = {pu, pd}, qq = {qu, qd}, up, um, ss, stot2, anti = {0, 1, -1, 0}, symm = {0, 1, 1, 0}},
  up = Join[pp, pp]/Sqrt[2]; um = Join[qq, qq]/Sqrt[2];                      (* slow particles of the members (+) and (-) *)
  ss = Sum[kp[s[[j]], s[[j]]], {j, 3}];                                        (* sigma_1 . sigma_2 on the two spins *)
  stot2 = Sum[MatrixPower[(kp[s[[j]], s0] + kp[s0, s[[j]]])/2, 2], {j, 3}];    (* the square of the total spin *)
  record["P4", "slow particles: psi_+^T Sing psi_- = -(phi_+up phi_-down - phi_+down phi_-up); the antisymmetric spin state has total spin 0, the symmetric one total spin 1: the pair is the spin singlet",
   If[zeroQ[up . Sing . um + (pu qd - pd qu)] && zeroQ[ss . anti + 3 anti] && zeroQ[stot2 . anti] &&
      zeroQ[ss . symm - symm] && zeroQ[stot2 . symm - 2 symm], "verified", "FAILS"]]];

Module[{m, u, k0, k1, k2, k3, Mop, Dk, det, A, th, R, newM, t1, P, Msq},
  A = kp[gCh, s[[3]]];
  Mop = m id8 + I u A;
  Dk = Sum[{1, -1, -1, -1}[[mu]] {k0, k1, k2, k3}[[mu]] kp[g[[mu]], s0], {mu, 4}] - Mop;
  det = Factor[Det[Dk]];
  record["B1", "det(gamma.k - Mop) = (k^2 - m^2 - upsilon^2)^4: both isospin members have mass sqrt(m^2+upsilon^2)",
   If[zeroQ[det - (k0^2 - k1^2 - k2^2 - k3^2 - m^2 - u^2)^4], "verified", "FAILS"]];
  record["B2", "[T3, gammaCh(x)tau3] = 0, [T1, .] != 0, [T2, .] != 0  (SU(2)_I -> U(1)_cust)",
   If[zeroQ[T[3] . A - A . T[3]] && ! zeroQ[T[1] . A - A . T[1]] && ! zeroQ[T[2] . A - A . T[2]], "verified", "FAILS"]];
  (* psi = R psi'; psibar Mop psi = psibar' (R Mop R) psi' because A anticommutes with gamma^0 *)
  R = MatrixExp[I th A/2];
  newM = Simplify[R . Mop . R /. {m -> Msq Cos[th], u -> Msq Sin[th]}];
  record["B3", "an axial rotation exp(+-i theta gammaCh tau3/2), tan theta = upsilon/m, turns Mop into sqrt(m^2+upsilon^2) 1_8",
   If[zeroQ[Simplify[newM - Msq id8]] || zeroQ[Simplify[(newM /. th -> -th) /. {Sin[-th] -> -Sin[th]}] - Msq id8] ||
      zeroQ[Simplify[MatrixExp[-I th A/2] . (Msq Cos[th] id8 + I Msq Sin[th] A) . MatrixExp[-I th A/2] - Msq id8]], "verified", "FAILS"]];
  t1 = Simplify[MatrixExp[-I th A/2] . T[1] . MatrixExp[I th A/2]];
  record["B3b", "the rotated T1 is cos(theta) T1 +- sin(theta) gammaCh(x)tau2/2: a vector-axial mixture",
   If[zeroQ[Simplify[t1 - (Cos[th] T[1] + Sin[th] kp[gCh, s[[2]]]/2)]] || zeroQ[Simplify[t1 - (Cos[th] T[1] - Sin[th] kp[gCh, s[[2]]]/2)]], "verified", "FAILS"]];
  P = kp[Sing, E2 . s[[3]]];
  record["B4", "the iota=3 pair is invariant under the axial rotation (pairing compatible with the first breaking)",
   If[zeroQ[Simplify[Transpose[R] . P . R - P]], "verified", "FAILS"]]];

(* ---- X1: the gauge group as SL(2,C) x| XXX ---- *)
Module[{sig = Join[{s0}, s], eta = DiagonalMatrix[{1, -1, -1, -1}], lor, elem, slc, uni, m1, m2, a1, a2, u1, u2, g1, g2, nn, hh, conj, l1},
  lor[m_] := Table[(1/2) Tr[sig[[mu]] . m . sig[[nu]] . ConjugateTranspose[m]], {mu, 4}, {nu, 4}];       (* the Lorentz matrix of M *)
  (* the triple (M, a, U) as a 9x9 matrix: the 5x5 matrix of x -> L(M) x + a, then M, then U *)
  elem[m_, a_, u_] := ArrayFlatten[{{ArrayFlatten[{{lor[m], Transpose[{a}]}, {{{0, 0, 0, 0}}, {{1}}}}], 0, 0}, {0, m, 0}, {0, 0, u}}];
  slc[a_, b_, c_] := {{a, b}, {c, (1 + b c)/a}};                                                       (* an exact element of SL(2,C) *)
  uni[v_, ph_] := Module[{h = v[[1]] s[[1]] + v[[2]] s[[2]] + v[[3]] s[[3]]}, ph (s0 + I h) . Inverse[s0 - I h]];   (* an SU(2) matrix times a phase *)
  m1 = slc[2 + I, 1/2 - I/3, -1 + 2 I]; m2 = slc[1 - I/2, 3/4 + I, 1/3];
  a1 = {1/2, -2/3, 3/4, 1}; a2 = {-1, 1/3, 2, -1/5};
  u1 = uni[{1/2, -2/3, 1/4}, (3 + 4 I)/5]; u2 = uni[{-1/3, 1/5, 2}, (5 - 12 I)/13];
  g1 = elem[m1, a1, u1]; g2 = elem[m2, a2, u2]; l1 = lor[m1];
  nn = elem[s0, a2, u2]; hh = elem[m1, {0, 0, 0, 0}, s0];
  conj = g1 . nn . Inverse[g1];
  record["X1", "gauge group: (1,a,U) is a normal subgroup (translations and compact group = the task's XXX); every element is uniquely (1,a,U)(M,0,1); SL(2,C) Lorentz-transforms the translations; SL(2,C) is not normal: G_gq = SL(2,C) x| XXX",
   If[zeroQ[Det[m1] - 1] && zeroQ[Det[m2] - 1] && zeroQ[ConjugateTranspose[u1] . u1 - s0] && zeroQ[ConjugateTranspose[u2] . u2 - s0] &&
      zeroQ[Im[l1]] && zeroQ[Transpose[l1] . eta . l1 - eta] &&                                        (* L(M) is a real Lorentz matrix *)
      zeroQ[g1 . g2 - elem[m1 . m2, l1 . a2 + a1, u1 . u2]] &&                                         (* the product law *)
      zeroQ[conj - elem[s0, l1 . a2, u1 . u2 . Inverse[u1]]] &&                                        (* (a): normal *)
      zeroQ[g1 - elem[s0, a1, u1] . elem[m1, {0, 0, 0, 0}, s0]] &&                                     (* (b): the factorization *)
      zeroQ[hh . elem[s0, a2, u2] . Inverse[hh] - elem[s0, l1 . a2, u2]] &&                            (* (c): the action *)
      zeroQ[elem[s0, a2, s0] . hh . Inverse[elem[s0, a2, s0]] - elem[m1, a2 - l1 . a2, s0]] &&         (* (d) *)
      ! zeroQ[a2 - l1 . a2], "verified", "FAILS"]]];

Export["reports/dark/algebra_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/dark/algebra_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN dark_algebra_wolfram -->
Execution record of the program `dark_algebra_wolfram`:

```
program         dark_algebra_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_dark_sector.wls
started (UTC)   2026-12-05T08:31:50Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    12
output sha256   d9ae752f075183f70c0afa18deeb85db844d1d205da0bee22fea5c868ab6c0dc
```

Complete output of this execution (standard output and error output):

~~~~
P0   verified  gammaCh = diag(-1,-1,1,1); Sing = -diag(E,E)
P1   verified  Sing(x)E tau_i antisymmetric and Lorentz invariant; Sing(x)E symmetric (its pair of anticommuting fields vanishes)
P2   verified  the iota=3 pair has T3 charge 0 and fermion number 2; the iota=1 pair is moved by T3 (isovector)
P3   verified  one-boson exchange in isospin space: all three bosons +1/4 (isovector), -3/4 (isosinglet); zeugon alone -1/4 on (+)(-), +1/4 on (+)(+) and (-)(-); Y1 and Y2 give +1/2 on the symmetric (+)(-) state
P4   verified  slow particles: psi_+^T Sing psi_- = -(phi_+up phi_-down - phi_+down phi_-up); the antisymmetric spin state has total spin 0, the symmetric one total spin 1: the pair is the spin singlet
B1   verified  det(gamma.k - Mop) = (k^2 - m^2 - upsilon^2)^4: both isospin members have mass sqrt(m^2+upsilon^2)
B2   verified  [T3, gammaCh(x)tau3] = 0, [T1, .] != 0, [T2, .] != 0  (SU(2)_I -> U(1)_cust)
B3   verified  an axial rotation exp(+-i theta gammaCh tau3/2), tan theta = upsilon/m, turns Mop into sqrt(m^2+upsilon^2) 1_8
B3b  verified  the rotated T1 is cos(theta) T1 +- sin(theta) gammaCh(x)tau2/2: a vector-axial mixture
B4   verified  the iota=3 pair is invariant under the axial rotation (pairing compatible with the first breaking)
X1   verified  gauge group: (1,a,U) is a normal subgroup (translations and compact group = the task's XXX); every element is uniquely (1,a,U)(M,0,1); SL(2,C) Lorentz-transforms the translations; SL(2,C) is not normal: G_gq = SL(2,C) x| XXX
written reports/dark/algebra_wolfram.tsv
~~~~
<!-- GQ:END -->

### A.3 The first breaking in Rust: the program `dark_breaking`

The program evaluates the effective potential $V(\upsilon)$ by Simpson's rule and by the closed form of the integral, solves
the gap equation by bisection, and scans $V$. It consists of the two files printed here.

<!-- GQ:FILE code/rust/dark_breaking/Cargo.toml -->
File `code/rust/dark_breaking/Cargo.toml`:

```
lines    11
bytes    311
sha256   cc666b9a80fed8a263d6eba464e6fa690115f918763004937e7f632136e34857
```

~~~~
[package]
name = "dark_breaking"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, items [1]-[3]: the first symmetry breaking of the dark spinor (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/dark_breaking/src/main.rs -->
File `code/rust/dark_breaking/src/main.rs`:

```
lines    161
bytes    7343
sha256   a19ddda4f5ffd3c6a797d3408380efbfb3594e6e8642ff0ed3f75efb4074d202
```

~~~~
//! dark_breaking -- PROJECT gq, items [1]-[3]: the first spontaneous symmetry
//! breaking of the dark spinor, SU(2)_I -> U(1)_cust, in the mean-field
//! (Hubbard-Stratonovich) treatment of the potential V_ds.
//!
//! THE MODEL (symbols of the MASTER provenance of gq).
//! The dark spinor Psi_ds is a Dirac field that is a doublet of dark isospin.
//! Its potential is
//!     V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gammaCh tau_iota Psi)^2 ,
//! a quadratic (mass) term and a quartic term in the pseudoscalar, isovector
//! channel (gammaCh: the chirality matrix; tau_iota: Pauli matrices on dark
//! isospin; G_P > 0 has the dimension 1/mass^2).  Writing the quartic term with
//! an auxiliary isovector field Upsilon^iota (the order parameter) and
//! integrating out the dark spinor in a constant Upsilon^iota = (0,0,upsilon)
//! gives the effective potential (Euclidean momenta, cutoff k_max)
//!     V(upsilon) = upsilon^2/(2 G_P)
//!                  - 4 Int d^4k/(2 pi)^4 ln[1 + upsilon^2/(k^2 + m_ds^2)] ,
//! where 4 = (2 isospin members) x (4 Dirac components)/2.  With
//! Int d^4k/(2 pi)^4 = (1/(8 pi^2)) Int k^3 dk, its stationary points obey
//! upsilon = 0 or the GAP EQUATION
//!     1/G_P = (1/(2 pi^2)) [ k_max^2 - M^2 ln(1 + k_max^2/M^2) ],  M^2 = m_ds^2 + upsilon^2.
//! A solution upsilon_star > 0 exists exactly when G_P > G_crit,
//!     G_crit = 2 pi^2 / [ k_max^2 - m_ds^2 ln(1 + k_max^2/m_ds^2) ]   (= 2 pi^2/k_max^2 for m_ds = 0).
//! Then both members of the doublet have the mass m_star = sqrt(m_ds^2 + upsilon_star^2),
//! and the gauge bosons Y^1, Y^2 of the two broken generators get the mass
//!     m_Y = g_I (upsilon_star/m_star) f(m_star),
//!     f(M)^2 = (M^2/(4 pi^2)) [ ln(1 + k_max^2/M^2) - k_max^2/(k_max^2 + M^2) ],
//! (the decay constant of the Nambu-Jona-Lasinio model for one colour, taken
//! from the literature and not re-derived by this program; the factor
//! upsilon/m_star is the sine of the axial angle of check B3b), while the
//! zeugon Z = Y^3 stays massless.
//!
//! UNITS: k_max = 1 (all masses in units of k_max, G_P in units of 1/k_max^2).
//! METHOD: the integral over k is done by composite Simpson quadrature (20000
//! intervals) AND by its closed form; the two must agree.  The gap equation is
//! solved by bisection.  The minimum of V is located independently by a scan.
//! BUILD AND RUN (from code/rust/dark_breaking):  cargo run --release
//! OUTPUT: reports/dark/first_breaking_rust.tsv (quantity, value) and
//!         reports/dark/potential_rust.tsv (upsilon, V for G_P below and above G_crit).

use std::f64::consts::PI;
use std::fmt::Write as _;

const K_MAX: f64 = 1.0;

/// the one-loop integral  I(u) = Int_0^kmax k^3 ln[1 + u^2/(k^2+m^2)] dk  by Simpson's rule
fn loop_integral_simpson(u: f64, m: f64) -> f64 {
    let n = 20000;
    let h = K_MAX / n as f64;
    let f = |k: f64| k * k * k * (1.0 + u * u / (k * k + m * m)).ln();
    let mut s = f(0.0) + f(K_MAX);
    for i in 1..n {
        s += f(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0
}
/// closed form of Int_0^K k^3 ln(k^2 + a) dk = (1/4)[(K^4 - a^2) ln(K^2 + a) + a^2 ln a - K^4/2 + a K^2]
fn j_closed(a: f64) -> f64 {
    let k2 = K_MAX * K_MAX;
    let la = if a > 0.0 { a * a * a.ln() } else { 0.0 };
    0.25 * ((k2 * k2 - a * a) * (k2 + a).ln() + la - k2 * k2 / 2.0 + a * k2)
}
fn loop_integral_closed(u: f64, m: f64) -> f64 {
    j_closed(m * m + u * u) - j_closed(m * m)
}
/// effective potential V(upsilon)
fn v_eff(u: f64, m: f64, g_p: f64) -> f64 {
    u * u / (2.0 * g_p) - loop_integral_closed(u, m) / (2.0 * PI * PI)
}
/// right side of the gap equation as a function of M^2
fn gap_rhs(msq: f64) -> f64 {
    let k2 = K_MAX * K_MAX;
    let l = if msq > 0.0 { msq * (1.0 + k2 / msq).ln() } else { 0.0 };
    (k2 - l) / (2.0 * PI * PI)
}
fn g_crit(m: f64) -> f64 {
    1.0 / gap_rhs(m * m)
}
/// solve 1/G_P = gap_rhs(M^2) for M^2 by bisection (gap_rhs decreases with M^2)
fn solve_gap(m: f64, g_p: f64) -> Option<f64> {
    if g_p <= g_crit(m) {
        return None;
    }
    let (mut lo, mut hi) = (m * m, 100.0);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid) > 1.0 / g_p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}
fn f_decay(msq: f64) -> f64 {
    let k2 = K_MAX * K_MAX;
    (msq / (4.0 * PI * PI) * ((1.0 + k2 / msq).ln() - k2 / (k2 + msq))).sqrt()
}

fn main() {
    // benchmark parameters (units of k_max)
    let m_ds = 0.05;
    let g_above = 30.0; // above the critical coupling: broken phase
    let g_below = 15.0; // below: symmetric phase
    let gc = g_crit(m_ds);
    let msq = solve_gap(m_ds, g_above).expect("no solution above G_crit");
    let m_star = msq.sqrt();
    let ups = (msq - m_ds * m_ds).sqrt();
    // check 1: Simpson against the closed form
    let d_int = (loop_integral_simpson(ups, m_ds) - loop_integral_closed(ups, m_ds)).abs();
    // check 2: the minimum of V found by a scan agrees with the gap equation
    let (mut best_u, mut best_v) = (0.0, f64::INFINITY);
    for i in 0..=200000 {
        let u = i as f64 * 5e-6;
        let v = v_eff(u, m_ds, g_above);
        if v < best_v {
            best_v = v;
            best_u = u;
        }
    }
    // check 3: below G_crit the minimum is at upsilon = 0
    let below_min_at_zero = (1..=1000).all(|i| v_eff(i as f64 * 1e-3, m_ds, g_below) > v_eff(0.0, m_ds, g_below));
    let f = f_decay(msq);
    let depth = v_eff(ups, m_ds, g_above) - v_eff(0.0, m_ds, g_above);

    let rows: Vec<(&str, f64)> = vec![
        ("m_ds", m_ds),
        ("G_crit(m_ds)", gc),
        ("G_crit(0) = 2 pi^2", 2.0 * PI * PI),
        ("G_P (broken benchmark)", g_above),
        ("upsilon_star", ups),
        ("m_star = sqrt(m_ds^2+upsilon_star^2)", m_star),
        ("upsilon_star from the scan of V", best_u),
        ("V(upsilon_star) - V(0)", depth),
        ("f(m_star)", f),
        ("m_Y / g_I = (upsilon_star/m_star) f", ups / m_star * f),
        ("m_Z (zeugon)", 0.0),
        ("check: |Simpson - closed form| of the loop integral", d_int),
        ("check: |upsilon_scan - upsilon_gap|", (best_u - ups).abs()),
        ("check: minimum at 0 for G_P = 15 (1 = yes)", if below_min_at_zero { 1.0 } else { 0.0 }),
    ];
    let mut out = String::from("quantity\tvalue\n");
    for (k, v) in &rows {
        println!("{:55} {:.12}", k, v);
        let _ = writeln!(out, "{}\t{:.12e}", k, v);
    }
    let ok = d_int < 1e-9 && (best_u - ups).abs() < 1e-5 && below_min_at_zero && depth < 0.0;
    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(out, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/dark/");
    std::fs::write(format!("{root}first_breaking_rust.tsv"), out).expect("write");
    // the potential for the figure, relative to V(0)
    let mut pot = String::from("upsilon\tV_below\tV_above\n");
    for i in 0..=120 {
        let u = i as f64 * 0.005;
        let _ = writeln!(pot, "{:.4}\t{:.10e}\t{:.10e}", u, v_eff(u, m_ds, g_below) - v_eff(0.0, m_ds, g_below), v_eff(u, m_ds, g_above) - v_eff(0.0, m_ds, g_above));
    }
    std::fs::write(format!("{root}potential_rust.tsv"), pot).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN dark_breaking_rust -->
Execution record of the program `dark_breaking_rust`:

```
program         dark_breaking_rust
language        Rust
command         cd code/rust/dark_breaking && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T08:31:51Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    15
output sha256   1accc5a24bceeaf460e399abc350a0b7c0bdf13d7b9a49de2d08f14a4088bd51
```

Complete output of this execution (standard output and error output):

~~~~
m_ds                                                    0.050000000000
G_crit(m_ds)                                            20.039498758633
G_crit(0) = 2 pi^2                                      19.739208802179
G_P (broken benchmark)                                  30.000000000000
upsilon_star                                            0.425417072572
m_star = sqrt(m_ds^2+upsilon_star^2)                    0.428345287865
upsilon_star from the scan of V                         0.425415000000
V(upsilon_star) - V(0)                                  -0.000583415496
f(m_star)                                               0.068822744001
m_Y / g_I = (upsilon_star/m_star) f                     0.068352264187
m_Z (zeugon)                                            0.000000000000
check: |Simpson - closed form| of the loop integral     0.000000000000
check: |upsilon_scan - upsilon_gap|                     0.000002072572
check: minimum at 0 for G_P = 15 (1 = yes)              1.000000000000
ALL CHECKS PASS: true
~~~~
<!-- GQ:END -->

### A.4 The first breaking in Python: the program `dark_breaking.py`

An independent computation: Gauss-Legendre quadrature for the integral, and a golden-section search for the minimum of
$V$ itself (not for a root of its derivative).

<!-- GQ:FILE code/python/dark_breaking.py -->
File `code/python/dark_breaking.py`:

```
lines    104
bytes    4493
sha256   4273e120e822cc8d6526b8b5a400f32f4a221566a23d65fc7c81849848ffe1c6
```

~~~~
#!/usr/bin/env python3
"""
dark_breaking.py -- PROJECT gq, items [1]-[3]: the first symmetry breaking of
the dark spinor, computed independently of the Rust program dark_breaking.

MODEL.  V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gammaCh tau_iota Psi)^2.
With the order parameter upsilon (the vacuum value of the auxiliary isovector
field) and a Euclidean momentum cutoff k_max = 1 (the unit of mass),

    V(upsilon) = upsilon^2/(2 G_P) - (1/(2 pi^2)) Int_0^1 k^3 ln[1 + upsilon^2/(k^2+m_ds^2)] dk .

METHOD (different from the Rust program on purpose): the integral is done by
Gauss-Legendre quadrature with 64 nodes computed here by Newton iteration; the
minimum of V is found by golden-section search on V itself (the gap equation
is NOT used to find it); the gap equation
    1/G_P = (1/(2 pi^2)) [1 - M^2 ln(1 + 1/M^2)],  M^2 = m_ds^2 + upsilon^2,
is then evaluated at the minimum as a check, and the critical coupling
G_crit = 2 pi^2 / [1 - m_ds^2 ln(1 + 1/m_ds^2)] is found as the coupling at
which the curvature of V at upsilon = 0 changes sign.

USE:    python3 code/python/dark_breaking.py      (standard library only)
OUTPUT: reports/dark/first_breaking_python.tsv  (quantity, value)
NAMES:  m_ds, G_P, upsilon, m_star, G_crit as in the MASTER provenance of gq.
"""
import math
import sys
from pathlib import Path


def gauss_legendre(n: int) -> tuple[list[float], list[float]]:
    """Nodes and weights of the n-point Gauss-Legendre rule on [-1, 1]."""
    xs, ws = [], []
    for i in range(1, n + 1):
        x = math.cos(math.pi * (i - 0.25) / (n + 0.5))      # first guess
        dp = 1.0
        for _ in range(100):
            p0, p1 = 1.0, x
            for k in range(2, n + 1):                       # Legendre recurrence
                p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
            dp = n * (x * p1 - p0) / (x * x - 1.0)
            dx = p1 / dp
            x -= dx
            if abs(dx) < 1e-15:
                break
        xs.append(x)
        ws.append(2.0 / ((1.0 - x * x) * dp * dp))
    return xs, ws


XS, WS = gauss_legendre(64)


def integral(f, a: float, b: float) -> float:
    half, mid = 0.5 * (b - a), 0.5 * (a + b)
    return half * sum(w * f(mid + half * x) for x, w in zip(XS, WS))


def v_eff(u: float, m: float, g_p: float) -> float:
    loop = integral(lambda k: k ** 3 * math.log(1.0 + u * u / (k * k + m * m)), 0.0, 1.0)
    return u * u / (2.0 * g_p) - loop / (2.0 * math.pi ** 2)


def golden_min(f, a: float, b: float) -> float:
    r = (math.sqrt(5.0) - 1.0) / 2.0
    c, d = b - r * (b - a), a + r * (b - a)
    for _ in range(200):
        if f(c) < f(d):
            b, d = d, c
            c = b - r * (b - a)
        else:
            a, c = c, d
            d = a + r * (b - a)
    return 0.5 * (a + b)


def main() -> int:
    m_ds, g_p = 0.05, 30.0
    ups = golden_min(lambda u: v_eff(u, m_ds, g_p), 0.05, 1.0)
    m_star = math.hypot(m_ds, ups)
    gap_residual = 1.0 / g_p - (1.0 - m_star ** 2 * math.log(1.0 + 1.0 / m_star ** 2)) / (2.0 * math.pi ** 2)
    # critical coupling: V''(0) = 1/G - (1/pi^2) Int k^3/(k^2+m^2) dk changes sign at G_crit
    curv_int = integral(lambda k: k ** 3 / (k * k + m_ds * m_ds), 0.0, 1.0) / math.pi ** 2
    g_crit = 1.0 / curv_int
    g_crit_formula = 2.0 * math.pi ** 2 / (1.0 - m_ds ** 2 * math.log(1.0 + 1.0 / m_ds ** 2))
    depth = v_eff(ups, m_ds, g_p) - v_eff(0.0, m_ds, g_p)
    f = math.sqrt(m_star ** 2 / (4 * math.pi ** 2) * (math.log(1 + 1 / m_star ** 2) - 1 / (1 + m_star ** 2)))
    rows = [("m_ds", m_ds), ("G_crit(m_ds) from the curvature of V", g_crit), ("G_crit(m_ds) from the formula", g_crit_formula),
            ("G_P (broken benchmark)", g_p), ("upsilon_star (minimum of V)", ups), ("m_star", m_star),
            ("V(upsilon_star) - V(0)", depth), ("f(m_star)", f), ("m_Y / g_I", ups / m_star * f),
            ("check: residual of the gap equation at the minimum", gap_residual)]
    ok = abs(gap_residual) < 1e-7 and abs(g_crit - g_crit_formula) < 1e-9 and depth < 0
    out = Path(__file__).resolve().parents[2] / "reports" / "dark" / "first_breaking_python.tsv"
    with open(out, "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:55s} {v:.12f}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"all checks pass (1 = yes)\t{1 if ok else 0}\n")
    print("ALL CHECKS PASS:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN dark_breaking_python -->
Execution record of the program `dark_breaking_python`:

```
program         dark_breaking_python
language        Python
command         timeout -k 10 360 python3 code/python/dark_breaking.py
started (UTC)   2026-12-05T08:31:51Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    11
output sha256   1a3a73210a254c27df01d9f094289609e2b0f85addfcfdc47fc91f69b4c6b376
```

Complete output of this execution (standard output and error output):

~~~~
m_ds                                                    0.050000000000
G_crit(m_ds) from the curvature of V                    20.039498758633
G_crit(m_ds) from the formula                           20.039498758633
G_P (broken benchmark)                                  30.000000000000
upsilon_star (minimum of V)                             0.425417071895
m_star                                                  0.428345287192
V(upsilon_star) - V(0)                                  -0.000583415496
f(m_star)                                               0.068822743969
m_Y / g_I                                               0.068352264153
check: residual of the gap equation at the minimum      -0.000000000030
ALL CHECKS PASS: True
~~~~
<!-- GQ:END -->

### A.5 The first breaking in the Wolfram Language, and the figure: the program `dark_breaking.wls`

A third independent computation: the integral in closed form, a root of the derivative of $V$, and the figure of
Section 5.3.

<!-- GQ:FILE code/wolfram/dark_breaking.wls -->
File `code/wolfram/dark_breaking.wls`:

```
lines    60
bytes    5245
sha256   62e093da4a394798f46678988e84d39ae5bb7e62be839728a9dceabd8bb60ac2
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
   dark_breaking.wls -- PROJECT gq, items [1]-[3]: the first symmetry breaking
   of the dark spinor; third, independent computation (after Rust and Python)
   and the figure.

   MODEL.  V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gammaCh tau_iota Psi)^2;
   order parameter upsilon; Euclidean cutoff k_max = 1 (unit of mass):
     V(upsilon) = upsilon^2/(2 G_P) - (1/(2 Pi^2)) Integrate[k^3 Log[1 + upsilon^2/(k^2 + m_ds^2)], {k,0,1}].
   METHOD.  The integral is done symbolically by Integrate (exact closed form);
   the stationary point is found with FindRoot on dV/dupsilon; the critical
   coupling from the exact curvature of V at upsilon = 0.
   OUTPUT.  reports/dark/first_breaking_wolfram.tsv (quantity, value);
            figures/fig_first_breaking.pdf and .png: V(upsilon) - V(0) for G_P
            below and above G_crit (solid and dashed lines, readable in black
            and white; the colours are from a colour-blind-safe palette).
   RUN:  code/scripts/wolfram_run.sh code/wolfram/dark_breaking.wls   (from the top folder of the repository)
   =========================================================================== *)
mds = 1/20; gAbove = 30; gBelow = 15;
loop[u_, m_] = Integrate[k^3 Log[1 + u^2/(k^2 + m^2)], {k, 0, 1}, Assumptions -> u > 0 && m > 0];
V[u_, m_, gp_] := u^2/(2 gp) - loop[u, m]/(2 Pi^2);
V0[m_, gp_] := Limit[V[u, m, gp], u -> 0, Direction -> "FromAbove"];
(* curvature at 0: V''(0) = 1/G - (1/Pi^2) Int k^3/(k^2+m^2) dk *)
gcrit = 1/(Integrate[k^3/(k^2 + mds^2), {k, 0, 1}]/Pi^2);
ups = u /. FindRoot[D[V[u, mds, gAbove], u] == 0, {u, 2/5}, WorkingPrecision -> 30];
mstar = Sqrt[mds^2 + ups^2];
depth = V[ups, mds, gAbove] - V0[mds, gAbove];
f = Sqrt[mstar^2/(4 Pi^2) (Log[1 + 1/mstar^2] - 1/(1 + mstar^2))];
gapRes = 1/gAbove - (1 - mstar^2 Log[1 + 1/mstar^2])/(2 Pi^2);
rows = {{"m_ds", N[mds, 12]}, {"G_crit(m_ds)", N[gcrit, 12]}, {"G_P (broken benchmark)", N[gAbove, 12]},
   {"upsilon_star", N[ups, 12]}, {"m_star", N[mstar, 12]}, {"V(upsilon_star) - V(0)", N[depth, 12]},
   {"f(m_star)", N[f, 12]}, {"m_Y / g_I", N[ups/mstar f, 12]}, {"check: residual of the gap equation", N[gapRes, 6]}};
Scan[Print[StringPadRight[#[[1]], 45], ToString[N[#[[2]], 12], InputForm]] &, rows];
ok = Abs[gapRes] < 10^-12 && depth < 0;
Print["ALL CHECKS PASS: ", ok];
Export["reports/dark/first_breaking_wolfram.tsv",
  Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[N[#[[2]], 12], InputForm]} &, rows], {{"all checks pass (1 = yes)", If[ok, 1, 0]}}], "TSV"];
(* figure *)
(* the constants V(0) are computed BEFORE the plot: inside Plot the variable u is a number *)
v0Below = V0[mds, gBelow]; v0Above = V0[mds, gAbove];
(* the labels of the figure are typeset with the symbols of the project: k_max in sans-serif, italic letters with roman labels *)
it[s_] := Style[s, Italic]; kmaxS = Subscript[Style["k", FontFamily -> "Helvetica"], "max"];
fig = Plot[{10^4 (V[u, mds, gBelow] - v0Below), 10^4 (V[u, mds, gAbove] - v0Above)}, {u, 0.001, 0.6},
   PlotStyle -> {Directive[RGBColor[0, 0.447, 0.698], AbsoluteThickness[2]], Directive[RGBColor[0.835, 0.369, 0], AbsoluteThickness[2], Dashed]},
   Frame -> True, FrameLabel -> {Row[{"order parameter  ", "\[Upsilon]", " / ", kmaxS}], Row[{Superscript["10", "4"], " [", it["V"], "(", "\[Upsilon]", ") \[Minus] ", it["V"], "(0)] / ", Superscript[kmaxS, "4"]}]},
   PlotRange -> {{0, 0.6}, {-8, 12}}, LabelStyle -> Directive[Black, 13], ImageSize -> 520,
   PlotLegends -> Placed[LineLegend[{Row[{Subscript[it["G"], "P"], " = ", ToString[gBelow], " / ", Superscript[kmaxS, "2"], ": symmetric"}],
      Row[{Subscript[it["G"], "P"], " = ", ToString[gAbove], " / ", Superscript[kmaxS, "2"], ": broken"}]}, LabelStyle -> 11], {0.78, 0.66}],
   Epilog -> {Black, PointSize[0.018], Point[{N[ups], 10^4 N[depth]}], Text[Style[Row[{"minimum ", Subscript["\[Upsilon]", "\[Star]"], " = ", ToString[NumberForm[N[ups], {3, 3}]], " ", kmaxS}], 11], {N[ups], 10^4 N[depth] - 1.3}],
     Text[Style[Row[{"critical coupling ", Subscript[it["G"], "crit"], " = ", ToString[NumberForm[N[gcrit], {4, 2}]], " / ", Superscript[kmaxS, "2"]}], 11], {0.468, 2.4}]},
   PlotLabel -> Style[Row[{"First breaking: ", Subscript["SU(2)", "I"], " \[Rule] ", Subscript["U(1)", "cust"], "   (", Subscript[it["m"], "ds"], " = ", ToString[N[mds]], " ", kmaxS, ")"}], 13, Black]];
Export["figures/fig_first_breaking.pdf", fig];
Export["figures/fig_first_breaking.png", fig, ImageResolution -> 200];
Print["written figures/fig_first_breaking.pdf and .png"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN dark_breaking_wolfram -->
Execution record of the program `dark_breaking_wolfram`:

```
program         dark_breaking_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/dark_breaking.wls
started (UTC)   2026-12-05T08:31:51Z
run time        7 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    13
output sha256   1dbb0ca8d593874d8ee5669da7bddc1ccecc38c48c69de25e7362186df4c50de
```

Complete output of this execution (standard output and error output):

~~~~
m_ds                                         0.05`12.
G_crit(m_ds)                                 20.03949875863323089274596695947365237485`12.
G_P (broken benchmark)                       30.`12.
upsilon_star                                 0.42541707257245670774191338907247938353`12.
m_star                                       0.42834528786496402549211772716061599343`12.
V(upsilon_star) - V(0)                       -0.00058341549601570918129069396429945144`12.
f(m_star)                                    0.06882274400128679450656689710241544592`12.
m_Y / g_I                                    0.06835226418706641265611696434784214654`12.
check: residual of the gap equation          0``31.303848690722926
ALL CHECKS PASS: True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_first_breaking.pdf and .png
~~~~
<!-- GQ:END -->
