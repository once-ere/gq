# MASTER provenance of PROJECT gq: the symbols of the input files, their identification, and the unique symbols of gq
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 11 (version 11 adds the names of the states of two dark spinors with orbital angular momentum, and records in Section 8 what was found in them; version 10 adds the symbols of the bound pair of two slow dark spinors and of its two spin states, and records in Section 8 a second fault of the project in the same matter; version 9 adds the symbols of the forces between two dark spinors in the pair channels, which were computed after a fault of the project that this file records in Section 8; version 8 completes the survey of the letters: the program that lists them had a gap, which is closed; the manuscript was surveyed again, and the six earlier documents of the project, their provenance files and their figures were brought into line with the registry; version 7 adds the symbols of the manuscript "Toward Quantum Gravity" and removes the collisions that a survey of every letter of the manuscript found; version 6 adds the symbols of the motion of the superfluid in time and removes three collisions of the project with itself; version 5 puts in the author's definition of the group XXX of the task; version 1 of 4 December 2026; versions 2 and 3 added the symbols of the study of Lord's paper, of the dark sector and of the superfluid; version 4 adds the symbols of the gravity stage and of the dark energy stage, separates the Planck mass from the reduced Planck mass, and no longer mentions other documents)

## 0. What this file is, and how to read it

**Purpose.** PROJECT gq builds a gauge theory of a new fermion field, the *dark spinor*, and of its condensation into a
superfluid, and relates it to gravitation and cosmology. The project starts from 28 input files of its author (papers,
Mathematica notebooks and a written context). These files often use **the same symbol for completely different
objects**; for example the Greek letter $\tau$ denotes the isospin Pauli matrices in one file and real $8\times 8$
generators of a Clifford algebra in another. Rule 8 of the project demands that this problem be handled without any
ambiguity, and that the solution be proved by a MASTER provenance. This file is that MASTER provenance. It contains:

1. the conventions of PROJECT gq (Section 1);
2. the **registry of the unique symbols** of PROJECT gq, with the definition of every symbol (Section 2);
3. the list of the input files, with a fingerprint of each (Section 3);
4. the method of the audit, and its limits (Section 4);
5. for each input file: what it is, the symbols that it uses in a way that matters to gq, the collisions with other files
   or with gq, and the remedy (Section 5);
6. a table of all collisions, symbol by symbol (Section 6);
7. the rules by which the unique symbols are promulgated and used in every later file of gq (Section 7);
8. the open points of this audit (Section 8), and the record of how it was made (Section 9).

**Self-containment.** Every symbol that this file uses is defined in this file. When the file *describes* a symbol of an
input file (for example "in the notebook `4+4.nb`, $\tau[A]$ is a real $8\times8$ matrix"), the description says what the
symbol means there; it does not ask the reader to open that file.

**Version.** This is version 10. The registry of Section 2 contains every symbol that gq has fixed so far. Each later stage
of the project that needs a new symbol adds it here first, checks it against Section 6, and raises the version number.
A symbol that is not in this registry may not be used in a gq document.

**Words used in this file.** A *symbol* is a written sign (a letter in a given font, with its decorations) that names a
mathematical object. A *collision* is the use of one symbol for two different objects. A *decoration* is a subscript or
superscript in roman type (as the "LL" in $M_{\rm LL}$, the "ds" in $V_{\rm ds}$), an accent (hat, bar, tilde) or a
change of font (bold, sans-serif, calligraphic, fraktur); in gq a decoration is part of the name, so that $g_{\rm I}$
and $g_{\mu\nu}$ are different symbols. An *index* is a letter that runs over a set of values (for example $\mu$ runs over
$0,1,2,3$); a letter used as an index never names an object at the same time. A *remedy* is the action that removes a
collision: a translation into the symbols of gq, a renaming, or a rule.

## 1. Conventions of PROJECT gq

**Units.** The speed of light $c$, the reduced Planck constant $\hbar$ and the Boltzmann constant $k_{\rm B}$ are set to 1:
time and length are measured in one unit, and energy, momentum, mass and temperature in its inverse. Newton's constant
of gravitation is written $G_{\rm Newton}$; the *Einstein coupling* is $\kappa_{\rm E}=8\pi G_{\rm Newton}$ and the
*Planck mass* is $M_{\rm Pl}=G_{\rm Newton}^{-1/2}\approx1.2209\times10^{19}\ {\rm GeV}$, and the *reduced Planck mass* is
$\bar M_{\rm Pl}=(8\pi G_{\rm Newton})^{-1/2}=\kappa_{\rm E}^{-1/2}\approx 2.435\times10^{18}\ {\rm GeV}$. (Versions 1 to 3 of this file gave the name
$M_{\rm Pl}$ to the reduced mass, while every result of the project used it for $G_{\rm Newton}^{-1/2}$; version 4 removes this
collision of the project with itself.)

**Space-time and metric.** Flat space-time is M31: the real four-dimensional space of the Hermitian $2\times2$ complex
matrices $x^\mu\sigma_\mu$ (equivalently, of the Hermitian bi-quaternions, Section 2.3), with the coordinates $x^\mu$,
$\mu=0,1,2,3$, the time $t=x^0$ first. The **Minkowski metric** is
$$\eta_{\mu\nu}={\rm diag}(+1,-1,-1,-1),$$
so that a time-like interval is positive. This is the convention of the context M31 and of Lord's 1971 paper; several
input files use other conventions (Section 6, row $\eta$), and every formula taken from them is converted first.

**Summation.** An index that appears twice in one term, once up and once down, is summed over its range.

**Dirac matrices.** The chiral (Weyl) basis of the context M31 is used:
$$\gamma^0_{\rm LL}=\begin{pmatrix}0&\sigma_0\\ \sigma_0&0\end{pmatrix},\qquad
\gamma^j_{\rm LL}=\begin{pmatrix}0&\sigma_j\\ -\sigma_j&0\end{pmatrix},\qquad
\gamma^{\rm ch}_{\rm LL}=i\gamma^0_{\rm LL}\gamma^1_{\rm LL}\gamma^2_{\rm LL}\gamma^3_{\rm LL}={\rm diag}(-1,-1,+1,+1),$$
with the Pauli matrices $\sigma_\mu$ of Section 2.2. They obey the *Clifford relation*
$\gamma^\mu_{\rm LL}\gamma^\nu_{\rm LL}+\gamma^\nu_{\rm LL}\gamma^\mu_{\rm LL}=2\eta^{\mu\nu}1_4$. The chirality matrix is
written $\gamma^{\rm ch}_{\rm LL}$ and never $\gamma^5$, because the input files use $\gamma^5$, $\gamma_5$, $\chi_{17}$
and $\omega_{17}$ for chirality matrices of different sizes and signs.

**Levi-Civita symbols.** In three dimensions, ${\rm sgn}(j,k,l)$ is $+1$ for an even permutation of $(1,2,3)$, $-1$ for an
odd one, and $0$ if two arguments are equal. In four dimensions, $\varepsilon_{\rm LC}^{\mu\nu\rho\kappa}$ is totally
antisymmetric with $\varepsilon_{\rm LC}^{0123}=+1$; lowering all four indices with $\eta$ gives
$\varepsilon_{{\rm LC}\,0123}=-1$. (Lord 1971 uses a symbol with the *lower* value $+1$; see Section 5.1.)

**The cutoff and the cosmological constant** are different symbols: the cosmological constant is $\Lambda$; a momentum
cutoff is $\mathsf k_{\max}$. The letter $\Lambda$ never denotes a cutoff or a Lorentz matrix in gq.

## 2. The registry of the unique symbols of PROJECT gq (version 11)

Each row gives the symbol and its one meaning in gq. Symbols marked "context" in a heading are taken over, with the
same meaning, from the author's context file on M31 (Section 5.11); they are defined here again, because this file
must be complete in itself.

### 2.1 Numbers, indices, operations

| symbol | meaning in gq |
|:--|:--|
| $\mathbb R$, $\mathbb C$ | the real and the complex numbers |
| $i$ | the imaginary unit, $i^2=-1$ (never an index in gq) |
| $z^*$, ${\rm Re}\,z$, ${\rm Im}\,z$, $\vert z\vert$ | complex conjugate, real part, imaginary part, modulus of a complex number $z$ |
| $\mu,\nu,\rho,\kappa,\lambda$ | coordinate (space-time) indices, values $0,1,2,3$ |
| $I,J,K,L$ | frame (tetrad, local Lorentz) indices, values $0,1,2,3$; raised and lowered with $\eta^{IJ}$, $\eta_{IJ}$ |
| $j,k,l$ | indices of the three directions of space and of the imaginary quaternion units, values $1,2,3$ |
| $\iota,\iota'$ | indices of dark isospin (the adjoint, three-valued), values $1,2,3$ |
| $(+)$, $(-)$ | the two members of a dark-isospin doublet, with $T^3_{\rm I}=+\tfrac12$ and $-\tfrac12$ |
| $p$ | index of the octonion units, values $0,\dots,7$ |
| $a,b$ | row and column of a matrix, or component of a column |
| $s,s'$ | the two spin states of a Dirac particle, values $1,2$ (changed in version 4: the letter $r$ is the radial coordinate, Section 2.4) |
| $\ell,\ell'$ | labels of modes (of creation and annihilation operators, of Kohn-Sham orbitals, or of the pair states of the superfluid: a momentum of the grid of the momentum integral together with the kind of pair, particles or antiparticles) |
| ${\rm sgn}(j,k,l)$ | three-dimensional Levi-Civita symbol (Section 1) |
| $\varepsilon_{\rm LC}^{\mu\nu\rho\kappa}$ | four-dimensional Levi-Civita symbol, $\varepsilon_{\rm LC}^{0123}=+1$ |
| $\delta_{ab}$, $\delta^\mu_\nu$ | Kronecker symbol: 1 if the two indices are equal, 0 otherwise |
| $\eta_{\mu\nu}$, $\eta_{IJ}$ | Minkowski metric ${\rm diag}(1,-1,-1,-1)$, in coordinate or in frame indices |
| $X^{\mathsf T}$, $X^*$, $X^\dagger$ | transpose, complex conjugate, Hermitian conjugate of a matrix $X$ |
| ${\rm tr}$, $\det$, $1_n$, $\otimes$ | trace, determinant, $n\times n$ unit matrix, Kronecker product (first factor slower) |
| $[X,Y]$, $\{X,Y\}$ | commutator $XY-YX$, anticommutator $XY+YX$ |
| $X$, $Y$, $Z$ (italic capitals) | placeholder matrices inside one statement or proof |
| $\mu',\nu'$; $I',J',K'$ | further coordinate indices and further frame indices, where one formula needs more than the five and the four letters above: the same letters with a prime. A prime on an index has no other meaning (version 8) |
| $a_1,a_2,\dots$; $b$ | the Dirac indices of a spinor that has several of them (the letters $a,b$ of the row above, numbered), values $1,2,3,4$ (version 8) |
| $n$ | a whole number that is not specified further: the size of the unit matrix $1_n$, or the number of Dirac indices of a spinor (version 8) |
| $d$ in front of a variable; $ds^2$ | the differential of that variable ($d^3k$, $d^4x$: elements of volume); the line element $g_{\mu\nu}dx^\mu dx^\nu$ of a space-time, which is one symbol (the letter $s$ alone is a spin state) (version 8) |
| $e$ with an exponent; $O(\cdot)$ | Euler's number (the bold $\mathbf e_p$ are the octonion units and the fraktur $\mathfrak e$ is the tetrad); terms of the order of the argument (version 8) |
| $[X]_{\mu\nu}$ | the entry of a matrix $X$ in row $\mu$ and column $\nu$ (no index is moved with $\eta$) |

### 2.2 Matrices of fixed meaning (context)

| symbol | meaning in gq |
|:--|:--|
| $\sigma_0,\sigma_1,\sigma_2,\sigma_3$ | the Pauli matrices: $\sigma_0=1_2$, $\sigma_1=\begin{pmatrix}0&1\\1&0\end{pmatrix}$, $\sigma_2=\begin{pmatrix}0&-i\\i&0\end{pmatrix}$, $\sigma_3=\begin{pmatrix}1&0\\0&-1\end{pmatrix}$; also written $\sigma^\mu=\sigma_\mu$ (the index is a label) |
| $\bar\sigma^\mu$ | the partners $(\sigma_0,-\sigma_1,-\sigma_2,-\sigma_3)$ |
| $\tau_\iota$ | the Pauli matrices $\sigma_1,\sigma_2,\sigma_3$ when they act on a dark-isospin index |
| $\mathsf E_{\rm LL}$ | $i\sigma_2=\begin{pmatrix}0&1\\-1&0\end{pmatrix}$ (the two-dimensional antisymmetric "spinor metric") |
| $\gamma^\mu_{\rm LL}$, $\gamma^{\rm ch}_{\rm LL}$ | Dirac matrices in the chiral basis and the chirality matrix (Section 1) |
| $\Sigma^{\mu\nu}$ | spin matrices $\tfrac i4[\gamma^\mu_{\rm LL},\gamma^\nu_{\rm LL}]$; with frame indices, $\Sigma^{IJ}$ |
| $C_{\rm LL}$ | charge-conjugation matrix $i\gamma^2_{\rm LL}\gamma^0_{\rm LL}={\rm diag}(\mathsf E_{\rm LL},-\mathsf E_{\rm LL})$ |
| $\mathsf{Sing}$ | the pairing matrix $C_{\rm LL}\gamma^{\rm ch}_{\rm LL}=-{\rm diag}(\mathsf E_{\rm LL},\mathsf E_{\rm LL})$; antisymmetric and Lorentz invariant |

### 2.3 Algebras, groups, the super-loop (context)

| symbol | meaning in gq |
|:--|:--|
| $\mathbf e_0,\dots,\mathbf e_7$ | the units of the octonions (bold); $\mathbf e_0,\dots,\mathbf e_3$ those of the quaternions, with $\mathbf e_j\mathbf e_k=-\delta_{jk}\mathbf e_0+{\rm sgn}(j,k,l)\mathbf e_l$ |
| $\mathbb H$, $\mathbb H_{\mathbb C}$ | quaternions; bi-quaternions (quaternions with complex coefficients, $i$ commuting with every unit) |
| $\mathbb B_{\rm LL}$, $\mathbb L_{\rm LL}$ | bi-octonions (octonions with complex coefficients); the Lorentz super-loop, the bi-octonions of norm 1 |
| $N_{\rm LL}(\mathbf x)$ | the norm: the sum of the squares of the (complex) coefficients of $\mathbf x$ |
| $M_{\rm LL}(\mathbf b)$ | the $2\times2$ matrix of a bi-quaternion: $M_{\rm LL}(\mathbf e_0)=\sigma_0$, $M_{\rm LL}(\mathbf e_j)=-i\sigma_j$, extended linearly |
| $\mathbf g$, $\mathbf h$ (bold) | unit bi-quaternions, $N_{\rm LL}=1$; $M_{\rm LL}$ maps them one-to-one onto ${\rm SL}(2,\mathbb C)$ |
| $\tilde{\mathbf g}$ | the complex conjugate $\mathbf g^*$; $M_{\rm LL}(\tilde{\mathbf g})=(M_{\rm LL}(\mathbf g)^\dagger)^{-1}$ |
| $\mathbf v$ (bold) | a unit real quaternion; $M_{\rm LL}(\mathbf v)\in{\rm SU}(2)$ |
| $\varphi^{\rm LL}_{\mathbf g,\mathbf v}$ | the automorphisms $\mathbf a+\mathbf b\mathbf e_4\mapsto\mathbf g\mathbf a\bar{\mathbf g}+(\mathbf v\mathbf b\bar{\mathbf g})\mathbf e_4$ of the bi-octonions ($\bar{\mathbf g}$: sign change of the imaginary coefficients) |
| $\mathsf L_{\rm LL}(\mathbf g)$ | the real $4\times4$ Lorentz matrix with entries $\tfrac12{\rm tr}(\sigma_\mu M_{\rm LL}(\mathbf g)\sigma_\nu M_{\rm LL}(\mathbf g)^\dagger)$ |
| $\mathsf S_{\rm LL}(\mathbf g)$ | the $4\times4$ spinor matrix ${\rm diag}(M_{\rm LL}(\tilde{\mathbf g}),M_{\rm LL}(\mathbf g))$ acting on Dirac spinors |
| $\mathfrak s_{\rm LL}$ | the spinor charges: the bi-octonions $\mathbf b\,\mathbf e_4$ with $\mathbf b\in\mathbb H_{\mathbb C}$ (eight real directions) |
| ${\rm SL}(2,\mathbb C)$, ${\rm SU}(2)$, ${\rm SO}_0(3,1)$ | the $2\times2$ complex matrices of determinant 1; its unitary subgroup; the proper orthochronous Lorentz group |
| $\phi$ | a classical scalar field; in the results of gq only as $\delta\phi$, the fluctuation of one component of an order parameter. Never a two-component spinor (those are $\psi_{\rm L}$, $\psi_{\rm R}$, $\zeta$ of Section 2.7) (version 7) |
| $\Phi$ | a state (vector) of a Hilbert space; never a field |

### 2.4 Space-time and gravitation (new in gq)

| symbol | meaning in gq |
|:--|:--|
| M31 | flat space-time (Section 1) |
| $\mathcal M$ | the curved space-time of gq: a four-dimensional manifold with a tetrad field |
| $x^\mu$, $t=x^0$, $\partial_\mu$ | coordinates, time, partial derivative $\partial/\partial x^\mu$ |
| $\mathfrak e^I{}_\mu$, $\mathfrak e_I{}^\mu$ | the tetrad (vierbein, coframe) and its inverse, $\mathfrak e^I{}_\mu\mathfrak e_J{}^\mu=\delta^I_J$ (fraktur e; never the bold octonion unit $\mathbf e_p$) |
| $\vert\mathfrak e\vert$ | $\det(\mathfrak e^I{}_\mu)$ |
| $g_{\mu\nu}$, $g^{\mu\nu}$ | the metric $\eta_{IJ}\mathfrak e^I{}_\mu\mathfrak e^J{}_\nu$ and its inverse (italic $g$ with two Greek indices only) |
| $\omega^{IJ}{}_\mu$ | the spin connection (the gauge field of ${\rm SL}(2,\mathbb C)$), $\omega^{IJ}{}_\mu=-\omega^{JI}{}_\mu$ |
| $\mathfrak b^I{}_\mu$ | the gauge field of the translations (fraktur b) |
| $\mathcal X^I$ | the Cartan (Poincare-Higgs) field, a four-vector of the local Lorentz group; $\mathfrak e^I{}_\mu=\partial_\mu\mathcal X^I+\omega^I{}_{J\mu}\mathcal X^J+\mathfrak b^I{}_\mu$ |
| $\Omega_\mu$ | the spinor connection $\tfrac18\omega_{IJ\mu}[\gamma^I_{\rm LL},\gamma^J_{\rm LL}]$ (a $4\times4$ matrix) |
| $\Gamma^\rho{}_{\mu\nu}$ | the affine connection (three indices); its symmetric part, when the torsion is zero, is the Christoffel symbol |
| $\mathcal T^\rho{}_{\mu\nu}$ | the torsion tensor (calligraphic T with three indices) |
| $R^\rho{}_{\kappa\mu\nu}$, $R_{\mu\nu}$, $R$ | curvature (Riemann) tensor, Ricci tensor, scalar curvature |
| $C^{\rm Weyl}_{\mu\nu\rho\kappa}$ | the Weyl (conformal curvature) tensor |
| $G_{\mu\nu}$ | Einstein tensor $R_{\mu\nu}-\tfrac12g_{\mu\nu}R$ |
| $\Lambda$ | the cosmological constant (and nothing else) |
| $\Theta_{\mu\nu}$ | the energy-momentum tensor, the source in Einstein's equations $G_{\mu\nu}=\kappa_{\rm E}\Theta_{\mu\nu}$ (changed in version 4: versions 1 to 3 reserved $T^{\mu\nu}$, but the letter $T$ is the generator of dark isospin) |
| $G_{\rm Newton}$, $\kappa_{\rm E}$, $M_{\rm Pl}$, $\bar M_{\rm Pl}$ | Newton's constant; $8\pi G_{\rm Newton}$; the Planck mass $G_{\rm Newton}^{-1/2}$; the reduced Planck mass $\kappa_{\rm E}^{-1/2}$ (Section 1) |
| $a_{\rm FL}(t)$, $H_{\rm FL}$ | scale factor and Hubble rate $\dot a_{\rm FL}/a_{\rm FL}$ of a Friedmann-Lemaitre-Robertson-Walker universe |
| $\rho_{\rm E}$, $P_{\rm E}$, $w_{\rm E}$ | energy density, pressure, equation-of-state parameter $P_{\rm E}/\rho_{\rm E}$ |
| $\alpha_{\rm g}(x)$ | the function of an abelian gauge transformation |
| $\gamma^\mu$, $\gamma^I$ | Dirac matrices with a coordinate index, $\mathfrak e_I{}^\mu\gamma^I$ (they depend on the point), and with a frame index (the constant matrices $\gamma^I_{\rm LL}$, written without the subscript where frames are used) (version 4) |
| $\mathsf S(x)$, $\mathsf L(x)$, $\mathsf U(x)$ | a local Lorentz transformation of spinors and its Lorentz matrix, $\mathsf S^{-1}\gamma^I\mathsf S=\mathsf L^I{}_J\gamma^J$; a local transformation of the compact group (version 4) |
| $\mathcal A_\mu$ | the $2\times2$ matrix $g_{\rm I}\mathcal Y^\iota_\mu\tfrac12\tau_\iota+g_{\rm N}\mathcal B_\mu1_2$ of the compact gauge fields (version 4) |
| $R^I{}_{J\mu\nu}$ | the curvature of the spin connection (version 4) |
| $\mathfrak K_{IJK}$ | the contortion: the difference between the spin connection and the torsion-free one (fraktur K; the calligraphic $\hat{\mathcal K}$ is the pair operator) (version 4). Until version 6 this row wrote the third index with the letter $M$, which is not a frame index of Section 2.1 (version 7) |
| $\mathcal J^I_{\rm ax}$ | the axial current $\bar\Psi(\gamma^I\gamma^{\rm ch}\otimes1_2)\Psi$ of the dark spinor (version 4) |
| $r$, $\Phi_{\rm gr}(r)$, $m_{\rm gr}(r)$ | the radial coordinate of a static, spherically symmetric space-time, and the two functions of its metric: the gravitational potential and the mass inside the radius $r$ (version 4) |
| $\theta_{\rm sph}$, $\phi_{\rm sph}$, $\lambda_{\rm gr}(r)$ | the polar angle and the azimuth of a static, spherically symmetric space-time; the function with $e^{-\lambda_{\rm gr}}=\sqrt{1-2G_{\rm Newton}m_{\rm gr}/r}$ (version 8) |
| $R_{\rm ball}$, $M_{\rm ball}$, $\mu_{\rm c}$ | radius, mass and central chemical potential of a static ball of the superfluid (version 4) |
| $\Omega_K$, $\omega_{IJK}$, $\mathcal T_{IJK}$ | the spinor connection and the spin connection with the direction given by a frame index, $\Omega_K=\mathfrak e_K{}^\mu\Omega_\mu$ and $\omega_{IJK}=\omega_{IJ\mu}\mathfrak e_K{}^\mu$; the torsion with frame indices, $\mathfrak K_{IJK}-\mathfrak K_{IKJ}$ (version 8) |
| $\rho_{\rm vac}$ | the energy density of the vacuum (version 8) |
| $V_{\rm torsion}(\vec r)$, $\vec\sigma_{(+)}$, $\vec\sigma_{(-)}$ | the two-body potential that the contact term of torsion gives between a member $(+)$ and a member $(-)$; the Pauli matrices that act on the spin of the member $(+)$ and of the member $(-)$ (version 8) |
| $c_{\rm s}$ | the speed of sound of a fluid (version 4; the same as the speed of the phase mode of Section 2.5) |
| $z$, $\mathsf N$, $H_0$, $\mathsf h$ | the redshift $1/a_{\rm FL}-1$; the logarithm $\ln a_{\rm FL}$; the Hubble rate today; $H_{\rm FL}/H_0$ (version 4) |
| $\rho_{\rm crit}$ | the critical density $3H_0^2\bar M_{\rm Pl}^2$ (version 4) |
| $\Omega_{\rm mat}$, $\Omega_{\rm rad}$, $\Omega_{\rm cdm}$, $\Omega_{\rm A}$ | present energy densities in units of $\rho_{\rm crit}$: all matter, radiation, cold dark matter, an oscillating axial mode. The letter $\Omega$ with a roman subscript is always such a ratio; with a Greek index it is the spinor connection (version 4) |
| $w_{\rm de}$, $w_0$, $w_a$ | the equation of state of the dark energy, and the two numbers of its description $w_0+w_a(1-a_{\rm FL})$ (version 4) |
| $\xi_{\mathcal Z}$, $\Delta N_{\rm eff}$ | the temperature of a gas of zeugons divided by that of the photons; the energy density of extra radiation in units of that of one kind of neutrino (version 4) |
| $M_\odot$ | the mass of the Sun (version 4) |
| $\mathsf K_{\rm gas}$, $C_{\rm LE}$ | the constant in the pressure $\mathsf K_{\rm gas}\rho_{\rm E}^{5/3}$ of a cold gas of fermions; the constant in the relation $M_{\rm ball}R_{\rm ball}^3=C_{\rm LE}/(G_{\rm Newton}^3m^8)$ for a ball of such a gas of particles of mass $m$ (version 4) |

### 2.5 The dark sector (new in gq)

| symbol | meaning in gq |
|:--|:--|
| $\hat\Psi_{\rm ds}$ | **the dark spinor**: a quantized field whose components are anticommuting (Grassmann) operators; a four-component Dirac spinor that is also a doublet of dark isospin, so eight complex components $\hat\Psi_{\rm ds}=\hat\psi^{(+)}_{\rm ds}\otimes(1,0)^{\mathsf T}+\hat\psi^{(-)}_{\rm ds}\otimes(0,1)^{\mathsf T}$ |
| $\Psi_{\rm ds}$ | the same field without the hat: a field of Grassmann numbers, used in functional integrals |
| $\bar{\hat\Psi}_{\rm ds}$ | the Dirac adjoint $\hat\Psi^\dagger_{\rm ds}(\gamma^0_{\rm LL}\otimes1_2)$ |
| $\psi$ | a generic (classical) Dirac spinor |
| $G_{\rm gq}$ | the gauge group of gq, $G_{\rm cg}\times G_{\rm ncg}$ |
| $G_{\rm cg}$ | the compact part, ${\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}$ |
| $G_{\rm XXX}$ | the part of the gauge group that the author's task calls XXX. His definition: the gauge group is ${\rm SL}(2,\mathbb C)$ combined, as a semidirect product, with XXX. For gq: $G_{\rm gq}={\rm SL}(2,\mathbb C)\ltimes G_{\rm XXX}$ with $G_{\rm XXX}=\mathbb R^{3,1}\times{\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}$, the translations together with the compact group; ${\rm SL}(2,\mathbb C)$ acts on $G_{\rm XXX}$ by Lorentz-transforming the translations. Its gauge fields are $\mathfrak b^I{}_\mu$, $\mathcal Y^\iota_\mu$ and $\mathcal B_\mu$ (version 5) |
| $\mathcal D_I$ | the full covariant derivative with a frame index, $\mathfrak e_I{}^\mu\mathcal D_\mu$: it contains the gauge fields of ${\rm SL}(2,\mathbb C)$ and of $G_{\rm XXX}$ (the translation field through the tetrad) (version 5) |
| $G_{\rm ncg}$ | the non-compact part, ${\rm ISL}(2,\mathbb C)={\rm SL}(2,\mathbb C)\ltimes\mathbb R^{3,1}$, the covering group of the Poincare group |
| ${\rm SU}(2)_{\rm I}$, ${\rm U}(1)_{\rm N}$ | dark isospin; dark fermion number |
| ${\rm U}(1)_{\rm cust}$ | the custodial group: the subgroup of ${\rm SU}(2)_{\rm I}$ generated by $T^3_{\rm I}$ that survives the first breaking |
| $T^\iota_{\rm I}$ | dark-isospin generators $1_4\otimes\tfrac12\tau_\iota$ |
| $N_{\rm f}$ | dark fermion number: $+1$ on $\hat\Psi_{\rm ds}$, $-1$ on its antiparticle, $+2$ on a pair |
| $g_{\rm I}$, $g_{\rm N}$ | gauge couplings of ${\rm SU}(2)_{\rm I}$ and of ${\rm U}(1)_{\rm N}$ |
| $\mathcal Y^\iota_\mu$, $\mathcal Y^\iota_{\mu\nu}$ | gauge field and field strength of dark isospin |
| $\mathcal Y^{\pm}_\mu$ | $(\mathcal Y^1_\mu\mp i\mathcal Y^2_\mu)/\sqrt2$ |
| $\mathcal Z_\mu$, $\mathcal Z_{\mu\nu}$ | **the zeugon** (from the Greek *zeugos*, a yoked pair): the gauge field $\mathcal Y^3_\mu$ of ${\rm U}(1)_{\rm cust}$, and its field strength |
| $\mathcal B_\mu$, $\mathcal B_{\mu\nu}$ | gauge field and field strength of dark fermion number |
| $\mathcal D_\mu$ | the full gauge-covariant derivative of the dark spinor (gravitational and dark parts) |
| $V_{\rm ds}$ | the self-interaction potential of the dark spinor. Version 1: $m_{\rm ds}\bar\Psi\Psi-\tfrac12G_{\rm P}\sum_\iota P_\iota^2$; version 2 (version 4 of this file): $m_{\rm ds}\bar\Psi\Psi-\tfrac12G_{\rm P}\sum_\iota(S_\iota^2+P_\iota^2)$ |
| $S_\iota$, $P_\iota$ | the bilinears $\bar\Psi(1_4\otimes\tau_\iota)\Psi$ (scalar, isovector) and $\bar\Psi(i\gamma^{\rm ch}\otimes\tau_\iota)\Psi$ (pseudoscalar, isovector) of the dark spinor $\Psi=\hat\Psi_{\rm ds}$ (version 4) |
| $m_{\rm ds}$ | the mass parameter of the dark spinor in $V_{\rm ds}$ (may be zero) |
| $G_{\rm P}$ | the coupling of the quartic term of $V_{\rm ds}$ in the pseudoscalar, isovector channel |
| $\Upsilon^\iota$, $\upsilon_\star$ | the order parameter of the first breaking (a composite isovector of mass dimension 1), $\Upsilon^\iota=-G_{\rm P}\langle P_\iota\rangle$, and its vacuum value |
| $\Xi^\iota$ | the scalar order parameter of version 2 of the potential, $\Xi^\iota=-G_{\rm P}\langle S_\iota\rangle$ (version 4; the letter $\Sigma$ is the spin matrix) |
| $I_1(M)$, $I_2(M)$ | the loop integrals $\int\frac{d^4k}{(2\pi)^4}(k^2+M^2)^{-1}$ and $\int\frac{d^4k}{(2\pi)^4}(k^2+M^2)^{-2}$ over Euclidean momenta with $\vert k\vert\le\mathsf k_{\max}$ (version 4) |
| $\mathsf M_{\rm op}$, $\mathsf C$, $\mathsf\Gamma$, $\mathsf Z$, $m_{\rm mode}$ | the mass matrix of the dark spinor for given order parameters; the matrix in the numerator of its propagator; the matrix through which a fluctuation of an order parameter couples to the dark spinor; the factor of the kinetic term of that fluctuation; its mass (version 4) |
| $\vec\Xi$, $\vec\Upsilon$; $\vert\vec\Xi\vert^2$, $\vert\vec\Upsilon\vert^2$ | the two order parameters as vectors of isospin space; their squared lengths, always written with the bars ($\Xi^2$ and $\Upsilon^2$ are the second components) (version 8) |
| $\mathsf A_{\rm op}$, $\mathsf B_{\rm op}$ | the combinations $m_{\rm ds}^2+\vert\vec\Xi\vert^2+\vert\vec\Upsilon\vert^2$ and $4\vert m_{\rm ds}\vec\Xi-\vec\Xi\times\vec\Upsilon\vert^2$ of the order parameters, which give the two masses $M_\pm^2=\mathsf A_{\rm op}\pm\sqrt{\mathsf B_{\rm op}}$ (version 8) |
| $\mathsf F$ | the decay constant that belongs to the angle $\beta_{\rm A}$ of the spinor, $\mathsf F^2=16m_\star^2I_2$; $f_{\rm A}=\mathsf F/4$ (version 8) |
| $\mathsf R$, $\beta_{\rm A}$ | the axial transformation $\exp(i\beta_{\rm A}\gamma^{\rm ch}\otimes1_2)$ of the dark spinor and its angle (version 4) |
| $\alpha_{\rm A}$, $\vartheta_{\rm A}$ | the angle between the scalar and the pseudoscalar order parameter (it changes by $2\beta_{\rm A}$ under the axial transformation); the axial angle $2\alpha_{\rm A}$, whose potential has the period $2\pi$ (version 4) |
| $\mathfrak a$, $f_{\rm A}$, $m_{\rm A}$, $V_{\rm A0}$ | the axial mode $f_{\rm A}\vartheta_{\rm A}$ (fraktur a); its decay constant; its mass; the height of its potential $\tfrac12V_{\rm A0}(1+\cos\vartheta_{\rm A})$ (version 4) |
| $F_{\rm A}$, $\mathsf v_0$, $\mathsf y$, $\delta_{\rm A}$, $\theta_{\rm i}$ | $f_{\rm A}/\bar M_{\rm Pl}$; $V_{\rm A0}/\rho_{\rm crit}$; $F_{\rm A}\,d\vartheta_{\rm A}/d\mathsf N$; the starting displacement of $\vartheta_{\rm A}$ from the top of its potential; its starting displacement from the bottom (version 4) |
| $\mathsf v$; $\rho_{\rm A}$, $P_{\rm A}$ | the potential of the axial angle in units of the critical density, $\tfrac12\mathsf v_0(1+\cos\vartheta_{\rm A})$; the energy density and the pressure of the axial mode (version 8) |
| $\phi_{\rm i}$ | the starting value of a classical scalar field $\phi$ that oscillates about the bottom of its potential (for the axial mode $\phi_{\rm i}=f_{\rm A}\theta_{\rm i}$) (version 8) |
| $J_{1/4}$; $J_3$, $J_5$ | the Bessel functions of the first kind of the order $\tfrac14$ (version 8) and of the orders 3 and 5 (version 11) |
| $V_{\rm cond}$ | the condensation energy density of the superfluid, the part of minus the pressure that the pairing adds (version 8) |
| $\mathsf s_{\ell,1}$, $\mathsf s_{\ell,2}$, $\mathsf s_{\ell,3}$; $k_\ell$ | the three components of the pseudospin $\vec{\mathsf s}_\ell$ (the programs call them `sx`, `sy`, `sz`); the momentum of the pair state $\ell$ (version 8) |
| $\delta\vert\Delta\vert$ | a small change of the amplitude of the pair field (version 8) |
| $m_\star$ | the mass of the dark spinor after the first breaking |
| $G_{\rm crit}$ | the critical value of $G_{\rm P}$ above which the first breaking occurs (added in version 2) |
| $G_{\rm pair}$, $\hat P$, $\chi$ | coupling of the reduced pairing interaction; its pair operator; the anomalous density $\langle\hat P\rangle$ per volume (version 3) |
| $\epsilon_k$, $\xi^\mp_k$, $E^\mp_k$ | $\sqrt{k^2+m_\star^2}$; $\epsilon_k\mp\mu_{\rm N}$; quasi-particle energies $\sqrt{(\xi^\mp_k)^2+\vert\Delta\vert^2}$ (version 3) |
| $\Delta_0$, $\varphi_\Delta$, $c_{\rm s}$ | ground-state value of the gap; phase of the pair field; speed of the phase mode (version 3) |
| $\Delta_{\rm KS}$, $\mu_{\rm KS}$ | Kohn-Sham pairing potential and chemical potential (version 3) |
| $\Delta_1$, $\Delta_2$ | the real and the imaginary part of the pair field $\Delta$ (version 6) |
| $\xi_\ell$, $E_\ell$, $\mathsf w_\ell$ | for the pair state $\ell$ of the superfluid: its energy variable ($\epsilon_k-\mu_{\rm N}$ for a pair of particles, $-(\epsilon_k+\mu_{\rm N})$ for a pair of antiparticles); $\sqrt{\xi_\ell^2+\vert\Delta\vert^2}$; its weight in a sum over the pair states (small sans-serif w; the capital letter is not used in gq, Section 6) (version 6) |
| $\vec{\mathsf s}_\ell$, $\vec{\mathsf b}_\ell$ | the pseudospin of the pair state $\ell$ (a vector of length $\tfrac12$: its first two components are the real and minus the imaginary part of the pair amplitude, its third measures the occupation of the pair state); the vector $(2\Delta_1,-2\Delta_2,-2\xi_\ell)$ about which it turns (sans-serif with an arrow; the fraktur $\mathfrak s_{\rm LL}$ is the set of spinor charges, the fraktur $\mathfrak b^I{}_\mu$ the translation gauge field, the bold $\mathbf b$ a bi-quaternion) (version 6) |
| $\omega_{\rm osc}$ | the frequency of a small oscillation of the pair field (the letter $\omega$ with frame indices is the spin connection) (version 6) |
| $\mathsf K_{11}$, $\mathsf K_{12}$, $\mathsf K_{22}$, $\mathsf J$, $\mathsf X$ | the kernels of the linear field equation of the pair field, $(4\Delta_0^2-\omega_{\rm osc}^2)\mathsf J$, $-i\omega_{\rm osc}\mathsf X$, $-\omega_{\rm osc}^2\mathsf J$, and the two sums over pair states in them, $\mathsf J=\sum_\ell\mathsf w_\ell/(2E_\ell(4E_\ell^2-\omega_{\rm osc}^2))$ and $\mathsf X=\sum_\ell\mathsf w_\ell\xi_\ell/(E_\ell(4E_\ell^2-\omega_{\rm osc}^2))$ (sans-serif; the calligraphic $\mathcal J_{\rm ax}$ is the axial current and the calligraphic $\mathcal X^I$ the Cartan field) (version 6) |
| $\mathsf Z_{\rm amp}$ | the coefficient of the kinetic term $\tfrac12\mathsf Z_{\rm amp}(\partial_t\vert\Delta\vert)^2$ of the amplitude of the pair field (version 6) |
| $G_{\rm i}$, $G_{\rm f}$, $\Delta_\infty$ | the pairing coupling before and after a sudden change; the late-time mean of $\vert\Delta(t)\vert$ after it (version 6) |
| $m_{\rm el}$, $m_{\rm mag}$, $m_{\rm D}$ | the electric and the magnetic mass of the gauge boson $\mathcal B_\mu$ in the superfluid; the screening mass of the zeugon in the unpaired gas (version 6) |
| $\alpha_{\mathcal Z}$, $G_{\mathcal Z}$ | $g_{\rm I}^2/(16\pi)$, the strength of the zeugon force between two dark spinors; the pairing coupling that the exchange of one zeugon provides (version 6) |
| $\theta_\star$ | the mixing angle of the first breaking: $\cos\theta_\star=m_{\rm ds}/m_\star$, $\sin\theta_\star=\upsilon_\star/m_\star$; the star marks, as in $\upsilon_\star$ and $m_\star$, a value at the minimum of the effective potential of the first breaking (version 9) |
| $\hat\Psi_\star$ | the dark spinor in the mass basis, defined by $\hat\Psi_{\rm ds}=\exp(-\tfrac i2\theta_\star\gamma^{\rm ch}_{\rm LL}\otimes\tau_3)\hat\Psi_\star$; its mass matrix is the number $m_\star$, and the particles of mass $m_\star$ are its quanta (version 9) |
| $G^{\rm ds}_{\rm pair}$, $G^{\rm ds}_{\rm like}$ | the pairing coupling that the quartic term of the potential $V_{\rm ds}$ itself provides, in the convention of $G_{\rm pair}$, between two pairs of one member $(+)$ and one member $(-)$, and between two pairs of two like members; functions of the two momenta (version 9) |
| $\epsilon_{k'}$; $\vec r$, $r$; $V_{(+)(-)}(r)$ | the energy $\sqrt{k'^2+m_\star^2}$ at a second momentum $\vec k'$; the vector from one dark spinor to another and its length; the potential energy of a member $(+)$ and a member $(-)$ at that distance (version 9) |
| $\vert\vec k\rangle$, $\vert0\rangle$ | the normalized state of one pair with its first particle at the momentum $\vec k$ and its second at $-\vec k$; the state without particles (version 9) |
| $\mathsf Q$, $\mathsf Q_{(1)}$, $\mathsf Q_{(2)}$ | an $8\times8$ matrix that stands between $\hat\Psi_\star^\dagger$ and $\hat\Psi_\star$ in a density of the dark spinor; the same matrix acting on the first and on the second of two particles (version 9; the italic $O$ is not used for it, because $O(\cdot)$ is the order sign) |
| $r_{\rm B}$, $E_{\rm Ry}$, $\varrho$ | the Bohr radius $2/(\alpha_{\mathcal Z}m_\star)$ and the Rydberg energy $\alpha_{\mathcal Z}^2m_\star/4=1/(m_\star r_{\rm B}^2)$ of a pair of one member $(+)$ and one member $(-)$ that the zeugon holds together; the distance of the two in units of the Bohr radius, $\varrho=r/r_{\rm B}$ (the letter $r$ is also the radial coordinate of a static space-time, Section 2.4; both are distances from a centre, and the two never meet in one formula) (version 10) |
| $\mathsf u(\varrho)$, $\mathsf d(\varrho)$ | the radial functions of such a pair (the distance times the wave function of the relative motion): $\mathsf u$ of a state with one radial function, or of the part with the lower orbital angular momentum of a state with two parts; $\mathsf d$ of the part with the higher orbital angular momentum. For the pair of spin one without orbital angular momentum these are its part without orbital angular momentum and its part with orbital angular momentum two (version 10; widened in version 11 to the states with orbital angular momentum) |
| ${}^1{\rm S}_0$, ${}^3{\rm S}_1$-${}^3{\rm D}_1$, ${}^1{\rm P}_1$, ${}^3{\rm P}_0$, ${}^3{\rm P}_1$, ${}^3{\rm P}_2$-${}^3{\rm F}_2$, ${}^1{\rm D}_2$, ${}^3{\rm D}_2$, ${}^3{\rm D}_3$-${}^3{\rm G}_3$ | the names of the states of two dark spinors, in the usual way of spectroscopy: the upper number at the left is twice the total spin plus one; the upright capital letter S, P, D, F, G stands for the orbital angular momentum 0, 1, 2, 3, 4; the lower number is the total angular momentum; two names joined by a dash name one state whose wave function has two parts, with different orbital angular momenta, that the tensor force couples. ${}^1{\rm S}_0$ is the pair of the project, ${}^3{\rm S}_1$-${}^3{\rm D}_1$ the pair of spin one. An upright capital letter with an upper number at its left occurs in gq in these names only; the programs write them as 1S0, 3S1-3D1 and so on (version 11) |
| $E_{\rm b}$, $E'_{\rm b}$ | the binding energy of a pair of two dark spinors in its lowest state, and in its next state without orbital angular momentum (version 10) |
| $r_{\rm c}$ | the radius of a hard core between two dark spinors; in particular the scattering length of their contact terms ($V_{\rm c}$, the strength of a contact potential, is in Section 2.7) (version 10) |
| $\mathsf q$ | the magnitude of the momentum that one of two particles transfers to the other (sans-serif; the italic $q_1$, $q_2$ are charges) (version 10) |
| $V_{(+)(+)}(r)$ | the potential energy of two like members of the dark spinor at the distance $r$ (version 10) |
| $\mathsf{Ten}$, $V_{\rm ten}(r)$ | the tensor operator $3(\vec\sigma_{(+)}\cdot\vec r)(\vec\sigma_{(-)}\cdot\vec r)/r^2-\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}$ of a slow member $(+)$ and a slow member $(-)$ at the relative position $\vec r$ ($\vec\sigma_{(\pm)}$: the Pauli matrices that act on the spin of the member $(\pm)$, Section 2.4; $\mathsf{Ten}$ is a name of several letters in sans-serif, like $\mathsf{Sing}$); the function of the distance that multiplies it in the potential energy of a member $(+)$ and a member $(-)$ in the states of spin one (version 10) |
| $v_{\rm cen}(\varrho)$, $v_{\rm ten}(\varrho)$ | in the two coupled radial equations of the pair of spin one: its central potential energy $-(2/\varrho)[1-(\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star)e^{-m_{\mathcal Y}r_{\rm B}\varrho}]$ and the function $V_{\rm ten}/E_{\rm Ry}$, both in units of the Rydberg energy (italic $v$ with a roman label, like the Kohn-Sham potential $v_{\rm KS}$; the italic $v^\mu$ is a vector and the sans-serif $\mathsf v$ the potential of the axial angle) (version 10) |
| $G_{\rm pair}(\vec k,\vec k')$, $\Delta_k$, $\chi_k$ | the pairing coupling, the pair field and the pair amplitude when the force has a range and they depend on the momenta; the constant $G_{\rm pair}$, the pair field $\Delta$ and the anomalous density $\chi$ of the rows below are the case of a force of zero range. With them $E^-_k$ is $\sqrt{(\xi^-_k)^2+\Delta_k^2}$ (version 10) |
| $\hat c^{(\pm)}_{\vec k,s}$, $\hat P_{\vec k}$ | the operator that removes a particle of the member $(\pm)$ with the momentum $\vec k$ and the spin component $s$; the operator $\hat c^{(-)}_{-\vec k,\downarrow}\hat c^{(+)}_{\vec k,\uparrow}-\hat c^{(-)}_{-\vec k,\uparrow}\hat c^{(+)}_{\vec k,\downarrow}$ that removes a pair of spin zero with the momenta $\vec k$, $-\vec k$; the pair operator $\hat P$ of the pairing model is their sum over the momenta (version 10) |
| $\mathsf D_{\rm F}$, $C_{\rm wc}$ | the density of states of one fermion mode at the Fermi surface, $\mathsf k_{\rm F}\mu_{\rm N}/(2\pi^2)$; the constant of the gap equation at weak coupling, $1/G_{\rm pair}=2\mathsf D_{\rm F}\ln(1/\Delta_0)+C_{\rm wc}$ (version 6) |
| $f$ | the decay constant of the first breaking, which fixes $m_{\mathcal Y}=g_{\rm I}(\upsilon_\star/m_\star)f$ (version 2) |
| $\hat{\mathcal K}$ | the spin-zero pair operator $\hat\Psi^{\mathsf T}_{\rm ds}(\mathsf{Sing}\otimes\mathsf E_{\rm LL}\tau_3)\hat\Psi_{\rm ds}$ |
| $\Delta$ | the pair field (complex order parameter of the superfluid); $\vert\Delta\vert$ is the gap |
| $\mu_{\rm N}$ | the chemical potential of dark fermion number (roman N decoration; never an index) |
| $\mathsf k_{\rm F}$, $E_{\rm F}$, $n_{\rm N}$ | Fermi momentum; Fermi energy; density of dark fermion number |
| $\mathsf k_{\max}$ | a momentum cutoff |
| $m_{\mathcal Y}$, $m_{\mathcal B}$, $m_{\mathcal Z}$ | masses of the charged isospin bosons, of the fermion-number boson, and of the zeugon |
| $\Gamma_{\rm CJT}$, $\mathcal G$, $\Gamma_2$ | the effective action of Cornwall, Jackiw and Tomboulis, the full propagator, and its two-particle-irreducible part |
| $v_{\rm KS}$, $E_{\rm xc}$ | the Kohn-Sham potential and the exchange-correlation energy |
| $\mathcal L^{\rm CJT}$, $\mathcal L^{\rm HS}$, $\mathcal L^{\rm KS}$ | the effective Lagrangians of the three methods; with the roman subscripts kin and pot, their kinetic and potential parts |
| $V^{\rm CJT}_{\rm eff}$, $V^{\rm HS}_{\rm eff}$, $V^{\rm KS}_{\rm eff}$ | the effective potentials of the three methods |

### 2.6 Names for symbols of Lord's 1971 paper (used only where that paper is discussed)

| symbol | meaning in gq |
|:--|:--|
| $g_{\rm Lord}$ | Lord's coupling constant (his $g$ of equation (4.15)) |
| $C^{\rm Lord}_{IJ}{}^K$ | Lord's connection coefficients of vectors (his $C_{ba}{}^e$ of equation (4.17)) |
| $\Gamma^{\rm Lord}_I$ | Lord's auxiliary spinor-connection fields (his $\Gamma_a$ of equation (4.13)) |
| $a^{\rm Lord}_{IJK}$ | Lord's potentials (his $a_{abc}$ of equation (4.15)) |
| $G^{\rm Lord}$ | Lord's general linear transformation of the reference vectors (his $G^\mu{}_\nu$ of equation (4.40)) |
| $\gamma^{\mu\nu}_{\rm Lord}$, $\sigma^{\mu\nu}_{\rm Lord}$ | Lord's pair matrices $\tfrac12(\gamma^\mu\gamma^\nu-\gamma^\nu\gamma^\mu)$ and $\tfrac12(\sigma^\mu\bar\sigma^\nu-\sigma^\nu\bar\sigma^\mu)$ (added in version 2) |
| $R^{\rm Lord}{}^\kappa{}_{\rho\mu\nu}$; $R^{\rm Lord}_{\mu\nu\rho}{}^\kappa$ | the curvature with Lord's sign, his $R_{\mu\nu\rho}{}^\sigma$ of equation (4.46); the same with the indices in his order (version 2; the last index was written $\sigma$ until version 7) |
| $d_I$, $X_{IJ}{}^K$, $Y_{\mu\nu}{}^\rho$ | Lord's derivations and their commutator coefficients (version 2) |
| $\varpi_{\mu\nu}$ | the small antisymmetric parameters of an infinitesimal Lorentz transformation (version 2) |
| $\sigma^I(x)$, $\gamma^I(x)$ | Lord's local Pauli and Dirac matrices: the matrices of a frame of M31 (version 2) |
| $S_{\rm Lord}$ | Lord's complex $2\times2$ matrix of determinant one of a change of representation (his $S$); $S_{\rm Lord}=M_{\rm LL}(\tilde{\mathbf g})$ (version 8; version 7 had registered the bare italic $S$) |
| $L_{\rm Lord}$, $L_{{\rm Lord},0}$ | Lord's $2\times2$ matrix of determinant one of a Lorentz rotation (his $L$), $M_{\rm LL}(\tilde{\mathbf h})$; the constant matrix from which it is built when the Pauli matrices vary (version 8) |
| $[\mathsf L]_{\nu\mu}$ | the entries of the Lorentz matrix $\mathsf L$: the coefficients that Lord writes $\Lambda_\nu{}^\mu$ (version 8; the letter $\Lambda$ is the cosmological constant only) |
| $\gamma^5_{\rm Lord}$, $\epsilon^{\rm Lord}_{\mu\nu\rho\kappa}$ | Lord's fifth Dirac matrix, $-\gamma^{\rm ch}_{\rm LL}$; his Levi-Civita symbol with the lower value $\epsilon^{\rm Lord}_{0123}=+1$, which is $-\varepsilon_{{\rm LC}\,\mu\nu\rho\kappa}$ (version 8) |
| $\Gamma^{{\rm Lord}\,\prime}_I$ | Lord's spinor connection after a transformation (version 8) |
| $A^{\rm Lord}_{\mu\nu\rho\kappa}$, $A^{\rm Lord}_{\mu\nu}$, $f^{\rm Lord}_{\mu\nu}$; $j^{\rm Lord}_{\nu\rho\kappa}$, $j^{\rm Lord}_{\mu\nu}$, $j^{\rm Lord}$; $a^{\rm Lord}_I{}^\rho$ | Lord's field tensor of spin 2, its symmetric potential and his field tensor of spin 1; his sources; the deviation of the frame of his equation (5.3) (version 8) |
| $G$ without label | short for $G^{\rm Lord}$ in the one section of the account of Lord's paper in which it occurs and no other $G$ does (version 8) |

Symbols that a later stage will need are added to this registry, by the rule of Section 7, when they are fixed.

### 2.7 Symbols of the manuscript "Toward Quantum Gravity": new symbols and short forms (version 7)

The manuscript of the project uses the symbols of Sections 2.1 to 2.6 and the following ones. Some are short forms
of symbols of the registry, used where no confusion is possible; some are letters for generic objects (any mass,
any vector) that earlier versions of this file had left unregistered.

| symbol | the one meaning in gq |
|:--|:--|
| $\Psi$, $\bar\Psi$ | short forms of $\hat\Psi_{\rm ds}$ and of its Dirac adjoint, used in the manuscript, where no other capital psi occurs |
| $\psi^{(+)}$, $\psi^{(-)}$ | the two members of the dark spinor, each a Dirac field: $\Psi=\psi^{(+)}\otimes(1,0)^{\mathsf T}+\psi^{(-)}\otimes(0,1)^{\mathsf T}$ |
| $\gamma^\mu$, $\gamma^{\rm ch}$ in flat space-time | short forms of $\gamma^\mu_{\rm LL}$ and $\gamma^{\rm ch}_{\rm LL}$ in the manuscript, which uses no other Dirac matrices |
| $\psi_{\rm L}$, $\psi_{\rm R}$ | the upper (left-handed) and the lower (right-handed) two-component half of a Dirac spinor $\psi$ |
| $\zeta$; $\zeta_\uparrow$, $\zeta_\downarrow$ | a generic two-component spinor; its two components |
| $\psi_{\rm rest}$, $\psi_{\rm boost}$ | the Dirac spinor of a particle at rest with its spin up, and the same after a boost (a worked example) |
| $S=0$ | the bare italic $S$ occurs only in this phrase of the author: total spin zero. (Version 7 had given the bare $S$ to Lord's matrix as well; since version 8 that matrix is $S_{\rm Lord}$, Section 2.6. The sans-serif $\mathsf S$ is the $4\times4$ matrix on Dirac spinors, the hatted $\hat S$ the operator that removes a pair) |
| $\bar X$ | the partner $-\mathsf E_{\rm LL}X^{\mathsf T}\mathsf E_{\rm LL}$ of a $2\times2$ matrix $X$ |
| $\mathbf a,\mathbf b,\mathbf c,\mathbf d$ (bold) | generic bi-quaternions; $\bar{\mathbf b}$, $\mathbf b^*$, $\mathbf b^\dagger$: the conjugate (the signs of the three imaginary units changed), the complex conjugate (of the coefficients), the Hermitian conjugate (both) |
| $\xi_p$ ($\xi_0,\dots,\xi_3$) | the coefficients of a bi-quaternion $\mathbf b=\sum_p\xi_p\mathbf e_p$ (complex; real for a quaternion), in the notation of the author's context. The letter $\xi$ has three meanings in gq, told apart by the index: $\xi_p$, with an index of the octonion units; $\xi^\mp_k$ and $\xi_\ell$ (and $\xi$ without index in a formula about one pair state), the energy variable of the superfluid; $\xi_{\mathcal Z}$, the temperature ratio |
| $\mathbf w,\mathbf x,\mathbf y,\mathbf z$ (bold) | generic bi-octonions, or elements of a loop; $\mathbf x$ also a point of M31 (a Hermitian bi-quaternion) |
| $\mathbf u$ (bold) | an imaginary bi-quaternion ($\xi_0=0$), a generator of the Lorentz group |
| $\mathbf f_\mu$ (bold) | the four points of a frame of M31; the canonical frame is $\mathbf f_0=\mathbf e_0$, $\mathbf f_j=i\,\mathbf e_j$ |
| $\mathfrak m_{\rm LL}$, $\mathfrak l_{\rm LL}$ | the tangent space of $\mathbb L_{\rm LL}$ at the identity (the imaginary bi-octonions); its Lorentz part (the imaginary bi-quaternions): $\mathfrak m_{\rm LL}=\mathfrak l_{\rm LL}\oplus\mathfrak s_{\rm LL}$ |
| $\psi'_{\rm LL}(\mathbf b)$ | the $2\times2$ matrix $\mathsf E_{\rm LL}^{-1}M_{\rm LL}(\mathbf b)^{\mathsf T}$ of the coefficients of the spinor charge $\mathbf b\,\mathbf e_4$ (the author's context) |
| $(\mathbf g,\mathsf a,\mathsf U)$; $\mathsf a^\mu$ | an element of $G_{\rm gq}$: a unit bi-quaternion, a translation (sans-serif a, a real four-vector) and a compact transformation, with the product $(\mathbf g_1,\mathsf a_1,\mathsf U_1)(\mathbf g_2,\mathsf a_2,\mathsf U_2)=(\mathbf g_1\mathbf g_2,\ \mathsf L_{\rm LL}(\mathbf g_1)\mathsf a_2+\mathsf a_1,\ \mathsf U_1\mathsf U_2)$ |
| $D_\mu$ (italic) | the covariant derivative that contains the gravitational connection only: $\partial_\mu$ plus the spin connection on frame indices, $\partial_\mu+\Omega_\mu$ on spinors (the calligraphic $\mathcal D_\mu$ contains all gauge fields). With a frame index, $D_I$, where Lord's paper is discussed: his generalized derivative, which is the same derivative |
| $\nabla_\mu$ | the covariant derivative that acts also on the coordinate index of $\mathcal D_\nu\Psi$: $\nabla_\mu\mathcal D_\nu\Psi=\mathcal D_\mu\mathcal D_\nu\Psi-\Gamma^\lambda{}_{\nu\mu}\mathcal D_\lambda\Psi$ |
| $\omega^{\rm LC}_{IJ\mu}$ | the spin connection that the tetrad alone determines when the torsion vanishes |
| $v^\mu$, $v^I$ | the components of any vector, with a coordinate index or a frame index |
| $u^\mu$ | the four-velocity of a fluid, $u^\mu u_\mu=1$ |
| $\mu_{\rm ref}$ | the chemical potential at which the scale factor $a_{\rm FL}$ is set to one |
| $w$ (without label) | the ratio of pressure to energy density of any component of the universe |
| $M_{\max}$ | the largest mass of a ball |
| $k$, $\vec k$, $k_\mu$ | a momentum: its magnitude, the three-vector, a four-momentum (which of them is said where it is used). As one of the subscripts $j,k,l$ the same letter is an index of the directions of space; the two uses never meet in one formula |
| $\mathsf p_\mu$ | the four-momentum of a fluctuation of an order parameter (sans-serif; the italic $p$ is the index of the octonion units) |
| $m$, $M$ (without label) | a mass that is not specified further: $m$ of a particle, $M$ the argument of the loop integrals $I_1$, $I_2$ |
| $E$, $\xi$ (without label or index) | the energy of one state that is not specified further: of one state of a particle, or of one pair state of the superfluid, where $E=\sqrt{\xi^2+\vert\Delta\vert^2}$ with its energy variable $\xi$ (version 8) |
| $M_\pm$ | the two masses of the dark spinor for general order parameters of version 2 of the potential |
| $n^\iota$ | a unit vector in isospin space |
| $V(\upsilon)$; $V_2(\alpha_{\rm A})$ | the effective potential of version 1 as a function of the magnitude of its order parameter; the effective potential of version 2 as a function of the angle |
| $V''_{\rm eff}$ | the second derivative of $V^{\rm X}_{\rm eff}$ with respect to $\vert\Delta\vert$ at its minimum (written $V''$ until version 6) |
| $V_{(+)(-)}(r)$; $q_1$, $q_2$ | the potential energy of a member $(+)$ and a member $(-)$ at the distance $r$; the charges of two particles in Coulomb's law |
| $V_{\rm c}$ | the strength of a contact potential $V_{\rm c}\,\delta^3(\vec r)$ |
| $\hat\psi^{(\pm)}_s$; $\hat S$ | the operator that removes a slow dark spinor of the member $(\pm)$ with the spin $s$ at a point; the operator $(\hat\psi^{(-)}_\downarrow\hat\psi^{(+)}_\uparrow-\hat\psi^{(-)}_\uparrow\hat\psi^{(+)}_\downarrow)/\sqrt2$ that removes a pair of spin zero at a point |
| $\hat H$; ${\rm Vol}$; $\int_k$ | the Hamiltonian of the pairing model; the volume; the momentum integral $\frac{1}{2\pi^2}\int_0^{\mathsf k_{\max}}k^2\,dk$ |
| $\mathsf P$ | an $8\times8$ pair matrix, in $\Psi^{\mathsf T}\mathsf P\,\Psi$ |
| $G^{\rm torsion}_{\rm pair}$ | the pairing coupling $\tfrac{9}{16}\kappa_{\rm E}$ that the contact interaction of torsion provides |
| $V_{\rm A}$; $\rho_{\rm mat}$; $\delta\rho_{\rm vac}$ | the potential $\tfrac12V_{\rm A0}(1+\cos\vartheta_{\rm A})$ of the axial angle; the energy density of matter; the shift of the vacuum energy by torsion |
| $\mathsf c$ | the ratio $-w_a/(1+w_0)$ (sans-serif; the italic $c$ is the speed of light) |
| $\Gamma_{\rm Euler}$ | Euler's gamma function (with the roman label, because $\Gamma$ with indices is a connection) |
| $\delta^3(\vec x)$; $\delta$ in front of a symbol | the delta function in three dimensions; a small change of that symbol |
| $\mathcal L$ with a label | a Lagrangian: $\mathcal L_{\rm dark}$, $\mathcal L_\Psi$, $\mathcal L_{\rm matter}$, $\mathcal L_{\rm torsion}$, $\mathcal L^{(2)}$, $\mathcal L_{\rm phase}$, $\mathcal L_{\rm A}$, $\mathcal L^{\rm X}_{\rm kin}$, $\mathcal L^{\rm X}_{\rm pot}$ |
| X1; G1 to G6 | labels of exact checks, not symbols of the theory: X1 is the check of the structure of the gauge group, G1 to G6 are the six checks of the spinor connection in an expanding universe. Until version 6 the first was also called G1 |

## 3. The input files

The input files are the 28 files that the author placed in the working folder. They are read-only: PROJECT gq never
changes them and never commits them to its repository (several are copyrighted papers). Their SHA-256 fingerprints
(the output of `shasum -a 256`; the first 16 hexadecimal digits are shown here, the full values stand in the file
`provenance/input_files.sha256` of the repository) identify the exact versions that were audited.

| # | file | kind | what it is | SHA-256 (start) |
|:--|:--|:--|:--|:--|
| 1 | General relativity from gauge invariance.pdf | paper, 20 pages, text layer | E. A. Lord, Proc. Camb. Phil. Soc. 69, 423 (1971) | c928b11e5721bb37 |
| 2 | 6dim dirac.pdf | paper, 14 pages, scan | E. A. Lord, "The Dirac spinor in six dimensions", Proc. Camb. Phil. Soc. 64, 765 (1968) | 8d2a2c77c7d0fa0a |
| 3 | A Remarkable Representation.pdf | paper, 10 pages, scan | P. A. M. Dirac, "A remarkable representation of the 3+2 de Sitter group", J. Math. Phys. 4, 901 (1963) | 56e95fadec54e9b7 |
| 4 | A new spin-half.pdf | paper, 5 pages, scan | P. L. Nash, "A new spin-1/2 wave equation", J. Math. Phys. (1985) | 8eddd3a6a63d3853 |
| 5 | Identities satisfied.pdf | paper, 6 pages, scan | P. L. Nash, "Identities satisfied by the generators of the Dirac algebra", J. Math. Phys. (1984) | 197d18bfe1891737 |
| 6 | Second gravity.pdf | paper, 27 pages, text layer | P. L. Nash, "Second gravity", J. Math. Phys. 51, 042501 (2010) | 7be828aad7e05b17 |
| 7 | On the structure of the split octonion algebra.pdf | paper, 11 pages | P. L. Nash, Il Nuovo Cimento 105 B, 31 (1990) | 27fbbfb90522fecb |
| 8 | Bryant-octon-17-2-185-txt.pdf | paper, 48 pages | R. L. Bryant, "Submanifolds and special structures on the octonians", J. Differential Geom. 17, 185 (1982) | 85a8fe5049e60b5b |
| 9 | Calibrated geometries.pdf | paper, 111 pages | R. Harvey and H. B. Lawson, "Calibrated geometries", Acta Math. 148, 47 (1982) | af0befdd8949c78c |
| 10 | Vector cross products.pdf | paper, 15 pages | R. B. Brown and A. Gray, "Vector cross products", Comment. Math. Helv. 42, 222 (1967) | a436b29fd6b0e0d8 |
| 11 | context_M31.md (and .tex) | the author's context | definitions of quaternions, octonions, loops, the super-loop, M31 and free quantum fields on M31 | 4126ae868a40d438 |
| 12 | context_M31_provenance.md (and .tex) | provenance of the context | worked examples and checks of the context | 9ec180f7cb3a2a31 |
| 13 | 4+4.nb | Mathematica notebook | split octonions, the real Clifford algebra of signature (4,4), $8\times8$ and $16\times16$ real matrices | 740023233eaa0cd2 |
| 14 | 7+1.nb | Mathematica notebook | the signature (7,1) and (1,7) constructions; spin connection; a mean-field model of fermions; Gauss-Bonnet cosmology | 41d252f9852f210c |
| 15 | Bessel product.nb | Mathematica notebook | products of Bessel functions and a mode equation | 5e3d97c18050178f |
| 16 | Dirac_Einstein-Lovelock_4+4_Nash.nb | Mathematica notebook | Einstein-Lovelock vacuum equations in eight dimensions with a Dirac-type field | cdbb6a2c0b31ffd6 |
| 17 | Dirac_Nash_Identity.nb | Mathematica notebook | identities of the Dirac algebra in six dimensions | 66267b2bf43dc711 |
| 18 | Einstein-Lovelock-4+4-Nash.nb | Mathematica notebook | Einstein-Lovelock vacuum, signature (4,4) | e749997952af0ba6 |
| 19 | Einstein-Lovelock-7+1-Nash.nb | Mathematica notebook | Einstein-Lovelock vacuum, signature (7,1) | af47a11d9a5d9f56 |
| 20 | Einstein-Lovelock-Eternal.nb | Mathematica notebook | Einstein-Lovelock vacuum, "eternal" variant (opposite sign of the constant term) | a0e01b0101bcad8e |
| 21 | Generalized _Kronecker_Delta_4+4.nb | Mathematica notebook | generalized Kronecker deltas and Lovelock densities | 23bb4e0c70943e76 |
| 22 | Pair_Creation_of_Universes_...-Nash.nb | Mathematica notebook | a 16-component "wave function of the universe" on an eight-dimensional space | 5ee5cb2a95146136 |
| 23 | WaveFunctionUniverse-4+4-Einstein-Lovelock-Nash.nb | Mathematica notebook | the same programme, earlier version | d06875b70d0926bd |
| 24 | WaveFunctionUniverse-4+4-Einstein-Lovelock.nb | Mathematica notebook | the same programme, scratch version | 3e0ef380cc36198c |
| 25 | det-g.nb | Mathematica notebook | determinant of an eight-dimensional diagonal metric | afca8dcfd94394eb |
| 26 | field_equations.nb | Mathematica notebook | Einstein-Lovelock field equations | 3bd90c1b93aa29c5 |
| 27 | context_M31.pdf | PDF version of file 11 | same content as file 11 | 5f922c4af68c7b28 |
| 28 | context_M31_provenance.pdf | PDF version of file 12 | same content as file 12 | d91f4dfd790a8f86 |

The bibliographic details of files 4, 5 and 7 are read from their first pages; the journal volume of files 4 and 5 is
not legible in the scans used and is completed when the bibliography of the manuscript is written.

## 4. Method of the audit, and its limits

**Step 1: text.** The text of every PDF was extracted with `pdftotext -layout`. Four PDFs (files 2 to 5) are scans
without a text layer; their pages were rendered at 300 dots per inch (`pdftoppm`) and read by optical character
recognition (`tesseract` 5.5.4). The text of the input, text and heading cells of every notebook (not the output cells)
was exported by Mathematica 15.0.1 (`NotebookImport` through `wolframscript`); each of the 14 exports took 2 to 3
seconds, well inside the limit of 360 seconds of the project.

**Step 2: occurrences.** The program `code/python/audit_symbols.py` of the repository (Python standard library only) lists
every occurrence of 36 symbols that gq uses (the Greek letters of gq in their Unicode, Mathematica and LaTeX spellings,
and words such as "tetrad", "torsion", "connexion", "cosmological", "spinor", "isospin", "gauge") in every extracted
text, with the line on which it stands, and counts them. Capital and small Greek letters are counted separately.

**Step 3: reading.** For each file the lines found in step 2 were read, and the symbol was identified from its
definition in that file. For the papers, whose extracted text loses most Greek letters, the identification was made by
reading the pages themselves: all of Sections 3, 4 and 5 of Lord 1971 (pages 431 to 442, from the page images), the
opening pages of files 2 and 3, the definition pages of Bryant (pages 189 and 190) and of Harvey and Lawson (pages 115
and 116), and the defining sentences ("denote", "where", "we define", "metric", "notation") of every paper.

**Limits (stated plainly).** (a) The long notebooks (files 14 and 22 to 24, with 571 to 1268 cells) were not read cell
by cell; their symbols were identified from the occurrence lists of step 2 and from their text cells. (b) The output
cells of the notebooks were not read. (c) Of the long mathematics papers 8 and 9 only the definition pages named above
were read; they enter gq only through the octonions, whose gq conventions are those of the context (file 11). (d) Single
Latin letters (such as $e$, $g$, $A$, $C$, $S$, $L$) cannot be searched mechanically in ordinary text; their meanings
were identified by reading, in the places listed in step 3. Any symbol of an input file that a later stage of gq uses
is identified again at that time, from the source, and recorded in this file (Section 7).

## 5. File by file: identifications and remedies

Each subsection names the symbols of the file that matter to gq, says what they mean there, names the collisions, and
gives the remedy. "gq symbol" names the symbol of the registry (Section 2) that gq uses for the same object.

### 5.1 File 1: Lord 1971, "General relativity from gauge invariance"

This paper is an input of item [7] of gq: its Section 4 makes the group of the *changes of representation* of the
Pauli algebra local, and its Section 5 shows that the resulting theory is Einstein's. Lord's own symbols are
overloaded; the table lists each of his symbols that gq needs, with all its meanings in the paper.

| Lord's symbol | meaning in Lord 1971 | gq symbol and remedy |
|:--|:--|:--|
| $\eta_{\mu\nu}$, $\eta_{ab}$ | Minkowski metric ${\rm diag}(1,-1,-1,-1)$ | same: $\eta_{\mu\nu}$, $\eta_{IJ}$ |
| $\sigma^\mu=(1,\vec\sigma)$ and its partner (written with an accent) | Pauli matrices and partners; from Section 4 on, $\sigma^a(x)$ are **any** four linearly independent Hermitian matrix fields | constant ones: $\sigma^\mu$, $\bar\sigma^\mu$; Lord's field $\sigma^a(x)$ becomes a gq field $\sigma^I(x)$, defined in the Lord study |
| $\epsilon$ (a $2\times2$ matrix) | $\begin{pmatrix}0&1\\-1&0\end{pmatrix}$ | $\mathsf E_{\rm LL}$ (the same matrix) |
| $e_{\mu\nu\rho\sigma}$, $\epsilon_{\mu\nu\rho\sigma}$ | Levi-Civita symbol with lower value $+1$ at $0123$ | $\varepsilon_{\rm LC}$ with **upper** value $+1$, so $\varepsilon_{{\rm LC}\,0123}=-1$; signs are converted |
| $e$ | electric charge (Section 1) | not used in gq (the dark spinor has no electric charge) |
| $\Lambda^\mu{}_\nu$ | a Lorentz matrix | $\mathsf L_{\rm LL}(\mathbf g)$; never $\Lambda$ |
| $L$ ($2\times2$), $L$ ($4\times4$) | the ${\rm SL}(2,\mathbb C)$ matrix of a Lorentz transformation and its $4\times4$ spinor form | $M_{\rm LL}(\mathbf g)$ and $\mathsf S_{\rm LL}(\mathbf g)$ (Lord orders the two blocks of a Dirac spinor the other way round; the two conventions are related by exchanging the blocks) |
| $S$ ($2\times2$), $S$ ($4\times4$) | a unimodular matrix of a **change of representation**, constant (Section 1) or local (Section 4) | a unit bi-quaternion field $\mathbf g(x)$ acting by change of representation; the letter $S$ is not used |
| $\gamma^\mu$, $\gamma^5$, $C$ | Dirac matrices in Weyl form, chirality matrix, charge-conjugation matrix | $\gamma^\mu_{\rm LL}$, $\gamma^{\rm ch}_{\rm LL}$, $C_{\rm LL}$, after the block conventions are compared |
| $\psi_{A_1\dots A_{2s}}$ | Bargmann-Wigner spinor of rank $2s$, capital Latin spinor indices | used only where Lord's paper is discussed; gq's dark spinor is $\hat\Psi_{\rm ds}$ |
| $a,b,c,\dots$ (from Section 4) | vector-component (frame) labels | $I,J,K,L$ |
| $d_a$ | differential operators with $[d_a,d_b]=X_{ab}{}^c d_c$ | written $d_I$, and used only where Lord's paper is discussed |
| $X_{ab}{}^c$, $Y_{\mu\nu}{}^\rho$ | non-commutativity coefficients of $d_a$ and of $d_\mu$ | written with frame or coordinate indices, and used only where Lord's paper is discussed |
| $\Gamma_a$ | auxiliary (spinor-connection) fields, $\Gamma_a=\tfrac12 g\,a_{abc}\gamma^{bc}$ | $\Gamma^{\rm Lord}_I$ (Section 2.6); gq's own spinor connection is $\Omega_\mu$ |
| $g$ | a **coupling constant** (4.15) | $g_{\rm Lord}$, because $g_{\mu\nu}$ is the metric |
| $g_{\mu\nu}$, $g^{\mu\nu}$ | the metric built from the reference vectors (4.34) | $g_{\mu\nu}$ |
| $a_{abc}$, $a_a{}^\rho$, $a_{\mu\nu}$ | potentials of the spin-2 field; the field of (5.3) | $a^{\rm Lord}$ with indices (Section 2.6) |
| $C_{ba}{}^e$ | connection coefficients of vectors (4.17) | **collision** with $C$ (charge conjugation) and $C_{\mu\nu\rho\sigma}$ (Weyl tensor): $C^{\rm Lord}_{IJ}{}^K$ |
| $C_{\mu\nu\rho\sigma}$ | the Weyl tensor (5.29) | $C^{\rm Weyl}_{\mu\nu\rho\kappa}$ |
| $h_a{}^\mu$ | the reference vectors (the vierbein) | $\mathfrak e_I{}^\mu$ |
| $\Gamma_{\mu\nu}{}^\rho$ | affine connection, with Lord's index order | $\Gamma^\rho{}_{\mu\nu}$; Lord writes the upper index last, gq writes it first |
| $T_{\mu\nu}{}^\rho$ | torsion | $\mathcal T^\rho{}_{\mu\nu}$ |
| $T_{\mu\nu}$ | stress-energy tensor (Section 3) | $T_{\mu\nu}$ |
| $R_{\mu\nu\rho}{}^\sigma$ | curvature with Lord's index order and sign (4.46) | $R^\rho{}_{\kappa\mu\nu}$; Lord's sign and index order are kept under the name $R^{\rm Lord}$ of Section 2.6 |
| $A_{\mu\nu\rho\sigma}$, $A_{\mu\nu\rho}$, $A_{\mu\nu}$, $A_\mu$ | four different objects (spin-2 field, its potentials, secondary potentials, electromagnetic potential) distinguished only by the number of indices | not used in gq; where Lord's paper is discussed each is named in words |
| $B_{\mu\nu\rho\sigma}$, $B_{\mu\nu\rho}$, $B_{\mu\nu}$, $B$ | likewise four objects | likewise |
| $j_{\nu\rho\sigma}$, $j_{\mu\nu}$, $j$, $f$ | currents and a coupling of Section 3 | Lord study only |
| $G^\mu{}_\nu$ | a general linear transformation of the reference vectors (4.40) | $G^{\rm Lord}$ (Section 2.6) |
| $\kappa$ | Einstein's constant (Section 3) | $\kappa_{\rm E}$ |
| $m$, $s$ | rest mass, spin | masses carry a roman decoration in gq ($m_{\rm ds}$, $m_\star$); spin is $\mathsf j$ |

### 5.2 File 2: Lord 1968, "The Dirac spinor in six dimensions"

Clifford generators $e_\mu$ with $\mu=1,\dots,n$ and Euclidean anticommutator $\tfrac12(e_\mu e_\nu+e_\nu e_\mu)=\delta_{\mu\nu}$;
the six-dimensional metric $(+,+,+,+,+,-)$; $C_n$ the Clifford algebra; a skew-symmetric $4\times4$ "metric spinor";
Pauli matrices written $S$ with an index. **Collisions:** $e_\mu$ (Clifford generator) against the bold octonion unit
$\mathbf e_p$, the fraktur tetrad $\mathfrak e^I{}_\mu$ and Lord's electric charge $e$; the index $\mu$ running from 1 to
$n$ against gq's $\mu=0,\dots,3$; the metric with five plus signs against $\eta$; $C_n$ against $C_{\rm LL}$. **Remedy:**
gq does not use this paper's formulas; if a later stage needs one, it is translated with these identifications.

### 5.3 File 3: Dirac 1963, "A remarkable representation of the 3+2 de Sitter group"

Real $4\times4$ matrices $\gamma_a$ (a Majorana representation), two pairs of canonical variables $q,p$, the de Sitter
generators. **Collisions:** $\gamma_a$ real against gq's complex chiral $\gamma^\mu_{\rm LL}$; $q$ against the quaternion
coefficients; $p$ against the octonion index $p$. The scan carries a library cover sheet with a personal postal
address: it is not copied into any gq file. **Remedy:** not used by gq formulas; cited only.

### 5.4 File 4: Nash, "A new spin-1/2 wave equation"

Real $4\times4$ matrices written $\gamma^a$ (a real representation), spin Casimir operators of ${\rm su}(2)\subset{\rm so}(3,1)\subset{\rm so}(3,3)$
and of ${\rm sl}(2,\mathbb R)$, the product of Minkowski space-time and a four-dimensional space $D_4$, Pauli matrices
$\sigma_j$, a tilde for the transpose. **Collisions:** the tilde means *transpose* here, while in gq $\tilde{\mathbf g}$ is
the complex conjugate of a unit bi-quaternion; $\gamma^a$ real against $\gamma^\mu_{\rm LL}$. **Remedy:** gq writes the
transpose only as $X^{\mathsf T}$.

### 5.5 File 5: Nash, "Identities satisfied by the generators of the Dirac algebra"

The 15 generators $\gamma^{AB}=-\gamma^{BA}$ ($A,B=1,\dots,6$) of ${\rm so}(3,3)$, a "metric" matrix $\epsilon$ (symmetric in
one case, skew-symmetric in the other), the Levi-Civita tensor density in six dimensions, the metric of Minkowski space
with three space and one time direction, a tilde for the transpose. **Collisions:** capital Latin $A,B$ as indices
against gq's frame indices $I,J$ (gq never uses $A,B$ as indices); $\epsilon$ (two different matrices) against
$\varepsilon_{\rm LC}$ and $\mathsf E_{\rm LL}$. **Remedy:** a translation table is written at the time of use.

### 5.6 File 6: Nash 2010, "Second gravity"

The eight-dimensional real space $R^{4,4}\cong M^{3,1}\oplus{}^*M^{3,1}$, the metric $\eta_{3,1}={\rm diag}(1,1,1,-1)$
(**time last, space positive**), an ${\rm SO}(4,4)$-invariant metric written $\sigma$ on spinors, tau matrices $\tau^A$
with a tilde for the transpose, spinors $\psi_1,\psi_2$, a cosmological model with a constant written $\Lambda$, and
photon fields. **Collisions:** $\eta_{3,1}$ has the opposite sign and the opposite order of coordinates to gq's
$\eta_{\mu\nu}$; $\sigma$ (a metric on spinors) against the Pauli matrices; $\tau^A$ (real $8\times8$) against $\tau_\iota$
(isospin). **Remedy:** a formula taken from this paper is converted by $x^0_{\rm gq}=x^4_{\rm Nash}$,
$x^j_{\rm gq}=x^j_{\rm Nash}$ and $\eta_{\mu\nu}=-\eta^{(3,1)}$ after the reordering; this paper's $\sigma$ and $\tau^A$ are
written $\sigma^{\rm SG}$ and $\tau^{\rm SG}_A$ if they are ever needed.

### 5.7 File 7: Nash 1990, "On the structure of the split octonion algebra"

${\rm SO}(4,4)$ and ${\rm SO}(3,4)$; the metric $g_{3,1}={\rm diag}(1,1,1,-1)$; an ${\rm SO}(4,4)$-invariant metric written with
a Greek letter on the spinor indices $a,b=1,\dots,8$; reduced Brauer-Weyl generators; split octonions $O_s$ with a spinor
basis. **Collisions:** as in 5.6 (signature and order of the metric; Greek letters for matrices); $g_{3,1}$ against gq's
metric $g_{\mu\nu}$; the octonion basis numbered differently from the context. **Remedy:** gq's octonion conventions are
those of the context (Section 2.3); split octonions in gq are, when needed, the real span of
$\mathbf e_0,\mathbf e_1,\mathbf e_2,\mathbf e_3,i\mathbf e_4,i\mathbf e_5,i\mathbf e_6,i\mathbf e_7$ in $\mathbb B_{\rm LL}$.

### 5.8 File 8: Bryant 1982

Octonions as $\mathbb H\oplus\mathbb H$ with the product $(a+b\varepsilon)(c+d\varepsilon)=(ac-\bar db)+(da+b\bar c)\varepsilon$, so
that **$\varepsilon$ is an octonion unit** (the unit called $\mathbf e_4$ in gq); the inner product $\langle x,y\rangle$; the
complex structures $J_u$; later the 3-form of ${\rm G}_2$ and its torsion forms. **Collisions:** $\varepsilon$ against
$\varepsilon_{\rm LC}$; $J_u$ against the rotation generators $J^j_{\rm LL}$ of the context; the word "torsion" (of a
${\rm G}_2$ structure) against the torsion $\mathcal T^\rho{}_{\mu\nu}$ of a connection. **Remedy:** Bryant's rule is the
context's rule of Cayley and Dickson with $\varepsilon$ replaced by $\mathbf e_4$; gq uses the context's form only.

### 5.9 File 9: Harvey and Lawson 1982

The associative calibration $\varphi(x,y,z)=\langle x,yz\rangle$ and the coassociative calibration
$\psi(x,y,z,w)=\tfrac12\langle x,[y,z,w]\rangle$ on ${\rm Im}\,\mathbb O$; axis forms $\omega_{abcd}$ with indices from 1 to 8;
unit 3-planes $\xi$; automorphisms $g$. **Collisions:** $\psi$ (a 4-form) against every spinor $\psi$; $\varphi$ against
the automorphisms $\varphi^{\rm LL}$; $\omega_{abcd}$ against the spin connection $\omega^{IJ}{}_\mu$; the numbering 1 to 8
against $\mathbf e_0,\dots,\mathbf e_7$. **Remedy:** not used by gq formulas; if needed, written $\varphi^{\rm HL}$,
$\psi^{\rm HL}$, with the unit numbering shifted by one.

### 5.10 File 10: Brown and Gray 1967

A vector space $V$ with inner product $\langle\,,\rangle$, cross products $X(a_1,\dots,a_r)$, composition algebras with
identity $e$. **Collisions:** $X$ (a cross product) against the italic placeholder matrices; $V$ against $V_{\rm ds}$;
$e$ against $\mathbf e_0$. **Remedy:** not used by gq formulas.

### 5.11 Files 11, 12, 27, 28: the context M31 and its provenance

The context fixes one meaning for each of its symbols, and gq takes these meanings over (Sections 2.1 to 2.3). The
context uses: $\hat\Psi$ for a general isodoublet of Dirac fields (gq: $\hat\Psi_{\rm ds}$ for the dark spinor);
$\Phi$ for states of a Hilbert space (gq never uses $\Phi$ for a field); $\Delta_{\rm N}$ for the change of a field under
a symmetry and $\Delta_+(x-y)$ for a two-point function (gq's gap $\Delta$ has no decoration); $\Lambda_{\rm g}$ for the
function of a gauge transformation (gq's $\Lambda$ is the cosmological constant only; a gauge function in gq is
written $\alpha_{\rm g}(x)$); $\zeta^s$ for the spin states of antiparticles; $\xi^{\rm LL}_p$ for the coefficients of a
bi-octonion; $T^\iota_{\rm LL}$ for the isospin derivations of the bi-octonions (gq's generators on fields are
$T^\iota_{\rm I}$); and the name $Q_{\rm LL}$ ("electric charge") for $T^3_{\rm LL}$, which the context itself does not
adopt (its flag F3). **Remedy:** the dark spinor carries no electric charge, so the name $Q_{\rm LL}$ is never used in
gq; $T^3_{\rm I}$ is called the *third component of dark isospin*. The context's flag F5 (the step from the commuting
spinor charges of the super-loop to anticommuting Dirac fields is a hypothesis of the author, not a theorem) is kept as
a flag in gq.

### 5.12 File 13: `4+4.nb`

Real $8\times8$ matrices $\tau[A]$ and $\bar\tau[A]$ ($A=0,\dots,7$), real $16\times16$ Dirac matrices $T16[A]$, an
$8\times8$ matrix $\sigma=\sigma88$ ("split metric on spinor space"), matrices $\zeta[A]$ built from self-dual blocks,
$\Omega=\sigma\cdot\tau[7]$ (a volume element), the metric $\eta4488={\rm diag}(1,1,1,1,-1,-1,-1,-1)$ ("space-like $=+1$"),
Levi-Civita arrays $\epsilon3$, $\epsilon4$, spinors $\psi$, $\Psi16$, $\Phi16$. **Collisions:** $\tau$ (Clifford generators)
against $\tau_\iota$ (isospin); $\sigma$ (a metric) against $\sigma_\mu$; $\zeta$ against $\zeta^s$; $\Omega$ (a volume element)
against the spinor connection $\Omega_\mu$; $\eta$ with "space-like $=+1$" against gq's $\eta_{\mu\nu}$. **Remedy:** not
used by gq formulas; if needed, every symbol is decorated "44" (for example $\tau^{44}_A$).

### 5.13 File 14: `7+1.nb`

Generators $\Gamma17[A]$ of a Clifford algebra of signature (1,7) and $\Gamma71$; the metric $\eta17$, which is
${\rm diag}(+1,-1,\dots,-1)$; a chirality matrix $\chi17$, equal to $-i\Gamma71[8]$, and a volume element $\omega17$, equal to $\Gamma17[8]$;
a Lorentz matrix written $\Lambda$ (a cell computes $S\,\Gamma17[K]\,S^{-1}=\sum_B\Lambda[[B+1,K+1]]\,\Gamma17[B]$); the spin
connection $\omega_{\mu AB}$ and the spinor connection $\Omega_\mu$; a mean-field model of fermions with the densities
$\rho_S$, $\rho_P$, the quantity $\kappa=\sum_k\phi^\dagger_{kL}\phi_{kR}$, the Fermi energy $\epsilon_F$ and a chemical
potential $\mu$; boost and rotation parameters $\beta$, $\theta$; a Gauss-Bonnet cosmology with the length $\ell_2$ and a
coefficient $\xi$; summaries of Standard-Model formulas (Yukawa matrices, mixing matrices, $\Delta m^2$). **Collisions:**
$\Lambda$ (a Lorentz matrix) against $\Lambda$ (the cosmological constant); $\kappa$ (a density) against $\kappa_{\rm E}$;
$\rho$ (a density) against the index $\rho$; $\mu$ (chemical potential) against the index $\mu$; $\epsilon$ (energy, and
Levi-Civita arrays) against $\varepsilon_{\rm LC}$; $\Gamma$ (Clifford generators, and Christoffel symbols in the same
notebook) against $\Gamma^\rho{}_{\mu\nu}$ and $\Gamma_{\rm CJT}$; $\omega$ (volume element and spin connection, in the same
notebook); $\Delta$ (a mass-squared difference) against the gap $\Delta$. **Remedy:** gq's chemical potential is
$\mu_{\rm N}$, its densities are $n_{\rm N}$ and $\rho_{\rm E}$, its Fermi energy is $E_{\rm F}$, its Lorentz matrix is
$\mathsf L_{\rm LL}$; the Standard-Model formulas of this notebook are not used, because the dark spinor carries no
Standard-Model charge.

### 5.14 File 15: `Bessel product.nb`

Bessel functions, a mode equation for $h[t,m8]$, coefficients $\alpha$, $\beta$, equations labelled $eq\Phi$. **Collisions:**
none with gq beyond the generic letters. **Remedy:** none needed.

### 5.15 Files 16, 18, 19, 20, 26: the Einstein-Lovelock notebooks

The vacuum equations $0=-\Lambda+H^{-2}w_1\,{\rm Lovelock}_1+H^{-4}w_2\,{\rm Lovelock}_2+H^{-6}w_3\,{\rm Lovelock}_3$ with
"pure numbers $w_1,w_2,w_3,\Lambda$" (file 20 has $+\Lambda$); a Hubble rate $H$; a "mass matrix for universe"
$\psi^\dagger(\dots)\psi$ built from $\tau$ matrices; Riemann tensors written RiemannCD. **Collisions:** here $\Lambda$ is a
dimensionless constant of the vacuum equation of an eight-dimensional theory, while gq's $\Lambda$ is the cosmological
constant of four-dimensional space-time, with the dimension of a mass squared; the sign of $\Lambda$ differs between
file 20 and the others; $H$ against the quaternions $\mathbb H$ and the Hubble rate $H_{\rm FL}$ of gq; $w_n$ against
$w_{\rm E}$. **Remedy:** gq's Hubble rate is $H_{\rm FL}$; these notebooks' $\Lambda$ is never identified with gq's $\Lambda$.

### 5.16 File 17: `Dirac_Nash_Identity.nb`

$\gamma$ matrices of six dimensions, $\eta4488$, $\sigma8$, $\sigma88$, a barred $\sigma22$, $\epsilon3$, $\epsilon4$, spinors $\Psi4$,
$\psi$, coordinates $\Xi={\rm Array}[\xi,4]$, $\omega$ (in comments). **Collisions:** as in 5.12. **Remedy:** as in 5.12.

### 5.17 File 21: `Generalized _Kronecker_Delta_4+4.nb`

Generalized Kronecker deltas written ${\rm k}\delta$; a list of sixteen Greek letters used as abstract indices; Lovelock
densities; a chart with coordinates $\eta,r,\theta,\phi$ (in comments). **Collisions:** $\eta$ as a **coordinate** against
the metric; Greek letters as indices of an eight-dimensional space. **Remedy:** not used by gq formulas.

### 5.18 Files 22, 23, 24: the "wave function of the universe" notebooks

A 16-component spinor $\Psi16$ on an eight-dimensional space with a metric of signature (4,4); its Lagrangian
${\rm Lg}[\,]$ with the matrix $\sigma16$, the Dirac matrices $T16^\alpha$, the spin-connection matrix $\omega{\rm mat}$ and a
coupling $Q1$; a source tensor "TU$^{\mu\nu}$" with $1/\kappa$ in front, hoped to equal $\Lambda g^{\mu\nu}$; an "Octad
connection" $\Gamma_j$ (a spinor connection) next to Christoffel symbols $\Gamma[[\rho,\mu,\nu]]$; tetrads ${\rm eI}\nu$, $e\nu{\rm I}$;
Wigner functions with Euler angles $\psi,\theta,\phi$. **Collisions:** $\Gamma$ (spinor connection and Christoffel symbols in
the same notebook); $\psi$ (spinor and Euler angle); $\kappa$ (Einstein's constant here, a density in file 14); $\Lambda$
(hoped-for constant source). **Remedy:** gq writes the spinor connection $\Omega_\mu$ and the affine connection
$\Gamma^\rho{}_{\mu\nu}$; angles of rotation are $\theta$ only; Einstein's constant is $\kappa_{\rm E}$.

### 5.19 File 25: `det-g.nb`

A diagonal $8\times8$ metric with the functions $\beta_1,\beta_2,\beta_3$ of $x0$ and $x4$, a constant $H$, and generalized
Kronecker deltas. **Collisions:** $H$ (as in 5.15). **Remedy:** none needed beyond 5.15.

## 6. All collisions, symbol by symbol

Each row lists the different objects that one symbol denotes in the input files, and the unique choice of gq. The
numbers are those of the files in Section 3.

| symbol | meanings in the input files | gq's unique choice |
|:--|:--|:--|
| $\Lambda$ | cosmological constant (6, 14); dimensionless constant of the Lovelock vacuum, with either sign (15, 16, 18 to 20, 22 to 24, 26); Lorentz matrix (1, 14); gauge function $\Lambda_{\rm g}$ (11); a momentum cutoff (in the author's earlier project) | $\Lambda$ = cosmological constant only; cutoff $\mathsf k_{\max}$; Lorentz matrix $\mathsf L_{\rm LL}$; gauge function $\alpha_{\rm g}$ |
| $\eta$ | ${\rm diag}(1,-1,-1,-1)$ (1, 11, 14); ${\rm diag}(1,1,1,-1)$ with time last (6, 7); ${\rm diag}(1,1,1,1,-1,-1,-1,-1)$ (13, 17); a coordinate (21) | $\eta_{\mu\nu}={\rm diag}(1,-1,-1,-1)$ |
| $\tau$ | isospin Pauli matrices (11); real $8\times8$ Clifford generators (6, 13, 16 to 18, 22 to 24) | $\tau_\iota$ = isospin Pauli matrices only |
| $\sigma$ | Pauli matrices (1, 4, 11); a metric on spinors (6, 7, 13, 17, 22 to 24); an abstract index (21) | $\sigma_\mu$ = Pauli matrices only; never an index |
| $\gamma^5$, $\chi$, $\omega_{17}$ | chirality matrices of different size and sign (1, 13, 14) | $\gamma^{\rm ch}_{\rm LL}$ |
| $\varepsilon$, $\epsilon$, $e_{\mu\nu\rho\sigma}$ | $2\times2$ matrix (1, 5); Levi-Civita symbol with lower $+1$ (1); octonion unit (8); Fermi energy (14) | $\mathsf E_{\rm LL}$; $\varepsilon_{\rm LC}$ with upper $+1$; $\mathbf e_4$; $E_{\rm F}$ |
| $e$ | electric charge (1); Clifford generators $e_\mu$ (2); identity of an algebra (10); octonion units (11, bold) | $\mathbf e_p$ (bold) only; tetrad $\mathfrak e$ (fraktur) |
| $g$ | coupling constant (1); metric (1, 22 to 24); unit bi-quaternion (11, bold); automorphism (9) | metric $g_{\mu\nu}$; bold $\mathbf g$; couplings $g_{\rm I}$, $g_{\rm N}$, $g_{\rm Lord}$ |
| $C$ | charge conjugation (1, 11); connection coefficients (1); Weyl tensor (1); Clifford algebra $C_n$ (2) | $C_{\rm LL}$; $C^{\rm Lord}$; $C^{\rm Weyl}$ |
| $\Gamma$ | spinor connection (1, 22 to 24); affine connection (1, 14, 22 to 24); Clifford generators (14) | $\Omega_\mu$; $\Gamma^\rho{}_{\mu\nu}$; $\Gamma^{\rm Lord}_I$; and $\Gamma_{\rm CJT}$ for the CJT effective action |
| $\omega$, $\Omega$ | spin connection (14, 22 to 24); volume element (13, 14); axis forms (9); phases $\omega_{\rm P},\omega_{\rm T},\omega_{\rm C}$ (11) | $\omega^{IJ}{}_\mu$ spin connection; $\Omega_\mu$ spinor connection |
| $\psi$, $\Psi$ | spinors of many kinds (all); a 4-form (9); an Euler angle (22 to 24) | $\hat\Psi_{\rm ds}$ for the dark spinor; $\psi$ for a generic Dirac spinor |
| $\phi$, $\varphi$, $\Phi$ | scalar field (11); automorphisms (9, 11); Hilbert-space states (11); orbitals (14) | $\phi$ scalar field; $\varphi^{\rm LL}$; $\Phi$ states only |
| $\kappa$ | Einstein's constant (1, 22 to 24); a density (14); an index (11, 21) | $\kappa_{\rm E}$; $\kappa$ as an index only |
| $\rho$ | densities $\rho_S$, $\rho_P$ (14); an index | index $\rho$; energy density $\rho_{\rm E}$ |
| $\mu$ | chemical potential (14); an index | index $\mu$; chemical potential $\mu_{\rm N}$ |
| $\Delta$ | mass-squared difference (14); change of a field $\Delta_{\rm N}$ and two-point function $\Delta_+$ (11) | gap $\Delta$ (undecorated) |
| $\zeta$ | spin states of antiparticles (11); $8\times8$ matrices (13) | $\zeta^s$ only |
| $H$ | Hubble rate (15, 16, 18 to 20, 25); quaternions $\mathbb H$ (11); Hamiltonian $\hat H$ (11) | $H_{\rm FL}$; $\mathbb H$; $\hat H$ |
| $T$ | torsion (1); stress-energy tensor (1); transpose (sans-serif, 11); isospin $T_{\rm LL}$ (11); Dirac matrices $T16$ (13) | $\mathcal T^\rho{}_{\mu\nu}$ torsion; $\Theta_{\mu\nu}$ energy-momentum tensor; $X^{\mathsf T}$; $T^\iota_{\rm I}$ |
| tilde | transpose (4, 5, 6); complex conjugate of a unit bi-quaternion (11) | tilde only on $\tilde{\mathbf g}$ |
| $L$, $S$ | ${\rm SL}(2,\mathbb C)$ matrices and changes of representation (1) | $M_{\rm LL}(\mathbf g)$, $\mathsf S_{\rm LL}(\mathbf g)$; a change of representation by $\mathbf g(x)$ |
| $A$, $B$ | four objects each, by number of indices (1); spinor indices (1, 5); frame indices (14) | $\mathcal B_\mu$ only; frame indices $I,J,K,L$ |
| $W$ | (reserved) | the capital letter is not used in gq, in any font, to avoid confusion with the W boson of the Standard Model (the weight of a pair state of the superfluid is the small sans-serif $\mathsf w_\ell$) |

**Collisions inside gq itself, found and removed in version 4.** The Planck mass: $M_{\rm Pl}$ had been registered as the
reduced mass and used as $G_{\rm Newton}^{-1/2}$; now $M_{\rm Pl}$ and $\bar M_{\rm Pl}$ (Section 1). The letter $r$: registered as a spin
label and used as the radial coordinate; the spin labels are now $s,s'$. The energy-momentum tensor: registered as
$T^{\mu\nu}$, written $\Theta_{\mu\nu}$ since the gravity stage. The letter $\Omega$: the spinor connection $\Omega_\mu$ and the density ratios
$\Omega_{\rm mat}$ and so on are told apart by their subscripts (a Greek index against a roman word), and no gq document uses
both. The letters $\mu$ and $K$ are indices and name no object: the mass of a collective mode is $m_{\rm mode}$ and the
constant of a cold gas is $\mathsf K_{\rm gas}$.

**Collisions inside gq itself, found and removed in version 6.** They were found when the symbols of the motion of
the superfluid in time were entered into the registry. The label of a pair state had been written with the letter
$j$, which Section 2.1 keeps for the three directions of space; it is now $\ell$. The density of states at the Fermi
surface had been written $N_{\rm F}$, which differs from the dark fermion number $N_{\rm f}$ only by a capital letter in the
subscript; it is now $\mathsf D_{\rm F}$. The weight of a pair state had been written with a capital sans-serif W, against the
last row of the table above; it is now $\mathsf w_\ell$. The programs keep their own names for these quantities (`N_F`, `W`),
and the documents say so where they quote a line of a program.

**Collisions inside gq itself, found and removed in version 7.** For the manuscript of the project a program
(`code/python/manuscript_symbols.py`) lists every letter of its mathematics with its font, its accents and its
subscripts and superscripts. The list was read letter by letter. Seventeen kinds of places were found where one
letter stood for two things. Each was removed in the manuscript, and the list was made again: it now has 134 letters
in 585 forms, and it was read again.

1. $\phi$ and $\chi$ for two-component spinors (in the account of Lord's changes of representation and in the pair of
   spin zero), against the scalar field $\phi$ of Section 2.3 and the anomalous density $\chi$. The spinors are now
   $\psi_{\rm L}$, $\psi_{\rm R}$ and $\zeta$.
2. $\theta$ for the polar angle of the static metric, for a step function and for an angle of rotation in isospin space,
   against $\theta_{\rm i}$. The line element of the unit sphere is now written in words, the step function as
   $\max(\mu_{\rm N}-\epsilon_k,0)$, and the rotation is given by its cosine and sine.
3. The coordinate indices $\alpha$, $\beta$ and $\sigma$ and the frame indices $P$, $Q$ and $M$, which are not index
   letters of Section 2.1 ($\sigma$ is the Pauli matrices by rule 5 of Section 7, $M$ is a mass, $P$ is a density). The
   indices are now $\rho$, $\kappa$ and $I$, $J$, $K$, $L$ only.
4. $M$ for an element of ${\rm SL}(2,\mathbb C)$ in the triples that describe the gauge group, against the mass $M$. The
   element is now the unit bi-quaternion $\mathbf g$.
5. $S$ for the action, against Lord's matrix $S$. The action no longer has a letter.
6. $p$ for the four-momentum of a fluctuation and for the power of a decay, against the index $p$ of the octonion
   units. The first is now $\mathsf p$; the power is written as a number.
7. $q$ for the momentum transferred and $q_p$ for the coefficients of a quaternion, against the charges $q_1$, $q_2$.
   They are now $\vec k-\vec k'$ and $\xi_p$.
8. $v$ for the strength of a contact potential, against the components $v^\mu$ of a vector. It is now $V_{\rm c}$.
9. $u$ for a Dirac spinor, against the four-velocity $u^\mu$. The spinors are now $\psi_{\rm rest}$, $\psi_{\rm boost}$.
10. $c$ and $g$ in two exponentials quoted from the literature, against the speed of light and the couplings. They are
    now written with the word "const" and with $g_{\rm I}$.
11. Sans-serif $\mathsf a$ and $\mathsf b$ as abbreviations in the mass formula of version 2 of the potential, against the
    translation $\mathsf a$ and the vector $\vec{\mathsf b}_\ell$. The formula is written out.
12. $\Gamma$ for Euler's gamma function, against the connections. It is now $\Gamma_{\rm Euler}$.
13. $V''$, which could be read as a derivative of $V(\upsilon)$. It is now $V''_{\rm eff}$.
14. $\mu$ as the variable of integration in the time of the expanding universe, against the coordinate index. It is now
    $\mu'_{\rm N}$.
15. $F$ for a generic function, against $F_{\rm A}$. The sentence no longer needs a letter.
16. $G$, $N$, $H$, $g$, $n$, $h$ for a generic group, its subgroups and their elements in two definitions, against the
    couplings, the norm and the Hubble rate. The two definitions are now given in words.
17. The label G1 of an exact check, which two programs used for two different checks. The check of the structure of the
    gauge group is now X1.

One letter of a figure was changed for the same reason (an amplitude written $a$ in a label is now the word "const").
Three uses of one letter with different indices were kept, because the index tells them apart and each is fixed by an
input file or by long use: $\xi$ (row $\xi_p$ of Section 2.7), $k$ (row $k$ of Section 2.7), and the bare letters $m$,
$M$, $w$ for a mass or an equation of state that is not specified further.

**The survey completed, and what it found (version 8).** *A fault of the program of version 7, said plainly.* The
program that listed the letters of the manuscript for version 7 did less than its description and than the paragraph
above say. It listed every Greek letter and every letter in a special font; but it listed an italic Latin letter only
if no other letter stood directly in front of it or behind it, and it did not list the italic letters inside
subscripts and superscripts at all; and it wrote every roman label as one sign, so that two labels on one letter
could not be told apart. The count "134 letters in 585 forms" is the count of that incomplete list. The assistant
found the gap on 5 December 2026, a few hours after version 7, when it applied the same program to the document on
gravity: a second vector, written $w^J$ next to $v^I$, stood in a formula that it had just read, and the list of the
manuscript, which has the same sentence, had no such entry. The program was completed. It now lists every occurrence
of every letter, keeps the labels, and records a letter that stands inside a subscript or superscript together with
the symbol that carries it. All lists were made again and read again: the manuscript (137 letters, in 651 forms at the
base level and 396 forms inside subscripts and superscripts), and each of the six earlier documents with its
provenance file.

*In the manuscript* the complete list showed six more places, which were removed:

1. $w$ for a second vector, against the ratio $w$ of pressure to energy density. The sentence now uses the square of
   one vector.
2. $\mu'_{\rm N}$, the variable of integration that item 14 above had introduced, against $\mu_{\rm N}'$, the derivative
   of the chemical potential with respect to the radius. The time of the expanding universe is now written as an
   integral over the density, which needs no letter for its variable.
3. $\Xi^2$ and $\Upsilon^2$ for the squared lengths of the two order parameters, against their second components.
   The squared lengths are now $\vert\vec\Xi\vert^2$, $\vert\vec\Upsilon\vert^2$.
4. The bare $S$ for Lord's matrix, against $S=0$ for total spin zero. Lord's matrix is now $S_{\rm Lord}$.
5. $\Gamma'_I$ for Lord's connection after a transformation, without the label that Lord's connection carries. It is
   now $\Gamma^{{\rm Lord}\,\prime}_I$.
6. The letters $x$, $y$, $z$ as labels of the three components of a pseudospin, against the points $x$, $\vec y$ and
   the redshift $z$. The components are now numbered, $\mathsf s_{\ell,1}$, $\mathsf s_{\ell,2}$, $\mathsf s_{\ell,3}$.

Four signs that the incomplete list had hidden are not collisions and were entered in the registry instead: the
differential $d$, the line element $ds^2$, the order sign $O(\cdot)$, and the bare $E$ for the energy of one state.

*In the six earlier documents* (open point 6 of Section 8 in version 7) the letters of version 7 and of the list above
were written in, and each document was surveyed with the completed program, its list read, and what the list still
showed removed. The dark sector: the element of ${\rm SL}(2,\mathbb C)$ as a unit bi-quaternion, Lord's matrix, the
pseudoscalar densities $P_\iota$, the two-component spinor $\zeta$, an angle, one limit of integration. The superfluid:
the components of a spinor, $\mu_{\rm KS}$, $P_{\rm E}$, $\vec k$. Its motion: $V''_{\rm eff}$, the momentum transferred,
$V_{\rm c}$, a power, the components of the pseudospin. Dark matter and dark energy: $\mathsf p$, $V(\upsilon)$, the
step function, $\mathsf A_{\rm op}$ and $\mathsf B_{\rm op}$, $\Gamma_{\rm Euler}$, the squared lengths. Gravity: the
indices $\sigma$, $M$, $N$; the triples of the gauge group; Lord's letters; the angles $\theta_{\rm sph}$,
$\phi_{\rm sph}$; the spinor $\zeta$; the action without a letter; $\mathsf M_{\rm op}$ and $\mathsf C$; $V_{\rm c}$;
$\alpha_{\mathcal Z}$; the time integral; a second vector, two Hubble rates and two variables with hats. Lord's paper:
$S_{\rm Lord}$ and $L_{\rm Lord}$; the entries of $\mathsf L$ instead of the letter $\Lambda$; $\psi_{\rm L}$, $\psi_{\rm R}$;
the label Lord on his fifth matrix, his Levi-Civita symbol, his field tensors and his sources; primes instead of the
index letters $\alpha$, $\beta$, $\sigma$, $P$, $Q$; numbered Dirac indices. Each document records its changes in a
note of its new version, each provenance file prints the list of the letters of its document, and the same letters
were changed in the provenance files themselves.

*The figures.* A program cannot read the letters inside a figure, so the twelve figures of the five documents that
have figures were looked at one by one. The labels of ten of them were changed in the programs that draw them: the
scale factor, the radius and the mass of a ball and the mass enclosed carry their labels; the frequency and the kernel
are $\omega_{\rm osc}$ and $\mathsf K_{11}$; the angle is $\alpha_{\rm A}$; the reduced Planck mass carries its label; and
two figures whose labels were plain text are typeset.

*What was kept.* (a) Where the account of Lord's paper reports what is *printed* there, for example a misprint, it
quotes the printed formula in Lord's own letters and says so ("Lord prints"); its table of verdicts names his
statements in his letters for the same reason. Rule 3 of Section 7 now provides for this. (b) The note in which a
document records the letters that it changed quotes the former letters. (c) The programs keep their own names, as
before. These three kinds of places are the only ones in which a letter of the lists stands without the meaning that
the registry gives it.

## 7. Promulgation: the rules that every later file of gq follows

1. Every gq document uses only the symbols of the registry of Section 2, with their registry meaning, and defines each
   symbol that it uses again, in the document itself (the project's rules 4 and 10).
2. A new symbol is first added to Section 2 of this file, after a check against Section 6 that it collides with no
   meaning in any input file and with no gq symbol; the version number of this file is then raised and the file is
   rebuilt (.md, .tex, .pdf) and pushed.
3. A formula taken from an input file is translated into gq symbols with the identifications of Section 5 before it is
   used, and the translation is shown in the gq document (the input file's symbol in words, then the gq symbol). One
   exception (version 8): where a gq document reports what is printed in an input file, for example a misprint, it
   may quote the printed formula in the letters of that file, if the sentence says that it does so and the document
   gives the gq name of each of these letters.
4. The metric is always $\eta_{\mu\nu}={\rm diag}(1,-1,-1,-1)$; a formula from a file with another signature is converted
   and the conversion is stated.
5. The letters $\Lambda$, $\tau$, $\sigma$ and $\eta$ have exactly one meaning each (Section 6).
   The index letters are those of Section 2.1 and no others; a formula that needs more indices uses the same letters
   with a prime (version 8).
6. The programs of gq use the same names, spelled out in ASCII (for example `Lambda_cc` for $\Lambda$, `k_max` for
   $\mathsf k_{\max}$, `m_ds`, `g_I`, `g_N`, `Delta`), and each program lists its names with their gq symbols in its
   header comment.
7. After a change of the text of a document the program `manuscript_symbols.py` is run and the list of the letters of
   that document is read: no letter may stand for two things. The letters inside the figures are read on the figures
   (version 8).

## 8. Open points of this audit

1. The long notebooks (files 14, 22, 23, 24) were audited from their text and from the occurrence lists, not cell by
   cell (Section 4, limit a). If gq ever uses a formula of these notebooks, the cell is read and recorded here.
2. The scans of files 2 to 5 were read by optical character recognition, which loses most Greek letters and many
   formulas; their identifications rest on the pages read directly and on the recognized prose.
3. The journal volumes of files 4 and 5 (two papers of the author) are not confirmed. The bibliography of the
   manuscript was written on 5 December 2026; whether it lists the author's own papers is his decision, he was asked
   on that day, and until he answers they are not listed. The project does not search for them on the internet
   without his word.
4. The references PART B.2, PART C.4, PART D.13, PART E.10 and PART F, and the placeholder "XXX", that appear in the
   author's task statement are not defined in any input file (all text files were searched). gq works with these
   readings until the author defines them: B.2 = the symbol of the dark spinor is chosen by gq (it is
   $\hat\Psi_{\rm ds}$); C.4 = not needed, because gq checks Lord's Section 4 independently; D.13 = gq's own analysis of
   torsion; E.10 = the handoff file `HANDOFF.md` and the task record `TASK_RECORD.md`; F = the list of supplementary
   documents is chosen by gq. On 5 December 2026 the author told gq to keep its own choices for these. **XXX is no
   longer a reading:** versions 1 to 4 of this file read it as the compact group $G_{\rm cg}$, which was wrong. The author
   defined it on 5 December 2026: the gauge group is ${\rm SL}(2,\mathbb C)$ combined, as a semidirect product, with XXX. For the
   gauge group of gq this is $G_{\rm XXX}$ of Section 2.5, the translations together with the compact group (proved with
   exact group elements by two programs of the project). One reading remains: ${\rm SL}(2,\mathbb C)$ is not a normal subgroup of
   the gauge group of gq, so the author's "gauge group divided by ${\rm SL}(2,\mathbb C)$" is read as the set of cosets, each
   of which contains exactly one element of $G_{\rm XXX}$.
5. The choices of $G_{\rm cg}$ and $G_{\rm ncg}$ in Section 2.5 were proposals in version 1. They were kept: the analysis of the
   dark sector found that they meet the requirements of items [1] to [3] of the task (a compact part whose breaking
   leaves a massless gauge boson that attracts the two members of the doublet; a non-compact, non-unitary part that
   contains the Poincare group).
6. **Closed in version 8.** Version 7 recorded here that the six documents of the project written before it still used
   some of the letters that it had removed from the manuscript. They have been brought into line, with their
   provenance files and their figures (end of Section 6). What remains of this point is a limit of the method: the
   list of the letters of a document is complete, but whether two forms of one letter name two objects is decided by
   a reader, the assistant, who read each list once and the changed lists a second time. A second reader may still
   find a place that this reading passed over.
7. **A fault of physics, recorded here because it limits point 5 (version 9).** Point 5 says that the chosen gauge
   group leaves "a massless gauge boson that attracts the two members of the doublet". That is true. But the document
   of the project on the superfluid and the manuscript also said that the potential $V_{\rm ds}$ does not act in the pair
   channel, and the document on the dark sector said without a condition that the zeugon selects the pair. The first
   sentence had been written without a computation and is false; the second holds under a condition. Three programs computed the forces on 5 December 2026: the potential acts in every pair channel; for
   slow particles it does not distinguish the channels, and the zeugon then selects the pair of one member $(+)$ and
   one member $(-)$; for fast particles, as at the density of the benchmark of the project, the potential favours
   pairs of two like members, and the two heavy gauge bosons act against the pair of the two unlike members. The
   requirement of item [3] of the task, that the new gauge boson mediates the pairing, is therefore met by the
   chosen group and potential at low density, and is an assumption at the density of the benchmark. The account is
   the provenance note `provenance/deviations/D3_pair_channel` of the repository; the symbols that the computation
   needed are in Section 2.5. Whether the benchmark or the potential is to be changed is the author's decision and
   has not been taken.
8. **A second fault in the same matter, which corrects point 7 (version 10).** Point 7 as it stood in version 9, and
   the documents corrected on that occasion, said that at low density the zeugon selects the pair of the project.
   That sentence was written after an examination of the pairs of spin zero only. A member $(+)$ and a member $(-)$
   without orbital angular momentum have four spin states: one of spin zero (the pair of the project) and three of
   spin one. Three programs computed the forces in all four on 5 December 2026. The zeugon and the potential act
   alike in all four. The two heavy gauge bosons repel the pair of spin one with the strength
   $\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star=1.2879$ in units of the zeugon's attraction, where they repel the pair of
   spin zero with $2(1+\sin^2\theta_\star)=3.9727$; the difference is $2+\tfrac23\sin^2\theta_\star+2\cos^2\theta_\star$, which is positive
   for every mixing angle; and they add a tensor force in the states of spin one. The pair of spin one is
   therefore bound more strongly than the pair of spin zero. What stands of point 7: among the pairs of spin zero
   the zeugon selects, for slow particles, the pair of one member $(+)$ and one member $(-)$; and the requirement of
   item [3] of the task, that the new gauge boson mediates the pairing, is met at low density in the sense that the
   zeugon binds a member $(+)$ and a member $(-)$. What does not stand: that the forces of the model select the
   pair of spin zero. They prefer the pair of spin one at low density, and, as far as they are computed, pairs of
   like members at the density of the benchmark. The account is the provenance note
   `provenance/deviations/D4_spin_one_pair` of the repository; the symbols are in Section 2.5. What follows for the
   model is the author's decision and has not been taken.
9. **The states with orbital angular momentum (version 11).** Point 8 holds for the states without orbital angular
   momentum. On 5 December 2026 the states with orbital angular momentum one and two were computed as well, by
   three programs and before any sentence about them was written. In the states with odd orbital angular momentum
   the force of the heavy bosons has the opposite sign, because it is an exchange force. In the state ${}^3{\rm P}_0$ (spin
   one, orbital angular momentum one, total angular momentum zero) the tensor operator has the value $-4$, and the
   tensor force attracts like the inverse cube of the distance, twice as strongly as in the pair of spin one. In
   the treatment for slow particles, with a hard core that stands for the cutoff of the model, this state is the
   lowest of all when the core is smaller than about 1.4 cutoff lengths, and its binding energy is then of the
   order of the mass, where that treatment does not hold; for a larger core the pair of spin one is the lowest.
   Which state of two dark spinors is the lowest in the model is therefore not established. It needs the two-body
   problem with the momentum cutoff of the model itself, which has not been done.

## 9. Record of how this file was made

| item | value |
|:--|:--|
| date | 4 December 2026 |
| machine | M5MAX, Apple M5 Max, macOS 27.2.1 |
| text extraction | pdftotext 26.11.0 (`-layout`); pdftoppm at 300 dpi and tesseract 5.5.4 for files 2 to 5 |
| notebook export | Wolfram Mathematica 15.0.1 through WolframScript 1.14.0 (`UsingFrontEnd` and `NotebookImport`, output cells excluded) |
| occurrence lists | `python3 code/python/audit_symbols.py` (Python 3.15.2, standard library), output in `build/symbol_audit/` (not committed, because it quotes the input files) |
| fingerprints | `shasum -a 256`, in `provenance/input_files.sha256` |
| this document | written by hand in Markdown; converted by `code/python/md2tex.py` and compiled by `code/scripts/build_doc.sh` (latexmk 4.88, pdfTeX of TeX Live 2026) |
| version 11 | 5 December 2026: one row added to Section 2.5 (the names of the states of two dark spinors) and two rows changed (the radial functions $\mathsf u$, $\mathsf d$ now also name those of a state with orbital angular momentum; the Bessel functions $J_3$, $J_5$ beside $J_{1/4}$); point 9 added to Section 8. In the first draft of the new passages of the document on the bound pairs an italic $b$ stood for the strength of a force; it would have met the index $b$ of the tensor operator in the same document, and it was replaced by its number before anything was built. The letters $L$ and $J$ for the orbital and the total angular momentum, usual in the literature, are not used in the documents (they have other meanings in gq); the documents write these two quantities in words. |
| version 10 | 5 December 2026: ten rows added to Section 2.5 (the units of a pair held by the zeugon, $r_{\rm B}$, $E_{\rm Ry}$, $\varrho$; its radial functions $\mathsf u$, $\mathsf d$; its binding energies; the radius $r_{\rm c}$ of a hard core; the momentum transferred $\mathsf q$; the potential energy of two like members; the tensor operator $\mathsf{Ten}$ and its function $V_{\rm ten}$; the two functions $v_{\rm cen}$, $v_{\rm ten}$ of the radial equations; the pairing coupling, the pair field and the pair amplitude as functions of the momenta; the operators that remove one particle and one pair); point 8 added to Section 8. Before the rows were written the registry was searched for each new letter. The sans-serif $\mathsf w$, the letter that the programs use for the second radial function, is taken (the weight of a pair state), so that function is $\mathsf d$ in the documents. No letter was given to the strengths of the forces of the heavy bosons (the sans-serif $\mathsf c$, which was considered, is a ratio of the dark-energy analysis): they are written out as $2(1+\sin^2\theta_\star)$ and $\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star$ |
| version 9 | 5 December 2026: six rows added to Section 2.5 (the mixing angle $\theta_\star$, the dark spinor in the mass basis $\hat\Psi_\star$, the two pairing couplings $G^{\rm ds}_{\rm pair}$ and $G^{\rm ds}_{\rm like}$ that the potential provides, the distance and the potential energy of two dark spinors, the two state symbols, the matrix $\mathsf Q$ of a density); point 7 added to Section 8. In the first draft of the new passages a bare $G$ stood for a coupling and an italic $O$ for a matrix; the list of the letters showed both, and they were replaced before anything was committed. The lists of the letters of the changed documents were made again and read; no letter of the new passages stands for a second thing |
| version 8 | 5 December 2026: the program `manuscript_symbols.py` had a gap (it did not list an italic letter next to another letter, nor a letter inside a subscript or superscript); the gap was closed, the manuscript surveyed again (six more places removed), and the six earlier documents, their provenance files and their figures brought into line; new rows in Sections 2.1, 2.4, 2.5, 2.6 and 2.7; open point 6 of Section 8 closed (end of Section 6) |
| version 7 | 5 December 2026: the symbols of the manuscript added (Section 2.7); every letter of the mathematics of the manuscript listed by the program `manuscript_symbols.py` and read; seventeen kinds of collision of the project with itself found and removed in the manuscript (end of Section 6); one open point added (Section 8, item 6) |
| version 6 | 5 December 2026: the symbols of the motion of the superfluid in time added (Section 2.5); three collisions of the project with itself found in doing so and removed (end of Section 6) |
| version 5 | 5 December 2026: the author's definition of XXX put in (Section 2.5, Section 8 item 4); the earlier reading "XXX = the compact group" was wrong and is withdrawn |
| version 4 | 5 December 2026: the registry was compared, symbol by symbol, with the tables of symbols of the gravity stage and of the dark energy stage; four collisions of the project with itself were found and removed (end of Section 6) |
| author of the audit | the assistant of PROJECT gq, for Patrick Lee Nash, Ph.D. |

**How to repeat the audit.** From the top folder of the repository, with the input files present:

```
mkdir -p build/text build/nbtext build/ocr
for f in *.pdf; do pdftotext -layout "$f" "build/text/${f%.pdf}.txt"; done
# the four scans: render and recognize
for f in "6dim dirac" "A Remarkable Representation" "A new spin-half" "Identities satisfied"; do
  pdftoppm -r 300 -gray "$f.pdf" "build/ocr/$f"
  for p in "build/ocr/$f"-*.pgm; do tesseract "$p" "${p%.pgm}"; done
  cat "build/ocr/$f"-*.txt > "build/text/$f.txt"
done
# the notebooks (one call per notebook, each limited to 360 s), with the two Wolfram applications of
# /Applications named by their full paths; the bare command "wolframscript" must never be used (see below)
WS=/Applications/WolframScript.app/Contents/MacOS/wolframscript
WK=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
for f in *.nb; do timeout -k 10 360 "$WS" -local "$WK" -code \
  "r=UsingFrontEnd[NotebookImport[\"$f\", Except[\"Output\"|\"Message\"|\"Print\"|\"Graphics\"] -> \"Text\"]];
   Export[\"build/nbtext/${f%.nb}.txt\", StringRiffle[ToString/@r, \"\n----\n\"], \"Text\"]"; done
python3 code/python/audit_symbols.py
code/scripts/build_doc.sh docs/MASTER_provenance.md
```

**A correction of 5 December 2026 to this step.** On 4 December the text of the notebooks was extracted with the bare
command `wolframscript -code ...`. Without the name of a kernel that command chooses a kernel by itself, and on the
computer of the project it started a copy of the Wolfram application that is not licensed and that the owner of the
computer has declared off limits (it must never be started, read or listed). The commands above now name the two
applications of `/Applications` by their full paths. On 5 December the extraction of all 14 notebooks was repeated with
them, on the licensed kernel of `/Applications/Wolfram.app`: each notebook took 2 to 3 seconds, each call ended with exit
code 0, and each of the 14 extracted text files is identical, byte for byte, to the file extracted on 4 December
(compared with the program `cmp`). The symbol audit of this document therefore rests on text extracted with the licensed
kernel, and none of its findings changes.
