# Dark matter and dark energy from the dark spinor: every field of the model examined, the changed potential, and its light axial mode
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 3

## 0. What this document is

This document answers items [3] and [6] of the task of PROJECT gq, as far as they concern dark matter and dark energy.
The task asks for an analysis of every possible identification of dark matter and of dark energy with the new fields of
the model (the superfluid of pairs of dark spinors, the new Goldstone bosons, the gauge bosons, even the zeugon), and it
says: if no viable identification exists, choose a new potential or a new gauge group.

The document does four things.

1. It examines every field of the model with its first potential (version 1). Result: there are several candidates for
   dark matter, each with conditions that are stated; there is **no** candidate for dark energy, because every vacuum
   energy that the model produces is negative.
2. As the task prescribes for that case, it changes the potential (version 2: one more quartic term, which gives the
   potential an axial symmetry when the mass parameter of the dark spinor vanishes). Nothing that was established with
   version 1 is lost. Version 2 has one new light field, the *axial mode*; in the one-loop approximation its mass is
   exactly twice the mass parameter of the dark spinor.
3. It computes whether the axial mode can be the dark energy (a field that rolls slowly down its potential), and
   compares the result with the current observations of the Dark Energy Survey and of the Dark Energy Spectroscopic
   Instrument. Result: it can, if three conditions are accepted, which are stated without softening in Section 6.5.
4. It computes whether the axial mode can instead be the dark matter, and collects all identifications in one table
   (Section 9).

Every number in this document was produced by a program that is printed in full in Appendix A together with the
command that runs it and its complete output: three Wolfram programs (one of them with ten exact checks named A1 to
A9, one with thirteen exact checks of the torsion formulas), three programs in Rust and one in Python. The three
numerical programs for the dark energy (Rust, Python, Wolfram) use three different methods and agree to seven digits.
Every symbol is defined in Section 1. Section 11 says plainly what is established, what is assumed, and what was not
done. Section 12 records how the results were obtained, including an error of a factor two that the assistant made in
the first version of the computation and corrected before this document was written.

## 1. Symbols and words

**Units.** $c=\hbar=1$. In the sections about the model, masses, energies and momenta are measured in units of the
momentum cutoff $\mathsf k_{\max}$ of the dark sector. In the sections about the universe ordinary units are used: electron
volts (eV; 1 meV $=10^{-3}$ eV, 1 keV $=10^{3}$ eV, 1 GeV $=10^{9}$ eV), solar masses $M_\odot$, parsecs (pc).

**Indices.** Greek letters $\mu,\nu=0,1,2,3$ label the coordinates of space-time; $\eta^{\mu\nu}={\rm diag}(1,-1,-1,-1)$;
$\iota=1,2,3$ labels the directions of dark isospin. A repeated index is summed.

**Matrices.** $1_n$ is the $n\times n$ unit matrix; $X\otimes Y$ the Kronecker product (the index of $X$ runs slower). The Pauli
matrices are $\sigma_1=\begin{pmatrix}0&1\\1&0\end{pmatrix}$, $\sigma_2=\begin{pmatrix}0&-i\\i&0\end{pmatrix}$,
$\sigma_3=\begin{pmatrix}1&0\\0&-1\end{pmatrix}$; written $\tau_\iota$ they act on the dark-isospin label. The Dirac matrices
(chiral basis) are $\gamma^0=\begin{pmatrix}0&1_2\\1_2&0\end{pmatrix}$, $\gamma^j=\begin{pmatrix}0&\sigma_j\\-\sigma_j&0\end{pmatrix}$
($j=1,2,3$), with $\gamma^\mu\gamma^\nu+\gamma^\nu\gamma^\mu=2\eta^{\mu\nu}1_4$. The chirality matrix is
$\gamma^{\rm ch}=i\gamma^0\gamma^1\gamma^2\gamma^3={\rm diag}(-1,-1,1,1)$; it anticommutes with every $\gamma^\mu$ and its square is $1_4$. For a
four-vector $k$, $\gamma\!\cdot\!k=\gamma^\mu k_\mu$ and $k^2=k^\mu k_\mu$.

**The model.**

| symbol | meaning |
|:--|:--|
| $\Psi$ | the dark spinor $\hat\Psi_{\rm ds}$: a quantized fermion field with eight anticommuting components, a four-component Dirac spinor that is also a doublet of dark isospin (members $(+)$ and $(-)$). It has no charge of the Standard Model. $\bar\Psi=\Psi^\dagger(\gamma^0\otimes1_2)$ |
| ${\rm SU}(2)_{\rm I}$, ${\rm U}(1)_{\rm N}$ | the compact gauge groups: dark isospin and dark fermion number. $g_{\rm I}$, $g_{\rm N}$: their couplings |
| ${\rm U}(1)_{\rm cust}$ | the custodial group: the rotations of dark isospin about the third axis, which the first breaking leaves unbroken |
| $\mathcal Y^\iota_\mu$, $\mathcal B_\mu$ | the gauge fields of ${\rm SU}(2)_{\rm I}$ and of ${\rm U}(1)_{\rm N}$ |
| $\mathcal Z_\mu=\mathcal Y^3_\mu$ | the zeugon: the massless gauge boson of ${\rm U}(1)_{\rm cust}$; a member $(+)$ has the zeugon charge $+\tfrac12g_{\rm I}$, a member $(-)$ the charge $-\tfrac12g_{\rm I}$ |
| $\mathcal Y^\pm_\mu$ | $(\mathcal Y^1_\mu\mp i\mathcal Y^2_\mu)/\sqrt2$: the two gauge bosons that become massive in the first breaking, with the mass $m_{\mathcal Y}$ and the zeugon charges $\pm g_{\rm I}$ |
| $S_\iota$, $P_\iota$ | the bilinears $S_\iota=\bar\Psi(1_4\otimes\tau_\iota)\Psi$ (scalar, isovector) and $P_\iota=\bar\Psi(i\gamma^{\rm ch}\otimes\tau_\iota)\Psi$ (pseudoscalar, isovector) |
| $V_{\rm ds}$ | the potential of the dark spinor. Version 1: $m_{\rm ds}\bar\Psi\Psi-\tfrac12G_{\rm P}\sum_\iota P_\iota^2$. Version 2: $m_{\rm ds}\bar\Psi\Psi-\tfrac12G_{\rm P}\sum_\iota(S_\iota^2+P_\iota^2)$ |
| $m_{\rm ds}$, $G_{\rm P}$ | the mass parameter of the dark spinor (it may be zero) and the quartic coupling (dimension mass$^{-2}$, positive) |
| $\Upsilon^\iota$, $\Xi^\iota$ | the order parameters: $\Upsilon^\iota=-G_{\rm P}\langle P_\iota\rangle$ (pseudoscalar) and, in version 2, $\Xi^\iota=-G_{\rm P}\langle S_\iota\rangle$ (scalar); both have the dimension of a mass |
| $\upsilon_\star$, $m_\star$ | the length of the order parameter in the vacuum, and the mass $m_\star=\sqrt{m_{\rm ds}^2+\upsilon_\star^2}$ of both members of the dark spinor after the first breaking |
| $\mathsf M_{\rm op}$, $\mathsf C$, $\mathsf\Gamma$, $\mathsf Z$, $m_{\rm mode}$ | (Sections 5.2 and 5.4) the mass matrix of the dark spinor for given order parameters; the matrix in the numerator of its propagator; the matrix through which a fluctuation of an order parameter couples to the dark spinor; the factor of the kinetic term of that fluctuation; its mass |
| $I_1(M)$, $I_2(M)$ | the two loop integrals $\int\frac{d^4k}{(2\pi)^4}\frac{1}{k^2+M^2}$ and $\int\frac{d^4k}{(2\pi)^4}\frac{1}{(k^2+M^2)^2}$ over Euclidean four-momenta with $\vert k\vert\le\mathsf k_{\max}$; $I_2(M,\mathsf p^2)$ is the same as $I_2$ with $(k^2+M^2)((k+\mathsf p)^2+M^2)$ in the denominator, for a four-momentum $\mathsf p$ |
| $\mathsf A_{\rm op}$, $\mathsf B_{\rm op}$, $M_\pm$ | (Section 5.2) two combinations of the order parameters, $m_{\rm ds}^2+\vert\vec\Xi\vert^2+\vert\vec\Upsilon\vert^2$ and $4\vert m_{\rm ds}\vec\Xi-\vec\Xi\times\vec\Upsilon\vert^2$, and the two masses $M_\pm^2=\mathsf A_{\rm op}\pm\sqrt{\mathsf B_{\rm op}}$ of the dark spinor that they give |
| $V(\upsilon)$, $V_2$ | the effective potential of version 1 as a function of the length $\upsilon$ of its order parameter (Section 2); the effective potential of version 2 (Section 5) |
| $\mathsf p$, $\delta\phi$ | (Section 5.4) the four-momentum of a fluctuation of an order parameter; the fluctuation of one of its components |
| $\mathsf F$ | (Section 5.4) the decay constant that belongs to the angle $\beta_{\rm A}$ of the spinor; $f_{\rm A}=\mathsf F/4$ |
| $\Gamma_{\rm Euler}$, $J_{1/4}$ | (Section 7) Euler's gamma function; the Bessel function of the first kind of order $\tfrac14$ |
| $\mu_{\rm N}$, $n_{\rm N}$, $\mathsf k_{\rm F}$ | the chemical potential and the density of dark fermion number; the Fermi momentum $\sqrt{\mu_{\rm N}^2-m_\star^2}$ |
| $G_{\rm pair}$, $\Delta_0$ | the coupling of the pairing interaction and the gap of the superfluid of pairs |
| $\rho_{\rm E}$, $P_{\rm E}$, $w_{\rm E}$, $c_{\rm s}$ | energy density, pressure, their ratio $w_{\rm E}=P_{\rm E}/\rho_{\rm E}$ (the equation of state) and the speed of sound of a fluid |

**The axial mode (new in this document).**

| symbol | meaning |
|:--|:--|
| $\beta_{\rm A}$ | the angle of the axial transformation of the dark spinor, $\Psi\to\exp(i\beta_{\rm A}\gamma^{\rm ch}\otimes1_2)\Psi$ |
| $\alpha_{\rm A}$ | the angle between the scalar and the pseudoscalar order parameter when they are parallel: $\Xi^\iota=\upsilon\cos\alpha_{\rm A}\,n^\iota$, $\Upsilon^\iota=\upsilon\sin\alpha_{\rm A}\,n^\iota$ ($n$ a unit vector). The axial transformation changes it by $2\beta_{\rm A}$ |
| $\vartheta_{\rm A}$ | the axial angle $2\alpha_{\rm A}$; the potential of the angle has the period $2\pi$ in $\vartheta_{\rm A}$, its top at $\vartheta_{\rm A}=0$ and its bottom at $\vartheta_{\rm A}=\pi$ |
| $\mathfrak a$ | the axial mode: the field $f_{\rm A}\vartheta_{\rm A}(x)$, which has the standard kinetic term $\tfrac12\partial_\mu\mathfrak a\,\partial^\mu\mathfrak a$ |
| $f_{\rm A}$, $m_{\rm A}$, $V_{\rm A0}$ | the decay constant of the axial angle, the mass of the axial mode, and the height of its potential $V_{\rm A}(\vartheta_{\rm A})=\tfrac12V_{\rm A0}(1+\cos\vartheta_{\rm A})$ |
| $\delta_{\rm A}$ | the displacement of $\vartheta_{\rm A}$ from the top of its potential at the start of the computation (redshift 99) |
| $\theta_{\rm i}$ | (Section 7 only) the displacement of $\vartheta_{\rm A}$ from the *bottom* of its potential before the field starts to oscillate |

**Gravity and the universe.**

| symbol | meaning |
|:--|:--|
| $G_{\rm Newton}$, $\kappa_{\rm E}$ | Newton's constant; $\kappa_{\rm E}=8\pi G_{\rm Newton}$ |
| $M_{\rm Pl}$, $\bar M_{\rm Pl}$ | the Planck mass $M_{\rm Pl}=G_{\rm Newton}^{-1/2}=1.2209\times10^{19}$ GeV, and the reduced Planck mass $\bar M_{\rm Pl}=\kappa_{\rm E}^{-1/2}=M_{\rm Pl}/\sqrt{8\pi}=2.4353\times10^{18}$ GeV |
| $a_{\rm FL}$, $H_{\rm FL}$, $z$ | the scale factor of the spatially flat Friedmann-Lemaitre-Robertson-Walker universe (1 today), the Hubble rate $\dot a_{\rm FL}/a_{\rm FL}$, and the redshift $z=1/a_{\rm FL}-1$ |
| $H_0$, $\mathsf h$, $\mathsf N$ | the Hubble rate today; $\mathsf h=H_{\rm FL}/H_0$; $\mathsf N=\ln a_{\rm FL}$ (the programs call it `l`) |
| $\rho_{\rm crit}$ | the critical density $3H_0^2\bar M_{\rm Pl}^2$ |
| $\Omega_{\rm mat}$, $\Omega_{\rm rad}$, $\Omega_{\rm cdm}$, $\Omega_{\rm A}$ | present energy densities in units of $\rho_{\rm crit}$: of all matter, of radiation, of cold dark matter, of an oscillating axial mode. (The letter $\Omega$ with a roman subscript is always such a ratio in this document.) |
| $F_{\rm A}$ | the decay constant in units of the reduced Planck mass, $f_{\rm A}/\bar M_{\rm Pl}$ |
| $\mathsf v_0$, $\mathsf y$ | $V_{\rm A0}/\rho_{\rm crit}$; $\mathsf y=F_{\rm A}\,d\vartheta_{\rm A}/d\mathsf N$ |
| $w_{\rm de}$ | the equation of state of the axial mode as dark energy (pressure over energy density) |
| $w_0$, $w_a$ | the two numbers of the straight-line description $w_{\rm de}\approx w_0+w_a(1-a_{\rm FL})$ that the surveys report |
| $\xi_{\mathcal Z}$, $\Delta N_{\rm eff}$ | the temperature of a gas of zeugons divided by the temperature of the photons; the energy density of extra radiation in units of the energy density of one kind of neutrino |
| $R_{\rm ball}$, $M_{\rm ball}$, $\mu_{\rm c}$, $m_{\rm gr}(r)$ | radius and mass of a static ball of the superfluid ("dark ball"), and the chemical potential at its centre; the mass inside the radius $r$ |
| $\mathsf K_{\rm gas}$, $C_{\rm LE}$ | (Section 4.2) the constant in the pressure of a cold gas of fermions, and the constant in the relation between the mass and the radius of a ball of such a gas |
| $\Theta_{\mu\nu}$, $\mathcal J^\mu_{\rm ax}$ | the energy-momentum tensor; the axial current $\bar\Psi(\gamma^\mu\gamma^{\rm ch}\otimes1_2)\Psi$ |

**Words.** *Dark matter*: matter that is known only by its gravity; today its pressure is negligible ("cold"), and its
density is $\Omega_{\rm cdm}\rho_{\rm crit}$ with $\Omega_{\rm cdm}\approx0.26$. *Dark energy*: whatever makes the expansion of the universe
accelerate; a component does so only if its equation of state is below $-\tfrac13$, and the observed one is close to $-1$
and makes up about $0.69$ of $\rho_{\rm crit}$. *Cosmological constant*: an energy density of the vacuum that does not change;
its equation of state is exactly $-1$. *Order parameter*: a quantity that vanishes in the symmetric state and not in the
state of broken symmetry. *Goldstone mode*: the massless wave that belongs to a spontaneously broken continuous symmetry;
if the symmetry is in addition broken slightly by a term of the Lagrangian, the mode has a small mass and is called a
*pseudo-Goldstone mode*. *Higgs mechanism*: in a gauge theory the Goldstone mode is absorbed by the gauge field of the
broken symmetry, which becomes massive. *Decay constant*: the constant that turns an angle into a field
with the standard kinetic term (here $f_{\rm A}$, which turns the axial angle $\vartheta_{\rm A}$ into the field $f_{\rm A}\vartheta_{\rm A}$). *One-loop approximation*: the fermions are integrated out once, with the
order parameters as fixed backgrounds (also called the mean-field approximation, or, for the collective modes, the
random-phase approximation). *Thawing*: a field that the expansion holds fixed at early times and that begins to move
only recently. *Phase-space bound*: the lower bound on the mass of a fermion that follows from the Pauli principle
when a given mass must fit into a given volume with given velocities.

## 2. The model, and what is taken as given

**The fields and the symmetry.** The dark spinor $\Psi$ feels gravity and the gauge fields of the compact group
${\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}$, and nothing else. Its Lagrangian in flat space-time is
$$\mathcal L=\bar\Psi\,i\gamma^\mu\big(\partial_\mu-ig_{\rm I}\mathcal Y^\iota_\mu\,\tfrac12\tau_\iota-ig_{\rm N}\mathcal B_\mu\big)\Psi-V_{\rm ds}
-\tfrac14\mathcal Y^\iota_{\mu\nu}\mathcal Y^{\iota\,\mu\nu}-\tfrac14\mathcal B_{\mu\nu}\mathcal B^{\mu\nu},$$
with the field strengths $\mathcal Y^\iota_{\mu\nu}$ and $\mathcal B_{\mu\nu}$ of the two gauge fields (the matrices $\gamma^\mu$ act on the Dirac
index, $\tau_\iota$ on the isospin index). In a curved space-time the derivative also contains the spin connection, and
gravity obeys Einstein's equations $R_{\mu\nu}-\tfrac12g_{\mu\nu}R=\kappa_{\rm E}\Theta_{\mu\nu}$.

**Version 1 of the potential and the first breaking.** $V_{\rm ds}=m_{\rm ds}\bar\Psi\Psi-\tfrac12G_{\rm P}\sum_\iota P_\iota^2$. In the mean field
$P_\iota$ is replaced by its expectation value plus a fluctuation; with $\Upsilon^\iota=-G_{\rm P}\langle P_\iota\rangle$ the dark spinor
has the mass matrix $m_{\rm ds}1_8+i\gamma^{\rm ch}\otimes\Upsilon^\iota\tau_\iota$ and the vacuum has the energy density
$$V(\upsilon)=\frac{\upsilon^2}{2G_{\rm P}}-4\int\frac{d^4k}{(2\pi)^4}\ln\frac{k^2+m_{\rm ds}^2+\upsilon^2}{k^2+m_{\rm ds}^2},\qquad \upsilon=\vert\vec\Upsilon\vert ,$$
measured from $\upsilon=0$ (each of the two Dirac fermions of mass $M$ contributes $-2\int\frac{d^4k}{(2\pi)^4}\ln(k^2+M^2)$). For
$G_{\rm P}$ above a critical value the minimum is at $\upsilon_\star\ne0$, where
$$\frac{1}{G_{\rm P}}=8\,I_1(m_\star),\qquad I_1(M)=\frac{1}{16\pi^2}\Big[\mathsf k_{\max}^2-M^2\ln\Big(1+\frac{\mathsf k_{\max}^2}{M^2}\Big)\Big]$$
(the *gap equation*; it fixes $m_\star$, whatever $m_{\rm ds}$ is). The order parameter points in some direction of isospin
space, called the third; ${\rm SU}(2)_{\rm I}$ is broken to ${\rm U}(1)_{\rm cust}$. The bosons $\mathcal Y^\pm_\mu$ absorb the two Goldstone modes and
become massive; the zeugon stays massless. Benchmark of the project: $m_{\rm ds}=0.05$, $G_{\rm P}=30$ (units of $\mathsf k_{\max}$), for which
$\upsilon_\star=0.425417$, $m_\star=0.428345$ and $V(\upsilon_\star)-V(0)=-5.834\times10^{-4}\,\mathsf k_{\max}^4$ (recomputed by the Rust program
`darkenergy`, Appendix A.3).

**The pairing and the superfluid.** The zeugon attracts a member $(+)$ to a member $(-)$. At a non-zero density of dark
fermion number (chemical potential $\mu_{\rm N}>m_\star$) the dark spinors near the Fermi surface form pairs of spin zero, and
the pairs condense. The project models this with a pairing interaction of constant strength $G_{\rm pair}$ that acts
between the four fermion modes (two members, two spin states) up to the cutoff. With $\epsilon_k=\sqrt{k^2+m_\star^2}$,
$\xi^\mp_k=\epsilon_k\mp\mu_{\rm N}$, $E^\mp_k=\sqrt{(\xi^\mp_k)^2+\Delta_0^2}$ and $\int_k=\frac{1}{2\pi^2}\int_0^{\mathsf k_{\max}}k^2dk$, the gap $\Delta_0$ and the
thermodynamic functions at zero temperature are
$$\frac{1}{G_{\rm pair}}=\int_k\Big[\frac{1}{E^-_k}+\frac{1}{E^+_k}\Big],\qquad
P_{\rm E}=4\int_k\max(\mu_{\rm N}-\epsilon_k,\,0)-V_{\rm cond},$$
$$V_{\rm cond}=\frac{\Delta_0^2}{G_{\rm pair}}-2\int_k\big[(E^-_k-\vert\xi^-_k\vert)+(E^+_k-\xi^+_k)\big],$$
$$n_{\rm N}=\frac{dP_{\rm E}}{d\mu_{\rm N}},\qquad\rho_{\rm E}=\mu_{\rm N}n_{\rm N}-P_{\rm E},\qquad w_{\rm E}=\frac{P_{\rm E}}{\rho_{\rm E}},\qquad c_{\rm s}^2=\frac{dP_{\rm E}}{d\rho_{\rm E}}$$
($V_{\rm cond}<0$ is the condensation energy). Benchmark: $\mu_{\rm N}=0.6$, $G_{\rm pair}=12$, for which
$\Delta_0=0.0944$ and $V_{\rm cond}=-1.154\times10^{-4}\,\mathsf k_{\max}^4$ (the Rust program `eos`, Appendix A.6). The pressure is measured from
the state without particles.

**What is taken as given.** That the pairs condense, with the pairing model just described; that the dark spinor has
no interaction with the particles of the Standard Model; the benchmark values. All numbers in units of $\mathsf k_{\max}$ are for
the benchmark; the cutoff $\mathsf k_{\max}$ itself is a free scale, and much of this document is about what value it must have
for each identification.

## 3. What a candidate must do

**For dark matter.** (i) Its pressure must be negligible long before today: $w_{\rm E}\ll1$ and $c_{\rm s}\ll1$ from the time
when the universe was about $10^5$ times smaller. (ii) It must be stable over the age of the universe. (iii) It must
clump into galaxies; for fermions this gives the phase-space bound. (iv) Its particles must not scatter from each
other too strongly: observed clusters of galaxies and the shapes of the halos of galaxies show that dark matter is
nearly collisionless. (v) It must be there in the right amount, $\Omega_{\rm cdm}\approx0.26$; a complete theory explains the amount, a
candidate at least must not contradict it.

**For dark energy.** (i) An equation of state below $-\tfrac13$ today, and close to $-1$. (ii) The right amount, about $0.69$
of the critical density, which is the tiny energy density $(2.24\ {\rm meV})^4$. (iii) Not too much of it in the past.

**For everything.** (i) No contradiction with the measured amount of radiation in the early universe (the number
$\Delta N_{\rm eff}$). (ii) Consistency of the gauge theory itself: a homogeneous universe cannot carry a net charge of a
massless gauge field (Section 4.2).

**The observations used** (the values of the Planck 2018 analysis, typed into the Python program of Appendix A.4):
$H_0=67.4$ km s$^{-1}$ Mpc$^{-1}=1.4377\times10^{-33}$ eV; $\Omega_{\rm mat}=0.315$; cold dark matter $\Omega_{\rm cdm}=0.120/0.674^2=0.264$; the
number of kinds of neutrinos measured from the radiation, $2.99\pm0.17$, against the standard value $3.044$. Then
$\rho_{\rm crit}=3.678\times10^{-11}\ {\rm eV}^4$, the dark energy density is $(2.240\ {\rm meV})^4$ and the dark matter density
$(1.765\ {\rm meV})^4$.

## 4. Version 1: every field of the model examined

### 4.1 The vacuum energies: all negative, so no dark energy

A constant energy density of the vacuum acts as dark energy only if it is positive. The model with version 1 has
three vacuum energies that can be computed, and all three are negative:

| vacuum energy | value | where it comes from |
|:--|:--|:--|
| of the first breaking | $V(\upsilon_\star)-V(0)=-5.834\times10^{-4}\,\mathsf k_{\max}^4$ | Section 2; Rust program `darkenergy` |
| of the pairing (inside matter of density $n_{\rm N}$ only) | $V_{\rm cond}=-1.154\times10^{-4}\,\mathsf k_{\max}^4$ at the benchmark | Section 2; Rust program `eos` |
| of torsion | $-\tfrac{3}{32}\kappa_{\rm E}m_\star^2/G_{\rm P}^2=-1.91\times10^{-5}\,\kappa_{\rm E}\mathsf k_{\max}^6$ | below; Wolfram program `check_torsion.wls` |

*The torsion term.* When the spin connection is treated as an independent field (the gauge field of the local Lorentz
group, as in the gauge theory of gravitation), its field equation makes the torsion of space-time proportional to the
axial current of the dark spinor, and eliminating it leaves a contact interaction in the Lagrangian,
$+\tfrac{3}{16}\kappa_{\rm E}\,\mathcal J^\mu_{\rm ax}\mathcal J_{{\rm ax}\,\mu}$ (checks T4 and T5 of Appendix A.8). In the vacuum of the first breaking
$\langle\mathcal J^\mu_{\rm ax}\mathcal J_{{\rm ax}\,\mu}\rangle=+32\,m_\star^2I_1^2$ (check T6), and with the gap equation $I_1=1/(8G_{\rm P})$ the energy density is
shifted by $-\tfrac{3}{16}\kappa_{\rm E}\cdot32m_\star^2/(64G_{\rm P}^2)=-\tfrac{3}{32}\kappa_{\rm E}m_\star^2/G_{\rm P}^2$. For the benchmark this is
$-1.91\times10^{-5}\kappa_{\rm E}\mathsf k_{\max}^6$; it is first order in $\kappa_{\rm E}$ and depends on the cutoff, so it is an estimate.

*What cannot be computed.* The zero from which an energy density of the vacuum is counted is not fixed by a theory
of this kind: a constant may be added to $V_{\rm ds}$. No choice of that constant is explained by the model, and to choose it
positive and of the size $(2.24\ {\rm meV})^4$ would be to put the cosmological constant in by hand; that is not an
identification of dark energy with a field of the model. This document therefore does what is usually done: it sets
the energy density of the true vacuum to zero and asks whether a field of the model, displaced from its vacuum value,
can be the dark energy. With version 1 no field can (Sections 4.2 to 4.5): **version 1 has no candidate for dark
energy.**

### 4.2 The gas of dark spinors and the superfluid of pairs

**Equation of state.** The table gives the equation of state of the superfluid for decreasing density (Rust program
`eos`; units of $\mathsf k_{\max}$):

| $\mu_{\rm N}$ | $\mathsf k_{\rm F}$ | $\Delta_0$ | $n_{\rm N}$ | $w_{\rm E}$ | $c_{\rm s}^2$ |
|:--|:--|:--|:--|:--|:--|
| 0.80 | 0.6757 | 0.1760 | $2.47\times10^{-2}$ | 0.2160 | 0.3048 |
| 0.60 | 0.4201 | 0.0944 | $7.04\times10^{-3}$ | 0.1149 | 0.1659 |
| 0.50 | 0.2579 | 0.0294 | $1.46\times10^{-3}$ | 0.0544 | 0.0784 |
| 0.46 | 0.1677 | 0.00676 | $3.44\times10^{-4}$ | 0.0269 | 0.0407 |
| 0.44 | 0.1006 | 0.00068 | $6.93\times10^{-5}$ | 0.0106 | 0.0172 |

The pressure is always positive and falls faster than the energy density: as the universe expands, $w_{\rm E}$ and $c_{\rm s}^2$
tend to zero like $\mathsf k_{\rm F}^2/(5m_\star^2)$ and $\mathsf k_{\rm F}^2/(3m_\star^2)$, the values of a cold gas of fermions. A component with $w_{\rm E}>0$ slows
the expansion down. So the gas of dark spinors, paired or not, **cannot be dark energy, and it is a candidate for dark
matter.**

**How cold it is today.** A gas of four fermion modes of mass $m_\star$ with the density of the dark matter,
$n_{\rm N}=\Omega_{\rm cdm}\rho_{\rm crit}/m_\star=2\mathsf k_{\rm F}^3/(3\pi^2)$, has the Fermi velocity $\mathsf k_{\rm F}/m_\star$ and the equation of state
$\mathsf k_{\rm F}^2/(5m_\star^2)$ of the table (Python program, Appendix A.4):

| $m_\star$ | Fermi velocity today (units of $c$) | $w_{\rm E}$ today |
|:--|:--|:--|
| 0.3 keV | $2.6\times10^{-7}$ | $1.4\times10^{-14}$ |
| 1 keV | $5.2\times10^{-8}$ | $5.5\times10^{-16}$ |
| 1 GeV | $5.2\times10^{-16}$ | $5.5\times10^{-32}$ |
| $0.43\,M_{\rm Pl}$ | $5.8\times10^{-41}$ | $6.7\times10^{-82}$ |

Criterion (i) is met by a wide margin for every mass above the phase-space bound.

**The phase-space bound.** Fermions cannot be packed more densely than the Pauli principle allows. The smallest
galaxies that are dominated by dark matter hold about $10^7M_\odot$ within about 300 pc. A cold gas of four fermion modes of
mass $m$, held together by its own gravity, has the pressure $P_{\rm E}=\mathsf K_{\rm gas}\rho_{\rm E}^{5/3}$ with $\mathsf K_{\rm gas}=\tfrac15(6\pi^2/4)^{2/3}m^{-8/3}$, and its mass and
radius obey $M_{\rm ball}R_{\rm ball}^3=C_{\rm LE}/(G_{\rm Newton}^3m^8)$ with $C_{\rm LE}=22.967$ (computed in the Python program from the Lane-Emden
function of index $3/2$). The gas fits into such a galaxy only if $m_\star\ge0.30$ keV. This estimate agrees in order of
magnitude with the published bound from the observed galaxies, $m\ge0.13$ keV (95 per cent confidence, the
model-independent bound of Alvey and others, 2021; read from the abstract).

**Is the dark matter a superfluid?** The gap falls very fast when the density falls: in the table above, from
$\mathsf k_{\rm F}=0.168$ to $\mathsf k_{\rm F}=0.101$ the gap falls by a factor of ten, which is the behaviour
$\Delta_0\propto\exp(-0.58\,\mathsf k_{\max}/\mathsf k_{\rm F})$ of weak pairing. At the density of the dark matter today
$\mathsf k_{\rm F}/\mathsf k_{\max}$ is at most about $10^{-7}$, and the gap of this pairing model is zero for every practical purpose (smaller than
$e^{-10^6}\mathsf k_{\max}$). **At cosmic densities the dark matter of this model is a cold gas of unpaired dark spinors, not a
superfluid.** The superfluid exists where the density is of the order $\mathsf k_{\max}^3$: in the early universe, if the dark
sector was ever that dense, and inside the dark balls of Section 4.3. (A dilute gas could still be a superfluid if a
member $(+)$ and a member $(-)$ formed bound states by exchanging zeugons, as an electron and a proton form an atom, and
if those bosons condensed; this is not computed in this project.)

**Collisions.** The members $(+)$ and $(-)$ are oppositely charged under the massless zeugon, with the strength
$\alpha_{\mathcal Z}=g_{\rm I}^2/(16\pi)$ in the place of the fine-structure constant. Dark matter with such a long-range force has been
studied: the demand that it be collisionless in galaxies was first found to require a strength below about $10^{-4}$
for particles of 1000 GeV (Ackerman and others, 2009), and a later analysis found this bound to be much weaker, so that
even the strength of electromagnetism is allowed for particles of about 100 GeV (Agrawal and others, 2017); both read
from the abstracts. The rate of collisions by such a force is proportional to $\alpha_{\mathcal Z}^2$ times the mass density, divided by $m_\star^3$ and by the
third power of the velocity (the Rutherford cross section, proportional to $\alpha_{\mathcal Z}^2/m_\star^2$ divided by the fourth power of the
velocity, times the number density, times the velocity), so at a given place the allowed
$\alpha_{\mathcal Z}$ grows like $m_\star^{3/2}$: heavy dark spinors are safe, light ones need a small $g_{\rm I}$. For $m_\star$ of the order of 1 keV the
bound is very strong ($\alpha_{\mathcal Z}$ below about $3\times10^{-18}$ by this scaling from the first analysis; that is an extrapolation
over nine powers of ten in the mass, not a published number).

**The charge of dark fermion number.** A gas with a net density $n_{\rm N}$ of dark fermion number carries a net charge
of the gauge field $\mathcal B_\mu$. That is a problem that the earlier documents of the project did not state. (i) Two dark
spinors repel each other with the potential $g_{\rm N}^2/(4\pi r)$ and attract each other by gravity with
$-m_\star^2/(M_{\rm Pl}^2r)$; gravity wins only if
$$g_{\rm N}<\sqrt{4\pi}\,\frac{m_\star}{M_{\rm Pl}} ,$$
which is $1.2\times10^{-19}$ for $\mathsf k_{\max}=1$ GeV and $1.5$ for $\mathsf k_{\max}=M_{\rm Pl}$ (Python program). (ii) A homogeneous and isotropic
universe cannot carry a net charge of a massless gauge field at all: Gauss's law would demand an electric field, which
would have to point in some direction. So wherever this document considers a net density of dark spinors (the gas, the
superfluid, the dark balls), it assumes that $g_{\rm N}$ is zero or below the bound above: **dark fermion number must be, in
effect, a global symmetry.** The condensate of pairs is then a true superfluid, with a sound wave as its Goldstone
mode. A universe with as many dark spinors as antiparticles would have no net charge, but also no Fermi surface and
no pairing.

**The amount.** Nothing in the model fixes the number of dark spinors in the universe. For dark spinors as heavy as
$10^{-2}M_{\rm Pl}$ or more, which interact with ordinary matter only through gravity, a published analysis concludes that
production by gravity alone after inflation is already ruled out by the absence of gravitational waves in the cosmic
microwave background (Garny, Sandora and Sloth, 2016; read from the abstract; this matters in Section 8).

### 4.3 Dark balls

A lump of the superfluid held together by its own gravity is a static solution of Einstein's equations, the equations
of hydrostatic equilibrium
$$\frac{dP_{\rm E}}{dr}=-\frac{G_{\rm Newton}\,(\rho_{\rm E}+P_{\rm E})\,(m_{\rm gr}+4\pi r^3P_{\rm E})}{r\,(r-2G_{\rm Newton}m_{\rm gr})},\qquad\frac{dm_{\rm gr}}{dr}=4\pi r^2\rho_{\rm E},$$
with the equation of state of Section 2 ($m_{\rm gr}(r)$ is the mass inside the radius $r$). In the units $M_{\rm Pl}/\mathsf k_{\max}^2$ for
lengths and $M_{\rm Pl}^3/\mathsf k_{\max}^2$ for masses they contain no parameter. The Rust program `gravity` (Appendix A.7) solves them: the
balls form a one-parameter family, and the largest mass is
$$M_{\max}=1.2407\,\frac{M_{\rm Pl}^3}{\mathsf k_{\max}^2}\quad\text{with the radius}\quad 13.486\,\frac{M_{\rm Pl}}{\mathsf k_{\max}^2}$$
(central chemical potential $0.530\,\mathsf k_{\max}$; without pairing the largest mass would be $1.4809$, so the pairing lowers
it by 16 per cent). In ordinary units (Python program):

| $\mathsf k_{\max}$ | largest mass | its radius |
|:--|:--|:--|
| 1 GeV | $2.02\,M_\odot$ | 32.5 km |
| $4.5\times10^{5}$ GeV | $1.0\times10^{-11}\,M_\odot$ | $1.6\times10^{-7}$ m |
| $4.5\times10^{8}$ GeV | $1.0\times10^{-17}\,M_\odot$ | $1.6\times10^{-13}$ m |
| $M_{\rm Pl}$ | $1.4\times10^{-38}\,M_\odot$ ($1.24\,M_{\rm Pl}$) | $2.2\times10^{-34}$ m |

Inside a ball the matter is dense ($\mu_{\rm N}$ of the order $\mathsf k_{\max}$) and the gap is large: the balls are the place where the
superfluid of the project really exists. **Dark balls are a candidate for dark matter** of the kind called compact
objects. Compact objects heavier than about $10^{-11}M_\odot$ are excluded as the main part of the dark matter by
gravitational microlensing, while lighter ones are not (published values for this limit lie between $4\times10^{-12}$ and
$10^{-10}M_\odot$; the open window quoted for black holes begins at about $3.5\times10^{-17}M_\odot$, but that lower end comes from the
evaporation of black holes and does not apply to balls of fermions).
Balls lighter than the largest one exist for every cutoff; all balls are lighter than $10^{-11}M_\odot$ if
$\mathsf k_{\max}\ge4.5\times10^5$ GeV. Conditions: $g_{\rm N}$ below the bound of Section 4.2 (for $\mathsf k_{\max}=4.5\times10^5$ GeV:
$g_{\rm N}<5.6\times10^{-14}$); and a process that makes the balls in the early universe, which is not studied in this project. For
a cutoff near the Planck mass the balls have the Planck mass and the Planck size, where Einstein's equations cannot be
trusted: there the balls are not a candidate.

### 4.4 The gauge bosons

**The zeugon** is massless. A gas of zeugons is radiation ($w_{\rm E}=\tfrac13$): it can be neither dark matter nor dark
energy. It is *dark radiation*, and the measured amount of radiation limits it. A gas of zeugons (two polarization
states) with the temperature $\xi_{\mathcal Z}$ times that of the photons adds
$$\Delta N_{\rm eff}=\frac87\Big(\frac{11}{4}\Big)^{4/3}\xi_{\mathcal Z}^4=4.403\,\xi_{\mathcal Z}^4 .$$
With the measured $2.99\pm0.17$ and the standard $3.044$, two standard deviations allow $\Delta N_{\rm eff}\le0.286$, that is
$\xi_{\mathcal Z}\le0.505$: **the dark sector must be colder than about half the temperature of the photons** (if it is in thermal
equilibrium with itself). This is a consistency condition and a prediction: a non-zero $\Delta N_{\rm eff}$.

**The two massive bosons,** $\mathcal Y^\pm_\mu$, have the mass $m_{\mathcal Y}=2g_{\rm I}\upsilon_\star\sqrt{I_2(m_\star)}=0.0684\,g_{\rm I}\,\mathsf k_{\max}$ (from the kinetic term of the Goldstone
modes, check A8 of Section 5.4) and the zeugon charges $\pm g_{\rm I}$. A boson $\mathcal Y^+$ could decay only into a dark spinor
$(+)$ and the antiparticle of a dark spinor $(-)$, which needs $m_{\mathcal Y}>2m_\star$, that is $g_{\rm I}>12.5$. For every weak coupling
the bosons $\mathcal Y^\pm$ are therefore **stable** (they are the lightest particles with a whole unit of zeugon charge), and a
population with as many $\mathcal Y^+$ as $\mathcal Y^-$ is a **further candidate for dark matter**, lighter than the dark spinor by the factor
$0.16\,g_{\rm I}$. Their amount would be fixed by their annihilation into zeugons in the early universe; this standard
computation was not done in this project. Their collisions are limited as in Section 4.2.

**The boson of dark fermion number,** $\mathcal B_\mu$, must decouple ($g_{\rm N}\to0$, Section 4.2); it is then one more kind of radiation, or absent.

### 4.5 The collective modes

The first breaking has three collective modes of the order parameter $\Upsilon^\iota$. Two are the Goldstone modes, absorbed by
$\mathcal Y^\pm_\mu$. The third, the *amplitude mode* (the fluctuation of the length $\upsilon$), has the mass $2\upsilon_\star=0.851\,\mathsf k_{\max}$ (check A8,
Section 5.4); it is heavier than two bosons $\mathcal Y^\pm$ for $g_{\rm I}<6.2$ and decays into them. It is neither dark matter nor dark
energy. The second breaking (the pairing) has a sound wave, which exists only inside the superfluid, and its own
amplitude mode. **No collective mode of version 1 is a candidate.**

### 4.6 Result for version 1

Dark matter: three candidates (the cold gas of dark spinors, dark balls, the bosons $\mathcal Y^\pm$), each with conditions. Dark
radiation: the zeugon. Dark energy: none. The task prescribes what follows.

## 5. Version 2 of the potential

### 5.1 The change, and the symmetry it brings

Version 2 adds to the potential the square of the scalar partner of each pseudoscalar bilinear, with the same coupling:
$$V_{\rm ds}=m_{\rm ds}\bar\Psi\Psi-\tfrac12G_{\rm P}\sum_{\iota=1}^3\big(S_\iota^2+P_\iota^2\big),\qquad S_\iota=\bar\Psi(1_4\otimes\tau_\iota)\Psi,\quad P_\iota=\bar\Psi(i\gamma^{\rm ch}\otimes\tau_\iota)\Psi .$$
The gauge group is not changed, and no new parameter appears. The reason for this choice is one transformation, the
*axial transformation*
$$\Psi\to\mathsf R\Psi,\qquad\mathsf R=\exp(i\beta_{\rm A}\gamma^{\rm ch}\otimes1_2),\qquad\text{so that}\qquad\bar\Psi\to\bar\Psi\,\mathsf R$$
(because $\gamma^{\rm ch}$ anticommutes with $\gamma^0$). Check A1 of Appendix A.2 verifies with the matrices themselves that
$$\mathsf R\,(\gamma^\mu\otimes1_2)\,\mathsf R=\gamma^\mu\otimes1_2,\qquad
S_\iota\to\cos(2\beta_{\rm A})\,S_\iota+\sin(2\beta_{\rm A})\,P_\iota,\qquad P_\iota\to\cos(2\beta_{\rm A})\,P_\iota-\sin(2\beta_{\rm A})\,S_\iota ,$$
$$\bar\Psi\Psi\to\cos(2\beta_{\rm A})\,\bar\Psi\Psi+\sin(2\beta_{\rm A})\,\bar\Psi(i\gamma^{\rm ch}\otimes1_2)\Psi .$$
The kinetic term and the couplings to the gauge fields are invariant. The pair $(S_\iota,P_\iota)$ turns like a vector in a
plane, **by twice the angle of the spinor**, so $S_\iota^2+P_\iota^2$ and the quartic term are invariant. The mass term is not.
Therefore: **without the mass parameter the theory has an exact axial symmetry, and the mass parameter is the only
term that breaks it** (the symmetry is exact for $m_{\rm ds}=0$). Version 1, with $P_\iota^2$ alone, has no such symmetry for any $m_{\rm ds}$.

### 5.2 The mean field of version 2

With the two order parameters $\Xi^\iota=-G_{\rm P}\langle S_\iota\rangle$ and $\Upsilon^\iota=-G_{\rm P}\langle P_\iota\rangle$ the mass matrix of the dark spinor is
$$\mathsf M_{\rm op}=m_{\rm ds}1_8+1_4\otimes\Xi^\iota\tau_\iota+i\gamma^{\rm ch}\otimes\Upsilon^\iota\tau_\iota .$$
Check A2 (twelve random cases with exact rational numbers, and once with symbols) proves that
$$\det(\gamma\!\cdot\!k\otimes1_2-\mathsf M_{\rm op})=\big[(k^2)^2-2\mathsf A_{\rm op}\,k^2+\mathsf A_{\rm op}^2-\mathsf B_{\rm op}\big]^2$$
with
$$\mathsf A_{\rm op}=m_{\rm ds}^2+\vert\vec\Xi\vert^2+\vert\vec\Upsilon\vert^2,\qquad\mathsf B_{\rm op}=4\,\big\vert m_{\rm ds}\vec\Xi-\vec\Xi\times\vec\Upsilon\big\vert^2 :$$
the dark spinor splits into two Dirac fermions with the squared masses $M_\pm^2=\mathsf A_{\rm op}\pm\sqrt{\mathsf B_{\rm op}}$, and the energy density
of the vacuum, measured from $\vec\Xi=\vec\Upsilon=0$, is
$$V_2(\vec\Xi,\vec\Upsilon)=\frac{\vert\vec\Xi\vert^2+\vert\vec\Upsilon\vert^2}{2G_{\rm P}}-2\sum_{\pm}\int\frac{d^4k}{(2\pi)^4}\ln\frac{k^2+M_\pm^2}{k^2+m_{\rm ds}^2} .$$

**Without the mass parameter** ($m_{\rm ds}=0$). Parallel order parameters, $\Xi^\iota=\upsilon\cos\alpha_{\rm A}n^\iota$ and $\Upsilon^\iota=\upsilon\sin\alpha_{\rm A}n^\iota$, give $\mathsf B_{\rm op}=0$ and
$M_\pm^2=\upsilon^2$ for every $\alpha_{\rm A}$: the energy does not depend on the angle. This is the flat direction of the axial
symmetry (the Rust program finds the same energy at five angles to $4\times10^{-19}$). The minimum is at
$\upsilon_\star=0.428345\,\mathsf k_{\max}$, with $V_2=-6.0456\times10^{-4}\,\mathsf k_{\max}^4$. Order parameters that are not parallel cost energy: with the
same lengths and an angle of 30, 60 and 90 degrees between $\vec\Xi$ and $\vec\Upsilon$ the energy is higher by $1.11\times10^{-4}$,
$3.49\times10^{-4}$ and $4.81\times10^{-4}\,\mathsf k_{\max}^4$. So the vacuum has parallel order parameters, and its only freedom, apart
from the direction $n^\iota$ in isospin space, is the angle $\alpha_{\rm A}$.

**With the mass parameter** ($m_{\rm ds}>0$). With parallel order parameters check A3 gives $\mathsf B_{\rm op}=4m_{\rm ds}^2\upsilon^2\cos^2\alpha_{\rm A}$, so
$$M_\pm^2=m_{\rm ds}^2+\upsilon^2\pm2m_{\rm ds}\upsilon\,\vert\cos\alpha_{\rm A}\vert .$$

### 5.3 The potential of the angle

Expanding the logarithms in $m_{\rm ds}$ (check A4), the terms that depend on the angle begin at the second order:
$$V_2(\alpha_{\rm A})=V_2(\tfrac\pi2)+8\,I_2(\upsilon_\star)\,m_{\rm ds}^2\upsilon_\star^2\cos^2\alpha_{\rm A}+O(m_{\rm ds}^4),\qquad
I_2(M)=\frac{1}{16\pi^2}\Big[\ln\Big(1+\frac{\mathsf k_{\max}^2}{M^2}\Big)-\frac{\mathsf k_{\max}^2}{\mathsf k_{\max}^2+M^2}\Big]$$
(the integral is check A5; $I_2=0.0064538$ at $M=0.428345\,\mathsf k_{\max}$). The first order vanishes because the order parameter
is an isovector and the mass term an isoscalar. The Rust program compares this formula with the full potential,
minimized over $\upsilon$ at each angle:

| $m_{\rm ds}/\mathsf k_{\max}$ | $V_2(0)-V_2(\tfrac\pi2)$, full | formula $8I_2m_{\rm ds}^2\upsilon_\star^2$ | relative difference | largest deviation of the shape from $\cos^2\alpha_{\rm A}$ |
|:--|:--|:--|:--|:--|
| 0.05 | $2.3426\times10^{-5}$ | $2.3683\times10^{-5}$ | $-1.1\times10^{-2}$ | $7.1\times10^{-4}$ |
| 0.005 | $2.36803\times10^{-7}$ | $2.36829\times10^{-7}$ | $-1.1\times10^{-4}$ | $7.4\times10^{-6}$ |
| 0.0005 | $2.368283\times10^{-9}$ | $2.368285\times10^{-9}$ | $-1.1\times10^{-6}$ | $7.1\times10^{-8}$ |

The difference falls like $m_{\rm ds}^2$, as it must. Figure 1 shows the comparison for the largest of the three values.

![Figure 1. The potential of the angle between the scalar and the pseudoscalar order parameter, in units of its height. Line: the leading formula. Dots: the full one-loop potential for a mass parameter of 0.05 times the cutoff, minimized over the length of the order parameter at each angle. The bottom is at a right angle: the vacuum has the pseudoscalar order parameter only. Made by the program darkenergy.wls from the table of the Rust program darkenergy.](figures/fig_axial_potential.pdf)

**The vacuum is the vacuum of version 1.** The potential of the angle is lowest at $\alpha_{\rm A}=\tfrac\pi2$, where $\Xi^\iota=0$: the
vacuum has the pseudoscalar order parameter only, the mass matrix $m_{\rm ds}1_8+i\upsilon_\star\gamma^{\rm ch}\otimes\tau_3$, the same $\upsilon_\star$ and the same
energy as in version 1 (for $m_{\rm ds}=0.05$ the Rust program finds $\upsilon_\star=0.425417$ and $-5.834\times10^{-4}$ again). The breaking of
${\rm SU}(2)_{\rm I}$ to ${\rm U}(1)_{\rm cust}$, the masses, the zeugon and its charges are unchanged; so are the results for the pairing, the
superfluid and the dark balls, which use the pairing coupling $G_{\rm pair}$ as a parameter of its own. **Nothing that was
established with version 1 is lost.** What is new is that the angle $\alpha_{\rm A}$ can be displaced from $\tfrac\pi2$ at a small cost
in energy, proportional to $m_{\rm ds}^2$.

### 5.4 The collective modes of version 2, and the mass of the axial mode

The masses and the kinetic terms of the fluctuations of the order parameters follow from one computation, which needs
no expansion in $m_{\rm ds}$. In the vacuum the propagator of the dark spinor is
$$\frac{\gamma\!\cdot\!k\otimes1_2+\mathsf C}{k^2-m_\star^2},\qquad\mathsf C=m_{\rm ds}1_8-i\upsilon_\star\gamma^{\rm ch}\otimes\tau_3$$
(first part of check A8). Let $\delta\phi(x)$ be the fluctuation of one component of an order parameter, coupled to the dark
spinor through the matrix $\mathsf\Gamma$ (the term $-\delta\phi\,\bar\Psi\mathsf\Gamma\Psi$ of the Lagrangian). Integrating out the dark spinor
once gives, for a fluctuation of four-momentum $\mathsf p$, the quadratic term
$$\mathcal L^{(2)}=-\frac{\delta\phi^2}{2G_{\rm P}}+\frac i2\,\delta\phi^2\int\frac{d^4k}{(2\pi)^4}\,
\frac{{\rm tr}\big[\mathsf\Gamma(\gamma\!\cdot\!k+\mathsf C)\mathsf\Gamma(\gamma\!\cdot\!k+\gamma\!\cdot\!\mathsf p+\mathsf C)\big]}{(k^2-m_\star^2)\,((k+\mathsf p)^2-m_\star^2)} .$$
Check A8 evaluates the trace exactly for the six fluctuations:
$${\rm tr}[\dots]=4\big[(k^2-m_\star^2)+((k+\mathsf p)^2-m_\star^2)\big]-4\,(\mathsf p^2-m_{\rm mode}^2) ,$$
with a number $m_{\rm mode}^2$ that depends on $\mathsf\Gamma$ (table below; the program calls it `mu^2`). The first bracket cancels one of the two denominators and gives
$8\cdot(-iI_1)$; the second term gives $-4(\mathsf p^2-m_{\rm mode}^2)\cdot iI_2$ (the integrals over $k$ are turned to Euclidean momenta; a shift of the
integration variable is used, which a sharp cutoff permits only up to terms that are small when the cutoff is large
compared with $\mathsf p$). Together:
$$\begin{aligned}\mathcal L^{(2)}&=\Big[4I_1(m_\star)-\frac{1}{2G_{\rm P}}\Big]\delta\phi^2+2\,I_2(m_\star,\mathsf p^2)\,(\mathsf p^2-m_{\rm mode}^2)\,\delta\phi^2\\
&=\tfrac12\,\mathsf Z\,(\mathsf p^2-m_{\rm mode}^2)\,\delta\phi^2,\qquad\mathsf Z=4\,I_2(m_\star,\mathsf p^2) ,\end{aligned}$$
because the first bracket vanishes by the gap equation $1/G_{\rm P}=8I_1(m_\star)$. This is the Lagrangian of a field of mass
$m_{\rm mode}$ with the kinetic term $\tfrac12\mathsf Z\,\partial_\mu\delta\phi\,\partial^\mu\delta\phi$:

| fluctuation | $\mathsf\Gamma$ | $m_{\rm mode}$ | what it is |
|:--|:--|:--|:--|
| $\delta\Upsilon^1$, $\delta\Upsilon^2$ | $i\gamma^{\rm ch}\otimes\tau_1$, $i\gamma^{\rm ch}\otimes\tau_2$ | 0 | the two Goldstone modes of dark isospin; absorbed by $\mathcal Y^\pm_\mu$, which get the mass $m_{\mathcal Y}=g_{\rm I}\upsilon_\star\sqrt{\mathsf Z}$ |
| $\delta\Upsilon^3$ | $i\gamma^{\rm ch}\otimes\tau_3$ | $2\upsilon_\star$ | the amplitude mode |
| $\delta\Xi^3$ | $1_4\otimes\tau_3$ | $2m_{\rm ds}$ | **the axial mode** (version 2 only) |
| $\delta\Xi^1$, $\delta\Xi^2$ | $1_4\otimes\tau_1$, $1_4\otimes\tau_2$ | $2m_\star$ | two heavy scalar modes (version 2 only) |

The axial mode and the amplitude mode do not mix (the mixed trace vanishes, also in check A8). The first two rows
hold for version 1 as well.

**The result.** In the one-loop approximation **the mass of the axial mode is exactly twice the mass parameter of the
dark spinor:** $m_{\rm A}=2m_{\rm ds}$. It vanishes with $m_{\rm ds}$, as the mass of a pseudo-Goldstone mode must.

**The decay constant.** Near the vacuum $\delta\Xi^3=-\upsilon_\star\,\delta\alpha_{\rm A}$, so the kinetic term of the angle is
$\tfrac12(4I_2\upsilon_\star^2)\,\partial_\mu\alpha_{\rm A}\partial^\mu\alpha_{\rm A}=\tfrac12(I_2\upsilon_\star^2)\,\partial_\mu\vartheta_{\rm A}\partial^\mu\vartheta_{\rm A}$ with the axial angle $\vartheta_{\rm A}=2\alpha_{\rm A}$. Hence
$$f_{\rm A}=\upsilon_\star\sqrt{I_2(m_\star)}=0.034411\,\mathsf k_{\max}\quad(\text{for }m_{\rm ds}\ll\upsilon_\star),\qquad m_{\mathcal Y}=2\,g_{\rm I}f_{\rm A} .$$
The same constant follows from the correlation function of two axial currents (checks A6 and A7): the kinetic term of
the angle of the spinor is $\tfrac12\mathsf F^2\partial_\mu\beta_{\rm A}\partial^\mu\beta_{\rm A}$ with $\mathsf F^2=16m_\star^2I_2$, and $\vartheta_{\rm A}=4\beta_{\rm A}$, so $f_{\rm A}=\mathsf F/4$.

**The Lagrangian of the axial mode.** With $\mathfrak a=f_{\rm A}\vartheta_{\rm A}$ and the potential of Section 5.3 written with $\vartheta_{\rm A}$,
$$\mathcal L_{\rm A}=\tfrac12\,\partial_\mu\mathfrak a\,\partial^\mu\mathfrak a-V_{\rm A},\qquad V_{\rm A}=\tfrac12V_{\rm A0}\Big[1+\cos\frac{\mathfrak a}{f_{\rm A}}\Big],\qquad
V_{\rm A0}=8\,I_2\,m_{\rm ds}^2\upsilon_\star^2=8f_{\rm A}^2m_{\rm ds}^2 ,$$
where the constant is chosen so that the energy of the true vacuum ($\vartheta_{\rm A}=\pi$) is zero (Section 4.1). The curvature at
the bottom gives $m_{\rm A}^2=V_{\rm A0}/(2f_{\rm A}^2)=4m_{\rm ds}^2$ again. The Rust program confirms it numerically from the full potential:
the square root of its curvature at the bottom, divided by $2m_{\rm ds}$ and by the decay constant taken at the bottom
itself, is $0.99999998$ for $m_{\rm ds}=0.05$ and for $0.005$, and $1.000002$ for $0.0005$ (where rounding limits the precision).

## 6. The axial mode as dark energy

### 6.1 The equations

A field that sits away from the bottom of its potential has potential energy; if it moves slowly, its pressure is
nearly minus its energy density, and it acts like a cosmological constant that slowly changes. For the homogeneous
axial angle $\vartheta_{\rm A}(t)$ in a spatially flat universe that also contains matter:
$$\rho_{\rm A}=\tfrac12f_{\rm A}^2\dot\vartheta_{\rm A}^2+V_{\rm A},\qquad P_{\rm A}=\tfrac12f_{\rm A}^2\dot\vartheta_{\rm A}^2-V_{\rm A},\qquad
\ddot\vartheta_{\rm A}+3H_{\rm FL}\dot\vartheta_{\rm A}+\frac{1}{f_{\rm A}^2}\frac{dV_{\rm A}}{d\vartheta_{\rm A}}=0,\qquad
3\bar M_{\rm Pl}^2H_{\rm FL}^2=\rho_{\rm mat}+\rho_{\rm A} .$$
With $\mathsf N=\ln a_{\rm FL}$ as the time variable, $\mathsf h=H_{\rm FL}/H_0$, $F_{\rm A}=f_{\rm A}/\bar M_{\rm Pl}$, $\mathsf y=F_{\rm A}\,d\vartheta_{\rm A}/d\mathsf N$,
$\mathsf v=\tfrac12\mathsf v_0(1+\cos\vartheta_{\rm A})$ and $\mathsf v_0=V_{\rm A0}/\rho_{\rm crit}$, these equations become
$$\mathsf h^2=\frac{\Omega_{\rm mat}e^{-3\mathsf N}+\mathsf v}{1-\mathsf y^2/6},\qquad\frac{d\vartheta_{\rm A}}{d\mathsf N}=\frac{\mathsf y}{F_{\rm A}},\qquad
\frac{d\ln\mathsf h}{d\mathsf N}=-\frac12\Big(\frac{3\,\Omega_{\rm mat}e^{-3\mathsf N}}{\mathsf h^2}+\mathsf y^2\Big),$$
$$\frac{d\mathsf y}{d\mathsf N}=-\Big(3+\frac{d\ln\mathsf h}{d\mathsf N}\Big)\mathsf y+\frac{3\mathsf v_0}{2F_{\rm A}}\frac{\sin\vartheta_{\rm A}}{\mathsf h^2},$$
$$w_{\rm de}=\frac{P_{\rm A}}{\rho_{\rm A}}=\frac{\mathsf h^2\mathsf y^2/6-\mathsf v}{\mathsf h^2\mathsf y^2/6+\mathsf v},\qquad\frac{m_{\rm A}}{H_0}=\frac{\sqrt{3\mathsf v_0/2}}{F_{\rm A}} .$$
Only two numbers of the model enter: $F_{\rm A}$ and $\mathsf v_0$, that is, the cutoff and the mass parameter.

**The start.** The computation starts at redshift 99 with the angle at the small distance $\delta_{\rm A}$ from the top of its
potential, $\vartheta_{\rm A}=\delta_{\rm A}$, and with the velocity that the equations themselves give to a field that is held almost
fixed by the expansion while matter dominates, $\mathsf y=\mathsf v_0\sin\delta_{\rm A}/(3F_{\rm A}\mathsf h^2)$. Radiation is left out (at redshift 99
it is 3 per cent of the matter; the field does not move then).

**The two conditions.** $\mathsf h=1$ today (this fixes $\mathsf v_0$: the dark energy is then the fraction $1-\Omega_{\rm mat}=0.685$ of the
critical density), and a chosen value of $w_{\rm de}$ today (this fixes $\delta_{\rm A}$). Only fields on their first way down are
accepted ($0<\vartheta_{\rm A}<\pi$ today); a field that has already passed the bottom and swings back is not dark energy.

### 6.2 The solutions

The Rust program solves the equations with the second-order backward differentiation formula (first step with the
trapezoidal rule, each step by Newton's method, twice with different numbers of steps and extrapolated), the Python
program with the trapezoidal rule, the Wolfram program with the solver IDA; none uses a Runge-Kutta method. The three
agree to seven digits in $w_{\rm de}$ today and to eight in $\mathsf h^2$ (Appendix A.4 and A.5). Two checks of the method: a field
exactly at the top is found to need $\mathsf v_0=0.6850000000$, the cosmological constant; and halving the step twice changes
the result in the ratio $3.995$, as a second-order method must (4).

| $F_{\rm A}$ | $\mathsf k_{\max}/M_{\rm Pl}$ | $w_{\rm de}$ today | $\delta_{\rm A}$ | $\mathsf v_0$ | fitted $w_0$ | fitted $w_a$ | $\vartheta_{\rm A}$ today | $m_{\rm A}/H_0$ |
|:--|:--|:--|:--|:--|:--|:--|:--|:--|
| 0.05 | 0.290 | $-0.95$ | $6.587\times10^{-8}$ | 0.6878 | $-0.9918$ | $-0.0201$ | 0.342 | 20.31 |
| 0.05 | 0.290 | $-0.90$ | $9.128\times10^{-8}$ | 0.6906 | $-0.9835$ | $-0.0404$ | 0.485 | 20.36 |
| 0.05 | 0.290 | $-0.82$ | $1.185\times10^{-7}$ | 0.6952 | $-0.9700$ | $-0.0732$ | 0.655 | 20.42 |
| 0.05 | 0.290 | $-0.70$ | $1.455\times10^{-7}$ | 0.7023 | $-0.9495$ | $-0.1234$ | 0.853 | 20.53 |
| 0.1 | 0.580 | $-0.95$ | $5.291\times10^{-4}$ | 0.6911 | $-0.9839$ | $-0.0381$ | 0.369 | 10.18 |
| 0.1 | 0.580 | $-0.90$ | $7.321\times10^{-4}$ | 0.6973 | $-0.9677$ | $-0.0765$ | 0.523 | 10.23 |
| 0.1 | 0.580 | $-0.82$ | $9.485\times10^{-4}$ | 0.7074 | $-0.9416$ | $-0.1383$ | 0.704 | 10.30 |
| 0.1 | 0.580 | $-0.70$ | $1.161\times10^{-3}$ | 0.7230 | $-0.9020$ | $-0.2321$ | 0.914 | 10.41 |
| 0.1725 | 1.000 | $-0.95$ | 0.01899 | 0.6971 | $-0.9742$ | $-0.0576$ | 0.412 | 5.928 |
| 0.1725 | 1.000 | $-0.90$ | 0.02622 | 0.7093 | $-0.9483$ | $-0.1152$ | 0.583 | 5.980 |
| 0.1725 | 1.000 | $-0.82$ | 0.03384 | 0.7294 | $-0.9069$ | $-0.2076$ | 0.782 | 6.064 |
| 0.1725 | 1.000 | $-0.70$ | 0.04122 | 0.7603 | $-0.8448$ | $-0.3465$ | 1.010 | 6.191 |
| 0.34 | 1.971 | $-0.95$ | 0.1866 | 0.7182 | $-0.9613$ | $-0.0740$ | 0.536 | 3.053 |
| 0.34 | 1.971 | $-0.90$ | 0.2557 | 0.7517 | $-0.9228$ | $-0.1479$ | 0.750 | 3.123 |
| 0.34 | 1.971 | $-0.82$ | 0.3265 | 0.8063 | $-0.8617$ | $-0.2656$ | 0.993 | 3.235 |
| 0.34 | 1.971 | $-0.70$ | 0.3923 | 0.8906 | $-0.7710$ | $-0.4415$ | 1.258 | 3.399 |
| 1 | 5.797 | $-0.95$ | 0.9497 | 0.9241 | $-0.9523$ | $-0.0759$ | 1.109 | 1.177 |
| 1 | 5.797 | $-0.90$ | 1.2258 | 1.1647 | $-0.9051$ | $-0.1514$ | 1.453 | 1.322 |
| 1 | 5.797 | $-0.82$ | 1.4606 | 1.5529 | $-0.8304$ | $-0.2712$ | 1.769 | 1.526 |
| 1 | 5.797 | $-0.70$ | 1.6399 | 2.1452 | $-0.7205$ | $-0.4491$ | 2.046 | 1.794 |

(Angles in radian. "Fitted": the straight line $w_0+w_a(1-a_{\rm FL})$ that is closest to the computed $w_{\rm de}$ on
$0.4\le a_{\rm FL}\le1$, by least squares with equal weight per interval of $a_{\rm FL}$. The cutoff follows from
$f_{\rm A}=0.034411\,\mathsf k_{\max}$: $\mathsf k_{\max}/M_{\rm Pl}=F_{\rm A}/(0.034411\sqrt{8\pi})=5.797\,F_{\rm A}$; the value $F_{\rm A}=0.1725$ is the one for which the cutoff
is the Planck mass.)

![Figure 2. The equation of state of the axial mode as a function of the redshift, for five values of its decay constant (in units of the reduced Planck mass; in brackets the cutoff of the dark sector that belongs to it) and the present value -0.82. Lines: the Rust program. Dots: the Wolfram program with the solver IDA. The field is held fixed by the expansion at early times (equation of state -1) and has begun to move only recently; the smaller the decay constant, the later and the faster. Made by the program darkenergy.wls.](figures/fig_dark_energy_w.pdf)

**Reading the table and Figure 2.** (i) The axial mode behaves as dark energy of the *thawing* kind: $w_{\rm de}=-1$ in the
past, rising today. (ii) Its mass must be a few times the present Hubble rate, between $1.2H_0$ and $20H_0$; for a cutoff at
the Planck mass, $m_{\rm A}\approx6H_0$. A much lighter field would not have moved yet (a cosmological constant); a much heavier
one would have fallen long ago. (iii) The smaller the decay constant, that is, the lower the cutoff, the closer to the
top of its potential the angle must have started; this is taken up in Section 6.5.

### 6.3 In ordinary units

For the present value $w_{\rm de}=-0.82$ (Python program, Appendix A.4):

| $F_{\rm A}$ | $\mathsf k_{\max}/M_{\rm Pl}$ | $m_{\rm A}$ (eV) | $m_{\rm ds}=m_{\rm A}/2$ (eV) | $m_{\rm ds}/H_0$ | $V_{\rm A0}^{1/4}$ (meV) | $m_{\rm ds}/\mathsf k_{\max}$ | chance $\delta_{\rm A}/\pi$ |
|:--|:--|:--|:--|:--|:--|:--|:--|
| 0.05 | 0.290 | $2.94\times10^{-32}$ | $1.47\times10^{-32}$ | 10.2 | 2.249 | $4.1\times10^{-60}$ | $3.8\times10^{-8}$ |
| 0.1 | 0.580 | $1.48\times10^{-32}$ | $7.40\times10^{-33}$ | 5.15 | 2.258 | $1.0\times10^{-60}$ | $3.0\times10^{-4}$ |
| 0.1725 | 1.000 | $8.72\times10^{-33}$ | $4.36\times10^{-33}$ | 3.03 | 2.276 | $3.6\times10^{-61}$ | 0.011 |
| 0.34 | 1.971 | $4.65\times10^{-33}$ | $2.33\times10^{-33}$ | 1.62 | 2.334 | $9.7\times10^{-62}$ | 0.10 |
| 1 | 5.797 | $2.19\times10^{-33}$ | $1.10\times10^{-33}$ | 0.763 | 2.749 | $1.6\times10^{-62}$ | 0.46 |

(The last column is the chance that an angle chosen at random between 0 and $2\pi$ lies within $\delta_{\rm A}$ of the top.)

### 6.4 Comparison with the observations

The surveys describe the dark energy by the straight line $w_0+w_a(1-a_{\rm FL})$. The most recent combined result that the
assistant could find (the Dark Energy Survey with its supernovae, galaxy clustering and lensing, combined with the
baryon acoustic oscillations of the second data release of the Dark Energy Spectroscopic Instrument; DES Collaboration,
2026; read from the abstract on 5 December 2026) is

| data | $w_0$ | $w_a$ | preference over a cosmological constant |
|:--|:--|:--|:--|
| DES and DESI | $-0.84^{+0.06}_{-0.07}$ | $-0.53^{+0.33}_{-0.28}$ | 2.3 standard deviations |
| the same with the cosmic microwave background | $-0.82\pm0.05$ | $-0.63^{+0.21}_{-0.18}$ | 3.0 standard deviations |

![Figure 3. The plane of the two numbers that describe the dark energy. Lines with markers: the axial mode, for five values of its decay constant; along each line the present equation of state is -0.95, -0.90, -0.82, -0.70 (from the upper left to the lower right). Crosses: the two observational results of the table in the text, with their one-standard-deviation ranges (the correlation between the two numbers is not shown). Big dot: a cosmological constant. Made by the program darkenergy.wls; the observational numbers are typed into that program.](figures/fig_w0_wa.pdf)

**Reading Figure 3.** (i) The axial mode lies on the same side of the cosmological constant as the observations:
$w_0>-1$ and $w_a<0$. (ii) It predicts a definite relation between the two numbers, $w_a=-\mathsf c\,(1+w_0)$ with
$\mathsf c=2.44$, $2.37$, $2.23$, $1.92$, $1.60$ for the five decay constants of the table (from $F_{\rm A}=0.05$ to $1$); the central
values of the observations have the ratio $3.3$ and $3.5$. (iii) For a cutoff at the Planck mass and a present equation of
state of $-0.70$ the model gives $(w_0,w_a)=(-0.845,-0.347)$, which is $0.5$ standard deviations from the observed $w_0$ and
$1.3$ from the observed $w_a$ of the second row; for the present value $-0.82$ it gives $(-0.907,-0.208)$, which is $1.7$ and $2.0$
standard deviations away. The cosmological constant itself is disfavoured at 3.0 standard deviations by the same data.
So **the axial mode is compatible with the present data, and fits them better than a cosmological constant, but it
does not reach their central values**: it changes more gently than the central values suggest. (iv) These comparisons
ignore the correlation between the errors of $w_0$ and $w_a$, and the fit of Section 6.2 is not the fit that the surveys
make (they fit distances, not $w_{\rm de}$); a proper comparison needs the data themselves and was not done.

**A sharp difference.** The straight line of the central values crosses $-1$: it gives $w_0+w_a=-1.45$ in the distant past.
The axial mode can never have $w_{\rm de}<-1$, because its kinetic energy is positive. If future data establish that the
equation of state of the dark energy was below $-1$ in the past, the axial mode alone is excluded.

### 6.5 What this identification costs

Stated without softening:

1. **The zero of the energy.** The energy of the true vacuum was set to zero (Section 4.1). The model does not explain
   this. No known theory does; it is the cosmological-constant problem.
2. **An extremely small mass parameter.** $m_{\rm ds}\approx3H_0\approx4\times10^{-33}$ eV, which is $4\times10^{-61}$ of the cutoff. In version 2 a
   small $m_{\rm ds}$ is at least protected: for $m_{\rm ds}=0$ the theory has one symmetry more, so corrections to $m_{\rm ds}$ computed in
   perturbation theory are proportional to $m_{\rm ds}$ itself. But the value is not explained. (*A remark, not a result.* The
   axial symmetry is broken by an effect that perturbation theory does not see, the instantons of the gauge group
   ${\rm SU}(2)_{\rm I}$; such effects are of the order $e^{-8\pi^2/g_{\rm I}^2}$. If the mass parameter were produced in this way, with all
   factors in front of the exponential ignored, $m_{\rm ds}/\mathsf k_{\max}=4\times10^{-61}$ would correspond to $g_{\rm I}\approx0.75$, a coupling of
   ordinary size. This was not computed in this project; the number is from the Python program and is printed there as
   an estimate.) It is also widely expected that gravity itself breaks every global symmetry at some level; whether the
   axial symmetry survives well enough was not examined.
3. **A cutoff near the Planck mass.** The decay constant must be a good fraction of the reduced Planck mass. With
   $f_{\rm A}=0.034\,\mathsf k_{\max}$ this means a cutoff between about $0.3$ and $1$ Planck masses; larger values of $F_{\rm A}$ would need a
   cutoff above the Planck mass, which has no meaning in a theory with gravity. At such a cutoff the description of
   the dark spinor by a four-fermion interaction, and Einstein's equations themselves, are at the limit of what can be
   trusted.
4. **A starting angle near the top.** For a cutoff at the Planck mass the angle must have started within $0.02$ to $0.04$
   radian of the top of its potential; an angle chosen at random does so with a chance of one per cent. For
   $0.58\,M_{\rm Pl}$ the chance is $3\times10^{-4}$, for $0.29\,M_{\rm Pl}$ it is $4\times10^{-8}$ (Figure 4). The model contains nothing that would
   put the angle there.

![Figure 4. How close to the top of its potential the axial angle must have started, as a function of the cutoff of the dark sector, for four present values of the equation of state. The vertical dashed line marks a cutoff equal to the Planck mass. Below the Planck mass the required displacement falls very fast. Made by the program darkenergy.wls from the table of the Rust program darkenergy.](figures/fig_axial_start.pdf)

**A coincidence worth recording.** The torsion contact term of Section 4.1, taken between two slow dark spinors, is an
attraction in the spin-zero state (check T7), with the strength $G_{\rm pair}=\tfrac{9}{16}\kappa_{\rm E}$ in the convention of the pairing
model of Section 2, that is $G_{\rm pair}\mathsf k_{\max}^2=\tfrac{9\pi}{2}(\mathsf k_{\max}/M_{\rm Pl})^2=14.1\,(\mathsf k_{\max}/M_{\rm Pl})^2$. For a cutoff at the Planck mass this
is close to the benchmark value 12 that the project uses for the superfluid. So the same choice of the cutoff that
lets the axial mode be the dark energy makes gravity itself, through torsion, strong enough to pair the dark spinors
at high density. This is an estimate (slow particles, a factor of order one uncertain), at a scale where the theory is
at its limit.

## 7. The axial mode as dark matter instead

If the mass of the axial mode is much larger than the Hubble rate today, the field fell from its starting value long
ago and now swings about the bottom of its potential. A swinging field of mass $m_{\rm A}$ behaves as cold matter. Check A9
proves this for the radiation era, in which the Hubble rate is $1/(2t)$: the equation
$\ddot\phi+\tfrac{3}{2t}\dot\phi+m_{\rm A}^2\phi=0$ has the solution that starts at rest at the value $\phi_{\rm i}$,
$$\phi(t)=\phi_{\rm i}\,\Gamma_{\rm Euler}(\tfrac54)\Big(\frac{2}{m_{\rm A}t}\Big)^{1/4}J_{1/4}(m_{\rm A}t),\qquad
\tfrac12(\dot\phi^2+m_{\rm A}^2\phi^2)\ \to\ \tfrac12m_{\rm A}^2\phi_{\rm i}^2\,\Gamma_{\rm Euler}(\tfrac54)^2\,\frac{2\sqrt2}{\pi}\,(m_{\rm A}t)^{-3/2}$$
($J_{1/4}$: the Bessel function of the first kind of order $\tfrac14$; $\Gamma_{\rm Euler}$: Euler's gamma function): at late times the energy density falls like $t^{-3/2}$, that is like
$a_{\rm FL}^{-3}$, the law of cold matter. With $\phi_{\rm i}=f_{\rm A}\theta_{\rm i}$ (the angle starts at the distance $\theta_{\rm i}$ from the bottom; small angles)
and the Hubble rate $H_0\sqrt{\Omega_{\rm rad}}\,a_{\rm FL}^{-2}$ of the radiation era, the density today, in units of the critical density, is
$$\Omega_{\rm A}=\frac{4\,\Gamma_{\rm Euler}(\tfrac54)^2}{3\pi}\,\Omega_{\rm rad}^{3/4}\,\Big(\frac{m_{\rm A}}{H_0}\Big)^{1/2}\Big(\frac{f_{\rm A}\theta_{\rm i}}{\bar M_{\rm Pl}}\Big)^2
=3.277\times10^{-4}\,\Big(\frac{m_{\rm A}}{H_0}\Big)^{1/2}\Big(\frac{f_{\rm A}\theta_{\rm i}}{\bar M_{\rm Pl}}\Big)^2$$
($\Omega_{\rm rad}=9.207\times10^{-5}$: photons of 2.7255 K and three kinds of massless neutrinos; the number of kinds of radiation is
taken as today's, which is right for $m_{\rm A}$ below about $10^{-17}$ eV). Setting $\Omega_{\rm A}=\Omega_{\rm cdm}=0.264$ (Python program):

| $m_{\rm A}$ | $f_{\rm A}\theta_{\rm i}/\bar M_{\rm Pl}$ | $f_{\rm A}\theta_{\rm i}$ | $\mathsf k_{\max}/M_{\rm Pl}$ for $\theta_{\rm i}=1$ | $m_{\rm ds}/\mathsf k_{\max}$ |
|:--|:--|:--|:--|:--|
| $2\times10^{-20}$ eV | 0.0147 | $3.6\times10^{16}$ GeV | 0.085 | $9.6\times10^{-48}$ |
| $3\times10^{-19}$ eV | 0.0075 | $1.8\times10^{16}$ GeV | 0.043 | $2.8\times10^{-46}$ |
| $10^{-17}$ eV | 0.0031 | $7.6\times10^{15}$ GeV | 0.018 | $2.3\times10^{-44}$ |

Dark matter of this kind (called fuzzy, because the wavelength of such light particles is astronomically large) is
limited from below in mass by the observed small structures: published lower limits are $2\times10^{-20}$ eV (from the
absorption lines of intergalactic hydrogen; Rogers and Peiris, 2021) and $3\times10^{-19}$ eV (from the smallest galaxies; Dalal
and Kravtsov, 2022); both as reported in abstracts and summaries, not read in full. Above these limits **the axial mode
is a viable candidate for dark matter**, with a starting angle of ordinary size and a cutoff of a few per cent of the
Planck mass. The price is again a very small mass parameter, though less extreme than for dark energy ($10^{-47}$ instead
of $10^{-61}$ of the cutoff), and the unexplained zero of the energy. One field cannot do both: **the axial mode is either
the dark energy or the dark matter, not both** (dark energy: $m_{\rm A}$ a few $H_0$; dark matter: $m_{\rm A}\ge10^{13}H_0$). Not examined: the fluctuations of the
starting angle from place to place, which the observations of the cosmic microwave background limit.

## 8. Three consistent pictures

No single choice of the parameters makes every identification at once. The model allows three pictures.

**Picture P (cutoff at about the Planck mass).** Dark energy: the axial mode, with $m_{\rm ds}\approx3H_0$ and the costs of
Section 6.5. Dark radiation: zeugons, colder than half the photon temperature. Dark matter: the particles of the model
are then extremely heavy, $m_\star=0.43\,\mathsf k_{\max}\approx5\times10^{18}$ GeV for the dark spinor and $m_{\mathcal Y}=0.069\,g_{\rm I}\mathsf k_{\max}$ for the bosons $\mathcal Y^\pm$.
Both are stable and perfectly cold, and for such masses the number repulsion is no problem ($g_{\rm N}<1.5$). But their
amount is not explained, and for the dark spinor the simplest origin (production by gravity alone) is excluded by
the published analysis quoted in Section 4.2 for masses above about one hundredth of the Planck mass. The bosons
$\mathcal Y^\pm$ are lighter than that for $g_{\rm I}$ below about $0.1$. Dark balls do not exist in this picture as trustworthy solutions.
So Picture P has a candidate for the dark energy and candidates for the dark matter, but **the dark-matter half of it
is not established.**

**Picture L (a low cutoff).** The cutoff is anywhere from about 1 keV to far below the Planck mass. Dark matter: the cold gas of dark spinors
($m_\star\ge0.3$ keV; $g_{\rm N}$ and, for light spinors, $g_{\rm I}$ very small), or dark balls ($\mathsf k_{\max}\ge4.5\times10^5$ GeV if all are to be
lighter than $10^{-11}M_\odot$), or the bosons $\mathcal Y^\pm$. Dark energy: not explained by a field of the model (for such a cutoff
the axial mode would need a starting angle tuned beyond any reason, Figure 4); a cosmological constant has to be put
in by hand.

**Picture F (cutoff of a few per cent of the Planck mass).** Dark matter: the axial mode itself, swinging about the
bottom of its potential, with $m_{\rm A}\ge2\times10^{-20}$ eV. Dark energy: not explained.

## 9. All identifications in one table

| field of the model | dark matter? | dark energy? | conditions, and what is missing |
|:--|:--|:--|:--|
| vacuum energy of the first breaking | no | **no**: negative ($-5.8\times10^{-4}\mathsf k_{\max}^4$) | the zero of the energy is not fixed by the model |
| condensation energy of the pairs | no | **no**: negative, and present only inside dense matter | |
| vacuum energy from torsion | no | **no**: negative, tiny | an estimate |
| cold gas of dark spinors | **yes, a candidate** | no ($w_{\rm E}>0$) | $m_\star\ge0.3$ keV; $g_{\rm N}<\sqrt{4\pi}m_\star/M_{\rm Pl}$; zeugon force weak enough for light spinors; the amount is not explained |
| superfluid of pairs at cosmic density | not realized: the gap is zero for all practical purposes | no ($w_{\rm E}>0$) | pairing by bound states of zeugon exchange not computed |
| dark balls (the superfluid in lumps) | **yes, a candidate** for $\mathsf k_{\max}$ from about $4.5\times10^5$ GeV upward, well below the Planck mass | no | $g_{\rm N}$ tiny; the formation of the balls is not studied |
| zeugon | no: radiation | no: radiation ($w_{\rm E}=\tfrac13$) | dark radiation; $\xi_{\mathcal Z}\le0.505$ |
| bosons $\mathcal Y^\pm$ | **yes, a candidate**: stable for $g_{\rm I}<12.5$ | no | the amount (annihilation into zeugons) is not computed |
| boson $\mathcal B$ | no | no | must decouple ($g_{\rm N}\to0$) |
| Goldstone modes of the first breaking | no: absorbed by $\mathcal Y^\pm$ | no | |
| amplitude mode of the first breaking | no: unstable (mass $2\upsilon_\star$) | no | |
| sound wave of the superfluid | no: exists only inside the superfluid | no | |
| axial mode (version 2), $m_{\rm A}$ a few $H_0$ | no | **yes, a candidate** | Section 6.5: zero of the energy; $m_{\rm ds}\approx4\times10^{-33}$ eV; cutoff near the Planck mass; starting angle near the top (chance 1 per cent at the Planck mass) |
| axial mode (version 2), $m_{\rm A}\ge2\times10^{-20}$ eV | **yes, a candidate** | no | $f_{\rm A}\theta_{\rm i}\approx10^{16}$ GeV; $m_{\rm ds}$ tiny; fluctuations of the angle not examined |
| heavy scalar modes of version 2 | no: mass $2m_\star$, unstable | no | |

## 10. What the model predicts, and how it can fail

1. If the dark energy is the axial mode: its equation of state is above $-1$ today and was $-1$ in the past; the two
   numbers of the surveys obey $w_a=-\mathsf c\,(1+w_0)$ with $\mathsf c$ between $2.2$ and $2.5$ for a cutoff up to the Planck mass
   (Figure 3); the equation of state never falls below $-1$. Data that require $w_{\rm de}<-1$ in the past, or a ratio far
   from this band, exclude it.
2. If the dark energy is the axial mode, the acceleration of the expansion is temporary: the field will reach the
   bottom of its potential, where its energy is zero. (When, was not computed.)
3. A dark sector with zeugons adds radiation, $\Delta N_{\rm eff}=4.40\,\xi_{\mathcal Z}^4$; the present limit is $\xi_{\mathcal Z}\le0.505$.
4. Dark balls have masses up to $1.24\,M_{\rm Pl}^3/\mathsf k_{\max}^2$ and nothing above; pairing lowers this limit by 16 per cent.
5. Dark matter made of dark spinors or of bosons $\mathcal Y^\pm$ interacts with itself through the zeugon, a long-range force,
   and not at all with ordinary matter except by gravity.
6. If the dark matter is the axial mode, it is of the fuzzy kind, with a mass of at least $2\times10^{-20}$ eV.

## 11. What is established here, and what is not

**Established by exact or symbolic computation.** The axial symmetry of version 2 and its breaking by $m_{\rm ds}$ alone
(A1); the mass spectrum for arbitrary order parameters (A2, A3); the expansion that gives the potential of the angle
(A4) and the integral in it (A5); the trace identities for the decay constant (A6, A7) and for the masses and kinetic
terms of all collective modes (A8), in particular $m_{\rm A}=2m_{\rm ds}$; the oscillating field as cold matter (A9); the torsion
contact term, its sign, and the vacuum expectation value in it (T0a to T7).

**Established by numerical programs that agree with each other.** The energies of the two versions, the flat
direction and the alignment of the order parameters; the potential of the angle against its leading formula; the
decay constant; the twenty expansion histories with the axial mode (three programs, three methods); the equation of
state of the superfluid; the dark balls (one program printed here).

**Assumed.** The one-loop (mean-field) approximation with a sharp cutoff throughout; the pairing model and that the
pairs condense; that the energy of the true vacuum is zero; that the dark sector has no interaction with ordinary
matter; the cosmological numbers of Section 3; a universe of matter and the axial mode only in Section 6 (no
radiation, no curvature); small angles and today's number of kinds of radiation in Section 7.

**Taken from the literature and not re-derived.** That the fermion loop gives the energy density
$-2\int\frac{d^4k}{(2\pi)^4}\ln(k^2+M^2)$ per Dirac fermion; the equations of a scalar field in an expanding universe; the equations of
hydrostatic equilibrium; the size $e^{-8\pi^2/g_{\rm I}^2}$ of instanton effects; the observational results and limits, which were
read from abstracts and search summaries only (this is said at each place).

**Estimates, not results.** The torsion vacuum energy and the torsion pairing strength; the scaling of the collision
bound to light dark spinors; the instanton remark; the comparison with the observations in units of standard
deviations.

**Not done.** The amount of dark matter for any candidate (production in the early universe); the annihilation of the
bosons $\mathcal Y^\pm$; the formation of dark balls; bound states by zeugon exchange; perturbations and the growth of structure
with any candidate; the fluctuations of the axial angle; a fit of the axial mode to the data of the surveys; the
future of the expansion; whether gravity respects the axial symmetry; temperature; the derivation of $G_{\rm pair}$ from the
interactions of the model.

## 12. How the results of this document were obtained

| item | value |
|:--|:--|
| programs | seven programs, printed in full in Appendix A: `check_axial.wls` (Wolfram, ten exact checks A1 to A9); `darkenergy` (Rust); `darkenergy.py` (Python); `darkenergy.wls` (Wolfram, with the solver IDA, and the four figures); `eos` (Rust); `gravity` (Rust); `check_torsion.wls` (Wolfram, thirteen exact checks) |
| the tables of Sections 5.3, 6.2 | the output and the tables of the Rust program `darkenergy` |
| the tables of Sections 4.2 (second), 4.3, 6.3, 7 and the numbers of Sections 3 and 4.4 | the output of the Python program |
| the first table of Section 4.2 | the output of the Rust program `eos` |
| the numbers of Section 4.3 in units of the cutoff | the output of the Rust program `gravity` |
| the figures | drawn by the Wolfram program `darkenergy.wls` |
| derived by hand in the text | Section 5.4 from the trace of check A8 to the Lagrangian of a mode; the starting velocity of Section 6.1; the formula for $\Omega_{\rm A}$ from the solution of check A9; the torsion vacuum energy from checks T5 and T6 |
| a correction of the assistant's own error (5 December 2026) | the first version of the computation (committed to the repository of the project as commit 7154be2) took the angle between the two order parameters for the angle of the axial transformation of the spinor. The order parameters turn by twice that angle. In consequence the first version used a decay constant twice too large ($0.0688$ instead of $0.0344\,\mathsf k_{\max}$), stated $m_{\rm A}=m_{\rm ds}$ instead of $m_{\rm A}=2m_{\rm ds}$, and assigned to each expansion history half the true cutoff; its exact check A7 "verified" the wrong statement, because it tested the algebra that followed from the wrong premise. The error was found while this document was being written, by deriving the kinetic term a second way; check A7 was corrected and check A8, which needs no premise of that kind, was added. The expansion histories themselves were not affected. No document had used the wrong values |
| an error found by the comparison of the programs | for the smallest decay constant the first search found, for one of the four cases, a field that had already passed the bottom of its potential and was swinging back (it also has the wanted $w_{\rm de}$ at one moment). The search now starts from very small displacements and takes the first solution; the program checks that $0<\vartheta_{\rm A}<\pi$ today |
| a correction of version 2 (5 December 2026) | Section 4.3 quotes the bound $g_{\rm N}<5.6\times10^{-14}$ for the cutoff $4.5\times10^5$ GeV. The Python program of version 1 did not print this bound: it printed the bounds for the cutoffs $1.4\times10^5$ GeV (a value left over from before the correction of the factor two) and $4.5\times10^8$ GeV, and the number of the text had been obtained by dividing the latter by 1000 (the bound is proportional to the cutoff). The program now prints the bound for $4.5\times10^5$ GeV itself, $5.597\times10^{-14}$. Found on 5 December 2026 when every number of the project was traced to a line of a program output for the manuscript. The number of the document did not change |
| changes of version 3 (5 December 2026) | letters, so that no letter stands for two things in the project (its rule 8) and no object has two letters: the four-momentum of a fluctuation is the sans-serif $\mathsf p$ (it was $p$, the index of the octonion units); the effective potential of the first version is $V(\upsilon)$ as elsewhere in the project (it was $V_1$); the pressure of the unpaired gas is written with a maximum (it had a step function $\theta$); the two abbreviations of the mass formula are $\mathsf A_{\rm op}$, $\mathsf B_{\rm op}$ (they were sans-serif $\mathsf a$, $\mathsf b$, which are a translation and a vector elsewhere); Euler's gamma function is $\Gamma_{\rm Euler}$; a velocity, a density and a generic angle no longer have letters. A second reading with the completed list of letters (the same day) removed three more: the squared lengths of the two order parameters are $\vert\vec\Xi\vert^2$, $\vert\vec\Upsilon\vert^2$ (they were written like their second components), a leftover remark on the step function is gone, and one exponent has $g_{\rm I}$. In the figures the angle is $\alpha_{\rm A}$ and the reduced Planck mass carries its label. No statement and no number changed |
| numerical accuracy | for the smallest decay constant the Wolfram solver first disagreed with the other two programs in the fifth digit, because its error test was absolute while the angle starts at $10^{-7}$; with a relative test the three programs agree. For that case the Rust program uses four times as many steps |
| a message in the output of the Wolfram program | the line "RegisterFormat::interr ... ImageMetadataTools could not be installed" is printed by the Wolfram kernel when it writes the image files; the files are written, and the four figures were looked at one by one |
| observational values | looked up on the internet on 5 December 2026; the abstracts of the works marked "abstract" in the references were read, the works themselves were not |
| written by | the assistant of PROJECT gq (an artificial-intelligence model), for Patrick Lee Nash, Ph.D.; 5 December 2026 |

**References** (for credit; nothing in this document depends on the reader consulting them; "abstract": the abstract was
read during this work; all others are quoted from the assistant's knowledge of the literature and were not opened).
Y. Nambu and G. Jona-Lasinio, Phys. Rev. 122, 345 (1961). G. 't Hooft, Phys. Rev. Lett. 37, 8 (1976). J. A. Frieman,
C. T. Hill, A. Stebbins and I. Waga, Phys. Rev. Lett. 75, 2077 (1995). M. Chevallier and D. Polarski, Int. J. Mod. Phys. D
10, 213 (2001). E. V. Linder, Phys. Rev. Lett. 90, 091301 (2003). R. R. Caldwell and E. V. Linder, Phys. Rev. Lett. 95, 141301
(2005). DES Collaboration, arXiv:2605.27221 (2026) (abstract). Planck Collaboration, Astron. Astrophys. 641, A6 (2020)
(abstract). J. Preskill, M. B. Wise and F. Wilczek, Phys. Lett. B 120, 127 (1983). L. F. Abbott and P. Sikivie, Phys. Lett. B
120, 133 (1983). M. Dine and W. Fischler, Phys. Lett. B 120, 137 (1983). L. Hui, J. P. Ostriker, S. Tremaine and E. Witten,
Phys. Rev. D 95, 043541 (2017). K. K. Rogers and H. V. Peiris, arXiv:2007.12705 (summary). N. Dalal and A. Kravtsov,
arXiv:2203.05750 (summary). S. Tremaine and J. E. Gunn, Phys. Rev. Lett. 42, 407 (1979). J. Alvey and others,
arXiv:2010.03572 (abstract). L. Ackerman, M. R. Buckley, S. M. Carroll and M. Kamionkowski, Phys. Rev. D 79, 023519 (2009)
(abstract). P. Agrawal, F.-Y. Cyr-Racine, L. Randall and J. Scholtz, J. Cosmol. Astropart. Phys. 05 (2017) 022 (abstract).
M. Garny, M. Sandora and M. S. Sloth, Phys. Rev. Lett. 116, 101302 (2016) (abstract). P. Montero-Camacho and others,
J. Cosmol. Astropart. Phys. 08 (2019) 031 (summary). R. C. Tolman, Phys. Rev. 55, 364 (1939). J. R. Oppenheimer and
G. M. Volkoff, Phys. Rev. 55, 374 (1939). F. W. Hehl, P. von der Heyde, G. D. Kerlick and J. M. Nester, Rev. Mod. Phys. 48, 393
(1976).

## Appendix A. The programs of this document: complete source code, how to run them, and their complete output

Every check and every number quoted in this document was produced by one of the seven programs printed here. Each
subsection gives the purpose of the program, its complete source code, and the record and the complete output of its
last execution on the computer of the project. In a listing the numbers at the left are line numbers and are not part
of the program; a line that is too long for the page is continued on the next line.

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

The commands, given from the top folder of the repository of the project (the folder that contains the folder `code`), in
this order, because the Python program and the Wolfram program `darkenergy.wls` read the tables that the Rust program
`darkenergy` writes:

```
code/scripts/wolfram_run.sh code/wolfram/check_axial.wls
(cd code/rust/darkenergy && cargo run --release)
python3 code/python/darkenergy.py
code/scripts/wolfram_run.sh code/wolfram/darkenergy.wls
(cd code/rust/eos && cargo run --release)
(cd code/rust/gravity && cargo run --release)
code/scripts/wolfram_run.sh code/wolfram/check_torsion.wls
```

The Rust programs need only the Rust standard library; `cargo run --release` compiles and runs. The Python program
needs only the Python standard library (version 3.10 or later). The Wolfram programs must be started with the script
`wolfram_run.sh`, printed next. As the project requires, it uses the two applications WolframScript and Wolfram of the
folder `/Applications` (the program `wolframscript` of the first, the kernel of the second), and it stops a program that
runs longer than 360 seconds. Each Wolfram program checks the kernel itself and refuses to run on any other. The bare
command `wolframscript` must never be used.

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

### A.2 The exact checks of the axial symmetry and of the collective modes: the Wolfram program `check_axial.wls` (checks A1 to A9)

<!-- GQ:FILE code/wolfram/check_axial.wls -->
File `code/wolfram/check_axial.wls`:

```
lines    179
bytes    16442
sha256   8b0703edde06ab0ac27c9b7ba1f0182dd762dcff324ce13ff0b94baf20190aa3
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
   check_axial.wls -- PROJECT gq, items [3] and [6]: the second version of the
   potential of the dark spinor and its axial symmetry, checked in exact algebra.

   THE POTENTIAL (version 2).  With the dark spinor Psi (8 components: Dirac index slower, dark isospin faster),
   Psibar = Psi^dagger (gamma^0 (x) 1_2), the Pauli matrices tau_iota on dark isospin and the chirality matrix
   gammaCh = i gamma^0 gamma^1 gamma^2 gamma^3:
       S_iota = Psibar (1_4 (x) tau_iota) Psi          (scalar isovector)
       P_iota = Psibar (i gammaCh (x) tau_iota) Psi    (pseudoscalar isovector)
       V2 = m_ds Psibar Psi - (G_P/2) Sum_iota ( S_iota^2 + P_iota^2 ).
   Version 1 of the project had the P terms only.
   THE AXIAL TRANSFORMATION:  Psi -> R Psi, R = exp(i alpha gammaCh (x) 1_2); then Psibar -> Psibar R (because gammaCh
   anticommutes with gamma^0), and a bilinear Psibar X Psi becomes Psibar (R X R) Psi.
   MEAN FIELD.  Constant order parameters Sigma_iota (for S) and Upsilon_iota (for P) give the mass matrix
       Mop = m 1_8 + Sigma.tau (on isospin) + i gammaCh (x) Upsilon.tau .

   THE CHECKS
     A1  R gamma^mu R = gamma^mu (the kinetic term is invariant);  R (1 (x) tau) R = cos(2 alpha) (1 (x) tau) + sin(2 alpha) (i gammaCh (x) tau);
         R (i gammaCh (x) tau) R = cos(2 alpha) (i gammaCh (x) tau) - sin(2 alpha) (1 (x) tau):  (S, P) turn by the angle
         2 alpha, so S^2 + P^2 and with it the quartic term of V2 are invariant;  R 1_8 R = cos(2 alpha) 1_8 + sin(2 alpha) i gammaCh:
         the mass term m_ds Psibar Psi is NOT invariant.  The axial symmetry is exact for m_ds = 0 and broken by m_ds.
     A2  The mass spectrum.  det(kslash - Mop) = ( (k^2)^2 - 2 a k^2 + a^2 - b2 )^2  with  a = m^2 + Sigma^2 + Upsilon^2 and
         b2 = 4 |m Sigma - Sigma x Upsilon|^2:  two Dirac fermions with the squared masses a + sqrt(b2) and a - sqrt(b2).
     A3  For parallel order parameters, Sigma = upsilon cos(alpha) n, Upsilon = upsilon sin(alpha) n (n a unit vector):
         b2 = 4 m^2 upsilon^2 cos(alpha)^2, so the squared masses are m^2 + upsilon^2 +- 2 m upsilon |cos alpha|;
         for m = 0 both are upsilon^2 for every alpha (the flat direction of the axial symmetry).
         For perpendicular order parameters of equal length and m = 0 the squared masses are 2 upsilon^2... times
         (1 +- 1)/1: upsilon^2 +- upsilon^2, that is 2 upsilon^2 and 0.
     A4  Expansion in the mass: Sum over the two signs of ln(k^2 + upsilon^2 + m^2 +- 2 m upsilon c)
         = 2 ln(k^2 + upsilon^2) + 2 m^2/(k^2 + upsilon^2) - 4 m^2 upsilon^2 c^2/(k^2 + upsilon^2)^2 + O(m^4).
         With the fermion loop  -2 Int d^4k/(2 pi)^4 ln(k^2 + M^2)  per Dirac fermion this gives the potential of the angle,
         V(alpha) = constant + 8 I2 m^2 upsilon^2 cos(alpha)^2,   I2 = Int d^4k/(2 pi)^4 1/(k^2 + upsilon^2)^2.
     A5  I2 with the cutoff |k| <= kmax:  I2 = (1/(16 pi^2)) ( ln(1 + kmax^2/M^2) - kmax^2/(kmax^2 + M^2) ).
     A6  The trace identity behind the decay constant.  For one Dirac fermion of mass M,
         tr[gamma^mu gammaCh (kslash + M) gamma^nu gammaCh (kslash + M)] - tr[gamma^mu (kslash + M) gamma^nu (kslash + M)] = -8 M^2 eta^{mu nu}:
         the correlation function of two axial currents differs from that of two vector currents by a term
         proportional to M^2; in Euclidean form the difference at zero momentum is 8 M^2 I2 eta^{mu nu}.
         For the eight-component dark spinor the same difference with the generator gammaCh (x) 1_2 is twice as large
         (trace -16 M^2 eta^{mu nu}), and with gammaCh (x) tau_3/2 it is half as large (trace -4 M^2 eta^{mu nu}).
     A7  The normalization of the axial mode (corrected on 5 December 2026: the first version of this check took the
         angle between the order parameters for the angle of the spinor and so found half the true mass).
         Let beta be the angle of the axial transformation of the SPINOR, Psi -> exp(i beta gammaCh) Psi.  By A6 its
         kinetic term is (F^2/2)(d beta)^2 with F^2 = 16 M^2 I2.  By A1 the order parameters turn by TWICE that angle:
         the angle alpha between the scalar and the pseudoscalar order parameter is alpha = 2 beta, and the potential of
         A4, 8 I2 m^2 M^2 cos(alpha)^2 = (V0/2)(1 + cos theta), V0 = 8 I2 m^2 M^2, has the period 2 pi in theta = 2 alpha = 4 beta.
         So the canonically normalized field is F beta = (F/4) theta: the decay constant of theta is f_A = F/4 = M Sqrt[I2],
         V0 = 8 f_A^2 m^2, and the mass of the mode, the square root of (d^2V/d beta^2)/F^2 at the minimum, is 2 m:
         THE MASS OF THE AXIAL MODE IS TWICE THE MASS PARAMETER m_ds.
     A8  The same result without an expansion, and the other collective modes.  In the vacuum the mass matrix is
         Mop = m 1_8 + i upsilon gammaCh (x) tau_3, the propagator is (kslash + C)/(k^2 - M^2) with
         C = m 1_8 - i upsilon gammaCh (x) tau_3 and M^2 = m^2 + upsilon^2.  A fluctuation that couples to the spinor
         through the matrix Gam has the one-loop term  (i/2) Int d^4k/(2 pi)^4 tr[Gam (kslash + C) Gam (kslash + pslash + C)]
         / ((k^2 - M^2)((k + p)^2 - M^2)), and the trace is
              tr[...] = 4 [ (k^2 - M^2) + ((k + p)^2 - M^2) ] - 4 (p^2 - mu^2)
         with  mu^2 = 4 m^2        for Gam = 1_4 (x) tau_3            (the axial mode: the scalar order parameter along the condensate),
               mu^2 = 4 upsilon^2  for Gam = i gammaCh (x) tau_3      (the amplitude mode: the length of the condensate),
               mu^2 = 0            for Gam = i gammaCh (x) tau_1, tau_2 (the two Goldstone modes of dark isospin),
               mu^2 = 4 M^2        for Gam = 1_4 (x) tau_1, tau_2      (two heavy scalar modes);
         the first bracket gives a constant that the gap equation cancels, so mu is the mass of the mode.  The mixed
         trace of the axial and the amplitude mode vanishes (they do not mix).
     A9  The axial mode as cold matter (used for the question whether it can be the dark matter).  A homogeneous field
         phi(t) of mass m in a universe filled with radiation (Hubble rate 1/(2 t)) obeys phi'' + (3/(2 t)) phi' + m^2 phi = 0.
         The solution that starts at rest at the value phi_i is  phi = phi_i Gamma(5/4) (2/(m t))^(1/4) J_{1/4}(m t)
         (J: the Bessel function); and at late times its energy density (phi'^2 + m^2 phi^2)/2 tends to
         (1/2) m^2 phi_i^2 Gamma(5/4)^2 Sqrt[2] (2/Pi) (m t)^(-3/2):  it falls like the density of cold matter.
   OUTPUT: reports/darkenergy/axial_wolfram.tsv (id, what, verdict)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_axial.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
SetAttributes[record, HoldAll];
record[id_, what_, okExpr_] := Module[{ok = TimeConstrained[okExpr, 100, "late"], verdict},
   verdict = Which[ok === "late", "NOT FINISHED in 100 s", TrueQ[ok], "verified", True, "FAILS"];
   AppendTo[results, {id, what, verdict}]; Print[StringPadRight[id, 4], StringPadRight[verdict, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[jj]]}, {-s[[jj]], 0}}], {jj, 3}]];
gCh = I gam[[1]] . gam[[2]] . gam[[3]] . gam[[4]];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;

(* ---- A1 ---- *)
Module[{al, R, c2, s2},
  R = Simplify[MatrixExp[I al kp[gCh, id2]]]; c2 = Cos[2 al]; s2 = Sin[2 al];
  record["A1", "axial transformation: kinetic term invariant; (S, P) turn by 2 alpha, so S^2 + P^2 is invariant; the mass term is not invariant",
   (* the rule "Psibar X Psi -> Psibar (R X R) Psi" rests on gamma^0 R^dagger gamma^0 = R (checked at a real value of alpha): *)
   zeroQ[kp[gam[[1]], id2] . ConjugateTranspose[R /. al -> 3/7] . kp[gam[[1]], id2] - (R /. al -> 3/7)] &&
   zeroQ[Table[R . kp[id4, s[[ii]]] . R - (c2 kp[id4, s[[ii]]] + s2 kp[I gCh, s[[ii]]]), {ii, 3}]] &&
   zeroQ[Table[R . kp[I gCh, s[[ii]]] . R - (c2 kp[I gCh, s[[ii]]] - s2 kp[id4, s[[ii]]]), {ii, 3}]] &&
   zeroQ[R . R - (c2 id8 + s2 I kp[gCh, id2])] && zeroQ[Table[R . kp[gam[[mm]], id2] . R - kp[gam[[mm]], id2], {mm, 4}]]]];

(* ---- A2: the spectrum for arbitrary constant order parameters ---- *)
mopOf[m_, sg_, up_] := m id8 + kp[id4, Sum[sg[[ii]] s[[ii]], {ii, 3}]] + I kp[gCh, Sum[up[[ii]] s[[ii]], {ii, 3}]];
kslash[kv_] := Sum[eta[[ll, ll]] kv[[ll]] kp[gam[[ll]], id2], {ll, 4}];
Module[{ok = True, m, sg, up, kv, a, b2, k2, det},
  SeedRandom[7];
  Do[
   m = RandomInteger[{-3, 3}]/RandomInteger[{1, 4}]; sg = Table[RandomInteger[{-3, 3}]/RandomInteger[{1, 4}], {3}];
   up = Table[RandomInteger[{-3, 3}]/RandomInteger[{1, 4}], {3}]; kv = Table[RandomInteger[{-5, 5}]/RandomInteger[{1, 3}], {4}];
   a = m^2 + sg . sg + up . up; b2 = 4 (m sg - Cross[sg, up]) . (m sg - Cross[sg, up]); k2 = kv[[1]]^2 - kv[[2]]^2 - kv[[3]]^2 - kv[[4]]^2;
   det = Det[kslash[kv] - mopOf[m, sg, up]];
   ok = ok && (det == (k2^2 - 2 a k2 + a^2 - b2)^2), {12}];
  record["A2", "det(kslash - Mop) = ((k^2)^2 - 2 a k^2 + a^2 - b2)^2, a = m^2 + Sigma^2 + Upsilon^2, b2 = 4 |m Sigma - Sigma x Upsilon|^2 (12 random rational cases, exact)", ok]];
(* the same identity with symbols, for order parameters in the plane of the axes 1 and 3 *)
Module[{m, s1, s3, u1, u3, k0, k1, k2v, k3, a, b2, K2},
  a = m^2 + s1^2 + s3^2 + u1^2 + u3^2; b2 = 4 (m {s1, 0, s3} - Cross[{s1, 0, s3}, {u1, 0, u3}]) . (m {s1, 0, s3} - Cross[{s1, 0, s3}, {u1, 0, u3}]);
  K2 = k0^2 - k1^2 - k2v^2 - k3^2;
  record["A2s", "the same identity with symbols (order parameters in the plane of the isospin axes 1 and 3)",
   zeroQ[Expand[Det[kslash[{k0, k1, k2v, k3}] - mopOf[m, {s1, 0, s3}, {u1, 0, u3}]] - (K2^2 - 2 a K2 + a^2 - b2)^2]]]];

(* ---- A3 ---- *)
Module[{m, u, al, n = {2/7, 3/7, 6/7}, b2par, b2perp},
  b2par = Simplify[4 (m u Cos[al] n - Cross[u Cos[al] n, u Sin[al] n]) . (m u Cos[al] n - Cross[u Cos[al] n, u Sin[al] n])];
  b2perp = 4 (Cross[{u/Sqrt[2], 0, 0}, {0, u/Sqrt[2], 0}]) . (Cross[{u/Sqrt[2], 0, 0}, {0, u/Sqrt[2], 0}]);
  record["A3", "parallel order parameters: b2 = 4 m^2 upsilon^2 cos(alpha)^2 (masses^2 = m^2 + upsilon^2 +- 2 m upsilon |cos alpha|); perpendicular, equal lengths, m = 0: b2 = upsilon^4 (masses^2 = 2 upsilon^2 and 0)",
   zeroQ[b2par - 4 m^2 u^2 Cos[al]^2] && zeroQ[b2perp - u^4]]];

(* ---- A4, A5 ---- *)
Module[{m, u, c, k, ser, kmax, M, i2},
  ser = Normal[Series[Log[k^2 + u^2 + m^2 + 2 m u c] + Log[k^2 + u^2 + m^2 - 2 m u c], {m, 0, 3}]];
  record["A4", "Sum over +- of ln(k^2 + upsilon^2 + m^2 +- 2 m upsilon c) = 2 ln(k^2 + upsilon^2) + 2 m^2/(k^2 + upsilon^2) - 4 m^2 upsilon^2 c^2/(k^2 + upsilon^2)^2 + O(m^4)",
   zeroQ[ser - (2 Log[k^2 + u^2] + 2 m^2/(k^2 + u^2) - 4 m^2 u^2 c^2/(k^2 + u^2)^2)]];
  (* a function of |k| only: Int d^4k/(2 pi)^4 = (1/(8 pi^2)) Int k^3 dk *)
  i2 = Integrate[k^3/(k^2 + M^2)^2, {k, 0, kmax}, Assumptions -> {M > 0, kmax > 0}]/(8 Pi^2);
  record["A5", "I2 = Int d^4k/(2 pi)^4 (k^2 + M^2)^-2 with cutoff kmax = (1/(16 pi^2)) (ln(1 + kmax^2/M^2) - kmax^2/(kmax^2 + M^2))",
   zeroQ[FullSimplify[i2 - (Log[1 + kmax^2/M^2] - kmax^2/(kmax^2 + M^2))/(16 Pi^2), {M > 0, kmax > 0}]]]];

(* ---- A6: the trace identity ---- *)
Module[{M, kv = {k0, k1, k2v, k3}, ks4, ks8, tr4, tr8a, tr8b},
  ks4 = Sum[eta[[ll, ll]] kv[[ll]] gam[[ll]], {ll, 4}]; ks8 = kslash[kv];
  tr4 = Table[Tr[gam[[mm]] . gCh . (ks4 + M id4) . gam[[nn]] . gCh . (ks4 + M id4)] - Tr[gam[[mm]] . (ks4 + M id4) . gam[[nn]] . (ks4 + M id4)], {mm, 4}, {nn, 4}];
  tr8a = Table[Tr[kp[gam[[mm]] . gCh, id2] . (ks8 + M id8) . kp[gam[[nn]] . gCh, id2] . (ks8 + M id8)] - Tr[kp[gam[[mm]], id2] . (ks8 + M id8) . kp[gam[[nn]], id2] . (ks8 + M id8)], {mm, 4}, {nn, 4}];
  tr8b = Table[Tr[kp[gam[[mm]] . gCh, s[[3]]/2] . (ks8 + M id8) . kp[gam[[nn]] . gCh, s[[3]]/2] . (ks8 + M id8)] - Tr[kp[gam[[mm]], s[[3]]/2] . (ks8 + M id8) . kp[gam[[nn]], s[[3]]/2] . (ks8 + M id8)], {mm, 4}, {nn, 4}];
  record["A6", "axial minus vector trace = -8 M^2 eta^{mu nu} for one Dirac fermion; -16 M^2 eta^{mu nu} for the dark spinor with generator gammaCh (x) 1_2; -4 M^2 eta^{mu nu} with gammaCh (x) tau_3/2",
   zeroQ[tr4 + 8 M^2 eta] && zeroQ[tr8a + 16 M^2 eta] && zeroQ[tr8b + 4 M^2 eta]]];

(* ---- A7 (corrected) ---- *)
Module[{M, m, i2, F2, fA, V0, beta, alphaOf, pot, curv},
  F2 = 16 M^2 i2;                       (* kinetic term (F2/2)(d beta)^2 of the angle beta of the spinor *)
  alphaOf = 2 beta;                     (* the order parameters turn by twice the angle of the spinor (A1) *)
  pot = 8 i2 m^2 M^2 Cos[alphaOf]^2;    (* the potential of A4 *)
  fA = Sqrt[F2]/4; V0 = 8 i2 m^2 M^2;
  curv = D[pot, {beta, 2}] /. beta -> Pi/4;        (* the minimum: alpha = Pi/2 *)
  record["A7", "normalization: kinetic term (F^2/2)(d beta)^2, F^2 = 16 M^2 I2, order parameters turn by alpha = 2 beta; theta = 2 alpha has decay constant f_A = F/4 = M Sqrt[I2]; V0 = 8 I2 m^2 M^2 = 8 f_A^2 m^2; mass of the axial mode = Sqrt[V''(beta)/F^2] = Sqrt[V0/(2 f_A^2)] = 2 m",
   zeroQ[pot - (V0/2) (1 + Cos[4 beta])] && zeroQ[(D[pot, beta] /. beta -> Pi/4)] && zeroQ[V0 - 8 fA^2 m^2] &&
   zeroQ[Simplify[Sqrt[curv/F2] - 2 m, {m > 0, M > 0, i2 > 0}]] && zeroQ[Simplify[Sqrt[V0/(2 fA^2)] - 2 m, {m > 0, M > 0, i2 > 0}]]]];

(* ---- A8: the one-loop traces of the collective modes, without an expansion in m ---- *)
Module[{m, u, kv = {k0, k1, k2v, k3}, pv = {p0, p1, p2v, p3}, M2, mop, cc, K2, KP2, P2, trOf, expect, gS3, gP3, gP1, gP2, gS1, gS2},
  M2 = m^2 + u^2; mop = m id8 + I u kp[gCh, s[[3]]]; cc = m id8 - I u kp[gCh, s[[3]]];
  K2 = kv . eta . kv; KP2 = (kv + pv) . eta . (kv + pv); P2 = pv . eta . pv;
  trOf[g1_, g2_] := Expand[Tr[g1 . (kslash[kv] + cc) . g2 . (kslash[kv + pv] + cc)]];
  expect[mu2_] := Expand[4 ((K2 - M2) + (KP2 - M2)) - 4 (P2 - mu2)];
  gS3 = kp[id4, s[[3]]]; gP3 = kp[I gCh, s[[3]]]; gP1 = kp[I gCh, s[[1]]]; gP2 = kp[I gCh, s[[2]]]; gS1 = kp[id4, s[[1]]]; gS2 = kp[id4, s[[2]]];
  record["A8", "propagator (kslash + C)/(k^2 - M^2); one-loop traces 4[(k^2 - M^2) + ((k+p)^2 - M^2)] - 4(p^2 - mu^2) with mu^2 = 4 m^2 (axial mode), 4 upsilon^2 (amplitude mode), 0 (two Goldstone modes), 4 M^2 (two heavy scalar modes); axial and amplitude mode do not mix",
   zeroQ[(kslash[kv] - mop) . (kslash[kv] + cc) - (K2 - M2) id8] &&
   zeroQ[trOf[gS3, gS3] - expect[4 m^2]] && zeroQ[trOf[gP3, gP3] - expect[4 u^2]] &&
   zeroQ[trOf[gP1, gP1] - expect[0]] && zeroQ[trOf[gP2, gP2] - expect[0]] &&
   zeroQ[trOf[gS1, gS1] - expect[4 M2]] && zeroQ[trOf[gS2, gS2] - expect[4 M2]] &&
   zeroQ[trOf[gS3, gP3]] && zeroQ[trOf[gP3, gS3]]]];

(* ---- A9: the oscillating field in the radiation era ---- *)
Module[{x, phi, eq, lim, energy, late},
  phi = Gamma[5/4] (2/x)^(1/4) BesselJ[1/4, x];                       (* x = m t, phi_i = 1 *)
  eq = FullSimplify[D[phi, {x, 2}] + (3/(2 x)) D[phi, x] + phi, x > 0];
  lim = Limit[phi, x -> 0, Direction -> "FromAbove"];
  energy = (D[phi, x]^2 + phi^2)/2;
  late = N[(energy /. x -> 40000) 40000^(3/2), 30]/N[(1/2) Gamma[5/4]^2 Sqrt[2] (2/Pi), 30];
  record["A9", "phi = phi_i Gamma(5/4) (2/(m t))^(1/4) J_{1/4}(m t) solves phi'' + (3/(2t)) phi' + m^2 phi = 0 and starts at phi_i; at late times its energy density is (1/2) m^2 phi_i^2 Gamma(5/4)^2 Sqrt[2] (2/Pi) (m t)^(-3/2) (checked at m t = 40000 to one part in 10^4)",
   zeroQ[eq] && lim === 1 && Abs[late - 1] < 10^-4]];

Export["reports/darkenergy/axial_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/darkenergy/axial_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN axial_wolfram -->
Execution record of the program `axial_wolfram`:

```
program         axial_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_axial.wls
started (UTC)   2026-12-05T12:17:10Z
run time        2 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    11
output sha256   33b27303425b6c61fbf86d4ec2d34b1eaf378b28fc2cc6a99e1844c3cc0e6bc5
```

Complete output of this execution (standard output and error output):

~~~~
A1  verified  axial transformation: kinetic term invariant; (S, P) turn by 2 alpha, so S^2 + P^2 is invariant; the mass term is not invariant
A2  verified  det(kslash - Mop) = ((k^2)^2 - 2 a k^2 + a^2 - b2)^2, a = m^2 + Sigma^2 + Upsilon^2, b2 = 4 |m Sigma - Sigma x Upsilon|^2 (12 random rational cases, exact)
A2s verified  the same identity with symbols (order parameters in the plane of the isospin axes 1 and 3)
A3  verified  parallel order parameters: b2 = 4 m^2 upsilon^2 cos(alpha)^2 (masses^2 = m^2 + upsilon^2 +- 2 m upsilon |cos alpha|); perpendicular, equal lengths, m = 0: b2 = upsilon^4 (masses^2 = 2 upsilon^2 and 0)
A4  verified  Sum over +- of ln(k^2 + upsilon^2 + m^2 +- 2 m upsilon c) = 2 ln(k^2 + upsilon^2) + 2 m^2/(k^2 + upsilon^2) - 4 m^2 upsilon^2 c^2/(k^2 + upsilon^2)^2 + O(m^4)
A5  verified  I2 = Int d^4k/(2 pi)^4 (k^2 + M^2)^-2 with cutoff kmax = (1/(16 pi^2)) (ln(1 + kmax^2/M^2) - kmax^2/(kmax^2 + M^2))
A6  verified  axial minus vector trace = -8 M^2 eta^{mu nu} for one Dirac fermion; -16 M^2 eta^{mu nu} for the dark spinor with generator gammaCh (x) 1_2; -4 M^2 eta^{mu nu} with gammaCh (x) tau_3/2
A7  verified  normalization: kinetic term (F^2/2)(d beta)^2, F^2 = 16 M^2 I2, order parameters turn by alpha = 2 beta; theta = 2 alpha has decay constant f_A = F/4 = M Sqrt[I2]; V0 = 8 I2 m^2 M^2 = 8 f_A^2 m^2; mass of the axial mode = Sqrt[V''(beta)/F^2] = Sqrt[V0/(2 f_A^2)] = 2 m
A8  verified  propagator (kslash + C)/(k^2 - M^2); one-loop traces 4[(k^2 - M^2) + ((k+p)^2 - M^2)] - 4(p^2 - mu^2) with mu^2 = 4 m^2 (axial mode), 4 upsilon^2 (amplitude mode), 0 (two Goldstone modes), 4 M^2 (two heavy scalar modes); axial and amplitude mode do not mix
A9  verified  phi = phi_i Gamma(5/4) (2/(m t))^(1/4) J_{1/4}(m t) solves phi'' + (3/(2t)) phi' + m^2 phi = 0 and starts at phi_i; at late times its energy density is (1/2) m^2 phi_i^2 Gamma(5/4)^2 Sqrt[2] (2/Pi) (m t)^(-3/2) (checked at m t = 40000 to one part in 10^4)
written reports/darkenergy/axial_wolfram.tsv
~~~~
<!-- GQ:END -->

### A.3 The potential of version 2 and the axial mode in the expanding universe: the Rust program `darkenergy`

The manifest of the program (it has no dependency) and the program:

<!-- GQ:FILE code/rust/darkenergy/Cargo.toml -->
File `code/rust/darkenergy/Cargo.toml`:

```
lines    11
bytes    334
sha256   39f5c6d3725136c1c86e62806dfeb4c52197c73c15ab9b2960282cfd6b411b7b
```

~~~~
[package]
name = "darkenergy"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, items [3],[6]: the axial mode of the second potential of the dark spinor as dark energy (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/darkenergy/src/main.rs -->
File `code/rust/darkenergy/src/main.rs`:

```
lines    493
bytes    25570
sha256   bff06b859f91d147d14aa5dcc04e4c854163f042d26a694d2086e7b5ff91a9b0
```

~~~~
//! darkenergy -- PROJECT gq, items [3] and [6]: the second version of the potential of
//! the dark spinor, its axial mode, and that mode as a candidate for dark energy.
//!
//! PART I.  THE POTENTIAL OF VERSION 2 IN THE MEAN FIELD (units: momentum cutoff k_max = 1).
//!   V2 = m_ds Psibar Psi - (G_P/2) Sum_iota [ (Psibar tau_iota Psi)^2 + (Psibar i gammaCh tau_iota Psi)^2 ].
//! Constant order parameters Sigma (a vector in dark isospin, for the scalar terms) and
//! Upsilon (for the pseudoscalar terms) give two Dirac fermions with the squared masses
//!   M+-^2 = a +- sqrt(b2),  a = m_ds^2 + Sigma^2 + Upsilon^2,  b2 = 4 |m_ds Sigma - Sigma x Upsilon|^2
//! (checked in exact algebra by the Wolfram program check_axial.wls).  Each Dirac fermion of
//! mass M contributes -2 Int d^4k/(2 pi)^4 ln(k^2 + M^2) to the energy density, so
//!   V(Sigma, Upsilon) = (Sigma^2 + Upsilon^2)/(2 G_P)
//!        - (1/(4 pi^2)) Int_0^1 k^3 [ ln((k^2 + M+^2)/(k^2 + m_ds^2)) + ln((k^2 + M-^2)/(k^2 + m_ds^2)) ] dk,
//! measured from Sigma = Upsilon = 0.  For parallel order parameters, Sigma = upsilon cos(alpha) n,
//! Upsilon = upsilon sin(alpha) n:  M+-^2 = m_ds^2 + upsilon^2 +- 2 m_ds upsilon |cos alpha|.
//! THE PROGRAM COMPUTES
//!   1. for m_ds = 0: the minimum upsilon_star of V along the parallel direction (it is the same
//!      for every alpha: the flat direction of the axial symmetry);
//!   2. that parallel order parameters have a lower energy than non-parallel ones of the same length;
//!   3. for m_ds > 0: V(alpha), minimized over upsilon at each alpha, and its comparison with the
//!      leading formula  8 I2 m_ds^2 upsilon_star^2 cos(alpha)^2,
//!      I2 = (1/(16 pi^2)) (ln(1 + 1/M^2) - 1/(1 + M^2)) at M = upsilon_star;
//!   4. the decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha (the kinetic term of
//!      the mode is (f_A^2/2)(d theta)^2; exact algebra: check_axial.wls, checks A6 to A8), the height
//!      V_A0 = 8 f_A^2 m_ds^2 of the potential (V_A0/2)(1 + cos theta), and the mass of the axial mode,
//!      m_A = sqrt(d^2V/dtheta^2)/f_A = sqrt(d^2V/dalpha^2)/(2 f_A), compared with its exact value 2 m_ds.
//!      (CORRECTION, 5 December 2026: the first version of this program used f_A = 2 upsilon_star sqrt(I2),
//!      twice the true value, and so printed half the true mass.)
//!
//! PART II.  THE AXIAL MODE IN THE EXPANDING UNIVERSE (dark energy).
//! Variables: l = ln(a) (a the scale factor, a = 1 today); theta(l) the angle, measured from the
//! top of its potential; F = f_A/Mbar (Mbar = 1/sqrt(kappa_E), the reduced Planck mass; the Planck
//! mass is M_Pl = sqrt(8 pi) Mbar, so the cutoff is k_max = F M_Pl/(sqrt(8 pi) f_A/k_max) = 5.797 F M_Pl);
//! y = F dtheta/dl; h = H/H_0 (the Hubble rate in units of its present value); energy densities in
//! units of 3 H_0^2 Mbar^2: matter Omega_mat exp(-3 l), potential v = (v0/2)(1 + cos theta).
//!   h^2 = (Omega_mat exp(-3 l) + v)/(1 - y^2/6)                         (Friedmann equation)
//!   dtheta/dl = y/F
//!   dy/dl = -(3 + dlnh/dl) y + (3 v0/(2 F)) sin(theta)/h^2            (field equation)
//!   dlnh/dl = -(1/2)(3 Omega_mat exp(-3 l)/h^2 + y^2)
//! Start at redshift 99 with theta = delta (the displacement from the top) and the slowly rolling
//! solution of the matter era, y = (v0/(3 F)) sin(delta)/h^2.  The height v0 is adjusted so that
//! h = 1 today (then the dark energy is the fraction 1 - Omega_mat of the present density).
//! Equation of state of the field: w_de = (h^2 y^2/6 - v)/(h^2 y^2/6 + v).
//! NUMERICAL METHOD: the second-order backward differentiation formula (BDF2; first step with the
//! trapezoidal rule), each step solved by Newton's method, with N and 2N steps and extrapolation
//! (the error of BDF2 is proportional to 1/N^2).  No Runge-Kutta method is used.
//! OUTPUT OF PART II: for several values of F, the displacement delta that gives a chosen present
//! value w_0 of the equation of state, the fitted slope w_a of w_de(a) = w_0 + w_a (1 - a) (least
//! squares on 0.4 <= a <= 1), and the mass of the mode in units of H_0, m_A/H_0 = sqrt(3 v0/2)/F.
//!
//! BUILD AND RUN (from code/rust/darkenergy): cargo run --release
//! OUTPUT (folder reports/darkenergy): results_rust.tsv, alpha_curve_rust.tsv,
//! quintessence_rust.tsv, wz_curves_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const G_P: f64 = 30.0; // quartic coupling (benchmark of the project)
const NK: usize = 4000; // Simpson intervals in k (even)
const OMEGA_MAT: f64 = 0.315; // present matter fraction (Planck 2018)
const Z_START: f64 = 99.0;

// ----------------------------------------------------------------------------
// Part I: the mean-field potential
// ----------------------------------------------------------------------------
/// (1/(8 pi^2)) Int_0^1 k^3 f(k) dk  =  Int d^4k/(2 pi)^4 f(|k|) with the cutoff |k| <= 1
fn int4<F: Fn(f64) -> f64>(f: F) -> f64 {
    let h = 1.0 / NK as f64;
    let g = |k: f64| k * k * k * f(k);
    let mut s = g(0.0) + g(1.0);
    for i in 1..NK {
        s += g(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0 / (8.0 * PI * PI)
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// the two squared masses for the order parameters sigma, ups and the mass parameter m
fn masses2(sigma: [f64; 3], ups: [f64; 3], m: f64) -> (f64, f64) {
    let a = m * m + dot(sigma, sigma) + dot(ups, ups);
    let c = cross(sigma, ups);
    let v = [m * sigma[0] - c[0], m * sigma[1] - c[1], m * sigma[2] - c[2]];
    let b = 2.0 * dot(v, v).sqrt();
    (a + b, (a - b).max(0.0))
}
/// the mean-field potential, measured from sigma = ups = 0
fn veff(sigma: [f64; 3], ups: [f64; 3], m: f64) -> f64 {
    let (mp, mm) = masses2(sigma, ups, m);
    // k^3 ln(k^2 + 0) is integrable; avoid ln(0) at the single point k = 0, where the weight k^3 vanishes
    let lnr = |k: f64, m2: f64| if k == 0.0 { 0.0 } else { ((k * k + m2) / (k * k + m * m)).ln() };
    (dot(sigma, sigma) + dot(ups, ups)) / (2.0 * G_P) - 2.0 * int4(|k| lnr(k, mp) + lnr(k, mm))
}
/// parallel order parameters of length u at the angle alpha, along the third axis
fn parallel(u: f64, alpha: f64) -> ([f64; 3], [f64; 3]) {
    ([0.0, 0.0, u * alpha.cos()], [0.0, 0.0, u * alpha.sin()])
}
fn golden_min<F: Fn(f64) -> f64>(f: F, mut a: f64, mut b: f64) -> f64 {
    let r = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..90 {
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
fn i2(m: f64) -> f64 {
    ((1.0 + 1.0 / (m * m)).ln() - 1.0 / (1.0 + m * m)) / (16.0 * PI * PI)
}
/// V minimized over the length upsilon, at the angle alpha, for the mass parameter m
fn v_alpha(alpha: f64, m: f64) -> (f64, f64) {
    let f = |u: f64| {
        let (s, p) = parallel(u, alpha);
        veff(s, p, m)
    };
    let u = golden_min(f, 0.2, 0.7);
    (f(u), u)
}

// ----------------------------------------------------------------------------
// Part II: the axial mode in the expanding universe
// ----------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct Model {
    f: f64,  // F = f_A / reduced Planck mass
    v0: f64, // height of the potential in units of 3 H_0^2 Mbar^2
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
/// integrate from redshift Z_START to today with n steps; returns the list of (l, theta, y)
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
/// h^2 today minus 1, for given F, delta, v0 (Richardson-extrapolated from n and 2n steps)
fn closure(f: f64, delta: f64, v0: f64, n: usize) -> f64 {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    (4.0 * hb - ha) / 3.0 - 1.0
}
/// the height v0 for which h = 1 today (bisection on [lo, hi]); None if there is no sign change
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
        if closure(f, delta, mid, n) > 0.0 { hi = mid } else { lo = mid }
    }
    Some(0.5 * (lo + hi))
}
/// present equation of state w_0, the fit (w0_fit, wa_fit) on 0.4 <= a <= 1, the present angle
fn observables(md: &Model, delta: f64, n: usize) -> (f64, f64, f64, f64) {
    let tr = evolve(md, delta, n);
    let last = *tr.last().unwrap();
    let w0 = w_of(md, 0.0, last.1, last.2);
    // least squares for w = c0 + c1 (1 - a) on the points with a >= 0.4, weighted uniformly in a
    let (mut s1, mut sx, mut sxx, mut sw, mut sxw) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for k in 1..tr.len() {
        let (l, th, y) = tr[k];
        let a = l.exp();
        if a < 0.4 {
            continue;
        }
        let da = a - tr[k - 1].0.exp(); // weight: the step in a
        let x = 1.0 - a;
        let w = w_of(md, l, th, y);
        s1 += da;
        sx += da * x;
        sxx += da * x * x;
        sw += da * w;
        sxw += da * x * w;
    }
    let det = s1 * sxx - sx * sx;
    let c1 = (s1 * sxw - sx * sw) / det;
    let c0 = (sw - c1 * sx) / s1;
    (w0, c0, c1, last.1)
}

/// (w_0, h^2 today) for given F, delta, v0, extrapolated from n and 2n steps (error of BDF2 proportional to 1/n^2)
fn today(f: f64, delta: f64, v0: f64, n: usize) -> (f64, f64) {
    let md = Model { f, v0 };
    let a = *evolve(&md, delta, n).last().unwrap();
    let b = *evolve(&md, delta, 2 * n).last().unwrap();
    let (wa, wb) = (w_of(&md, 0.0, a.1, a.2), w_of(&md, 0.0, b.1, b.2));
    let (ha, hb) = (hubble2(&md, 0.0, a.1, a.2), hubble2(&md, 0.0, b.1, b.2));
    ((4.0 * wb - wa) / 3.0, (4.0 * hb - ha) / 3.0)
}
/// Newton's method in the two unknowns (ln delta, v0) for the two conditions w_0 = target and h = 1 today,
/// started from the result of the coarse search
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
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/darkenergy/");
    let mut ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        if v != 0.0 && v.abs() < 1e-3 {
            println!("{:<96}{:>16.6e}", name, v);
        } else {
            println!("{:<96}{:>16.10}", name, v);
        }
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };

    // ---------------- Part I ----------------
    let (v_min0, u_star) = v_alpha(0.5 * PI, 0.0);
    show("I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)", u_star, &mut res);
    show("I.1 m_ds = 0: V(upsilon_star) - V(0)", v_min0, &mut res);
    let spread = [0.0, 0.3, 0.7, 1.1, 1.5]
        .iter()
        .map(|&al| {
            let (s, p) = parallel(u_star, al);
            (veff(s, p, 0.0) - v_min0).abs()
        })
        .fold(0.0, f64::max);
    show("I.1 m_ds = 0: largest change of V along the flat direction (five angles)", spread, &mut res);
    ok &= spread < 1e-12 && (u_star - 0.428345287865).abs() < 1e-7;
    // alignment: order parameters of the same total length with an angle beta between Sigma and Upsilon
    for beta_deg in [30.0_f64, 60.0, 90.0] {
        let beta = beta_deg.to_radians();
        let l = u_star / 2.0_f64.sqrt();
        let s = [l, 0.0, 0.0];
        let p = [l * beta.cos(), l * beta.sin(), 0.0];
        let dv = veff(s, p, 0.0) - v_min0;
        show(&format!("I.2 m_ds = 0: V(non-parallel, angle {beta_deg} degrees between Sigma and Upsilon) - V(parallel)"), dv, &mut res);
        ok &= dv > 0.0;
    }
    let f_a = u_star * i2(u_star).sqrt();
    show("I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha", f_a, &mut res);
    show("I.4 cutoff in Planck masses per unit of F: k_max/(F M_Pl) = 1/(sqrt(8 pi) f_A)", 1.0 / ((8.0 * PI).sqrt() * f_a), &mut res);
    show("I.4 I2 at M = upsilon_star", i2(u_star), &mut res);
    let mut curve = String::from("alpha\tV_exact(m=0.05)\tV_formula(m=0.05)\tV_exact(m=0.005)\tV_formula(m=0.005)\n");
    for m in [0.05, 0.005, 0.0005] {
        let (v_bottom, u_bottom) = v_alpha(0.5 * PI, m);
        let (v_top, u_top) = v_alpha(0.0, m);
        let barrier = v_top - v_bottom;
        let formula = 8.0 * i2(u_star) * m * m * u_star * u_star;
        show(&format!("I.3 m_ds = {m}: barrier V(alpha=0) - V(alpha=pi/2), exact"), barrier, &mut res);
        show(&format!("I.3 m_ds = {m}: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2"), formula, &mut res);
        show(&format!("I.3 m_ds = {m}: exact/formula - 1"), barrier / formula - 1.0, &mut res);
        show(&format!("I.3 m_ds = {m}: upsilon at the bottom (alpha = pi/2)"), u_bottom, &mut res);
        show(&format!("I.3 m_ds = {m}: V at the bottom, measured from zero order parameters (the energy of the first breaking)"), v_bottom, &mut res);
        show(&format!("I.3 m_ds = {m}: upsilon at the top (alpha = 0)"), u_top, &mut res);
        // the shape: largest deviation of [V(alpha) - V(pi/2)]/barrier from cos^2(alpha)
        let mut dev = 0.0_f64;
        for i in 0..=18 {
            let al = i as f64 * PI / 36.0;
            let (v, _) = v_alpha(al, m);
            dev = dev.max(((v - v_bottom) / barrier - al.cos().powi(2)).abs());
        }
        show(&format!("I.3 m_ds = {m}: largest deviation of the shape from cos^2(alpha)"), dev, &mut res);
        // the mass of the axial mode from the curvature at the bottom: m_A^2 = (d^2V/dtheta^2)/f_A^2 = (d^2V/dalpha^2)/(4 f_A^2);
        // second differences with the steps e and e/2, extrapolated (the error is then proportional to e^4)
        let d2 = |e: f64| (v_alpha(0.5 * PI + e, m).0 - 2.0 * v_bottom + v_alpha(0.5 * PI - e, m).0) / (e * e);
        let e = 0.04;
        let curv = (4.0 * d2(0.5 * e) - d2(e)) / 3.0;
        let m_a = (curv / (4.0 * f_a * f_a)).sqrt();
        show(&format!("I.4 m_ds = {m}: mass of the axial mode from the curvature, m_A / (2 m_ds)"), m_a / (2.0 * m), &mut res);
        // the exact one-loop result is m_A = 2 m_ds with the kinetic term at the actual bottom, f_A^2 -> upsilon_bottom^2 I2:
        show(&format!("I.4 m_ds = {m}: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))"),
            (curv / (4.0 * u_bottom * u_bottom * i2((u_bottom * u_bottom + m * m).sqrt()))).sqrt() / (2.0 * m), &mut res);
        if m < 0.01 {
            ok &= (barrier / formula - 1.0).abs() < 0.02 && (m_a / (2.0 * m) - 1.0).abs() < 0.02;
        }
    }
    for i in 0..=36 {
        let al = i as f64 * PI / 36.0;
        let (v1, _) = v_alpha(al, 0.05);
        let (b1, _) = v_alpha(0.5 * PI, 0.05);
        let (v2, _) = v_alpha(al, 0.005);
        let (b2, _) = v_alpha(0.5 * PI, 0.005);
        let f1 = 8.0 * i2(u_star) * 0.05_f64.powi(2) * u_star * u_star * al.cos().powi(2);
        let f2 = 8.0 * i2(u_star) * 0.005_f64.powi(2) * u_star * u_star * al.cos().powi(2);
        let _ = writeln!(curve, "{:.6}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}", al, v1 - b1, f1, v2 - b2, f2);
    }
    std::fs::write(format!("{dir}alpha_curve_rust.tsv"), curve).expect("write");

    // ---------------- Part II ----------------
    let n = 4000;
    // a check of the integrator: a field that sits at the top (delta = 0) is a cosmological constant
    {
        let v0 = solve_v0(0.34, 0.0, n).unwrap();
        show("II.0 check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)", v0, &mut res);
        ok &= (v0 - (1.0 - OMEGA_MAT)).abs() < 1e-9;
    }
    // convergence of the method for one case
    {
        let md = Model { f: 0.34, v0: 0.8 };
        let a = *evolve(&md, 0.2, n).last().unwrap();
        let b = *evolve(&md, 0.2, 2 * n).last().unwrap();
        let c = *evolve(&md, 0.2, 4 * n).last().unwrap();
        let ratio = (a.1 - b.1) / (b.1 - c.1);
        show("II.0 check: ratio of successive differences of theta(today) for N, 2N, 4N steps (4 for second order)", ratio, &mut res);
        ok &= (ratio - 4.0).abs() < 0.2;
    }
    let mut table = String::from("F\tw0_target\tdelta\tv0\tw0\tw0_fit\twa_fit\ttheta_today\tm_A/H0\n");
    let mut curves = String::new();
    // F = 0.1725 is the value for which the cutoff equals the Planck mass (k_max = 0.99993 M_Pl)
    for f in [0.05, 0.1, 0.1725, 0.34, 1.0] {
        show(&format!("II. F = {f}: cutoff k_max / M_Pl"), f / ((8.0 * PI).sqrt() * f_a), &mut res);
        for w0_target in [-0.95, -0.90, -0.82, -0.70] {
            // find delta such that w_0 = w0_target: w_0 grows with delta; bisection on log(delta)
            // (w_0, present angle) for the displacement delta, with the height v0 that closes the universe
            let w0_of = |delta: f64| -> Option<(f64, f64)> {
                let v0 = solve_v0(f, delta, n / 4)?;
                let md = Model { f, v0 };
                let ob = observables(&md, delta, n / 4);
                Some((ob.0, ob.3))
            };
            // Come from very small displacements (1e-30 leaves the field at the top until today, w_0 = -1) and
            // find the FIRST displacement for which w_0 exceeds the target.  The field is then on its way down
            // for the first time (the "thawing" branch).  Larger displacements give fields that have passed
            // the bottom of the potential and oscillate; they also reach the target value of w_0 at some
            // moment, but they are not the case studied here.  While the present angle is below 0.01 it is
            // proportional to delta (the potential is a parabola near its top), so one jump brings it to 0.02;
            // from there steps of 0.05 in ln(delta); then bisection.
            let (mut lo, mut hi) = (1e-30_f64.ln(), f64::NAN);
            let mut ld = lo;
            let mut found = false;
            while ld < 3.0_f64.ln() {
                match w0_of(ld.exp()) {
                    Some((w, _)) if w > w0_target => {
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
                let _ = writeln!(table, "{}\t{}\tno solution", f, w0_target);
                println!("II. F = {f}, w_0 = {w0_target}: no displacement gives this value");
                continue;
            }
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                match w0_of(mid.exp()) {
                    Some((w, _)) if w > w0_target => hi = mid,
                    Some(_) => lo = mid,
                    None => hi = mid,
                }
            }
            // the coarse search above used n/4 steps; refine both unknowns with the extrapolated integration
            let delta = (0.5 * (lo + hi)).exp();
            let v0 = solve_v0(f, delta, n / 4).unwrap();
            // for a small F the field moves fast at the end (m_A/H_0 = 20 for F = 0.05): four times as many steps
            let nf = if f < 0.1 { 4 * n } else { n };
            let (delta, v0) = polish(f, w0_target, delta, v0, nf);
            let md = Model { f, v0 };
            let (_, c0, c1, th) = observables(&md, delta, 2 * nf);
            let (w0, h2) = today(f, delta, v0, nf);
            ok &= (h2 - 1.0).abs() < 1e-8;
            let ma = (1.5 * v0).sqrt() / f;
            println!(
                "II. F = {:<5} w_0 target {:<6}: delta = {:.6e}  v0 = {:.6}  w_0 = {:.6}  fit: w0 = {:.4}, wa = {:.4}  theta today = {:.5}  m_A/H0 = {:.4}",
                f, w0_target, delta, v0, w0, c0, c1, th, ma
            );
            let _ = writeln!(table, "{}\t{}\t{:.8e}\t{:.8}\t{:.8}\t{:.6}\t{:.6}\t{:.6}\t{:.6}", f, w0_target, delta, v0, w0, c0, c1, th, ma);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: delta\t{:.12e}", delta);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: v0\t{:.12e}", v0);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: w0_fit\t{:.12e}", c0);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: wa_fit\t{:.12e}", c1);
            let _ = writeln!(res, "II. F = {f}, w_0 target {w0_target}: m_A/H0\t{:.12e}", ma);
            // the field must still be on its first way down: between the top (0) and the bottom (pi)
            ok &= (w0 - w0_target).abs() < 1e-8 && th > 0.0 && th < PI;
            if (w0_target + 0.82).abs() < 1e-9 {
                // the curve w_de(z) for the figure
                let tr = evolve(&md, delta, 2 * nf);
                for k in (0..tr.len()).step_by(40) {
                    let (l, th, y) = tr[k];
                    let z = (-l).exp() - 1.0;
                    if z <= 3.0 {
                        let _ = writeln!(curves, "{}\t{:.6}\t{:.8}\t{:.8}", f, z, w_of(&md, l, th, y), th);
                    }
                }
            }
        }
    }
    std::fs::write(format!("{dir}quintessence_rust.tsv"), table).expect("write");
    std::fs::write(format!("{dir}wz_curves_rust.tsv"), format!("F\tz\tw_de\ttheta\n{curves}")).expect("write");

    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(res, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{dir}results_rust.tsv"), res).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN darkenergy_rust -->
Execution record of the program `darkenergy_rust`:

```
program         darkenergy_rust
language        Rust
command         cd code/rust/darkenergy && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T12:17:12Z
run time        42 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    64
output sha256   745d0d72cf998ab3a302296f92c69803e4c2665fad2f66a08be7312d88ea6da8
```

Complete output of this execution (standard output and error output):

~~~~
I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)                                 0.4283452880
I.1 m_ds = 0: V(upsilon_star) - V(0)                                                                -6.045606e-4
I.1 m_ds = 0: largest change of V along the flat direction (five angles)                            4.336809e-19
I.2 m_ds = 0: V(non-parallel, angle 30 degrees between Sigma and Upsilon) - V(parallel)              1.108322e-4
I.2 m_ds = 0: V(non-parallel, angle 60 degrees between Sigma and Upsilon) - V(parallel)              3.488894e-4
I.2 m_ds = 0: V(non-parallel, angle 90 degrees between Sigma and Upsilon) - V(parallel)              4.806974e-4
I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha                         0.0344113720
I.4 cutoff in Planck masses per unit of F: k_max/(F M_Pl) = 1/(sqrt(8 pi) f_A)                      5.7966633872
I.4 I2 at M = upsilon_star                                                                          0.0064538072
I.3 m_ds = 0.05: barrier V(alpha=0) - V(alpha=pi/2), exact                                           2.342624e-5
I.3 m_ds = 0.05: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2                         2.368285e-5
I.3 m_ds = 0.05: exact/formula - 1                                                                 -0.0108354102
I.3 m_ds = 0.05: upsilon at the bottom (alpha = pi/2)                                               0.4254170750
I.3 m_ds = 0.05: V at the bottom, measured from zero order parameters (the energy of the first breaking)    -5.834155e-4
I.3 m_ds = 0.05: upsilon at the top (alpha = 0)                                                     0.4235800690
I.3 m_ds = 0.05: largest deviation of the shape from cos^2(alpha)                                    7.097050e-4
I.4 m_ds = 0.05: mass of the axial mode from the curvature, m_A / (2 m_ds)                          0.9931638771
I.4 m_ds = 0.05: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))    0.9999999848
I.3 m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2), exact                                          2.368032e-7
I.3 m_ds = 0.005: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2                        2.368285e-7
I.3 m_ds = 0.005: exact/formula - 1                                                                 -1.068041e-4
I.3 m_ds = 0.005: upsilon at the bottom (alpha = pi/2)                                              0.4283160924
I.3 m_ds = 0.005: V at the bottom, measured from zero order parameters (the energy of the first breaking)    -6.043441e-4
I.3 m_ds = 0.005: upsilon at the top (alpha = 0)                                                    0.4282986049
I.3 m_ds = 0.005: largest deviation of the shape from cos^2(alpha)                                   7.364017e-6
I.4 m_ds = 0.005: mass of the axial mode from the curvature, m_A / (2 m_ds)                         0.9999318457
I.4 m_ds = 0.005: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))    0.9999999843
I.3 m_ds = 0.0005: barrier V(alpha=0) - V(alpha=pi/2), exact                                         2.368283e-9
I.3 m_ds = 0.0005: leading formula 8 I2 m_ds^2 upsilon_star^2 = 8 f_A^2 m_ds^2                       2.368285e-9
I.3 m_ds = 0.0005: exact/formula - 1                                                                -1.067791e-6
I.3 m_ds = 0.0005: upsilon at the bottom (alpha = pi/2)                                             0.4283450045
I.3 m_ds = 0.0005: V at the bottom, measured from zero order parameters (the energy of the first breaking)    -6.045584e-4
I.3 m_ds = 0.0005: upsilon at the top (alpha = 0)                                                   0.4283448080
I.3 m_ds = 0.0005: largest deviation of the shape from cos^2(alpha)                                  7.144363e-8
I.4 m_ds = 0.0005: mass of the axial mode from the curvature, m_A / (2 m_ds)                        1.0000012897
I.4 m_ds = 0.0005: the same with the decay constant at the actual bottom, upsilon_bottom sqrt(I2(m_star))    1.0000019652
II.0 check: delta = 0 (field at rest at the top): v0 found (expected 1 - Omega_mat = 0.685)         0.6850000000
II.0 check: ratio of successive differences of theta(today) for N, 2N, 4N steps (4 for second order)    3.9950415960
II. F = 0.05: cutoff k_max / M_Pl                                                                   0.2898331694
II. F = 0.05  w_0 target -0.95 : delta = 6.586977e-8  v0 = 0.687784  w_0 = -0.950000  fit: w0 = -0.9918, wa = -0.0201  theta today = 0.34195  m_A/H0 = 20.3143
II. F = 0.05  w_0 target -0.9  : delta = 9.128495e-8  v0 = 0.690606  w_0 = -0.900000  fit: w0 = -0.9835, wa = -0.0404  theta today = 0.48522  m_A/H0 = 20.3559
II. F = 0.05  w_0 target -0.82 : delta = 1.185228e-7  v0 = 0.695205  w_0 = -0.820000  fit: w0 = -0.9700, wa = -0.0732  theta today = 0.65463  m_A/H0 = 20.4236
II. F = 0.05  w_0 target -0.7  : delta = 1.455479e-7  v0 = 0.702310  w_0 = -0.700000  fit: w0 = -0.9495, wa = -0.1234  theta today = 0.85252  m_A/H0 = 20.5277
II. F = 0.1: cutoff k_max / M_Pl                                                                    0.5796663387
II. F = 0.1   w_0 target -0.95 : delta = 5.290748e-4  v0 = 0.691099  w_0 = -0.950000  fit: w0 = -0.9839, wa = -0.0381  theta today = 0.36874  m_A/H0 = 10.1816
II. F = 0.1   w_0 target -0.9  : delta = 7.321405e-4  v0 = 0.697287  w_0 = -0.900000  fit: w0 = -0.9677, wa = -0.0765  theta today = 0.52263  m_A/H0 = 10.2271
II. F = 0.1   w_0 target -0.82 : delta = 9.485006e-4  v0 = 0.707377  w_0 = -0.820000  fit: w0 = -0.9416, wa = -0.1383  theta today = 0.70377  m_A/H0 = 10.3008
II. F = 0.1   w_0 target -0.7  : delta = 1.161284e-3  v0 = 0.722984  w_0 = -0.700000  fit: w0 = -0.9020, wa = -0.2321  theta today = 0.91391  m_A/H0 = 10.4138
II. F = 0.1725: cutoff k_max / M_Pl                                                                 0.9999244343
II. F = 0.1725 w_0 target -0.95 : delta = 1.899330e-2  v0 = 0.697084  w_0 = -0.950000  fit: w0 = -0.9742, wa = -0.0576  theta today = 0.41232  m_A/H0 = 5.9279
II. F = 0.1725 w_0 target -0.9  : delta = 2.621645e-2  v0 = 0.709346  w_0 = -0.900000  fit: w0 = -0.9483, wa = -0.1152  theta today = 0.58305  m_A/H0 = 5.9798
II. F = 0.1725 w_0 target -0.82 : delta = 3.383539e-2  v0 = 0.729351  w_0 = -0.820000  fit: w0 = -0.9069, wa = -0.2076  theta today = 0.78226  m_A/H0 = 6.0635
II. F = 0.1725 w_0 target -0.7  : delta = 4.121733e-2  v0 = 0.760317  w_0 = -0.700000  fit: w0 = -0.8448, wa = -0.3465  theta today = 1.01032  m_A/H0 = 6.1909
II. F = 0.34: cutoff k_max / M_Pl                                                                   1.9708655517
II. F = 0.34  w_0 target -0.95 : delta = 1.866271e-1  v0 = 0.718151  w_0 = -0.950000  fit: w0 = -0.9613, wa = -0.0740  theta today = 0.53556  m_A/H0 = 3.0526
II. F = 0.34  w_0 target -0.9  : delta = 2.556829e-1  v0 = 0.751714  w_0 = -0.900000  fit: w0 = -0.9228, wa = -0.1479  theta today = 0.75046  m_A/H0 = 3.1232
II. F = 0.34  w_0 target -0.82 : delta = 3.264661e-1  v0 = 0.806326  w_0 = -0.820000  fit: w0 = -0.8617, wa = -0.2656  theta today = 0.99304  m_A/H0 = 3.2346
II. F = 0.34  w_0 target -0.7  : delta = 3.923402e-1  v0 = 0.890556  w_0 = -0.700000  fit: w0 = -0.7710, wa = -0.4415  theta today = 1.25812  m_A/H0 = 3.3994
II. F = 1: cutoff k_max / M_Pl                                                                      5.7966633872
II. F = 1     w_0 target -0.95 : delta = 9.497424e-1  v0 = 0.924128  w_0 = -0.950000  fit: w0 = -0.9523, wa = -0.0759  theta today = 1.10916  m_A/H0 = 1.1774
II. F = 1     w_0 target -0.9  : delta = 1.225767e0  v0 = 1.164650  w_0 = -0.900000  fit: w0 = -0.9051, wa = -0.1514  theta today = 1.45302  m_A/H0 = 1.3217
II. F = 1     w_0 target -0.82 : delta = 1.460591e0  v0 = 1.552943  w_0 = -0.820000  fit: w0 = -0.8304, wa = -0.2712  theta today = 1.76930  m_A/H0 = 1.5262
II. F = 1     w_0 target -0.7  : delta = 1.639869e0  v0 = 2.145223  w_0 = -0.700000  fit: w0 = -0.7205, wa = -0.4491  theta today = 2.04560  m_A/H0 = 1.7938
ALL CHECKS PASS: true
~~~~
<!-- GQ:END -->

### A.4 The independent check, and the numbers in ordinary units: the Python program `darkenergy.py`

<!-- GQ:FILE code/python/darkenergy.py -->
File `code/python/darkenergy.py`:

```
lines    339
bytes    19014
sha256   59e68caf597d19601e0eba2605ffee36d4ddebd55243c91f7871267021ff07aa
```

~~~~
#!/usr/bin/env python3
"""
darkenergy.py -- PROJECT gq, items [3] and [6]: independent check of the Rust
program "darkenergy", and the numbers of the dark matter and dark energy
analysis in ordinary units.

PART I (units k_max = 1).  The second version of the potential of the dark spinor,
    V2 = m_ds Psibar Psi - (G_P/2) Sum_iota [(Psibar tau_iota Psi)^2 + (Psibar i gammaCh tau_iota Psi)^2],
in the mean field with parallel order parameters of length upsilon at the angle alpha:
    V(upsilon, alpha) = upsilon^2/(2 G_P) - (1/(4 pi^2)) Sum_{+-} Int_0^1 k^3 ln((k^2 + M+-^2)/(k^2 + m_ds^2)) dk,
    M+-^2 = m_ds^2 + upsilon^2 +- 2 m_ds upsilon |cos alpha|.
Checked here with Gauss-Legendre quadrature (the Rust program uses Simpson's rule): the barrier
V(alpha = 0) - V(alpha = pi/2) minimized over upsilon, the decay constant f_A = upsilon_star sqrt(I2)
of the angle theta = 2 alpha, and the ratio m_A/(2 m_ds) of the mass of the axial mode,
m_A = sqrt(d^2V/dalpha^2)/(2 f_A), to its exact value 2 m_ds.
(CORRECTION, 5 December 2026: the first version of this program used f_A = 2 upsilon_star sqrt(I2),
twice the true value, and so found half the true mass of the mode and half the true cutoff.)

PART II.  The axial mode in the expanding universe (see the Rust program for the equations):
    h^2 = (Omega_mat exp(-3 l) + v)/(1 - y^2/6),  v = (v0/2)(1 + cos theta),
    dtheta/dl = y/F,  dy/dl = -(3 + dlnh/dl) y + (3 v0/(2F)) sin(theta)/h^2,
    dlnh/dl = -(1/2)(3 Omega_mat exp(-3 l)/h^2 + y^2).
For the displacement delta and the height v0 that the Rust program found for a present equation of
state w_0 = -0.82, this program integrates the same equations with a different method (the
trapezoidal rule, an implicit Adams-Moulton method, solved by Newton's method, with N and 2N steps
and extrapolation; the Rust program uses BDF2) and compares w_0 and h today.  No Runge-Kutta method.

PART III.  Numbers in ordinary units.  Constants (standard values, typed here; the cosmological
ones are those of the Planck 2018 analysis: H_0 = 67.4 km/s/Mpc, Omega_mat = 0.315, cold dark
matter Omega_c h^2 = 0.120): see the code.  Printed: the Hubble rate in eV; the critical and the
dark energy density; the cutoff k_max = F Mbar/(f_A/k_max), the mass of the mode m_A, the mass
parameter m_ds = m_A/2 and the height of the potential that belong to each F; the chance that a
random starting angle lies as close to the top as required; the gauge coupling for which
exp(-8 pi^2/g^2) equals m_ds/k_max (an order-of-magnitude estimate, see the code); the axial mode
as cold matter (the abundance of an oscillating field, and what it requires); the largest coupling
g_N of dark fermion number for which gravity still wins over the repulsion of two dark spinors;
the smallest mass of a dark spinor whose degenerate gas fits into a dwarf
galaxy; the temperature of a zeugon gas allowed by the bound on extra radiation; the Fermi
momentum of the dark matter today for several masses; the masses and radii of the largest dark balls.

USE:    python3 code/python/darkenergy.py       (standard library only)
        Run the Rust program "darkenergy" first: this program reads
        reports/darkenergy/quintessence_rust.tsv and results_rust.tsv.
OUTPUT: reports/darkenergy/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

G_P, OMEGA_MAT, Z_START = 30.0, 0.315, 99.0


def gauss_legendre(n):
    """Nodes and weights of the n-point Gauss-Legendre rule on [-1, 1] (Newton iteration)."""
    xs, ws = [], []
    for i in range(1, n + 1):
        x = math.cos(math.pi * (i - 0.25) / (n + 0.5))
        dp = 1.0
        for _ in range(100):
            p0, p1 = 1.0, x
            for k in range(2, n + 1):
                p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
            dp = n * (x * p1 - p0) / (x * x - 1.0)
            dx = p1 / dp
            x -= dx
            if abs(dx) < 1e-15:
                break
        xs.append(x)
        ws.append(2.0 / ((1.0 - x * x) * dp * dp))
    return xs, ws


XS, WS = gauss_legendre(200)


def int4(f):
    """(1/(8 pi^2)) Int_0^1 k^3 f(k) dk."""
    return sum(w * (0.5 * (1 + x)) ** 3 * f(0.5 * (1 + x)) for x, w in zip(XS, WS)) * 0.5 / (8.0 * math.pi ** 2)


def veff(u, alpha, m):
    b = 2.0 * m * u * abs(math.cos(alpha))
    mp, mm = m * m + u * u + b, max(m * m + u * u - b, 0.0)
    return u * u / (2.0 * G_P) - 2.0 * int4(lambda k: math.log((k * k + mp) / (k * k + m * m)) + math.log((k * k + mm) / (k * k + m * m)))


def golden_min(f, a, b):
    r = (math.sqrt(5.0) - 1.0) / 2.0
    c, d = b - r * (b - a), a + r * (b - a)
    fc, fd = f(c), f(d)
    for _ in range(90):
        if fc < fd:
            b, d, fd = d, c, fc
            c = b - r * (b - a)
            fc = f(c)
        else:
            a, c, fc = c, d, fd
            d = a + r * (b - a)
            fd = f(d)
    return 0.5 * (a + b)


def v_alpha(alpha, m):
    u = golden_min(lambda uu: veff(uu, alpha, m), 0.2, 0.7)
    return veff(u, alpha, m), u


def i2(m):
    return (math.log(1.0 + 1.0 / (m * m)) - 1.0 / (1.0 + m * m)) / (16.0 * math.pi ** 2)


# ---------------- Part II ----------------
def hubble2(f, v0, l, th, y):
    return (OMEGA_MAT * math.exp(-3.0 * l) + 0.5 * v0 * (1.0 + math.cos(th))) / (1.0 - y * y / 6.0)


def rhs(f, v0, l, th, y):
    h2 = hubble2(f, v0, l, th, y)
    dlnh = -0.5 * (3.0 * OMEGA_MAT * math.exp(-3.0 * l) / h2 + y * y)
    return y / f, -(3.0 + dlnh) * y + 1.5 * v0 / f * math.sin(th) / h2


def w_de(f, v0, l, th, y):
    h2 = hubble2(f, v0, l, th, y)
    kin, pot = h2 * y * y / 6.0, 0.5 * v0 * (1.0 + math.cos(th))
    return (kin - pot) / (kin + pot)


def evolve(f, v0, delta, n):
    """Trapezoidal rule with Newton's method from redshift Z_START to today; returns (theta, y) today."""
    l = -math.log(1.0 + Z_START)
    h = -l / n
    th, y = delta, v0 / (3.0 * f) * math.sin(delta) / (OMEGA_MAT * math.exp(-3.0 * l))
    fx, fy = rhs(f, v0, l, th, y)
    for _ in range(n):
        ln = l + h
        tn, yn = th + h * fx, y + h * fy
        for _ in range(60):
            gx, gy = rhs(f, v0, ln, tn, yn)
            r0, r1 = tn - th - 0.5 * h * (fx + gx), yn - y - 0.5 * h * (fy + gy)
            e0, e1 = 1e-7 * (abs(tn) + 1e-9), 1e-7 * (abs(yn) + 1e-9)
            ax, ay = rhs(f, v0, ln, tn + e0, yn)
            bx, by = rhs(f, v0, ln, tn, yn + e1)
            j00, j10 = 1.0 - 0.5 * h * (ax - gx) / e0, -0.5 * h * (ay - gy) / e0
            j01, j11 = -0.5 * h * (bx - gx) / e1, 1.0 - 0.5 * h * (by - gy) / e1
            det = j00 * j11 - j01 * j10
            d0, d1 = (r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det
            tn, yn = tn - d0, yn - d1
            if abs(d0) <= 1e-14 * (abs(tn) + 1e-14) and abs(d1) <= 1e-14 * (abs(yn) + 1e-14):
                break
        l, th, y = ln, tn, yn
        fx, fy = rhs(f, v0, l, th, y)
    return th, y


def today(f, v0, delta, n=3000):
    a, b = evolve(f, v0, delta, n), evolve(f, v0, delta, 2 * n)
    wa, wb = w_de(f, v0, 0.0, *a), w_de(f, v0, 0.0, *b)
    ha, hb = hubble2(f, v0, 0.0, *a), hubble2(f, v0, 0.0, *b)
    return (4.0 * wb - wa) / 3.0, (4.0 * hb - ha) / 3.0


def lane_emden_three_halves(n=40000):
    """First zero xi_1 of the Lane-Emden function of index 3/2 and xi_1^2 |theta'(xi_1)|.

    theta'' + (2/xi) theta' + theta^(3/2) = 0, theta(0) = 1, theta'(0) = 0, as a system for theta and
    phi = -xi^2 theta': theta' = -phi/xi^2, phi' = xi^2 theta^(3/2); start with the series at xi = 0.01;
    trapezoidal rule solved by iteration, with n and 2n steps and extrapolation.
    """
    def run(steps):
        x = 0.01
        h = (4.0 - x) / steps
        th, ph = 1.0 - x * x / 6.0 + x ** 4 / 80.0, x ** 3 / 3.0 - x ** 5 / 20.0
        while True:
            f0, g0 = -ph / (x * x), x * x * max(th, 0.0) ** 1.5
            tn, pn = th + h * f0, ph + h * g0
            for _ in range(50):
                f1, g1 = -pn / ((x + h) ** 2), (x + h) ** 2 * max(tn, 0.0) ** 1.5
                tn, pn = th + 0.5 * h * (f0 + f1), ph + 0.5 * h * (g0 + g1)
            if tn <= 0.0:
                frac = th / (th - tn)
                return x + frac * h, ph + frac * (pn - ph)
            x, th, ph = x + h, tn, pn
    a, b = run(n // 2), run(n)
    return (4.0 * b[0] - a[0]) / 3.0, (4.0 * b[1] - a[1]) / 3.0


def main():
    root = Path(__file__).resolve().parents[2] / "reports"
    rows, worst = [], 0.0

    def add(name, value):
        rows.append((name, value))

    def compare(name, value, reference, tol):
        nonlocal worst
        rel = abs(value / reference - 1.0)
        worst = max(worst, rel / tol)
        rows.append((name, value))
        rows.append((name + ": relative difference from the Rust program", rel))

    rust = {}
    for line in (root / "darkenergy" / "results_rust.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        k, v = line.split("\t")
        rust[k] = float(v)

    # ---- Part I ----
    v0min, u_star = v_alpha(0.5 * math.pi, 0.0)
    compare("I. m_ds = 0: upsilon_star", u_star, rust["I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)"], 1e-7)
    f_a = u_star * math.sqrt(i2(u_star))
    compare("I. decay constant f_A", f_a, rust["I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha"], 1e-7)
    m = 0.005
    vb, _ = v_alpha(0.5 * math.pi, m)
    vt, _ = v_alpha(0.0, m)
    compare("I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)", vt - vb, rust["I.3 m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2), exact"], 1e-5)
    def d2(e):
        return (v_alpha(0.5 * math.pi + e, m)[0] - 2.0 * vb + v_alpha(0.5 * math.pi - e, m)[0]) / (e * e)

    curv = (4.0 * d2(0.02) - d2(0.04)) / 3.0      # second differences with two steps, extrapolated
    compare("I. m_ds = 0.005: m_A/(2 m_ds)", math.sqrt(curv / (4.0 * f_a * f_a)) / (2.0 * m),
            rust["I.4 m_ds = 0.005: mass of the axial mode from the curvature, m_A / (2 m_ds)"], 1e-4)

    # ---- Part II ----
    table = [ln.split("\t") for ln in (root / "darkenergy" / "quintessence_rust.tsv").read_text(encoding="utf-8").splitlines()[1:]]
    cases = {}
    for r in table:
        if len(r) >= 9:
            cases[(float(r[0]), float(r[1]))] = dict(delta=float(r[2]), v0=float(r[3]), w0=float(r[4]), w0fit=float(r[5]), wafit=float(r[6]), ma=float(r[8]))
    fs = sorted({key[0] for key in cases})        # the values of F of the Rust table
    for f in fs:
        c = cases[(f, -0.82)]
        w0, h2 = today(f, c["v0"], c["delta"])
        compare(f"II. F = {f}: w_0 for the delta and v0 of the Rust program", w0, c["w0"], 2e-6)
        compare(f"II. F = {f}: h^2 today", h2, 1.0, 2e-6)

    # ---- Part III: ordinary units ----
    hbar_ev_s = 6.582119569e-16          # eV s
    mpc_km = 3.0856775814913673e19       # km in one megaparsec
    h0 = 67.4 / mpc_km * hbar_ev_s       # the Hubble rate today in eV
    m_pl = 1.220890e28                   # Planck mass G^(-1/2) in eV
    m_bar = m_pl / math.sqrt(8.0 * math.pi)   # reduced Planck mass 1/sqrt(kappa_E) in eV
    rho_crit = 3.0 * h0 ** 2 * m_bar ** 2     # critical density in eV^4
    add("III. Hubble rate H_0 in eV", h0)
    add("III. reduced Planck mass in eV", m_bar)
    add("III. critical density 3 H_0^2 Mbar^2 in eV^4", rho_crit)
    add("III. dark energy density (1 - Omega_mat) rho_crit: fourth root in meV", ((1.0 - OMEGA_MAT) * rho_crit) ** 0.25 * 1e3)
    for f in fs:
        c = cases[(f, -0.82)]
        k_max = f * m_bar / f_a                   # the cutoff in eV: f_A = F Mbar and f_A = 0.0344114 k_max
        m_ds = 0.5 * c["ma"] * h0                 # the mass of the mode is twice the mass parameter
        add(f"III. F = {f}: cutoff k_max / M_Pl  (k_max = F Mbar / {f_a:.6f})", k_max / m_pl)
        add(f"III. F = {f}: mass of the axial mode m_A in eV (w_0 = -0.82)", c["ma"] * h0)
        add(f"III. F = {f}: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)", m_ds)
        add(f"III. F = {f}: mass parameter m_ds in units of H_0", m_ds / h0)
        add(f"III. F = {f}: height of the potential V_A0, fourth root in meV", (c["v0"] * rho_crit) ** 0.25 * 1e3)
        # the starting angle must lie within delta of the top; a random angle between 0 and 2 pi does so with the chance delta/pi
        add(f"III. F = {f}: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)", c["delta"] / math.pi)
        add(f"III. F = {f}: ratio m_ds / k_max", m_ds / k_max)
        # An order-of-magnitude estimate, not a result of the project: if the mass parameter were produced by the
        # instantons of dark isospin, it would be of the order k_max exp(-8 pi^2/g^2) (prefactor ignored); the
        # coupling g for which this equals the m_ds found above:
        add(f"III. F = {f}: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)", math.sqrt(8.0 * math.pi ** 2 / math.log(k_max / m_ds)))
    # The axial mode as cold matter.  A field of mass m_A displaced by the angle theta_i from the bottom of its potential
    # starts to oscillate when the Hubble rate falls below its mass; in the radiation era the exact solution (check A9 of
    # check_axial.wls) gives today the density parameter
    #     Omega_A = (4 Gamma(5/4)^2/(3 pi)) Omega_rad^(3/4) (m_A/H_0)^(1/2) (f_A theta_i/Mbar)^2
    # (small angles; the number of radiation species is taken as today's, which is right for m_A below about 1e-17 eV).
    k_boltzmann = 8.617333e-5            # eV per kelvin
    t_cmb = 2.7255 * k_boltzmann         # temperature of the cosmic microwave background in eV
    omega_gamma = (math.pi ** 2 / 15.0) * t_cmb ** 4 / rho_crit
    omega_rad = omega_gamma * (1.0 + (7.0 / 8.0) * (4.0 / 11.0) ** (4.0 / 3.0) * 3.044)
    coeff_mis = 4.0 * math.gamma(1.25) ** 2 / (3.0 * math.pi) * omega_rad ** 0.75
    omega_cdm = 0.120 / 0.674 ** 2
    add("III. radiation today (photons and three kinds of massless neutrinos): Omega_rad", omega_rad)
    add("III. axial mode as cold matter: Omega_A / [(m_A/H_0)^(1/2) (f_A theta_i/Mbar)^2]", coeff_mis)
    add("III. cold dark matter today: Omega_cdm", omega_cdm)
    for label, m_a in (("2e-20 eV", 2.0e-20), ("3e-19 eV", 3.0e-19), ("1e-17 eV", 1.0e-17)):
        f_theta = math.sqrt(omega_cdm / (coeff_mis * math.sqrt(m_a / h0)))     # f_A theta_i / Mbar
        add(f"III. m_A = {label}: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter", f_theta)
        add(f"III. m_A = {label}: the same, f_A theta_i in GeV", f_theta * m_bar * 1e-9)
        add(f"III. m_A = {label}: cutoff k_max / M_Pl for theta_i = 1", f_theta * m_bar / f_a / m_pl)
        add(f"III. m_A = {label}: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)", 0.5 * m_a / (f_theta * m_bar / f_a))
    # The repulsion of two dark spinors by the gauge boson of dark fermion number, g_N^2/(4 pi r), against their
    # gravitational attraction, m_star^2/(M_Pl^2 r): gravity wins if g_N < sqrt(4 pi) m_star/M_Pl, m_star = 0.428345 k_max.
    for label, kmax_ev in (("1 keV", 1.0e3), ("1 GeV", 1.0e9), ("4.5e5 GeV", 4.5e14), ("4.5e8 GeV", 4.5e17), ("M_Pl", m_pl)):
        add(f"III. k_max = {label}: largest g_N for which gravity wins over the number repulsion", math.sqrt(4.0 * math.pi) * 0.428345 * kmax_ev / m_pl)
    # The degenerate gas of dark spinors in a dwarf galaxy.  A cold, non-relativistic Fermi gas of particles of mass m
    # with g = 4 modes has the pressure P = K rho^(5/3), K = (1/5)(6 pi^2/g)^(2/3)/m^(8/3); a ball of it held together
    # by its own (Newtonian) gravity obeys M R^3 = C/(G^3 m^8) with
    # C = 4 pi (5 Khat/(8 pi))^3 xi1^3 (xi1^2 |theta'(xi1)|), Khat = (1/5)(6 pi^2/g)^(2/3),
    # where xi1 and xi1^2 |theta'(xi1)| belong to the Lane-Emden function of index 3/2, computed here.
    xi1, mfac = lane_emden_three_halves()
    add("III. Lane-Emden function of index 3/2: first zero xi_1", xi1)
    add("III. Lane-Emden function of index 3/2: xi_1^2 |theta'(xi_1)|", mfac)
    khat = 0.2 * (6.0 * math.pi ** 2 / 4.0) ** (2.0 / 3.0)
    c_le = 4.0 * math.pi * (5.0 * khat / (8.0 * math.pi)) ** 3 * xi1 ** 3 * mfac
    add("III. constant C of M R^3 = C/(G^3 m^8) for four fermion modes", c_le)
    ev_kg = 1.78266192e-36               # kg per eV
    m_sun_ev = 1.98841e30 / ev_kg        # solar mass in eV
    hbar_c_ev_m = 1.973269804e-7         # eV m
    pc_m = 3.0856775814913673e16
    mass, radius = 1.0e7 * m_sun_ev, 300.0 * pc_m / hbar_c_ev_m    # 10^7 solar masses within 300 parsec, in eV and 1/eV
    m_min = (c_le * m_pl ** 6 / (mass * radius ** 3)) ** 0.125
    add("III. dwarf galaxy (10^7 solar masses within 300 pc): mass of the dark spinor for which the degenerate gas has this size, in eV", m_min)
    # the zeugon as radiation: Delta N_eff = (8/7)(11/4)^(4/3) xi^4 for a massless vector with temperature xi T_photon
    coeff = (8.0 / 7.0) * (11.0 / 4.0) ** (4.0 / 3.0)
    add("III. zeugon gas: Delta N_eff / xi^4", coeff)
    dn_max = 2.99 + 2 * 0.17 - 3.044
    add("III. largest Delta N_eff allowed at two standard deviations (N_eff = 2.99 +- 0.17, standard value 3.044)", dn_max)
    add("III. largest temperature ratio xi of the zeugon gas", (dn_max / coeff) ** 0.25)
    # the Fermi momentum of the dark matter today (four modes: n = 2 k_F^3/(3 pi^2)) for several masses
    h_small = 0.674
    rho_dm = 0.120 / h_small ** 2 * rho_crit
    add("III. cold dark matter density today: fourth root in meV", rho_dm ** 0.25 * 1e3)
    for label, mass_ev in (("0.3 keV", 300.0), ("1 keV", 1.0e3), ("1 GeV", 1.0e9), ("0.43 M_Pl", 0.428345 * m_pl)):
        k_f = (1.5 * math.pi ** 2 * rho_dm / mass_ev) ** (1.0 / 3.0)
        add(f"III. m_star = {label}: Fermi velocity k_F/m_star of the dark matter at its mean density today", k_f / mass_ev)
        add(f"III. m_star = {label}: w_E = k_F^2/(5 m_star^2) today", (k_f / mass_ev) ** 2 / 5.0)
    # the largest dark ball: M_max = 1.240691 M_Pl^3/k_max^2 (a result of the project: the largest mass of a ball of the
    # superfluid in hydrostatic equilibrium, computed by three agreeing programs)
    mmax = 1.240691
    rmax = 13.486398                     # its radius in units M_Pl/k_max^2 (same computation)
    for label, kmax_ev in (("1 GeV", 1.0e9), ("4.5e5 GeV", 4.5e14), ("4.5e8 GeV", 4.5e17), ("M_Pl", m_pl)):
        add(f"III. k_max = {label}: largest mass of a dark ball in solar masses", mmax * m_pl ** 3 / kmax_ev ** 2 / m_sun_ev)
        add(f"III. k_max = {label}: radius of that ball in metres", rmax * m_pl / kmax_ev ** 2 * hbar_c_ev_m)

    ok = worst <= 1.0
    with open(root / "darkenergy" / "results_python.tsv", "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:118s} {v:.8f}" if 1e-3 <= abs(v) < 1e6 else f"{k:118s} {v:.6e}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"agrees with the Rust values within the stated tolerances (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN darkenergy_python -->
Execution record of the program `darkenergy_python`:

```
program         darkenergy_python
language        Python
command         timeout -k 10 360 python3 code/python/darkenergy.py
started (UTC)   2026-12-05T12:17:54Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    117
output sha256   0ad186784e8c9ea37de16815157840d4ccd16bdd7591935775512a8036e55040
```

Complete output of this execution (standard output and error output):

~~~~
I. m_ds = 0: upsilon_star                                                                                              0.42834529
I. m_ds = 0: upsilon_star: relative difference from the Rust program                                                   9.814372e-14
I. decay constant f_A                                                                                                  0.03441137
I. decay constant f_A: relative difference from the Rust program                                                       1.096900e-13
I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)                                                                    2.368032e-07
I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2): relative difference from the Rust program                         1.450917e-11
I. m_ds = 0.005: m_A/(2 m_ds)                                                                                          0.99993185
I. m_ds = 0.005: m_A/(2 m_ds): relative difference from the Rust program                                               4.197068e-09
II. F = 0.05: w_0 for the delta and v0 of the Rust program                                                             -0.82000006
II. F = 0.05: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                  7.534738e-08
II. F = 0.05: h^2 today                                                                                                1.00000000
II. F = 0.05: h^2 today: relative difference from the Rust program                                                     2.586567e-09
II. F = 0.1: w_0 for the delta and v0 of the Rust program                                                              -0.82000007
II. F = 0.1: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                   8.075308e-08
II. F = 0.1: h^2 today                                                                                                 1.00000001
II. F = 0.1: h^2 today: relative difference from the Rust program                                                      1.212324e-08
II. F = 0.1725: w_0 for the delta and v0 of the Rust program                                                           -0.82000001
II. F = 0.1725: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                6.875973e-09
II. F = 0.1725: h^2 today                                                                                              1.00000001
II. F = 0.1725: h^2 today: relative difference from the Rust program                                                   5.206862e-09
II. F = 0.34: w_0 for the delta and v0 of the Rust program                                                             -0.82000000
II. F = 0.34: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                  1.560645e-09
II. F = 0.34: h^2 today                                                                                                1.00000000
II. F = 0.34: h^2 today: relative difference from the Rust program                                                     1.747257e-09
II. F = 1.0: w_0 for the delta and v0 of the Rust program                                                              -0.82000000
II. F = 1.0: w_0 for the delta and v0 of the Rust program: relative difference from the Rust program                   1.432928e-09
II. F = 1.0: h^2 today                                                                                                 1.00000000
II. F = 1.0: h^2 today: relative difference from the Rust program                                                      4.008887e-09
III. Hubble rate H_0 in eV                                                                                             1.437723e-33
III. reduced Planck mass in eV                                                                                         2.435323e+27
III. critical density 3 H_0^2 Mbar^2 in eV^4                                                                           3.677771e-11
III. dark energy density (1 - Omega_mat) rho_crit: fourth root in meV                                                  2.24036521
III. F = 0.05: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                        0.28983317
III. F = 0.05: mass of the axial mode m_A in eV (w_0 = -0.82)                                                          2.936346e-32
III. F = 0.05: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                         1.468173e-32
III. F = 0.05: mass parameter m_ds in units of H_0                                                                     10.21179700
III. F = 0.05: height of the potential V_A0, fourth root in meV                                                        2.24866340
III. F = 0.05: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                     3.772699e-08
III. F = 0.05: ratio m_ds / k_max                                                                                      4.149088e-60
III. F = 0.05: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                                0.75990524
III. F = 0.1: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                         0.57966634
III. F = 0.1: mass of the axial mode m_A in eV (w_0 = -0.82)                                                           1.480970e-32
III. F = 0.1: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                          7.404850e-33
III. F = 0.1: mass parameter m_ds in units of H_0                                                                      5.15040250
III. F = 0.1: height of the potential V_A0, fourth root in meV                                                         2.25844197
III. F = 0.1: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                      3.019171e-04
III. F = 0.1: ratio m_ds / k_max                                                                                       1.046313e-60
III. F = 0.1: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                                 0.75610579
III. F = 0.1725: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                      0.99992443
III. F = 0.1725: mass of the axial mode m_A in eV (w_0 = -0.82)                                                        8.717663e-33
III. F = 0.1725: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                       4.358831e-33
III. F = 0.1725: mass parameter m_ds in units of H_0                                                                   3.03176100
III. F = 0.1725: height of the potential V_A0, fourth root in meV                                                      2.27578060
III. F = 0.1725: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                   0.01077014
III. F = 0.1725: ratio m_ds / k_max                                                                                    3.570478e-61
III. F = 0.1725: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                              0.75317980
III. F = 0.34: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                        1.97086555
III. F = 0.34: mass of the axial mode m_A in eV (w_0 = -0.82)                                                          4.650474e-33
III. F = 0.34: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                         2.325237e-33
III. F = 0.34: mass parameter m_ds in units of H_0                                                                     1.61730550
III. F = 0.34: height of the potential V_A0, fourth root in meV                                                        2.33358630
III. F = 0.34: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                     0.10391738
III. F = 0.34: ratio m_ds / k_max                                                                                      9.663482e-62
III. F = 0.34: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                                0.74966837
III. F = 1.0: cutoff k_max / M_Pl  (k_max = F Mbar / 0.034411)                                                         5.79666339
III. F = 1.0: mass of the axial mode m_A in eV (w_0 = -0.82)                                                           2.194313e-33
III. F = 1.0: mass parameter m_ds = m_A/2 in eV (w_0 = -0.82)                                                          1.097156e-33
III. F = 1.0: mass parameter m_ds in units of H_0                                                                      0.76312100
III. F = 1.0: height of the potential V_A0, fourth root in meV                                                         2.74906539
III. F = 1.0: chance delta/pi that a random starting angle is this close to the top (w_0 = -0.82)                      0.46492062
III. F = 1.0: ratio m_ds / k_max                                                                                       1.550293e-62
III. F = 1.0: coupling g with exp(-8 pi^2/g^2) = m_ds/k_max (estimate)                                                 0.74483333
III. radiation today (photons and three kinds of massless neutrinos): Omega_rad                                        9.207134e-05
III. axial mode as cold matter: Omega_A / [(m_A/H_0)^(1/2) (f_A theta_i/Mbar)^2]                                       3.277362e-04
III. cold dark matter today: Omega_cdm                                                                                 0.26415659
III. m_A = 2e-20 eV: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter                        0.01470042
III. m_A = 2e-20 eV: the same, f_A theta_i in GeV                                                                      3.580028e+16
III. m_A = 2e-20 eV: cutoff k_max / M_Pl for theta_i = 1                                                               0.08521340
III. m_A = 2e-20 eV: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)                                         9.612040e-48
III. m_A = 3e-19 eV: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter                        0.00746977
III. m_A = 3e-19 eV: the same, f_A theta_i in GeV                                                                      1.819129e+16
III. m_A = 3e-19 eV: cutoff k_max / M_Pl for theta_i = 1                                                               0.04329972
III. m_A = 3e-19 eV: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)                                         2.837459e-46
III. m_A = 1e-17 eV: f_A theta_i / Mbar for which the axial mode is all of the cold dark matter                        0.00310876
III. m_A = 1e-17 eV: the same, f_A theta_i in GeV                                                                      7.570838e+15
III. m_A = 1e-17 eV: cutoff k_max / M_Pl for theta_i = 1                                                               0.01802044
III. m_A = 1e-17 eV: mass parameter m_ds = m_A/2 over the cutoff (theta_i = 1)                                         2.272626e-44
III. k_max = 1 keV: largest g_N for which gravity wins over the number repulsion                                       1.243719e-25
III. k_max = 1 GeV: largest g_N for which gravity wins over the number repulsion                                       1.243719e-19
III. k_max = 4.5e5 GeV: largest g_N for which gravity wins over the number repulsion                                   5.596733e-14
III. k_max = 4.5e8 GeV: largest g_N for which gravity wins over the number repulsion                                   5.596733e-11
III. k_max = M_Pl: largest g_N for which gravity wins over the number repulsion                                        1.51844349
III. Lane-Emden function of index 3/2: first zero xi_1                                                                 3.65375374
III. Lane-Emden function of index 3/2: xi_1^2 |theta'(xi_1)|                                                           2.71405512
III. constant C of M R^3 = C/(G^3 m^8) for four fermion modes                                                          22.96723820
III. dwarf galaxy (10^7 solar masses within 300 pc): mass of the dark spinor for which the degenerate gas has this size, in eV 300.25094411
III. zeugon gas: Delta N_eff / xi^4                                                                                    4.40320466
III. largest Delta N_eff allowed at two standard deviations (N_eff = 2.99 +- 0.17, standard value 3.044)               0.28600000
III. largest temperature ratio xi of the zeugon gas                                                                    0.50483481
III. cold dark matter density today: fourth root in meV                                                                1.76547487
III. m_star = 0.3 keV: Fermi velocity k_F/m_star of the dark matter at its mean density today                          2.608860e-07
III. m_star = 0.3 keV: w_E = k_F^2/(5 m_star^2) today                                                                  1.361230e-14
III. m_star = 1 keV: Fermi velocity k_F/m_star of the dark matter at its mean density today                            5.239370e-08
III. m_star = 1 keV: w_E = k_F^2/(5 m_star^2) today                                                                    5.490199e-16
III. m_star = 1 GeV: Fermi velocity k_F/m_star of the dark matter at its mean density today                            5.239370e-16
III. m_star = 1 GeV: w_E = k_F^2/(5 m_star^2) today                                                                    5.490199e-32
III. m_star = 0.43 M_Pl: Fermi velocity k_F/m_star of the dark matter at its mean density today                        5.771899e-41
III. m_star = 0.43 M_Pl: w_E = k_F^2/(5 m_star^2) today                                                                6.662964e-82
III. k_max = 1 GeV: largest mass of a dark ball in solar masses                                                        2.02421338
III. k_max = 1 GeV: radius of that ball in metres                                                                      32490.69331324
III. k_max = 4.5e5 GeV: largest mass of a dark ball in solar masses                                                    9.996115e-12
III. k_max = 4.5e5 GeV: radius of that ball in metres                                                                  1.604479e-07
III. k_max = 4.5e8 GeV: largest mass of a dark ball in solar masses                                                    9.996115e-18
III. k_max = 4.5e8 GeV: radius of that ball in metres                                                                  1.604479e-13
III. k_max = M_Pl: largest mass of a dark ball in solar masses                                                         1.358011e-38
III. k_max = M_Pl: radius of that ball in metres                                                                       2.179746e-34
AGREES WITH THE RUST PROGRAM: True
~~~~
<!-- GQ:END -->

### A.5 The computation with the solver IDA, and the figures: the Wolfram program `darkenergy.wls`

<!-- GQ:FILE code/wolfram/darkenergy.wls -->
File `code/wolfram/darkenergy.wls`:

```
lines    140
bytes    13365
sha256   33546cfad67a36bb6fddb2d875be1eae05e9c5546bb70aa616acbbbec6dbe390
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
   darkenergy.wls -- PROJECT gq, items [3] and [6]: third, independent computation
   of the axial mode of the second potential of the dark spinor and of its
   evolution as dark energy, and the three figures of this part of the project.

   PART I (units kmax = 1).  Parallel order parameters of length u at the angle al; mass parameter m:
     V(u, al) = u^2/(2 gP) - (1/(4 Pi^2)) Sum_{+-} Int_0^1 k^3 Log[(k^2 + Mpm^2)/(k^2 + m^2)] dk,
     Mpm^2 = m^2 + u^2 +- 2 m u |Cos[al]|.
   Computed here with NIntegrate and FindMinimum: the minimum ustar for m = 0, the barrier
   V(al = 0) - V(al = Pi/2) for m = 0.005, the decay constant fA = ustar Sqrt[I2] of the angle th = 2 al
   (the kinetic term of the mode is (fA^2/2)(d th)^2; then the potential is (V0/2)(1 + Cos[th]) with
   V0 = 8 fA^2 m^2 and the mass of the mode is 2 m: exact algebra in check_axial.wls, checks A6 to A8).
   (CORRECTION, 5 December 2026: the first version of this program used fA = 2 ustar Sqrt[I2], twice the
   true value, and so its figures showed half the true cutoff.)
   PART II.  The axial mode in the expanding universe; l = Log[a]; th the angle from the top of its potential;
   F = fA/(reduced Planck mass); y = F th'; h = H/H0; v = (v0/2)(1 + Cos[th]); Omat the present matter fraction:
     h^2 = (Omat Exp[-3 l] + v)/(1 - y^2/6),   th' = y/F,
     y' = -(3 + dlnh) y + (3 v0/(2 F)) Sin[th]/h^2,   dlnh = -(1/2)(3 Omat Exp[-3 l]/h^2 + y^2).
   METHOD: NDSolve with Method -> "IDA" (the backward differentiation solver of the SUNDIALS library), from
   redshift 99 to today, for the displacement and the height that the Rust program found for a present equation
   of state -0.82; the present equation of state and the present Hubble rate are compared with the Rust program.
   OUTPUT: reports/darkenergy/results_wolfram.tsv; reports/darkenergy/wz_points_wolfram.tsv (the points of the
           curves of the equation of state: F, z, w_de); figures/fig_axial_potential, fig_dark_energy_w,
           fig_w0_wa, fig_axial_start (each .pdf and .png)
   RUN (after the Rust program, whose tables it reads):
        code/scripts/wolfram_run.sh code/wolfram/darkenergy.wls   (from the top folder of the repository)
   =========================================================================== *)
gP = 30.; omat = 0.315; zStart = 99.;
rows = {}; worst = 0.;
compare[name_, value_, reference_, tol_] := Module[{rel = Abs[value/reference - 1]},
   worst = Max[worst, rel/tol]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": relative difference from the Rust program", rel}];
   Print[StringPadRight[name, 62], StringPadRight[ToString[value, InputForm], 24], " relative difference from the Rust program: ", ToString[rel, InputForm]]];
rust = Association[Rule @@@ Select[Rest[Import["reports/darkenergy/results_rust.tsv", "TSV"]], Length[#] == 2 &]];

(* ---- Part I ---- *)
int4[f_] := NIntegrate[k^3 f[k], {k, 0, 1}, PrecisionGoal -> 12, AccuracyGoal -> Infinity, Method -> {"GlobalAdaptive", "SymbolicProcessing" -> 0}]/(8 Pi^2);
veff[u_?NumericQ, al_?NumericQ, m_] := Module[{b = 2 m u Abs[Cos[al]], mp, mm},
   mp = m^2 + u^2 + b; mm = Max[m^2 + u^2 - b, 0.];
   u^2/(2 gP) - 2 int4[Function[k, Log[(k^2 + mp)/(k^2 + m^2)] + Log[(k^2 + mm)/(k^2 + m^2)]]]];
valpha[al_, m_] := Module[{uu, r}, r = FindMinimum[veff[uu, al, m], {uu, 0.4, 0.3, 0.6}, AccuracyGoal -> 7, PrecisionGoal -> 7]; {r[[1]], uu /. r[[2]]}];
i2[m_] := (Log[1 + 1/m^2] - 1/(1 + m^2))/(16 Pi^2);
{vmin0, ustar} = valpha[Pi/2., 0.];
compare["I. m_ds = 0: upsilon_star", ustar, rust["I.1 m_ds = 0: minimum upsilon_star of V (parallel order parameters)"], 10.^-6];
fA = ustar Sqrt[i2[ustar]];
compare["I. decay constant f_A", fA, rust["I.4 decay constant f_A = upsilon_star sqrt(I2) of the angle theta = 2 alpha"], 10.^-6];
kmaxPerF = 1/(Sqrt[8 Pi] fA);        (* the cutoff in Planck masses for F = 1: kmax = F Mbar/(fA/kmax), M_Pl = Sqrt[8 Pi] Mbar *)
compare["I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)", valpha[0., 0.005][[1]] - valpha[Pi/2., 0.005][[1]], rust["I.3 m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2), exact"], 10.^-5];

(* ---- Part II: the IDA solver ---- *)
table = Select[Rest[Import["reports/darkenergy/quintessence_rust.tsv", "TSV"]], Length[#] >= 9 &];     (* F, w0 target, delta, v0, w0, w0fit, wafit, theta, mA/H0 *)
h2of[ff_, v0_, l_, th_, y_] := (omat Exp[-3 l] + (v0/2) (1 + Cos[th]))/(1 - y^2/6);
wOf[ff_, v0_, l_, th_, y_] := With[{kin = h2of[ff, v0, l, th, y] y^2/6, pot = (v0/2) (1 + Cos[th])}, (kin - pot)/(kin + pot)];
solve[ff_, v0_, delta_] := Module[{l0 = -Log[1 + zStart], th, y, l, sol},
   sol = NDSolve[{th'[l] == y[l]/ff,
      y'[l] == -(3 - (1/2) (3 omat Exp[-3 l]/h2of[ff, v0, l, th[l], y[l]] + y[l]^2)) y[l] + (3 v0/(2 ff)) Sin[th[l]]/h2of[ff, v0, l, th[l], y[l]],
      th[l0] == delta, y[l0] == v0/(3 ff) Sin[delta]/(omat Exp[-3 l0])}, {th, y}, {l, l0, 0},
     Method -> "IDA", AccuracyGoal -> 22, PrecisionGoal -> 11, MaxSteps -> 10^6];
   (* AccuracyGoal 22: the error test must be a RELATIVE one, because for a small F the angle starts at 1e-7
      and grows by a factor of several millions; with an absolute tolerance of 1e-13 the first part of the
      path would be computed to six digits only *)
   {th /. First[sol], y /. First[sol]}];
fs = Union[table[[All, 1]]];        (* the values of F of the Rust table *)
fsLabel = Map[If[# == Round[#], ToString[Round[#]] <> ".0", ToString[#]] &, fs];
curvesOwn = {};
Do[Module[{c = SelectFirst[table, Abs[#[[1]] - ff] < 10^-9 && Abs[#[[2]] + 0.82] < 10^-9 &], th, y},
   {th, y} = solve[ff, c[[4]], c[[3]]];
   compare["II. F = " <> ToString[ff] <> ": w_0", wOf[ff, c[[4]], 0., th[0.], y[0.]], c[[5]], 2.*10^-6];
   compare["II. F = " <> ToString[ff] <> ": h^2 today", h2of[ff, c[[4]], 0., th[0.], y[0.]], 1., 2.*10^-6];
   AppendTo[curvesOwn, Table[{zz, wOf[ff, c[[4]], -Log[1 + zz], th[-Log[1 + zz]], y[-Log[1 + zz]]]}, {zz, {0., 0.5, 1., 2.}}]]], {ff, fs}];
(* the points of the curves, for the figures (also read by the figure program of the manuscript) *)
Export["reports/darkenergy/wz_points_wolfram.tsv", Join[{{"F", "z", "w_de"}},
   Flatten[Table[{fs[[ii]], pt[[1]], ToString[pt[[2]], InputForm]}, {ii, Length[fs]}, {pt, curvesOwn[[ii]]}], 1]], "TSV"];
ok = worst <= 1.;
Print["AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/darkenergy/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"agrees with the Rust values within the stated tolerances (1 = yes)", If[ok, 1, 0]}}], "TSV"];

(* ---- the figures ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451]; purple = RGBColor[0.8, 0.475, 0.655]; sky = RGBColor[0.337, 0.706, 0.914];
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
(* figure 1: the potential of the axial angle *)
ac = numeric[Import["reports/darkenergy/alpha_curve_rust.tsv", "TSV"]];               (* alpha, exact(0.05), formula(0.05), exact(0.005), formula(0.005) *)
top = ac[[1, 3]];
fig1 = Show[
   Plot[Cos[x]^2, {x, 0, Pi}, PlotStyle -> Directive[blue, AbsoluteThickness[2]], Frame -> True, PlotRange -> {{0, Pi}, {-0.05, 1.08}},
    FrameTicks -> {{Automatic, None}, {{{0, "0"}, {Pi/4, "\[Pi]/4"}, {Pi/2, "\[Pi]/2"}, {3 Pi/4, "3\[Pi]/4"}, {Pi, "\[Pi]"}}, None}},
    FrameLabel -> {lab[Row[{"angle ", Subscript["\[Alpha]", "A"], " between the scalar and the pseudoscalar order parameter"}]],
      lab[Row[{"potential of the angle / (8 ", Subscript[it["f"], "A"]^2, " ", Subscript[it["m"], "ds"]^2, ")"}]]},
    PlotLegends -> Placed[LineLegend[{lab[Row[{"leading formula  ", Superscript["cos", "2"], Subscript["\[Alpha]", "A"]}]]}], {0.5, 0.88}], LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}],
   ListPlot[Transpose[{ac[[All, 1]], ac[[All, 2]]/top}], PlotStyle -> Directive[Black, PointSize[0.014]]],
   Graphics[{Black, Text[lab[Row[{"dots: exact one-loop potential, ", Subscript[it["m"], "ds"], " = 0.05 ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"]}]], {Pi/2, 0.76}]}]];
Export["figures/fig_axial_potential.pdf", fig1]; Export["figures/fig_axial_potential.png", fig1, ImageResolution -> 200];
(* figure 2: the equation of state of the axial mode against redshift *)
wz = numeric[Import["reports/darkenergy/wz_curves_rust.tsv", "TSV"]];                 (* F, z, w, theta *)
styles = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed],
   Directive[purple, AbsoluteThickness[2], Dotted], Directive[Black, AbsoluteThickness[1.3]]};
fig2 = Show[
   ListLinePlot[Table[SortBy[Select[wz, Abs[#[[1]] - ff] < 10^-9 &][[All, {2, 3}]], First], {ff, fs}], PlotStyle -> styles, Frame -> True,
    PlotRange -> {{0, 3}, {-1.01, -0.8}},
    FrameLabel -> {lab[Row[{"redshift ", it["z"]}]], lab[Row[{"equation of state of the axial mode  ", Subscript[it["w"], "de"]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{Subscript[it["f"], "A"], " = ", fsLabel[[ii]], " ", Subscript[OverBar[it["M"]], "Pl"], "  (", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], " = ", ToString[NumberForm[fs[[ii]] kmaxPerF, {3, 2}]], " ", Subscript[it["M"], "Pl"], ")"}]], {ii, Length[fs]}]], {0.68, 0.7}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}],
   ListPlot[Flatten[curvesOwn, 1], PlotStyle -> Directive[Black, PointSize[0.014]]]];
Export["figures/fig_dark_energy_w.pdf", fig2]; Export["figures/fig_dark_energy_w.png", fig2, ImageResolution -> 200];
(* figure 3: the plane of the two fitted parameters; observational values from the abstract of DES Collaboration, arXiv:2605.27221 (2026) *)
tracks = Table[SortBy[Select[table, Abs[#[[1]] - ff] < 10^-9 &][[All, {6, 7}]], First], {ff, fs}];
obs = {{-0.84, -0.53, 0.07, 0.06, 0.28, 0.33}, {-0.82, -0.63, 0.05, 0.05, 0.18, 0.21}};   (* w0, wa, minus and plus errors of w0, minus and plus errors of wa *)
cross[{w0_, wa_, m0_, p0_, ma_, pa_}, style_] := {style, Line[{{w0 - m0, wa}, {w0 + p0, wa}}], Line[{{w0, wa - ma}, {w0, wa + pa}}], PointSize[0.016], Point[{w0, wa}]};
fig3 = Show[
   ListLinePlot[tracks, PlotStyle -> styles, PlotMarkers -> {Automatic, 7}, Frame -> True, PlotRange -> {{-1.02, -0.56}, {-0.95, 0.08}},
    FrameLabel -> {lab[Row[{"fitted  ", Subscript[it["w"], "0"]}]], lab[Row[{"fitted  ", Subscript[it["w"], it["a"]]}]]},
    PlotLegends -> Placed[LineLegend[Table[lab[Row[{Subscript[it["f"], "A"], " = ", fsLabel[[ii]], " ", Subscript[OverBar[it["M"]], "Pl"]}]], {ii, Length[fs]}]], {0.825, 0.77}],
    LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}],
   Graphics[{cross[obs[[1]], Directive[GrayLevel[0.45], AbsoluteThickness[1.5]]], cross[obs[[2]], Directive[Black, AbsoluteThickness[1.5]]],
     Black, Text[lab["DES + DESI"], {-0.925, -0.50}], Text[lab["DES + DESI + CMB"], {-0.742, -0.69}],
     PointSize[0.02], Point[{-1, 0}], Text[lab["cosmological constant"], {-0.925, 0.035}]}]];
Export["figures/fig_w0_wa.pdf", fig3]; Export["figures/fig_w0_wa.png", fig3, ImageResolution -> 200];
(* figure 4: how close to the top of its potential the angle must start, against the cutoff *)
targets = {-0.95, -0.9, -0.82, -0.7};
startTracks = Table[SortBy[Map[{#[[1]] kmaxPerF, #[[3]]} &, Select[table, Abs[#[[2]] - ww] < 10^-9 &]], First], {ww, targets}];
styles4 = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed],
   Directive[Black, AbsoluteThickness[1.3]]};
fig4 = ListLogLogPlot[startTracks, Joined -> True, PlotStyle -> styles4, PlotMarkers -> {Automatic, 7}, Frame -> True,
   PlotRange -> {{0.2, 8}, {10^-8, 5}},
   FrameLabel -> {lab[Row[{"cutoff  ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], " / ", Subscript[it["M"], "Pl"]}]],
     lab[Row[{"starting displacement  ", Subscript["\[Delta]", "A"], "  from the top (radian)"}]]},
   PlotLegends -> Placed[LineLegend[Table[lab[Row[{"present ", Subscript[it["w"], "de"], " = ", ToString[NumberForm[targets[[ii]], {3, 2}]]}]], {ii, 4}]], {0.72, 0.3}],
   GridLines -> {{1.}, None}, GridLinesStyle -> Directive[GrayLevel[0.6], Dashed],
   LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}];
Export["figures/fig_axial_start.pdf", fig4]; Export["figures/fig_axial_start.png", fig4, ImageResolution -> 200];
Print["written figures/fig_axial_potential, fig_dark_energy_w, fig_w0_wa, fig_axial_start (.pdf and .png)"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN darkenergy_wolfram -->
Execution record of the program `darkenergy_wolfram`:

```
program         darkenergy_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/darkenergy.wls
started (UTC)   2026-12-05T12:17:54Z
run time        5 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    17
output sha256   98ff510d69dd3c8634c1cfcc2e5bc19cde0fc1224149479c2398d1a6929dbab0
```

Complete output of this execution (standard output and error output):

~~~~
I. m_ds = 0: upsilon_star                                     0.42834528063961813      relative difference from the Rust program: 1.7205703084499646*^-8
I. decay constant f_A                                         0.03441137182683022      relative difference from the Rust program: 5.152069437741602*^-9
I. m_ds = 0.005: barrier V(alpha=0) - V(alpha=pi/2)           2.368032103812652*^-7    relative difference from the Rust program: 9.015121982258734*^-12
II. F = 0.05: w_0                                             -0.8200000223962983      relative difference from the Rust program: 2.731255888122064*^-8
II. F = 0.05: h^2 today                                       0.9999999998463128       relative difference from the Rust program: 1.5368717409813826*^-10
II. F = 0.1: w_0                                              -0.8200000648273034      relative difference from the Rust program: 7.905768706351068*^-8
II. F = 0.1: h^2 today                                        1.0000000119201307       relative difference from the Rust program: 1.1920130660314499*^-8
II. F = 0.1725: w_0                                           -0.8200000051966275      relative difference from the Rust program: 6.337350644258777*^-9
II. F = 0.1725: h^2 today                                     1.000000005073527        relative difference from the Rust program: 5.0735269319091*^-9
II. F = 0.34: w_0                                             -0.8200000012646842      relative difference from the Rust program: 1.5422978449919356*^-9
II. F = 0.34: h^2 today                                       0.9999999982441071       relative difference from the Rust program: 1.7558928755434522*^-9
II. F = 1.: w_0                                               -0.8199999988466181      relative difference from the Rust program: 1.4065633102688935*^-9
II. F = 1.: h^2 today                                         0.999999995965535        relative difference from the Rust program: 4.034464984314923*^-9
AGREES WITH THE RUST PROGRAM: True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_axial_potential, fig_dark_energy_w, fig_w0_wa, fig_axial_start (.pdf and .png)
~~~~
<!-- GQ:END -->

### A.6 The equation of state of the superfluid: the Rust program `eos`

<!-- GQ:FILE code/rust/eos/Cargo.toml -->
File `code/rust/eos/Cargo.toml`:

```
lines    11
bytes    311
sha256   3ed21f43233270159cbc87e9be8ac5873d5269409f3c87657d196da1194b5acf
```

~~~~
[package]
name = "eos"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, items [3],[6]: equation of state of the superfluid of dark spinor pairs (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/eos/src/main.rs -->
File `code/rust/eos/src/main.rs`:

```
lines    120
bytes    5590
sha256   1c7ac3cea3b533ba89767112cefdbce2b26917b07df5a472c28ba942b3dbe157
```

~~~~
//! eos -- PROJECT gq, items [3] and [6] (first analysis): the equation of state
//! of the superfluid of pairs of dark spinors, as a source of gravity.
//!
//! MODEL (as in the program "superfluid"; units k_max = 1).  Two members (+),(-)
//! of mass m_star, two spin states each (4 fermion modes per momentum), chemical
//! potential mu_N, eps(k) = sqrt(k^2 + m_star^2), xi_-+ = eps -+ mu_N,
//! E_-+ = sqrt(xi_-+^2 + Delta^2), reduced pairing coupling G_pair,
//! I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk.
//!   gap equation      1/G_pair = I[1/E_- + 1/E_+]                (gives Delta_0(mu_N))
//!   pressure          P_E(mu_N) = P_free(mu_N) - V_HS(Delta_0),
//!                     P_free = 4 I[theta(k_F - k)(mu_N - eps)]   (free Fermi gas),
//!                     V_HS = Delta^2/G_pair - 2 I[(E_- - |xi_-|) + (E_+ - xi_+)];
//!   density           n_N = 2 I[(1 - xi_-/E_-) - (1 - xi_+/E_+)]   (= dP_E/dmu_N, checked)
//!   energy density    rho_E = mu_N n_N - P_E
//!   equation of state w_E = P_E / rho_E
//!   speed of the phase mode  c_s^2 = dP_E/drho_E = n_N/(mu_N dn_N/dmu_N)
//! The pressure is measured from the state with mu_N = 0 and Delta = 0: the
//! energy of the filled Dirac sea (the vacuum energy) is NOT included here; it
//! is discussed in the document.
//! CHECKS: (1) n_N from its formula against the numerical derivative dP_E/dmu_N;
//! (2) c_s^2 from n/(mu dn/dmu) against the numerical derivative dP_E/drho_E.
//! BUILD AND RUN (from code/rust/eos): cargo run --release
//! It also prints the condensation energy V_HS(Delta_0) at the benchmark mu_N = 0.6.
//! OUTPUT: reports/eos/eos_rust.tsv (mu_N, k_F, Delta_0, n_N, P_E, rho_E, w_E, cs2)

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865;
const G_PAIR: f64 = 12.0;
const NS: usize = 4000;

fn int3<F: Fn(f64) -> f64>(f: F, ksplit: f64) -> f64 {
    let seg = |a: f64, b: f64| -> f64 {
        if b <= a {
            return 0.0;
        }
        let h = (b - a) / NS as f64;
        let g = |k: f64| k * k * f(k);
        let mut s = g(a) + g(b);
        for i in 1..NS {
            s += g(a + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    let ks = ksplit.clamp(0.0, 1.0);
    (seg(0.0, ks) + seg(ks, 1.0)) / (2.0 * PI * PI)
}
fn eps(k: f64) -> f64 {
    (k * k + M_STAR * M_STAR).sqrt()
}
fn kf(mu: f64) -> f64 {
    if mu > M_STAR { (mu * mu - M_STAR * M_STAR).sqrt() } else { 0.0 }
}
fn e(x: f64, d: f64) -> f64 {
    (x * x + d * d).sqrt()
}
fn gap_rhs(d: f64, mu: f64) -> f64 {
    int3(|k| 1.0 / e(eps(k) - mu, d) + 1.0 / e(eps(k) + mu, d), kf(mu))
}
fn gap(mu: f64) -> f64 {
    let (mut lo, mut hi) = (1e-12, 2.0);
    if gap_rhs(lo, mu) < 1.0 / G_PAIR {
        return 0.0;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid, mu) > 1.0 / G_PAIR { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}
fn v_hs(d: f64, mu: f64) -> f64 {
    d * d / G_PAIR - 2.0 * int3(|k| (e(eps(k) - mu, d) - (eps(k) - mu).abs()) + (e(eps(k) + mu, d) - (eps(k) + mu)), kf(mu))
}
fn p_free(mu: f64) -> f64 {
    4.0 * int3(|k| if eps(k) < mu { mu - eps(k) } else { 0.0 }, kf(mu))
}
fn pressure(mu: f64) -> f64 {
    p_free(mu) - v_hs(gap(mu), mu)
}
fn density(mu: f64) -> f64 {
    let d = gap(mu);
    2.0 * int3(|k| (1.0 - (eps(k) - mu) / e(eps(k) - mu, d)) - (1.0 - (eps(k) + mu) / e(eps(k) + mu, d)), kf(mu))
}

fn main() {
    let mut out = String::from("mu_N\tk_F\tDelta_0\tn_N\tP_E\trho_E\tw_E\tcs2\n");
    let h = 1e-4;
    let mut worst_n = 0.0_f64;
    let mut worst_cs = 0.0_f64;
    println!("{:>7} {:>8} {:>10} {:>11} {:>11} {:>11} {:>8} {:>8}", "mu_N", "k_F", "Delta_0", "n_N", "P_E", "rho_E", "w_E", "cs2");
    for mu in [0.44, 0.46, 0.50, 0.55, 0.60, 0.70, 0.80] {
        let (d, n, p) = (gap(mu), density(mu), pressure(mu));
        let rho = mu * n - p;
        let dn = (density(mu + h) - density(mu - h)) / (2.0 * h);
        let cs2 = n / (mu * dn);
        // checks
        let n_num = (pressure(mu + h) - pressure(mu - h)) / (2.0 * h);
        let rho_p = (mu + h) * density(mu + h) - pressure(mu + h);
        let rho_m = (mu - h) * density(mu - h) - pressure(mu - h);
        let cs2_num = (pressure(mu + h) - pressure(mu - h)) / (rho_p - rho_m);
        worst_n = worst_n.max((n_num - n).abs() / n);
        worst_cs = worst_cs.max((cs2_num - cs2).abs() / cs2);
        println!("{:7.3} {:8.4} {:10.6} {:11.4e} {:11.4e} {:11.4e} {:8.4} {:8.4}", mu, kf(mu), d, n, p, rho, p / rho, cs2);
        let _ = writeln!(out, "{}\t{:.6}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.6}\t{:.6}", mu, kf(mu), d, n, p, rho, p / rho, cs2);
    }
    // the two vacuum-like energies that the document quotes, at the benchmark mu_N = 0.6
    println!("condensation energy V_HS(Delta_0) at mu_N = 0.6: {:.7e}", v_hs(gap(0.6), 0.6));
    println!("density of the unpaired gas at mu_N = 0.6: {:.7e}", 2.0 * kf(0.6).powi(3) / (3.0 * PI * PI));
    println!("check: largest relative difference between n_N and dP_E/dmu_N: {:.2e}", worst_n);
    println!("check: largest relative difference between the two forms of c_s^2: {:.2e}", worst_cs);
    let ok = worst_n < 1e-4 && worst_cs < 1e-3;
    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(out, "# check n = dP/dmu, largest relative difference\t{:.3e}", worst_n);
    let _ = writeln!(out, "# check cs2 two ways, largest relative difference\t{:.3e}", worst_cs);
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/eos/eos_rust.tsv"), out).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN eos_rust -->
Execution record of the program `eos_rust`:

```
program         eos_rust
language        Rust
command         cd code/rust/eos && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T12:16:51Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    13
output sha256   a77f65e20d60dadfc5fa578d858c1b44ceb121d957278231ac5e60271eca9a75
```

Complete output of this execution (standard output and error output):

~~~~
   mu_N      k_F    Delta_0         n_N         P_E       rho_E      w_E      cs2
  0.440   0.1006   0.000679   6.9283e-5   3.1979e-7   3.0165e-5   0.0106   0.0172
  0.460   0.1677   0.006763   3.4444e-4   4.1499e-6   1.5429e-4   0.0269   0.0407
  0.500   0.2579   0.029367   1.4632e-3   3.7770e-5   6.9384e-4   0.0544   0.0784
  0.550   0.3450   0.062793   3.8366e-3   1.6624e-4   1.9439e-3   0.0855   0.1232
  0.600   0.4201   0.094371   7.0384e-3   4.3519e-4   3.7878e-3   0.1149   0.1659
  0.700   0.5536   0.144610   1.5114e-2   1.5275e-3   9.0526e-3   0.1687   0.2419
  0.800   0.6757   0.175971   2.4675e-2   3.5070e-3   1.6233e-2   0.2160   0.3048
condensation energy V_HS(Delta_0) at mu_N = 0.6: -1.1537061e-4
density of the unpaired gas at mu_N = 0.6: 5.0095767e-3
check: largest relative difference between n_N and dP_E/dmu_N: 1.12e-5
check: largest relative difference between the two forms of c_s^2: 1.08e-5
ALL CHECKS PASS: true
~~~~
<!-- GQ:END -->

### A.7 The dark balls: the Rust program `gravity`

This program also computes the expansion of a universe filled with the superfluid, which this document does not use;
its output is printed complete.

<!-- GQ:FILE code/rust/gravity/Cargo.toml -->
File `code/rust/gravity/Cargo.toml`:

```
lines    11
bytes    339
sha256   f0c1e5f5293506538f525fe50fb33b78f28753deb5defa87af32aaedcdd44b1b
```

~~~~
[package]
name = "gravity"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, item [7](v): the superfluid of dark spinor pairs in the flat FLRW universe and in a static star (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/gravity/src/main.rs -->
File `code/rust/gravity/src/main.rs`:

```
lines    606
bytes    31025
sha256   e5a735cfc42d710ba19ea7cc9d06cf2815aa0c592dbe3ecc79589d605cecb497
```

~~~~
//! gravity -- PROJECT gq, item [7](v): the superfluid of pairs of dark spinors as
//! a source of gravity, (A) in the spatially flat Friedmann-Lemaitre-Robertson-
//! Walker (FLRW) universe and (B) in a static, spherically symmetric ball in
//! hydrostatic equilibrium (the static example).
//!
//! THE MATTER (units: c = hbar = 1, momentum cutoff k_max = 1).
//! The dark spinor has two members (+), (-) of mass m_star and two spin states each
//! (4 fermion modes per momentum).  At zero temperature and chemical potential mu
//! (written mu_N in the documents) pairs condense with the gap Delta_0(mu):
//!   eps(k) = sqrt(k^2 + m_star^2),  xi-+ = eps -+ mu,  E-+ = sqrt(xi-+^2 + Delta^2),
//!   I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk,
//!   gap equation   1/G_pair = I[1/E- + 1/E+],
//!   pressure       P(mu) = 4 I[theta(k_F - k)(mu - eps)] - V_HS(Delta_0),
//!                  V_HS = Delta^2/G_pair - 2 I[(E- - |xi-|) + (E+ - xi+)],
//!   density        n(mu) = 2 I[(1 - xi-/E-) - (1 - xi+/E+)]  (= dP/dmu),
//!   energy density rho = mu n - P,  w = P/rho,  c_s^2 = n/(mu dn/dmu).
//! "Unpaired" means the same formulas with Delta = 0 (a free Fermi gas); it is
//! computed for comparison, to show what the pairing changes.
//! QUADRATURE.  For a small gap the integrands change within the narrow range
//! |k - k_F| ~ Delta/v_F around the Fermi momentum k_F (v_F = k_F/mu is the Fermi
//! velocity).  The integrals are therefore taken with Simpson's rule in the
//! variable tau defined by  k = k_F -+ width sinh(tau)  on the two sides of k_F,
//! with width = Delta/v_F: equal steps of tau are fine steps of k near k_F and
//! coarse steps far from it, and the integrand is smooth in tau however small
//! the gap is.  (With equal steps in k the density of a dilute, weakly paired gas
//! is wrong in the sixth digit; this was found by comparing this program with
//! the Python program, which used a different rule.)  In the same integrals
//! xi- = eps(k) - mu is a difference of two nearly equal numbers close to k_F;
//! it is computed without loss of digits from the identity
//!   eps(k) - mu = (k - k_F)(k + k_F)/(eps(k) + mu)      (because mu^2 = k_F^2 + m_star^2),
//! with k - k_F taken directly from the integration variable.
//! The equation of state is tabulated once on a uniform grid of the variable
//! u = sqrt(mu - m_star), in which P ~ u^5 and n ~ u^3 are smooth at zero density,
//! and interpolated by the cubic polynomial through the four nearest grid points.
//!
//! (A) THE FLRW UNIVERSE.  Einstein's equations give H^2 = (kappa/3) rho (H the
//! Hubble rate, kappa = 8 pi G_Newton), and the number of dark spinors in a
//! comoving volume is conserved: n a^3 = constant (a the scale factor).  So
//!   a(mu) = (n(mu_ref)/n(mu))^(1/3),     t(mu) = Int d(ln a)/H,
//! with a = 1 and t = 0 at the benchmark mu_ref = 0.6.  Time is given in the unit
//! 1/(sqrt(kappa) k_max^2).  No differential equation has to be solved: the time is
//! a quadrature (Simpson's rule on the grid of u).
//!
//! (B) THE STATIC BALL.  In the metric ds^2 = e^(2 Phi) dt^2 - dr^2/(1 - 2 G m(r)/r)
//! - r^2 dOmega^2, Einstein's equations with a perfect fluid are
//!   dm/dr = 4 pi r^2 rho,   dPhi/dr = G (m + 4 pi r^3 P)/(r (r - 2 G m)),
//! and at zero temperature mu e^Phi is constant in the ball, so that
//!   dmu/dr = - mu G (m + 4 pi r^3 P)/(r (r - 2 G m)).
//! Units: r in 1/(sqrt(G) k_max^2), m in 1/(G^(3/2) k_max^2); then G drops out.
//! mu falls from its central value mu_c to m_star at the surface, where n = 0.
//! NUMERICAL METHOD.  mu is used as the independent variable, through
//!   mu(s) = m_star + (mu_c - m_star) (1 - s^2)^2,   0 <= s <= 1,
//! and the unknowns are x = r^2 and y = m/r^3, which are smooth functions of s
//! from the centre (s = 0) to the surface (s = 1):
//!   dx/dmu = -2 (1 - 2 x y)/(mu (y + 4 pi P)),
//!   dy/dmu = -(4 pi rho - 3 y)(1 - 2 x y)/(mu x (y + 4 pi P)),
//!   at the centre x = 0, y = (4 pi/3) rho_c, dy/dmu = (4 pi/5) mu_c dn/dmu.
//! The equations are integrated with the second-order backward differentiation
//! formula (BDF2; the first step with the trapezoidal rule), each implicit step
//! solved by Newton's method.  BDF is the family of methods of the SUNDIALS
//! solvers; no Runge-Kutta method is used.  Every ball is computed with N, 2N and
//! 4N steps; the error of BDF2 is proportional to 1/N^2, so (4 v(2N) - v(N))/3 is
//! the extrapolated value, and the difference between the two extrapolations
//! (from N, 2N and from 2N, 4N) is printed as the estimate of the error.
//!
//! CHECKS MADE BY THE PROGRAM
//!  1. unpaired gas, dilute limit: M R^3 tends to the constant of the Lane-Emden
//!     solution of index 3/2 (the classical result for a cold, non-relativistic
//!     Fermi gas held together by its own gravity);
//!  2. unpaired gas: the maximum mass, compared with the value 0.384/(sqrt 2 m_star^2)
//!     that follows from the classical result of Oppenheimer and Volkoff for two
//!     spin states (0.384 in units 1/(G^(3/2) m^2)), rescaled to four states;
//!  3. the extrapolation errors are below 1e-6;
//!  4. FLRW: d(ln rho)/d(ln a) = -3 (1 + w) (conservation of energy), from the table.
//! BUILD AND RUN (from code/rust/gravity): cargo run --release
//! OUTPUT (folder reports/gravity): eos_table_rust.tsv, flrw_superfluid_rust.tsv,
//! tov_sequence_rust.tsv, tov_profile_rust.tsv, results_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865; // mass of the two members after the first breaking
const G_PAIR: f64 = 12.0; // pairing coupling (benchmark)
const NS: usize = 4000; // Simpson intervals on each side of the Fermi momentum (even)
const MU_MAX: f64 = 0.9; // largest chemical potential of the table (k_F = 0.79 < k_max)
const NT: usize = 600; // intervals of the table in u = sqrt(mu - m_star)
const MU_REF: f64 = 0.6; // benchmark: a = 1 and t = 0 here

// ----------------------------------------------------------------------------
// the microscopic formulas (the same as in the programs "superfluid" and "eos")
// ----------------------------------------------------------------------------
/// (1/(2 pi^2)) Int_0^1 k^2 f(k) dk, split at ksplit (the Fermi momentum), by Simpson's rule in the variable tau
/// with k = ksplit -+ width sinh(tau) on the two sides (see QUADRATURE above); width = infinity gives equal steps in k.
/// The integrand f receives k and dk = k - ksplit (the distance from the Fermi momentum, known without rounding).
fn int3w<F: Fn(f64, f64) -> f64>(f: F, ksplit: f64, width: f64) -> f64 {
    let ks = ksplit.clamp(0.0, 1.0);
    let seg = |len: f64, sign: f64| -> f64 {
        // Integral over k from ks to ks + sign*len
        if len <= 0.0 {
            return 0.0;
        }
        let g = |dk: f64| (ks + dk) * (ks + dk) * f(ks + dk, dk);
        if !width.is_finite() || len / width < 1e-3 {
            let h = len / NS as f64; // equal steps in k
            let mut s = g(0.0) + g(sign * len);
            for i in 1..NS {
                s += g(sign * i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
            }
            return s * h / 3.0;
        }
        let tmax = (len / width).asinh();
        let h = tmax / NS as f64;
        let gt = |tau: f64| g(sign * width * tau.sinh()) * width * tau.cosh();
        let mut s = gt(0.0) + g(sign * len) * width * tmax.cosh();
        for i in 1..NS {
            s += gt(i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    (seg(ks, -1.0) + seg(1.0 - ks, 1.0)) / (2.0 * PI * PI)
}
/// xi- = eps(k) - mu without loss of digits near the Fermi momentum: (k - k_F)(k + k_F)/(eps(k) + mu)
fn xi_minus(k: f64, dk: f64, mu: f64) -> f64 {
    let k_f = kf(mu);
    if k_f > 0.0 { dk * (k + k_f) / (eps(k) + mu) } else { eps(k) - mu }
}
/// the width Delta/v_F of the region around the Fermi momentum in which the paired integrands vary
fn width(d: f64, mu: f64) -> f64 {
    let k = kf(mu);
    if d > 0.0 && k > 0.0 { d * mu / k } else { f64::INFINITY }
}
fn eps(k: f64) -> f64 {
    (k * k + M_STAR * M_STAR).sqrt()
}
fn kf(mu: f64) -> f64 {
    if mu > M_STAR { (mu * mu - M_STAR * M_STAR).sqrt() } else { 0.0 }
}
fn e(x: f64, d: f64) -> f64 {
    (x * x + d * d).sqrt()
}
fn gap_rhs(d: f64, mu: f64) -> f64 {
    int3w(|k, dk| 1.0 / e(xi_minus(k, dk, mu), d) + 1.0 / e(eps(k) + mu, d), kf(mu), width(d, mu))
}
/// the gap Delta_0(mu): the root of the gap equation, by bisection (0 if the quadrature finds none)
fn gap(mu: f64) -> f64 {
    // below 1e-14 the gap changes nothing in the fourteen digits that are kept
    let (mut lo, mut hi) = (1e-14, 2.0);
    if gap_rhs(lo, mu) < 1.0 / G_PAIR {
        return 0.0;
    }
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid, mu) > 1.0 / G_PAIR { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}
fn v_hs(d: f64, mu: f64) -> f64 {
    d * d / G_PAIR
        - 2.0
            * int3w(
                |k, dk| {
                    let xm = xi_minus(k, dk, mu);
                    (e(xm, d) - xm.abs()) + (e(eps(k) + mu, d) - (eps(k) + mu))
                },
                kf(mu),
                width(d, mu),
            )
}
fn p_free(mu: f64) -> f64 {
    4.0 * int3w(|k, dk| if dk < 0.0 { -xi_minus(k, dk, mu) } else { 0.0 }, kf(mu), f64::INFINITY)
}
/// (gap, pressure, density) at the chemical potential mu; paired = false sets the gap to zero
fn micro(mu: f64, paired: bool) -> (f64, f64, f64) {
    if mu <= M_STAR {
        return (0.0, 0.0, 0.0);
    }
    let d = if paired { gap(mu) } else { 0.0 };
    let p = p_free(mu) - if d > 0.0 { v_hs(d, mu) } else { 0.0 };
    let n = if d > 0.0 {
        2.0 * int3w(
            |k, dk| {
                let xm = xi_minus(k, dk, mu);
                (1.0 - xm / e(xm, d)) - (1.0 - (eps(k) + mu) / e(eps(k) + mu, d))
            },
            kf(mu),
            width(d, mu),
        )
    } else {
        2.0 * kf(mu).powi(3) / (3.0 * PI * PI) // 4 modes: 4 k_F^3/(6 pi^2)
    };
    (d, p, n)
}

// ----------------------------------------------------------------------------
// the table of the equation of state in u = sqrt(mu - m_star)
// ----------------------------------------------------------------------------
struct Table {
    du: f64,
    gap: Vec<f64>,
    p: Vec<f64>,
    n: Vec<f64>,
    dndu: Vec<f64>,
}
impl Table {
    fn new(paired: bool) -> Table {
        let umax = (MU_MAX - M_STAR).sqrt();
        let du = umax / NT as f64;
        let (mut gap, mut p, mut n) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=NT {
            let u = i as f64 * du;
            let (d, pp, nn) = micro(M_STAR + u * u, paired);
            gap.push(d);
            p.push(pp);
            n.push(nn);
        }
        // dn/du by five-point differences (fourth order); one-sided at the two ends
        let mut dndu = vec![0.0; NT + 1];
        for i in 0..=NT {
            let j = i.clamp(2, NT - 2); // centre of the five-point stencil
            let f = |k: usize| n[k];
            dndu[i] = match i as isize - j as isize {
                0 => (f(j - 2) - 8.0 * f(j - 1) + 8.0 * f(j + 1) - f(j + 2)) / (12.0 * du),
                -1 => (-3.0 * f(j - 2) - 10.0 * f(j - 1) + 18.0 * f(j) - 6.0 * f(j + 1) + f(j + 2)) / (12.0 * du),
                -2 => (-25.0 * f(j - 2) + 48.0 * f(j - 1) - 36.0 * f(j) + 16.0 * f(j + 1) - 3.0 * f(j + 2)) / (12.0 * du),
                1 => (-f(j - 2) + 6.0 * f(j - 1) - 18.0 * f(j) + 10.0 * f(j + 1) + 3.0 * f(j + 2)) / (12.0 * du),
                _ => (3.0 * f(j - 2) - 16.0 * f(j - 1) + 36.0 * f(j) - 48.0 * f(j + 1) + 25.0 * f(j + 2)) / (12.0 * du),
            };
        }
        Table { du, gap, p, n, dndu }
    }
    /// cubic interpolation through the four nearest grid points
    fn cubic(&self, v: &[f64], u: f64) -> f64 {
        let x = (u / self.du).clamp(0.0, NT as f64);
        let i = (x.floor() as usize).clamp(1, NT - 2);
        let t = x - i as f64; // position relative to grid point i; the four points are i-1, i, i+1, i+2
        let (a, b, c, d) = (v[i - 1], v[i], v[i + 1], v[i + 2]);
        -a * t * (t - 1.0) * (t - 2.0) / 6.0 + b * (t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0 - c * (t + 1.0) * t * (t - 2.0) / 2.0
            + d * (t + 1.0) * t * (t - 1.0) / 6.0
    }
    /// (P, n, dn/dmu, gap) at mu
    fn at(&self, mu: f64) -> (f64, f64, f64, f64) {
        let u = (mu - M_STAR).max(0.0).sqrt();
        let dndmu = if u > 1e-9 { self.cubic(&self.dndu, u) / (2.0 * u) } else { 0.0 };
        (self.cubic(&self.p, u), self.cubic(&self.n, u), dndmu, self.cubic(&self.gap, u))
    }
}

// ----------------------------------------------------------------------------
// (B) the static ball: BDF2 in the variable s
// ----------------------------------------------------------------------------
/// derivative of (x, y) = (r^2, m/r^3) with respect to s
fn rhs(tab: &Table, mu_c: f64, s: f64, x: f64, y: f64) -> (f64, f64) {
    let q = 1.0 - s * s;
    let mu = M_STAR + (mu_c - M_STAR) * q * q;
    let dmuds = -4.0 * (mu_c - M_STAR) * s * q;
    if dmuds == 0.0 {
        return (0.0, 0.0); // at the centre and at the surface the finite derivatives are multiplied by 0
    }
    let (p, n, dndmu, _) = tab.at(mu);
    let rho = mu * n - p;
    let den = mu * (y + 4.0 * PI * p);
    let dxdmu = -2.0 * (1.0 - 2.0 * x * y) / den;
    let dydmu = if x > 1e-14 { -(4.0 * PI * rho - 3.0 * y) * (1.0 - 2.0 * x * y) / (den * x) } else { 0.8 * PI * mu * dndmu };
    (dxdmu * dmuds, dydmu * dmuds)
}
/// one implicit step: solve z = base + beta_h * F(s_new, z) for z = (x, y) by Newton's method
fn implicit_step(tab: &Table, mu_c: f64, s_new: f64, base: (f64, f64), beta_h: f64, guess: (f64, f64)) -> (f64, f64) {
    let (mut x, mut y) = guess;
    for _ in 0..60 {
        let res = |x: f64, y: f64| {
            let (fx, fy) = rhs(tab, mu_c, s_new, x, y);
            (x - base.0 - beta_h * fx, y - base.1 - beta_h * fy)
        };
        let (r0, r1) = res(x, y);
        let (hx, hy) = (1e-7 * (x.abs() + 1e-6), 1e-7 * (y.abs() + 1e-6));
        let (ax, ay) = res(x + hx, y);
        let (bx, by) = res(x, y + hy);
        let (j00, j10, j01, j11) = ((ax - r0) / hx, (ay - r1) / hx, (bx - r0) / hy, (by - r1) / hy);
        let det = j00 * j11 - j01 * j10;
        let (dx, dy) = ((r0 * j11 - r1 * j01) / det, (j00 * r1 - j10 * r0) / det);
        x -= dx;
        y -= dy;
        if dx.abs() <= 1e-15 * (x.abs() + 1e-12) && dy.abs() <= 1e-15 * (y.abs() + 1e-12) {
            break;
        }
    }
    (x, y)
}
/// integrate one ball with nsteps steps; returns (radius R, mass M) and, if wanted, the profile (s, r, m, mu)
fn ball(tab: &Table, mu_c: f64, nsteps: usize, profile: Option<&mut Vec<(f64, f64, f64, f64)>>) -> (f64, f64) {
    let h = 1.0 / nsteps as f64;
    let (pc, nc, dndmu_c, _) = tab.at(mu_c);
    let rho_c = mu_c * nc - pc;
    let mut prev = (0.0, 4.0 * PI * rho_c / 3.0); // centre
    let mut prof = profile;
    if let Some(v) = prof.as_deref_mut() {
        v.push((0.0, 0.0, 0.0, mu_c));
    }
    // first step: trapezoidal rule, F(0) = 0; first guess from the series at the centre
    let mu1 = M_STAR + (mu_c - M_STAR) * (1.0 - h * h).powi(2);
    let guess = (
        -2.0 / (mu_c * (prev.1 + 4.0 * PI * pc)) * (mu1 - mu_c),
        prev.1 + 0.8 * PI * mu_c * dndmu_c * (mu1 - mu_c),
    );
    let mut cur = implicit_step(tab, mu_c, h, prev, 0.5 * h, guess);
    let push = |i: usize, z: (f64, f64), prof: &mut Option<&mut Vec<(f64, f64, f64, f64)>>| {
        if let Some(v) = prof.as_deref_mut() {
            let s = i as f64 * h;
            let r = z.0.sqrt();
            v.push((s, r, z.1 * r * r * r, M_STAR + (mu_c - M_STAR) * (1.0 - s * s).powi(2)));
        }
    };
    push(1, cur, &mut prof);
    for i in 2..=nsteps {
        // BDF2: z_new = (4 z_cur - z_prev)/3 + (2h/3) F(s_new, z_new)
        let base = ((4.0 * cur.0 - prev.0) / 3.0, (4.0 * cur.1 - prev.1) / 3.0);
        let guess = (2.0 * cur.0 - prev.0, 2.0 * cur.1 - prev.1);
        let new = implicit_step(tab, mu_c, i as f64 * h, base, 2.0 * h / 3.0, guess);
        prev = cur;
        cur = new;
        push(i, cur, &mut prof);
    }
    let r = cur.0.sqrt();
    (r, cur.1 * r * r * r)
}
/// radius and mass with Richardson extrapolation; returns (R, M, error estimate of R, of M)
fn ball_extrapolated(tab: &Table, mu_c: f64, n0: usize) -> (f64, f64, f64, f64) {
    let (r1, m1) = ball(tab, mu_c, n0, None);
    let (r2, m2) = ball(tab, mu_c, 2 * n0, None);
    let (r4, m4) = ball(tab, mu_c, 4 * n0, None);
    let (ra, ma) = ((4.0 * r2 - r1) / 3.0, (4.0 * m2 - m1) / 3.0);
    let (rb, mb) = ((4.0 * r4 - r2) / 3.0, (4.0 * m4 - m2) / 3.0);
    (rb, mb, (rb - ra).abs(), (mb - ma).abs())
}
/// the central chemical potential with the largest mass, by golden-section search in [lo, hi]
fn max_mass(tab: &Table, mut lo: f64, mut hi: f64) -> (f64, f64, f64) {
    let gr = (5.0_f64.sqrt() - 1.0) / 2.0;
    let f = |mu: f64| ball_extrapolated(tab, mu, 500).1;
    let (mut c, mut d) = (hi - gr * (hi - lo), lo + gr * (hi - lo));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..40 {
        if fc > fd {
            hi = d;
            d = c;
            fd = fc;
            c = hi - gr * (hi - lo);
            fc = f(c);
        } else {
            lo = c;
            c = d;
            fc = fd;
            d = lo + gr * (hi - lo);
            fd = f(d);
        }
    }
    let mu = 0.5 * (lo + hi);
    let (r, m, _, _) = ball_extrapolated(tab, mu, 1000);
    (mu, r, m)
}

/// The Lane-Emden equation of index 3/2, theta'' + (2/xi) theta' + theta^(3/2) = 0, theta(0) = 1, theta'(0) = 0:
/// the structure of a ball of gas with P proportional to rho^(5/3) in Newtonian gravity.  Returns its first
/// zero xi_1 and the number xi_1^2 |theta'(xi_1)|.  Written as a system for theta and phi = -xi^2 theta':
/// theta' = -phi/xi^2, phi' = xi^2 theta^(3/2); started with the series theta = 1 - xi^2/6 + xi^4/80,
/// phi = xi^3/3 - xi^5/20; integrated with the trapezoidal rule (implicit, solved by iteration) with n and 2n
/// steps and extrapolated (error proportional to 1/n^2).
fn lane_emden_three_halves() -> (f64, f64) {
    let run = |n: usize| -> (f64, f64) {
        let x0: f64 = 0.01;
        let h = (4.0 - x0) / n as f64;
        let f = |x: f64, th: f64, ph: f64| (-ph / (x * x), x * x * th.max(0.0).powf(1.5));
        let (mut x, mut th, mut ph) = (x0, 1.0 - x0 * x0 / 6.0 + x0.powi(4) / 80.0, x0.powi(3) / 3.0 - x0.powi(5) / 20.0);
        loop {
            let (f0, g0) = f(x, th, ph);
            let (mut tn, mut pn) = (th + h * f0, ph + h * g0);
            for _ in 0..50 {
                let (f1, g1) = f(x + h, tn, pn);
                tn = th + 0.5 * h * (f0 + f1);
                pn = ph + 0.5 * h * (g0 + g1);
            }
            if tn <= 0.0 {
                // the zero lies in this step: theta is nearly linear here, theta' = -phi/xi^2
                let frac = th / (th - tn);
                return (x + frac * h, ph + frac * (pn - ph));
            }
            x += h;
            th = tn;
            ph = pn;
        }
    };
    let (a, b) = (run(20000), run(40000));
    ((4.0 * b.0 - a.0) / 3.0, (4.0 * b.1 - a.1) / 3.0)
}

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/gravity/");
    let mut ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        // small numbers (errors, differences) in exponent form, the others with ten decimals
        if v != 0.0 && v.abs() < 1e-3 {
            println!("{:<88}{:>16.4e}", name, v);
        } else {
            println!("{:<88}{:>16.10}", name, v);
        }
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };

    // ---- the two tables of the equation of state ----
    let paired = Table::new(true);
    let free = Table::new(false);
    let mut out = String::from("u\tmu_N\tDelta_0\tP_E\tn_N\tdn_N/dmu_N\trho_E\tP_E_unpaired\tn_N_unpaired\n");
    for i in (0..=NT).step_by(10) {
        let u = i as f64 * paired.du;
        let mu = M_STAR + u * u;
        let (p, n, dn, d) = paired.at(mu);
        let (pf, nf, _, _) = free.at(mu);
        let _ = writeln!(out, "{:.6}\t{:.8}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}", u, mu, d, p, n, dn, mu * n - p, pf, nf);
    }
    std::fs::write(format!("{dir}eos_table_rust.tsv"), out).expect("write");
    // the interpolation against a direct evaluation between two grid points
    {
        let mu = 0.6;
        let (d, p, n) = micro(mu, true);
        let (pt, nt, _, dt) = paired.at(mu);
        show("check: table against direct evaluation at mu = 0.6, |dP|/P", ((pt - p) / p).abs(), &mut res);
        show("check: table against direct evaluation at mu = 0.6, |dn|/n", ((nt - n) / n).abs(), &mut res);
        show("check: table against direct evaluation at mu = 0.6, |dDelta|/Delta", ((dt - d) / d).abs(), &mut res);
        ok &= ((pt - p) / p).abs() < 1e-8 && ((nt - n) / n).abs() < 1e-8;
    }

    // ---- (A) the FLRW universe ----
    let (_, n_ref, _, _) = paired.at(MU_REF);
    let du = paired.du;
    // The time between two values of mu: dt = d(ln a)/H with ln a = -(1/3) ln n and H = sqrt(rho/3) (unit
    // sqrt(kappa) k_max^2), so  t(mu_b) - t(mu_a) = Int_{u_b}^{u_a} (2u dn/dmu)/(3n) / sqrt(rho/3) du  for mu_b < mu_a,
    // by Simpson's rule with 2000 intervals in u on the interpolated table.
    let time_direct = |mu_a: f64, mu_b: f64| -> f64 {
        let (ua, ub) = ((mu_a - M_STAR).sqrt(), (mu_b - M_STAR).sqrt());
        let m = 2000;
        let h = (ua - ub) / m as f64;
        let g = |u: f64| {
            let mu = M_STAR + u * u;
            let (p, n, dndmu, _) = paired.at(mu);
            let rho = mu * n - p;
            (2.0 * u * dndmu / (3.0 * n)) / (rho / 3.0).sqrt()
        };
        let mut s = g(ub) + g(ua);
        for j in 1..m {
            s += g(ub + j as f64 * h) * if j % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    let mut out = String::from("mu_N\ta\tt\tDelta_0\trho_E\tP_E\tw_E\tcs2\tH\trho_E/(m_star n_N)\tdlnrho/dlna\t-3(1+w)\n");
    let mut worst_cons = 0.0_f64;
    let mut rows = 0;
    let mut i = NT;
    while i >= 20 {
        let u = i as f64 * du;
        let mu = M_STAR + u * u;
        let (p, n, dndmu, d) = paired.at(mu);
        let rho = mu * n - p;
        let a = (n_ref / n).powf(1.0 / 3.0);
        let w = p / rho;
        let cs2 = n / (mu * dndmu);
        // conservation of energy: d ln rho / d ln a = -3 (1 + w); here d rho = mu dn and d ln a = -dn/(3n)
        let dlnrho_dlna = -3.0 * mu * n / rho;
        worst_cons = worst_cons.max((dlnrho_dlna + 3.0 * (1.0 + w)).abs());
        if (NT - i) % 20 == 0 || (i <= 60 && i % 4 == 0) {
            // the time since the benchmark (a = 1): positive later (smaller mu), negative earlier
            let t = if mu < MU_REF { time_direct(MU_REF, mu) } else { -time_direct(mu, MU_REF) };
            let _ = writeln!(
                out,
                "{:.8}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8}\t{:.8}\t{:.8e}\t{:.8}\t{:.8}\t{:.8}",
                mu, a, t, d, rho, p, w, cs2, (rho / 3.0).sqrt(), rho / (M_STAR * n), dlnrho_dlna, -3.0 * (1.0 + w)
            );
            rows += 1;
        }
        i -= 1;
    }
    std::fs::write(format!("{dir}flrw_superfluid_rust.tsv"), out).expect("write");
    show("FLRW: rows written", rows as f64, &mut res);
    show("FLRW check: largest |dln(rho)/dln(a) + 3(1+w)|", worst_cons, &mut res);
    ok &= worst_cons < 1e-9;
    for mu in [0.9, 0.8, 0.7, 0.6, 0.5, 0.45, 0.435] {
        let (p, n, dndmu, _) = paired.at(mu);
        let rho = mu * n - p;
        show(&format!("FLRW: scale factor a at mu_N = {mu}"), (n_ref / n).powf(1.0 / 3.0), &mut res);
        show(&format!("FLRW: w_E at mu_N = {mu}"), p / rho, &mut res);
        show(&format!("FLRW: c_s^2 at mu_N = {mu}"), n / (mu * dndmu), &mut res);
        let t = if mu < MU_REF { time_direct(MU_REF, mu) } else if mu > MU_REF { -time_direct(mu, MU_REF) } else { 0.0 };
        show(&format!("FLRW: time t at mu_N = {mu} (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)"), t, &mut res);
        show(&format!("FLRW: Hubble rate H at mu_N = {mu} (unit sqrt(kappa) k_max^2)"), (rho / 3.0).sqrt(), &mut res);
        show(&format!("FLRW: gap Delta_0 at mu_N = {mu}"), paired.at(mu).3, &mut res);
    }
    show("FLRW: time from mu_N = 0.8 to 0.6 (unit 1/(sqrt(kappa) k_max^2))", time_direct(0.8, 0.6), &mut res);
    show("FLRW: time from mu_N = 0.6 to 0.5", time_direct(0.6, 0.5), &mut res);
    show("FLRW: time from mu_N = 0.5 to 0.45", time_direct(0.5, 0.45), &mut res);
    {
        // late times: for cold matter H = 2/(3t), so H t tends to 2/3 (t counted from the beginning of the expansion;
        // here the time between two late epochs is used: (t2 - t1) = (2/3)(1/H2 - 1/H1) for exact cold matter)
        let (mu1, mu2) = (0.4300, 0.4295);
        let h_of = |mu: f64| {
            let (p, n, _, _) = paired.at(mu);
            ((mu * n - p) / 3.0).sqrt()
        };
        let ratio = time_direct(mu1, mu2) / ((2.0 / 3.0) * (1.0 / h_of(mu2) - 1.0 / h_of(mu1)));
        show("FLRW: late times, (t2 - t1) / [(2/3)(1/H2 - 1/H1)] (1 for cold matter)", ratio, &mut res);
    }

    // ---- (B) the static ball ----
    // check 1: the dilute, unpaired limit against the Lane-Emden solution of index 3/2
    {
        let mu_c = M_STAR * 1.0005;
        let (r, m, er, em) = ball_extrapolated(&free, mu_c, 2000);
        // P = K rho^(5/3) with K = (1/5)(6 pi^2/g)^(2/3)/m^(8/3), g = 4;  M R^3 = 4 pi (5K/(8 pi))^3 xi1^3 (xi1^2 |theta'|)
        let k = 0.2 * (6.0 * PI * PI / 4.0_f64).powf(2.0 / 3.0) / M_STAR.powf(8.0 / 3.0);
        let (xi1, mfac) = lane_emden_three_halves();
        show("check 1: Lane-Emden index 3/2, first zero xi_1 (computed here)", xi1, &mut res);
        show("check 1: Lane-Emden index 3/2, xi_1^2 |theta'(xi_1)| (computed here)", mfac, &mut res);
        let le = 4.0 * PI * (5.0 * k / (8.0 * PI)).powi(3) * xi1.powi(3) * mfac;
        show("check 1: unpaired, mu_c = 1.0005 m_star: M R^3", m * r.powi(3), &mut res);
        show("check 1: Lane-Emden value of M R^3 (index 3/2, four modes)", le, &mut res);
        let d1 = (m * r.powi(3) / le - 1.0).abs();
        show("check 1: relative difference at mu_c = 1.0005 m_star", d1, &mut res);
        // the difference is a relativistic correction, proportional to mu_c/m_star - 1: half as dilute, half the difference
        let (r2, m2, _, _) = ball_extrapolated(&free, M_STAR * 1.00025, 2000);
        let d2 = (m2 * r2.powi(3) / le - 1.0).abs();
        show("check 1: relative difference at mu_c = 1.00025 m_star", d2, &mut res);
        show("check 1: ratio of the two differences (expected 2)", d1 / d2, &mut res);
        ok &= d1 < 5e-3 && (d1 / d2 - 2.0).abs() < 0.05 && er < 1e-6 * r && em < 1e-6 * m;
    }
    // the sequence of balls, paired and unpaired
    let mut out = String::from("mu_c\trho_c\tR\tM\t2M/R\texp(Phi_c)\tR_unpaired\tM_unpaired\terrR\terrM\n");
    let mut worst_err = 0.0_f64;
    let mut mu_c = 0.44;
    while mu_c < 0.9001 {
        let (r, m, er, em) = ball_extrapolated(&paired, mu_c, 500);
        let (rf, mf, _, _) = ball_extrapolated(&free, mu_c, 500);
        let (p, n, _, _) = paired.at(mu_c);
        worst_err = worst_err.max(er / r).max(em / m);
        let _ = writeln!(
            out,
            "{:.4}\t{:.8e}\t{:.8}\t{:.8}\t{:.8}\t{:.8}\t{:.8}\t{:.8}\t{:.2e}\t{:.2e}",
            mu_c, mu_c * n - p, r, m, 2.0 * m / r, M_STAR * (1.0 - 2.0 * m / r).sqrt() / mu_c, rf, mf, er, em
        );
        mu_c += 0.01;
    }
    std::fs::write(format!("{dir}tov_sequence_rust.tsv"), out).expect("write");
    show("check 3: largest relative extrapolation error in the sequence", worst_err, &mut res);
    ok &= worst_err < 1e-6;
    for mu_c in [0.5, 0.6, 0.7] {
        let (r, m, er, em) = ball_extrapolated(&paired, mu_c, 1000);
        show(&format!("ball, paired, mu_c = {mu_c}: radius R (unit 1/(sqrt(G) k_max^2))"), r, &mut res);
        show(&format!("ball, paired, mu_c = {mu_c}: mass M (unit 1/(G^(3/2) k_max^2))"), m, &mut res);
        show(&format!("ball, paired, mu_c = {mu_c}: error estimate of R"), er, &mut res);
        show(&format!("ball, paired, mu_c = {mu_c}: error estimate of M"), em, &mut res);
    }
    let (mu_p, r_p, m_p) = max_mass(&paired, 0.45, 0.9);
    let (mu_f, r_f, m_f) = max_mass(&free, 0.45, 0.9);
    show("maximum mass, paired: central mu_c", mu_p, &mut res);
    show("maximum mass, paired: M_max", m_p, &mut res);
    show("maximum mass, paired: radius", r_p, &mut res);
    show("maximum mass, paired: 2 M/R", 2.0 * m_p / r_p, &mut res);
    show("maximum mass, unpaired: central mu_c", mu_f, &mut res);
    show("maximum mass, unpaired: M_max", m_f, &mut res);
    show("maximum mass, unpaired: radius", r_f, &mut res);
    let ov = 0.384 / (2.0_f64.sqrt() * M_STAR * M_STAR);
    show("check 2: 0.384/(sqrt(2) m_star^2) (Oppenheimer-Volkoff value, four modes)", ov, &mut res);
    show("check 2: relative difference of the unpaired M_max from it", (m_f / ov - 1.0).abs(), &mut res);
    ok &= (m_f / ov - 1.0).abs() < 5e-3;
    show("effect of the pairing on the maximum mass: M_max(paired)/M_max(unpaired) - 1", m_p / m_f - 1.0, &mut res);
    // the profile of the benchmark ball
    let mut prof = Vec::new();
    let _ = ball(&paired, MU_REF, 2000, Some(&mut prof));
    let mut out = String::from("s\tr\tm\tmu_N\tDelta_0\tP_E\trho_E\n");
    for (j, (s, r, m, mu)) in prof.iter().enumerate() {
        if j % 20 == 0 {
            let (p, n, _, d) = paired.at(*mu);
            let _ = writeln!(out, "{:.5}\t{:.8e}\t{:.8e}\t{:.8}\t{:.8e}\t{:.8e}\t{:.8e}", s, r, m, mu, d, p, mu * n - p);
        }
    }
    std::fs::write(format!("{dir}tov_profile_rust.tsv"), out).expect("write");
    {
        // where inside the benchmark ball the gap has fallen to half its central value (linear interpolation in the profile)
        let r_ball = prof[prof.len() - 1].1;
        let gap_c = paired.at(MU_REF).3;
        let mut r_half = 0.0;
        for w in prof.windows(2) {
            let (g0, g1) = (paired.at(w[0].3).3 / gap_c, paired.at(w[1].3).3 / gap_c);
            if g0 >= 0.5 && g1 < 0.5 {
                r_half = w[0].1 + (w[1].1 - w[0].1) * (g0 - 0.5) / (g0 - g1);
            }
        }
        show("ball, paired, mu_c = 0.6: r/R at which the gap is half its central value", r_half / r_ball, &mut res);
        show("ball, paired, mu_c = 0.6: central gap", gap_c, &mut res);
        show("ball, paired, mu_c = 0.6: exp(Phi_c) = m_star sqrt(1 - 2M/R)/mu_c", M_STAR * (1.0 - 2.0 * prof[prof.len() - 1].2 / r_ball).sqrt() / MU_REF, &mut res);
    }

    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(res, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{dir}results_rust.tsv"), res).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN gravity_rust -->
Execution record of the program `gravity_rust`:

```
program         gravity_rust
language        Rust
command         cd code/rust/gravity && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T12:16:58Z
run time        3 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    85
output sha256   5e50d9ad1de5f7487d517d4706dc4eb9b8ab694da845a923f98f96060fcdf42b
```

Complete output of this execution (standard output and error output):

~~~~
check: table against direct evaluation at mu = 0.6, |dP|/P                                    2.4083e-11
check: table against direct evaluation at mu = 0.6, |dn|/n                                    1.9961e-12
check: table against direct evaluation at mu = 0.6, |dDelta|/Delta                            1.1009e-12
FLRW: rows written                                                                         38.0000000000
FLRW check: largest |dln(rho)/dln(a) + 3(1+w)|                                                1.3323e-15
FLRW: scale factor a at mu_N = 0.9                                                          0.5845336400
FLRW: w_E at mu_N = 0.9                                                                     0.2575524009
FLRW: c_s^2 at mu_N = 0.9                                                                   0.3569305142
FLRW: time t at mu_N = 0.9 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                  -9.8541419667
FLRW: Hubble rate H at mu_N = 0.9 (unit sqrt(kappa) k_max^2)                                0.0916893955
FLRW: gap Delta_0 at mu_N = 0.9                                                             0.1878047585
FLRW: scale factor a at mu_N = 0.8                                                          0.6582755038
FLRW: w_E at mu_N = 0.8                                                                     0.2160470919
FLRW: c_s^2 at mu_N = 0.8                                                                   0.3047953723
FLRW: time t at mu_N = 0.8 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                  -8.4036368807
FLRW: Hubble rate H at mu_N = 0.8 (unit sqrt(kappa) k_max^2)                                0.0735585942
FLRW: gap Delta_0 at mu_N = 0.8                                                             0.1759710122
FLRW: scale factor a at mu_N = 0.7                                                          0.7751049399
FLRW: w_E at mu_N = 0.7                                                                     0.1687325292
FLRW: c_s^2 at mu_N = 0.7                                                                   0.2419012216
FLRW: time t at mu_N = 0.7 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                  -5.8218775619
FLRW: Hubble rate H at mu_N = 0.7 (unit sqrt(kappa) k_max^2)                                0.0549320570
FLRW: gap Delta_0 at mu_N = 0.7                                                             0.1446102350
FLRW: scale factor a at mu_N = 0.6                                                          1.0000000000
FLRW: w_E at mu_N = 0.6                                                                     0.1148929933
FLRW: c_s^2 at mu_N = 0.6                                                                   0.1659368132
FLRW: time t at mu_N = 0.6 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                   0.0000000000
FLRW: Hubble rate H at mu_N = 0.6 (unit sqrt(kappa) k_max^2)                                0.0355331899
FLRW: gap Delta_0 at mu_N = 0.6                                                             0.0943713398
FLRW: scale factor a at mu_N = 0.5                                                          1.6880597995
FLRW: w_E at mu_N = 0.5                                                                     0.0544367390
FLRW: c_s^2 at mu_N = 0.5                                                                   0.0784377152
FLRW: time t at mu_N = 0.5 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                  23.2939721400
FLRW: Hubble rate H at mu_N = 0.5 (unit sqrt(kappa) k_max^2)                                0.0152078619
FLRW: gap Delta_0 at mu_N = 0.5                                                             0.0293666097
FLRW: scale factor a at mu_N = 0.45                                                         3.3703468057
FLRW: w_E at mu_N = 0.45                                                                    0.0190615579
FLRW: c_s^2 at mu_N = 0.45                                                                  0.0297420209
FLRW: time t at mu_N = 0.45 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)                105.0522589059
FLRW: Hubble rate H at mu_N = 0.45 (unit sqrt(kappa) k_max^2)                               0.0052019877
FLRW: gap Delta_0 at mu_N = 0.45                                                            0.0030321353
FLRW: scale factor a at mu_N = 0.435                                                        6.2059618329
FLRW: w_E at mu_N = 0.435                                                                   0.0061323501
FLRW: c_s^2 at mu_N = 0.435                                                                 0.0100925119
FLRW: time t at mu_N = 0.435 (unit 1/(sqrt(kappa) k_max^2), t = 0 at a = 1)               298.4658477255
FLRW: Hubble rate H at mu_N = 0.435 (unit sqrt(kappa) k_max^2)                              0.0020600539
FLRW: gap Delta_0 at mu_N = 0.435                                                              1.3615e-4
FLRW: time from mu_N = 0.8 to 0.6 (unit 1/(sqrt(kappa) k_max^2))                            8.4036368807
FLRW: time from mu_N = 0.6 to 0.5                                                          23.2939721400
FLRW: time from mu_N = 0.5 to 0.45                                                         81.7582867658
FLRW: late times, (t2 - t1) / [(2/3)(1/H2 - 1/H1)] (1 for cold matter)                      0.9987177135
check 1: Lane-Emden index 3/2, first zero xi_1 (computed here)                              3.6537537358
check 1: Lane-Emden index 3/2, xi_1^2 |theta'(xi_1)| (computed here)                        2.7140551201
check 1: unpaired, mu_c = 1.0005 m_star: M R^3                                          20181.7182282720
check 1: Lane-Emden value of M R^3 (index 3/2, four modes)                              20265.4767547492
check 1: relative difference at mu_c = 1.0005 m_star                                        0.0041330647
check 1: relative difference at mu_c = 1.00025 m_star                                       0.0020690251
check 1: ratio of the two differences (expected 2)                                          1.9975904185
check 3: largest relative extrapolation error in the sequence                                  3.0584e-7
ball, paired, mu_c = 0.5: radius R (unit 1/(sqrt(G) k_max^2))                              15.9657625577
ball, paired, mu_c = 0.5: mass M (unit 1/(G^(3/2) k_max^2))                                 1.2155212977
ball, paired, mu_c = 0.5: error estimate of R                                                  1.5206e-8
ball, paired, mu_c = 0.5: error estimate of M                                                  9.5348e-9
ball, paired, mu_c = 0.6: radius R (unit 1/(sqrt(G) k_max^2))                              10.2341551822
ball, paired, mu_c = 0.6: mass M (unit 1/(G^(3/2) k_max^2))                                 1.1913306705
ball, paired, mu_c = 0.6: error estimate of R                                                  1.1630e-8
ball, paired, mu_c = 0.6: error estimate of M                                                  1.5075e-8
ball, paired, mu_c = 0.7: radius R (unit 1/(sqrt(G) k_max^2))                               7.9737173238
ball, paired, mu_c = 0.7: mass M (unit 1/(G^(3/2) k_max^2))                                 1.0844288071
ball, paired, mu_c = 0.7: error estimate of R                                                  1.6203e-8
ball, paired, mu_c = 0.7: error estimate of M                                                  2.0089e-8
maximum mass, paired: central mu_c                                                          0.5300513468
maximum mass, paired: M_max                                                                 1.2406911098
maximum mass, paired: radius                                                               13.4863979763
maximum mass, paired: 2 M/R                                                                 0.1839914723
maximum mass, unpaired: central mu_c                                                        0.5577232120
maximum mass, unpaired: M_max                                                               1.4809038280
maximum mass, unpaired: radius                                                             12.9375768019
check 2: 0.384/(sqrt(2) m_star^2) (Oppenheimer-Volkoff value, four modes)                   1.4798859233
check 2: relative difference of the unpaired M_max from it                                     6.8783e-4
effect of the pairing on the maximum mass: M_max(paired)/M_max(unpaired) - 1               -0.1622068319
ball, paired, mu_c = 0.6: r/R at which the gap is half its central value                    0.3811442933
ball, paired, mu_c = 0.6: central gap                                                       0.0943713398
ball, paired, mu_c = 0.6: exp(Phi_c) = m_star sqrt(1 - 2M/R)/mu_c                           0.6253065710
ALL CHECKS PASS: true
~~~~
<!-- GQ:END -->

### A.8 Torsion: the Wolfram program `check_torsion.wls` (checks T0a to T7)

<!-- GQ:FILE code/wolfram/check_torsion.wls -->
File `code/wolfram/check_torsion.wls`:

```
lines    174
bytes    15735
sha256   5041510326dd9d2bc0b3002801133d2379690100bec66de32346b5b808efe7ae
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
   check_torsion.wls -- PROJECT gq, item [7](vi): the role of torsion.

   QUESTION.  In a gauge theory of the Poincare group with a Lagrangian (the Einstein-Cartan theory) the spin
   connection omega is varied independently of the tetrad.  Matter with spin then produces torsion; the equation
   for the torsion contains no derivative of it, so the torsion can be eliminated, and what remains is a contact
   interaction of four fermion fields (Hehl and Datta 1971).  Its sign decides (a) whether torsion helps or opposes
   the pairing of dark spinors and (b) the sign of the energy that it adds to the vacuum.  A sign taken from memory
   is not acceptable here; this program derives the coefficient and the sign from the definitions of gq.

   CONVENTIONS OF gq (all fixed by the checks T0)
     signature (+,-,-,-); frame indices I,J,K,L,M = 0..3, moved with eta = diag(1,-1,-1,-1)
     tetrad e^I_mu, inverse e_I^mu; spin connection omega^I_{J mu};  D_mu v^I = d_mu v^I + omega^I_{J mu} v^J
     curvature R^I_{J mu nu} = d_mu omega^I_{J nu} - d_nu omega^I_{J mu} + omega^I_{K mu} omega^K_{J nu} - omega^I_{K nu} omega^K_{J mu}
     scalar curvature R = e_I^mu e_J^nu R^{IJ}_{mu nu}   (it is -6 (a''/a + a'^2/a^2) in the flat FLRW universe, check T0a)
     action  S = Integral |e| ( -R/(2 kappa) + L_matter ),  kappa = kappa_E = 8 pi G_Newton  (it gives 3 H^2 = kappa rho, check T0b)
     Dirac Lagrangian  L_D = (i/2)( psibar gamma^mu D_mu psi - (D_mu psibar) gamma^mu psi ) - m psibar psi,
       D_mu psi = d_mu psi + Omega_mu psi,  Omega_mu = (1/4) omega_{IJ mu} gamma^I gamma^J,  psibar = psi^dagger gamma^0
     chirality matrix gammaCh = i gamma^0 gamma^1 gamma^2 gamma^3; Levi-Civita symbol eps^{0123} = +1 (upper indices)
     axial current J5^L = psibar gamma^L gammaCh psi  (a real vector)
     contortion K_{IJM}: the difference between the spin connection and the torsion-free (Levi-Civita) one,
       omega_{IJ mu} = omegaLC_{IJ mu} + K_{IJM} e^M_mu,  K_{IJM} = -K_{JIM}  (24 components)
     torsion  T^I_{MN} = K^I_{MN} - K^I_{NM}  (from T^rho_{mu nu} = Gamma^rho_{mu nu} - Gamma^rho_{nu mu} with the
       tetrad postulate  d_nu e^I_mu + omega^I_{J nu} e^J_mu - Gamma^rho_{mu nu} e^I_rho = 0)

   THE CHECKS
     T0a the curvature function of this program gives R = -6 (a''/(a N^2) - a' N'/(a N^3) + a'^2/(a^2 N^2)) for
         ds^2 = N(t)^2 dt^2 - a(t)^2 dx^2 (for N = 1 the value quoted above).
     T0b the action -(1/(2 kappa)) |e| R - |e| rho(a), varied with respect to the lapse N, gives 3 H^2 = kappa rho:
         the sign of the gravitational action is the physical one.
     T1  gamma^M gamma^I gamma^J + gamma^I gamma^J gamma^M = 2 gamma^{MIJ} for I != J (gamma^{MIJ}: the antisymmetrized
         product), and gamma^{MIJ} = i eps^{MIJL} gamma_L gammaCh.
     T2  gamma^0 Omega_mu^dagger gamma^0 = -Omega_mu for a real omega (so D_mu psibar = d_mu psibar - psibar Omega_mu), and
         the part of L_D that contains omega is  -(1/4) eps^{IJML} omega_{IJM} J5_L:  a Dirac field feels only the
         totally antisymmetric part of the spin connection, through its axial current.
     T3  for a constant contortion on the flat tetrad, R = K^I_{LI} K^{LJ}_J - K^I_{LJ} K^{LJ}_I; for a totally
         antisymmetric K this is  - K_{IJM} K^{IJM}.
     T4  the 24 equations dL/dK_{IJM} = 0 for L = -(1/(2 kappa)) R(K) - (1/4) eps^{IJML} K_{IJM} J5_L have the
         unique solution K_{IJM} = (kappa/4) eps_{IJML} J5^L: the torsion is totally antisymmetric and proportional
         to the axial current.  The program prints the coefficient that it finds.
     T5  putting the solution back: L = LAMBDA4 J5^L J5_L, and the program prints LAMBDA4/kappa.  (Expected from the
         derivation by hand: +3/16.)
     T6  the vacuum after the first breaking: with the mass matrix M = m 1_8 + i upsilon gammaCh (x) tau_3 and
         Mt = m 1_8 - i upsilon gammaCh (x) tau_3,  (kslash - M)(kslash + Mt) = (k^2 - m^2 - upsilon^2) 1_8, so the
         propagator at equal points is I1 Mt with I1 = Integral d^4k/(2 pi)^4 1/(k^2 + m^2 + upsilon^2) (Euclidean k).
         Wick's theorem then gives <J5^L J5_L> = (tr[G_L I1 Mt])(tr[G^L I1 Mt]) - tr[G_L I1 Mt G^L I1 Mt] with
         G_L = gamma_L gammaCh (x) 1_2; the program evaluates the two traces: the first is 0, the second is
         -32 (m^2 + upsilon^2) I1^2.
     T7  two particles at rest: psibar gamma^0 gammaCh psi = 0 and psibar gamma^j gammaCh psi = phi^dagger sigma_j phi for
         psi = (phi, phi)/sqrt 2, so J5^L J5_L -> -(spin vector)^2, and between two different particles the contact
         term is the two-body potential 2 LAMBDA4 (sigma_1 . sigma_2) delta^3(r); sigma_1 . sigma_2 has the value -3
         on the spin singlet (the antisymmetric spin state, the one of the pairing matrix) and +1 on the triplet.
   OUTPUT: reports/gravity/torsion_wolfram.tsv (id, what, verdict, value found)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_torsion.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
record[id_, what_, ok_, val_: ""] := (AppendTo[results, {id, what, If[TrueQ[ok], "verified", "FAILS"], val}];
   Print[StringPadRight[id, 5], If[TrueQ[ok], "verified  ", "FAILS     "], what, If[val === "", "", "  | found: " <> val]]);
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];   (* gamma^I *)
gamL = Table[Sum[eta[[I, J]] gam[[J]], {J, 4}], {I, 4}];                                                   (* gamma_I *)
gCh = I gam[[1]] . gam[[2]] . gam[[3]] . gam[[4]];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;
epsU = LeviCivitaTensor[4, List];                               (* eps^{IJKL}, eps^{0123} = +1 *)
epsL = Table[eta[[I, I]] eta[[J, J]] eta[[K, K]] eta[[L, L]] epsU[[I, J, K, L]], {I, 4}, {J, 4}, {K, 4}, {L, 4}];   (* eps_{IJKL} *)

(* the scalar curvature of a spin connection om[[I,J,mu]] = omega^I_{J mu} with inverse tetrad einv[[mu,I]] = e_I^mu *)
curvScalar[om_, einv_, X_] := Module[{Rm},
  Rm = Table[D[om[[I, J, n]], X[[m]]] - D[om[[I, J, m]], X[[n]]] + Sum[om[[I, K, m]] om[[K, J, n]] - om[[I, K, n]] om[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}];
  Sum[einv[[m, I]] einv[[n, J]] Sum[eta[[J, L]] Rm[[I, L, m, n]], {L, 4}], {I, 4}, {J, 4}, {m, 4}, {n, 4}]];

(* ---- T0: the conventions, anchored on the flat FLRW universe with a lapse function ---- *)
Module[{X = {t, x1, x2, x3}, e, ei, g, gi, chr, om, R, L, eqN, kap, rho},
  e = DiagonalMatrix[{nn[t], a[t], a[t], a[t]}]; ei = Inverse[e];                 (* e^I_mu; ds^2 = N^2 dt^2 - a^2 dx^2 *)
  g = Transpose[e] . eta . e; gi = Inverse[g];
  chr = Table[(1/2) Sum[gi[[l, r]] (D[g[[r, m]], X[[n]]] + D[g[[r, n]], X[[m]]] - D[g[[m, n]], X[[r]]]), {r, 4}], {l, 4}, {m, 4}, {n, 4}];
  om = Table[-Sum[ei[[n, J]] (D[e[[I, n]], X[[m]]] - Sum[chr[[l, n, m]] e[[I, l]], {l, 4}]), {n, 4}], {I, 4}, {J, 4}, {m, 4}];   (* tetrad postulate, zero torsion *)
  R = Simplify[curvScalar[om, ei, X]];
  record["T0a", "R = -6 (a''/(a N^2) - a' N'/(a N^3) + a'^2/(a^2 N^2)) for ds^2 = N^2 dt^2 - a^2 dx^2",
   zeroQ[R + 6 (a''[t]/(a[t] nn[t]^2) - a'[t] nn'[t]/(a[t] nn[t]^3) + a'[t]^2/(a[t]^2 nn[t]^2))], ToString[R /. nn -> (1 &), InputForm]];
  L = -(1/(2 kap)) nn[t] a[t]^3 R - nn[t] a[t]^3 rho;                             (* |e| = N a^3; matter: minus its energy *)
  eqN = Simplify[(D[L, nn[t]] - D[D[L, nn'[t]], t]) /. {nn''[t] -> 0, nn'[t] -> 0, nn[t] -> 1}];
  record["T0b", "varying the lapse in -(1/(2 kappa)) |e| R - |e| rho gives 3 H^2 = kappa rho",
   zeroQ[eqN - a[t]^3 (3 a'[t]^2/(kap a[t]^2) - rho)], ToString[eqN, InputForm]]];

(* ---- T1 ---- *)
asym3[m_, i_, j_] := (1/6) Sum[Signature[p] gam[[{m, i, j}[[p[[1]]]]]] . gam[[{m, i, j}[[p[[2]]]]]] . gam[[{m, i, j}[[p[[3]]]]]], {p, Permutations[{1, 2, 3}]}];
record["T1", "gamma^M gamma^I gamma^J + gamma^I gamma^J gamma^M = 2 gamma^{MIJ} (I != J);  gamma^{MIJ} = i eps^{MIJL} gamma_L gammaCh",
  zeroQ[Table[If[i != j, gam[[m]] . gam[[i]] . gam[[j]] + gam[[i]] . gam[[j]] . gam[[m]] - 2 asym3[m, i, j], 0 id4], {m, 4}, {i, 4}, {j, 4}]] &&
  zeroQ[Table[asym3[m, i, j] - I Sum[epsU[[m, i, j, l]] gamL[[l]] . gCh, {l, 4}], {m, 4}, {i, 4}, {j, 4}]]];

(* ---- T2: the part of the Dirac Lagrangian that contains the spin connection ---- *)
wsym = Table[0, {4}, {4}, {4}];
Do[If[i < j, wsym[[i, j, m]] = w[i, j, m]; wsym[[j, i, m]] = -w[i, j, m]], {i, 4}, {j, 4}, {m, 4}];        (* omega_{IJM}: real symbols *)
OmF = Table[(1/4) Sum[wsym[[i, j, m]] gam[[i]] . gam[[j]], {i, 4}, {j, 4}], {m, 4}];                        (* Omega_M (frame component) *)
record["T2a", "gamma^0 Omega^dagger gamma^0 = -Omega for a real spin connection",
  zeroQ[Table[gam[[1]] . ConjugateTranspose[OmF[[m]] /. w[__] -> 1] . gam[[1]] + (OmF[[m]] /. w[__] -> 1), {m, 4}]] &&
  zeroQ[Table[gam[[1]] . (ConjugateTranspose[OmF[[m]]] /. Conjugate[w[q__]] :> w[q]) . gam[[1]] + OmF[[m]], {m, 4}]]];
(* L_D contains (i/2)( psibar gamma^M Omega_M psi + psibar Omega_M gamma^M psi ) = psibar [ (i/2) {gamma^M, Omega_M} ] psi *)
omegaPart = (I/2) Sum[gam[[m]] . OmF[[m]] + OmF[[m]] . gam[[m]], {m, 4}];
record["T2", "(i/2) {gamma^M, Omega_M} = -(1/4) eps^{IJML} omega_{IJM} gamma_L gammaCh  (so L_D contains -(1/4) eps^{IJML} omega_{IJM} J5_L)",
  zeroQ[omegaPart + (1/4) Sum[epsU[[i, j, m, l]] wsym[[i, j, m]] gamL[[l]] . gCh, {i, 4}, {j, 4}, {m, 4}, {l, 4}]]];

(* ---- T3: the scalar curvature of a constant contortion on the flat tetrad ---- *)
ksym = Table[0, {4}, {4}, {4}];
Do[If[i < j, ksym[[i, j, m]] = k[i, j, m]; ksym[[j, i, m]] = -k[i, j, m]], {i, 4}, {j, 4}, {m, 4}];        (* K_{IJM} *)
kUD = Table[Sum[eta[[i, p]] ksym[[p, j, m]], {p, 4}], {i, 4}, {j, 4}, {m, 4}];                              (* K^I_{J M} *)
Rquad = Expand[curvScalar[kUD, id4, {y0, y1, y2, y3}]];
kUUD = Table[Sum[eta[[j, p]] kUD[[i, p, m]], {p, 4}], {i, 4}, {j, 4}, {m, 4}];                              (* K^{IJ}_M *)
record["T3a", "constant contortion: R = K^I_{LI} K^{LJ}_J - K^I_{LJ} K^{LJ}_I",
  zeroQ[Rquad - (Sum[kUD[[i, l, i]] kUUD[[l, j, j]], {i, 4}, {j, 4}, {l, 4}] - Sum[kUD[[i, l, j]] kUUD[[l, j, i]], {i, 4}, {j, 4}, {l, 4}])]];
Module[{av = {a0, a1, a2, a3}, kA, kAUD, RA, kk},
  kA = Table[Sum[epsL[[i, j, m, l]] eta[[l, l]] av[[l]], {l, 4}], {i, 4}, {j, 4}, {m, 4}];                  (* K_{IJM} = eps_{IJML} A^L, with A_L = av *)
  kAUD = Table[Sum[eta[[i, p]] kA[[p, j, m]], {p, 4}], {i, 4}, {j, 4}, {m, 4}];
  RA = Expand[curvScalar[kAUD, id4, {y0, y1, y2, y3}]];
  kk = Sum[kA[[i, j, m]] eta[[i, i]] eta[[j, j]] eta[[m, m]] kA[[i, j, m]], {i, 4}, {j, 4}, {m, 4}];        (* K_{IJM} K^{IJM} *)
  record["T3b", "totally antisymmetric contortion K_{IJM} = eps_{IJML} A^L: R = - K_{IJM} K^{IJM} = 6 A^L A_L",
   zeroQ[RA + kk] && zeroQ[RA - 6 Sum[eta[[l, l]] av[[l]]^2, {l, 4}]], ToString[RA, InputForm]]];

(* ---- T4, T5: eliminate the contortion ---- *)
j5L = {j0, j1, j2, j3};                                         (* J5_L, lower index; J5^L = eta^{LL} J5_L *)
LK = -(1/(2 kappa)) Rquad - (1/4) Sum[epsU[[i, j, m, l]] ksym[[i, j, m]] j5L[[l]], {i, 4}, {j, 4}, {m, 4}, {l, 4}];
vars = Flatten[Table[If[i < j, k[i, j, m], Nothing], {i, 4}, {j, 4}, {m, 4}]];
sol = Solve[Thread[D[LK, {vars}] == 0], vars];
kStar = ksym /. First[sol];
ratio = Module[{target = Table[Sum[epsL[[i, j, m, l]] eta[[l, l]] j5L[[l]], {l, 4}], {i, 4}, {j, 4}, {m, 4}], pos},
   pos = First[Position[target, _?(# =!= 0 &), {3}, 1, Heads -> False]]; Simplify[Extract[kStar, pos]/Extract[target, pos]]];
(* (Heads -> False: the first version of this line let Position find the head "List" of a row, so that the
   ratio came out as List/List = 1 and check T4 reported a failure that was an error of the checker.) *)
record["T4", "the 24 equations for the contortion have one solution, K_{IJM} = c kappa eps_{IJML} J5^L (totally antisymmetric, proportional to the axial current); expected c = 1/4",
  Length[sol] == 1 && Length[vars] == 24 &&
   zeroQ[kStar - ratio Table[Sum[epsL[[i, j, m, l]] eta[[l, l]] j5L[[l]], {l, 4}], {i, 4}, {j, 4}, {m, 4}]] && zeroQ[ratio - kappa/4],
  "c = " <> ToString[ratio/kappa, InputForm]];
Lstar = Simplify[LK /. First[sol]];
j5sq = Sum[eta[[l, l]] j5L[[l]]^2, {l, 4}];                     (* J5^L J5_L *)
lam4 = Simplify[Lstar/j5sq];
record["T5", "after the elimination L = LAMBDA4 J5^L J5_L with LAMBDA4 = + (3/16) kappa",
  zeroQ[Lstar - lam4 j5sq] && FreeQ[lam4, j0 | j1 | j2 | j3] && zeroQ[lam4 - 3 kappa/16], "LAMBDA4/kappa = " <> ToString[lam4/kappa, InputForm]];
(* the torsion that belongs to the solution: T_{IMN} = K_{IMN} - K_{INM} *)
record["T5b", "the torsion of the solution is totally antisymmetric: T_{IMN} = K_{IMN} - K_{INM} = (kappa/2) eps_{IMNL} J5^L",
  zeroQ[Table[kStar[[i, m, n]] - kStar[[i, n, m]] - (kappa/2) Sum[epsL[[i, m, n, l]] eta[[l, l]] j5L[[l]], {l, 4}], {i, 4}, {m, 4}, {n, 4}]]];

(* ---- T6: the expectation value of J5.J5 in the vacuum after the first breaking ---- *)
Module[{m, u, kv = {k0, k1, k2, k3}, A, Mm, Mt, ks, G, GU, hartree, fock},
  A = kp[gCh, s[[3]]]; Mm = m id8 + I u A; Mt = m id8 - I u A;
  ks = Sum[eta[[l, l]] kv[[l]] kp[gam[[l]], id2], {l, 4}];                                                   (* kslash = k_mu gamma^mu *)
  G = Table[kp[gamL[[l]] . gCh, id2], {l, 4}]; GU = Table[kp[gam[[l]] . gCh, id2], {l, 4}];                    (* G_L and G^L *)
  hartree = Table[Tr[G[[l]] . Mt], {l, 4}];
  fock = Simplify[Sum[Tr[G[[l]] . Mt . GU[[l]] . Mt], {l, 4}]];
  record["T6a", "(kslash - M)(kslash + Mt) = (k^2 - m^2 - upsilon^2) 1_8: the propagator at equal points is I1 Mt",
   zeroQ[(ks - Mm) . (ks + Mt) - (k0^2 - k1^2 - k2^2 - k3^2 - m^2 - u^2) id8]];
  record["T6", "tr[G_L Mt] = 0 and tr[G_L Mt G^L Mt] = -32 (m^2 + upsilon^2), so <J5.J5> = +32 (m^2 + upsilon^2) I1^2 > 0",
   zeroQ[hartree] && zeroQ[fock + 32 (m^2 + u^2)], "tr[G_L Mt G^L Mt] = " <> ToString[fock, InputForm]]];

(* ---- T7: two particles at rest ---- *)
Module[{phi = {p1, p2}, psi, bar, j50, j5j, ss, sing = {0, 1, -1, 0}, trip = {{1, 0, 0, 0}, {0, 1, 1, 0}, {0, 0, 0, 1}}},
  psi = Join[phi, phi]/Sqrt[2]; bar = Conjugate[psi] . gam[[1]];
  j50 = Simplify[bar . gam[[1]] . gCh . psi];
  j5j = Table[Simplify[bar . gam[[j + 1]] . gCh . psi - Conjugate[phi] . s[[j]] . phi], {j, 3}];
  ss = Sum[kp[s[[j]], s[[j]]], {j, 3}];
  record["T7", "at rest: psibar gamma^0 gammaCh psi = 0, psibar gamma^j gammaCh psi = phi^dagger sigma_j phi; sigma_1.sigma_2 = -3 on the spin singlet, +1 on the triplet",
   zeroQ[j50] && zeroQ[j5j] && zeroQ[ss . sing + 3 sing] && zeroQ[Table[ss . v - v, {v, trip}]]]];

Export["reports/gravity/torsion_wolfram.tsv", Prepend[results, {"id", "what", "verdict", "value found"}], "TSV"];
Print["written reports/gravity/torsion_wolfram.tsv"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN torsion_wolfram -->
Execution record of the program `torsion_wolfram`:

```
program         torsion_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_torsion.wls
started (UTC)   2026-12-05T12:16:56Z
run time        2 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    14
output sha256   4f5cd05bc42a46b8b32e5035b16c6b17bf204b8d364579d6cc27dba22435c07b
```

Complete output of this execution (standard output and error output):

~~~~
T0a  verified  R = -6 (a''/(a N^2) - a' N'/(a N^3) + a'^2/(a^2 N^2)) for ds^2 = N^2 dt^2 - a^2 dx^2  | found: (-6*(Derivative[1][a][t]^2 + a[t]*Derivative[2][a][t]))/a[t]^2
T0b  verified  varying the lapse in -(1/(2 kappa)) |e| R - |e| rho gives 3 H^2 = kappa rho  | found: -(rho$1405*a[t]^3) + (3*a[t]*Derivative[1][a][t]^2)/kap$1405
T1   verified  gamma^M gamma^I gamma^J + gamma^I gamma^J gamma^M = 2 gamma^{MIJ} (I != J);  gamma^{MIJ} = i eps^{MIJL} gamma_L gammaCh
T2a  verified  gamma^0 Omega^dagger gamma^0 = -Omega for a real spin connection
T2   verified  (i/2) {gamma^M, Omega_M} = -(1/4) eps^{IJML} omega_{IJM} gamma_L gammaCh  (so L_D contains -(1/4) eps^{IJML} omega_{IJM} J5_L)
T3a  verified  constant contortion: R = K^I_{LI} K^{LJ}_J - K^I_{LJ} K^{LJ}_I
T3b  verified  totally antisymmetric contortion K_{IJM} = eps_{IJML} A^L: R = - K_{IJM} K^{IJM} = 6 A^L A_L  | found: 6*a0^2 - 6*a1^2 - 6*a2^2 - 6*a3^2
T4   verified  the 24 equations for the contortion have one solution, K_{IJM} = c kappa eps_{IJML} J5^L (totally antisymmetric, proportional to the axial current); expected c = 1/4  | found: c = 1/4
T5   verified  after the elimination L = LAMBDA4 J5^L J5_L with LAMBDA4 = + (3/16) kappa  | found: LAMBDA4/kappa = 3/16
T5b  verified  the torsion of the solution is totally antisymmetric: T_{IMN} = K_{IMN} - K_{INM} = (kappa/2) eps_{IMNL} J5^L
T6a  verified  (kslash - M)(kslash + Mt) = (k^2 - m^2 - upsilon^2) 1_8: the propagator at equal points is I1 Mt
T6   verified  tr[G_L Mt] = 0 and tr[G_L Mt G^L Mt] = -32 (m^2 + upsilon^2), so <J5.J5> = +32 (m^2 + upsilon^2) I1^2 > 0  | found: tr[G_L Mt G^L Mt] = -32*(m$1439^2 + u$1439^2)
T7   verified  at rest: psibar gamma^0 gammaCh psi = 0, psibar gamma^j gammaCh psi = phi^dagger sigma_j phi; sigma_1.sigma_2 = -3 on the spin singlet, +1 on the triplet
written reports/gravity/torsion_wolfram.tsv
~~~~
<!-- GQ:END -->
