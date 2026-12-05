# The dark spinor, its gauge group, its potential, and the two symmetry breakings
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1

## 0. What this document is

This document answers items [1], [2] and [3] of the task of PROJECT gq. It defines a new fermion field, the *dark
spinor*; chooses a gauge group for it, the product of a compact group and of a non-compact group that contains the
Poincare group; chooses a self-interaction potential; shows by three independent programs that this potential breaks the
symmetry spontaneously; identifies the new gauge boson that survives, the *zeugon*; and shows which pair of dark spinors
the zeugon attracts. The condensation of these pairs into a superfluid, the coupling to gravity and the questions of dark
matter and dark energy are the subjects of later documents of the project; Section 9 says plainly what is established
here and what is not. Every symbol used is defined in Section 1.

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

**The non-compact part.** ${\rm ISL}(2,\mathbb C)$ is the set of pairs $(M,\mathsf a)$ of a complex $2\times2$ matrix $M$ of determinant 1
and a translation $\mathsf a^\mu$, with the product $(M_1,\mathsf a_1)(M_2,\mathsf a_2)=(M_1M_2,\mathsf L(M_1)\mathsf a_2+\mathsf a_1)$, where
$\mathsf L(M)$ is the Lorentz matrix of $M$, with the entries $\tfrac12{\rm tr}(\sigma_\mu M\sigma_\nu M^\dagger)$ in row $\mu$ and column $\nu$.
It is the covering group of the Poincare group (it covers the connected Poincare group twice, $M$ and $-M$ giving the same
Lorentz matrix); it is non-compact (boosts, translations) and has no faithful unitary representation of finite dimension,
which is what "non-unitary" means here: on the dark spinor a boost acts by the non-unitary matrix
$\mathsf S_{\rm LL}\otimes1_2$ with $\mathsf S_{\rm LL}={\rm diag}\big((M^\dagger)^{-1},M\big)$. Its Lorentz part ${\rm SL}(2,\mathbb C)$ is exactly Lord's group of
the local changes of representation of the Pauli algebra (shown in the gq study of Lord's paper), and its gauge fields are
the fields of gravitation: the spin connection for ${\rm SL}(2,\mathbb C)$ and, for the translations, a field that together with
the spin connection builds the tetrad. The gravitational part is the subject of the gq document on gravity; here
space-time is flat.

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
$$+\frac{G_{\rm P}}{2}X_\iota X_\iota\ \longrightarrow\ -\frac{1}{2G_{\rm P}}\Upsilon^\iota\Upsilon^\iota-\Upsilon^\iota X_\iota,\qquad X_\iota=\bar\Psi_{\rm ds}i\gamma^{\rm ch}_{\rm LL}\tau_\iota\Psi_{\rm ds},$$
(complete the square: the right side equals $-\tfrac1{2G_{\rm P}}(\Upsilon^\iota+G_{\rm P}X_\iota)^2+\tfrac{G_{\rm P}}2X_\iota X_\iota$, and the Gaussian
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
$\int_0^{K}\frac{k^3dk}{k^2+M^2}=\tfrac12[K^2-M^2\ln(1+K^2/M^2)]$. The right side decreases as $M$ grows, so a solution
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

**The mass of the two broken gauge fields.** An axial rotation
$\hat\Psi_{\rm ds}\mapsto\exp(\tfrac i2\theta\,\gamma^{\rm ch}_{\rm LL}\otimes\tau_3)\hat\Psi_{\rm ds}$ with $\tan\theta=\upsilon_\star/m_{\rm ds}$ turns the mass
matrix into the ordinary mass $m_\star1_8$ (check B3) and turns the generator $T^1_{\rm I}$ into
$\cos\theta\,T^1_{\rm I}\pm\sin\theta\,\tfrac12\gamma^{\rm ch}_{\rm LL}\otimes\tau_2$ (check B3b): a mixture of a vector generator, whose current is
conserved for equal masses and gives no mass, and an axial generator, whose current is not conserved by the mass $m_\star$.
The gauge-boson mass is the coupling times the decay constant of the axial part:
$$m_{\mathcal Y}=g_{\rm I}\,\sin\theta\,f(m_\star)=g_{\rm I}\frac{\upsilon_\star}{m_\star}f(m_\star),\qquad
f(M)^2=\frac{M^2}{4\pi^2}\Big[\ln\Big(1+\frac{\mathsf k_{\max}^2}{M^2}\Big)-\frac{\mathsf k_{\max}^2}{\mathsf k_{\max}^2+M^2}\Big].$$
The formula for $f$ is the decay constant of the Nambu-Jona-Lasinio model for one colour and the same cutoff, taken
from the literature (Klevansky 1992); it was evaluated, not re-derived, by the programs. For the benchmark,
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
compatible with the first breaking.

**Why the zeugon attracts this pair.** The exchange of one massless vector boson between two slow particles with charges
$q_1$, $q_2$ under its ${\rm U}(1)$ gives the potential energy $+q_1q_2/(4\pi r)$ at distance $r$: like charges repel, unlike
charges attract (the Coulomb law, derived from one-boson exchange in textbooks of quantum field theory). The members $(+)$
and $(-)$ have the zeugon charges $+\tfrac12g_{\rm I}$ and $-\tfrac12g_{\rm I}$, and both have the charge $g_{\rm N}$ under
${\rm U}(1)_{\rm N}$. Hence, at distances larger than $1/m_{\mathcal Y}$,
$$V_{(+)(-)}(r)=-\frac{g_{\rm I}^2}{16\pi r}+\frac{g_{\rm N}^2}{4\pi r}=-\frac{g_{\rm I}^2/4-g_{\rm N}^2}{4\pi r}:$$
the zeugon attracts the pair $(+)(-)$, the fermion-number boson repels it, and **the net force is attractive exactly when
$g_{\rm N}<g_{\rm I}/2$**. Two members of the same kind, $(+)(+)$ or $(-)(-)$, are repelled by both bosons. The zeugon thus
selects the pair $\hat{\mathcal K}$: it is the gauge boson that yokes the two dark spinors of the pair together. The exchange of
the massive $\mathcal Y^{1,2}_\mu$ acts only at distances below $1/m_{\mathcal Y}$ and is not evaluated in this document.

## 7. The second breaking (statement; its proof is the subject of the condensation documents)

If the pairs condense, $\langle\hat{\mathcal K}\rangle\ne0$, the vacuum is no longer invariant under ${\rm U}(1)_{\rm N}$ (the pair
has $N_{\rm f}=2$; only the sign change $\hat\Psi_{\rm ds}\mapsto-\hat\Psi_{\rm ds}$ survives), while ${\rm U}(1)_{\rm cust}$ survives (the pair has
$T^3_{\rm I}=0$). The chain of breakings is then
$${\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}\times{\rm ISL}(2,\mathbb C)\ \longrightarrow\ {\rm U}(1)_{\rm cust}\times{\rm U}(1)_{\rm N}\times{\rm ISL}(2,\mathbb C)\ \longrightarrow\ {\rm U}(1)_{\rm cust}\times{\rm ISL}(2,\mathbb C),$$
the first arrow by $\Upsilon^\iota$, the second by $\hat{\mathcal K}$; the breaking of the translations of ${\rm ISL}(2,\mathbb C)$ by the tetrad
(gravity document) leaves ${\rm SL}(2,\mathbb C)\times{\rm U}(1)_{\rm cust}$, with ${\rm U}(1)_{\rm N}$ as the "unknown" factor of the task at the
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

**Established (by exact algebra or by three agreeing programs).** The algebra of the pairs (checks P0-P2); the spectrum and
the pattern of the first breaking (checks B1-B4); the gap equation, the critical coupling and the numbers of Section 5.3;
the sign of the zeugon force.

**Assumed or taken from the literature.** The mean-field treatment of $V_{\rm ds}$ (fluctuations of $\Upsilon^\iota$ are neglected);
the formula for $f$; the absence of anomalies for vector-like couplings; the Coulomb law for one-boson exchange. The
four-fermion potential with a cutoff is an effective description, valid for momenta below $\mathsf k_{\max}$.

**Not done here.** The condensation of the pairs (items [4], [5]); the coupling to gravity and the breaking of the
translations (item [7]); dark matter and dark energy (items [3], [6]); the effect of the exchange of $\mathcal Y^{1,2}_\mu$ on the pair.

## 10. Provenance

| item | value |
|:--|:--|
| programs | `code/wolfram/check_dark_sector.wls` (8 exact checks, 2 s); `code/rust/dark_breaking` (under 1 s); `code/python/dark_breaking.py` (under 1 s); `code/wolfram/dark_breaking.wls` (6 s, also the figure) |
| how to run | `timeout -k 10 360 wolframscript -file code/wolfram/check_dark_sector.wls`; `cd code/rust/dark_breaking && cargo run --release`; `python3 code/python/dark_breaking.py`; `timeout -k 10 360 wolframscript -file code/wolfram/dark_breaking.wls` |
| reports | `reports/dark/algebra_wolfram.tsv`, `first_breaking_rust.tsv`, `first_breaking_python.tsv`, `first_breaking_wolfram.tsv`, `potential_rust.tsv` |
| figure | `figures/fig_first_breaking.pdf` and `.png` |
| software | Rust 1.100.1; Python 3.15.2 (standard library); Mathematica 15.0.1 with WolframScript 1.14.0; computer M5MAX |
| a correction made | the first version of the Wolfram figure recomputed a constant inside the plot and produced warnings; the constant is now computed before the plot, and the figure was inspected |
| written by | the assistant of PROJECT gq, for Patrick Lee Nash, Ph.D.; 5 December 2026 |

**References.** Y. Nambu and G. Jona-Lasinio, Phys. Rev. 122, 345 (1961). S. P. Klevansky, Rev. Mod. Phys. 64, 649 (1992).
M. E. Peskin and D. V. Schroeder, *An Introduction to Quantum Field Theory* (Addison-Wesley, 1995). T. W. B. Kibble,
J. Math. Phys. 2, 212 (1961). E. A. Lord, Proc. Camb. Phil. Soc. 69, 423 (1971).
