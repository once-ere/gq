# The second model of the dark spinor: the gauge group ${\rm U}(1)_V\times{\rm U}(1)_A$, its spin-zero superfluid, dark matter and dark energy
Author: Patrick Lee Nash, Ph.D.
Date: 5 December 2026

## 0. What this document is

**Archive status: independent review completed; scientific sign-off withheld.** This is the earlier
second-model record, rather than the active Sol candidate. The review identified unsupported claims
about the symmetry, stability, dark-matter and dark-energy interpretations, as well as a possible
phase convention mismatch. The computations and original claims below are preserved as a record of
that work. They are unsuitable as validated predictions of the active model.

This document presents the second model of the dark spinor of PROJECT gq; its computations and its text are by the
assistant of the project (an artificial-intelligence model), working for the author. The owner of the project asked on
5 December 2026 for a new potential and, if needed, a new gauge group, with the spin-zero superfluid kept as a
requirement, and for the whole analysis to be done again, correctly. This version of the document contains
Part I (the model and its vacuum) and Part IV (dark matter and dark energy). Parts II (forces and pairs), III (the
superfluid by the three methods CJT, HS and KS) and V (gravity) are outside this archived edition and its review.

**How to read the claims.** Every statement of physics or mathematics in this document is a *claim*: in the
printed text it is followed by the names of the program checks that test it, or of the publication it is taken
from, or it is marked as an assumption. A statement that no check supports carries the words NOT COMPUTED. The
programs are printed completely, with their outputs, in Appendix A. The rule behind this practice is that a
number or a formula that no program has produced must not appear as a result.

**Audience.** The text is written for first-year graduate students in physics who know quantum field theory at the
level of a first course (Dirac fields, gauge invariance, spontaneous symmetry breaking) and general relativity at
the level of the Friedmann equations. Everything else is explained where it is used.

## 1. Symbols and words

<!-- DEFINITIONS -->
| symbol | meaning |
|:--|:--|
| $c,\ \hbar$ | speed of light, reduced Planck constant; units with $c=\hbar=1$ throughout |
| $\mathsf k_{\max}$ | the momentum cutoff of the dark sector; in Parts I to IV it is the unit of momenta, masses and energies (energy densities in $\mathsf k_{\max}^4$) |
| $\Psi$ | the dark spinor: eight anticommuting field components, two members $\psi_+$ and $\psi_-$, each a four-component Dirac field |
| $\gamma^\mu$ | Dirac matrices in the chiral basis: $\gamma^0=\begin{pmatrix}0&1\\1&0\end{pmatrix}$, $\gamma^j=\begin{pmatrix}0&\sigma_j\\-\sigma_j&0\end{pmatrix}$ (blocks of $2\times2$; $\sigma_j$ the Pauli matrices) |
| $\gamma^{\rm ch}$ | the chirality matrix $i\gamma^0\gamma^1\gamma^2\gamma^3={\rm diag}(-1,-1,1,1)$ |
| $\tau_1,\ \tau_3$ | Pauli matrices acting on the member index ($\tau_3={\rm diag}(1,-1)$) |
| $\bar\psi$ | $\psi^\dagger\gamma^0$ |
| $T_V,\ T_A$ | generators of the gauge group: $T_V=1_4\otimes\tau_3/2$ (vector), $T_A=\gamma^{\rm ch}\otimes\tau_3/2$ (axial) |
| $g_V,\ g_A$ | the gauge couplings of ${\rm U}(1)_V$ and ${\rm U}(1)_A$ |
| $\mathcal V_\mu$ | the gauge field of ${\rm U}(1)_V$, called *the vector boson* |
| $\mathcal Z_\mu$ | the gauge field of ${\rm U}(1)_A$, called *the zeugon* (from the Greek for a yoked pair) |
| ${\rm U}(1)_N$ | the global group of the dark fermion number (generator $1_8$) |
| ${\rm U}(1)_5$ | the global axial rotation of both members by the same angle, $\psi_\pm\to e^{ib\gamma^{\rm ch}}\psi_\pm$ |
| $S_\pm,\ P_\pm$ | the bilinears of one member: $S_\pm=\bar\psi_\pm\psi_\pm$, $P_\pm=\bar\psi_\pm i\gamma^{\rm ch}\psi_\pm$ |
| $V_{\rm ds}$ | the potential of the dark spinor (the "Vds" of the task) |
| $G,\ G_1,\ G_x$ | four-fermion couplings (dimension of an inverse mass squared; numbers in units of $\mathsf k_{\max}^{-2}$) |
| $m,\ m_\star$ | a mass of the dark spinor; $m_\star$ its value in the vacuum |
| $I(m),\ J(m)$ | $I(m)=\big[\sqrt{1+m^2}-m^2\,{\rm arcsinh}(1/m)\big]/(4\pi^2)$, $J(m)=\big[{\rm arcsinh}(1/m)-1/\sqrt{1+m^2}\big]/(2\pi^2)$ |
| $f$ | $m_\star\sqrt{J(m_\star)}$; the zeugon mass is $g_Af$ |
| $M_{\mathcal Z}$ | the mass of the zeugon |
| $\varphi_+,\ \varphi_-$ | the chiral phases of the masses of the two members |
| $\Phi,\ \Phi'$ | $\Phi=\varphi_++\varphi_-$ (the axial angle), $\Phi'=\varphi_+-\varphi_-$ |
| $\epsilon$ | $G_x/G_1$ |
| $U(\Phi),\ U_0$ | the potential of the axial angle and its scale |
| $F_\Phi$ | the decay constant of the axial mode |
| $m_5$ | the mass of the axial mode |
| $\mu_5,\ \chi_5$ | a chiral chemical potential; the coefficient of $\tfrac12\mu_5^2$ in the Lagrangian of one member |
| $\mathsf K$ | the $4\times4$ matrix of the potential in the bilinears $(S_+,P_+,S_-,P_-)$ |
| $\mathcal C,\ \mathcal X$ | charge conjugation; the exchange of the two members |
| $G_{\rm Newton}$ | Newton's constant |
| $M_{\rm Pl},\ \bar M_{\rm Pl}$ | the Planck mass $G_{\rm Newton}^{-1/2}$ and the reduced Planck mass $M_{\rm Pl}/\sqrt{8\pi}$ |
| $a,\ \mathsf N$ | the scale factor of the universe ($a=1$ today) and $\mathsf N=\ln a$ |
| $H,\ H_0,\ \mathsf h$ | the Hubble rate, its present value, and $\mathsf h=H/H_0$ |
| $\rho_{\rm crit}$ | the critical density today, $3H_0^2\bar M_{\rm Pl}^2$ |
| $\Omega_{\rm mat},\ \Omega_{\rm cdm},\ \Omega_{\rm rad}$ | present fractions of the critical density: all matter, cold dark matter, radiation |
| $\vartheta$ | the axial angle measured from the top of its potential, $\vartheta=\Phi-\pi$ |
| $\delta$ | the starting value of $\vartheta$ at redshift 99 |
| $F$ | $F_\Phi/\bar M_{\rm Pl}$ |
| $\mathsf y,\ \mathsf v,\ \mathsf v_0$ | $\mathsf y=F\,d\vartheta/d\mathsf N$; $\mathsf v$ the potential of the field in units of $\rho_{\rm crit}$; $\mathsf v_0$ its scale |
| $w,\ w_0,\ w_a$ | the equation of state (pressure over energy density) and the two numbers of the straight-line fit $w_0+w_a(1-a)$ |
| $z$ | the redshift, $1/a-1$ |
| $\xi$ | the temperature of a dark gas divided by that of the photons |
| $\Delta N_{\rm eff}$ | the contribution of a dark gas to the effective number of neutrino kinds |
| $M_{\rm ball},\ R_{\rm ball}$ | mass and radius of a dark ball |
| $\theta_{\rm i}$ | the starting distance of the axial angle from its minimum (Section 7) |
<!-- END DEFINITIONS -->

**Words.** A *gauge group* is a group of transformations of the fields that may depend on the point of space-time;
keeping the Lagrangian unchanged under it requires a *gauge field* for each generator. *Spontaneous symmetry
breaking*: the Lagrangian has a symmetry that its state of lowest energy, the vacuum, lacks. A *Goldstone mode* is
the excitation without mass that comes with each broken continuous symmetry; when the symmetry is gauged, the gauge
field absorbs the Goldstone mode and becomes massive (the *Higgs mechanism*). When a symmetry is broken only
approximately, its would-be Goldstone mode has a small mass and is called a *pseudo-Goldstone mode*. A *custodial
symmetry* is a symmetry that survives the breaking and thereby protects a relation among masses. A *mean field*
treatment replaces a product of field operators by its average value. *Dark matter* is matter that clusters under
gravity but neither emits nor absorbs light; *dark energy* is the component of the universe that makes its
expansion accelerate today.

## Part I. The model

## 2. Fields, gauge group and potential

**2.1 The fields and the group.** [[d]]The dark spinor $\Psi$ has the eight components of two Dirac fields $\psi_+$ and
$\psi_-$, the *members* $(+)$ and $(-)$; in a product of matrices the Dirac index is written first and the member index
second, so that $1_4\otimes\tau_3$ acts as $+1$ on $\psi_+$ and as $-1$ on $\psi_-$. Its Lagrangian is
$$\mathcal L_{\rm ds}=\bar\Psi\,i\gamma^\mu D_\mu\Psi-V_{\rm ds},\qquad D_\mu=\partial_\mu+ig_VT_V\mathcal V_\mu+ig_AT_A\mathcal Z_\mu ,$$
together with the kinetic terms $-\tfrac14\mathcal V_{\mu\nu}\mathcal V^{\mu\nu}-\tfrac14\mathcal Z_{\mu\nu}\mathcal Z^{\mu\nu}$ of the two gauge fields
($\mathcal V_{\mu\nu}=\partial_\mu\mathcal V_\nu-\partial_\nu\mathcal V_\mu$, and the same for $\mathcal Z$).[[/d]] The compact group of the task
("cg") is ${\rm U}(1)_V\times{\rm U}(1)_A$; the non-compact group that contains the Poincaré group ("ncg") is the group of
the gauge theory of gravitation of Part V. [[c:M2-01]]The two generators $T_V$ and $T_A$ are Hermitian and commute, and each
has the eigenvalues $+\tfrac12$ and $-\tfrac12$, four times each.[[/c]] The member $(+)$ therefore carries the vector charge
$+\tfrac12$ and the member $(-)$ the vector charge $-\tfrac12$; under ${\rm U}(1)_A$ the left-handed and the right-handed
components of a member carry opposite charges. [[c:M2-02]]The anomaly coefficients of the gauge group (for every choice of
three generators among $T_V$ and $T_A$, the sum over the left-handed Weyl components of the product of their three
charges minus the same sum over the right-handed ones), and the sums of the charges of each generator (the mixed
anomaly with gravity), are all zero.[[/c]] The gauge theory is therefore consistent at the quantum level.

**2.2 The bilinears and their transformations.** [[c:M2-03]]Under ${\rm U}(1)_V$ the bilinears $S_\pm$ and $P_\pm$ are
invariant; under ${\rm U}(1)_A$ with the angle $\alpha$ the pair $(S_+,P_+)$ turns as a vector of a plane by the angle
$\alpha$, and the pair $(S_-,P_-)$ by $-\alpha$.[[/c]] [[c:M2-04]]A mass term $m\bar\Psi\Psi$ is invariant under ${\rm U}(1)_V$ and
not invariant under ${\rm U}(1)_A$: the axial gauge symmetry requires that the Lagrangian has no mass term.[[/c]] Masses must
therefore come from the vacuum, through a potential of four fermion fields.

**2.3 Version 1 of the potential, and why it was changed.** The first potential tried for this model was
[[d]]$$V_{\rm ds}^{(1)}=-2G\,\big[S_+S_--P_+P_-\big],$$
which couples a member $(+)$ only to a member $(-)$.[[/d]] [[c:M2-05]]$V^{(1)}_{\rm ds}$ is invariant under ${\rm U}(1)_V$ and
${\rm U}(1)_A$.[[/c]] With it the whole chain of this project was computed and checked (forces, pairs, the superfluid, the three
methods; the programs are listed in Section 13). Its vacuum breaks one continuous symmetry, the gauged ${\rm U}(1)_A$,
whose would-be Goldstone mode the zeugon absorbs; so version 1 has no light field that could act as dark energy, and
its vacuum energy is negative (Section 8.1 shows the same for version 2). The task prescribes a new potential in
that case. Version 2 keeps the gauge group and changes the potential.

**2.4 Version 2 of the potential.** [[d]]The potential of version 2 is
$$V_{\rm ds}=-G_1\big[S_+^2+P_+^2+S_-^2+P_-^2\big]-2G_x\big[S_+S_--P_+P_-\big],\qquad 0<G_x\ll G_1 ,$$
with two positive couplings, the second much smaller than the first.[[/d]]
[[c:M2-06]]Under ${\rm U}(1)_5$ with the angle $b$ both pairs $(S_+,P_+)$ and $(S_-,P_-)$ turn by the angle $2b$ in the
same sense; hence $S_+^2+P_+^2+S_-^2+P_-^2$ is invariant under ${\rm U}(1)_5$, while $S_+S_--P_+P_-$ turns into
$\cos4b\,(S_+S_--P_+P_-)+\sin4b\,(S_+P_-+P_+S_-)$ and is not invariant.[[/c]] The term with $G_1$ thus has a symmetry more than the
gauge group, ${\rm U}(1)_5$, and the small term with $G_x$ breaks it. This is the structure of a *pseudo-Goldstone* field:
the vacuum will break ${\rm U}(1)_5$, and the would-be Goldstone mode of ${\rm U}(1)_5$ will have a mass that goes to zero
with $G_x$. That mode, the *axial mode*, is the candidate for dark energy of Part IV. The term with $G_1$ acts within
each member; the pairing of a member $(+)$ with a member $(-)$, which the task requires, is then left to the gauge
bosons (Parts II and III).

[[c:M2-07]]Written as a quadratic form in the bilinears $X=(S_+,P_+,S_-,P_-)$ the potential is $V_{\rm ds}=-\tfrac12X\cdot\mathsf K\cdot X$ with
$$\mathsf K=\begin{pmatrix}2G_1&0&2G_x&0\\0&2G_1&0&-2G_x\\2G_x&0&2G_1&0\\0&-2G_x&0&2G_1\end{pmatrix},$$
and $\mathsf K$ commutes with the rotation of ${\rm U}(1)_A$ (the two planes turned by opposite angles), and with that of
${\rm U}(1)_5$ (both planes turned by the same angle) only if $G_x$ is zero.[[/c]]

## 3. The vacuum

**3.1 The mean field.** [[d]]In the mean-field treatment (the Hubbard-Stratonovich transformation), the potential is
replaced by mass fields $Y=(Y_{S+},Y_{P+},Y_{S-},Y_{P-})$ that couple to the bilinears, and the energy of a constant
state is the energy of the mass fields plus that of the Dirac sea of fermions in them.[[/d]]
[[c:M2-08]]A constant mass field $Y=-m\,(\cos\varphi_+,\sin\varphi_+,\cos\varphi_-,\sin\varphi_-)$ gives each member the mass term
$-m\bar\psi_\pm e^{i\varphi_\pm\gamma^{\rm ch}}\psi_\pm$; the energy spectrum of a Dirac field with this mass term is independent of the phase
($\det[\gamma^\mu k_\mu-me^{i\varphi\gamma^{\rm ch}}]=(k^\mu k_\mu-m^2)^2$); and the energy of the mass fields is
$$\tfrac12\,Y\cdot\mathsf K^{-1}\cdot Y=\frac{m^2\,(G_1-G_x\cos\Phi)}{2\,(G_1^2-G_x^2)},\qquad\Phi=\varphi_++\varphi_- ,$$
for every value of the two phases.[[/c]]
[[d]]The energy density of a constant state, measured from zero order parameters, is therefore
$$E(m,\Phi)=\frac{m^2\,(G_1-G_x\cos\Phi)}{2\,(G_1^2-G_x^2)}-{\rm Sea}(m),\qquad{\rm Sea}(m)=\frac{2}{\pi^2}\int_0^1k^2\big[\sqrt{k^2+m^2}-k\big]\,dk ,$$
where ${\rm Sea}(m)$ is the energy of the filled Dirac sea of the two members (two spin states each, the energy
$-\sqrt{k^2+m^2}$ per filled state, measured from $m=0$; the momenta run up to the cutoff, $|k|\le1$).[[/d]]
[[c:M2-09]]The Dirac-sea integral has the closed form $\int_0^1k^2\big[\sqrt{k^2+m^2}-k\big]dk=\big[(2+m^2)\sqrt{1+m^2}-m^4\,{\rm arcsinh}(1/m)\big]/8-\tfrac14$,
and at $G_x=0$ the derivative of $E$ is $dE/dm=m\,\big[1/G_1-4I(m)\big]$, so that the vacuum mass $m_\star$ solves the gap equation
$1=4G_1I(m_\star)$.[[/c]] [[c:M2-10]]For $m_\star=0.1$, $0.2$, $0.3$ and $0.5$ the minimum of $E(m,0)$ at $G_x=0$ lies at the $m_\star$ of the
gap equation (the derivative there is below $10^{-9}$ of the size of its terms, and an independent search finds the
minimum within $10^{-6}$ of $m_\star$), and the vacuum energy $E(m_\star,0)$ is negative.[[/c]] [[d]]The program takes $m_\star$ as the parameter
of the model and computes $G_1=1/(4I(m_\star))$.[[/d]] The benchmark of this document is [[c:M2-11]]$m_\star=0.3$, for which
$G_1=11.33$ and the vacuum energy is $E(m_\star,0)=-2.44\times10^{-4}$ in units of $\mathsf k_{\max}^4$.[[/c]]

**3.2 What the vacuum breaks.** [[c:M2-12]]With a condensate $s\,1_8$ (both members massive, the same phase) the change of the
mass matrix under an infinitesimal transformation is zero for ${\rm U}(1)_V$ and ${\rm U}(1)_N$, which remain unbroken, and
$2isT_A$ for ${\rm U}(1)_A$, which is broken when $s$ is not zero.[[/c]] ${\rm U}(1)_5$ is broken too (its rotation changes the
phase of the condensate). The gauge field of the unbroken ${\rm U}(1)_V$, the vector boson, therefore keeps zero mass (a
mass term $\mathcal V_\mu\mathcal V^\mu$ is forbidden by the unbroken gauge invariance), and the zeugon acquires a mass by the Higgs
mechanism.

**3.3 The masses of the phases and of the zeugon.** Two phases $\varphi_+$, $\varphi_-$ of the condensate can change from
point to point. [[c:M2-13]]Their Lagrangian $\tfrac{f^2}{4}\big[(\partial\varphi_+)^2+(\partial\varphi_-)^2\big]$ equals
$\tfrac{f^2}{8}\big[(\partial\Phi)^2+(\partial\Phi')^2\big]$ with $\Phi=\varphi_++\varphi_-$ and $\Phi'=\varphi_+-\varphi_-$; with the zeugon in the covariant
derivatives, $\tfrac{f^2}{4}\big[(\partial\varphi_++g_A\mathcal Z)^2+(\partial\varphi_--g_A\mathcal Z)^2\big]$ contains the mass term
$\tfrac12g_A^2f^2\mathcal Z_\mu\mathcal Z^\mu$ and no term that couples $\mathcal Z$ to $\partial\Phi$: the zeugon absorbs the direction $\Phi'$ and has
the mass $M_{\mathcal Z}=g_Af$, while the direction $\Phi$, the axial mode, stays a field of its own.[[/c]] The coefficient $f^2/4$ is
derived in Section 5.2. [[c:M2-14]]For the benchmark $f=0.0662$, and the zeugon is lighter than two dark spinors,
$M_{\mathcal Z}<2m_\star$, for $g_A<9.06$.[[/c]]

**3.4 The custodial group.** The task asks that the gauge group break to a product that contains a custodial
${\rm U}(1)$, which protects the mass of the new spin-one boson that appears by the Higgs mechanism. [[c:M2-15]]In this model
we assume the following reading: the custodial group is the unbroken ${\rm U}(1)_V$, together with the discrete symmetry
$\mathcal C\mathcal X$ of Section 3.5; the pattern of the breaking is ${\rm U}(1)_V\times{\rm U}(1)_A\to{\rm U}(1)_V$, with the global
${\rm U}(1)_N$ unbroken and the global ${\rm U}(1)_5$ broken.[[/c]] The custodial group keeps the vector boson at zero mass and,
through $\mathcal C\mathcal X$, protects the zeugon: it forbids the mixing of the zeugon with the vector boson (which would change
the zeugon mass $g_Af$) and keeps the zeugon stable (Section 3.5). This is a reading of the words of the task, stated as
such.

**3.5 The symmetry CX.** [[c:M2-16]]Let $\mathcal C$ be charge conjugation, $\psi\to C\bar\psi^{\mathsf T}$ with $C=i\gamma^2\gamma^0$, under which a
bilinear $\bar\Psi M\Psi$ becomes $\bar\Psi\,CM^{\mathsf T}C^{-1}\Psi$, and $\mathcal X$ the exchange of the two members ($M\to(1\otimes\tau_1)M(1\otimes\tau_1)$).
Under the product $\mathcal C\mathcal X$ the vector current $\bar\Psi\gamma^\mu T_V\Psi$ is even and the axial current $\bar\Psi\gamma^\mu T_A\Psi$ is odd;
$S_+\leftrightarrow S_-$ and $P_+\leftrightarrow P_-$, so that $V_{\rm ds}$ is invariant; the kinetic term is invariant; the condensate
$S_++S_-$ is even; the direction $P_++P_-$ of the axial mode is even, and the direction $P_+-P_-$ that the zeugon absorbs is odd.[[/c]]
[[c:M2-17]]Hence $\mathcal C\mathcal X$ is a symmetry of the Lagrangian and of the vacuum under which the vector boson and the axial mode are
even and the zeugon is odd: a kinetic mixing $\mathcal V_{\mu\nu}\mathcal Z^{\mu\nu}$ is odd and cannot appear, and the zeugon cannot decay into
any number of vector bosons and axial modes, which are all even.[[/c]] A zeugon can decay only into a state that is odd under
$\mathcal C\mathcal X$ and has zero dark fermion number, such as a dark spinor and its antiparticle, which needs $M_{\mathcal Z}$ above about
$2m_\star$ (exactly: above the lightest such state; the binding of a dark spinor to its own antiparticle is NOT COMPUTED in
this project).

## Part IV. Dark matter and dark energy

## 4. What a candidate must do, and the observations used

**For dark matter.** (i) Its pressure must be small compared with its energy density long before today. (ii) It
must be stable over the age of the universe. (iii) It must clump into galaxies; for fermions the Pauli principle
limits how densely they can be packed, which gives a lower bound on their mass. (iv) Its particles must not scatter
from each other too strongly: colliding clusters of galaxies show that dark matter is nearly collisionless. (v) It
must be there in the right amount; a complete theory explains the amount, a candidate at least must not contradict it.

**For dark energy.** (i) An equation of state $w$ close to $-1$ today. (ii) The right amount, about two thirds of the
critical density. (iii) Not too much of it in the past.

**For everything.** No contradiction with the measured amount of radiation in the early universe ($\Delta N_{\rm eff}$).

**The observations used.** [[c:M2-18]]The Planck Collaboration reports, for the base cosmological model,
$H_0=(67.4\pm0.5)$ km s$^{-1}$ Mpc$^{-1}$, $\Omega_{\rm mat}=0.315\pm0.007$ and $\Omega_ch^2=0.120\pm0.001$ for cold dark matter
($h=H_0/(100$ km s$^{-1}$ Mpc$^{-1})$), and, combined with baryon acoustic oscillations, $N_{\rm eff}=2.99\pm0.17$.[[/c]]
[[c:M2-19]]The Standard-Model value of the effective number of neutrino kinds is $3.0440\pm0.0002$.[[/c]]
[[c:M2-20]]The temperature of the cosmic microwave background is $2.72548\pm0.00057$ K.[[/c]] [[c:M2-21]]From these values the programs
compute $H_0=1.4377\times10^{-33}$ eV, $\rho_{\rm crit}=3.678\times10^{-11}$ eV$^4$, the fourth root of the dark-energy density
$(1-\Omega_{\rm mat})\rho_{\rm crit}$ equal to $2.240$ meV, $\Omega_{\rm cdm}=0.2642$ and $\Omega_{\rm rad}=9.207\times10^{-5}$ (photons and $3.044$ kinds of
neutrinos without mass), with $M_{\rm Pl}=1.2209\times10^{19}$ GeV and $\bar M_{\rm Pl}=2.4353\times10^{18}$ GeV from the exact constants
of the international system of units and Newton's constant of CODATA 2018.[[/c]]

## 5. The light axial mode

**5.1 Its potential.** [[c:M2-22]]At fixed $m$ the energy $E(m,\Phi)$ depends on $\Phi$ only through
$-G_xm^2\cos\Phi/(2(G_1^2-G_x^2))$. Minimizing over $m$ at each $\Phi$ gives the potential of the axial angle
$$U(\Phi)=E_{\min}(\Phi)-E_{\min}(0)=U_0\,(1-\cos\Phi)+\frac{\epsilon^2\sin^2\Phi}{8G_1^2J(m_\star)}+O(\epsilon^3),\qquad U_0=\frac{G_xm_\star^2}{2G_1^2},\quad\epsilon=\frac{G_x}{G_1}.$$
The first term follows because $E_{\min}$ depends on $\Phi$ only through $u=(G_1-G_x\cos\Phi)/(G_1^2-G_x^2)$ and
$dE_{\min}/du=m^2/2$; the second because $d^2E_{\min}/du^2=m\,dm/du$ and $dm/du=1/(4I'(m))$ with $I'(m)=-mJ(m)$.[[/c]]
[[c:M2-24]]For $m_\star=0.1$, $0.2$, $0.3$ and $0.5$ and $\epsilon=10^{-2}$, $10^{-3}$, $10^{-4}$, the potential computed by minimizing over $m$ at
thirteen angles agrees with this formula: the deviation from $U_0(1-\cos\Phi)$ falls by the factor ten per factor ten in
$\epsilon$, and at $\epsilon=10^{-4}$ its largest value equals the second-order term within one per cent.[[/c]] [[d]]Figure 1 shows the
potential for $\epsilon=0.01$.[[/d]]

![Figure 1. The potential of the axial angle in units of its scale U_0. Dots: the energy minimized over the mass at each angle, for the benchmark mass and G_x one hundredth of G_1 (Rust program). Solid line: the first-order formula 1 - cos(Phi). Dashed line: with the second-order term. Made by the Wolfram program model2_dark_figures.wls.](figures/m2_axial_potential.pdf)

**5.2 Its kinetic term.** A phase that changes slowly in time, $\varphi(t)$, can be removed from the mass term by a
change of the field variable, and it then reappears in the kinetic term. [[c:M2-25]]With $\psi=e^{-i\varphi\gamma^{\rm ch}/2}\chi$ the
Lagrangian $\bar\psi\big[i\gamma^\mu\partial_\mu-me^{i\varphi\gamma^{\rm ch}}\big]\psi$ becomes $\bar\chi\big[i\gamma^\mu\partial_\mu-m\big]\chi+\tfrac12(\partial_\mu\varphi)\,\bar\chi\gamma^\mu\gamma^{\rm ch}\chi$; a
phase that turns in time thus acts as a chiral chemical potential $\mu_5=\tfrac12\,d\varphi/dt$; and the one-particle
Hamiltonian $\alpha\cdot k+\beta m-\mu_5\gamma^{\rm ch}$ ($\alpha_j=\gamma^0\gamma^j$, $\beta=\gamma^0$) has the energies
$\pm\sqrt{m^2+(|k|+\mu_5)^2}$ and $\pm\sqrt{m^2+(|k|-\mu_5)^2}$.[[/c]] [[d]]The energy density of the filled Dirac sea of one member is
then $\Omega(\mu_5)=-\frac{1}{2\pi^2}\int_0^1k^2\big[\sqrt{m^2+(k+\mu_5)^2}+\sqrt{m^2+(k-\mu_5)^2}\big]dk$, and the Lagrangian of the slowly
turning phase is $-\Omega(\mu_5)={\rm const}+\tfrac12\chi_5\mu_5^2+\dots$ with $\chi_5=-d^2\Omega/d\mu_5^2$ at $\mu_5=0$.[[/d]]
[[c:M2-26]]The coefficient is $\chi_5=\frac{m^2}{\pi^2}\big[{\rm arcsinh}(1/m)-1/\sqrt{1+m^2}\big]=2m^2J(m)$; it is found from the full one-particle
energies by a second difference (Rust) and from a numerical diagonalization of the Hamiltonian (Python) within
$2\times10^{-8}$ for $m_\star=0.1$, $0.2$, $0.3$ and $0.5$. For one member the Lagrangian is therefore
$\tfrac12\chi_5\mu_5^2=\tfrac{f^2}{4}(d\varphi/dt)^2$ with $f^2=m_\star^2J(m_\star)$, the coefficient used in Section 3.3.[[/c]]
[[c:M2-23]]We assume, as the Lorentz invariance of the effective theory requires, that the same coefficient multiplies
the square of the gradient of the phase; only the time derivative enters the homogeneous universe of Sections 6 and 7.[[/c]]

**5.3 Its mass.** [[c:M2-27]]With the kinetic term $\tfrac{f^2}{8}(\partial\Phi)^2$ of Section 3.3 the axial mode has the Lagrangian
$\tfrac12F_\Phi^2(\partial\Phi)^2-U(\Phi)$ with the decay constant $F_\Phi=f/2$. Its mass, from the curvature of the
potential at its minimum, is
$$m_5^2=\frac{U''(0)}{F_\Phi^2}=\frac{2\,G_xm_\star^2}{G_1^2f^2}\,\big[1+O(\epsilon)\big];$$
the curvature of the computed potential divided by $F_\Phi^2=\chi_5/8$ agrees with this formula, the deviation falling by
the factor ten per factor ten in $\epsilon$ and equal at $\epsilon=10^{-4}$ to the second-order term $2\epsilon I(m_\star)/f^2$
within one per cent.[[/c]] The mass goes to zero with $G_x$: a small $G_x$ makes a light field, and this is the point of version 2.

## 6. The axial mode as dark energy

**6.1 The equations.** A field that sits away from the bottom of its potential has potential energy; while it moves
slowly, its pressure is nearly minus its energy density, and it acts like a slowly changing cosmological constant.
[[d]]For the homogeneous axial angle in a spatially flat universe that also contains matter, with
$\vartheta=\Phi-\pi$ measured from the top of the potential (so that $U=U_0(1+\cos\vartheta)$), $\mathsf N=\ln a$ as the time variable,
$F=F_\Phi/\bar M_{\rm Pl}$, $\mathsf y=F\,d\vartheta/d\mathsf N$, $\mathsf v=\tfrac12\mathsf v_0(1+\cos\vartheta)$ and $\mathsf v_0=2U_0/\rho_{\rm crit}$, the field equation
$\ddot\Phi+3H\dot\Phi+U'(\Phi)/F_\Phi^2=0$ and Friedmann's equation $3\bar M_{\rm Pl}^2H^2=\rho_{\rm mat}+\tfrac12F_\Phi^2\dot\Phi^2+U$ become
$$\mathsf h^2=\frac{\Omega_{\rm mat}e^{-3\mathsf N}+\mathsf v}{1-\mathsf y^2/6},\qquad\frac{d\vartheta}{d\mathsf N}=\frac{\mathsf y}{F},\qquad
\frac{d\mathsf y}{d\mathsf N}=-\Big(3+\frac{d\ln\mathsf h}{d\mathsf N}\Big)\mathsf y+\frac{3\mathsf v_0}{2F}\,\frac{\sin\vartheta}{\mathsf h^2},\qquad
\frac{d\ln\mathsf h}{d\mathsf N}=-\frac12\Big(\frac{3\Omega_{\rm mat}e^{-3\mathsf N}}{\mathsf h^2}+\mathsf y^2\Big),$$
and the equation of state of the field and its mass are
$$w=\frac{\mathsf h^2\mathsf y^2/6-\mathsf v}{\mathsf h^2\mathsf y^2/6+\mathsf v},\qquad\frac{m_5}{H_0}=\frac{\sqrt{3\mathsf v_0/2}}{F}.$$
The energy density of the true vacuum ($\Phi=0$) is set to zero by the choice of the constant in the potential.[[/d]]
[[c:M2-28]]We assume that the constant term of the potential (the cosmological constant) cancels the negative vacuum energy of
Section 3.1, so that the energy density of the true vacuum is zero; the model does not explain this choice.[[/c]] Only two numbers of
the model enter: $F$ and $\mathsf v_0$. [[d]]In the model, $F=F_\Phi/\bar M_{\rm Pl}$ fixes the cutoff.[[/d]] [[c:M2-29]]for the benchmark the cutoff is
$\mathsf k_{\max}=6.03\,F\,M_{\rm Pl}$, and it equals the Planck mass for $F=0.1659$.[[/c]]

**The start and the two conditions.** [[d]]The computation starts at redshift 99 with the angle at the small distance $\delta$
from the top of its potential and with the velocity of a field held almost fixed by the expansion during the matter
era, $\mathsf y=\mathsf v_0\sin\delta/(3F\mathsf h^2)$; radiation is left out (at redshift 99 it is about three per cent of the matter).
Two conditions fix $\mathsf v_0$ and $\delta$: $\mathsf h=1$ today (the field is then the fraction $1-\Omega_{\rm mat}$ of the present density),
and a chosen value of $w$ today. Only fields on their first way down are accepted, $0<\vartheta<\pi$ today.[[/d]]

**6.2 The solutions.** [[c:M2-30]]The Rust program solves these equations with the second-order backward differentiation
formula (BDF2), the Python program with the implicit trapezoidal rule, the Wolfram program with the solver IDA; the
three agree to better than $2\times10^{-7}$ in $w$ and in $\mathsf h^2$ today for all solutions computed by more than one program, and
the fitted $w_0$ and $w_a$ of the Rust and Python programs agree within $10^{-7}$.[[/c]] [[c:M2-31]]Two checks of the method: a field at rest at the
top is found to need $\mathsf v_0=0.685$, the value of a cosmological constant, and halving the step twice changes the result in
the ratio $3.995$, as a method of the second order must.[[/c]] [[d]]The table is for a present equation of state of $-0.82$.[[/d]]

| $F$ | $\mathsf k_{\max}/M_{\rm Pl}$ | $\delta$ | $\mathsf v_0$ | fitted $w_0$ | fitted $w_a$ | $m_5/H_0$ |
|:--|:--|:--|:--|:--|:--|:--|
| [[c:M2-32]]$0.05$ | $0.301$ | $1.185\times10^{-7}$ | $0.6952$ | $-0.9701$ | $-0.0730$ | $20.42$[[/c]] |
| [[c:M2-33]]$0.1$ | $0.603$ | $9.485\times10^{-4}$ | $0.7074$ | $-0.9419$ | $-0.1377$ | $10.30$[[/c]] |
| [[c:M2-34]]$0.1659$ | $1.000$ | $0.02801$ | $0.7271$ | $-0.9099$ | $-0.2022$ | $6.294$[[/c]] |
| [[c:M2-35]]$0.34$ | $2.049$ | $0.3265$ | $0.8063$ | $-0.8618$ | $-0.2654$ | $3.235$[[/c]] |
| [[c:M2-36]]$1$ | $6.027$ | $1.461$ | $1.5529$ | $-0.8304$ | $-0.2712$ | $1.526$[[/c]] |

[[d]](Angles in radian. "Fitted": the straight line $w_0+w_a(1-a)$ closest to the computed $w$ on $0.4\le a\le1$, by least
squares with equal weight per interval of $a$.)[[/d]] [[c:M2-37]]At the Planck cutoff and for a present equation of state of $-0.70$
the solution has $\delta=0.03413$, $\mathsf v_0=0.7565$, $w_0=-0.8496$ and $w_a=-0.3377$.[[/c]]

![Figure 2. The equation of state of the axial mode against the redshift, for five values of F (in brackets the cutoff) and the present value of the table. Lines: the Rust program. Dots: the Wolfram program with the solver IDA. Made by model2_dark_figures.wls.](figures/m2_dark_energy_w.pdf)

**Reading the table and Figure 2.** [[c:M2-63]]The axial mode is dark energy of the *thawing* kind: in all twenty computed
histories $w$ is below $-0.95$ at redshift 3, rises to its present value, and the fit has $w_0>-1$ and $w_a<0$.[[/c]]
Its mass must be a few times the present Hubble rate: a much lighter field would not yet have moved (a cosmological
constant), a much heavier one would have fallen long ago. The smaller $F$, that is the lower the cutoff, the closer to
the top of its potential the angle must have started (Figure 4).

**6.3 In ordinary units.** [[c:M2-38]]For the Planck cutoff and a present equation of state of $-0.82$: the dark spinor has the
mass $m_\star\mathsf k_{\max}=3.66\times10^{18}$ GeV, the zeugon $g_A\times8.08\times10^{17}$ GeV, the scale $U_0^{1/4}$ of the potential is $1.91$ meV,
the axial mode has the mass $m_5=9.05\times10^{-33}$ eV, the coupling is $G_x=1.72\times10^{-120}\,\mathsf k_{\max}^{-2}$, and an angle chosen at random
between $0$ and $2\pi$ lies within $\delta$ of the top with the chance $8.9\times10^{-3}$.[[/c]]

**6.4 Comparison with the observations.** [[c:M2-39]]The Dark Energy Survey with its supernovae, galaxy clustering and lensing,
combined with the baryon acoustic oscillations of the second data release of the Dark Energy Spectroscopic Instrument,
reports $w_0=-0.84^{+0.06}_{-0.07}$ and $w_a=-0.53^{+0.33}_{-0.28}$, a deviation from a cosmological constant of 2.3 standard deviations;
with the primary cosmic microwave background added, $w_0=-0.82\pm0.05$ and $w_a=-0.63^{+0.21}_{-0.18}$, 3.0 standard deviations.[[/c]]

![Figure 3. The plane of the two fitted numbers. Lines with markers: the axial mode, for five values of F; along each line the present w takes four values, the one closest to minus one at the upper left. Crosses: the two observational results, with their one-standard-deviation ranges (their correlation is not shown). Big dot: a cosmological constant. Made by model2_dark_figures.wls.](figures/m2_w0_wa.pdf)

**Reading Figure 3.** The axial mode lies on the same side of the cosmological constant as the observations (Section 6.2).
[[c:M2-40]]For the Planck cutoff and a present $w$ of $-0.70$ the fitted $(w_0,w_a)=(-0.8496,-0.3377)$ lies $0.59$ standard
deviations from the observed $w_0$ and $1.39$ from the observed $w_a$ of the second result; for a present $w$ of $-0.82$,
$(-0.9099,-0.2022)$ lies $1.80$ and $2.04$ standard deviations away (the correlation of the two errors ignored).[[/c]] The axial
mode is thus compatible with these data and closer to them than a cosmological constant, but it does not reach their
central values: it changes more gently than they suggest. These comparisons ignore the correlation of the errors, and
the fit to $w$ is not the fit that the surveys make (they fit distances); a proper comparison needs the data themselves
and is NOT COMPUTED.

**A sharp difference.** [[c:M2-41]]Along all twenty computed histories the equation of state stays at or above $-1$, as it must,
because the kinetic energy $\mathsf h^2\mathsf y^2/6$ and the potential $\mathsf v$ are both at least zero.[[/c]] The straight line of the central
values of the observations crosses $-1$ in the past. If future data establish that the equation of state of the
dark energy was below $-1$, the axial mode alone is excluded.

**6.5 What this identification costs.**
1. **The zero of the energy.** The energy of the true vacuum is set to zero (assumption of Section 6.1). The model does
   not explain this; no known theory does (the cosmological-constant problem).
2. **An extremely small coupling.** [[c:M2-42]]For the Planck cutoff the coupling that breaks ${\rm U}(1)_5$ is
   $G_x=1.72\times10^{-120}\,\mathsf k_{\max}^{-2}$, against $G_1=11.33\,\mathsf k_{\max}^{-2}$.[[/c]] [[n]]That a small $G_x$ is protected (with $G_x$ set to zero the theory has the
   symmetry ${\rm U}(1)_5$, so corrections to $G_x$ would be proportional to $G_x$) is the usual argument; it is NOT COMPUTED
   here.[[/n]] The value of $G_x$ is not explained. Gravity is
   widely expected to break every global symmetry at some level; whether ${\rm U}(1)_5$ survives well enough is NOT COMPUTED.
3. **A cutoff near the Planck mass.** The decay constant must be a good fraction of the reduced Planck mass, so the
   cutoff of the dark sector must be near the Planck mass (Figure 4), where a description by four-fermion
   interactions, and Einstein's equations themselves, are at the limit of what can be trusted.
4. **A starting angle near the top.** [[c:M2-43]]For the Planck cutoff the angle must have started within $0.0157$ to $0.0341$
   radian of the top (present $w$ from $-0.95$ to $-0.70$); for $\mathsf k_{\max}=0.603\,M_{\rm Pl}$ within $5.3\times10^{-4}$ to
   $1.16\times10^{-3}$, and for $\mathsf k_{\max}=0.301\,M_{\rm Pl}$ within $6.6\times10^{-8}$ to $1.46\times10^{-7}$.[[/c]] Nothing in the model puts the angle there.

![Figure 4. How close to the top of its potential the axial angle must have started, against the cutoff (benchmark mass), for four present values of w. The dashed line marks the Planck mass. Made by model2_dark_figures.wls from the table of the Rust program.](figures/m2_axial_start.pdf)

## 7. The axial mode as dark matter instead

If the mass of the axial mode is much larger than the Hubble rate today, the field fell from its starting value long
ago and now oscillates about the bottom of its potential. An oscillating field behaves as cold matter.
[[c:M2-44]]In the radiation era ($H=1/(2t)$) the equation $\ddot\phi+\tfrac{3}{2t}\dot\phi+m_5^2\phi=0$ has the solution that starts at rest at
$\phi_{\rm i}$, $\phi(t)=\phi_{\rm i}\,\Gamma(\tfrac54)\big(\tfrac{2}{m_5t}\big)^{1/4}J_{1/4}(m_5t)$ ($J_{1/4}$ the Bessel function, $\Gamma$ Euler's gamma function); its energy
density tends to $m_5^2\phi_{\rm i}^2\Gamma(\tfrac54)^2(\sqrt2/\pi)(m_5t)^{-3/2}$, proportional to $a^{-3}$, the law of cold matter; and with
$H=H_0\sqrt{\Omega_{\rm rad}}\,a^{-2}$ the present fraction of the critical density is
$$\Omega_5=\frac{4\,\Gamma(\tfrac54)^2}{3\pi}\,\Omega_{\rm rad}^{3/4}\Big(\frac{m_5}{H_0}\Big)^{1/2}\Big(\frac{\phi_{\rm i}}{\bar M_{\rm Pl}}\Big)^2 ,$$
where $\phi_{\rm i}$ is the starting value of the canonical field.[[/c]]
[[d]]Here $\phi=F_\Phi\Phi$ is the canonical field of the axial mode near its minimum and $\phi_{\rm i}=F_\Phi\theta_{\rm i}$, with $\theta_{\rm i}$ the
starting distance of the angle from its minimum.[[/d]] [[c:M2-45]]Setting $\Omega_5=\Omega_{\rm cdm}$ gives, for the benchmark:
for $m_5=2\times10^{-20}$ eV, $F_\Phi\theta_{\rm i}=0.0147\,\bar M_{\rm Pl}$ and, for $\theta_{\rm i}=1$, $\mathsf k_{\max}=0.0886\,M_{\rm Pl}$; for $m_5=3\times10^{-19}$ eV,
$0.00747\,\bar M_{\rm Pl}$ and $0.0450\,M_{\rm Pl}$; for $m_5=10^{-17}$ eV, $0.00311\,\bar M_{\rm Pl}$ and $0.0187\,M_{\rm Pl}$.[[/c]]
[[c:M2-46]]Published lower limits on the mass of such ultralight dark matter are $2\times10^{-20}$ eV (95 per cent, from the absorption
lines of intergalactic hydrogen) and $3\times10^{-19}$ eV (99 per cent confidence, from the sizes and stellar motions of the smallest
galaxies).[[/c]] Above these limits **the axial mode is a viable candidate for dark matter**, with a starting angle of ordinary
size and a cutoff of a few per cent of the Planck mass. [[c:M2-47]]The coupling that breaks ${\rm U}(1)_5$ is then
$G_x=1.1\times10^{-93}$, $9.3\times10^{-91}$ and $6.0\times10^{-87}$ in units of $\mathsf k_{\max}^{-2}$ for the three masses (starting angle one).[[/c]]
One field cannot do both jobs: as dark energy the axial mode needs a mass of a few $H_0$, as dark matter more than
$10^{13}H_0$. The fluctuations of the starting angle from place to place, which observations of the cosmic microwave
background limit, are NOT COMPUTED.

## 8. Every other field of the model

**8.1 The vacuum energy.** [[c:M2-48]]The vacuum energy of the first breaking, measured from zero order parameters, is negative
for every $m_\star$ examined; for the benchmark it is $-2.44\times10^{-4}\,\mathsf k_{\max}^4$.[[/c]] A constant negative energy density would
act as a negative cosmological constant; with the assumption of Section 6.1 it is cancelled. The vacuum energy is
therefore not a candidate for dark energy.

**8.2 The dark spinors as cold dark matter.** A gas of dark spinors with the mean density of the dark matter is
extremely cold. [[c:M2-49]]With four fermion modes (two members, two spin states) of mass $m_\star\mathsf k_{\max}$ and the mean density of the
dark matter today, the Fermi velocity is $2.6\times10^{-7}$ for a mass of $0.3$ keV, $5.2\times10^{-8}$ for $1$ keV, $5.2\times10^{-16}$ for $1$ GeV and
$9.3\times10^{-41}$ for the dark spinor of the Planck cutoff ($3.66\times10^{18}$ GeV); the equation of state, about the square of the
Fermi velocity divided by five, is correspondingly tiny.[[/c]] Criterion (i) is met by a wide margin.

*The Pauli principle.* [[c:M2-50]]A degenerate gas of four fermion modes held together by its own gravity obeys
$M_{\rm ball}R_{\rm ball}^3=C_{\rm LE}/(G_{\rm Newton}^3m^8)$ with $C_{\rm LE}=22.967$ (from the Lane-Emden function of index $3/2$); it fits into a small galaxy
of $10^7$ solar masses within 300 parsec only if $m\ge0.300$ keV.[[/c]] [[c:M2-51]]The published model-independent lower bound for
fermionic dark matter from the observed small galaxies is $0.18$ keV at 68 per cent and $0.13$ keV at 95 per cent confidence.[[/c]]

*Neutrality.* The members $(+)$ and $(-)$ carry the opposite charges $\pm\tfrac12g_V$ of the vector boson, which has zero mass.
[[c:M2-52]]We assume that the universe carries no net charge of ${\rm U}(1)_V$: a homogeneous universe with a net charge of a
gauge field without mass would need an electric field pointing in some direction, so the members $(+)$ and $(-)$ (counted
with their antiparticles) are assumed equal in number.[[/c]] The spin-zero pairs of the superfluid are pairs of one $(+)$ and
one $(-)$, which agrees with this assumption.

*Collisions by the long-range force.* The vector boson gives the dark spinors a force of infinite range, like the
Coulomb force. [[c:M2-53]]A published analysis of dark matter charged under a dark ${\rm U}(1)$ with a gauge boson without mass concludes
that weak-scale charged dark matter can be viable even with an interaction of electromagnetic strength.[[/c]] The rate of such
collisions falls with the third power of the mass at a given mass density, so heavy dark spinors are safe and light ones
need a small $g_V$; the bound on $g_V$ as a function of the mass for this model is NOT COMPUTED.

**8.3 The superfluid at cosmic densities, and the dimers.** The task asks whether the superfluid of spin-zero pairs
can be the dark matter. The superfluid exists where the gas is dense, with a Fermi momentum of the order of the cutoff
(Part III). At the mean density of the dark matter today the Fermi momentum in units of the cutoff is tiny, and
pairing of the kind computed in the gas, whose gap falls exponentially as the density falls, plays no role there.
A dilute gas could still be a superfluid if a member $(+)$ and a member $(-)$ formed bound states, *dimers*, and if the
dimers condensed as bosons. [[c:M2-54]]For the benchmark $m_\star=0.3$ the spin-zero dimer of $(+)(-)$ is bound in the two-body
computation in every set with $g_V\ge0.5$, with binding energies from $6.3\times10^{-6}\,m_\star$ (for $g_V=0.5$) to $4.9\times10^{-2}\,m_\star$
(for $g_V=2$, $g_A=4$); with $g_V=0$ it is bound only for $g_A=4$ in the first form of the axial force, with
$8.3\times10^{-4}\,m_\star$; so for $g_V>0$ the binding comes mostly from the vector boson, a Coulomb-like force.[[/c]] [[c:M2-55]]A gas of
dimers of mass $M$ is degenerate (a Bose-Einstein condensate can form) where the number of dimers in a cube of the
thermal wavelength exceeds one; in a small galaxy of $10^7$ solar masses within 300 parsec (mean density $3.36$ GeV
cm$^{-3}$, velocity $4.0\times10^{-5}$) this requires $M\le563$ eV.[[/c]] So a superfluid of dimers in galaxies would need dark
spinors lighter than about 280 eV, near the Pauli bound of Section 8.2 for unpaired spinors, and whether the dimers
form, whether they reach equilibrium in a galaxy, and how much of the dark matter they would be, are NOT COMPUTED.
**The superfluid is therefore not established as the dark matter of this model**; it is established inside dense
matter (Part III and Section 8.4).

**8.4 Dark balls.** A lump of degenerate dark spinors held together by its own gravity is a static solution of
Einstein's equations, found from the equations of hydrostatic equilibrium of Tolman, Oppenheimer and Volkoff.
[[c:M2-56]]For a free gas of four fermion modes of mass $m$ the balls form a one-parameter family whose largest mass is
$M_{\rm ball}=0.2717\,M_{\rm Pl}^3/m^2$ with the radius $2.374\,M_{\rm Pl}/m^2$; the same equations for two modes give $0.3843\,M_{\rm Pl}^3/m^2$, larger by the
factor $\sqrt2$ that the equations require.[[/c]] The value for two modes is the classic limit of Oppenheimer and Volkoff for a
gas of free neutrons. [[c:M2-57]]With the dark spinor of mass $0.3\,\mathsf k_{\max}$ the largest ball has $4.93$ solar masses for
$\mathsf k_{\max}=1$ GeV, $2.4\times10^{-11}$ solar masses for $4.5\times10^{5}$ GeV and $2.4\times10^{-17}$ solar masses for $4.5\times10^{8}$ GeV; all balls are lighter than
$10^{-11}$ solar masses for a cutoff above $7.0\times10^{5}$ GeV.[[/c]] [[c:M2-58]]Microlensing observations of the Andromeda galaxy constrain
compact objects in the mass range from $10^{-11}$ to $10^{-6}$ solar masses.[[/c]] Dark balls lighter than this range are a
candidate for dark matter of the kind called compact objects, with the conditions that the forces inside a ball (the
vector boson, the zeugon, the four-fermion potential) change the equation of state from that of a free gas, which is
NOT COMPUTED here, and that a process forms the balls, which is NOT COMPUTED. Inside a ball the density is of the order
of the cutoff and the gap is large: the balls are where the superfluid of the project really exists.

**8.5 The zeugon.** By Section 3.5 the zeugon is stable when it is lighter than every odd state of zero dark fermion
number, in particular for [[c:M2-59]]$M_{\mathcal Z}=g_Af<2m_\star$, that is $g_A<9.06$ for the benchmark[[/c]]. A population of zeugons is then a
candidate for cold dark matter. Its amount, fixed by the annihilation of zeugons in the early universe, is NOT COMPUTED.

**8.6 The vector boson: dark radiation.** [[d]]A gas of vector bosons is radiation ($w=\tfrac13$): it is neither dark matter nor
dark energy, but *dark radiation*, limited by the measured amount of radiation.[[/d]] [[c:M2-60]]A gas of vector bosons without mass (two
polarization states) at the temperature $\xi$ times that of the photons adds $\Delta N_{\rm eff}=\tfrac87(\tfrac{11}{4})^{4/3}\xi^4=4.403\,\xi^4$.[[/c]]
[[c:M2-61]]Two standard deviations of the measured $N_{\rm eff}$ allow $\Delta N_{\rm eff}\le0.286$, that is $\xi\le0.505$; if the axial mode is also
present as a thermal gas (one state), $\xi\le0.456$.[[/c]] So **if the dark sector was ever in thermal equilibrium with itself,
it must be colder than about half the photons**; a positive $\Delta N_{\rm eff}$ is a prediction of the model in that case.

**8.7 The other modes.** The amplitude (radial) modes of the condensates of the two members have masses near
$2m_\star$ in theories of this kind and can decay into pairs of dark spinors; their masses and widths are NOT COMPUTED
for this model. The sound mode of the superfluid (the Goldstone mode of ${\rm U}(1)_N$ in the paired gas) exists only inside
the superfluid. Neither is a candidate.

## 9. Three consistent pictures

No single choice of the parameters makes every identification at once. The model allows three pictures, shown
against the cutoff in Figure 5.

**Picture P (cutoff near the Planck mass).** Dark energy: the axial mode, with the costs of Section 6.5. Dark
radiation: the vector boson, colder than about half the photons. Dark matter: the particles of the model are then
extremely heavy (Section 6.3); the dark spinors and the zeugons are stable and perfectly cold, but their amount is not
explained. [[c:M2-62]]For dark matter related to the Planck scale, a published analysis concludes that the most natural mass larger
than one hundredth of the Planck mass is already ruled out by the absence of tensor modes in the cosmic microwave
background.[[/c]] So Picture P has a candidate for dark energy and candidates for dark matter, but **its dark-matter half is
not established.**

**Picture F (cutoff of a few per cent of the Planck mass).** Dark matter: the axial mode, oscillating about the bottom
of its potential (Section 7). Dark energy: not explained by a field of the model; a cosmological constant must be put in.

**Picture L (a low cutoff).** Dark matter: the cold gas of dark spinors (mass above the Pauli bound), the zeugons, or
dark balls. Dark energy: not explained by a field of the model (Figure 4: for such a cutoff the axial mode would need
a starting angle tuned beyond any reason); a cosmological constant must be put in.

![Figure 5. The ranges of the cutoff (benchmark mass) in which each identification is possible: the axial mode as dark energy (F from one twentieth up to the Planck cutoff); the axial mode as fuzzy dark matter with a starting angle 1 (masses from 1e-17 eV down to the bound 2e-20 eV); the cold gas of dark spinors (mass above the bound at 95 per cent confidence); dark balls all lighter than 1e-11 solar masses. The dashed line marks the Planck mass. Made by model2_dark_figures.wls from the outputs of the Rust and Python programs.](figures/m2_dark_map.pdf)

## 10. All identifications in one table

| field of the model | dark matter? | dark energy? | conditions, and what is missing |
|:--|:--|:--|:--|
| vacuum energy of the first breaking | no | no: it is negative | the zero of the energy is assumed, not explained |
| cold gas of dark spinors | a candidate | no: its pressure is positive | mass above the Pauli bound; equal numbers of $(+)$ and $(-)$; the bound on $g_V$ and the amount are NOT COMPUTED |
| superfluid of pairs at cosmic density | not established | no | needs bound dimers lighter than a few hundred eV that condense in galaxies: NOT COMPUTED |
| dark balls (the superfluid in lumps) | a candidate | no | the interacting equation of state and the formation are NOT COMPUTED |
| zeugon | a candidate (stable for $g_A$ below about 9) | no | its amount is NOT COMPUTED |
| vector boson | no: radiation | no: radiation | dark radiation; the dark sector colder than about half the photons |
| axial mode, mass a few times the present Hubble rate | no | **a candidate** | zero of the energy; an extremely small $G_x$; cutoff near the Planck mass; starting angle near the top |
| axial mode, mass above the bounds of Section 7 | **a candidate** | no | starting angle of order one; cutoff a few per cent of the Planck mass; fluctuations NOT COMPUTED |
| amplitude modes | no: unstable | no | masses NOT COMPUTED |
| sound mode of the superfluid | no: only inside the superfluid | no | |

The table summarizes Sections 6 to 8; every entry is a claim of those sections.

## 11. What the model predicts, and how it can fail

1. **Dark energy that thaws.** If the axial mode is the dark energy, $w$ was $-1$ in the past and rises today, with a
   definite relation between $w_0$ and $w_a$ for each $F$ (Figure 3), and $w$ never below $-1$ (Section 6.4).
2. **Dark radiation.** If the dark sector was ever thermal, $\Delta N_{\rm eff}$ is positive (Section 8.6).
3. **Stable zeugons** for $g_A$ below about 9 (Section 8.5).
4. **Dark balls** with a largest mass of about a quarter of $M_{\rm Pl}^3/m^2$ for free dark spinors (Section 8.4).

The model fails as a theory of dark energy if the equation of state of the dark energy is established to have been
below $-1$, or if it is established to be exactly $-1$ at all times (then the axial mode is not needed).

## 12. What is established, and what is not

**Established by the programs of this document** (each statement above that carries checks): the light axial mode,
its potential, kinetic term and mass, derived and checked in three languages; its history as dark energy, in three
languages; its relic density as dark matter (exact formula); the symmetry CX and its consequences for the zeugon (two
languages); the dark radiation of the vector boson; the phase-space bound for dark spinors; the largest mass of dark
balls of free dark spinors (reproducing the classic limit of Oppenheimer and Volkoff).

**Not done (NOT COMPUTED).** The amount of dark matter for every candidate; the bound on $g_V$ from collisions; the
formation and the equilibrium of dimers; the interacting equation of state inside dark balls and their formation; the
binding of a dark spinor to its antiparticle; the masses of the amplitude modes; the fluctuations of the axial angle;
a fit of the axial mode to the data of the surveys; whether gravity respects ${\rm U}(1)_5$.

## 13. How the results were obtained

| item | source |
|:--|:--|
| exact algebra (checks MA1 to MA9, MV1 to MV4, MD1 to MD7) | the Wolfram programs `check_model2_algebra.wls`, `check_model2v2_algebra.wls`, `check_model2v2_dark.wls` |
| algebra in floating point (checks RA1 to RA4) | the Rust program `model2_algebra` |
| the vacuum, the axial mode and its history (checks DK0 to DK6) | the Rust program `model2_dark` |
| the independent check and the numbers in ordinary units (checks Q1 to Q8) | the Python program `model2_dark.py` |
| the third solution of the histories and the figures (checks MF1, MF2) | the Wolfram program `model2_dark_figures.wls` |
| the two-body states (Section 8.3) | the Rust program `model2_bound` (its table of the spin-zero pair of $(+)(-)$, read by the Python program) |

**Corrections made while this work was done** (5 December 2026, before any document used the numbers): the fit of
$w(a)$ in the Rust program first weighted each point with the step in $a$ to the previous point, a rule of the first
order whose error reached a few $10^{-4}$ in $w_a$; the independent Python program found it, and both programs now
use the trapezoidal rule with extrapolation. The dark-ball solver of the Python program first used a step that was
far too coarse for dilute balls and a search that found a secondary maximum; two checks were added (the dilute limit
and the comparison with a scan) and the solver was corrected. Three checks of the Rust program first had criteria set
without the second-order terms of the potential; the terms were derived and the checks now test them. Every such
case is described in the head of the program concerned.

**References** (for credit; the observational values were read from the abstracts on 5 December 2026).
Planck Collaboration, Astron. Astrophys. 641, A6 (2020), arXiv:1807.06209 (abstract). J. J. Bennett and others,
J. Cosmol. Astropart. Phys. 04 (2021) 073, arXiv:2012.02726 (abstract). D. J. Fixsen, Astrophys. J. 707, 916 (2009),
arXiv:0911.1955 (abstract). DES Collaboration, arXiv:2605.27221 (2026) (abstract). J. Alvey and others, Mon. Not. R.
Astron. Soc. 501, 1188 (2021), arXiv:2010.03572 (abstract). K. K. Rogers and H. V. Peiris, Phys. Rev. Lett. 126,
071302 (2021), arXiv:2007.12705 (abstract). N. Dalal and A. Kravtsov, arXiv:2203.05750 (2022) (abstract).
P. Agrawal, F.-Y. Cyr-Racine, L. Randall and J. Scholtz, J. Cosmol. Astropart. Phys. 05 (2017) 022, arXiv:1610.04611
(abstract). M. Garny, M. Sandora and M. S. Sloth, Phys. Rev. Lett. 116, 101302 (2016), arXiv:1511.03278 (abstract).
H. Niikura and others, Nature Astronomy 3, 524 (2019), arXiv:1701.02151 (abstract). Y. Nambu and G. Jona-Lasinio,
Phys. Rev. 122, 345 (1961). J. A. Frieman, C. T. Hill, A. Stebbins and I. Waga, Phys. Rev. Lett. 75, 2077 (1995).
R. C. Tolman, Phys. Rev. 55, 364 (1939). J. R. Oppenheimer and G. M. Volkoff, Phys. Rev. 55, 374 (1939).

## Appendix A. The programs of this document and their outputs

Each program is printed completely, with the record of its last execution on the computer of the project and its
complete output. The numbers at the left of a listing are line numbers.

### A.1 The Rust program `model2_dark`

<!-- GQ:FILE code/rust/model2_dark/src/main.rs -->
File `code/rust/model2_dark/src/main.rs`:

```
lines    649
bytes    38177
sha256   2e12c111b3011e1edd1e03ffcc9412f5418c534316b922af3cf7b27111c86ec7
```

~~~~
//! model2_dark -- PROJECT gq, second model, version 2 of the potential of the dark spinor: the light axial mode,
//! and with it the questions of dark energy and dark matter (task item [6]).  This is the Rust part of the
//! computation; a separate Python program checks it by independent methods and converts to ordinary units.
//!
//! THE MODEL (every symbol used below is defined here).  The dark spinor Psi has eight anticommuting components:
//! two members (+) and (-), each a four-component Dirac field, psi_+ and psi_-.  Its compact gauge group is
//! U(1)_V x U(1)_A with the generators T_V = 1_4 (x) tau_3/2 (vector) and T_A = gammaCh (x) tau_3/2 (axial), where
//! gammaCh = diag(-1,-1,1,1) is the chirality matrix and tau_3 = diag(1,-1) acts on the member index; g_V and g_A
//! are the two gauge couplings.  The bilinears of one member are S_pm = psibar_pm psi_pm and
//! P_pm = psibar_pm i gammaCh psi_pm.  The potential (version 2) is
//!     V2 = -G_1 [ S_+^2 + P_+^2 + S_-^2 + P_-^2 ] - 2 G_x [ S_+ S_- - P_+ P_- ],      0 < G_x << G_1.
//! The term with G_1 is invariant under the axial rotation U(1)_5, psi_pm -> exp(i b gammaCh) psi_pm (both members
//! turned by the same angle b); the term with G_x is not.
//! UNITS: the momentum cutoff k_max = 1.  Every integral over momenta runs over |k| <= 1; masses, energies and
//! momenta are in units of k_max, energy densities in units of k_max^4.
//!
//! PART A.  THE VACUUM AND THE AXIAL MODE.
//! A.1 Mean field.  Constant order parameters give the member (+) and the member (-) masses of the same size m >= 0
//!     with the chiral phases phi_+ and phi_- (the mass term of one member is -m psibar exp(i phi gammaCh) psi).  The
//!     energy density, measured from zero order parameters, is
//!         E(m, Phi) = m^2 (G_1 - G_x cos Phi) / (2 (G_1^2 - G_x^2))  -  Sea(m),        Phi = phi_+ + phi_-,
//!         Sea(m) = 4 Int d^3k/(2 pi)^3 [ sqrt(k^2 + m^2) - k ] = (2/pi^2) Int_0^1 k^2 [ sqrt(k^2 + m^2) - k ] dk
//!                = (2/pi^2) { [ (2 + m^2) sqrt(1 + m^2) - m^4 asinh(1/m) ] / 8 - 1/4 }.
//!     The first term is (1/2) Y.K^-1.Y, where K is the 4 x 4 matrix of the potential in the bilinears
//!     X = (S_+, P_+, S_-, P_-), V2 = -(1/2) X.K.X, and Y = -m (cos phi_+, sin phi_+, cos phi_-, sin phi_-) are the
//!     mass fields of the Hubbard-Stratonovich transformation (exact algebra: check MD1 of the Wolfram program
//!     check_model2v2_dark.wls).  The second term is the Dirac sea of the two members (two spin states each, the
//!     energy -sqrt(k^2 + m^2) per filled state), measured from m = 0.  A rotation of the gauge group U(1)_A shifts
//!     phi_+ and phi_- by opposite angles and leaves Phi alone; a rotation of U(1)_5 by the angle b shifts both by
//!     2b, and Phi by 4b.
//!     At G_x = 0 the energy does not depend on Phi; its minimum m_star solves the gap equation
//!         1 = 4 G_1 I(m),        I(m) = (1/(4 pi^2)) [ sqrt(1 + m^2) - m^2 asinh(1/m) ],
//!     so G_1 = 1/(4 I(m_star)); the program takes m_star as the parameter of the model.
//! A.2 The potential of the axial mode.  At fixed m the energy depends on Phi exactly through
//!     -(G_x m^2 / (2 (G_1^2 - G_x^2))) cos Phi.  The minimum over m at fixed Phi solves
//!         4 I(m) = (G_1 - G_x cos Phi) / (G_1^2 - G_x^2),
//!     and relaxing m changes the dependence on Phi only at the second order in G_x:
//!         V(Phi) = E_min(Phi) - E_min(0) = V_0 (1 - cos Phi) + O(G_x^2),      V_0 = G_x m_star^2 / (2 G_1^2).
//!     (Derivation: with u = (G_1 - G_x cos Phi)/(G_1^2 - G_x^2), E_min depends on Phi only through u, and
//!     dE_min/du = m^2/2 at the minimum; to first order in G_x, u = (1 - (G_x/G_1) cos Phi)/G_1.)
//!     The second order follows from d^2E_min/du^2 = m dm/du and dm/du = 1/(4 I'(m)) = -1/(4 m J(m)) (because
//!     I'(m) = -m J(m), J defined in A.3), with eps = G_x/G_1:
//!         V(Phi) - V_0 (1 - cos Phi) = + eps^2 sin^2(Phi) / (8 G_1^2 J(m_star)) + O(eps^3),
//!     so the largest deviation, at Phi = pi/2, divided by the height 2 V_0 of the potential is
//!         eps I(m_star) / (2 f^2)   (f^2 = m_star^2 J(m_star), A.3),
//!     and the curvature at Phi = 0 is V''(0) = V_0 (1 + 2 eps I(m_star)/f^2) + O(eps^2).
//! A.3 The kinetic term.  A phase that changes in time, phi(t), is removed from the mass term by the substitution
//!     psi = exp(-i phi gammaCh/2) chi; the kinetic term psibar i gamma^mu d_mu psi then contains
//!     (1/2)(dphi/dt) chi^dagger gammaCh chi, that is, a chiral chemical potential mu_5 = (dphi/dt)/2.  The one-particle
//!     energies of one member at the chiral chemical potential mu_5 are +-sqrt(m^2 + (|k| + mu_5)^2) and
//!     +-sqrt(m^2 + (|k| - mu_5)^2), one pair for each helicity (exact algebra: check MD2), so the energy density of
//!     its Dirac sea is
//!         Omega(mu_5) = -(1/(2 pi^2)) Int_0^1 k^2 [ sqrt(m^2 + (k + mu_5)^2) + sqrt(m^2 + (k - mu_5)^2) ] dk,
//!     and the Lagrangian of the slowly turning phase is -Omega(mu_5) = const + (1/2) chi_5 mu_5^2 + ..., with
//!         chi_5 = -d^2 Omega/d mu_5^2 at mu_5 = 0 = (m^2/pi^2) [ asinh(1/m) - 1/sqrt(1 + m^2) ] = 2 f^2,
//!         f^2 = m^2 J(m),        J(m) = (1/(2 pi^2)) [ asinh(1/m) - 1/sqrt(1 + m^2) ]          (exact: check MD3).
//!     For one member this is (chi_5/8)(dphi/dt)^2 = (f^2/4)(dphi/dt)^2.  For the two members
//!         L = (f^2/4) [ (dphi_+/dt)^2 + (dphi_-/dt)^2 ] - V(Phi) = (f^2/8) [ (dPhi/dt)^2 + (dPhi'/dt)^2 ] - V(Phi),
//!     with Phi' = phi_+ - phi_-.  The direction Phi' is the one that U(1)_A shifts: the zeugon (the gauge boson of
//!     U(1)_A) absorbs it and acquires the mass M_A = g_A f.  The direction Phi is the axial mode, with
//!         L = (1/2) F_Phi^2 (dPhi/dt)^2 - V(Phi),     decay constant F_Phi = f/2,
//!         mass m_5:  m_5^2 = V''(0) / F_Phi^2 = 4 V_0 / f^2 = 2 G_x m_star^2 / (G_1^2 f^2).
//!     (By Lorentz invariance the same coefficient multiplies the square of the gradient; only the time derivative
//!     enters the homogeneous universe of Part B.)
//! CHECKS OF PART A (printed; "verified" or "FAILS")
//!   DK0  at G_x = 0 and for each m_star of the list: the derivative dE/dm(m_star, 0) (central differences with the
//!        steps 1e-4 m_star and 2e-4 m_star, Richardson's extrapolation), divided by m_star/G_1 (the size of each of
//!        its two terms), is below 1e-9: the gap equation is the condition for the minimum; the minimum found by a
//!        golden-section search lies at m_star within 1e-6 (relative); the vacuum energy E(m_star, 0) is negative.
//!   DK1  V(Phi) from the minimization over m at fixed Phi (13 angles in [0, pi]) against V_0 (1 - cos Phi), for
//!        G_x/G_1 = 1e-2, 1e-3, 1e-4: the deviation falls by the factor 10 (within 0.01) from 1e-2 to 1e-3, and at
//!        1e-4 the largest deviation divided by 2 V_0 equals the second-order term eps I(m_star)/(2 f^2) of A.2
//!        within 1 per cent.
//!   DK2  chi_5 from the second difference of Omega(mu_5), computed with the full one-particle energies by
//!        composite Gauss-Legendre quadrature (steps 2e-3 and 4e-3, Richardson's extrapolation), against
//!        2 m^2 J(m): relative deviation below 1e-7.
//!   DK3  m_5^2 from the curvature of the computed V(Phi) at Phi = 0, divided by F_Phi^2 = chi_5/8 (chi_5 of DK2),
//!        against 2 G_x m_star^2/(G_1^2 f^2): the relative deviation falls by the factor 10 (within 0.01) from
//!        G_x/G_1 = 1e-2 to 1e-3, and at 1e-4 it equals the second-order term 2 eps I(m_star)/f^2 of A.2 within
//!        1 per cent.
//!   THE FIRST RUN (5 December 2026, not committed) asked for less: DK0 that the golden-section minimum lie within
//!   1e-7 of m_star (it was 2.6e-7 away for m_star = 0.1: a minimum located by comparing values of the function
//!   cannot be found more precisely than about the square root of their relative rounding error, 1e-8 here), and
//!   DK1 and DK3 that the deviations at G_x/G_1 = 1e-4 be below 1e-3 (they were 1.2171e-3 and 4.8668e-3 for
//!   m_star = 0.1, both falling by the factor 10 per factor 10 in G_x/G_1).  Those limits had been set without the
//!   second-order terms; derived afterwards (A.2), the terms are 1.2168e-3 and 4.8673e-3 for m_star = 0.1, equal to
//!   the found deviations within 3e-4.  The checks now test the stationarity at m_star directly and the
//!   deviations against the derived second-order terms, which is stronger than the first form.
//!
//! PART B.  THE AXIAL MODE IN THE EXPANDING UNIVERSE (dark energy).
//!     The angle measured from the top of the potential is theta = Phi - pi, so that V = V_0 (1 + cos theta).  The
//!     energy density of the true vacuum (Phi = 0) is set to zero: the constant of the potential (the cosmological
//!     constant) is chosen to cancel the negative vacuum energy of the first breaking.  This is an assumption, not
//!     a result of the model.
//!     Variables: l = ln a (a the scale factor, a = 1 today); theta(l); Mbar the reduced Planck mass
//!     (Mbar^2 = 1/(8 pi G_Newton); the Planck mass is M_Pl = sqrt(8 pi) Mbar); F = F_Phi/Mbar; y = F dtheta/dl;
//!     h = H/H_0 (H the Hubble rate, H_0 its present value); energy densities in units of the present critical
//!     density rho_crit = 3 H_0^2 Mbar^2: matter Omega_mat exp(-3 l), the field's potential v = (v0/2)(1 + cos theta)
//!     with v0 = 2 V_0/rho_crit.  Radiation is left out (it is 3 per cent of the matter at the start, z = 99).
//!         h^2 = (Omega_mat exp(-3 l) + v)/(1 - y^2/6)                          (Friedmann's equation)
//!         dtheta/dl = y/F
//!         dy/dl = -(3 + dlnh/dl) y + (3 v0/(2 F)) sin(theta)/h^2             (the field equation)
//!         dlnh/dl = -(1/2)(3 Omega_mat exp(-3 l)/h^2 + y^2)
//!     (From the field equation d^2Phi/dt^2 + 3 H dPhi/dt + V'(Phi)/F_Phi^2 = 0 and 3 Mbar^2 H^2 = rho_mat +
//!     (1/2) F_Phi^2 (dPhi/dt)^2 + V, with d/dt = H d/dl.)  Equation of state of the field:
//!         w = (h^2 y^2/6 - v)/(h^2 y^2/6 + v);     mass of the mode in units of H_0:  m_5/H_0 = sqrt(3 v0/2)/F.
//!     Start at the redshift 99 with theta = delta (the displacement from the top) and the slowly rolling solution of
//!     the matter era, y = (v0/(3 F)) sin(delta)/h^2.  The height v0 is adjusted so that h = 1 today (the field is
//!     then the fraction 1 - Omega_mat of the present density); delta is adjusted so that w today has a chosen value.
//!     Only fields on their first way down are accepted (0 < theta < pi today).
//!     NUMERICAL METHOD: the second-order backward differentiation formula (BDF2; the first step by the trapezoidal
//!     rule), each step solved by Newton's method, with N and 2N steps and Richardson's extrapolation (the error of
//!     BDF2 is proportional to 1/N^2).  No Runge-Kutta method is used.  w(a) is fitted by w_0 + w_a (1 - a), least
//!     squares on 0.4 <= a <= 1 with equal weight per interval of a: the integrals Int w da and Int (1 - a) w da by the
//!     trapezoidal rule in a over the points of the trajectory (the end point a = 0.4 by linear interpolation), the
//!     integrals Int da = 0.6, Int (1-a) da = 0.18, Int (1-a)^2 da = 0.072 exactly; the fit is extrapolated from the
//!     trajectories of N and 2N steps.  CORRECTION (5 December 2026, before any document used the numbers): the first
//!     version weighted each point with the step in a to the previous point and fitted one trajectory without
//!     extrapolation, a rule of the first order whose error reached a few 1e-4 in the fitted w_a; it was found when the
//!     independent Python program extrapolated its own fits and disagreed with this program by 3.7e-4.
//!     Translation to the model: the cutoff is k_max = F Mbar/(f/2), so k_max/M_Pl = F/((f/2) sqrt(8 pi)); the
//!     coupling is G_x = 2 G_1^2 V_0/m_star^2 with V_0/k_max^4 = (3 v0/2)(H_0/Mbar)^2 ((f/2)/F)^4.  This program
//!     prints the dimensionless G_x/(H_0/Mbar)^2; the Python program multiplies by (H_0/Mbar)^2.
//! CHECKS OF PART B
//!   DK4  a field at rest at the top (delta = 0) is a cosmological constant: v0 = 1 - Omega_mat to 1e-9.
//!   DK5  convergence: the differences of theta today for N, 2N, 4N steps have the ratio 4 (within 0.2).
//!   DK6  every accepted solution has h = 1 today (1e-8), w today equal to its target (1e-8), 0 < theta < pi today.
//!
//! BUILD AND RUN (from code/rust/model2_dark):   cargo build --release && ./target/release/model2_dark
//! (about 30 seconds).  OUTPUT (folder reports/model2v2): dark_rust.tsv (every printed quantity and the checks),
//! dark_mstar_rust.tsv (Part A for each m_star), dark_vphi_rust.tsv (V(Phi), computed and formula),
//! dark_quintessence_rust.tsv (the table of Part B), dark_wz_rust.tsv (w(z) for the figure).
//! PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence model) for Patrick Lee Nash,
//! Ph.D., 5 December 2026; standard library only.

use std::f64::consts::PI;
use std::fmt::Write as _;

const OMEGA_MAT: f64 = 0.315; // present matter fraction (Planck 2018, the value used throughout the project)
const Z_START: f64 = 99.0;
const MSTARS: [f64; 4] = [0.1, 0.2, 0.3, 0.5];
const MSTAR_BENCH: f64 = 0.3; // the benchmark of the second model

// ----------------------------------------------------------------------------
// Part A
// ----------------------------------------------------------------------------
fn i_closed(m: f64) -> f64 {
    ((1.0 + m * m).sqrt() - m * m * (1.0 / m).asinh()) / (4.0 * PI * PI)
}
fn j_closed(m: f64) -> f64 {
    ((1.0 / m).asinh() - 1.0 / (1.0 + m * m).sqrt()) / (2.0 * PI * PI)
}
/// Sea(m) = (2/pi^2) Int_0^1 k^2 (sqrt(k^2+m^2) - k) dk in closed form
fn sea(m: f64) -> f64 {
    if m == 0.0 {
        return 0.0;
    }
    let m2 = m * m;
    (2.0 / (PI * PI)) * (((2.0 + m2) * (1.0 + m2).sqrt() - m2 * m2 * (1.0 / m).asinh()) / 8.0 - 0.25)
}
/// E(m, Phi) of A.1
fn energy(m: f64, phi: f64, g1: f64, gx: f64) -> f64 {
    m * m * (g1 - gx * phi.cos()) / (2.0 * (g1 * g1 - gx * gx)) - sea(m)
}
/// the mass at the minimum over m at fixed Phi: 4 I(m) = u (I decreases with m); bisection to the last bit
fn mass_at(phi: f64, g1: f64, gx: f64) -> f64 {
    let u = (g1 - gx * phi.cos()) / (g1 * g1 - gx * gx);
    let (mut lo, mut hi) = (1e-9_f64, 1.0_f64);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if 4.0 * i_closed(mid) > u {
            lo = mid;
        } else {
            hi = mid;
        }
        if hi - lo <= 1e-16 * hi {
            break;
        }
    }
    0.5 * (lo + hi)
}
fn emin_at(phi: f64, g1: f64, gx: f64) -> f64 {
    energy(mass_at(phi, g1, gx), phi, g1, gx)
}
fn golden_min<F: Fn(f64) -> f64>(f: F, mut a: f64, mut b: f64) -> f64 {
    let r = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..200 {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - r * (b - a);
            fc = f(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + r * (b - a);
            fd = f(d);
        }
    }
    0.5 * (a + b)
}
/// Gauss-Legendre nodes and weights on [-1, 1] (Newton's method on the Legendre polynomial)
fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut x = vec![0.0; n];
    let mut w = vec![0.0; n];
    for i in 0..n {
        let mut z = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, z);
            for k in 2..=n {
                let p2 = ((2 * k - 1) as f64 * z * p1 - (k - 1) as f64 * p0) / k as f64;
                p0 = p1;
                p1 = p2;
            }
            let dp = n as f64 * (z * p1 - p0) / (z * z - 1.0);
            let dz = p1 / dp;
            z -= dz;
            if dz.abs() < 1e-16 {
                let (mut q0, mut q1) = (1.0, z);
                for k in 2..=n {
                    let q2 = ((2 * k - 1) as f64 * z * q1 - (k - 1) as f64 * q0) / k as f64;
                    q0 = q1;
                    q1 = q2;
                }
                let dq = n as f64 * (z * q1 - q0) / (z * z - 1.0);
                x[i] = z;
                w[i] = 2.0 / ((1.0 - z * z) * dq * dq);
                break;
            }
        }
    }
    (x, w)
}
/// Omega(mu_5) of one member, A.3, by composite Gauss-Legendre quadrature (200 panels of 20 points on [0, 1])
fn omega5(m: f64, mu: f64, gx: &[f64], gw: &[f64]) -> f64 {
    let panels = 200;
    let h = 1.0 / panels as f64;
    let mut s = 0.0;
    for p in 0..panels {
        let a = p as f64 * h;
        for (x, w) in gx.iter().zip(gw.iter()) {
            let k = a + 0.5 * h * (x + 1.0);
            let ep = (m * m + (k + mu) * (k + mu)).sqrt();
            let em = (m * m + (k - mu) * (k - mu)).sqrt();
            s += 0.5 * h * w * k * k * (ep + em);
        }
    }
    -s / (2.0 * PI * PI)
}
fn chi5_numeric(m: f64, gx: &[f64], gw: &[f64]) -> f64 {
    let o0 = omega5(m, 0.0, gx, gw);
    let d = |h: f64| 2.0 * (o0 - omega5(m, h, gx, gw)) / (h * h);
    let h = 2e-3;
    (4.0 * d(h) - d(2.0 * h)) / 3.0
}

// ----------------------------------------------------------------------------
// Part B
// ----------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct Model {
    f: f64,  // F = F_Phi / Mbar
    v0: f64, // height parameter: V_0 = (v0/2) rho_crit
}
fn hubble2(md: &Model, l: f64, theta: f64, y: f64) -> f64 {
    (OMEGA_MAT * (-3.0 * l).exp() + 0.5 * md.v0 * (1.0 + theta.cos())) / (1.0 - y * y / 6.0)
}
/// derivatives of (theta, y) with respect to l = ln a
fn rhs(md: &Model, l: f64, theta: f64, y: f64) -> (f64, f64) {
    let h2 = hubble2(md, l, theta, y);
    let dlnh = -0.5 * (3.0 * OMEGA_MAT * (-3.0 * l).exp() / h2 + y * y);
    (y / md.f, -(3.0 + dlnh) * y + 1.5 * md.v0 / md.f * theta.sin() / h2)
}
/// one implicit step: solve (x, y) = base + beta_h * rhs(l_new, x, y) by Newton's method (numerical Jacobian)
fn implicit_step(md: &Model, l_new: f64, base: (f64, f64), beta_h: f64, guess: (f64, f64)) -> (f64, f64) {
    let (mut x, mut y) = guess;
    for _ in 0..60 {
        let res = |x: f64, y: f64| {
            let (fx, fy) = rhs(md, l_new, x, y);
            (x - base.0 - beta_h * fx, y - base.1 - beta_h * fy)
        };
        let (r0, r1) = res(x, y);
        let (hx, hy) = (1e-7 * (x.abs() + 1e-9), 1e-7 * (y.abs() + 1e-9));
        let (ax, ay) = res(x + hx, y);
        let (bx, by) = res(x, y + hy);
        let (j00, j10, j01, j11) = ((ax - r0) / hx, (ay - r1) / hx, (bx - r0) / hy, (by - r1) / hy);
        let det = j00 * j11 - j01 * j10;
        let (dx, dy) = ((r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det);
        x -= dx;
        y -= dy;
        if dx.abs() <= 1e-14 * (x.abs() + 1e-14) && dy.abs() <= 1e-14 * (y.abs() + 1e-14) {
            break;
        }
    }
    (x, y)
}
/// integrate from the redshift Z_START to today with n steps; returns the list of (l, theta, y)
fn evolve(md: &Model, delta: f64, n: usize) -> Vec<(f64, f64, f64)> {
    let l0 = -(1.0 + Z_START).ln();
    let h = -l0 / n as f64;
    let h2i = OMEGA_MAT * (-3.0 * l0).exp();
    let mut prev = (delta, md.v0 / (3.0 * md.f) * delta.sin() / h2i);
    let mut out = Vec::with_capacity(n + 1);
    out.push((l0, prev.0, prev.1));
    let (f0x, f0y) = rhs(md, l0, prev.0, prev.1);
    // first step: trapezoidal rule
    let base = (prev.0 + 0.5 * h * f0x, prev.1 + 0.5 * h * f0y);
    let mut cur = implicit_step(md, l0 + h, base, 0.5 * h, (prev.0 + h * f0x, prev.1 + h * f0y));
    out.push((l0 + h, cur.0, cur.1));
    for i in 2..=n {
        // BDF2: x_{i} = (4 x_{i-1} - x_{i-2})/3 + (2h/3) f(x_i)
        let base = ((4.0 * cur.0 - prev.0) / 3.0, (4.0 * cur.1 - prev.1) / 3.0);
        let new = implicit_step(md, l0 + i as f64 * h, base, 2.0 * h / 3.0, (2.0 * cur.0 - prev.0, 2.0 * cur.1 - prev.1));
        prev = cur;
        cur = new;
        out.push((l0 + i as f64 * h, cur.0, cur.1));
    }
    out
}
fn w_of(md: &Model, l: f64, theta: f64, y: f64) -> f64 {
    let h2 = hubble2(md, l, theta, y);
    let (kin, pot) = (h2 * y * y / 6.0, 0.5 * md.v0 * (1.0 + theta.cos()));
    (kin - pot) / (kin + pot)
}
/// h^2 today minus 1 (extrapolated from n and 2n steps)
fn closure(f: f64, delta: f64, v0: f64, n: usize) -> f64 {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    (4.0 * hb - ha) / 3.0 - 1.0
}
/// the height v0 for which h = 1 today (bisection); None if no sign change is found
fn solve_v0(f: f64, delta: f64, n: usize) -> Option<f64> {
    let (mut lo, mut hi) = (0.2, 0.685);
    // for a field still at the top, v0 = 1 - Omega_mat = 0.685 closes the universe; a field that has rolled needs more
    let mut glo = closure(f, delta, lo, n);
    let mut ghi = closure(f, delta, hi, n);
    let mut tries = 0;
    while ghi < 0.0 && tries < 40 {
        lo = hi;
        glo = ghi;
        hi *= 1.15;
        ghi = closure(f, delta, hi, n);
        tries += 1;
    }
    if glo > 0.0 || ghi < 0.0 {
        return None;
    }
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if closure(f, delta, mid, n) > 0.0 {
            hi = mid
        } else {
            lo = mid
        }
    }
    Some(0.5 * (lo + hi))
}
/// the least-squares fit w(a) = c0 + c1 (1 - a) on 0.4 <= a <= 1 (equal weight per interval of a) for one trajectory:
/// trapezoidal rule in a, the end point a = 0.4 by linear interpolation, the moments of (1 - a) exact
fn fit_w(md: &Model, tr: &[(f64, f64, f64)]) -> (f64, f64) {
    let pts: Vec<(f64, f64)> = tr.iter().map(|&(l, th, y)| (l.exp(), w_of(md, l, th, y))).collect();
    let (mut sw, mut sxw) = (0.0, 0.0);
    for k in 1..pts.len() {
        let (a0, w0) = pts[k - 1];
        let (a1, w1) = pts[k];
        if a1 <= 0.4 {
            continue;
        }
        let (aa, wa) = if a0 < 0.4 { (0.4, w0 + (0.4 - a0) / (a1 - a0) * (w1 - w0)) } else { (a0, w0) };
        let da = a1 - aa;
        sw += 0.5 * da * (wa + w1);
        sxw += 0.5 * da * ((1.0 - aa) * wa + (1.0 - a1) * w1);
    }
    let (s1, sx, sxx) = (0.6, 0.18, 0.072);
    let det = s1 * sxx - sx * sx;
    let c1 = (s1 * sxw - sx * sw) / det;
    let c0 = (sw - c1 * sx) / s1;
    (c0, c1)
}
/// present w, the fit (w0_fit, wa_fit) extrapolated from n and 2n steps, and the present angle (2n steps)
fn observables(md: &Model, delta: f64, n: usize) -> (f64, f64, f64, f64) {
    let ta = evolve(md, delta, n);
    let tb = evolve(md, delta, 2 * n);
    let last = *tb.last().unwrap();
    let w0 = w_of(md, 0.0, last.1, last.2);
    let (a0, a1) = fit_w(md, &ta);
    let (b0, b1) = fit_w(md, &tb);
    (w0, (4.0 * b0 - a0) / 3.0, (4.0 * b1 - a1) / 3.0, last.1)
}
/// (w today, h^2 today) extrapolated from n and 2n steps
fn today(f: f64, delta: f64, v0: f64, n: usize) -> (f64, f64) {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (wa, wb) = (w_of(&md, 0.0, a.1, a.2), w_of(&md, 0.0, b.1, b.2));
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    ((4.0 * wb - wa) / 3.0, (4.0 * hb - ha) / 3.0)
}
/// Newton's method in (ln delta, v0) for the two conditions w today = target and h = 1 today
fn polish(f: f64, target: f64, delta: f64, v0: f64, n: usize) -> (f64, f64) {
    let (mut ld, mut v) = (delta.ln(), v0);
    for _ in 0..12 {
        let g = |ld: f64, v: f64| {
            let (w, h2) = today(f, ld.exp(), v, n);
            (w - target, h2 - 1.0)
        };
        let (g0, g1) = g(ld, v);
        let (e1, e2) = (1e-5, 1e-6);
        let (a0, a1) = g(ld + e1, v);
        let (b0, b1) = g(ld, v + e2);
        let (j00, j10, j01, j11) = ((a0 - g0) / e1, (a1 - g1) / e1, (b0 - g0) / e2, (b1 - g1) / e2);
        let det = j00 * j11 - j01 * j10;
        let (d0, d1) = ((g0 * j11 - g1 * j01) / det, (j00 * g1 - j10 * g0) / det);
        ld -= d0;
        v -= d1;
        if d0.abs() < 1e-11 && d1.abs() < 1e-11 {
            break;
        }
    }
    (ld.exp(), v)
}

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/model2v2/");
    let mut all_ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        println!("{:<112}{:>18.10e}", name, v);
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };
    let verdict = |id: &str, ok: bool, what: String, res: &mut String, all: &mut bool| {
        let v = if ok { "verified" } else { "FAILS" };
        println!("check {} {} -- {}", id, v, what);
        let _ = writeln!(res, "check {}\t{} -- {}", id, v, what);
        *all &= ok;
    };
    let (gx, gw) = gauss_legendre(20);

    // ---------------- Part A ----------------
    let mut mtab = String::from("m_star\tG_1\tf\tF_Phi=f/2\tchi5_numeric\tchi5_formula=2f^2\tE_vac(m_star)\tM_A/g_A=f\t2m_star/f\tk_max/M_Pl per unit F\tm5^2/G_x formula=2m^2/(G1^2 f^2)\n");
    let mut dk0 = true;
    let mut dk2: f64 = 0.0;
    let mut dk1_small: f64 = 0.0;
    let mut dk1_ratio_ok = true;
    let mut dk3_small: f64 = 0.0;
    let mut dk3_ratio_ok = true;
    let mut vcurve = String::from("m_star\tG_x/G_1\tPhi\tV_computed\tV_formula=V_0(1-cos Phi)\n");
    for &ms in MSTARS.iter() {
        let g1 = 1.0 / (4.0 * i_closed(ms));
        let f2 = ms * ms * j_closed(ms);
        let f = f2.sqrt();
        // DK0
        let mnum = golden_min(|m| energy(m, 0.0, g1, 0.0), 1e-4, 0.99);
        let evac = energy(ms, 0.0, g1, 0.0);
        let de = |h: f64| (energy(ms + h, 0.0, g1, 0.0) - energy(ms - h, 0.0, g1, 0.0)) / (2.0 * h);
        let dedm = (4.0 * de(1e-4 * ms) - de(2e-4 * ms)) / 3.0;
        let stat = dedm.abs() / (ms / g1);
        dk0 &= stat < 1e-9 && (mnum - ms).abs() < 1e-6 * ms && evac < 0.0;
        show(&format!("A m_star = {ms}: |dE/dm(m_star, 0)| / (m_star/G_1) (zero at the minimum)"), stat, &mut res);
        show(&format!("A m_star = {ms}: G_1 = 1/(4 I(m_star))"), g1, &mut res);
        show(&format!("A m_star = {ms}: minimum of E(m, 0) found by golden-section search (expected m_star)"), mnum, &mut res);
        show(&format!("A m_star = {ms}: vacuum energy E(m_star, 0), measured from zero order parameters"), evac, &mut res);
        // DK2
        let chi = chi5_numeric(ms, &gx, &gw);
        let dev2 = (chi - 2.0 * f2).abs() / (2.0 * f2);
        dk2 = dk2.max(dev2);
        show(&format!("A m_star = {ms}: chi_5 from the second difference of Omega(mu_5)"), chi, &mut res);
        show(&format!("A m_star = {ms}: chi_5 formula 2 f^2 = 2 m^2 J(m)"), 2.0 * f2, &mut res);
        show(&format!("A m_star = {ms}: f = m_star sqrt(J(m_star)) (the zeugon mass is M_A = g_A f)"), f, &mut res);
        show(&format!("A m_star = {ms}: decay constant of the axial mode F_Phi = f/2"), 0.5 * f, &mut res);
        show(&format!("A m_star = {ms}: largest g_A with M_A < 2 m_star, 2 m_star/f"), 2.0 * ms / f, &mut res);
        show(&format!("A m_star = {ms}: k_max/M_Pl per unit of F = F_Phi/Mbar, 1/((f/2) sqrt(8 pi))"), 1.0 / (0.5 * f * (8.0 * PI).sqrt()), &mut res);
        // DK1 and DK3
        let fphi2 = chi / 8.0; // F_Phi^2 from the numerical chi_5
        let mut devs = Vec::new();
        let mut m5devs = Vec::new();
        for &eps in [1e-2, 1e-3, 1e-4].iter() {
            let gxx = eps * g1;
            let v0 = gxx * ms * ms / (2.0 * g1 * g1);
            let e0 = emin_at(0.0, g1, gxx);
            let mut dev: f64 = 0.0;
            for i in 0..=12 {
                let phi = i as f64 * PI / 12.0;
                let v = emin_at(phi, g1, gxx) - e0;
                let form = v0 * (1.0 - phi.cos());
                dev = dev.max((v - form).abs() / (2.0 * v0));
                let _ = writeln!(vcurve, "{}\t{}\t{:.6}\t{:.12e}\t{:.12e}", ms, eps, phi, v, form);
            }
            devs.push(dev);
            // curvature at Phi = 0: second differences with the steps 0.01 and 0.02, Richardson
            let d2 = |h: f64| 2.0 * (emin_at(h, g1, gxx) - e0) / (h * h);
            let curv = (4.0 * d2(0.01) - d2(0.02)) / 3.0;
            let m5sq = curv / fphi2;
            let m5form = 2.0 * gxx * ms * ms / (g1 * g1 * f2);
            let dev3 = (m5sq - m5form).abs() / m5form;
            m5devs.push(dev3);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: V_0 = G_x m_star^2/(2 G_1^2)"), v0, &mut res);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles"), dev, &mut res);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8"), m5sq, &mut res);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)"), m5form, &mut res);
            show(&format!("A m_star = {ms}, G_x/G_1 = {eps}: relative deviation of m_5^2"), dev3, &mut res);
        }
        // the second-order terms of A.2 at G_x/G_1 = 1e-4
        let pred1 = 1e-4 * i_closed(ms) / (2.0 * f2);
        let pred3 = 2e-4 * i_closed(ms) / f2;
        show(&format!("A m_star = {ms}: second-order term eps I(m_star)/(2 f^2) at eps = 1e-4"), pred1, &mut res);
        show(&format!("A m_star = {ms}: second-order term 2 eps I(m_star)/f^2 at eps = 1e-4"), pred3, &mut res);
        dk1_small = dk1_small.max((devs[2] / pred1 - 1.0).abs());
        let r1 = devs[1] / devs[0];
        dk1_ratio_ok &= (r1 - 0.1).abs() < 0.01;
        dk3_small = dk3_small.max((m5devs[2] / pred3 - 1.0).abs());
        let r3 = m5devs[1] / m5devs[0];
        dk3_ratio_ok &= (r3 - 0.1).abs() < 0.01;
        show(&format!("A m_star = {ms}: ratio of the deviations of V(Phi) for G_x/G_1 = 1e-3 and 1e-2 (0.1 for a first-order correction)"), r1, &mut res);
        show(&format!("A m_star = {ms}: ratio of the deviations of m_5^2 for G_x/G_1 = 1e-3 and 1e-2"), r3, &mut res);
        let _ = writeln!(
            mtab,
            "{}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}",
            ms, g1, f, 0.5 * f, chi, 2.0 * f2, evac, f, 2.0 * ms / f, 1.0 / (0.5 * f * (8.0 * PI).sqrt()), 2.0 * ms * ms / (g1 * g1 * f2)
        );
    }
    verdict("DK0", dk0, "for m_star = 0.1, 0.2, 0.3, 0.5: dE/dm(m_star, 0) = 0 (1e-9 of m_star/G_1); golden-section minimum at m_star (1e-6); E(m_star, 0) < 0".into(), &mut res, &mut all_ok);
    verdict("DK1", dk1_small < 1e-2 && dk1_ratio_ok, format!("V(Phi) = V_0 (1 - cos Phi) + second-order term: deviation 1e-3/1e-2 ratio 0.1 within 0.01 for all m_star: {}; at G_x/G_1 = 1e-4 the deviation equals eps I/(2 f^2) within {:.3e} (relative, largest over m_star)", dk1_ratio_ok, dk1_small), &mut res, &mut all_ok);
    verdict("DK2", dk2 < 1e-7, format!("chi_5 from the full one-particle energies against 2 m^2 J(m): largest relative deviation {:.3e}", dk2), &mut res, &mut all_ok);
    verdict("DK3", dk3_small < 1e-2 && dk3_ratio_ok, format!("m_5^2 from the curvature against 2 G_x m^2/(G_1^2 f^2): deviation ratio 1e-3/1e-2 equal to 0.1 within 0.01: {}; at G_x/G_1 = 1e-4 the deviation equals 2 eps I/f^2 within {:.3e} (relative, largest over m_star)", dk3_ratio_ok, dk3_small), &mut res, &mut all_ok);
    std::fs::write(format!("{dir}dark_mstar_rust.tsv"), mtab).expect("write");
    std::fs::write(format!("{dir}dark_vphi_rust.tsv"), vcurve).expect("write");

    // ---------------- Part B ----------------
    let ms = MSTAR_BENCH;
    let g1 = 1.0 / (4.0 * i_closed(ms));
    let f = (ms * ms * j_closed(ms)).sqrt();
    let fphi = 0.5 * f;
    let f_planck = fphi * (8.0 * PI).sqrt(); // the F for which k_max = M_Pl
    show("B benchmark m_star = 0.3: F at which the cutoff equals the Planck mass, (f/2) sqrt(8 pi)", f_planck, &mut res);
    let n = 4000;
    {
        let v0 = solve_v0(0.34, 0.0, n).unwrap();
        show("B check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)", v0, &mut res);
        verdict("DK4", (v0 - (1.0 - OMEGA_MAT)).abs() < 1e-9, format!("a field at rest at the top is a cosmological constant: v0 = {:.12} (expected 0.685)", v0), &mut res, &mut all_ok);
    }
    {
        let md = Model { f: 0.34, v0: 0.8 };
        let a = *evolve(&md, 0.2, n).last().unwrap();
        let b = *evolve(&md, 0.2, 2 * n).last().unwrap();
        let c = *evolve(&md, 0.2, 4 * n).last().unwrap();
        let ratio = (a.1 - b.1) / (b.1 - c.1);
        show("B check: ratio of successive differences of theta today for N, 2N, 4N steps (4 for a second-order method)", ratio, &mut res);
        verdict("DK5", (ratio - 4.0).abs() < 0.2, format!("BDF2 converges at second order: ratio {:.4}", ratio), &mut res, &mut all_ok);
    }
    let mut dk6 = true;
    let mut table = String::from("F\tk_max/M_Pl(m_star=0.3)\tw_today_target\tdelta\tv0\tw_today\tw0_fit\twa_fit\ttheta_today\tm_5/H0\tG_x/(H0/Mbar)^2(m_star=0.3)\n");
    let mut curves = String::from("F\tz\tw\ttheta\n");
    for fval in [0.05, 0.1, f_planck, 0.34, 1.0] {
        let kmax_mpl = fval / f_planck;
        show(&format!("B F = {fval:.6}: cutoff k_max/M_Pl for m_star = 0.3"), kmax_mpl, &mut res);
        for target in [-0.95, -0.90, -0.82, -0.70] {
            let w_of_delta = |delta: f64| -> Option<(f64, f64)> {
                let v0 = solve_v0(fval, delta, n / 4)?;
                let md = Model { f: fval, v0 };
                let ob = observables(&md, delta, n / 4);
                Some((ob.0, ob.3))
            };
            // Come from very small displacements (1e-30 leaves the field at the top until today) and find the FIRST
            // displacement for which w today exceeds the target: the field is then on its first way down.  While the
            // present angle is below 0.01 it is proportional to delta, so one jump brings it to 0.02; from there steps
            // of 0.05 in ln(delta); then bisection.
            let (mut lo, mut hi) = (1e-30_f64.ln(), f64::NAN);
            let mut ld = lo;
            let mut found = false;
            while ld < 3.0_f64.ln() {
                match w_of_delta(ld.exp()) {
                    Some((w, _)) if w > target => {
                        hi = ld;
                        found = true;
                        break;
                    }
                    Some((_, th)) => {
                        lo = ld;
                        ld += if th < 0.01 { (0.02 / th).ln() } else { 0.05 };
                    }
                    None => break,
                }
            }
            if !found {
                let _ = writeln!(table, "{}\t{}\t{}\tno solution", fval, kmax_mpl, target);
                println!("B F = {fval}, w today = {target}: no displacement gives this value");
                continue;
            }
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                match w_of_delta(mid.exp()) {
                    Some((w, _)) if w > target => hi = mid,
                    Some(_) => lo = mid,
                    None => hi = mid,
                }
            }
            let delta = (0.5 * (lo + hi)).exp();
            let v0 = solve_v0(fval, delta, n / 4).unwrap();
            // for a small F the field moves fast at the end: four times as many steps
            let nf = if fval < 0.1 { 4 * n } else { n };
            let (delta, v0) = polish(fval, target, delta, v0, nf);
            let md = Model { f: fval, v0 };
            let (_, c0, c1, th) = observables(&md, delta, nf);
            let (w0, h2) = today(fval, delta, v0, nf);
            let ok = (h2 - 1.0).abs() < 1e-8 && (w0 - target).abs() < 1e-8 && th > 0.0 && th < PI;
            dk6 &= ok;
            let m5 = (1.5 * v0).sqrt() / fval;
            let gx_coef = 2.0 * g1 * g1 * 1.5 * v0 * (fphi / fval).powi(4) / (ms * ms);
            println!(
                "B F = {:<9.6} w today {:<6}: delta = {:.6e}  v0 = {:.6}  w = {:.8}  fit: w0 = {:.4}, wa = {:.4}  theta today = {:.5}  m_5/H0 = {:.4}  G_x/(H0/Mbar)^2 = {:.4e}",
                fval, target, delta, v0, w0, c0, c1, th, m5, gx_coef
            );
            let _ = writeln!(table, "{:.6}\t{:.6}\t{}\t{:.8e}\t{:.8}\t{:.8}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6e}", fval, kmax_mpl, target, delta, v0, w0, c0, c1, th, m5, gx_coef);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: delta\t{:.12e}", delta);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: v0\t{:.12e}", v0);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: w0_fit\t{:.12e}", c0);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: wa_fit\t{:.12e}", c1);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: theta today\t{:.12e}", th);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: m_5/H0\t{:.12e}", m5);
            let _ = writeln!(res, "B F = {fval:.6}, w today {target}: G_x/(H0/Mbar)^2 for m_star = 0.3\t{:.12e}", gx_coef);
            if (target + 0.82).abs() < 1e-9 {
                let tr = evolve(&md, delta, 2 * nf);
                for k in (0..tr.len()).step_by(40) {
                    let (l, th, y) = tr[k];
                    let z = (-l).exp() - 1.0;
                    if z <= 3.0 {
                        let _ = writeln!(curves, "{:.6}\t{:.6}\t{:.8}\t{:.8}", fval, z, w_of(&md, l, th, y), th);
                    }
                }
            }
        }
    }
    verdict("DK6", dk6, "every solution: h = 1 today (1e-8), w today = target (1e-8), 0 < theta < pi today".into(), &mut res, &mut all_ok);
    std::fs::write(format!("{dir}dark_quintessence_rust.tsv"), table).expect("write");
    std::fs::write(format!("{dir}dark_wz_rust.tsv"), curves).expect("write");
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECKS FAIL" });
    let _ = writeln!(res, "all checks verified (1 = yes)\t{}", if all_ok { 1 } else { 0 });
    std::fs::write(format!("{dir}dark_rust.tsv"), res).expect("write");
    if !all_ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN model2v2_dark_rust -->
Execution record of the program `model2v2_dark_rust`:

```
program         model2v2_dark_rust
language        Rust
command         cd code/rust/model2_dark && cargo build --release -q && ./target/release/model2_dark
started (UTC)   2026-12-05T19:30:24Z
run time        42 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    152
output sha256   64684b7c0245ecd25db2934248121b49b639249890b5071db0beab932999075e
```

Complete output of this execution (standard output and error output):

~~~~
A m_star = 0.1: |dE/dm(m_star, 0)| / (m_star/G_1) (zero at the minimum)                                           1.1505418559e-10
A m_star = 0.1: G_1 = 1/(4 I(m_star))                                                                               1.0122615817e1
A m_star = 0.1: minimum of E(m, 0) found by golden-section search (expected m_star)                                9.9999974042e-2
A m_star = 0.1: vacuum energy E(m_star, 0), measured from zero order parameters                                   -5.7011124494e-6
A m_star = 0.1: chi_5 from the second difference of Omega(mu_5)                                                    2.0296515439e-3
A m_star = 0.1: chi_5 formula 2 f^2 = 2 m^2 J(m)                                                                   2.0296515227e-3
A m_star = 0.1: f = m_star sqrt(J(m_star)) (the zeugon mass is M_A = g_A f)                                        3.1856330004e-2
A m_star = 0.1: decay constant of the axial mode F_Phi = f/2                                                       1.5928165002e-2
A m_star = 0.1: largest g_A with M_A < 2 m_star, 2 m_star/f                                                         6.2781870973e0
A m_star = 0.1: k_max/M_Pl per unit of F = F_Phi/Mbar, 1/((f/2) sqrt(8 pi))                                         1.2523171387e1
A m_star = 0.1, G_x/G_1 = 0.01: V_0 = G_x m_star^2/(2 G_1^2)                                                       4.9394347179e-6
A m_star = 0.1, G_x/G_1 = 0.01: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                          1.2389728710e-1
A m_star = 0.1, G_x/G_1 = 0.01: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                           2.9389471387e-2
A m_star = 0.1, G_x/G_1 = 0.01: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                           1.9469094720e-2
A m_star = 0.1, G_x/G_1 = 0.01: relative deviation of m_5^2                                                        5.0954483557e-1
A m_star = 0.1, G_x/G_1 = 0.001: V_0 = G_x m_star^2/(2 G_1^2)                                                      4.9394347179e-7
A m_star = 0.1, G_x/G_1 = 0.001: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                         1.2192612592e-2
A m_star = 0.1, G_x/G_1 = 0.001: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                          2.0421433780e-3
A m_star = 0.1, G_x/G_1 = 0.001: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                          1.9469094720e-3
A m_star = 0.1, G_x/G_1 = 0.001: relative deviation of m_5^2                                                       4.8915425917e-2
A m_star = 0.1, G_x/G_1 = 0.0001: V_0 = G_x m_star^2/(2 G_1^2)                                                     4.9394347179e-8
A m_star = 0.1, G_x/G_1 = 0.0001: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                        1.2170651356e-3
A m_star = 0.1, G_x/G_1 = 0.0001: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                         1.9563845957e-4
A m_star = 0.1, G_x/G_1 = 0.0001: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                         1.9469094720e-4
A m_star = 0.1, G_x/G_1 = 0.0001: relative deviation of m_5^2                                                      4.8667510691e-3
A m_star = 0.1: second-order term eps I(m_star)/(2 f^2) at eps = 1e-4                                              1.2168184200e-3
A m_star = 0.1: second-order term 2 eps I(m_star)/f^2 at eps = 1e-4                                                4.8672736799e-3
A m_star = 0.1: ratio of the deviations of V(Phi) for G_x/G_1 = 1e-3 and 1e-2 (0.1 for a first-order correction)   9.8409036047e-2
A m_star = 0.1: ratio of the deviations of m_5^2 for G_x/G_1 = 1e-3 and 1e-2                                       9.5998276309e-2
A m_star = 0.2: |dE/dm(m_star, 0)| / (m_star/G_1) (zero at the minimum)                                           1.5626398492e-11
A m_star = 0.2: G_1 = 1/(4 I(m_star))                                                                               1.0643304878e1
A m_star = 0.2: minimum of E(m, 0) found by golden-section search (expected m_star)                                2.0000001855e-1
A m_star = 0.2: vacuum energy E(m_star, 0), measured from zero order parameters                                   -6.3719642961e-5
A m_star = 0.2: chi_5 from the second difference of Omega(mu_5)                                                    5.3978158174e-3
A m_star = 0.2: chi_5 formula 2 f^2 = 2 m^2 J(m)                                                                   5.3978158048e-3
A m_star = 0.2: f = m_star sqrt(J(m_star)) (the zeugon mass is M_A = g_A f)                                        5.1951014450e-2
A m_star = 0.2: decay constant of the axial mode F_Phi = f/2                                                       2.5975507225e-2
A m_star = 0.2: largest g_A with M_A < 2 m_star, 2 m_star/f                                                         7.6995609082e0
A m_star = 0.2: k_max/M_Pl per unit of F = F_Phi/Mbar, 1/((f/2) sqrt(8 pi))                                         7.6792009670e0
A m_star = 0.2, G_x/G_1 = 0.01: V_0 = G_x m_star^2/(2 G_1^2)                                                       1.8791155783e-5
A m_star = 0.2, G_x/G_1 = 0.01: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                          4.3571760558e-2
A m_star = 0.2, G_x/G_1 = 0.01: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                           3.2799461179e-2
A m_star = 0.2, G_x/G_1 = 0.01: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                           2.7850014098e-2
A m_star = 0.2, G_x/G_1 = 0.01: relative deviation of m_5^2                                                        1.7771793808e-1
A m_star = 0.2, G_x/G_1 = 0.001: V_0 = G_x m_star^2/(2 G_1^2)                                                      1.8791155783e-6
A m_star = 0.2, G_x/G_1 = 0.001: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                         4.3522807013e-3
A m_star = 0.2, G_x/G_1 = 0.001: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                          2.8335816027e-3
A m_star = 0.2, G_x/G_1 = 0.001: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                          2.7850014098e-3
A m_star = 0.2, G_x/G_1 = 0.001: relative deviation of m_5^2                                                       1.7443507469e-2
A m_star = 0.2, G_x/G_1 = 0.0001: V_0 = G_x m_star^2/(2 G_1^2)                                                     1.8791155783e-7
A m_star = 0.2, G_x/G_1 = 0.0001: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                        4.3516380623e-4
A m_star = 0.2, G_x/G_1 = 0.0001: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                         2.7898506085e-4
A m_star = 0.2, G_x/G_1 = 0.0001: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                         2.7850014098e-4
A m_star = 0.2, G_x/G_1 = 0.0001: relative deviation of m_5^2                                                      1.7411835656e-3
A m_star = 0.2: second-order term eps I(m_star)/(2 f^2) at eps = 1e-4                                              4.3515647028e-4
A m_star = 0.2: second-order term 2 eps I(m_star)/f^2 at eps = 1e-4                                                1.7406258811e-3
A m_star = 0.2: ratio of the deviations of V(Phi) for G_x/G_1 = 1e-3 and 1e-2 (0.1 for a first-order correction)   9.9887648456e-2
A m_star = 0.2: ratio of the deviations of m_5^2 for G_x/G_1 = 1e-3 and 1e-2                                       9.8152767569e-2
A m_star = 0.3: |dE/dm(m_star, 0)| / (m_star/G_1) (zero at the minimum)                                           1.8011869385e-11
A m_star = 0.3: G_1 = 1/(4 I(m_star))                                                                               1.1327057210e1
A m_star = 0.3: minimum of E(m, 0) found by golden-section search (expected m_star)                                3.0000002953e-1
A m_star = 0.3: vacuum energy E(m_star, 0), measured from zero order parameters                                   -2.4422469823e-4
A m_star = 0.3: chi_5 from the second difference of Omega(mu_5)                                                    8.7639092236e-3
A m_star = 0.3: chi_5 formula 2 f^2 = 2 m^2 J(m)                                                                   8.7639092008e-3
A m_star = 0.3: f = m_star sqrt(J(m_star)) (the zeugon mass is M_A = g_A f)                                        6.6196333738e-2
A m_star = 0.3: decay constant of the axial mode F_Phi = f/2                                                       3.3098166869e-2
A m_star = 0.3: largest g_A with M_A < 2 m_star, 2 m_star/f                                                         9.0639460846e0
A m_star = 0.3: k_max/M_Pl per unit of F = F_Phi/Mbar, 1/((f/2) sqrt(8 pi))                                         6.0266522007e0
A m_star = 0.3, G_x/G_1 = 0.01: V_0 = G_x m_star^2/(2 G_1^2)                                                       3.9727882684e-5
A m_star = 0.3, G_x/G_1 = 0.01: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                          2.5112880472e-2
A m_star = 0.3, G_x/G_1 = 0.01: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                           3.9969167326e-2
A m_star = 0.3, G_x/G_1 = 0.01: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                           3.6264987939e-2
A m_star = 0.3, G_x/G_1 = 0.01: relative deviation of m_5^2                                                        1.0214202726e-1
A m_star = 0.3, G_x/G_1 = 0.001: V_0 = G_x m_star^2/(2 G_1^2)                                                      3.9727882684e-6
A m_star = 0.3, G_x/G_1 = 0.001: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                         2.5177270138e-3
A m_star = 0.3, G_x/G_1 = 0.001: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                          3.6630819259e-3
A m_star = 0.3, G_x/G_1 = 0.001: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                          3.6264987939e-3
A m_star = 0.3, G_x/G_1 = 0.001: relative deviation of m_5^2                                                       1.0087727590e-2
A m_star = 0.3, G_x/G_1 = 0.0001: V_0 = G_x m_star^2/(2 G_1^2)                                                     3.9727882684e-7
A m_star = 0.3, G_x/G_1 = 0.0001: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                        2.5183348634e-4
A m_star = 0.3, G_x/G_1 = 0.0001: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                         3.6301527117e-4
A m_star = 0.3, G_x/G_1 = 0.0001: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                         3.6264987939e-4
A m_star = 0.3, G_x/G_1 = 0.0001: relative deviation of m_5^2                                                      1.0075607308e-3
A m_star = 0.3: second-order term eps I(m_star)/(2 f^2) at eps = 1e-4                                              2.5184019402e-4
A m_star = 0.3: second-order term 2 eps I(m_star)/f^2 at eps = 1e-4                                                1.0073607761e-3
A m_star = 0.3: ratio of the deviations of V(Phi) for G_x/G_1 = 1e-3 and 1e-2 (0.1 for a first-order correction)   1.0025640096e-1
A m_star = 0.3: ratio of the deviations of m_5^2 for G_x/G_1 = 1e-3 and 1e-2                                       9.8761771817e-2
A m_star = 0.5: |dE/dm(m_star, 0)| / (m_star/G_1) (zero at the minimum)                                           2.6382086222e-12
A m_star = 0.5: G_1 = 1/(4 I(m_star))                                                                               1.3035631946e1
A m_star = 0.5: minimum of E(m, 0) found by golden-section search (expected m_star)                                4.9999998246e-1
A m_star = 0.5: vacuum energy E(m_star, 0), measured from zero order parameters                                   -1.1851208926e-3
A m_star = 0.5: chi_5 from the second difference of Omega(mu_5)                                                    1.3911608337e-2
A m_star = 0.5: chi_5 formula 2 f^2 = 2 m^2 J(m)                                                                   1.3911608355e-2
A m_star = 0.5: f = m_star sqrt(J(m_star)) (the zeugon mass is M_A = g_A f)                                        8.3401463880e-2
A m_star = 0.5: decay constant of the axial mode F_Phi = f/2                                                       4.1700731940e-2
A m_star = 0.5: largest g_A with M_A < 2 m_star, 2 m_star/f                                                         1.1990197216e1
A m_star = 0.5: k_max/M_Pl per unit of F = F_Phi/Mbar, 1/((f/2) sqrt(8 pi))                                         4.7833966197e0
A m_star = 0.5, G_x/G_1 = 0.01: V_0 = G_x m_star^2/(2 G_1^2)                                                       9.5891016649e-5
A m_star = 0.5, G_x/G_1 = 0.01: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                          1.3724409686e-2
A m_star = 0.5, G_x/G_1 = 0.01: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                           5.8213675425e-2
A m_star = 0.5, G_x/G_1 = 0.01: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                           5.5143022548e-2
A m_star = 0.5, G_x/G_1 = 0.01: relative deviation of m_5^2                                                        5.5685247825e-2
A m_star = 0.5, G_x/G_1 = 0.001: V_0 = G_x m_star^2/(2 G_1^2)                                                      9.5891016649e-6
A m_star = 0.5, G_x/G_1 = 0.001: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                         1.3779684067e-3
A m_star = 0.5, G_x/G_1 = 0.001: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                          5.5447394644e-3
A m_star = 0.5, G_x/G_1 = 0.001: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                          5.5143022548e-3
A m_star = 0.5, G_x/G_1 = 0.001: relative deviation of m_5^2                                                       5.5196846676e-3
A m_star = 0.5, G_x/G_1 = 0.0001: V_0 = G_x m_star^2/(2 G_1^2)                                                     9.5891016649e-7
A m_star = 0.5, G_x/G_1 = 0.0001: largest |V(Phi) - V_0 (1 - cos Phi)| / (2 V_0), 13 angles                        1.3785149155e-4
A m_star = 0.5, G_x/G_1 = 0.0001: m_5^2 from the curvature of V(Phi) and F_Phi^2 = chi_5/8                         5.5173436072e-4
A m_star = 0.5, G_x/G_1 = 0.0001: m_5^2 formula 2 G_x m_star^2/(G_1^2 f^2)                                         5.5143022548e-4
A m_star = 0.5, G_x/G_1 = 0.0001: relative deviation of m_5^2                                                      5.5153892842e-4
A m_star = 0.5: second-order term eps I(m_star)/(2 f^2) at eps = 1e-4                                              1.3785755637e-4
A m_star = 0.5: second-order term 2 eps I(m_star)/f^2 at eps = 1e-4                                                5.5143022548e-4
A m_star = 0.5: ratio of the deviations of V(Phi) for G_x/G_1 = 1e-3 and 1e-2 (0.1 for a first-order correction)   1.0040274505e-1
A m_star = 0.5: ratio of the deviations of m_5^2 for G_x/G_1 = 1e-3 and 1e-2                                       9.9122925429e-2
check DK0 verified -- for m_star = 0.1, 0.2, 0.3, 0.5: dE/dm(m_star, 0) = 0 (1e-9 of m_star/G_1); golden-section minimum at m_star (1e-6); E(m_star, 0) < 0
check DK1 verified -- V(Phi) = V_0 (1 - cos Phi) + second-order term: deviation 1e-3/1e-2 ratio 0.1 within 0.01 for all m_star: true; at G_x/G_1 = 1e-4 the deviation equals eps I/(2 f^2) within 2.028e-4 (relative, largest over m_star)
check DK2 verified -- chi_5 from the full one-particle energies against 2 m^2 J(m): largest relative deviation 1.046e-8
check DK3 verified -- m_5^2 from the curvature against 2 G_x m^2/(G_1^2 f^2): deviation ratio 1e-3/1e-2 equal to 0.1 within 0.01: true; at G_x/G_1 = 1e-4 the deviation equals 2 eps I/f^2 within 3.204e-4 (relative, largest over m_star)
B benchmark m_star = 0.3: F at which the cutoff equals the Planck mass, (f/2) sqrt(8 pi)                           1.6592960183e-1
B check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)                           6.8500000000e-1
check DK4 verified -- a field at rest at the top is a cosmological constant: v0 = 0.685000000000 (expected 0.685)
B check: ratio of successive differences of theta today for N, 2N, 4N steps (4 for a second-order method)           3.9950415960e0
check DK5 verified -- BDF2 converges at second order: ratio 3.9950
B F = 0.050000: cutoff k_max/M_Pl for m_star = 0.3                                                                 3.0133261003e-1
B F = 0.050000  w today -0.95 : delta = 6.586977e-8  v0 = 0.687784  w = -0.95000000  fit: w0 = -0.9918, wa = -0.0200  theta today = 0.34195  m_5/H0 = 20.3143  G_x/(H0/Mbar)^2 = 5.6481e2
B F = 0.050000  w today -0.9  : delta = 9.128495e-8  v0 = 0.690606  w = -0.90000000  fit: w0 = -0.9835, wa = -0.0403  theta today = 0.48522  m_5/H0 = 20.3559  G_x/(H0/Mbar)^2 = 5.6713e2
B F = 0.050000  w today -0.82 : delta = 1.185228e-7  v0 = 0.695205  w = -0.82000000  fit: w0 = -0.9701, wa = -0.0730  theta today = 0.65463  m_5/H0 = 20.4236  G_x/(H0/Mbar)^2 = 5.7090e2
B F = 0.050000  w today -0.7  : delta = 1.455479e-7  v0 = 0.702310  w = -0.70000000  fit: w0 = -0.9496, wa = -0.1231  theta today = 0.85252  m_5/H0 = 20.5277  G_x/(H0/Mbar)^2 = 5.7674e2
B F = 0.100000: cutoff k_max/M_Pl for m_star = 0.3                                                                 6.0266522007e-1
B F = 0.100000  w today -0.95 : delta = 5.290748e-4  v0 = 0.691099  w = -0.95000000  fit: w0 = -0.9840, wa = -0.0380  theta today = 0.36874  m_5/H0 = 10.1816  G_x/(H0/Mbar)^2 = 3.5471e1
B F = 0.100000  w today -0.9  : delta = 7.321405e-4  v0 = 0.697287  w = -0.90000000  fit: w0 = -0.9679, wa = -0.0761  theta today = 0.52263  m_5/H0 = 10.2271  G_x/(H0/Mbar)^2 = 3.5788e1
B F = 0.100000  w today -0.82 : delta = 9.485006e-4  v0 = 0.707377  w = -0.82000000  fit: w0 = -0.9419, wa = -0.1377  theta today = 0.70377  m_5/H0 = 10.3008  G_x/(H0/Mbar)^2 = 3.6306e1
B F = 0.100000  w today -0.7  : delta = 1.161284e-3  v0 = 0.722984  w = -0.70000000  fit: w0 = -0.9024, wa = -0.2311  theta today = 0.91391  m_5/H0 = 10.4138  G_x/(H0/Mbar)^2 = 3.7107e1
B F = 0.165930: cutoff k_max/M_Pl for m_star = 0.3                                                                  1.0000000000e0
B F = 0.165930  w today -0.95 : delta = 1.571187e-2  v0 = 0.696476  w = -0.95000000  fit: w0 = -0.9750, wa = -0.0561  theta today = 0.40812  m_5/H0 = 6.1599  G_x/(H0/Mbar)^2 = 4.7156e0
B F = 0.165930  w today -0.9  : delta = 2.169243e-2  v0 = 0.708120  w = -0.90000000  fit: w0 = -0.9500, wa = -0.1122  theta today = 0.57726  m_5/H0 = 6.2112  G_x/(H0/Mbar)^2 = 4.7945e0
B F = 0.165930  w today -0.82 : delta = 2.800683e-2  v0 = 0.727118  w = -0.82000000  fit: w0 = -0.9099, wa = -0.2022  theta today = 0.77478  m_5/H0 = 6.2940  G_x/(H0/Mbar)^2 = 4.9231e0
B F = 0.165930  w today -0.7  : delta = 3.413355e-2  v0 = 0.756525  w = -0.70000000  fit: w0 = -0.8496, wa = -0.3377  theta today = 1.00123  m_5/H0 = 6.4200  G_x/(H0/Mbar)^2 = 5.1222e0
B F = 0.340000: cutoff k_max/M_Pl for m_star = 0.3                                                                  2.0490617482e0
B F = 0.340000  w today -0.95 : delta = 1.866271e-1  v0 = 0.718151  w = -0.95000000  fit: w0 = -0.9613, wa = -0.0740  theta today = 0.53556  m_5/H0 = 3.0526  G_x/(H0/Mbar)^2 = 2.7582e-1
B F = 0.340000  w today -0.9  : delta = 2.556829e-1  v0 = 0.751714  w = -0.90000000  fit: w0 = -0.9228, wa = -0.1478  theta today = 0.75046  m_5/H0 = 3.1232  G_x/(H0/Mbar)^2 = 2.8871e-1
B F = 0.340000  w today -0.82 : delta = 3.264661e-1  v0 = 0.806326  w = -0.82000000  fit: w0 = -0.8618, wa = -0.2654  theta today = 0.99304  m_5/H0 = 3.2346  G_x/(H0/Mbar)^2 = 3.0969e-1
B F = 0.340000  w today -0.7  : delta = 3.923402e-1  v0 = 0.890556  w = -0.70000000  fit: w0 = -0.7712, wa = -0.4411  theta today = 1.25812  m_5/H0 = 3.3994  G_x/(H0/Mbar)^2 = 3.4204e-1
B F = 1.000000: cutoff k_max/M_Pl for m_star = 0.3                                                                  6.0266522007e0
B F = 1.000000  w today -0.95 : delta = 9.497424e-1  v0 = 0.924128  w = -0.95000000  fit: w0 = -0.9523, wa = -0.0759  theta today = 1.10916  m_5/H0 = 1.1774  G_x/(H0/Mbar)^2 = 4.7431e-3
B F = 1.000000  w today -0.9  : delta = 1.225767e0  v0 = 1.164650  w = -0.90000000  fit: w0 = -0.9051, wa = -0.1513  theta today = 1.45302  m_5/H0 = 1.3217  G_x/(H0/Mbar)^2 = 5.9776e-3
B F = 1.000000  w today -0.82 : delta = 1.460591e0  v0 = 1.552943  w = -0.82000000  fit: w0 = -0.8304, wa = -0.2712  theta today = 1.76930  m_5/H0 = 1.5262  G_x/(H0/Mbar)^2 = 7.9705e-3
B F = 1.000000  w today -0.7  : delta = 1.639869e0  v0 = 2.145223  w = -0.70000000  fit: w0 = -0.7205, wa = -0.4490  theta today = 2.04560  m_5/H0 = 1.7938  G_x/(H0/Mbar)^2 = 1.1010e-2
check DK6 verified -- every solution: h = 1 today (1e-8), w today = target (1e-8), 0 < theta < pi today
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

### A.2 The Python program `model2_dark.py`

<!-- GQ:FILE code/python/model2_dark.py -->
File `code/python/model2_dark.py`:

```
lines    849
bytes    44652
sha256   69d60036654dd7955237565d92ed5162c448154fb10b706f1a1b97ba6f65b423
```

~~~~
#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
model2_dark.py -- PROJECT gq, second model, version 2 of the potential of the dark spinor.
An independent check of the Rust program model2_dark by other numerical methods, and the numbers of the
dark-matter and dark-energy analysis of this model in ordinary units, compared with published observations.

THE MODEL (every symbol used here is defined here).  The dark spinor Psi has eight anticommuting components: two
members (+) and (-), each a four-component Dirac field psi_+, psi_-.  Gauge group U(1)_V x U(1)_A with generators
T_V = 1_4 (x) tau_3/2 and T_A = gammaCh (x) tau_3/2 (gammaCh = diag(-1,-1,1,1), tau_3 = diag(1,-1) on the member
index) and couplings g_V, g_A.  Bilinears S_pm = psibar_pm psi_pm, P_pm = psibar_pm i gammaCh psi_pm.  Potential
    V2 = -G_1 [S_+^2 + P_+^2 + S_-^2 + P_-^2] - 2 G_x [S_+ S_- - P_+ P_-],   0 < G_x << G_1.
Units: the momentum cutoff k_max = 1.  The vacuum gives both members the mass m_star (gap equation
1 = 4 G_1 I(m), I(m) = (sqrt(1+m^2) - m^2 asinh(1/m))/(4 pi^2)); J(m) = (asinh(1/m) - 1/sqrt(1+m^2))/(2 pi^2),
f = m_star sqrt(J(m_star)).  The zeugon (gauge boson of U(1)_A) has the mass M_A = g_A f; the gauge boson of U(1)_V
is massless.  The light axial mode Phi (the sum of the chiral phases of the two members) has the Lagrangian
(1/2) F_Phi^2 (dPhi/dt)^2 - V_0 (1 - cos Phi) with F_Phi = f/2 and V_0 = G_x m_star^2/(2 G_1^2), hence the mass
m_5^2 = 2 G_x m_star^2/(G_1^2 f^2).

WHAT THIS PROGRAM DOES
 Q1  chi_5 (the coefficient of the kinetic term of a chiral phase: Lagrangian (1/2) chi_5 mu_5^2, mu_5 = half the
     rate of change of the phase) by NUMERICAL DIAGONALIZATION (Jacobi's method) of the 4 x 4 one-particle
     Hamiltonian h = alpha_1 k + beta m - mu_5 gammaCh (momentum along the FIRST axis, a real symmetric matrix),
     summing the two negative eigenvalues, Simpson's rule in k on [0, 1], second differences in mu_5 with the steps
     2e-3 and 4e-3 and Richardson's extrapolation; compared with 2 m^2 J(m) for m_star = 0.1, 0.2, 0.3, 0.5
     (relative 1e-7).  (The Rust program used the closed-form energies sqrt(m^2 + (k +- mu_5)^2).)
 Q2  V(Phi) for m_star = 0.3 and G_x/G_1 = 1e-3: the quadratic form (1/2) Y.K^-1.Y with the 4 x 4 matrix K of the
     potential inverted numerically (Gauss-Jordan), the Dirac sea Sea(m) = (2/pi^2) Int_0^1 k^2 (sqrt(k^2+m^2) - k) dk
     by Simpson's rule, the minimum over m by golden-section search (the Rust program: closed forms and bisection on
     the gap equation).  Tested: the energy depends only on Phi = phi_+ + phi_- (two splittings of the same Phi agree
     to 1e-13), and V(Phi) - V_0 (1 - cos Phi) - eps^2 sin^2(Phi)/(8 G_1^2 J(m_star)) (eps = G_x/G_1, the
     second-order term) is below 1e-4 of 2 V_0 at 13 angles.
 Q3  the axial mode in the expanding universe by the IMPLICIT TRAPEZOIDAL RULE (the Rust program: BDF2), for each
     of the 20 solutions of the Rust table (its delta and v0 read from reports/model2v2/dark_rust.tsv): h = 1 today and
     w today = its target within 1e-6, and the fitted w_0, w_a equal to the Rust values within 1e-6.  Both programs fit by the trapezoidal rule in a
     (the end point a = 0.4 interpolated) and extrapolate from n and 2n steps.  (The first runs found a difference of
     1.4e-5 and, after extrapolating the fits of this program only, of 3.7e-4: both programs then weighted each point
     with the step in a to the previous point, a rule of the first order that does not extrapolate as 1/n^2; both
     were corrected; the largest difference is printed.)  Equations (l =
     ln a, theta = Phi - pi, F = F_Phi/Mbar, y = F dtheta/dl, h = H/H_0, v = (v0/2)(1 + cos theta), Omega_mat = 0.315):
         h^2 = (Omega_mat e^{-3l} + v)/(1 - y^2/6),  dtheta/dl = y/F,
         dy/dl = -(3 + dlnh/dl) y + (3 v0/(2F)) sin(theta)/h^2,  dlnh/dl = -(1/2)(3 Omega_mat e^{-3l}/h^2 + y^2),
         w = (h^2 y^2/6 - v)/(h^2 y^2/6 + v); start at z = 99 with theta = delta, y = (v0/(3F)) sin(delta)/h^2.
     (The key of the Rust table carries F with six decimals.  For the row of the Planck cutoff this program uses its
     own value F = (f/2) sqrt(8 pi) = 0.1659296..., which the Rust program used; the first run of this program took
     the six-decimal key 0.165930, and the change of F by 2.4e-6 moved h^2 and w today by up to 7e-6 in exactly the
     four rows of that F, so that Q3 failed; the other sixteen rows agreed within 1.1e-7.)
 Q4  dark balls (a degenerate gas of dark spinors held together by its own gravity): the Tolman-Oppenheimer-Volkoff
     equations for a free Fermi gas with g modes, in the units M_Pl/m^2 (lengths) and M_Pl^3/m^2 (masses), m the
     mass of the fermion, M_Pl the Planck mass (G_Newton = 1/M_Pl^2):
         dh/dr = -(M + 4 pi r^3 P)/(r (r - 2 M)),   dM/dr = 4 pi r^2 eps,   h = ln(mu/m) (the enthalpy variable),
         eps = (g/(16 pi^2)) [x (2x^2+1) sqrt(1+x^2) - asinh x],  P = (g/(48 pi^2)) [x (2x^2-3) sqrt(1+x^2) + 3 asinh x],
         x = k_F/m = sqrt(e^{2h} - 1),
     solved by the implicit trapezoidal rule (two step sizes, Richardson; the step is a fixed fraction of the radius
     r_s at which the central expansion h = h_c - (2 pi/3)(eps_c + 3 P_c) r^2 reaches zero); the largest mass found by
     a scan of the central enthalpy (60 values, h_c from 0.01 to 3) and golden-section search between the neighbours
     of the best scanned value.  Tested: (a) M_max(g=2)/M_max(g=4) = sqrt(2) (an exact scaling of the equations)
     within 1e-5; (b) the dilute limit: M R^3 at h_c = 1e-4 equals the constant C_LE of the Lane-Emden polytrope of
     index 3/2 (from Q5) within 1e-3; (c) the refined maximum is not below any scanned mass.  The dark spinor has
     g = 4 modes (two members, two spin states).  (THE FIRST RUN, 5 December 2026, not committed, used the step
     1/sqrt(eps_c), far too coarse for dilute stars, whose radius is about (k_F/m)/sqrt(eps_c), and a golden-section
     search on h_c in [0.3, 2.5], which found a secondary maximum, 0.2388 M_Pl^3/m^2 for g = 2, while the mass at
     h_c = 0.5 was already 0.338; check (a) passed, because both faults scale with g in the same way.  Checks (b)
     and (c) were added to catch faults of this kind.)
 Q5  the Lane-Emden equation theta'' + (2/xi) theta' + theta^n = 0 (implicit trapezoidal rule): tested on n = 1,
     whose solution sin(xi)/xi has the first zero pi and theta'(pi) = -1/pi (1e-8); then n = 3/2 for the
     phase-space estimate of a gas of fermions in a small galaxy.
 Q6  numbers in ordinary units (no check; the inputs are the cited values below).
 Q8  the symmetry CX (charge conjugation C times the exchange X of the members), with complex 8 x 8 matrices in
     floating point (the Wolfram program checks the same exactly): with C = i gamma^2 gamma^0 (chiral basis,
     gamma^0 = [[0,1],[1,0]], gamma^j = [[0,sigma_j],[-sigma_j,0]]): C^T = -C, gamma^0 C^dagger gamma^0 = -C^-1,
     C gamma^mu^T C^-1 = -gamma^mu; a bilinear Psibar M Psi turns under C into Psibar C M^T C^-1 Psi and under X into
     Psibar (1 (x) tau_1) M (1 (x) tau_1) Psi.  Tested (largest deviation below 1e-14): the vector currents
     gamma^mu (x) tau_3/2 are even, the axial currents gamma^mu gammaCh (x) tau_3/2 odd; S_+ <-> S_-, P_+ <-> P_-;
     S_+ + S_- even; P_+ + P_- even; P_+ - P_- odd; the kinetic matrices gamma^mu (x) 1 odd (even after the
     integration by parts); V2 unchanged by S_+ <-> S_-, P_+ <-> P_- at 1000 random points.
 Q9  every one of the 20 histories of Q3 is of the thawing kind: w at redshift 3 is below -0.95, w today is above w
     at redshift 3, and the fitted w_0 > -1, w_a < 0 (criteria fixed before the first run).
 Q10 the algebra of the potential and of the phases in floating point (the Wolfram program checks it exactly):
     (a) the rotation R_A of U(1)_A (the planes (S+,P+) and (S-,P-) turned by +a and -a) commutes with the matrix K
     of the potential, the rotation R_5 of U(1)_5 (both turned by the same angle 2b) does not for G_x > 0 and does for
     G_x = 0 (eight angles); (b) at 1000 random points the term S+^2 + P+^2 + S-^2 + P-^2 is unchanged by R_5, the term
     S+ S- - P+ P- turns into cos(4b)(S+ S- - P+ P-) + sin(4b)(S+ P- + P+ S-) and is unchanged by R_A; (c) the quadratic
     form (f^2/4)[(dphi+ + g A)^2 + (dphi- - g A)^2] with phi+- = (Phi +- Phi')/2 has the coefficient g^2 f^2/2 of A^2,
     f^2/8 of dPhi^2 and of dPhi'^2, and zero coefficient of A dPhi (polarization of the quadratic form at unit
     vectors).  Largest deviation below 1e-12.
 Q7  along all 20 histories of Q3 (every point of the trajectories with 2n steps, from z = 99 to today) the
     equation of state w is never below -1 (within 1e-12): w = (K - V)/(K + V) with the kinetic energy
     K = h^2 y^2/6 >= 0 and the potential V >= 0, so w >= -1 must hold; the smallest w found is printed.

CITED VALUES (read from the abstracts on 5 December 2026; each is typed into this program once)
  Planck Collaboration, Astron. Astrophys. 641, A6 (2020), arXiv:1807.06209, abstract: H_0 = (67.4 +- 0.5) km/s/Mpc,
     Omega_m = 0.315 +- 0.007, Omega_c h^2 = 0.120 +- 0.001, N_eff = 2.99 +- 0.17 (combined with BAO).
  J. J. Bennett et al., JCAP 04 (2021) 073, arXiv:2012.02726, abstract: N_eff in the Standard Model 3.0440 +- 0.0002.
  D. J. Fixsen, Astrophys. J. 707, 916 (2009), arXiv:0911.1955, abstract: T_CMB = 2.72548 +- 0.00057 K.
  DES Collaboration, arXiv:2605.27221 (2026, submitted to PRL), abstract: w0 = -0.84 (+0.06/-0.07),
     wa = -0.53 (+0.33/-0.28) (DES with DESI DR2 BAO; 2.3 sigma from a cosmological constant); with the primary CMB
     w0 = -0.82 +- 0.05, wa = -0.63 (+0.21/-0.18) (3.0 sigma).
  J. Alvey et al., Mon. Not. R. Astron. Soc. 501, 1188 (2021), arXiv:2010.03572, abstract: fermionic dark matter
     m >= 0.18 keV (68% CL), 0.13 keV (95% CL), model independent.
  K. K. Rogers and H. V. Peiris, Phys. Rev. Lett. 126, 071302 (2021), arXiv:2007.12705, abstract: ultra-light axion
     dark matter m > 2e-20 eV (95%).
  N. Dalal and A. Kravtsov, arXiv:2203.05750 (2022), abstract: fuzzy dark matter m > 3e-19 eV (99% confidence).
  S. W. Randall et al., Astrophys. J. 679, 1173 (2008), arXiv:0704.0261, abstract: sigma/m < 1.25 cm^2/g (68%).
  D. Harvey et al., Science 347, 1462 (2015), arXiv:1503.07675, abstract: sigma/m < 0.47 cm^2/g (95% CL).
  Exact SI values (2019 redefinition): hbar = 1.054571817e-34 J s, e = 1.602176634e-19 C, c = 299792458 m/s,
     k_B = 8.617333262e-5 eV/K; CODATA 2018: G = 6.67430e-11 m^3 kg^-1 s^-2; IAU 2015 Resolution B3: nominal
     solar GM = 1.3271244e20 m^3 s^-2; IAU 2012 Resolution B2: au = 149597870700 m, so pc = 648000 au/pi.

RUN:  python3 code/python/model2_dark.py     (from the folder of the repository; standard library only; about 2 min)
OUTPUT: printed lines; reports/model2v2/dark_python.tsv (every number and the verdicts);
reports/model2v2/dark_ball_curve_python.tsv (the mass-radius curve of the dark balls, g = 4: h_c, k_F/m at the centre,
M in M_Pl^3/m^2, R in M_Pl/m^2).
PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence model) for Patrick Lee Nash, Ph.D.,
5 December 2026.
"""
import math
import os
import sys

OUT = []          # rows (quantity, value) for the table
ALL_OK = True


def put(name, value):
    """print a quantity and keep it for the table"""
    if isinstance(value, float):
        print(f"{name:<104s} {value: .10e}")
        OUT.append((name, f"{value:.12e}"))
    else:
        print(f"{name:<104s} {value}")
        OUT.append((name, str(value)))


def verdict(cid, ok, what):
    global ALL_OK
    ALL_OK = ALL_OK and ok
    v = "verified" if ok else "FAILS"
    print(f"check {cid} {v} -- {what}")
    OUT.append((f"check {cid}", f"{v} -- {what}"))


def i_closed(m):
    return (math.sqrt(1 + m * m) - m * m * math.asinh(1 / m)) / (4 * math.pi ** 2)


def j_closed(m):
    return (math.asinh(1 / m) - 1 / math.sqrt(1 + m * m)) / (2 * math.pi ** 2)


def simpson(fun, a, b, n):
    """Simpson's rule with n (even) intervals"""
    h = (b - a) / n
    s = fun(a) + fun(b)
    for i in range(1, n):
        s += fun(a + i * h) * (4 if i % 2 else 2)
    return s * h / 3


# ------------------------------------------------------------------ Q1
def jacobi_eigenvalues(a):
    """eigenvalues of a real symmetric matrix (list of lists) by the cyclic Jacobi method"""
    n = len(a)
    a = [row[:] for row in a]
    for _ in range(60):
        off = sum(a[i][j] ** 2 for i in range(n) for j in range(n) if i != j)
        if off < 1e-30:
            break
        for p in range(n - 1):
            for q in range(p + 1, n):
                if abs(a[p][q]) < 1e-300:
                    continue
                theta = (a[q][q] - a[p][p]) / (2 * a[p][q])
                t = (1 if theta >= 0 else -1) / (abs(theta) + math.sqrt(theta * theta + 1))
                c = 1 / math.sqrt(t * t + 1)
                s = t * c
                for k in range(n):
                    akp, akq = a[k][p], a[k][q]
                    a[k][p] = c * akp - s * akq
                    a[k][q] = s * akp + c * akq
                for k in range(n):
                    apk, aqk = a[p][k], a[q][k]
                    a[p][k] = c * apk - s * aqk
                    a[q][k] = s * apk + c * aqk
    return [a[i][i] for i in range(n)]


def hamiltonian(k, m, mu):
    """h = alpha_1 k + beta m - mu gammaCh in the chiral basis (alpha_1 = diag(-sigma_1, sigma_1), beta = [[0,1],[1,0]])"""
    return [[mu, -k, m, 0.0],
            [-k, mu, 0.0, m],
            [m, 0.0, -mu, k],
            [0.0, m, k, -mu]]


def omega5(m, mu, n=2000):
    """energy density of the filled Dirac sea of one member: (1/(2 pi^2)) Int_0^1 k^2 (sum of negative eigenvalues)"""
    def f(k):
        ev = jacobi_eigenvalues(hamiltonian(k, m, mu))
        return k * k * sum(e for e in ev if e < 0)
    return simpson(f, 0.0, 1.0, n) / (2 * math.pi ** 2)


def chi5(m):
    o0 = omega5(m, 0.0)
    d = lambda h: 2 * (o0 - omega5(m, h)) / (h * h)
    return (4 * d(2e-3) - d(4e-3)) / 3


# ------------------------------------------------------------------ Q8 (matrices with complex entries)
def mmul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(len(b))) for j in range(len(b[0]))] for i in range(len(a))]


def mtr(a):
    return [list(r) for r in zip(*a)]


def mdag(a):
    return [[x.conjugate() for x in r] for r in zip(*a)]


def kron(a, b):
    return [[a[i // len(b)][j // len(b[0])] * b[i % len(b)][j % len(b[0])] for j in range(len(a[0]) * len(b[0]))]
            for i in range(len(a) * len(b))]


def madd(a, b, sa=1, sb=1):
    return [[sa * x + sb * y for x, y in zip(ra, rb)] for ra, rb in zip(a, b)]


def mdev(a, b):
    return max(abs(x - y) for ra, rb in zip(a, b) for x, y in zip(ra, rb))


def minv(a):
    n = len(a)
    m = [list(row) + [complex(1 if i == j else 0) for j in range(n)] for i, row in enumerate(a)]
    for col in range(n):
        piv = max(range(col, n), key=lambda r: abs(m[r][col]))
        m[col], m[piv] = m[piv], m[col]
        p = m[col][col]
        m[col] = [x / p for x in m[col]]
        for r in range(n):
            if r != col:
                fac = m[r][col]
                m[r] = [x - fac * y for x, y in zip(m[r], m[col])]
    return [row[n:] for row in m]


def check_cx():
    """largest deviation of the CX properties listed in Q8"""
    import random
    z2 = [[0j, 0j], [0j, 0j]]
    i2 = [[1 + 0j, 0j], [0j, 1 + 0j]]
    sig = [[[0j, 1 + 0j], [1 + 0j, 0j]], [[0j, -1j], [1j, 0j]], [[1 + 0j, 0j], [0j, -1 + 0j]]]
    blk = lambda a, b, c, d: [ra + rb for ra, rb in zip(a, b)] + [rc + rd for rc, rd in zip(c, d)]
    neg = lambda a: [[-x for x in r] for r in a]
    g0 = blk(z2, i2, i2, z2)
    gs = [blk(z2, sg, neg(sg), z2) for sg in sig]
    gam = [g0] + gs
    gch = mmul(mmul(mmul(g0, gs[0]), gs[1]), gs[2])
    gch = [[1j * x for x in r] for r in gch]
    i4 = [[complex(1 if i == j else 0) for j in range(4)] for i in range(4)]
    cc = [[1j * x for x in r] for r in mmul(gs[1], g0)]
    ci = minv(cc)
    dev = 0.0
    dev = max(dev, mdev(mtr(cc), neg(cc)))
    dev = max(dev, mdev(mmul(mmul(g0, mdag(cc)), g0), neg(ci)))
    for g in gam:
        dev = max(dev, mdev(mmul(mmul(cc, mtr(g)), ci), neg(g)))
    t1 = [[0j, 1 + 0j], [1 + 0j, 0j]]
    t3h = [[0.5 + 0j, 0j], [0j, -0.5 + 0j]]
    cbig, cibig, xbig = kron(cc, i2), kron(ci, i2), kron(i4, t1)
    cx = lambda m8: mmul(mmul(xbig, mmul(mmul(cbig, mtr(m8)), cibig)), xbig)
    for g in gam:
        jv = kron(g, t3h)
        ja = kron(mmul(g, gch), t3h)
        dev = max(dev, mdev(cx(jv), jv), mdev(cx(ja), neg(ja)))
        kin = kron(g, i2)
        dev = max(dev, mdev(cx(kin), neg(kin)))
    pp = [[1 + 0j, 0j], [0j, 0j]]
    pm = [[0j, 0j], [0j, 1 + 0j]]
    sp, sm = kron(i4, pp), kron(i4, pm)
    igch = [[1j * x for x in r] for r in gch]
    pP, pM = kron(igch, pp), kron(igch, pm)
    dev = max(dev, mdev(cx(sp), sm), mdev(cx(sm), sp), mdev(cx(pP), pM), mdev(cx(pM), pP))
    dev = max(dev, mdev(cx(madd(sp, sm)), madd(sp, sm)), mdev(cx(madd(pP, pM)), madd(pP, pM)),
              mdev(cx(madd(pP, pM, 1, -1)), madd(pP, pM, -1, 1)))
    rnd = random.Random(20261205)
    g1, gx = 1.3, 0.01
    v2 = lambda a, b, c, d: -g1 * (a * a + b * b + c * c + d * d) - 2 * gx * (a * c - b * d)   # (S+, P+, S-, P-)
    for _ in range(1000):
        a, b, c, d = (rnd.uniform(-1, 1) for _ in range(4))
        dev = max(dev, abs(v2(a, b, c, d) - v2(c, d, a, b)))
    return dev


# ------------------------------------------------------------------ Q10
def check_algebra():
    """largest deviation of the properties (a), (b), (c) of Q10"""
    import random
    def rot2(a):
        return [[math.cos(a), math.sin(a)], [-math.sin(a), math.cos(a)]]
    def blockdiag(r1, r2):
        z = [[0.0, 0.0], [0.0, 0.0]]
        return [ra + rz for ra, rz in zip(r1, z)] + [rz + rb for rz, rb in zip(z, r2)]
    def mm(a, b):
        return [[sum(a[i][k] * b[k][j] for k in range(len(b))) for j in range(len(b[0]))] for i in range(len(a))]
    def kmat(g1, gx):
        return [[2 * g1, 0, 2 * gx, 0], [0, 2 * g1, 0, -2 * gx], [2 * gx, 0, 2 * g1, 0], [0, -2 * gx, 0, 2 * g1]]
    dev = 0.0
    for i in range(8):
        a = 0.37 * (i + 1)
        ra = blockdiag(rot2(a), rot2(-a))
        r5 = blockdiag(rot2(a), rot2(a))
        for gx, must_commute5 in ((0.013, False), (0.0, True)):
            k = kmat(1.3, gx)
            ca = max(abs(x - y) for r1, r2 in zip(mm(ra, k), mm(k, ra)) for x, y in zip(r1, r2))
            c5 = max(abs(x - y) for r1, r2 in zip(mm(r5, k), mm(k, r5)) for x, y in zip(r1, r2))
            dev = max(dev, ca)
            if must_commute5:
                dev = max(dev, c5)
            elif c5 < 1e-3:
                dev = max(dev, 1.0)          # R_5 must NOT commute when G_x > 0
    rnd = random.Random(5122026)
    for _ in range(1000):
        sp, pp, sm, pm = (rnd.uniform(-1, 1) for _ in range(4))
        b = rnd.uniform(0, math.pi)
        a = rnd.uniform(0, math.pi)
        c2, s2 = math.cos(2 * b), math.sin(2 * b)
        sp5, pp5 = c2 * sp + s2 * pp, -s2 * sp + c2 * pp          # U(1)_5: both planes by 2b
        sm5, pm5 = c2 * sm + s2 * pm, -s2 * sm + c2 * pm
        t1 = lambda u1, u2, u3, u4: u1 * u1 + u2 * u2 + u3 * u3 + u4 * u4
        tx = lambda u1, u2, u3, u4: u1 * u3 - u2 * u4                 # (S+, P+, S-, P-)
        dev = max(dev, abs(t1(sp5, pp5, sm5, pm5) - t1(sp, pp, sm, pm)))
        dev = max(dev, abs(tx(sp5, pp5, sm5, pm5) - (math.cos(4 * b) * tx(sp, pp, sm, pm) + math.sin(4 * b) * (sp * pm + pp * sm))))
        ca, sa = math.cos(a), math.sin(a)
        spa, ppa = ca * sp + sa * pp, -sa * sp + ca * pp               # U(1)_A: (S+,P+) by +a, (S-,P-) by -a
        sma, pma = ca * sm - sa * pm, sa * sm + ca * pm
        dev = max(dev, abs(tx(spa, ppa, sma, pma) - tx(sp, pp, sm, pm)))
    f, g = 0.0662, 0.77
    def lag(dphi, dphip, aa):
        dp, dm = (dphi + dphip) / 2, (dphi - dphip) / 2
        return (f * f / 4) * ((dp + g * aa) ** 2 + (dm - g * aa) ** 2)
    # polarization: coefficient of x_i x_j in a quadratic form q is (q(e_i + e_j) - q(e_i) - q(e_j))/2 for i != j
    q = lambda v: lag(*v)
    e = [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)]
    add = lambda u, v: tuple(x + y for x, y in zip(u, v))
    dev = max(dev, abs(q(e[2]) - g * g * f * f / 2), abs(q(e[0]) - f * f / 8), abs(q(e[1]) - f * f / 8),
              abs(q(add(e[0], e[2])) - q(e[0]) - q(e[2])))
    return dev


# ------------------------------------------------------------------ Q2
def gauss_jordan_inverse(a):
    n = len(a)
    m = [row[:] + [1.0 if i == j else 0.0 for j in range(n)] for i, row in enumerate(a)]
    for col in range(n):
        piv = max(range(col, n), key=lambda r: abs(m[r][col]))
        m[col], m[piv] = m[piv], m[col]
        p = m[col][col]
        m[col] = [x / p for x in m[col]]
        for r in range(n):
            if r != col:
                fac = m[r][col]
                m[r] = [x - fac * y for x, y in zip(m[r], m[col])]
    return [row[n:] for row in m]


def sea_numeric(m, n=2000):
    return (2 / math.pi ** 2) * simpson(lambda k: k * k * (math.sqrt(k * k + m * m) - k), 0.0, 1.0, n)


def energy_q2(m, phip, phim, kinv):
    y = [-m * math.cos(phip), -m * math.sin(phip), -m * math.cos(phim), -m * math.sin(phim)]
    quad = 0.5 * sum(y[i] * kinv[i][j] * y[j] for i in range(4) for j in range(4))
    return quad - sea_numeric(m)


def golden_min(fun, a, b, iters=120):
    r = (math.sqrt(5) - 1) / 2
    c, d = b - r * (b - a), a + r * (b - a)
    fc, fd = fun(c), fun(d)
    for _ in range(iters):
        if fc < fd:
            b, d, fd = d, c, fc
            c = b - r * (b - a)
            fc = fun(c)
        else:
            a, c, fc = c, d, fd
            d = a + r * (b - a)
            fd = fun(d)
    x = 0.5 * (a + b)
    return x, fun(x)


# ------------------------------------------------------------------ Q3
OMEGA_MAT = 0.315


def hub2(f, v0, l, th, y):
    return (OMEGA_MAT * math.exp(-3 * l) + 0.5 * v0 * (1 + math.cos(th))) / (1 - y * y / 6)


def rhs(f, v0, l, th, y):
    h2 = hub2(f, v0, l, th, y)
    dlnh = -0.5 * (3 * OMEGA_MAT * math.exp(-3 * l) / h2 + y * y)
    return y / f, -(3 + dlnh) * y + 1.5 * v0 / f * math.sin(th) / h2


def evolve_trap(f, v0, delta, n):
    """implicit trapezoidal rule from z = 99 to today with n steps; returns the list of (l, theta, y)"""
    l0 = -math.log(100.0)
    h = -l0 / n
    th, y = delta, v0 / (3 * f) * math.sin(delta) / (OMEGA_MAT * math.exp(-3 * l0))
    out = [(l0, th, y)]
    fx, fy = rhs(f, v0, l0, th, y)
    for i in range(1, n + 1):
        l1 = l0 + i * h
        bx, by = th + 0.5 * h * fx, y + 0.5 * h * fy
        x1, y1 = th + h * fx, y + h * fy            # explicit guess
        for _ in range(50):
            gx, gy = rhs(f, v0, l1, x1, y1)
            r0, r1 = x1 - bx - 0.5 * h * gx, y1 - by - 0.5 * h * gy
            ex, ey = 1e-7 * (abs(x1) + 1e-9), 1e-7 * (abs(y1) + 1e-9)
            ax_, ay_ = rhs(f, v0, l1, x1 + ex, y1)
            bx_, by_ = rhs(f, v0, l1, x1, y1 + ey)
            j00 = 1 - 0.5 * h * (ax_ - gx) / ex
            j10 = -0.5 * h * (ay_ - gy) / ex
            j01 = -0.5 * h * (bx_ - gx) / ey
            j11 = 1 - 0.5 * h * (by_ - gy) / ey
            det = j00 * j11 - j01 * j10
            dx, dy = (r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det
            x1, y1 = x1 - dx, y1 - dy
            if abs(dx) <= 1e-14 * (abs(x1) + 1e-14) and abs(dy) <= 1e-14 * (abs(y1) + 1e-14):
                break
        th, y = x1, y1
        fx, fy = rhs(f, v0, l1, th, y)
        out.append((l1, th, y))
    return out


def w_of(f, v0, l, th, y):
    h2 = hub2(f, v0, l, th, y)
    kin, pot = h2 * y * y / 6, 0.5 * v0 * (1 + math.cos(th))
    return (kin - pot) / (kin + pot)


def fit_w(f, v0, tr):
    """least squares w = c0 + c1 (1 - a) on 0.4 <= a <= 1: trapezoidal rule in a (end point a = 0.4 interpolated),
    the moments Int da = 0.6, Int (1-a) da = 0.18, Int (1-a)^2 da = 0.072 exact"""
    pts = [(math.exp(l), w_of(f, v0, l, th, y)) for (l, th, y) in tr]
    sw = sxw = 0.0
    for k in range(1, len(pts)):
        a0, w0 = pts[k - 1]
        a1, w1 = pts[k]
        if a1 <= 0.4:
            continue
        if a0 < 0.4:
            a0, w0 = 0.4, w0 + (0.4 - a0) / (a1 - a0) * (w1 - w0)
        da = a1 - a0
        sw += 0.5 * da * (w0 + w1)
        sxw += 0.5 * da * ((1 - a0) * w0 + (1 - a1) * w1)
    s1, sx, sxx = 0.6, 0.18, 0.072
    det = s1 * sxx - sx * sx
    c1 = (s1 * sxw - sx * sw) / det
    return (sw - c1 * sx) / s1, c1


# ------------------------------------------------------------------ Q4
def eos(hh, g):
    """(eps, P) of a free Fermi gas with g modes at the enthalpy hh = ln(mu/m); units m = 1"""
    if hh <= 0:
        return 0.0, 0.0
    x = math.sqrt(math.expm1(2 * hh))
    if x < 1e-3:
        eps = g / (6 * math.pi ** 2) * x ** 3 * (1 + 0.3 * x * x)
        p = g / (30 * math.pi ** 2) * x ** 5 * (1 - 5 / 14 * x * x)
        return eps, p
    s = math.sqrt(1 + x * x)
    eps = g / (16 * math.pi ** 2) * (x * (2 * x * x + 1) * s - math.asinh(x))
    p = g / (48 * math.pi ** 2) * (x * (2 * x * x - 3) * s + 3 * math.asinh(x))
    return eps, p


def tov_rhs(r, hh, mm, g):
    eps, p = eos(hh, g)
    return -(mm + 4 * math.pi * r ** 3 * p) / (r * (r - 2 * mm)), 4 * math.pi * r * r * eps


def tov_star(hc, g, nper):
    """mass and radius (units M_Pl^3/m^2, M_Pl/m^2) of the star with central enthalpy hc; implicit trapezoidal rule"""
    epsc, pc = eos(hc, g)
    scale = math.sqrt(hc / ((2 * math.pi / 3) * (epsc + 3 * pc)))   # r_s: the central expansion of h reaches 0 there
    dr = scale / nper
    r = 1e-3 * dr
    hh = hc - (2 * math.pi / 3) * (epsc + 3 * pc) * r * r
    mm = (4 * math.pi / 3) * epsc * r ** 3
    fh, fm = tov_rhs(r, hh, mm, g)
    for _ in range(200 * nper):
        r1 = r + dr
        bh, bm = hh + 0.5 * dr * fh, mm + 0.5 * dr * fm
        h1, m1 = hh + dr * fh, mm + dr * fm
        for _ in range(50):
            gh, gm = tov_rhs(r1, h1, m1, g)
            q0, q1 = h1 - bh - 0.5 * dr * gh, m1 - bm - 0.5 * dr * gm
            eh, em = 1e-7 * (abs(h1) + 1e-12), 1e-7 * (abs(m1) + 1e-12)
            ah, am = tov_rhs(r1, h1 + eh, m1, g)
            bh_, bm_ = tov_rhs(r1, h1, m1 + em, g)
            j00 = 1 - 0.5 * dr * (ah - gh) / eh
            j10 = -0.5 * dr * (am - gm) / eh
            j01 = -0.5 * dr * (bh_ - gh) / em
            j11 = 1 - 0.5 * dr * (bm_ - gm) / em
            det = j00 * j11 - j01 * j10
            dh, dm_ = (q0 * j11 - q1 * j01) / det, (j00 * q1 - j10 * q0) / det
            h1, m1 = h1 - dh, m1 - dm_
            if abs(dh) <= 1e-13 * (abs(h1) + 1e-13) and abs(dm_) <= 1e-13 * (abs(m1) + 1e-13):
                break
        if h1 <= 0:
            t = hh / (hh - h1)                          # linear interpolation to the surface h = 0
            return mm + t * (m1 - mm), r + t * dr
        r, hh, mm = r1, h1, m1
        fh, fm = tov_rhs(r, hh, mm, g)
    raise RuntimeError("no surface found")


def tov_star_extrap(hc, g, nper=400):
    a = tov_star(hc, g, nper)
    b = tov_star(hc, g, 2 * nper)
    return (4 * b[0] - a[0]) / 3, (4 * b[1] - a[1]) / 3


def tov_max(g):
    """scan h_c, then golden-section search between the neighbours of the best scanned value; returns
    (h_c, M_max, R, largest scanned mass)"""
    grid = [0.01 * (300.0 ** (i / 59)) for i in range(60)]          # 0.01 ... 3, geometric
    stars = [tov_star_extrap(hc, g) for hc in grid]
    masses = [st[0] for st in stars]
    ib = max(range(60), key=lambda i: masses[i])
    lo, hi = grid[max(ib - 1, 0)], grid[min(ib + 1, 59)]
    best = golden_min(lambda hc: -tov_star_extrap(hc, g)[0], lo, hi, iters=40)
    hc = best[0]
    mass, radius = tov_star_extrap(hc, g)
    tov_max.curve = [(hcg, math.sqrt(math.expm1(2 * hcg)), st[0], st[1]) for hcg, st in zip(grid, stars)]
    return hc, mass, radius, max(masses)


# ------------------------------------------------------------------ Q5
def lane_emden(nidx, nstep=20000, xi_end=12.0):
    """first zero xi_1 and theta'(xi_1) by the implicit trapezoidal rule (series start at xi = 1e-4)"""
    def frhs(xi, th, ps):
        return ps, -max(th, 0.0) ** nidx - 2 * ps / xi
    h = xi_end / nstep
    xi = 1e-4
    th = 1 - xi * xi / 6 + nidx * xi ** 4 / 120
    ps = -xi / 3 + nidx * xi ** 3 / 30
    fa, fb = frhs(xi, th, ps)
    while xi < xi_end:
        x1 = xi + h
        ba, bb = th + 0.5 * h * fa, ps + 0.5 * h * fb
        t1, p1 = th + h * fa, ps + h * fb
        for _ in range(50):
            ga, gb = frhs(x1, t1, p1)
            q0, q1 = t1 - ba - 0.5 * h * ga, p1 - bb - 0.5 * h * gb
            # Jacobian: d(ga)/dt = 0, d(ga)/dp = 1; d(gb)/dt = -n th^(n-1), d(gb)/dp = -2/xi
            dgbt = -nidx * max(t1, 1e-300) ** (nidx - 1) if t1 > 0 else 0.0
            j00, j01 = 1.0, -0.5 * h
            j10, j11 = -0.5 * h * dgbt, 1 + h / x1
            det = j00 * j11 - j01 * j10
            dt, dp = (q0 * j11 - q1 * j01) / det, (j00 * q1 - j10 * q0) / det
            t1, p1 = t1 - dt, p1 - dp
            if abs(dt) < 1e-15 and abs(dp) < 1e-15:
                break
        if t1 <= 0:
            s = th / (th - t1)
            return xi + s * h, ps + s * (p1 - ps)
        xi, th, ps = x1, t1, p1
        fa, fb = frhs(xi, th, ps)
    raise RuntimeError("no zero")


def lane_emden_extrap(nidx):
    a = lane_emden(nidx, 20000)
    b = lane_emden(nidx, 40000)
    return (4 * b[0] - a[0]) / 3, (4 * b[1] - a[1]) / 3


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.normpath(os.path.join(here, "..", ".."))
    rep = os.path.join(root, "reports", "model2v2")

    # ---------------- Q1
    dev1 = 0.0
    for ms in (0.1, 0.2, 0.3, 0.5):
        c = chi5(ms)
        form = 2 * ms * ms * j_closed(ms)
        dev1 = max(dev1, abs(c / form - 1))
        put(f"Q1 m_star = {ms}: chi_5 by Jacobi diagonalization (momentum along axis 1)", c)
        put(f"Q1 m_star = {ms}: 2 m^2 J(m)", form)
    verdict("Q1", dev1 < 1e-7, f"chi_5 from the numerically diagonalized Hamiltonian against 2 m^2 J(m): largest relative deviation {dev1:.3e}")

    # ---------------- Q8
    dev8 = check_cx()
    put("Q8 largest deviation of the CX properties (complex 8 x 8 matrices, floating point)", dev8)
    verdict("Q8", dev8 < 1e-14, f"CX: C^T = -C, g0 C^dagger g0 = -C^-1, C gamma^T C^-1 = -gamma; vector currents even, axial currents odd; S+ <-> S-, P+ <-> P-; S+ + S- even; P+ + P- even; P+ - P- odd; kinetic matrices odd; V2 invariant at 1000 random points: largest deviation {dev8:.1e}")

    # ---------------- Q10
    dev10 = check_algebra()
    put("Q10 largest deviation of the algebra of the potential and of the phases", dev10)
    verdict("Q10", dev10 < 1e-12, f"R_A commutes with K, R_5 only for G_x = 0; G_1 term invariant under U(1)_5, G_x term turns by 4b, invariant under U(1)_A; phases: A^2 coefficient g^2 f^2/2, dPhi^2 and dPhi'^2 coefficients f^2/8, A dPhi coefficient 0: largest deviation {dev10:.1e}")

    # ---------------- Q2
    ms = 0.3
    g1 = 1 / (4 * i_closed(ms))
    eps_ = 1e-3
    gx = eps_ * g1
    kmat = [[2 * g1, 0, 2 * gx, 0], [0, 2 * g1, 0, -2 * gx], [2 * gx, 0, 2 * g1, 0], [0, -2 * gx, 0, 2 * g1]]
    kinv = gauss_jordan_inverse([[float(x) for x in row] for row in kmat])
    v0 = gx * ms * ms / (2 * g1 * g1)
    jj = j_closed(ms)
    # the dependence on Phi only: two splittings of the same Phi at fixed m
    split = max(abs(energy_q2(0.29, ph / 2, ph / 2, kinv) - energy_q2(0.29, ph, 0.0, kinv)) for ph in (0.4, 1.3, 2.9))
    put("Q2 largest difference of E at fixed m for (phi_+, phi_-) = (Phi/2, Phi/2) and (Phi, 0)", split)
    e0 = golden_min(lambda m: energy_q2(m, 0.0, 0.0, kinv), 0.05, 0.6)[1]
    dev2 = 0.0
    dev_first = 0.0
    for i in range(13):
        ph = i * math.pi / 12
        e = golden_min(lambda m: energy_q2(m, ph / 2, ph / 2, kinv), 0.05, 0.6)[1]
        v = e - e0
        second = eps_ ** 2 * math.sin(ph) ** 2 / (8 * g1 * g1 * jj)
        dev2 = max(dev2, abs(v - v0 * (1 - math.cos(ph)) - second) / (2 * v0))
        if i == 6:
            dev_first = (v - v0 * (1 - math.cos(ph))) / second
    put("Q2 m_star = 0.3, G_x/G_1 = 1e-3: largest |V - V_0 (1 - cos Phi) - second-order term| / (2 V_0)", dev2)
    put("Q2 at Phi = pi/2: (V - V_0 (1 - cos Phi)) / second-order term", dev_first)
    verdict("Q2", split < 1e-13 and dev2 < 1e-4 and abs(dev_first - 1) < 0.02,
            f"V(Phi) by numerical inversion of K, Simpson's rule and golden-section search: depends on Phi only ({split:.1e}); equals V_0 (1 - cos Phi) plus the second-order term within {dev2:.2e} of 2 V_0; first-order deviation / second-order term at pi/2 = {dev_first:.5f}")

    # ---------------- Q3
    rows = {}
    f_pl_q3 = 0.5 * 0.3 * math.sqrt(j_closed(0.3)) * math.sqrt(8 * math.pi)   # F of the Planck cutoff, m_star = 0.3
    with open(os.path.join(rep, "dark_rust.tsv")) as fh:
        for line in fh:
            if not line.startswith("B F = ") or ", w today " not in line:
                continue
            key, val = line.rstrip("\n").split("\t")
            head, what = key.split(": ", 1)
            fpart, wpart = head[len("B F = "):].split(", w today ")
            fkey = float(fpart)
            if abs(fkey - f_pl_q3) < 1e-6:
                fkey = f_pl_q3
            rows.setdefault((fkey, float(wpart)), {})[what] = float(val)
    dev3 = 0.0
    dev3fit = 0.0
    wmin = 1.0
    thaw_ok = True
    thaw_worst = -2.0
    fits_ok = True
    for (fval, target), d in sorted(rows.items()):
        delta, v0r = d["delta"], d["v0"]
        n = 16000 if fval < 0.1 else 4000
        ta = evolve_trap(fval, v0r, delta, n)
        tb = evolve_trap(fval, v0r, delta, 2 * n)
        wa_, wb_ = w_of(fval, v0r, *ta[-1]), w_of(fval, v0r, *tb[-1])
        ha_, hb_ = hub2(fval, v0r, *ta[-1]), hub2(fval, v0r, *tb[-1])
        w_today = (4 * wb_ - wa_) / 3
        h2_today = (4 * hb_ - ha_) / 3
        wmin = min(wmin, min(w_of(fval, v0r, l, th, y) for (l, th, y) in tb))
        l3 = -math.log(4.0)                      # redshift 3
        k3 = max(i for i in range(len(tb)) if tb[i][0] <= l3)
        (la, tha, ya), (lb, thb, yb) = tb[k3], tb[k3 + 1]
        wa3, wb3 = w_of(fval, v0r, la, tha, ya), w_of(fval, v0r, lb, thb, yb)
        w_z3 = wa3 + (wb3 - wa3) * (l3 - la) / (lb - la)
        thaw_ok = thaw_ok and w_z3 < -0.95 and w_today > w_z3
        thaw_worst = max(thaw_worst, w_z3)
        a0, a1 = fit_w(fval, v0r, ta)
        b0, b1 = fit_w(fval, v0r, tb)
        c0, c1 = (4 * b0 - a0) / 3, (4 * b1 - a1) / 3
        fits_ok = fits_ok and c0 > -1 and c1 < 0
        dev3 = max(dev3, abs(h2_today - 1), abs(w_today - target))
        dev3fit = max(dev3fit, abs(c0 - d["w0_fit"]), abs(c1 - d["wa_fit"]))
        put(f"Q3 F = {fval:.6f}, w today {target}: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this", f"{h2_today:.10f}  {w_today:.10f}  {c0:.7f}  {c1:.7f}  {d['w0_fit'] - c0:+.2e}  {d['wa_fit'] - c1:+.2e}")
    verdict("Q3", dev3 < 1e-6 and dev3fit < 1e-6,
            f"the 20 solutions of the Rust program integrated again with the implicit trapezoidal rule: h^2 and w today within {dev3:.2e}; fitted w0, wa within {dev3fit:.2e}")

    # ---------------- Q4
    put("Q9 largest w at redshift 3 over the 20 histories", thaw_worst)
    verdict("Q9", thaw_ok and fits_ok, f"all 20 histories thaw: w at redshift 3 below -0.95 (largest {thaw_worst:.6f}) and below w today; all fits have w0 > -1 and wa < 0: {fits_ok}")
    put("Q7 smallest w over all points of the 20 histories", wmin)
    verdict("Q7", wmin >= -1 - 1e-12, f"w >= -1 at every point of the 20 histories: smallest w = {wmin:.15f}")

    # ---------------- Q5 (first, because Q4 uses its constant)
    xi1, dth1 = lane_emden_extrap(1.0)
    ok5 = abs(xi1 - math.pi) < 1e-8 and abs(dth1 + 1 / math.pi) < 1e-8
    put("Q5 n = 1: first zero (exact pi)", xi1)
    put("Q5 n = 1: theta' there (exact -1/pi)", dth1)
    xi32, dth32 = lane_emden_extrap(1.5)
    put("Q5 n = 3/2: first zero xi_1", xi32)
    put("Q5 n = 3/2: theta'(xi_1)", dth32)
    verdict("Q5", ok5, f"Lane-Emden integrator on n = 1: zero {xi1:.12f} (pi = {math.pi:.12f}), slope {dth1:.12f} (-1/pi = {-1/math.pi:.12f})")
    # the polytrope constant for g = 4: M R^3 = C_LE/(G^3 m^8), P = kappa rho^(5/3)/m^(8/3), kappa = (1/5)(6 pi^2/g)^(2/3)
    kappa = 0.2 * (6 * math.pi ** 2 / 4) ** (2 / 3)
    c_le = (2.5 ** 3) * kappa ** 3 * xi32 ** 5 * abs(dth32) / (16 * math.pi ** 2)

    # ---------------- Q4
    hc4, m4, r4, scan4 = tov_max(4)
    with open(os.path.join(rep, "dark_ball_curve_python.tsv"), "w") as fh:
        fh.write("h_c\tk_F/m at the centre\tM (M_Pl^3/m^2)\tR (M_Pl/m^2)\n")
        for row in tov_max.curve:
            fh.write("\t".join(f"{v:.10e}" for v in row) + "\n")
    hc2, m2, r2, scan2 = tov_max(2)
    x4 = math.sqrt(math.expm1(2 * hc4))
    put("Q4 g = 4: central k_F/m at the largest mass", x4)
    put("Q4 g = 4: largest mass of a dark ball, units M_Pl^3/m^2", m4)
    put("Q4 g = 4: its radius, units M_Pl/m^2", r4)
    put("Q4 g = 2: central k_F/m at the largest mass", math.sqrt(math.expm1(2 * hc2)))
    put("Q4 g = 2: largest mass, units M_Pl^3/m^2", m2)
    put("Q4 g = 2: its radius, units M_Pl/m^2", r2)
    ratio = m2 / m4
    md_, rd_ = tov_star_extrap(1e-4, 4)
    dil = md_ * rd_ ** 3 / c_le - 1
    put("Q4 g = 4, h_c = 1e-4: M R^3 / C_LE - 1 (dilute limit)", dil)
    ok4 = abs(ratio / math.sqrt(2) - 1) < 1e-5 and abs(dil) < 1e-3 and m4 >= scan4 * (1 - 1e-12) and m2 >= scan2 * (1 - 1e-12)
    verdict("Q4", ok4, f"M_max(g=2)/M_max(g=4) = {ratio:.8f} against sqrt(2) = {math.sqrt(2):.8f}; dilute limit M R^3/C_LE - 1 = {dil:.2e}; refined maxima not below the scans: {m4 >= scan4 * (1 - 1e-12) and m2 >= scan2 * (1 - 1e-12)}")

    # ---------------- Q6: ordinary units
    hbar_si, e_si, c_si, kb = 1.054571817e-34, 1.602176634e-19, 299792458.0, 8.617333262e-5
    g_si, gm_sun = 6.67430e-11, 1.3271244e20
    au = 149597870700.0
    pc = 648000 * au / math.pi
    mpl_ev = math.sqrt(hbar_si * c_si / g_si) * c_si ** 2 / e_si       # Planck mass in eV
    mbar_ev = mpl_ev / math.sqrt(8 * math.pi)
    ev_kg = e_si / c_si ** 2
    m_sun_ev = gm_sun / g_si / ev_kg
    hbarc_ev_m = hbar_si * c_si / e_si                                   # eV m
    h0_ev = 67.4e3 / (1e6 * pc) * hbar_si / e_si
    rho_crit = 3 * h0_ev ** 2 * mbar_ev ** 2
    om_cdm = 0.120 / 0.674 ** 2
    t_cmb = 2.72548 * kb
    om_gamma = (math.pi ** 2 / 15) * t_cmb ** 4 / rho_crit
    om_rad = om_gamma * (1 + (7 / 8) * (4 / 11) ** (4 / 3) * 3.044)
    put("Q6 Planck mass M_Pl (GeV)", mpl_ev / 1e9)
    put("Q6 reduced Planck mass Mbar (GeV)", mbar_ev / 1e9)
    put("Q6 H_0 (eV)", h0_ev)
    put("Q6 H_0/Mbar", h0_ev / mbar_ev)
    put("Q6 critical density rho_crit (eV^4)", rho_crit)
    put("Q6 dark-energy density (1 - 0.315) rho_crit, fourth root (meV)", 1e3 * ((1 - 0.315) * rho_crit) ** 0.25)
    put("Q6 cold dark matter fraction Omega_cdm = 0.120/0.674^2", om_cdm)
    put("Q6 radiation fraction Omega_rad (photons of 2.72548 K and 3.044 neutrino kinds)", om_rad)
    put("Q6 solar mass (eV)", m_sun_ev)

    # benchmark of the model
    ms = 0.3
    g1 = 1 / (4 * i_closed(ms))
    f = ms * math.sqrt(j_closed(ms))
    f_pl = 0.5 * f * math.sqrt(8 * math.pi)
    put("Q6 benchmark m_star = 0.3: f = m sqrt(J) (cutoff units)", f)
    put("Q6 benchmark: F at which the cutoff is the Planck mass, (f/2) sqrt(8 pi)", f_pl)
    put("Q6 benchmark: largest g_A with M_A = g_A f below 2 m_star", 2 * ms / f)

    # dark energy (Picture P): the rows of the Rust table
    print("\nPicture P (axial mode as dark energy), benchmark m_star = 0.3:")
    for (fval, target), d in sorted(rows.items()):
        kmax = fval / f_pl * mpl_ev
        v0r = d["v0"]
        m5 = d["m_5/H0"] * h0_ev
        gxc = d["G_x/(H0/Mbar)^2 for m_star = 0.3"] * (h0_ev / mbar_ev) ** 2
        tag = f"Q6 P: F = {fval:.6f}, w today {target}"
        put(f"{tag}: cutoff k_max (GeV)", kmax / 1e9)
        put(f"{tag}: dark spinor mass m_star k_max (GeV)", ms * kmax / 1e9)
        put(f"{tag}: zeugon mass for g_A = 1, f k_max (GeV)", f * kmax / 1e9)
        put(f"{tag}: height V_0 = (v0/2) rho_crit, fourth root (meV)", 1e3 * (0.5 * v0r * rho_crit) ** 0.25)
        put(f"{tag}: mass of the axial mode m_5 (eV)", m5)
        put(f"{tag}: G_x in units of 1/k_max^2", gxc)
        put(f"{tag}: chance that a random angle lies within delta of the top, delta/pi", d["delta"] / math.pi)

    # dark radiation
    dn_coef_v = (8 / 7) * (11 / 4) ** (4 / 3)
    dn_coef_5 = (4 / 7) * (11 / 4) ** (4 / 3)
    dn_max = 2.99 + 2 * 0.17 - 3.044
    put("Q6 DeltaNeff allowed at two standard deviations, 2.99 + 2(0.17) - 3.044", dn_max)
    put("Q6 DeltaNeff per xi^4: massless vector boson of U(1)_V (two states)", dn_coef_v)
    put("Q6 largest xi = T_dark/T_photon, vector boson alone", (dn_max / dn_coef_v) ** 0.25)
    put("Q6 largest xi, vector boson and a thermal population of the axial mode (one state)", (dn_max / (dn_coef_v + dn_coef_5)) ** 0.25)

    # fuzzy dark matter (Picture F): the axial mode swinging about its minimum
    gam54 = math.gamma(1.25)
    coef = 4 * gam54 ** 2 / (3 * math.pi) * om_rad ** 0.75
    put("Q6 coefficient (4 Gamma(5/4)^2/(3 pi)) Omega_rad^(3/4)", coef)
    for m5 in (2e-20, 3e-19, 1e-17):
        phi_over = math.sqrt(om_cdm / (coef * math.sqrt(m5 / h0_ev)))
        phi_ev = phi_over * mbar_ev
        kmax = phi_ev / (0.5 * f)                       # starting angle 1
        gx_c = (m5 / kmax) ** 2 * g1 ** 2 * f ** 2 / (2 * ms ** 2)
        tag = f"Q6 F: m_5 = {m5:.0e} eV"
        put(f"{tag}: F_Phi theta_i / Mbar for Omega = Omega_cdm", phi_over)
        put(f"{tag}: F_Phi theta_i (GeV)", phi_ev / 1e9)
        put(f"{tag}: cutoff for theta_i = 1, k_max / M_Pl", kmax / mpl_ev)
        put(f"{tag}: G_x in units of 1/k_max^2 (theta_i = 1)", gx_c)

    # dark spinors as cold dark matter: phase-space estimate, Fermi velocity today
    put("Q6 Lane-Emden constant C_LE (g = 4): M R^3 = C_LE / (G^3 m^8)", c_le)
    m_gal, r_gal = 1e7 * m_sun_ev, 300 * pc / hbarc_ev_m        # illustrative small galaxy, natural units
    gn = 1 / mpl_ev ** 2
    m_bound = (c_le / (gn ** 3 * m_gal * r_gal ** 3)) ** 0.125
    put("Q6 smallest dark spinor mass for which a degenerate ball of 1e7 solar masses fits within 300 pc (keV)", m_bound / 1e3)
    for mds in (0.3e3, 1e3, 1e9, ms * mpl_ev):
        n_dm = om_cdm * rho_crit / mds
        kf = (1.5 * math.pi ** 2 * n_dm) ** (1 / 3)
        put(f"Q6 dark spinor of {mds:.3e} eV at the mean dark-matter density today: Fermi velocity k_F/m", kf / mds)
        put(f"Q6 dark spinor of {mds:.3e} eV: w ~ (k_F/m)^2/5", (kf / mds) ** 2 / 5)
    # a superfluid of bound pairs (dimers) in the illustrative small galaxy: degenerate if n lambda^3 >= 1
    rho_gal = m_gal / (4 * math.pi / 3 * r_gal ** 3)
    v_gal = math.sqrt(gn * m_gal / r_gal)
    m_deg = (rho_gal * (2 * math.pi / v_gal) ** 3) ** 0.25
    put("Q6 illustrative small galaxy: mean density (GeV/cm^3)", rho_gal / 1e9 / (hbarc_ev_m * 100) ** 3)
    put("Q6 illustrative small galaxy: velocity sqrt(G M/R) (units of c)", v_gal)
    put("Q6 largest dimer mass for which a gas of dimers there is degenerate, (rho (2 pi/v)^3)^(1/4) (eV)", m_deg)

    # dimers of the benchmark: binding energies of the spin-zero pair (+)(-) from the two-body table of the Rust program
    with open(os.path.join(rep, "bound_table_rust.tsv")) as fh:
        next(fh)
        for line in fh:
            p = line.rstrip("\n").split("\t")
            if p[1] == "0.3" and p[4] == "(+)(-)" and p[5] == "1S0" and int(p[8]) > 0:
                put(f"Q6 dimer, form {p[0]}, g_A = {p[2]}, g_V = {p[3]}: binding energy / m_star (N = 128)", -float(p[7]) / 0.3)

    # dark balls in ordinary units (the dark spinor of mass m_star k_max)
    for kmax_gev in (1.0, 4.5e5, 4.5e8):
        mds = ms * kmax_gev * 1e9
        mmax = m4 * mpl_ev ** 3 / mds ** 2
        rmax = r4 * mpl_ev / mds ** 2 * hbarc_ev_m
        put(f"Q6 dark ball, k_max = {kmax_gev:.1e} GeV: largest mass (solar masses)", mmax / m_sun_ev)
        put(f"Q6 dark ball, k_max = {kmax_gev:.1e} GeV: its radius (m)", rmax)

    print("ALL CHECKS VERIFIED" if ALL_OK else "SOME CHECKS FAIL")
    OUT.append(("all checks verified (1 = yes)", "1" if ALL_OK else "0"))
    with open(os.path.join(rep, "dark_python.tsv"), "w") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in OUT:
            fh.write(f"{k}\t{v}\n")
    return 0 if ALL_OK else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN model2v2_dark_python -->
Execution record of the program `model2v2_dark_python`:

```
program         model2v2_dark_python
language        Python
command         python3 code/python/model2_dark.py
started (UTC)   2026-12-05T19:40:45Z
run time        6 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    277
output sha256   d8ddbc1de3c6b5c2c721b775da1e79420df7b947d12b56f93e343619720705ca
```

Complete output of this execution (standard output and error output):

~~~~
Q1 m_star = 0.1: chi_5 by Jacobi diagonalization (momentum along axis 1)                                  2.0296515569e-03
Q1 m_star = 0.1: 2 m^2 J(m)                                                                               2.0296515227e-03
Q1 m_star = 0.2: chi_5 by Jacobi diagonalization (momentum along axis 1)                                  5.3978158037e-03
Q1 m_star = 0.2: 2 m^2 J(m)                                                                               5.3978158048e-03
Q1 m_star = 0.3: chi_5 by Jacobi diagonalization (momentum along axis 1)                                  8.7639091714e-03
Q1 m_star = 0.3: 2 m^2 J(m)                                                                               8.7639092008e-03
Q1 m_star = 0.5: chi_5 by Jacobi diagonalization (momentum along axis 1)                                  1.3911608352e-02
Q1 m_star = 0.5: 2 m^2 J(m)                                                                               1.3911608355e-02
check Q1 verified -- chi_5 from the numerically diagonalized Hamiltonian against 2 m^2 J(m): largest relative deviation 1.687e-08
Q8 largest deviation of the CX properties (complex 8 x 8 matrices, floating point)                        8.8817841970e-16
check Q8 verified -- CX: C^T = -C, g0 C^dagger g0 = -C^-1, C gamma^T C^-1 = -gamma; vector currents even, axial currents odd; S+ <-> S-, P+ <-> P-; S+ + S- even; P+ + P- even; P+ - P- odd; kinetic matrices odd; V2 invariant at 1000 random points: largest deviation 8.9e-16
Q10 largest deviation of the algebra of the potential and of the phases                                   8.8817841970e-16
check Q10 verified -- R_A commutes with K, R_5 only for G_x = 0; G_1 term invariant under U(1)_5, G_x term turns by 4b, invariant under U(1)_A; phases: A^2 coefficient g^2 f^2/2, dPhi^2 and dPhi'^2 coefficients f^2/8, A dPhi coefficient 0: largest deviation 8.9e-16
Q2 largest difference of E at fixed m for (phi_+, phi_-) = (Phi/2, Phi/2) and (Phi, 0)                    8.6736173799e-19
Q2 m_star = 0.3, G_x/G_1 = 1e-3: largest |V - V_0 (1 - cos Phi) - second-order term| / (2 V_0)            2.5134054784e-06
Q2 at Phi = pi/2: (V - V_0 (1 - cos Phi)) / second-order term                                             9.9973200205e-01
check Q2 verified -- V(Phi) by numerical inversion of K, Simpson's rule and golden-section search: depends on Phi only (8.7e-19); equals V_0 (1 - cos Phi) plus the second-order term within 2.51e-06 of 2 V_0; first-order deviation / second-order term at pi/2 = 0.99973
Q3 F = 0.050000, w today -0.95: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000003  -0.9500000053  -0.9917958  -0.0200364  +8.28e-10  -2.03e-09
Q3 F = 0.050000, w today -0.9: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000006  -0.9000000103  -0.9835158  -0.0402557  +1.64e-09  -4.01e-09
Q3 F = 0.050000, w today -0.82: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000012  -0.8200000177  -0.9701025  -0.0730060  +2.91e-09  -7.11e-09
Q3 F = 0.050000, w today -0.7: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000023  -0.7000000274  -0.9495730  -0.1231206  +4.74e-09  -1.16e-08
Q3 F = 0.100000, w today -0.95: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000025  -0.9500000213  -0.9839683  -0.0379739  +6.22e-09  -1.48e-08
Q3 F = 0.100000, w today -0.9: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000052  -0.9000000412  -0.9678519  -0.0761469  +1.23e-08  -2.92e-08
Q3 F = 0.100000, w today -0.82: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000099  -0.8200000698  -0.9418774  -0.1376655  +2.15e-08  -5.12e-08
Q3 F = 0.100000, w today -0.7: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000176  -0.7000001053  -0.9024386  -0.2310613  +3.45e-08  -8.20e-08
Q3 F = 0.165930, w today -0.95: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000006  -0.9500000030  -0.9749866  -0.0560785  +1.32e-09  -3.02e-09
Q3 F = 0.165930, w today -0.9: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000013  -0.9000000057  -0.9499618  -0.1122180  +2.59e-09  -5.94e-09
Q3 F = 0.165930, w today -0.82: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000023  -0.8200000097  -0.9098811  -0.2022035  +4.54e-09  -1.04e-08
Q3 F = 0.165930, w today -0.7: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000041  -0.7000000146  -0.8496053  -0.3376778  +7.21e-09  -1.64e-08
Q3 F = 0.340000, w today -0.95: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000001  -0.9500000002  -0.9612959  -0.0739761  +1.23e-10  -2.48e-10
Q3 F = 0.340000, w today -0.9: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000002  -0.9000000004  -0.9228349  -0.1477538  +2.52e-10  -5.07e-10
Q3 F = 0.340000, w today -0.82: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000004  -0.8200000007  -0.8617738  -0.2654143  +4.63e-10  -9.38e-10
Q3 F = 0.340000, w today -0.7: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000006  -0.7000000011  -0.7711837  -0.4411237  +7.80e-10  -1.59e-09
Q3 F = 1.000000, w today -0.95: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000000  -0.9500000000  -0.9523180  -0.0758894  -1.11e-11  +1.98e-11
Q3 F = 1.000000, w today -0.9: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000000  -0.9000000000  -0.9050885  -0.1513410  -1.31e-11  +2.02e-11
Q3 F = 1.000000, w today -0.82: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000000  -0.8200000000  -0.8304399  -0.2711778  +4.78e-13  -1.48e-11
Q3 F = 1.000000, w today -0.7: trapezoidal rule: h^2 today, w today, fitted w0, wa (extrapolated); Rust fit minus this 1.0000000001  -0.7000000001  -0.7205044  -0.4489809  +5.25e-11  -1.33e-10
check Q3 verified -- the 20 solutions of the Rust program integrated again with the implicit trapezoidal rule: h^2 and w today within 1.05e-07; fitted w0, wa within 8.20e-08
Q9 largest w at redshift 3 over the 20 histories                                                         -9.9175452224e-01
check Q9 verified -- all 20 histories thaw: w at redshift 3 below -0.95 (largest -0.991755) and below w today; all fits have w0 > -1 and wa < 0: True
Q7 smallest w over all points of the 20 histories                                                        -1.0000000000e+00
check Q7 verified -- w >= -1 at every point of the 20 histories: smallest w = -1.000000000000000
Q5 n = 1: first zero (exact pi)                                                                           3.1415926568e+00
Q5 n = 1: theta' there (exact -1/pi)                                                                     -3.1830988650e-01
Q5 n = 3/2: first zero xi_1                                                                               3.6537537325e+00
Q5 n = 3/2: theta'(xi_1)                                                                                 -2.0330128244e-01
check Q5 verified -- Lane-Emden integrator on n = 1: zero 3.141592656759 (pi = 3.141592653590), slope -0.318309886505 (-1/pi = -0.318309886184)
Q4 g = 4: central k_F/m at the largest mass                                                               8.3385298587e-01
Q4 g = 4: largest mass of a dark ball, units M_Pl^3/m^2                                                   2.7171576944e-01
Q4 g = 4: its radius, units M_Pl/m^2                                                                      2.3737847400e+00
Q4 g = 2: central k_F/m at the largest mass                                                               8.3385274272e-01
Q4 g = 2: largest mass, units M_Pl^3/m^2                                                                  3.8426412625e-01
Q4 g = 2: its radius, units M_Pl/m^2                                                                      3.3570393604e+00
Q4 g = 4, h_c = 1e-4: M R^3 / C_LE - 1 (dilute limit)                                                    -8.2844874119e-04
check Q4 verified -- M_max(g=2)/M_max(g=4) = 1.41421356 against sqrt(2) = 1.41421356; dilute limit M R^3/C_LE - 1 = -8.28e-04; refined maxima not below the scans: True
Q6 Planck mass M_Pl (GeV)                                                                                 1.2208901282e+19
Q6 reduced Planck mass Mbar (GeV)                                                                         2.4353234593e+18
Q6 H_0 (eV)                                                                                               1.4377226622e-33
Q6 H_0/Mbar                                                                                               5.9036209612e-61
Q6 critical density rho_crit (eV^4)                                                                       3.6777719498e-11
Q6 dark-energy density (1 - 0.315) rho_crit, fourth root (meV)                                            2.2403653229e+00
Q6 cold dark matter fraction Omega_cdm = 0.120/0.674^2                                                    2.6415659203e-01
Q6 radiation fraction Omega_rad (photons of 2.72548 K and 3.044 neutrino kinds)                           9.2068625774e-05
Q6 solar mass (eV)                                                                                        1.1154161350e+66
Q6 benchmark m_star = 0.3: f = m sqrt(J) (cutoff units)                                                   6.6196333738e-02
Q6 benchmark: F at which the cutoff is the Planck mass, (f/2) sqrt(8 pi)                                  1.6592960183e-01
Q6 benchmark: largest g_A with M_A = g_A f below 2 m_star                                                 9.0639460846e+00

Picture P (axial mode as dark energy), benchmark m_star = 0.3:
Q6 P: F = 0.050000, w today -0.95: cutoff k_max (GeV)                                                     3.6789400890e+18
Q6 P: F = 0.050000, w today -0.95: dark spinor mass m_star k_max (GeV)                                    1.1036820267e+18
Q6 P: F = 0.050000, w today -0.95: zeugon mass for g_A = 1, f k_max (GeV)                                 2.4353234593e+17
Q6 P: F = 0.050000, w today -0.95: height V_0 = (v0/2) rho_crit, fourth root (meV)                        1.8858264567e+00
Q6 P: F = 0.050000, w today -0.95: mass of the axial mode m_5 (eV)                                        2.9206316812e-32
Q6 P: F = 0.050000, w today -0.95: G_x in units of 1/k_max^2                                              1.9685103813e-118
Q6 P: F = 0.050000, w today -0.95: chance that a random angle lies within delta of the top, delta/pi      2.0966999116e-08
Q6 P: F = 0.050000, w today -0.9: cutoff k_max (GeV)                                                      3.6789400890e+18
Q6 P: F = 0.050000, w today -0.9: dark spinor mass m_star k_max (GeV)                                     1.1036820267e+18
Q6 P: F = 0.050000, w today -0.9: zeugon mass for g_A = 1, f k_max (GeV)                                  2.4353234593e+17
Q6 P: F = 0.050000, w today -0.9: height V_0 = (v0/2) rho_crit, fourth root (meV)                         1.8877580876e+00
Q6 P: F = 0.050000, w today -0.9: mass of the axial mode m_5 (eV)                                         2.9266178862e-32
Q6 P: F = 0.050000, w today -0.9: G_x in units of 1/k_max^2                                               1.9765880742e-118
Q6 P: F = 0.050000, w today -0.9: chance that a random angle lies within delta of the top, delta/pi       2.9056902952e-08
Q6 P: F = 0.050000, w today -0.82: cutoff k_max (GeV)                                                     3.6789400890e+18
Q6 P: F = 0.050000, w today -0.82: dark spinor mass m_star k_max (GeV)                                    1.1036820267e+18
Q6 P: F = 0.050000, w today -0.82: zeugon mass for g_A = 1, f k_max (GeV)                                 2.4353234593e+17
Q6 P: F = 0.050000, w today -0.82: height V_0 = (v0/2) rho_crit, fourth root (meV)                        1.8908930919e+00
Q6 P: F = 0.050000, w today -0.82: mass of the axial mode m_5 (eV)                                        2.9363464399e-32
Q6 P: F = 0.050000, w today -0.82: G_x in units of 1/k_max^2                                              1.9897509159e-118
Q6 P: F = 0.050000, w today -0.82: chance that a random angle lies within delta of the top, delta/pi      3.7726994096e-08
Q6 P: F = 0.050000, w today -0.7: cutoff k_max (GeV)                                                      3.6789400890e+18
Q6 P: F = 0.050000, w today -0.7: dark spinor mass m_star k_max (GeV)                                     1.1036820267e+18
Q6 P: F = 0.050000, w today -0.7: zeugon mass for g_A = 1, f k_max (GeV)                                  2.4353234593e+17
Q6 P: F = 0.050000, w today -0.7: height V_0 = (v0/2) rho_crit, fourth root (meV)                         1.8957054245e+00
Q6 P: F = 0.050000, w today -0.7: mass of the axial mode m_5 (eV)                                         2.9513114921e-32
Q6 P: F = 0.050000, w today -0.7: G_x in units of 1/k_max^2                                               2.0100840785e-118
Q6 P: F = 0.050000, w today -0.7: chance that a random angle lies within delta of the top, delta/pi       4.6329348151e-08
Q6 P: F = 0.100000, w today -0.95: cutoff k_max (GeV)                                                     7.3578801780e+18
Q6 P: F = 0.100000, w today -0.95: dark spinor mass m_star k_max (GeV)                                    2.2073640534e+18
Q6 P: F = 0.100000, w today -0.95: zeugon mass for g_A = 1, f k_max (GeV)                                 4.8706469187e+17
Q6 P: F = 0.100000, w today -0.95: height V_0 = (v0/2) rho_crit, fourth root (meV)                        1.8880950049e+00
Q6 P: F = 0.100000, w today -0.95: mass of the axial mode m_5 (eV)                                        1.4638313174e-32
Q6 P: F = 0.100000, w today -0.95: G_x in units of 1/k_max^2                                              1.2362497106e-119
Q6 P: F = 0.100000, w today -0.95: chance that a random angle lies within delta of the top, delta/pi      1.6840973170e-04
Q6 P: F = 0.100000, w today -0.9: cutoff k_max (GeV)                                                      7.3578801780e+18
Q6 P: F = 0.100000, w today -0.9: dark spinor mass m_star k_max (GeV)                                     2.2073640534e+18
Q6 P: F = 0.100000, w today -0.9: zeugon mass for g_A = 1, f k_max (GeV)                                  4.8706469187e+17
Q6 P: F = 0.100000, w today -0.9: height V_0 = (v0/2) rho_crit, fourth root (meV)                         1.8923067596e+00
Q6 P: F = 0.100000, w today -0.9: mass of the axial mode m_5 (eV)                                         1.4703693091e-32
Q6 P: F = 0.100000, w today -0.9: G_x in units of 1/k_max^2                                               1.2473174343e-119
Q6 P: F = 0.100000, w today -0.9: chance that a random angle lies within delta of the top, delta/pi       2.3304754530e-04
Q6 P: F = 0.100000, w today -0.82: cutoff k_max (GeV)                                                     7.3578801780e+18
Q6 P: F = 0.100000, w today -0.82: dark spinor mass m_star k_max (GeV)                                    2.2073640534e+18
Q6 P: F = 0.100000, w today -0.82: zeugon mass for g_A = 1, f k_max (GeV)                                 4.8706469187e+17
Q6 P: F = 0.100000, w today -0.82: height V_0 = (v0/2) rho_crit, fourth root (meV)                        1.8991158548e+00
Q6 P: F = 0.100000, w today -0.82: mass of the axial mode m_5 (eV)                                        1.4809700190e-32
Q6 P: F = 0.100000, w today -0.82: G_x in units of 1/k_max^2                                              1.2653674767e-119
Q6 P: F = 0.100000, w today -0.82: chance that a random angle lies within delta of the top, delta/pi      3.0191711777e-04
Q6 P: F = 0.100000, w today -0.7: cutoff k_max (GeV)                                                      7.3578801780e+18
Q6 P: F = 0.100000, w today -0.7: dark spinor mass m_star k_max (GeV)                                     2.2073640534e+18
Q6 P: F = 0.100000, w today -0.7: zeugon mass for g_A = 1, f k_max (GeV)                                  4.8706469187e+17
Q6 P: F = 0.100000, w today -0.7: height V_0 = (v0/2) rho_crit, fourth root (meV)                         1.9095054744e+00
Q6 P: F = 0.100000, w today -0.7: mass of the axial mode m_5 (eV)                                         1.4972184261e-32
Q6 P: F = 0.100000, w today -0.7: G_x in units of 1/k_max^2                                               1.2932856566e-119
Q6 P: F = 0.100000, w today -0.7: chance that a random angle lies within delta of the top, delta/pi       3.6964821721e-04
Q6 P: F = 0.165930, w today -0.95: cutoff k_max (GeV)                                                     1.2208901282e+19
Q6 P: F = 0.165930, w today -0.95: dark spinor mass m_star k_max (GeV)                                    3.6626703846e+18
Q6 P: F = 0.165930, w today -0.95: zeugon mass for g_A = 1, f k_max (GeV)                                 8.0818450385e+17
Q6 P: F = 0.165930, w today -0.95: height V_0 = (v0/2) rho_crit, fourth root (meV)                        1.8917561890e+00
Q6 P: F = 0.165930, w today -0.95: mass of the axial mode m_5 (eV)                                        8.8562486946e-33
Q6 P: F = 0.165930, w today -0.95: G_x in units of 1/k_max^2                                              1.6435238075e-120
Q6 P: F = 0.165930, w today -0.95: chance that a random angle lies within delta of the top, delta/pi      5.0012432759e-03
Q6 P: F = 0.165930, w today -0.9: cutoff k_max (GeV)                                                      1.2208901282e+19
Q6 P: F = 0.165930, w today -0.9: dark spinor mass m_star k_max (GeV)                                     3.6626703846e+18
Q6 P: F = 0.165930, w today -0.9: zeugon mass for g_A = 1, f k_max (GeV)                                  8.0818450385e+17
Q6 P: F = 0.165930, w today -0.9: height V_0 = (v0/2) rho_crit, fourth root (meV)                         1.8996140514e+00
Q6 P: F = 0.165930, w today -0.9: mass of the axial mode m_5 (eV)                                         8.9299745960e-33
Q6 P: F = 0.165930, w today -0.9: G_x in units of 1/k_max^2                                               1.6710014978e-120
Q6 P: F = 0.165930, w today -0.9: chance that a random angle lies within delta of the top, delta/pi       6.9049149135e-03
Q6 P: F = 0.165930, w today -0.82: cutoff k_max (GeV)                                                     1.2208901282e+19
Q6 P: F = 0.165930, w today -0.82: dark spinor mass m_star k_max (GeV)                                    3.6626703846e+18
Q6 P: F = 0.165930, w today -0.82: zeugon mass for g_A = 1, f k_max (GeV)                                 8.0818450385e+17
Q6 P: F = 0.165930, w today -0.82: height V_0 = (v0/2) rho_crit, fourth root (meV)                        1.9122292724e+00
Q6 P: F = 0.165930, w today -0.82: mass of the axial mode m_5 (eV)                                        9.0489752598e-33
Q6 P: F = 0.165930, w today -0.82: G_x in units of 1/k_max^2                                              1.7158337026e-120
Q6 P: F = 0.165930, w today -0.82: chance that a random angle lies within delta of the top, delta/pi      8.9148523816e-03
Q6 P: F = 0.165930, w today -0.7: cutoff k_max (GeV)                                                      1.2208901282e+19
Q6 P: F = 0.165930, w today -0.7: dark spinor mass m_star k_max (GeV)                                     3.6626703846e+18
Q6 P: F = 0.165930, w today -0.7: zeugon mass for g_A = 1, f k_max (GeV)                                  8.0818450385e+17
Q6 P: F = 0.165930, w today -0.7: height V_0 = (v0/2) rho_crit, fourth root (meV)                         1.9312764857e+00
Q6 P: F = 0.165930, w today -0.7: mass of the axial mode m_5 (eV)                                         9.2301419949e-33
Q6 P: F = 0.165930, w today -0.7: G_x in units of 1/k_max^2                                               1.7852258086e-120
Q6 P: F = 0.165930, w today -0.7: chance that a random angle lies within delta of the top, delta/pi       1.0865047970e-02
Q6 P: F = 0.340000, w today -0.95: cutoff k_max (GeV)                                                     2.5016792605e+19
Q6 P: F = 0.340000, w today -0.95: dark spinor mass m_star k_max (GeV)                                    7.5050377815e+18
Q6 P: F = 0.340000, w today -0.95: zeugon mass for g_A = 1, f k_max (GeV)                                 1.6560199523e+18
Q6 P: F = 0.340000, w today -0.95: height V_0 = (v0/2) rho_crit, fourth root (meV)                        1.9063064389e+00
Q6 P: F = 0.340000, w today -0.95: mass of the axial mode m_5 (eV)                                        4.3888411296e-33
Q6 P: F = 0.340000, w today -0.95: G_x in units of 1/k_max^2                                              9.6131566815e-122
Q6 P: F = 0.340000, w today -0.95: chance that a random angle lies within delta of the top, delta/pi      5.9405251777e-02
Q6 P: F = 0.340000, w today -0.9: cutoff k_max (GeV)                                                      2.5016792605e+19
Q6 P: F = 0.340000, w today -0.9: dark spinor mass m_star k_max (GeV)                                     7.5050377815e+18
Q6 P: F = 0.340000, w today -0.9: zeugon mass for g_A = 1, f k_max (GeV)                                  1.6560199523e+18
Q6 P: F = 0.340000, w today -0.9: height V_0 = (v0/2) rho_crit, fourth root (meV)                         1.9281987422e+00
Q6 P: F = 0.340000, w today -0.9: mass of the axial mode m_5 (eV)                                         4.4902241474e-33
Q6 P: F = 0.340000, w today -0.9: G_x in units of 1/k_max^2                                               1.0062417727e-121
Q6 P: F = 0.340000, w today -0.9: chance that a random angle lies within delta of the top, delta/pi       8.1386379786e-02
Q6 P: F = 0.340000, w today -0.82: cutoff k_max (GeV)                                                     2.5016792605e+19
Q6 P: F = 0.340000, w today -0.82: dark spinor mass m_star k_max (GeV)                                    7.5050377815e+18
Q6 P: F = 0.340000, w today -0.82: zeugon mass for g_A = 1, f k_max (GeV)                                 1.6560199523e+18
Q6 P: F = 0.340000, w today -0.82: height V_0 = (v0/2) rho_crit, fourth root (meV)                        1.9623044589e+00
Q6 P: F = 0.340000, w today -0.82: mass of the axial mode m_5 (eV)                                        4.6504739076e-33
Q6 P: F = 0.340000, w today -0.82: G_x in units of 1/k_max^2                                              1.0793460944e-121
Q6 P: F = 0.340000, w today -0.82: chance that a random angle lies within delta of the top, delta/pi      1.0391737941e-01
Q6 P: F = 0.340000, w today -0.7: cutoff k_max (GeV)                                                      2.5016792605e+19
Q6 P: F = 0.340000, w today -0.7: dark spinor mass m_star k_max (GeV)                                     7.5050377815e+18
Q6 P: F = 0.340000, w today -0.7: zeugon mass for g_A = 1, f k_max (GeV)                                  1.6560199523e+18
Q6 P: F = 0.340000, w today -0.7: height V_0 = (v0/2) rho_crit, fourth root (meV)                         2.0116575154e+00
Q6 P: F = 0.340000, w today -0.7: mass of the axial mode m_5 (eV)                                         4.8873396161e-33
Q6 P: F = 0.340000, w today -0.7: G_x in units of 1/k_max^2                                               1.1920962939e-121
Q6 P: F = 0.340000, w today -0.7: chance that a random angle lies within delta of the top, delta/pi       1.2488576582e-01
Q6 P: F = 1.000000, w today -0.95: cutoff k_max (GeV)                                                     7.3578801780e+19
Q6 P: F = 1.000000, w today -0.95: dark spinor mass m_star k_max (GeV)                                    2.2073640534e+19
Q6 P: F = 1.000000, w today -0.95: zeugon mass for g_A = 1, f k_max (GeV)                                 4.8706469187e+18
Q6 P: F = 1.000000, w today -0.95: height V_0 = (v0/2) rho_crit, fourth root (meV)                        2.0303537234e+00
Q6 P: F = 1.000000, w today -0.95: mass of the axial mode m_5 (eV)                                        1.6927263712e-33
Q6 P: F = 1.000000, w today -0.95: G_x in units of 1/k_max^2                                              1.6530944004e-123
Q6 P: F = 1.000000, w today -0.95: chance that a random angle lies within delta of the top, delta/pi      3.0231238421e-01
Q6 P: F = 1.000000, w today -0.9: cutoff k_max (GeV)                                                      7.3578801780e+19
Q6 P: F = 1.000000, w today -0.9: dark spinor mass m_star k_max (GeV)                                     2.2073640534e+19
Q6 P: F = 1.000000, w today -0.9: zeugon mass for g_A = 1, f k_max (GeV)                                  4.8706469187e+18
Q6 P: F = 1.000000, w today -0.9: height V_0 = (v0/2) rho_crit, fourth root (meV)                         2.1512335452e+00
Q6 P: F = 1.000000, w today -0.9: mass of the axial mode m_5 (eV)                                         1.9002838200e-33
Q6 P: F = 1.000000, w today -0.9: G_x in units of 1/k_max^2                                               2.0833444284e-123
Q6 P: F = 1.000000, w today -0.9: chance that a random angle lies within delta of the top, delta/pi       3.9017382788e-01
Q6 P: F = 1.000000, w today -0.82: cutoff k_max (GeV)                                                     7.3578801780e+19
Q6 P: F = 1.000000, w today -0.82: dark spinor mass m_star k_max (GeV)                                    2.2073640534e+19
Q6 P: F = 1.000000, w today -0.82: zeugon mass for g_A = 1, f k_max (GeV)                                 4.8706469187e+18
Q6 P: F = 1.000000, w today -0.82: height V_0 = (v0/2) rho_crit, fourth root (meV)                        2.3116793549e+00
Q6 P: F = 1.000000, w today -0.82: mass of the axial mode m_5 (eV)                                        2.1943128004e-33
Q6 P: F = 1.000000, w today -0.82: G_x in units of 1/k_max^2                                              2.7779294216e-123
Q6 P: F = 1.000000, w today -0.82: chance that a random angle lies within delta of the top, delta/pi      4.6492062041e-01
Q6 P: F = 1.000000, w today -0.7: cutoff k_max (GeV)                                                      7.3578801780e+19
Q6 P: F = 1.000000, w today -0.7: dark spinor mass m_star k_max (GeV)                                     2.2073640534e+19
Q6 P: F = 1.000000, w today -0.7: zeugon mass for g_A = 1, f k_max (GeV)                                  4.8706469187e+18
Q6 P: F = 1.000000, w today -0.7: height V_0 = (v0/2) rho_crit, fourth root (meV)                         2.5061485650e+00
Q6 P: F = 1.000000, w today -0.7: mass of the axial mode m_5 (eV)                                         2.5790334362e-33
Q6 P: F = 1.000000, w today -0.7: G_x in units of 1/k_max^2                                               3.8374089108e-123
Q6 P: F = 1.000000, w today -0.7: chance that a random angle lies within delta of the top, delta/pi       5.2198646168e-01
Q6 DeltaNeff allowed at two standard deviations, 2.99 + 2(0.17) - 3.044                                   2.8600000000e-01
Q6 DeltaNeff per xi^4: massless vector boson of U(1)_V (two states)                                       4.4032046625e+00
Q6 largest xi = T_dark/T_photon, vector boson alone                                                       5.0483480649e-01
Q6 largest xi, vector boson and a thermal population of the axial mode (one state)                        4.5616974263e-01
Q6 coefficient (4 Gamma(5/4)^2/(3 pi)) Omega_rad^(3/4)                                                    3.2772892769e-04
Q6 F: m_5 = 2e-20 eV: F_Phi theta_i / Mbar for Omega = Omega_cdm                                          1.4700585038e-02
Q6 F: m_5 = 2e-20 eV: F_Phi theta_i (GeV)                                                                 3.5800679608e+16
Q6 F: m_5 = 2e-20 eV: cutoff for theta_i = 1, k_max / M_Pl                                                8.8595313169e-02
Q6 F: m_5 = 2e-20 eV: G_x in units of 1/k_max^2 (theta_i = 1)                                             1.0678614001e-93
Q6 F: m_5 = 3e-19 eV: F_Phi theta_i / Mbar for Omega = Omega_cdm                                          7.4698486747e-03
Q6 F: m_5 = 3e-19 eV: F_Phi theta_i (GeV)                                                                 1.8191497715e+16
Q6 F: m_5 = 3e-19 eV: cutoff for theta_i = 1, k_max / M_Pl                                                4.5018179954e-02
Q6 F: m_5 = 3e-19 eV: G_x in units of 1/k_max^2 (theta_i = 1)                                             9.3055711923e-91
Q6 F: m_5 = 1e-17 eV: F_Phi theta_i / Mbar for Omega = Omega_cdm                                          3.1087952349e-03
Q6 F: m_5 = 1e-17 eV: F_Phi theta_i (GeV)                                                                 7.5709219659e+15
Q6 F: m_5 = 1e-17 eV: cutoff for theta_i = 1, k_max / M_Pl                                                1.8735627644e-02
Q6 F: m_5 = 1e-17 eV: G_x in units of 1/k_max^2 (theta_i = 1)                                             5.9695267031e-87
Q6 Lane-Emden constant C_LE (g = 4): M R^3 = C_LE / (G^3 m^8)                                             2.2967238070e+01
Q6 smallest dark spinor mass for which a degenerate ball of 1e7 solar masses fits within 300 pc (keV)     3.0025096999e-01
Q6 dark spinor of 3.000e+02 eV at the mean dark-matter density today: Fermi velocity k_F/m                2.6088598248e-07
Q6 dark spinor of 3.000e+02 eV: w ~ (k_F/m)^2/5                                                           1.3612299171e-14
Q6 dark spinor of 1.000e+03 eV at the mean dark-matter density today: Fermi velocity k_F/m                5.2393701866e-08
Q6 dark spinor of 1.000e+03 eV: w ~ (k_F/m)^2/5                                                           5.4901999904e-16
Q6 dark spinor of 1.000e+09 eV at the mean dark-matter density today: Fermi velocity k_F/m                5.2393701866e-16
Q6 dark spinor of 1.000e+09 eV: w ~ (k_F/m)^2/5                                                           5.4901999904e-32
Q6 dark spinor of 3.663e+27 eV at the mean dark-matter density today: Fermi velocity k_F/m                9.2800140842e-41
Q6 dark spinor of 3.663e+27 eV: w ~ (k_F/m)^2/5                                                           1.7223732280e-81
Q6 illustrative small galaxy: mean density (GeV/cm^3)                                                     3.3568575595e+00
Q6 illustrative small galaxy: velocity sqrt(G M/R) (units of c)                                           3.9939186445e-05
Q6 largest dimer mass for which a gas of dimers there is degenerate, (rho (2 pi/v)^3)^(1/4) (eV)          5.6293541497e+02
Q6 dimer, form A, g_A = 4, g_V = 0: binding energy / m_star (N = 128)                                     8.2883652993e-04
Q6 dimer, form A, g_A = 0.25, g_V = 0.5: binding energy / m_star (N = 128)                                6.3127903640e-06
Q6 dimer, form A, g_A = 0.5, g_V = 0.5: binding energy / m_star (N = 128)                                 6.3288831380e-06
Q6 dimer, form A, g_A = 1, g_V = 0.5: binding energy / m_star (N = 128)                                   6.3627683543e-06
Q6 dimer, form A, g_A = 2, g_V = 0.5: binding energy / m_star (N = 128)                                   6.4913730903e-06
Q6 dimer, form A, g_A = 4, g_V = 0.5: binding energy / m_star (N = 128)                                   2.1204626521e-03
Q6 dimer, form B, g_A = 0.25, g_V = 0.5: binding energy / m_star (N = 128)                                6.2693735780e-06
Q6 dimer, form B, g_A = 0.5, g_V = 0.5: binding energy / m_star (N = 128)                                 6.2791348553e-06
Q6 dimer, form B, g_A = 1, g_V = 0.5: binding energy / m_star (N = 128)                                   6.2949086447e-06
Q6 dimer, form B, g_A = 2, g_V = 0.5: binding energy / m_star (N = 128)                                   6.3363963017e-06
Q6 dimer, form B, g_A = 4, g_V = 0.5: binding energy / m_star (N = 128)                                   6.7016594743e-06
Q6 dimer, form A, g_A = 0.25, g_V = 1: binding energy / m_star (N = 128)                                  1.0692128654e-04
Q6 dimer, form A, g_A = 0.5, g_V = 1: binding energy / m_star (N = 128)                                   1.0861979926e-04
Q6 dimer, form A, g_A = 1, g_V = 1: binding energy / m_star (N = 128)                                     1.1201148776e-04
Q6 dimer, form A, g_A = 2, g_V = 1: binding energy / m_star (N = 128)                                     1.2664172318e-04
Q6 dimer, form A, g_A = 4, g_V = 1: binding energy / m_star (N = 128)                                     7.8313675943e-03
Q6 dimer, form B, g_A = 0.25, g_V = 1: binding energy / m_star (N = 128)                                  1.0355871622e-04
Q6 dimer, form B, g_A = 0.5, g_V = 1: binding energy / m_star (N = 128)                                   1.0463433912e-04
Q6 dimer, form B, g_A = 1, g_V = 1: binding energy / m_star (N = 128)                                     1.0618134608e-04
Q6 dimer, form B, g_A = 2, g_V = 1: binding energy / m_star (N = 128)                                     1.0994053065e-04
Q6 dimer, form B, g_A = 4, g_V = 1: binding energy / m_star (N = 128)                                     1.6544926402e-04
Q6 dimer, form A, g_A = 0.25, g_V = 2: binding energy / m_star (N = 128)                                  2.2333692155e-03
Q6 dimer, form A, g_A = 0.5, g_V = 2: binding energy / m_star (N = 128)                                   2.3821906351e-03
Q6 dimer, form A, g_A = 1, g_V = 2: binding energy / m_star (N = 128)                                     2.8260589553e-03
Q6 dimer, form A, g_A = 2, g_V = 2: binding energy / m_star (N = 128)                                     5.3366651123e-03
Q6 dimer, form A, g_A = 4, g_V = 2: binding energy / m_star (N = 128)                                     4.8629423723e-02
Q6 dimer, form B, g_A = 0.25, g_V = 2: binding energy / m_star (N = 128)                                  1.8364846257e-03
Q6 dimer, form B, g_A = 0.5, g_V = 2: binding energy / m_star (N = 128)                                   1.9074854500e-03
Q6 dimer, form B, g_A = 1, g_V = 2: binding energy / m_star (N = 128)                                     2.0584955119e-03
Q6 dimer, form B, g_A = 2, g_V = 2: binding energy / m_star (N = 128)                                     2.5299864542e-03
Q6 dimer, form B, g_A = 4, g_V = 2: binding energy / m_star (N = 128)                                     1.0996059748e-02
Q6 dark ball, k_max = 1.0e+00 GeV: largest mass (solar masses)                                            4.9256682550e+00
Q6 dark ball, k_max = 1.0e+00 GeV: its radius (m)                                                         6.3542145744e+04
Q6 dark ball, k_max = 4.5e+05 GeV: largest mass (solar masses)                                            2.4324287679e-11
Q6 dark ball, k_max = 4.5e+05 GeV: its radius (m)                                                         3.1378837404e-07
Q6 dark ball, k_max = 4.5e+08 GeV: largest mass (solar masses)                                            2.4324287679e-17
Q6 dark ball, k_max = 4.5e+08 GeV: its radius (m)                                                         3.1378837404e-13
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

### A.3 The Wolfram program `check_model2v2_dark.wls`

<!-- GQ:FILE code/wolfram/check_model2v2_dark.wls -->
File `code/wolfram/check_model2v2_dark.wls`:

```
lines    224
bytes    17956
sha256   b1464e93d385e23abae1a7cb69b9cfdce5eca4ef2bb70c6662adea8ddacad43b
```

~~~~
(* ::Package:: *)
(* Hard rule A4 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by
   the wolframscript of /Applications/WolframScript.app.  Start it ONLY with:
       code/scripts/wolfram_run.sh code/wolfram/check_model2v2_dark.wls
   Never start it with the bare command "wolframscript".  (No "#!" first line, so that it cannot be started as a
   command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_model2v2_dark.wls  --  PROJECT gq, second model, version 2 of the potential: the exact algebra behind the
   light axial mode, the symmetry that keeps the zeugon stable, and the formulas used for dark matter and dark
   energy.

   THE MODEL.  The dark spinor Psi has eight anticommuting components: two members (+) and (-), each a four-component
   Dirac field (Dirac index slower, member index faster).  Gauge group U(1)_V x U(1)_A, generators
   T_V = 1_4 (x) tau_3/2 and T_A = gammaCh (x) tau_3/2.  Bilinears of one member: S_pm = Psibar Pi_pm Psi,
   P_pm = Psibar i gammaCh Pi_pm Psi, with Pi_+ = 1_4 (x) diag(1,0), Pi_- = 1_4 (x) diag(0,1).  Potential (version 2):
       V2 = -G_1 [ S_+^2 + P_+^2 + S_-^2 + P_-^2 ] - 2 G_x [ S_+ S_- - P_+ P_- ].
   CONVENTIONS: chiral basis, gamma^0 = [[0,1],[1,0]] (2x2 blocks), gamma^j = [[0,sigma_j],[-sigma_j,0]],
   gammaCh = i g0 g1 g2 g3 = diag(-1,-1,1,1); alpha_j = gamma^0 gamma^j, beta = gamma^0; Psibar = Psi^dagger gamma^0;
   a bilinear Psibar M Psi is written by its matrix M.  Units of the momentum cutoff k_max = 1.

   CHECKS (each prints "verified" or "FAILS"; the table reports/model2v2/dark_wolfram.tsv records them)
     MD1  the potential as a quadratic form: V2 = -(1/2) X.K.X with X = (S+, P+, S-, P-) and
              K = [[2G1, 0, 2Gx, 0], [0, 2G1, 0, -2Gx], [2Gx, 0, 2G1, 0], [0, -2Gx, 0, 2G1]];
          for the mass fields Y = -m (Cos[f+], Sin[f+], Cos[f-], Sin[f-]) of the Hubbard-Stratonovich transformation
              (1/2) Y.K^-1.Y = m^2 (G1 - Gx Cos[f+ + f-]) / (2 (G1^2 - Gx^2));
          K commutes with the rotation of U(1)_A (the planes (S+,P+) and (S-,P-) turned by opposite angles) and,
          unless Gx = 0, not with that of U(1)_5 (both turned by the same angle); the mass term of a member,
          Y_S S + Y_P P = -m Psibar (Cos[f] + i gammaCh Sin[f]) Psi, is -m Psibar Exp[i f gammaCh] Psi; and the
          spectrum does not depend on the phase: Det[gamma.k - m Exp[i f gammaCh]] = (k^2 - m^2)^2.
     MD2  the chiral chemical potential: the one-particle Hamiltonian h = alpha.k + beta m - mu5 gammaCh has
              Det[E - h] = (E^2 - m^2 - (|k| + mu5)^2) (E^2 - m^2 - (|k| - mu5)^2)
          (k along the third axis and along (2,3,6)/7); and the substitution Psi = U chi, U = Exp[-i phi gammaCh/2]:
          Ubar.(m Exp[i phi gammaCh]).U = m, Ubar.gamma^mu.U = gamma^mu, Ubar.gamma^mu.dU/dphi = -(i/2) gamma^mu gammaCh
          (Ubar = gamma^0 U^dagger gamma^0), so that Psibar (i gamma.d - m Exp[i phi gammaCh]) Psi
          = chibar (i gamma.d - m) chi + (1/2)(d_mu phi) chibar gamma^mu gammaCh chi: a phase turning in time acts
          as the chiral chemical potential mu5 = (d phi/dt)/2.
     MD3  the integrals: chi5 = -d^2 Omega/d mu5^2 at mu5 = 0 for Omega(mu5) = -(1/(2 Pi^2)) Int_0^1 k^2
          [Sqrt[m^2 + (k + mu5)^2] + Sqrt[m^2 + (k - mu5)^2]] dk equals (m^2/Pi^2) (ArcSinh[1/m] - 1/Sqrt[1 + m^2])
          = 2 m^2 J(m); I'(m) = -m J(m) with I(m) = (Sqrt[1+m^2] - m^2 ArcSinh[1/m])/(4 Pi^2) and
          J(m) = (ArcSinh[1/m] - 1/Sqrt[1+m^2])/(2 Pi^2); Int_0^1 k^2 (Sqrt[k^2+m^2] - k) dk
          = ((2+m^2) Sqrt[1+m^2] - m^4 ArcSinh[1/m])/8 - 1/4; the derivative of
          E(m) = m^2/(2G) - (2/Pi^2) (that integral) is m (1/G - 4 I(m)) (the gap equation 1 = 4 G I(m)).
     MD4  the kinetic terms of the phases: (f^2/4)((d f+)^2 + (d f-)^2) = (f^2/8)((d Phi)^2 + (d Phi')^2) with
          Phi = f+ + f-, Phi' = f+ - f-; with the gauge field of U(1)_A, (f^2/4)((d f+ + gA A)^2 + (d f- - gA A)^2)
          contains (1/2) gA^2 f^2 A^2 (the zeugon mass M_A = gA f) and no term A d Phi (the axial mode is not
          absorbed); the second-order term of the potential: with u(Phi) = (G1 - Gx Cos[Phi])/(G1^2 - Gx^2),
          E_min(u) expanded to second order with dE/du = m^2/2 and d^2E/du^2 = m dm/du = -1/(4 J(m)) gives
          V(Phi) - V0 (1 - Cos[Phi]) = eps^2 Sin[Phi]^2/(8 G1^2 J(m)) + O(eps^3), V0 = Gx m^2/(2 G1^2), eps = Gx/G1.
     MD5  the symmetry CX = (charge conjugation) x (exchange of the members): with C = i gamma^2 gamma^0, the matrix
          facts C^T = -C, gamma^0 C^dagger gamma^0 = -C^-1 (gamma^0 is real here), C gamma^mu^T C^-1 = -gamma^mu, from
          which a bilinear Psibar M Psi turns under C into Psibar C M^T C^-1 Psi (for anticommuting fields), with the
          usual table (1 -> 1, i gammaCh -> i gammaCh, gamma^mu -> -gamma^mu, gamma^mu gammaCh -> +gamma^mu gammaCh);
          the exchange X acts on the member index by tau_1.  Then: the vector current Psibar gamma^mu T_V Psi is EVEN
          under CX, the axial current Psibar gamma^mu T_A Psi is ODD; S+ <-> S-, P+ <-> P-; V2 is invariant; the
          kinetic term is invariant (the matrix gamma^mu (x) 1 changes sign, and the integration by parts that moves
          the derivative back gives a second sign); the condensate S+ + S- is even; the light axial mode
          (direction P+ + P-) is even, the direction P+ - P- absorbed by the zeugon is odd.  Hence the gauge field of
          U(1)_V is even, the zeugon is odd, a kinetic mixing V_mu_nu A^mu_nu is odd and forbidden, and the zeugon
          cannot decay into any number of vector bosons of U(1)_V and axial modes (all even).
     MD6  dark matter from the axial mode swinging about its minimum (radiation era, H = 1/(2t)):
          phi(t) = phiI Gamma[5/4] (2/(m t))^(1/4) BesselJ[1/4, m t] solves phi'' + (3/(2t)) phi' + m^2 phi = 0 with
          phi -> phiI and phi' -> 0 at t -> 0; its energy density tends to m^2 phiI^2 Gamma[5/4]^2 (Sqrt[2]/Pi)
          (m t)^(-3/2) (proportional to a^-3, cold matter); and with t = a^2/(2 H0 Sqrt[OmegaRad]) the present
          fraction is OmegaA = (4 Gamma[5/4]^2/(3 Pi)) OmegaRad^(3/4) (m/H0)^(1/2) (phiI/Mbar)^2.
     MD7  dark radiation: a gas of massless vector bosons (two polarization states) at the temperature xi T_gamma
          adds DeltaNeff = (8/7)(11/4)^(4/3) xi^4 = 4.4032... xi^4 to the effective number of neutrino kinds
          (neutrino temperature (4/11)^(1/3) T_gamma).
   PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence model) for Patrick Lee Nash, Ph.D.,
   5 December 2026.  RUN: code/scripts/wolfram_run.sh code/wolfram/check_model2v2_dark.wls (from the folder of the
   repository; about one minute).
   =========================================================================== *)

results = {};
record[id_, what_, ok_] := Module[{v = If[TrueQ[ok], "verified", "FAILS"]},
   AppendTo[results, {id, what, v}]; Print[StringPadRight[id, 5], StringPadRight[v, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
(* zero for every m > 0.  The integrals come back with ArcCoth[Sqrt[1 + m^2]] (and the simplifier writes ArcSinh[1/m]
   as ArcCsch[m]); the simplifier does not identify the two by itself.  The lemma: ArcCoth[Sqrt[1 + m^2]] =
   ArcSinh[1/m] for m > 0, proven exactly by the vanishing derivative of the difference and its limit 0 at m ->
   Infinity.  With the lemma both are replaced by ArcSinh[1/m] and the expression is simplified.  (The first run of
   this program, 5 December 2026, not committed, simplified without the lemma and reported MD3 as failing although
   the two sides agree; the run that followed found which part failed, the integrals of chi5 and of the sea.) *)
lemmaArc = FullSimplify[D[ArcCoth[Sqrt[1 + mm^2]] - ArcSinh[1/mm], mm], mm > 0] === 0 &&
   Limit[ArcCoth[Sqrt[1 + mm^2]] - ArcSinh[1/mm], mm -> Infinity] === 0;
zeroP[x_] := lemmaArc && FullSimplify[x /. {ArcCoth[Sqrt[1 + mm^2]] -> ArcSinh[1/mm], ArcCsch[mm] -> ArcSinh[1/mm]}, mm > 0] === 0;
kp[a_, b_] := KroneckerProduct[a, b];
s0 = IdentityMatrix[2]; sg = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]}; z2 = ConstantArray[0, {2, 2}];
g0 = ArrayFlatten[{{z2, s0}, {s0, z2}}];
gs = Table[ArrayFlatten[{{z2, sg[[j]]}, {-sg[[j]], z2}}], {j, 3}];
gam = Prepend[gs, g0];
gCh = I g0 . gs[[1]] . gs[[2]] . gs[[3]];
i4 = IdentityMatrix[4];
al = Table[g0 . gs[[j]], {j, 3}]; be = g0;

(* MD1 *)
Module[{kk, xx, yy, v2, hs, rot, rA, r5, okQ, okHS, okA, ok5, okMass, okSpec},
  kk = {{2 g1, 0, 2 gx, 0}, {0, 2 g1, 0, -2 gx}, {2 gx, 0, 2 g1, 0}, {0, -2 gx, 0, 2 g1}};
  xx = {sp, pp, sm, pm};
  v2 = -g1 (sp^2 + pp^2 + sm^2 + pm^2) - 2 gx (sp sm - pp pm);
  okQ = Expand[-xx . kk . xx/2 - v2] === 0;
  yy = -mm {Cos[fp], Sin[fp], Cos[fm], Sin[fm]};
  hs = yy . Inverse[kk] . yy/2;
  okHS = Simplify[TrigReduce[Together[hs - mm^2 (g1 - gx Cos[fp + fm])/(2 (g1^2 - gx^2))]]] === 0;
  rot[a_] := {{Cos[a], Sin[a]}, {-Sin[a], Cos[a]}};
  rA = ArrayFlatten[{{rot[a], z2}, {z2, rot[-a]}}];
  r5 = ArrayFlatten[{{rot[a], z2}, {z2, rot[a]}}];
  okA = zeroQ[rA . kk - kk . rA];
  ok5 = (! zeroQ[r5 . kk - kk . r5]) && zeroQ[(r5 . kk - kk . r5) /. gx -> 0];
  okMass = zeroQ[MatrixExp[I fp gCh] - (Cos[fp] i4 + I Sin[fp] gCh)];
  okSpec = zeroQ[Det[k0 g0 - k1 gs[[1]] - k2 gs[[2]] - k3 gs[[3]] - mm MatrixExp[I fp gCh]] - (k0^2 - k1^2 - k2^2 - k3^2 - mm^2)^2];
  record["MD1", "V2 = -(1/2) X.K.X; (1/2) Y.K^-1.Y = m^2 (G1 - Gx Cos[f+ + f-])/(2 (G1^2 - Gx^2)); K commutes with U(1)_A, not with U(1)_5 unless Gx = 0; mass term -m Psibar Exp[i f gCh] Psi; spectrum independent of the phase",
   okQ && okHS && okA && ok5 && okMass && okSpec]];

(* MD2 *)
Module[{h1, h2, kvec, u, ubar, okZ, okG, okSub},
  h1 = kq al[[3]] + mm be - mu gCh;
  okZ = zeroQ[Det[ee i4 - h1] - (ee^2 - mm^2 - (kq + mu)^2) (ee^2 - mm^2 - (kq - mu)^2)];
  kvec = kq {2, 3, 6}/7;
  h2 = Sum[kvec[[j]] al[[j]], {j, 3}] + mm be - mu gCh;
  okG = zeroQ[Det[ee i4 - h2] - (ee^2 - mm^2 - (kq + mu)^2) (ee^2 - mm^2 - (kq - mu)^2)];
  u = MatrixExp[-I ph gCh/2];
  ubar = g0 . ConjugateTranspose[u] . g0;
  okSub = zeroQ[ComplexExpand[ubar . (mm MatrixExp[I ph gCh]) . u] - mm i4] &&
    And @@ Table[zeroQ[ComplexExpand[ubar . gam[[n]] . u] - gam[[n]]], {n, 4}] &&
    And @@ Table[zeroQ[ComplexExpand[ubar . gam[[n]] . D[u, ph]] - (-I/2) gam[[n]] . gCh], {n, 4}];
  record["MD2", "h = alpha.k + beta m - mu5 gCh: Det[E - h] = (E^2 - m^2 - (|k| + mu5)^2)(E^2 - m^2 - (|k| - mu5)^2) (two directions of k); Psi = Exp[-i phi gCh/2] chi removes the phase and gives (1/2)(d phi) chibar gamma gCh chi",
   okZ && okG && okSub]];

(* MD3 *)
Module[{integrand, chiInt, iI, jJ, seaInt, okChi, okI, okSea, okGap},
  integrand = -D[-(1/(2 Pi^2)) k^2 (Sqrt[mm^2 + (k + mu)^2] + Sqrt[mm^2 + (k - mu)^2]), {mu, 2}] /. mu -> 0;
  chiInt = Integrate[integrand, {k, 0, 1}, Assumptions -> mm > 0];
  okChi = zeroP[chiInt - (mm^2/Pi^2) (ArcSinh[1/mm] - 1/Sqrt[1 + mm^2])];
  iI[m_] := (Sqrt[1 + m^2] - m^2 ArcSinh[1/m])/(4 Pi^2);
  jJ[m_] := (ArcSinh[1/m] - 1/Sqrt[1 + m^2])/(2 Pi^2);
  okI = zeroP[D[iI[mm], mm] + mm jJ[mm]];
  seaInt = Integrate[k^2 (Sqrt[k^2 + mm^2] - k), {k, 0, 1}, Assumptions -> mm > 0];
  okSea = zeroP[seaInt - (((2 + mm^2) Sqrt[1 + mm^2] - mm^4 ArcSinh[1/mm])/8 - 1/4)];
  okGap = zeroP[D[mm^2/(2 gg) - (2/Pi^2) (((2 + mm^2) Sqrt[1 + mm^2] - mm^4 ArcSinh[1/mm])/8 - 1/4), mm] - mm (1/gg - 4 iI[mm])];
  Print["      chi5 integral as returned: ", InputForm[FullSimplify[chiInt, mm > 0]]];
  record["MD3", "chi5 = (m^2/Pi^2)(ArcSinh[1/m] - 1/Sqrt[1+m^2]) = 2 m^2 J(m); I'(m) = -m J(m); the sea integral in closed form; dE/dm = m (1/G - 4 I(m))",
   okChi && okI && okSea && okGap]];

(* MD4 *)
Module[{lk, lkA, okKin, okMass, okNoMix, eu, uPhi, e2, dev, okSecond},
  lk = (ff^2/4) (dp^2 + dm^2) /. {dp -> (dPhi + dPhiP)/2, dm -> (dPhi - dPhiP)/2};
  okKin = Expand[lk - (ff^2/8) (dPhi^2 + dPhiP^2)] === 0;
  lkA = Expand[(ff^2/4) ((dp + gA aA)^2 + (dm - gA aA)^2) /. {dp -> (dPhi + dPhiP)/2, dm -> (dPhi - dPhiP)/2}];
  okMass = Expand[Coefficient[lkA, aA, 2] - gA^2 ff^2/2] === 0;
  okNoMix = Expand[Coefficient[Coefficient[lkA, aA, 1], dPhi, 1]] === 0;
  (* second order: E_min(u) = E0 + (m^2/2)(u - u0) + (1/2)(m dm/du)(u - u0)^2, dm/du = -1/(4 m J) *)
  uPhi = (g1 - eps g1 Cos[ph])/(g1^2 - eps^2 g1^2);
  eu[u_] := (mm^2/2) (u - 1/g1) + (1/2) (mm (-1/(4 mm jj))) (u - 1/g1)^2;
  e2 = Normal[Series[eu[uPhi] - eu[uPhi /. ph -> 0], {eps, 0, 2}]];
  dev = Simplify[e2 - (eps g1) mm^2/(2 g1^2) (1 - Cos[ph])];
  okSecond = Simplify[dev - eps^2 Sin[ph]^2/(8 g1^2 jj)] === 0;
  record["MD4", "(f^2/4)(df+^2 + df-^2) = (f^2/8)(dPhi^2 + dPhi'^2); the zeugon mass term (1/2) gA^2 f^2 A^2 and no mixing of A with dPhi; second-order term of V(Phi): eps^2 Sin[Phi]^2/(8 G1^2 J)",
   okKin && okMass && okNoMix && okSecond]];

(* MD5 *)
Module[{cc, cinv, okC, conjM, xM, cx, t1 = sg[[1]], t3 = sg[[3]], okTable, jV, jA, p2, m2, sP, sM, pP, pM, okCur, okSP, v2, okV2, okVac, okModes, okKin},
  cc = I gs[[2]] . g0;
  cinv = Inverse[cc];
  okC = zeroQ[Transpose[cc] + cc] && zeroQ[Conjugate[g0] - g0] && zeroQ[g0 . ConjugateTranspose[cc] . g0 + cinv] &&
    And @@ Table[zeroQ[cc . Transpose[gam[[n]]] . cinv + gam[[n]]], {n, 4}];
  okTable = zeroQ[cc . Transpose[i4] . cinv - i4] && zeroQ[cc . Transpose[I gCh] . cinv - I gCh] &&
    And @@ Table[zeroQ[cc . Transpose[gam[[n]] . gCh] . cinv - gam[[n]] . gCh], {n, 4}];
  conjM[m8_] := kp[cc, s0] . Transpose[m8] . kp[cinv, s0];
  xM[m8_] := kp[i4, t1] . m8 . kp[i4, t1];
  cx[m8_] := xM[conjM[m8]];
  jV = Table[kp[gam[[n]], t3/2], {n, 4}];
  jA = Table[kp[gam[[n]] . gCh, t3/2], {n, 4}];
  p2 = {{1, 0}, {0, 0}}; m2 = {{0, 0}, {0, 1}};
  sP = kp[i4, p2]; sM = kp[i4, m2]; pP = kp[I gCh, p2]; pM = kp[I gCh, m2];
  okCur = And @@ Table[zeroQ[cx[jV[[n]]] - jV[[n]]] && zeroQ[cx[jA[[n]]] + jA[[n]]], {n, 4}];
  okSP = zeroQ[cx[sP] - sM] && zeroQ[cx[sM] - sP] && zeroQ[cx[pP] - pM] && zeroQ[cx[pM] - pP];
  v2 = -g1 (u1^2 + u2^2 + u3^2 + u4^2) - 2 gx (u1 u3 - u2 u4);
  okV2 = Expand[(v2 /. {u1 -> u3, u3 -> u1, u2 -> u4, u4 -> u2}) - v2] === 0;
  okVac = zeroQ[cx[sP + sM] - (sP + sM)];
  okModes = zeroQ[cx[pP + pM] - (pP + pM)] && zeroQ[cx[pP - pM] + (pP - pM)];
  okKin = And @@ Table[zeroQ[cx[kp[gam[[n]], s0]] + kp[gam[[n]], s0]], {n, 4}];
  record["MD5", "CX: C^T = -C, g0 C^dagger g0 = -C^-1, C gamma^T C^-1 = -gamma, the table of C; vector current even, axial current odd; S+ <-> S-, P+ <-> P-; V2 invariant; kinetic matrix odd (even after the integration by parts); condensate even; axial mode even; absorbed direction odd",
   okC && okTable && okCur && okSP && okV2 && okVac && okModes && okKin]];

(* MD6 *)
Module[{phi, x, okEq, okInit, okDer, lead, okAsym, en, okOmega, rho, tOfA, omegaA},
  phi[x_] := phiI Gamma[5/4] (2/x)^(1/4) BesselJ[1/4, x];
  okEq = FullSimplify[D[phi[x], {x, 2}] + 3/(2 x) D[phi[x], x] + phi[x], x > 0] === 0;
  okInit = FullSimplify[Limit[phi[x], x -> 0, Direction -> "FromAbove"] - phiI] === 0 &&
    FullSimplify[Limit[D[phi[x], x], x -> 0, Direction -> "FromAbove"]] === 0;
  okDer = FullSimplify[D[x^(-1/4) BesselJ[1/4, x], x] + x^(-1/4) BesselJ[5/4, x], x > 0] === 0;
  (* energy density in units m = 1: (1/2)(phi'^2 + phi^2) = (1/2) phiI^2 Gamma[5/4]^2 Sqrt[2] x^(-1/2) (J_{5/4}^2 + J_{1/4}^2) *)
  en = (1/2) phiI^2 Gamma[5/4]^2 Sqrt[2] x^(-1/2) (BesselJ[5/4, x]^2 + BesselJ[1/4, x]^2);
  okAsym = FullSimplify[(D[phi[x], x]^2 + phi[x]^2)/2 - en, x > 0] === 0;
  lead = Simplify[Normal[Series[x (BesselJ[1/4, x]^2 + BesselJ[5/4, x]^2), {x, Infinity, 0}]]];
  Print["      leading term of x (J_{1/4}^2 + J_{5/4}^2) at large x: ", InputForm[lead]];
  (* the series contains the leading constant and a term (oscillating) / x; its limit is the constant.  (The first
     run, not committed, compared the series itself with 2/Pi and compared the limit at t -> 0 with phiI without
     simplifying Gamma[1/4]/(4 Gamma[5/4]) = 1; both comparisons failed for these reasons of form, not of content.) *)
  okAsym = okAsym && FullSimplify[Limit[lead, x -> Infinity] - 2/Pi] === 0 &&
    Abs[N[10^6 (BesselJ[1/4, 10^6]^2 + BesselJ[5/4, 10^6]^2) - 2/Pi, 30]] < 10^-5;
  (* late energy density with the mass m restored: m^2 phiI^2 Gamma[5/4]^2 (Sqrt[2]/Pi) (m t)^(-3/2) *)
  rho[t_] := mA^2 phiI^2 Gamma[5/4]^2 (Sqrt[2]/Pi) (mA t)^(-3/2);
  tOfA[a_] := a^2/(2 h0 Sqrt[oR]);
  omegaA = Simplify[rho[tOfA[1]]/(3 h0^2 mb^2), {mA > 0, h0 > 0, oR > 0, mb > 0}];
  okOmega = Simplify[omegaA - (4 Gamma[5/4]^2/(3 Pi)) oR^(3/4) (mA/h0)^(1/2) (phiI/mb)^2, {mA > 0, h0 > 0, oR > 0, mb > 0, phiI > 0}] === 0 &&
    Simplify[rho[tOfA[aa]] aa^3 - rho[tOfA[1]], {mA > 0, h0 > 0, oR > 0, aa > 0}] === 0;
  record["MD6", "radiation era: phi = phiI Gamma[5/4](2/(m t))^(1/4) J_{1/4}(m t) solves the equation, starts at rest at phiI; energy density -> m^2 phiI^2 Gamma[5/4]^2 (Sqrt[2]/Pi)(m t)^(-3/2), proportional to a^-3; OmegaA = (4 Gamma[5/4]^2/(3 Pi)) OmegaRad^(3/4)(m/H0)^(1/2)(phiI/Mbar)^2",
   okEq && okInit && okDer && okAsym && okOmega]];

(* MD7 *)
Module[{rhoV, rhoNu, dn},
  rhoV = 2 (Pi^2/30) (xi tg)^4;
  rhoNu = (7/8) 2 (Pi^2/30) ((4/11)^(1/3) tg)^4;
  dn = Simplify[rhoV/rhoNu];
  Print["      DeltaNeff / xi^4 = ", InputForm[dn/xi^4], " = ", N[dn/xi^4, 12]];
  record["MD7", "DeltaNeff = (8/7)(11/4)^(4/3) xi^4 = 4.4032 xi^4 for a massless vector boson at the temperature xi T_gamma",
   Simplify[dn - (8/7) (11/4)^(4/3) xi^4] === 0 && Abs[N[(8/7) (11/4)^(4/3)] - 4.4032] < 10^-4]];

Quiet[CreateDirectory["reports/model2v2"]];
Export["reports/model2v2/dark_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print[If[AllTrue[results, #[[3]] === "verified" &], "ALL CHECKS VERIFIED", "SOME CHECKS FAIL"]];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN model2v2_dark_algebra_wolfram -->
Execution record of the program `model2v2_dark_algebra_wolfram`:

```
program         model2v2_dark_algebra_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_model2v2_dark.wls
started (UTC)   2026-12-05T19:31:13Z
run time        3 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    19
output sha256   e9f8a6fbded07fffcba7b22bcf2a3aae2fc99842ed462c53bd4ffe397aafbafd
```

Complete output of this execution (standard output and error output):

~~~~
MD1  verified  V2 = -(1/2) X.K.X; (1/2) Y.K^-1.Y = m^2 (G1 - Gx Cos[f+ + f-])/(2 (G1^2 - Gx^2)); K commutes with U(1)_A, not with U(1)_5 unless Gx = 0; mass term -m Psibar Exp[i f gCh] Psi; spectrum independent of the phase
MD2  verified  h = alpha.k + beta m - mu5 gCh: Det[E - h] = (E^2 - m^2 - (|k| + mu5)^2)(E^2 - m^2 - (|k| - mu5)^2) (two directions of k); Psi = Exp[-i phi gCh/2] chi removes the phase and gives (1/2)(d phi) chibar gamma gCh chi
      chi5 integral as returned: InputForm[(mm^2*(-(1/Sqrt[1 + mm^2]) + ArcCoth[Sqrt[1 + mm^2]]))/Pi^2]
MD3  verified  chi5 = (m^2/Pi^2)(ArcSinh[1/m] - 1/Sqrt[1+m^2]) = 2 m^2 J(m); I'(m) = -m J(m); the sea integral in closed form; dE/dm = m (1/G - 4 I(m))
MD4  verified  (f^2/4)(df+^2 + df-^2) = (f^2/8)(dPhi^2 + dPhi'^2); the zeugon mass term (1/2) gA^2 f^2 A^2 and no mixing of A with dPhi; second-order term of V(Phi): eps^2 Sin[Phi]^2/(8 G1^2 J)
MD5  verified  CX: C^T = -C, g0 C^dagger g0 = -C^-1, C gamma^T C^-1 = -gamma, the table of C; vector current even, axial current odd; S+ <-> S-, P+ <-> P-; V2 invariant; kinetic matrix odd (even after the integration by parts); condensate even; axial mode even; absorbed direction odd

                                                                    1
                                                              Gamma[-]
                                                                    4
Limit::ztest1: Unable to decide whether numeric quantity 1 - ---------- is equal to zero. Assuming it is.
                                                                     5
                                                             4 Gamma[-]
                                                                     4
      leading term of x (J_{1/4}^2 + J_{5/4}^2) at large x: InputForm[(2*x$9226 - (3*Sin[(Pi + 8*x$9226)/4])/2)/(Pi*x$9226)]
MD6  verified  radiation era: phi = phiI Gamma[5/4](2/(m t))^(1/4) J_{1/4}(m t) solves the equation, starts at rest at phiI; energy density -> m^2 phiI^2 Gamma[5/4]^2 (Sqrt[2]/Pi)(m t)^(-3/2), proportional to a^-3; OmegaA = (4 Gamma[5/4]^2/(3 Pi)) OmegaRad^(3/4)(m/H0)^(1/2)(phiI/Mbar)^2
      DeltaNeff / xi^4 = InputForm[(11*22^(1/3))/7] = 4.40320466245846554244150464386993741581`12.
MD7  verified  DeltaNeff = (8/7)(11/4)^(4/3) xi^4 = 4.4032 xi^4 for a massless vector boson at the temperature xi T_gamma
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

### A.4 The Wolfram program `model2_dark_figures.wls`

<!-- GQ:FILE code/wolfram/model2_dark_figures.wls -->
File `code/wolfram/model2_dark_figures.wls`:

```
lines    207
bytes    17964
sha256   bd2dab2ac3390902fbc181222b573e075338c690deae0234e2c98f38c8da0169
```

~~~~
(* ::Package:: *)
(* Hard rule A4 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by
   the wolframscript of /Applications/WolframScript.app.  Start it ONLY with:
       code/scripts/wolfram_run.sh code/wolfram/model2_dark_figures.wls
   Never start it with the bare command "wolframscript".  (No "#!" first line, so that it cannot be started as a
   command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   model2_dark_figures.wls  --  PROJECT gq, second model, version 2 of the potential: a third computation of the
   light axial mode as dark energy (Wolfram, solver IDA), and the six figures of the dark-matter and dark-energy
   analysis.

   THE MODEL.  The dark spinor has two members (+) and (-), each a four-component Dirac field; gauge group
   U(1)_V x U(1)_A; potential V2 = -G_1 [S+^2 + P+^2 + S-^2 + P-^2] - 2 G_x [S+ S- - P+ P-] (S, P the scalar and
   pseudoscalar bilinears of one member).  Units of the momentum cutoff kmax = 1.  The vacuum gives both members the
   mass mstar, 1 = 4 G_1 I(mstar), I(m) = (Sqrt[1+m^2] - m^2 ArcSinh[1/m])/(4 Pi^2); J(m) = (ArcSinh[1/m] -
   1/Sqrt[1+m^2])/(2 Pi^2); f = mstar Sqrt[J(mstar)].  The axial mode Phi has the decay constant f/2 and the
   potential V_0 (1 - Cos[Phi]), V_0 = G_x mstar^2/(2 G_1^2); to second order in eps = G_x/G_1,
   V/V_0 = 1 - Cos[Phi] + eps (I/f^2) Sin[Phi]^2.
   THE EXPANDING UNIVERSE (l = Log[a], th = Phi - Pi the angle from the top, F = (f/2)/Mbar, y = F th', h = H/H0,
   v = (v0/2)(1 + Cos[th]), Omat = 0.315):
       h^2 = (Omat Exp[-3 l] + v)/(1 - y^2/6),  th' = y/F,  y' = -(3 + dlnh) y + (3 v0/(2 F)) Sin[th]/h^2,
       dlnh = -(1/2)(3 Omat Exp[-3 l]/h^2 + y^2),  w = (h^2 y^2/6 - v)/(h^2 y^2/6 + v);
   start at redshift 99 with th = delta, y = (v0/(3F)) Sin[delta]/h^2.
   THIRD COMPUTATION (check MF1): NDSolve with Method -> "IDA" (the backward-differentiation solver of the SUNDIALS
   library; no Runge-Kutta method), for the five values of F with the delta and v0 that the Rust program found for
   a present w of -0.82 (read from reports/model2v2/dark_rust.tsv with twelve digits; the F of the Planck cutoff,
   (f/2) Sqrt[8 Pi], computed here from the closed forms): w today = -0.82 and h^2 today = 1 within 2e-6.
   (AccuracyGoal 22 makes the error test relative: for the smallest F the angle starts near 1e-7.)
   CHECK MF2: f from the closed form here equals the value of the Rust program (reports/model2v2/dark_mstar_rust.tsv,
   printed with ten decimals of the mantissa) within 1e-10.  (The first run asked 1e-12, finer than the printed
   precision, and found 5.4e-12.)
   FIGURES (figures/, each .pdf and .png):
     m2_axial_potential   V(Phi)/V_0: computed points of the Rust program (mstar = 0.3, eps = 1e-2), the curve
                          1 - Cos[Phi], and the curve with the second-order term
     m2_dark_energy_w     w(z) of the axial mode for five F (lines: Rust; dots: the IDA solution of this program)
     m2_w0_wa             the fitted (w0, wa) of the axial mode for five F and four present w, with the
                          observations of DES Collaboration, arXiv:2605.27221 (2026), abstract: w0 = -0.84
                          (+0.06/-0.07), wa = -0.53 (+0.33/-0.28) (DES with DESI DR2 BAO) and w0 = -0.82 +- 0.05,
                          wa = -0.63 (+0.21/-0.18) (with the primary CMB)
     m2_axial_start       the starting displacement delta from the top against the cutoff kmax/M_Pl
     m2_dark_ball         the mass-radius curve of the dark balls (degenerate dark spinors, four modes, free gas),
                          units M_Pl^3/m^2 and M_Pl/m^2 (Python program)
     m2_dark_map          the ranges of the cutoff in which each identification is possible (numbers from the
                          Rust and Python programs)
   PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence model) for Patrick Lee Nash, Ph.D.,
   5 December 2026.  RUN (after the Rust and Python programs, whose tables it reads):
       code/scripts/wolfram_run.sh code/wolfram/model2_dark_figures.wls   (from the folder of the repository)
   =========================================================================== *)
omat = 0.315; zStart = 99.;
(* The tables of the Rust and Python programs write numbers as 7.07e-1 or 1.2e+19; the TSV import of the Wolfram
   Language keeps such fields as strings.  importNum converts every field that is a number in this notation.  (The
   first run of this program, not committed, used the strings; NDSolve refused them and the checks MF1 and MF2
   reported failure.) *)
toNum[x_String] := If[StringMatchQ[x, NumberString ~~ ("e" | "E") ~~ ("+" | "-" | "") ~~ DigitCharacter ..] || StringMatchQ[x, NumberString],
    ToExpression[StringReplace[x, {"e+" -> "*^", "E+" -> "*^", "e" -> "*^", "E" -> "*^"}]], x];
toNum[x_] := x;
importNum[file_] := Map[toNum, Import[file, "TSV"], {2}];
rows = {}; worst = 0.;
compare[name_, value_, reference_, tol_] := Module[{rel = Abs[value/reference - 1]},
   worst = Max[worst, rel/tol]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": relative difference from the Rust program", rel}];
   Print[StringPadRight[name, 70], StringPadRight[ToString[value, InputForm], 26], " relative difference: ", ToString[rel, InputForm]]];
iI[m_] := (Sqrt[1 + m^2] - m^2 ArcSinh[1/m])/(4 Pi^2);
jJ[m_] := (ArcSinh[1/m] - 1/Sqrt[1 + m^2])/(2 Pi^2);
mstar = 3/10;
fW = N[mstar Sqrt[jJ[mstar]], 30];
fPl = N[(fW/2) Sqrt[8 Pi], 30];
g1 = N[1/(4 iI[mstar]), 30];

(* MF2 *)
mtab = Select[Rest[importNum["reports/model2v2/dark_mstar_rust.tsv"]], Length[#] >= 10 &];
fRust = SelectFirst[mtab, Abs[#[[1]] - 0.3] < 10^-12 &][[3]];
dev2 = Abs[fW/fRust - 1];
Print["MF2 f = ", N[fW, 15], " (Rust ", fRust, "), F of the Planck cutoff = ", N[fPl, 15], ", relative difference of f ", dev2];
AppendTo[rows, {"f = mstar Sqrt[J(mstar)], mstar = 0.3", N[fW, 15]}]; AppendTo[rows, {"F of the Planck cutoff (f/2) Sqrt[8 Pi]", N[fPl, 15]}];
ok2 = dev2 < 10^-10;

(* MF1: the IDA solver *)
rustRows = Select[importNum["reports/model2v2/dark_rust.tsv"], Length[#] == 2 && StringQ[#[[1]]] && StringStartsQ[#[[1]], "B F = "] && StringContainsQ[#[[1]], ", w today -0.82: "] &];
valueOf[fs_, what_] := Module[{r = SelectFirst[rustRows, StringStartsQ[#[[1]], "B F = " <> fs <> ", w today -0.82: " <> what] &]}, r[[2]]];
fStrings = {"0.050000", "0.100000", "0.165930", "0.340000", "1.000000"};
fValues = {0.05, 0.1, fPl, 0.34, 1.0};
h2of[ff_, v0_, l_, th_, y_] := (omat Exp[-3 l] + (v0/2) (1 + Cos[th]))/(1 - y^2/6);
wOf[ff_, v0_, l_, th_, y_] := With[{kin = h2of[ff, v0, l, th, y] y^2/6, pot = (v0/2) (1 + Cos[th])}, (kin - pot)/(kin + pot)];
solve[ff_, v0_, delta_] := Module[{l0 = -Log[1 + zStart], th, y, l, sol},
   sol = NDSolve[{th'[l] == y[l]/ff,
      y'[l] == -(3 - (1/2) (3 omat Exp[-3 l]/h2of[ff, v0, l, th[l], y[l]] + y[l]^2)) y[l] + (3 v0/(2 ff)) Sin[th[l]]/h2of[ff, v0, l, th[l], y[l]],
      th[l0] == delta, y[l0] == v0/(3 ff) Sin[delta]/(omat Exp[-3 l0])}, {th, y}, {l, l0, 0},
     Method -> "IDA", AccuracyGoal -> 22, PrecisionGoal -> 11, MaxSteps -> 10^6];
   {th /. First[sol], y /. First[sol]}];
curvesOwn = {};
Do[Module[{ff = fValues[[ii]], dl = valueOf[fStrings[[ii]], "delta"], v0 = valueOf[fStrings[[ii]], "v0"], th, y},
   {th, y} = solve[ff, v0, dl];
   compare["MF1 F = " <> fStrings[[ii]] <> ": w today", wOf[ff, v0, 0., th[0.], y[0.]], -0.82, 2.*10^-6];
   compare["MF1 F = " <> fStrings[[ii]] <> ": h^2 today", h2of[ff, v0, 0., th[0.], y[0.]], 1., 2.*10^-6];
   AppendTo[curvesOwn, Table[{zz, wOf[ff, v0, -Log[1 + zz], th[-Log[1 + zz]], y[-Log[1 + zz]]]}, {zz, {0., 0.5, 1., 1.5, 2., 2.5}}]]], {ii, 5}];
ok1 = worst <= 1.;
Print["MF1 ", If[ok1, "verified", "FAILS"], " -- the IDA solution agrees with the Rust program (w today, h^2 today) within 2e-6"];
Print["MF2 ", If[ok2, "verified", "FAILS"], " -- f from the closed form equals the Rust value within 1e-10 (the printed precision)"];

(* ---- the figures ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451]; purple = RGBColor[0.8, 0.475, 0.655];
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
kmaxS = Subscript[Style["k", FontFamily -> "Helvetica"], "max"];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
styles = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed],
   Directive[purple, AbsoluteThickness[2], Dotted], Directive[Black, AbsoluteThickness[1.3]]};
fLabels = {"0.05", "0.10", "0.1659", "0.34", "1.0"};

(* figure 1: the potential of the axial mode *)
vc = numeric[importNum["reports/model2v2/dark_vphi_rust.tsv"]];       (* mstar, eps, Phi, V, V0 (1 - Cos Phi) *)
pts = Select[vc, Abs[#[[1]] - 0.3] < 10^-9 && Abs[#[[2]] - 0.01] < 10^-12 &];
v0pt = 0.01 g1 mstar^2/(2 g1^2);
coef = N[iI[mstar]/fW^2];
fig1 = Show[
   Plot[{1 - Cos[x], 1 - Cos[x] + 0.01 coef Sin[x]^2}, {x, 0, Pi}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[1.6], Dashed]},
    Frame -> True, PlotRange -> {{0, Pi}, {-0.05, 2.1}},
    FrameTicks -> {{Automatic, None}, {{{0, "0"}, {Pi/4, "\[Pi]/4"}, {Pi/2, "\[Pi]/2"}, {3 Pi/4, "3\[Pi]/4"}, {Pi, "\[Pi]"}}, None}},
    FrameLabel -> {lab[Row[{"axial angle  ", "\[CapitalPhi]", " = ", Subscript["\[CurlyPhi]", "+"], " + ", Subscript["\[CurlyPhi]", "-"]}]],
      lab[Row[{"potential  ", it["V"], "(\[CapitalPhi]) / ", Subscript[it["V"], "0"]}]]},
    PlotLegends -> Placed[LineLegend[{lab["1 - cos \[CapitalPhi]  (first order)"], lab["with the second-order term, \[Epsilon] = 0.01"]}], {0.32, 0.85}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{70, 14}, {58, 10}}],
   ListPlot[Transpose[{pts[[All, 3]], pts[[All, 4]]/v0pt}], PlotStyle -> Directive[Black, PointSize[0.014]]],
   Graphics[{Black, Text[lab[Row[{"dots: minimum over the mass, ", Subscript[it["m"], "\[Star]"], " = 0.3, ", Subscript[it["G"], "x"], " = 0.01 ", Subscript[it["G"], "1"]}]], {2.15, 0.33}]}]];
Export["figures/m2_axial_potential.pdf", fig1]; Export["figures/m2_axial_potential.png", fig1, ImageResolution -> 200];

(* figure 2: w(z) *)
wz = numeric[importNum["reports/model2v2/dark_wz_rust.tsv"]];        (* F, z, w, theta *)
fsRust = Union[Round[wz[[All, 1]], 10^-6]];
fig2 = Show[
   ListLinePlot[Table[SortBy[Select[wz, Abs[#[[1]] - ff] < 10^-5 &][[All, {2, 3}]], First], {ff, fsRust}], PlotStyle -> styles, Frame -> True,
    PlotRange -> {{0, 3}, {-1.01, -0.8}},
    FrameLabel -> {lab[Row[{"redshift ", it["z"]}]], lab[Row[{"equation of state of the axial mode  ", it["w"]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{it["F"], " = ", fLabels[[ii]], "   (", kmaxS, " = ", ToString[NumberForm[fValues[[ii]]/fPl, {3, 2}]], " ", Subscript[it["M"], "Pl"], ")"}]], {ii, 5}]], {0.7, 0.68}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{70, 14}, {58, 10}}],
   ListPlot[Flatten[curvesOwn, 1], PlotStyle -> Directive[Black, PointSize[0.014]]]];
Export["figures/m2_dark_energy_w.pdf", fig2]; Export["figures/m2_dark_energy_w.png", fig2, ImageResolution -> 200];

(* figure 3: (w0, wa) *)
qt = Select[Rest[importNum["reports/model2v2/dark_quintessence_rust.tsv"]], Length[#] >= 10 && NumericQ[#[[4]]] &];   (* F, kmax/MPl, target, delta, v0, w, w0fit, wafit, theta, m5/H0, Gx *)
tracks = Table[SortBy[Select[qt, Abs[#[[1]] - ff] < 10^-5 &][[All, {7, 8}]], First], {ff, fsRust}];
obs = {{-0.84, -0.53, 0.07, 0.06, 0.28, 0.33}, {-0.82, -0.63, 0.05, 0.05, 0.18, 0.21}};
cross[{w0_, wa_, m0_, p0_, ma_, pa_}, style_] := {style, Line[{{w0 - m0, wa}, {w0 + p0, wa}}], Line[{{w0, wa - ma}, {w0, wa + pa}}], PointSize[0.016], Point[{w0, wa}]};
fig3 = Show[
   ListLinePlot[tracks, PlotStyle -> styles, PlotMarkers -> {Automatic, 7}, Frame -> True, PlotRange -> {{-1.02, -0.56}, {-0.95, 0.08}},
    FrameLabel -> {lab[Row[{"fitted  ", Subscript[it["w"], "0"]}]], lab[Row[{"fitted  ", Subscript[it["w"], it["a"]]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{it["F"], " = ", fLabels[[ii]]}]], {ii, 5}]], {0.86, 0.77}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{70, 14}, {58, 10}}],
   Graphics[{cross[obs[[1]], Directive[GrayLevel[0.45], AbsoluteThickness[1.5]]], cross[obs[[2]], Directive[Black, AbsoluteThickness[1.5]]],
     Black, Text[lab["DES + DESI"], {-0.925, -0.50}], Text[lab["DES + DESI + CMB"], {-0.742, -0.69}],
     PointSize[0.02], Point[{-1, 0}], Text[lab["cosmological constant"], {-0.925, 0.035}]}]];
Export["figures/m2_w0_wa.pdf", fig3]; Export["figures/m2_w0_wa.png", fig3, ImageResolution -> 200];

(* figure 4: the starting displacement against the cutoff *)
targets = {-0.95, -0.9, -0.82, -0.7};
startTracks = Table[SortBy[Map[{#[[2]], #[[4]]} &, Select[qt, Abs[#[[3]] - ww] < 10^-9 &]], First], {ww, targets}];
fig4 = ListLogLogPlot[startTracks, Joined -> True, PlotStyle -> Take[styles, 4], PlotMarkers -> {Automatic, 7}, Frame -> True,
   PlotRange -> {{0.2, 8}, {10^-8, 5}},
   FrameLabel -> {lab[Row[{"cutoff  ", kmaxS, " / ", Subscript[it["M"], "Pl"], "   (", Subscript[it["m"], "\[Star]"], " = 0.3 ", kmaxS, ")"}]],
     lab[Row[{"starting displacement  \[Delta]  from the top (radian)"}]]},
   PlotLegends -> Placed[LineLegend[Table[lab[Row[{"present ", it["w"], " = ", ToString[NumberForm[targets[[ii]], {3, 2}]]}]], {ii, 4}]], {0.74, 0.3}],
   GridLines -> {{1.}, None}, GridLinesStyle -> Directive[GrayLevel[0.6], Dashed],
   LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}];
Export["figures/m2_axial_start.pdf", fig4]; Export["figures/m2_axial_start.png", fig4, ImageResolution -> 200];

(* figure 5: the mass-radius curve of the dark balls *)
bc = numeric[importNum["reports/model2v2/dark_ball_curve_python.tsv"]];   (* h_c, x_c, M, R *)
imax = Ordering[bc[[All, 3]], -1][[1]];
fig5 = Show[
   ListLinePlot[bc[[All, {4, 3}]], PlotStyle -> Directive[blue, AbsoluteThickness[2]], Frame -> True, PlotRange -> {{0, 8}, {0, 0.3}},
    FrameLabel -> {lab[Row[{"radius  ", it["R"], "  (units ", Subscript[it["M"], "Pl"], "/", Superscript[it["m"], "2"], ")"}]],
      lab[Row[{"mass  ", it["M"], "  (units ", Superscript[Subscript[it["M"], "Pl"], "3"], "/", Superscript[it["m"], "2"], ")"}]]},
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{70, 14}, {58, 10}}],
   Graphics[{Black, PointSize[0.018], Point[bc[[imax, {4, 3}]]],
     Text[lab[Row[{"largest mass ", ToString[NumberForm[bc[[imax, 3]], {4, 3}]], " (scan)"}]], bc[[imax, {4, 3}]] + {1.6, 0.012}],
     Text[lab["dilute balls (low central density)"], {6.2, 0.165}], Text[lab["unstable branch"], {0.75, 0.2}]}]];
Export["figures/m2_dark_ball.pdf", fig5]; Export["figures/m2_dark_ball.png", fig5, ImageResolution -> 200];

(* figure 6: the map of the identifications against the cutoff *)
py = Association[Rule @@@ Select[Rest[importNum["reports/model2v2/dark_python.tsv"]], Length[#] == 2 &]];
mplGeV = py["Q6 Planck mass M_Pl (GeV)"];
deLow = 0.05/fPl mplGeV; deHigh = mplGeV;      (* F from 0.05 up to the Planck cutoff *)
fuzzyHigh = py["Q6 F: m_5 = 2e-20 eV: cutoff for theta_i = 1, k_max / M_Pl"] mplGeV;
fuzzyLow = py["Q6 F: m_5 = 1e-17 eV: cutoff for theta_i = 1, k_max / M_Pl"] mplGeV;
spinorLow = 0.13*^-6/mstar;                    (* Alvey et al. 2021: m >= 0.13 keV (95% CL); m = 0.3 kmax *)
ballLow = Sqrt[py["Q6 dark ball, k_max = 1.0e+00 GeV: largest mass (solar masses)"]/10^-11];   (* all balls below 1e-11 solar masses *)
bands = {{"axial mode as dark energy (Picture P)", deLow, deHigh, blue},
   {"axial mode as fuzzy dark matter, starting angle 1 (Picture F)", fuzzyLow, fuzzyHigh, green},
   {"cold gas of dark spinors as dark matter (Picture L)", spinorLow, mplGeV, verm},
   {"dark balls all below 1e-11 solar masses", ballLow, mplGeV, purple}};
fig6 = Graphics[{Table[{bands[[i, 4]], Opacity[0.75], Rectangle[{Log10[bands[[i, 2]]], -i - 0.22}, {Log10[bands[[i, 3]]], -i + 0.22}],
      Black, Opacity[1], Text[lab[bands[[i, 1]]], {-7.6, -i + 0.42}, {-1, 0}]}, {i, 4}],
    GrayLevel[0.4], Dashed, Line[{{Log10[mplGeV], -4.7}, {Log10[mplGeV], -0.25}}], Black, Text[lab["Planck mass"], {Log10[mplGeV] - 0.3, -0.12}, {1, 0}]},
   Frame -> True, FrameTicks -> {{None, None}, {Table[{k, Superscript[10, k]}, {k, -8, 20, 2}], None}},
   PlotRange -> {{-8, 20.6}, {-4.6, 0.1}}, AspectRatio -> 0.5, ImageSize -> 720,
   FrameLabel -> {lab[Row[{"cutoff  ", kmaxS, "  (GeV)   [benchmark ", Subscript[it["m"], "\[Star]"], " = 0.3 ", kmaxS, "]"}]], None}, LabelStyle -> Directive[Black, 12]];
Export["figures/m2_dark_map.pdf", fig6]; Export["figures/m2_dark_map.png", fig6, ImageResolution -> 200];
AppendTo[rows, {"map: lowest cutoff of the dark-energy band (GeV)", deLow}]; AppendTo[rows, {"map: fuzzy band (GeV), low and high", {fuzzyLow, fuzzyHigh}}];
AppendTo[rows, {"map: lowest cutoff for dark spinors as dark matter (GeV)", spinorLow}]; AppendTo[rows, {"map: lowest cutoff with all dark balls below 1e-11 solar masses (GeV)", ballLow}];
Print["map values: dark energy from ", deLow, " GeV; fuzzy ", fuzzyLow, " to ", fuzzyHigh, " GeV; dark spinors from ", spinorLow, " GeV; balls from ", ballLow, " GeV"];

Export["reports/model2v2/dark_figures_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"MF1 the IDA solution agrees with the Rust program (1 = yes)", If[ok1, 1, 0]}, {"MF2 f agrees (1 = yes)", If[ok2, 1, 0]}}], "TSV"];
Print["written figures/m2_axial_potential, m2_dark_energy_w, m2_w0_wa, m2_axial_start, m2_dark_ball, m2_dark_map (.pdf and .png)"];
Print[If[ok1 && ok2, "ALL CHECKS VERIFIED", "SOME CHECKS FAIL"]];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN model2v2_dark_figures_wolfram -->
Execution record of the program `model2v2_dark_figures_wolfram`:

```
program         model2v2_dark_figures_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/model2_dark_figures.wls
started (UTC)   2026-12-05T19:31:16Z
run time        5 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    18
output sha256   691b299408b5ca1e3a6ef4e0e35eaf754fb002e0eed88e4f009929aa7f50f6a1
```

Complete output of this execution (standard output and error output):

~~~~
MF2 f = 0.06619633373835780976225049638784113218`15. (Rust 0.066196333738), F of the Planck cutoff = 0.16592960182547772412575576428207335433`15., relative difference of f 5.405453862294962*^-12
MF1 F = 0.050000: w today                                             -0.820000015782322         relative difference: 1.9246733984346065*^-8
MF1 F = 0.050000: h^2 today                                           1.0000000010988042         relative difference: 1.0988041587722819*^-9
MF1 F = 0.100000: w today                                             -0.8200000687931186        relative difference: 8.389404704267633*^-8
MF1 F = 0.100000: h^2 today                                           1.0000000097087314         relative difference: 9.708731374402646*^-9
MF1 F = 0.165930: w today                                             -0.820000009219457         relative difference: 1.1243240338743021*^-8
MF1 F = 0.165930: h^2 today                                           1.0000000021939215         relative difference: 2.1939214889243885*^-9
MF1 F = 0.340000: w today                                             -0.8200000006573236        relative difference: 8.016141084254969*^-10
MF1 F = 0.340000: h^2 today                                           1.0000000003438294         relative difference: 3.4382940938826323*^-10
MF1 F = 1.000000: w today                                             -0.8200000000486499        relative difference: 5.932920821294374*^-11
MF1 F = 1.000000: h^2 today                                           1.0000000000008975         relative difference: 8.975042931069765*^-13
MF1 verified -- the IDA solution agrees with the Rust program (w today, h^2 today) within 2e-6
MF2 verified -- f from the closed form equals the Rust value within 1e-10 (the printed precision)

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
map values: dark energy from 3.678940088984587*^18 GeV; fuzzy 2.2874142836548906*^17 to 1.0816514325401074*^18 GeV; dark spinors from 4.3333333333333335*^-7 GeV; balls from 701831.0519661409 GeV
written figures/m2_axial_potential, m2_dark_energy_w, m2_w0_wa, m2_axial_start, m2_dark_ball, m2_dark_map (.pdf and .png)
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->
