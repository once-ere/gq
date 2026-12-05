# The condensation of dark spinor pairs into a spin-zero superfluid, by the methods of Hubbard-Stratonovich, Cornwall-Jackiw-Tomboulis and Kohn-Sham
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 4

## 0. What this document is

This document answers item [4] and the first part of item [5] of the task of PROJECT gq. It describes how pairs of dark
spinors, attracted by the zeugon, condense into a superfluid whose order parameter has spin zero; it does so by three
methods and shows by three independent programs that the three methods give the same ground state, the same first
excited state and the same gap; it defines an effective Lagrangian for each method and splits it into a kinetic and a
potential part. Section 8 says plainly what is established and what is not. Every symbol used is defined in Section 1,
which also states what the document takes as given. The complete source code of every program whose result is quoted, the
command that runs it and its complete output are printed in Appendix A.

## 1. Symbols and words

**Units.** $c=\hbar=1$; the unit of mass is the momentum cutoff $\mathsf k_{\max}$.

**What is taken as given.** The *dark spinor* $\hat\Psi_{\rm ds}$ of PROJECT gq is a quantized fermion field with eight
anticommuting components: a four-component Dirac spinor that is also a doublet of a new gauge group ${\rm SU}(2)_{\rm I}$,
called *dark isospin*. Its two members, written $(+)$ and $(-)$, are four-component Dirac fields with the third component
of dark isospin $+\tfrac12$ and $-\tfrac12$. The dark spinor has no charge of the Standard Model. It also carries the charge
$+1$ of a second new gauge group ${\rm U}(1)_{\rm N}$, the *dark fermion number*. Its self-interaction breaks ${\rm SU}(2)_{\rm I}$
spontaneously down to the group ${\rm U}(1)_{\rm cust}$ of the rotations about the third axis of dark isospin (the *first
breaking*). After it both members have the same mass $m_\star$; the gauge boson of ${\rm U}(1)_{\rm cust}$, called the *zeugon*,
is massless and couples to the members $(+)$ and $(-)$ with the opposite charges $+\tfrac12g_{\rm I}$ and $-\tfrac12g_{\rm I}$
($g_{\rm I}$ is the gauge coupling of dark isospin), so that it attracts a member $(+)$ to a member $(-)$; the gauge boson of
${\rm U}(1)_{\rm N}$, with the coupling $g_{\rm N}$, repels them; the net force is attractive when $g_{\rm N}<g_{\rm I}/2$. In this
document $m_\star$ is a parameter. Its value $0.428345287865\,\mathsf k_{\max}$ is the positive root $M$ of the equation
$\frac{1}{G_{\rm P}}=\frac{1}{2\pi^2}\big[\mathsf k_{\max}^2-M^2\ln(1+\mathsf k_{\max}^2/M^2)\big]$ for $G_{\rm P}=30/\mathsf k_{\max}^2$, the equation
that fixes the mass in the mean-field treatment of the self-interaction with the quartic coupling $G_{\rm P}$ (the reader
can verify the root by substitution: $M^2=0.183480$, $\ln(1+1/M^2)=1.864110$, $M^2\ln(1+1/M^2)=0.342026$, and $(1-0.342026)/(2\pi^2)=0.033333=1/30$).

**Words.** A *Cooper pair* is a bound pair of two fermions of opposite momenta near the Fermi surface. A *condensate* is
a state in which a macroscopic number of pairs occupy the same pair state; the *order parameter* is the average of the
pair operator. A *superfluid* is a condensate that breaks a global phase symmetry; a *superconductor* one that breaks a
gauged phase symmetry. A *quasi-particle* is the elementary fermionic excitation of the condensate, a mixture of a
particle and a hole. The *gap* is the smallest energy of a quasi-particle. The *amplitude mode* is the oscillation of the
magnitude of the order parameter; the *phase (Goldstone) mode* that of its phase. The *Fermi momentum* is the largest
momentum of the occupied states of the normal (uncondensed) state. *Spin zero* ($S=0$), *singlet*: the pair is unchanged
by rotations and by Lorentz transformations.

| symbol | meaning |
|:--|:--|
| $\hat\Psi_{\rm ds}$; $(+)$, $(-)$ | the dark spinor; its two members (third dark-isospin component $\pm\tfrac12$) |
| $X^{\mathsf T}$, $\otimes$ | the transpose of $X$; the Kronecker product (the index of the left factor runs slower) |
| $\sigma_1$, $\tau_3$ | the Pauli matrices $\begin{pmatrix}0&1\\1&0\end{pmatrix}$ and $\begin{pmatrix}1&0\\0&-1\end{pmatrix}$, the second acting on the dark-isospin label |
| $\mathsf E_{\rm LL}$ | the matrix $\begin{pmatrix}0&1\\-1&0\end{pmatrix}$ |
| $\mathsf{Sing}$ | the pairing matrix, the $4\times4$ matrix $-{\rm diag}(\mathsf E_{\rm LL},\mathsf E_{\rm LL})$ acting on the Dirac index; it is antisymmetric, and $\psi^{\mathsf T}\mathsf{Sing}\,\psi'$ is unchanged by Lorentz transformations of two Dirac spinors $\psi$, $\psi'$ |
| $\hat{\mathcal K}$ | the pair operator of the dark spinor (Section 2) |
| $\hat c^{(\pm)}_{\vec k,s}$ | the operator that removes a particle of the member $(\pm)$ with momentum $\vec k$ and spin component $s=\pm\tfrac12$; a dagger marks the operator that adds it |
| $g_{\rm I}$, $g_{\rm N}$, $G_{\rm P}$ | the gauge couplings of dark isospin and of dark fermion number; the quartic coupling of the self-interaction that causes the first breaking |
| $m_\star$ | their common mass after the first breaking; here $m_\star=0.428345\,\mathsf k_{\max}$ |
| $\mu_{\rm N}$ | chemical potential of dark fermion number (the energy needed to add one dark spinor) |
| $\vec k$, $k$ | a momentum and its magnitude; $\int_k$ stands for $\int\frac{d^3k}{(2\pi)^3}=\frac1{2\pi^2}\int_0^{\mathsf k_{\max}}k^2dk$ |
| $\epsilon_k$ | $\sqrt{k^2+m_\star^2}$, the energy of a free dark spinor |
| $\xi^-_k$, $\xi^+_k$ | $\epsilon_k-\mu_{\rm N}$ (particles) and $\epsilon_k+\mu_{\rm N}$ (antiparticles) |
| $\mathsf k_{\rm F}$ | Fermi momentum $\sqrt{\mu_{\rm N}^2-m_\star^2}$ |
| $G_{\rm pair}$ | coupling of the pairing interaction (dimension mass$^{-2}$) |
| $\hat P$ | the pair operator of the model (Section 2); Vol is the volume |
| $\Delta$, $\Delta_0$ | the pair field (order parameter, an energy); its value in the ground state |
| $E^\mp_k$ | $\sqrt{(\xi^\mp_k)^2+\vert\Delta\vert^2}$, the quasi-particle energies |
| $\chi$ | the anomalous density $\langle\hat P\rangle/{\rm Vol}$ |
| $n_{\rm N}$ | density of dark fermion number |
| $V^{\rm HS}_{\rm eff}$, $V^{\rm CJT}_{\rm eff}$, $V^{\rm KS}_{\rm eff}$ | the effective potentials of the three methods, measured from the normal state |
| $\varphi_\Delta$ | the phase of the pair field, $\Delta=\vert\Delta\vert e^{i\varphi_\Delta}$ |
| $c_{\rm s}$ | speed of the phase mode |
| $\mathcal L^{\rm HS}$, $\mathcal L^{\rm CJT}$, $\mathcal L^{\rm KS}$ | the effective Lagrangians; subscripts kin and pot for their parts |
| $\mathcal G$, $\Gamma_2$ | the full propagator and the two-particle-irreducible part of the CJT effective action |
| $\Delta_{\rm KS}$, $\mu_{\rm KS}$, $E_{\rm xc}$ | Kohn-Sham pairing potential, chemical potential, exchange-correlation energy |
| $\alpha_{\rm g}$ | the parameter of a phase transformation of dark fermion number |

## 2. The model

After the first breaking the dark spinor consists of two Dirac particles $(+)$ and $(-)$ of mass $m_\star$. The pair
operator of gq, $\hat{\mathcal K}=\hat\Psi^{\mathsf T}_{\rm ds}(\mathsf{Sing}\otimes\mathsf E_{\rm LL}\tau_3)\hat\Psi_{\rm ds}$ (a Lorentz scalar built with the
antisymmetric $4\times4$ pairing matrix $\mathsf{Sing}$ and the symmetric $2\times2$ isospin matrix $\mathsf E_{\rm LL}\tau_3$), pairs a
member $(+)$ with a member $(-)$ in a state of spin zero. Written with the annihilation operators
$\hat c^{(\pm)}_{\vec k,s}$ of particles of momentum $\vec k$ and spin component $s=\uparrow,\downarrow$ (that is, $\pm\tfrac12$), its part that
pairs opposite momenta is, for slow particles and up to a constant factor,
$$\hat P=\sum_{\vec k}\Big(\hat c^{(-)}_{-\vec k,\downarrow}\,\hat c^{(+)}_{\vec k,\uparrow}-\hat c^{(-)}_{-\vec k,\uparrow}\,\hat c^{(+)}_{\vec k,\downarrow}\Big)\quad(\text{and the same for antiparticles}),$$
two pairs for each $\vec k$. **The relative minus sign matters:** it makes the pair antisymmetric in the two spins, which is
the state of total spin zero (the spin *singlet*). The same sum with a plus sign would be the member with zero spin
component of the pairs of total spin one. The sign follows from the pairing matrix: for two slow particles
$\psi^{(+)\mathsf T}\,\mathsf{Sing}\,\psi^{(-)}=-(\zeta^{(+)}_\uparrow\zeta^{(-)}_\downarrow-\zeta^{(+)}_\downarrow\zeta^{(-)}_\uparrow)$, where $\zeta_\uparrow$, $\zeta_\downarrow$ are the two spin components of
each particle. (Version 2 of this document printed the sum without the minus sign. That was an error in the formula;
no number changes, because the energies of the quasi-particles and the three effective potentials depend only on
$\vert\Delta\vert$, and the sign can be moved into the definition of one of the operators.) The zeugon attracts $(+)$ and $(-)$, and the fermion-number boson repels them; at
distances larger than the screening length of the medium their net effect in this channel is represented by the *reduced
pairing interaction*
$$\hat H=\sum_{\vec k,s,\pm}\xi^-_k\,\hat c^{(\pm)\dagger}_{\vec k,s}\hat c^{(\pm)}_{\vec k,s}+(\text{antiparticles with }\xi^+_k)-\frac{G_{\rm pair}}{{\rm Vol}}\hat P^\dagger\hat P,\qquad G_{\rm pair}>0 ,$$
with momenta up to $\mathsf k_{\max}$. This is the model of Bardeen, Cooper and Schrieffer for the pair channel of gq; the
value of $G_{\rm pair}$ in terms of the gauge couplings is not derived here (Section 8).

## 3. The three methods

### 3.1 Hubbard-Stratonovich (HS)

The quartic term is rewritten with an auxiliary complex field $\Delta$:
$-\frac{G_{\rm pair}}{\rm Vol}\hat P^\dagger\hat P\to\frac{{\rm Vol}}{G_{\rm pair}}\vert\Delta\vert^2-\Delta^*\hat P-\Delta\hat P^\dagger$ (complete the square). For a
constant $\Delta$ the Hamiltonian is quadratic; each pair $(\vec k,s;-\vec k,-s)$ is a two-level problem with the energies
$\pm E^-_k$, and the ground-state energy per pair changes from $-\vert\xi^-_k\vert$ to $-E^-_k$. Summing the two pairs per momentum,
for particles and antiparticles,
$$V^{\rm HS}_{\rm eff}(\vert\Delta\vert)=\frac{\vert\Delta\vert^2}{G_{\rm pair}}-2\int_k\Big[(E^-_k-\vert\xi^-_k\vert)+(E^+_k-\xi^+_k)\Big].$$
Its stationary points obey $\Delta=0$ or the **gap equation**
$$\frac{1}{G_{\rm pair}}=\int_k\Big[\frac{1}{E^-_k}+\frac{1}{E^+_k}\Big].$$

### 3.2 Cornwall-Jackiw-Tomboulis (CJT)

The CJT effective action is a functional of the full propagator $\mathcal G$ of the fermions, including its *anomalous*
part $\langle\hat c\hat c\rangle$; it is stationary at the true propagator, and it is the sum of a one-loop part and of the
two-particle-irreducible diagrams $\Gamma_2[\mathcal G]$. With $\Gamma_2$ at lowest order (one interaction vertex; the
Hartree-Fock-Bogoliubov approximation) and a trial propagator whose anomalous part is that of a gap $\Delta$, the effective
action per unit volume and time is minus the variational energy
$$V^{\rm CJT}_{\rm eff}(\vert\Delta\vert)=2\int_k\Big[\xi^-_k\Big(1-\frac{\xi^-_k}{E^-_k}\Big)-(\xi^-_k-\vert\xi^-_k\vert)+\xi^+_k\Big(1-\frac{\xi^+_k}{E^+_k}\Big)\Big]-G_{\rm pair}\,\chi^2,\qquad
\chi=\int_k\Big[\frac{\vert\Delta\vert}{E^-_k}+\frac{\vert\Delta\vert}{E^+_k}\Big].$$
*Derivation.* In the trial state each pair is occupied with probability $\tfrac12(1-\xi/E)$, so its kinetic energy is
$\xi(1-\xi/E)$; the pair amplitude is $\vert\Delta\vert/(2E)$, two pairs per momentum give $\chi$, and the interaction energy is
$-G_{\rm pair}\chi^2$. Stationarity: the derivative of the first term with respect to $\vert\Delta\vert$ is $2\vert\Delta\vert\int_k\xi^2/E^3$ and
that of the second $-2G_{\rm pair}\chi\int_k\xi^2/E^3$, so $\vert\Delta\vert=G_{\rm pair}\chi$, which is the gap equation again.

### 3.3 Kohn-Sham (KS)

In the Kohn-Sham scheme for superconductors (Oliveira, Gross and Kohn 1988) the interacting system at a given density
$n_{\rm N}$ is replaced by non-interacting quasi-particles moving in a pairing potential $\Delta_{\rm KS}$, with a chemical
potential $\mu_{\rm KS}$ adjusted so that their density is $n_{\rm N}$. The pairing potential is minus the derivative of the
exchange-correlation energy with respect to the complex conjugate of the anomalous density. For the reduced interaction
$E_{\rm xc}=-G_{\rm pair}\chi^*\chi$ per unit volume, so $\Delta_{\rm KS}=-\partial E_{\rm xc}/\partial\chi^*=G_{\rm pair}\chi$:
$$\Delta_{\rm KS}=G_{\rm pair}\,\chi[\Delta_{\rm KS},\mu_{\rm KS}],\qquad n_{\rm N}=2\int_k\Big[\Big(1-\frac{\xi^-_k}{E^-_k}\Big)-\Big(1-\frac{\xi^+_k}{E^+_k}\Big)\Big],$$
solved by iteration: start from a guess of $\Delta_{\rm KS}$, find $\mu_{\rm KS}$ from the density, compute $\chi$, update
$\Delta_{\rm KS}$, repeat. Its effective potential is the energy at fixed density, measured from the normal state at the
same density:
$$V^{\rm KS}_{\rm eff}(\vert\Delta\vert)=\Big[2\int_k\Big(\xi^-_k(1-\tfrac{\xi^-_k}{E^-_k})+\xi^+_k(1-\tfrac{\xi^+_k}{E^+_k})\Big)-G_{\rm pair}\chi^2+\mu_{\rm KS}\,n_{\rm N}\Big]_{\mu_{\rm KS}=\mu_{\rm KS}(\vert\Delta\vert;n_{\rm N})}-\big[\text{the same at }\Delta=0\big].$$

## 4. Results: ground state, first excited state, gap

Benchmark: $\mu_{\rm N}=0.6\,\mathsf k_{\max}$ (so $\mathsf k_{\rm F}=0.4201\,\mathsf k_{\max}$), $G_{\rm pair}=12/\mathsf k_{\max}^2$. Programs: Rust (Simpson's
rule split at the Fermi momentum; bisection for HS, golden-section minimization for CJT, damped iteration for KS), Python
(Gauss-Legendre quadrature; direct minimization of $V^{\rm HS}_{\rm eff}$), Wolfram (adaptive integration; a root of the gap equation
and a minimum of $V^{\rm CJT}_{\rm eff}$).

| quantity (units of $\mathsf k_{\max}$) | value | how obtained |
|:--|:--|:--|
| $\Delta_0$, HS | 0.0943713398 | Rust, gap equation; Wolfram gives 0.0943713398 |
| $\Delta_0$, CJT | 0.0943713427 | Rust, minimum of $V^{\rm CJT}_{\rm eff}$; Wolfram 0.0943713281 |
| $\Delta_0$, KS | 0.0943713398 | Rust, 90 iterations at fixed $n_{\rm N}$; returns $\mu_{\rm KS}=0.6000000000$ |
| $\Delta_0$, Python | 0.0943713424 | minimum of $V^{\rm HS}_{\rm eff}$ |
| ground state, $V^{\rm HS}_{\rm eff}(\Delta_0)=V^{\rm CJT}_{\rm eff}(\Delta_0)$ | $-1.153706\times10^{-4}$ | Rust, Python, Wolfram agree |
| ground state, $V^{\rm KS}_{\rm eff}(\Delta_0)$ | $-1.532757\times10^{-4}$ | Rust (comparison at fixed density) |
| gap of one quasi-particle, $\min_kE^-_k$ | 0.0943713399 | Rust; equals $\Delta_0$ because $\mu_{\rm N}>m_\star$ |
| first excited state (one broken pair) | 0.1887426799 | $2\min_kE^-_k$ |
| density $n_{\rm N}$ | 0.0070383618 | Rust, Python, Wolfram agree |
| $dn_{\rm N}/d\mu_{\rm N}$ | 0.07069 | Rust 0.0706932, Python 0.0706930 |
| $c_{\rm s}$ | 0.4074 | Rust 0.407353, Python 0.407354 |

**Reading the table.** The *ground state* is the condensate; its energy density lies $1.15\times10^{-4}\mathsf k_{\max}^4$ below the
normal state at the same chemical potential (and $1.53\times10^{-4}\mathsf k_{\max}^4$ below the normal state at the same density;
the two comparisons differ because the condensate holds more particles at a given chemical potential,
$n_{\rm N}=0.00704$ against $0.00501$). The *first excited state* is obtained by breaking one pair into two quasi-particles and
costs at least $2\Delta_0$. The three methods describe the same state: they agree on $\Delta_0$ to $3\times10^{-9}$, and HS and CJT
agree on the energy to $10^{-12}$.

![The three effective potentials of the pair field. Solid: Hubbard-Stratonovich; dashed: Cornwall-Jackiw-Tomboulis (both at fixed chemical potential; they touch at the stationary point, marked by the dot); dash-dotted: Kohn-Sham (at fixed density). All three have the minimum at the same pair field and a maximum at zero: the shape of the Mexican hat in the plane of the complex pair field. Made by the program superfluid.wls from the table of the Rust program.](figures/fig_superfluid_potentials.pdf)

## 5. Changing the potential until all three methods give a superfluid

The potential $V_{\rm ds}$ of the dark spinor (a mass term and a quartic term in the pseudoscalar isovector channel) has no
attraction in the pair channel: with it alone $G_{\rm pair}=0$ and none of the three methods gives a superfluid. The pairing
interaction is the change of the potential; its strength was raised step by step:

| $G_{\rm pair}\mathsf k_{\max}^2$ | $\Delta_0$ HS | $\Delta_0$ CJT | $\Delta_0$ KS | superfluid resolved by all three |
|:--|:--|:--|:--|:--|
| 0 | 0 | 0 | 0 | no |
| 0.5 and 2 | below $10^{-5}$ | below $10^{-5}$ | below $10^{-5}$ | not resolved by the quadrature |
| 4 | $1.403\times10^{-4}$ | $1.403\times10^{-4}$ | $1.403\times10^{-4}$ | yes |
| 6 | $3.675\times10^{-3}$ | $3.675\times10^{-3}$ | $3.675\times10^{-3}$ | yes |
| 8 | $1.876\times10^{-2}$ | $1.876\times10^{-2}$ | $1.876\times10^{-2}$ | yes |
| 10 | $4.966\times10^{-2}$ | $4.966\times10^{-2}$ | $4.966\times10^{-2}$ | yes |
| 12 | $9.437\times10^{-2}$ | $9.437\times10^{-2}$ | $9.437\times10^{-2}$ | yes |

In exact mathematics a Fermi surface ($\mu_{\rm N}>m_\star$) makes the right side of the gap equation grow like $\ln(1/\Delta)$, so
a solution exists for every $G_{\rm pair}>0$ (the Cooper instability); for small couplings it is exponentially small, and the
numbers that the program prints below $10^{-5}$ are limited by the quadrature and are not claimed. The row
$G_{\rm pair}=0$ is the statement of the first sentence, not a run of the program. $G_{\rm pair}=12/\mathsf k_{\max}^2$ is the benchmark.

## 6. The effective Lagrangians and their kinetic and potential parts (item [5])

Write the pair field as $\Delta(x)=\vert\Delta(x)\vert e^{i\varphi_\Delta(x)}$. For each method X (HS, CJT, KS)
$$\mathcal L^{\rm X}=\mathcal L^{\rm X}_{\rm kin}+\mathcal L^{\rm X}_{\rm pot},\qquad\mathcal L^{\rm X}_{\rm pot}=-V^{\rm X}_{\rm eff}(\vert\Delta\vert),$$
$$\mathcal L^{\rm X}_{\rm kin}=\frac12\frac{dn_{\rm N}}{d\mu_{\rm N}}\Big(\frac{\partial_t\varphi_\Delta}{2}\Big)^2-\frac{n_{\rm N}}{2\mu_{\rm N}}\Big(\frac{\nabla\varphi_\Delta}{2}\Big)^2+\dots$$
**The potential part** is the effective potential of Section 3: it differs between the methods away from the minimum (the
figure) and agrees at it. It has the shape that breaks the phase symmetry ${\rm U}(1)_{\rm N}$ of dark fermion number
spontaneously: a maximum at $\Delta=0$ and a circle of minima $\vert\Delta\vert=\Delta_0$.

**The kinetic part of the phase.** A pair has dark fermion number 2, so a phase rotation $\varphi_\Delta\to\varphi_\Delta+2\alpha_{\rm g}$
is a transformation of ${\rm U}(1)_{\rm N}$, and a time-dependent phase acts like a shift of the chemical potential,
$\mu_{\rm N}\to\mu_{\rm N}-\tfrac12\partial_t\varphi_\Delta$. Lorentz invariance then fixes the Lagrangian of a slowly varying phase to be the
pressure $P_{\rm E}$ of the superfluid evaluated at the invariant
$\sqrt{(\mu_{\rm N}-\tfrac12\partial_t\varphi_\Delta)^2-(\tfrac12\nabla\varphi_\Delta)^2}$ (Son 2002). Expanding to second order, with $dP_{\rm E}/d\mu_{\rm N}=n_{\rm N}$,
gives the two terms above (and a term linear in $\partial_t\varphi_\Delta$, a total derivative). Because the three methods have
the same pressure at the minimum, this part is the same for the three. Its field equation is
$$\frac12\frac{dn_{\rm N}}{d\mu_{\rm N}}\,\partial_t^2\varphi_\Delta-\frac{n_{\rm N}}{2\mu_{\rm N}}\nabla^2\varphi_\Delta=0,\qquad
c_{\rm s}^2=\frac{n_{\rm N}}{\mu_{\rm N}\,dn_{\rm N}/d\mu_{\rm N}}=0.1659,\quad c_{\rm s}=0.407$$
(in units of the speed of light): a wave equation for the *phase mode*, the Goldstone mode of the second breaking. The
coefficients are $\tfrac18dn_{\rm N}/d\mu_{\rm N}=8.837\times10^{-3}\mathsf k_{\max}^2$ (time) and $n_{\rm N}/(8\mu_{\rm N})=1.466\times10^{-3}\mathsf k_{\max}^2$ (space).

**The effective field equation of the pair field** in the static, uniform case is the gap equation of Section 3; for slow
variations of the phase it is the wave equation above. The dots stand for the kinetic term of the magnitude
$\vert\Delta\vert$ (the amplitude mode), whose coefficient PROJECT gq has not computed (Section 8).

## 7. Worked example: one pair

For the momentum $k=\mathsf k_{\rm F}$: $\xi^-=0$, $E^-=\Delta_0$, the pair is occupied with probability $\tfrac12(1-\xi^-/E^-)=\tfrac12$,
and breaking it costs $2E^-=2\Delta_0=0.1887\,\mathsf k_{\max}$. For $k=0$: $\xi^-=m_\star-\mu_{\rm N}=-0.1717$, $E^-=0.1959$, occupation
$\tfrac12(1+0.1717/0.1959)=0.938$: deep inside the Fermi sea the pair is almost always present, as in the normal state.

## 8. What is established here, and what is not

**Established (three agreeing programs).** For the model of Section 2, the three methods give the same gap, ground-state
energy and first excited state; their effective potentials all have the symmetry-breaking shape; the speed of the phase
mode.

**Assumed.** The reduced pairing interaction with a constant $G_{\rm pair}$ and a sharp cutoff; the lowest order of the
two-particle-irreducible part in CJT; the simplest exchange-correlation functional in KS. At this order the three methods
are three formulations of one mean-field theory, which is why they agree; differences between them appear at the next
order (fluctuations of $\Delta$ in HS, higher diagrams of $\Gamma_2$ in CJT, a better functional in KS) and are not computed.

**Not done.** The derivation of $G_{\rm pair}$ from the exchange of the zeugon and of the fermion-number boson, with screening;
the kinetic term of the amplitude mode and the proof that it lies at $2\Delta_0$; the masses that the second breaking gives
to the gauge fields; finite temperature; the time evolution of the superfluid.

## 9. How the results of this document were obtained

| item | value |
|:--|:--|
| programs | three programs, printed in full in Appendix A: `superfluid` (Rust), `superfluid.py` (Python), `superfluid.wls` (Wolfram Language; it also draws the figure) |
| the numbers of Sections 4, 5 and 6 | the outputs printed in Appendix A.2 (Rust: every number of the tables), A.3 (Python) and A.4 (Wolfram) |
| the figure | drawn by the program of Appendix A.4 from the table of the three potentials written by the Rust program |
| derived by hand in the text, not by a program | the three effective potentials and the gap equation (Section 3); the programs evaluate them and confirm that the minimum of each potential is the root of the gap equation |
| taken from the literature, not re-derived | the Kohn-Sham scheme for superconductors; the form of the Lagrangian of the phase mode (the pressure as a function of the invariant of Section 6). These, and the works listed under References, are quoted from the assistant's knowledge of the literature; none of the works listed was opened during this work |
| a correction made | the first run of the Wolfram program compared against a table row that was not numeric; the import now keeps numeric rows only |
| a deviation from a rule of the project, corrected | until 5 December 2026 the Wolfram program was executed on the kernel of a second Wolfram installation of the computer and not, as the project requires, on the kernel of the application Wolfram of the folder `/Applications`; the program now refuses any other kernel; it was executed again on the required kernel and printed the same results |
| version 2 of this document | states in Section 1 what is taken as given and defines every symbol used; prints the programs and their outputs in Appendix A |
| version 3 of this document | corrects the formula for the pair operator $\hat P$ in Section 2: the two spin orders enter with opposite signs (the spin singlet). The spin structure was checked in exact arithmetic for slow particles (the antisymmetric spin state has total spin zero). No number of the document changes |
| version 4 of this document (5 December 2026) | changes letters, so that no letter stands for two things in the project (its rule 8) and no object has two letters: the two spin components of a slow particle are $\zeta_\uparrow$, $\zeta_\downarrow$ (they were written with $\phi$, the letter of a scalar field); the chemical potential inside the Kohn-Sham effective potential is $\mu_{\rm KS}$ (it was a bare $\mu$, which is a coordinate index); the pressure is $P_{\rm E}$ (it was $P$); a momentum vector is $\vec k$ in italic (it was sans-serif, which the project keeps for the cutoff and the Fermi momentum). The labels of the figure are now typeset with the symbols of the text (they were plain text). The numbers that stand inside the figure had been typed by hand in the program (they agreed with its output); the program now writes them itself. No statement and no number changed |
| written by | the assistant of PROJECT gq (an artificial-intelligence model), for Patrick Lee Nash, Ph.D.; 5 December 2026 |

**References** (for credit; nothing in this document depends on the reader consulting them). J. Bardeen, L. N. Cooper and
J. R. Schrieffer, Phys. Rev. 108, 1175 (1957). J. M. Cornwall, R. Jackiw and E. Tomboulis, Phys. Rev. D 10, 2428 (1974).
J. Hubbard, Phys. Rev. Lett. 3, 77 (1959). W. Kohn and L. J. Sham, Phys. Rev. 140, A1133 (1965). L. N. Oliveira,
E. K. U. Gross and W. Kohn, Phys. Rev. Lett. 60, 2430 (1988). D. T. Son, arXiv:hep-ph/0204199 (2002).

## Appendix A. The programs of this document: complete source code, how to run them, and their complete output

Every number quoted in this document was produced by one of the three programs printed here. Each subsection gives the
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

The commands, given from the top folder of the repository of the project (the folder that contains the folder `code`), in
this order, because the Wolfram program reads the table of the three potentials that the Rust program writes:

```
(cd code/rust/superfluid && cargo run --release)
python3 code/python/superfluid.py
code/scripts/wolfram_run.sh code/wolfram/superfluid.wls
```

The Rust program needs only the Rust standard library; `cargo run --release` compiles it and runs it. The Python program
needs only the Python standard library (version 3.10 or later). The Wolfram program must be started with the script
`wolfram_run.sh`, printed next. As the project requires, it uses the two applications WolframScript and Wolfram of the
folder `/Applications` (the program `wolframscript` of the first, the kernel of the second), and it stops a program that
runs longer than 360 seconds. The Wolfram program checks the kernel itself and refuses to run on any other.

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

### A.2 The three methods in Rust: the program `superfluid`

The program evaluates the integrals by Simpson's rule, split at the Fermi momentum; it solves the gap equation by
bisection (HS), minimizes $V^{\rm CJT}_{\rm eff}$ by golden-section search (CJT) and iterates the Kohn-Sham equations at fixed
density (KS); it also repeats the three computations for the sequence of couplings of Section 5 and writes the table of
the three potentials for the figure. It consists of the two files printed here.

<!-- GQ:FILE code/rust/superfluid/Cargo.toml -->
File `code/rust/superfluid/Cargo.toml`:

```
lines    11
bytes    337
sha256   4967c6743e09074099cc53a9370f0c9fe348371a9f72ef48f70895fc3f9174a5
```

~~~~
[package]
name = "superfluid"
version = "1.0.0"
edition = "2021"
description = "PROJECT gq, items [4],[5]: the spin-zero superfluid of dark spinor pairs by the HS, CJT and KS methods (standard library only)"
publish = false

[dependencies]

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/superfluid/src/main.rs -->
File `code/rust/superfluid/src/main.rs`:

```
lines    298
bytes    12475
sha256   0a1525727e40971ec5933fedcf33699c1c58c32076546d50f5c06a7fd6619a19
```

~~~~
//! superfluid -- PROJECT gq, items [4] and [5]: the condensation of pairs of
//! dark spinors into a spin-zero superfluid, by three methods:
//!   HS  (Hubbard-Stratonovich), CJT (Cornwall-Jackiw-Tomboulis), KS (Kohn-Sham).
//!
//! THE MODEL.  After the first breaking the dark spinor has two members, (+)
//! and (-), each a Dirac particle of mass m_star with two spin states.  At the
//! chemical potential mu_N of dark fermion number, a particle of momentum k
//! has the energy xi_-(k) = eps(k) - mu_N measured from mu_N, and an
//! antiparticle xi_+(k) = eps(k) + mu_N, with eps(k) = sqrt(k^2 + m_star^2).
//! The pair operator K of gq pairs a member (+) of momentum k and spin s with
//! a member (-) of momentum -k and spin -s, the two spin orders with opposite
//! signs (the spin singlet: spin zero, T3 = 0, N_f = 2): two pairs for each k
//! among the particles, and two among the antiparticles.
//! The attraction in this channel (zeugon exchange minus the repulsion of the
//! fermion-number boson) is represented by the reduced pairing interaction
//!     H_pair = -(G_pair/Vol) P^dagger P,   P = sum over k of (c_-k,down^(-) c_k,up^(+) - c_-k,up^(-) c_k,down^(+)),
//! with a coupling G_pair > 0 (dimension 1/mass^2) and momenta |k| <= k_max.
//!
//! HS.  Write H_pair with an auxiliary complex pair field Delta and integrate
//! out the fermions.  Result, relative to Delta = 0 (E_-+ = sqrt(xi_-+^2 + Delta^2)):
//!     V_HS(Delta) = Delta^2/G_pair - 2 Int d^3k/(2 pi)^3 [ (E_- - |xi_-|) + (E_+ - xi_+) ].
//! CJT.  The effective action for the composite (anomalous) propagator, with
//! the two-particle-irreducible part at lowest (Hartree-Fock-Bogoliubov)
//! order, evaluated on a propagator with the trial gap Delta, is the
//! variational energy
//!     V_CJT(Delta) = 2 Int [ xi_-(1 - xi_-/E_-) - (xi_- - |xi_-|) + xi_+(1 - xi_+/E_+) ] - G_pair chi(Delta)^2,
//!     chi(Delta) = Int d^3k/(2 pi)^3 [ Delta/E_- + Delta/E_+ ]   (the anomalous density).
//! KS.  Kohn-Sham scheme for superconductors at FIXED density n_N: a system of
//! non-interacting quasi-particles in a pairing potential Delta_KS and with a
//! chemical potential mu_KS chosen so that the density is n_N; the pairing
//! potential is Delta_KS = -dE_xc/dchi with E_xc = -G_pair chi^2, i.e.
//! Delta_KS = G_pair chi; the two equations are iterated to self-consistency.
//! Its potential is the energy at fixed density,
//!     V_KS(Delta) = [kinetic energy - G_pair chi^2 + mu n_N] at mu = mu(Delta; n_N), minus the same at Delta = 0.
//! All three have the stationarity condition (gap equation)
//!     1/G_pair = Int d^3k/(2 pi)^3 [ 1/E_- + 1/E_+ ],
//! and describe the same state at the stationary point, but differ away from it.
//! Density: n_N = 2 Int d^3k/(2 pi)^3 [ (1 - xi_-/E_-) - (1 - xi_+/E_+) ].
//!
//! STATES.  Ground state: the condensate; its energy density relative to the
//! normal state is V(Delta_0) < 0.  First excited state: one broken pair, two
//! quasi-particles, excitation energy 2 min_k E_-(k); the gap of one
//! quasi-particle is min_k E_-(k) (= Delta_0 when mu_N > m_star).
//! PHASE MODE (item [5]).  For Delta = |Delta| exp(i phi) the kinetic part of
//! the effective Lagrangian of the phase is fixed by the pressure P(mu_N):
//!     L_kin = (1/2)(dn/dmu)(d_t phi/2)^2 - (n_N/(2 mu_N)) (grad phi/2)^2,
//! so the speed of the phase mode is  c_s^2 = n_N / (mu_N dn/dmu).
//!
//! UNITS: k_max = 1.   Int d^3k/(2 pi)^3 = (1/(2 pi^2)) Int_0^1 k^2 dk.
//! NUMERICS: Simpson's rule on [0,k_F] and [k_F,1] separately (the integrands
//! have a kink at the Fermi momentum k_F); bisection for the gap equation;
//! golden-section search for the CJT minimum; damped iteration for KS.
//! BUILD AND RUN (from code/rust/superfluid): cargo run --release
//! OUTPUT: reports/superfluid/results_rust.tsv, recursion_rust.tsv, potentials_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865; // from the first breaking (document S1), units of k_max
const NSIMP: usize = 4000;

/// Int d^3k/(2 pi)^3 f(k) for |k| <= 1, with the interval split at ksplit
fn int3<F: Fn(f64) -> f64>(f: F, ksplit: f64) -> f64 {
    let seg = |a: f64, b: f64| -> f64 {
        if b <= a {
            return 0.0;
        }
        let h = (b - a) / NSIMP as f64;
        let g = |k: f64| k * k * f(k);
        let mut s = g(a) + g(b);
        for i in 1..NSIMP {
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
fn e(xi: f64, d: f64) -> f64 {
    (xi * xi + d * d).sqrt()
}
/// right side of the gap equation
fn gap_rhs(d: f64, mu: f64) -> f64 {
    int3(|k| 1.0 / e(eps(k) - mu, d) + 1.0 / e(eps(k) + mu, d), kf(mu))
}
fn v_hs(d: f64, mu: f64, g: f64) -> f64 {
    d * d / g
        - 2.0 * int3(
            |k| {
                let (xm, xp) = (eps(k) - mu, eps(k) + mu);
                (e(xm, d) - xm.abs()) + (e(xp, d) - xp)
            },
            kf(mu),
        )
}
fn chi(d: f64, mu: f64) -> f64 {
    int3(|k| d / e(eps(k) - mu, d) + d / e(eps(k) + mu, d), kf(mu))
}
/// kinetic energy measured from mu: 2 Int [xi_- (1 - xi_-/E_-) + xi_+ (1 - xi_+/E_+)]
fn kin_abs(d: f64, mu: f64) -> f64 {
    2.0 * int3(
        |k| {
            let (xm, xp) = (eps(k) - mu, eps(k) + mu);
            let a = if d > 0.0 { xm * (1.0 - xm / e(xm, d)) } else { xm - xm.abs() };
            let b = if d > 0.0 { xp * (1.0 - xp / e(xp, d)) } else { 0.0 };
            a + b
        },
        kf(mu),
    )
}
fn v_cjt(d: f64, mu: f64, g: f64) -> f64 {
    kin_abs(d, mu) - kin_abs(0.0, mu) - g * chi(d, mu).powi(2)
}
fn density(d: f64, mu: f64) -> f64 {
    2.0 * int3(
        |k| {
            let (xm, xp) = (eps(k) - mu, eps(k) + mu);
            if d > 0.0 {
                (1.0 - xm / e(xm, d)) - (1.0 - xp / e(xp, d))
            } else if xm < 0.0 {
                2.0
            } else {
                0.0
            }
        },
        kf(mu),
    )
}
/// HS: solve the gap equation by bisection (gap_rhs decreases with Delta)
fn solve_hs(mu: f64, g: f64) -> f64 {
    let (mut lo, mut hi) = (1e-12, 2.0);
    if gap_rhs(lo, mu) < 1.0 / g {
        return 0.0;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if gap_rhs(mid, mu) > 1.0 / g {
            lo = mid
        } else {
            hi = mid
        }
    }
    0.5 * (lo + hi)
}
/// CJT: minimize the variational energy directly (golden section on [0, 1])
fn solve_cjt(mu: f64, g: f64) -> f64 {
    let r = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = (0.0, 1.0);
    let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
    let (mut fc, mut fd) = (v_cjt(c, mu, g), v_cjt(d, mu, g));
    for _ in 0..70 {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - r * (b - a);
            fc = v_cjt(c, mu, g);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + r * (b - a);
            fd = v_cjt(d, mu, g);
        }
    }
    0.5 * (a + b)
}
/// the chemical potential that gives the density n at the gap d
fn mu_of_n(n: f64, d: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.5);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if density(d, mid) < n {
            lo = mid
        } else {
            hi = mid
        }
    }
    0.5 * (lo + hi)
}
/// KS: self-consistent iteration at fixed density; returns (Delta_KS, mu_KS, iterations)
fn solve_ks(n: f64, g: f64) -> (f64, f64, usize) {
    let mut d = 0.05; // starting pairing potential
    let mut mu = mu_of_n(n, d);
    for it in 1..=400 {
        let d_next = 0.5 * d + 0.5 * g * chi(d, mu); // Delta_KS = G chi, with damping
        let mu_next = mu_of_n(n, d_next);
        if (d_next - d).abs() < 1e-11 && (mu_next - mu).abs() < 1e-11 {
            return (d_next, mu_next, it);
        }
        d = d_next;
        mu = mu_next;
        if d < 1e-13 {
            return (0.0, mu, it);
        }
    }
    (d, mu, 400)
}
/// energy at fixed density n, relative to the normal state energy f0 at the same density
fn v_ks(d: f64, n: f64, g: f64, f0: f64) -> f64 {
    let mu = mu_of_n(n, d);
    kin_abs(d, mu) - g * chi(d, mu).powi(2) + mu * n - f0
}

fn main() {
    let mu = 0.6; // chemical potential mu_N in units of k_max  (k_F = 0.4201)
    let g = 12.0; // G_pair in units of 1/k_max^2
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/superfluid/");

    let d_hs = solve_hs(mu, g);
    let d_cjt = solve_cjt(mu, g);
    let n = density(d_hs, mu);
    let (d_ks, mu_ks, iters) = solve_ks(n, g);
    let (e_hs, e_cjt) = (v_hs(d_hs, mu, g), v_cjt(d_cjt, mu, g));
    let f0 = {
        let m0 = mu_of_n(n, 0.0);
        kin_abs(0.0, m0) + m0 * n
    };
    let e_ks = v_ks(d_ks, n, g, f0);
    let qp_gap = (0..=20000).map(|i| e(eps(i as f64 / 20000.0) - mu, d_hs)).fold(f64::INFINITY, f64::min);
    let h = 1e-4;
    let dn = (density(solve_hs(mu + h, g), mu + h) - density(solve_hs(mu - h, g), mu - h)) / (2.0 * h);
    let cs2 = n / (mu * dn);
    let n_normal = 4.0 * kf(mu).powi(3) / (6.0 * PI * PI);

    let rows: Vec<(&str, f64)> = vec![
        ("m_star", M_STAR),
        ("mu_N", mu),
        ("k_F = sqrt(mu_N^2 - m_star^2)", kf(mu)),
        ("G_pair", g),
        ("Delta_0 (HS, gap equation)", d_hs),
        ("Delta_0 (CJT, minimum of the variational energy)", d_cjt),
        ("Delta_0 (KS, self-consistent iteration at fixed density)", d_ks),
        ("mu_KS returned by the KS iteration", mu_ks),
        ("KS iterations", iters as f64),
        ("ground state: V_HS(Delta_0) (condensation energy density)", e_hs),
        ("ground state: V_CJT(Delta_0)", e_cjt),
        ("ground state: V_KS(Delta_0) (fixed density)", e_ks),
        ("quasi-particle gap min_k E_-(k)", qp_gap),
        ("first excited state (one broken pair): 2 min_k E_-", 2.0 * qp_gap),
        ("density n_N in the superfluid", n),
        ("density of the normal state at the same mu_N", n_normal),
        ("dn/dmu", dn),
        ("phase stiffness in time (1/8) dn/dmu", dn / 8.0),
        ("phase stiffness in space n/(8 mu)", n / (8.0 * mu)),
        ("c_s^2 = n/(mu dn/dmu)", cs2),
        ("c_s", cs2.sqrt()),
        ("check |Delta_HS - Delta_CJT|", (d_hs - d_cjt).abs()),
        ("check |Delta_HS - Delta_KS|", (d_hs - d_ks).abs()),
        ("check |mu_KS - mu_N|", (mu_ks - mu).abs()),
        ("check |V_HS - V_CJT| at the minimum", (e_hs - e_cjt).abs()),
    ];
    let mut out = String::from("quantity\tvalue\n");
    for (k, v) in &rows {
        println!("{:62} {:.10}", k, v);
        let _ = writeln!(out, "{}\t{:.10e}", k, v);
    }
    let ok = d_hs > 1e-3
        && (d_hs - d_cjt).abs() < 1e-6
        && (d_hs - d_ks).abs() < 1e-6
        && (mu_ks - mu).abs() < 1e-6
        && (e_hs - e_cjt).abs() < 1e-9
        && e_hs < 0.0
        && e_ks < 0.0
        && cs2 > 0.0
        && cs2 < 1.0;
    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(out, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{root}results_rust.tsv"), out).expect("write");

    // the recursion over the potential: raise G_pair until all three methods give a resolved superfluid
    let mut rec = String::from("G_pair\tDelta_HS\tDelta_CJT\tDelta_KS\tall_three_above_1e-4\n");
    for gg in [0.5, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0] {
        let a = solve_hs(mu, gg);
        let b = solve_cjt(mu, gg);
        let (c, _, _) = solve_ks(density(a, mu), gg);
        let all = a > 1e-4 && b > 1e-4 && c > 1e-4;
        println!("G_pair = {:5.1}: Delta HS {:.6e}  CJT {:.6e}  KS {:.6e}  all three above 1e-4: {}", gg, a, b, c, all);
        let _ = writeln!(rec, "{}\t{:.8e}\t{:.8e}\t{:.8e}\t{}", gg, a, b, c, if all { 1 } else { 0 });
    }
    std::fs::write(format!("{root}recursion_rust.tsv"), rec).expect("write");

    let mut pot = String::from("Delta\tV_HS\tV_CJT\tV_KS\n");
    for i in 0..=60 {
        let d = i as f64 * 0.005;
        let _ = writeln!(pot, "{:.4}\t{:.8e}\t{:.8e}\t{:.8e}", d, v_hs(d, mu, g), v_cjt(d, mu, g), v_ks(d, n, g, f0));
    }
    std::fs::write(format!("{root}potentials_rust.tsv"), pot).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN superfluid_rust -->
Execution record of the program `superfluid_rust`:

```
program         superfluid_rust
language        Rust
command         cd code/rust/superfluid && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T09:03:47Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    33
output sha256   07b0ee95a1249d1c4acf167e05d5c5550eb97036e01ad16ed8a88a0d62df7d1a
```

Complete output of this execution (standard output and error output):

~~~~
m_star                                                         0.4283452879
mu_N                                                           0.6000000000
k_F = sqrt(mu_N^2 - m_star^2)                                  0.4201432070
G_pair                                                         12.0000000000
Delta_0 (HS, gap equation)                                     0.0943713398
Delta_0 (CJT, minimum of the variational energy)               0.0943713427
Delta_0 (KS, self-consistent iteration at fixed density)       0.0943713398
mu_KS returned by the KS iteration                             0.6000000000
KS iterations                                                  90.0000000000
ground state: V_HS(Delta_0) (condensation energy density)      -0.0001153706
ground state: V_CJT(Delta_0)                                   -0.0001153706
ground state: V_KS(Delta_0) (fixed density)                    -0.0001532757
quasi-particle gap min_k E_-(k)                                0.0943713399
first excited state (one broken pair): 2 min_k E_-             0.1887426799
density n_N in the superfluid                                  0.0070383618
density of the normal state at the same mu_N                   0.0050095767
dn/dmu                                                         0.0706931892
phase stiffness in time (1/8) dn/dmu                           0.0088366487
phase stiffness in space n/(8 mu)                              0.0014663254
c_s^2 = n/(mu dn/dmu)                                          0.1659368188
c_s                                                            0.4073534323
check |Delta_HS - Delta_CJT|                                   0.0000000029
check |Delta_HS - Delta_KS|                                    0.0000000000
check |mu_KS - mu_N|                                           0.0000000000
check |V_HS - V_CJT| at the minimum                            0.0000000000
ALL CHECKS PASS: true
G_pair =   0.5: Delta HS 4.296194e-7  CJT 4.274596e-7  KS 4.296270e-7  all three above 1e-4: false
G_pair =   2.0: Delta HS 3.176164e-6  CJT 3.173928e-6  KS 3.176193e-6  all three above 1e-4: false
G_pair =   4.0: Delta HS 1.403268e-4  CJT 1.403291e-4  KS 1.403270e-4  all three above 1e-4: true
G_pair =   6.0: Delta HS 3.675402e-3  CJT 3.675399e-3  KS 3.675402e-3  all three above 1e-4: true
G_pair =   8.0: Delta HS 1.875862e-2  CJT 1.875862e-2  KS 1.875862e-2  all three above 1e-4: true
G_pair =  10.0: Delta HS 4.965596e-2  CJT 4.965596e-2  KS 4.965596e-2  all three above 1e-4: true
G_pair =  12.0: Delta HS 9.437134e-2  CJT 9.437134e-2  KS 9.437134e-2  all three above 1e-4: true
~~~~
<!-- GQ:END -->

### A.3 An independent computation in Python: the program `superfluid.py`

Gauss-Legendre quadrature, and a direct minimization of $V^{\rm HS}_{\rm eff}$ (not a root of the gap equation).

<!-- GQ:FILE code/python/superfluid.py -->
File `code/python/superfluid.py`:

```
lines    121
bytes    4372
sha256   3bccfefb309d7b3af7ef1af6e45d10a7dea74955ca0fd13e04465004b531f320
```

~~~~
#!/usr/bin/env python3
"""
superfluid.py -- PROJECT gq, items [4],[5]: independent check of the Rust
program "superfluid" (the spin-zero superfluid of pairs of dark spinors).

MODEL (as in the Rust program; units k_max = 1).  Two members (+), (-) of mass
m_star, chemical potential mu_N, eps(k) = sqrt(k^2 + m_star^2),
xi_-+ = eps -+ mu_N, E_-+ = sqrt(xi_-+^2 + Delta^2), pairing coupling G_pair:
    gap equation   1/G_pair = I[1/E_- + 1/E_+],   I[f] = (1/(2 pi^2)) Int_0^1 k^2 f(k) dk
    V_HS(Delta)  = Delta^2/G_pair - 2 I[(E_- - |xi_-|) + (E_+ - xi_+)]
    n_N          = 2 I[(1 - xi_-/E_-) - (1 - xi_+/E_+)]
    c_s^2        = n_N / (mu_N dn/dmu)
METHOD (different from the Rust program on purpose): Gauss-Legendre quadrature
(96 nodes on each side of the Fermi momentum); the gap is found by minimizing
V_HS with a golden-section search (the Rust program solves the gap equation by
bisection); the gap equation is then evaluated as a check.
USE:    python3 code/python/superfluid.py        (standard library only)
OUTPUT: reports/superfluid/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

M_STAR, MU, G = 0.428345287865, 0.6, 12.0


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


XS, WS = gauss_legendre(96)


def integral3(f, mu):
    """(1/(2 pi^2)) Int_0^1 k^2 f(k) dk, split at the Fermi momentum."""
    kf = math.sqrt(max(mu * mu - M_STAR ** 2, 0.0))
    total = 0.0
    for a, b in ((0.0, kf), (kf, 1.0)):
        if b > a:
            half, mid = 0.5 * (b - a), 0.5 * (a + b)
            total += half * sum(w * (mid + half * x) ** 2 * f(mid + half * x) for x, w in zip(XS, WS))
    return total / (2.0 * math.pi ** 2)


def eps(k):
    return math.hypot(k, M_STAR)


def v_hs(d, mu):
    return d * d / G - 2.0 * integral3(
        lambda k: (math.hypot(eps(k) - mu, d) - abs(eps(k) - mu)) + (math.hypot(eps(k) + mu, d) - (eps(k) + mu)), mu)


def gap_rhs(d, mu):
    return integral3(lambda k: 1.0 / math.hypot(eps(k) - mu, d) + 1.0 / math.hypot(eps(k) + mu, d), mu)


def density(d, mu):
    return 2.0 * integral3(
        lambda k: (1 - (eps(k) - mu) / math.hypot(eps(k) - mu, d)) - (1 - (eps(k) + mu) / math.hypot(eps(k) + mu, d)), mu)


def golden_min(f, a, b):
    r = (math.sqrt(5.0) - 1.0) / 2.0
    c, d = b - r * (b - a), a + r * (b - a)
    for _ in range(120):
        if f(c) < f(d):
            b, d = d, c
            c = b - r * (b - a)
        else:
            a, c = c, d
            d = a + r * (b - a)
    return 0.5 * (a + b)


def gap(mu):
    return golden_min(lambda d: v_hs(d, mu), 1e-3, 0.5)


def main():
    d0 = gap(MU)
    n = density(d0, MU)
    h = 1e-3
    dn = (density(gap(MU + h), MU + h) - density(gap(MU - h), MU - h)) / (2 * h)
    cs2 = n / (MU * dn)
    res = 1.0 / G - gap_rhs(d0, MU)
    rows = [("Delta_0 (minimum of V_HS)", d0), ("V_HS(Delta_0)", v_hs(d0, MU)), ("first excited state 2 Delta_0", 2 * d0),
            ("density n_N", n), ("dn/dmu", dn), ("c_s^2", cs2), ("c_s", math.sqrt(cs2)),
            ("check: residual of the gap equation at the minimum", res)]
    # comparison with the values printed by the Rust program
    ok = (abs(res) < 1e-6 and abs(d0 - 0.0943713398) < 1e-6 and abs(v_hs(d0, MU) + 1.153706e-4) < 1e-9
          and abs(cs2 - 0.16593682) < 1e-4)
    out = Path(__file__).resolve().parents[2] / "reports" / "superfluid" / "results_python.tsv"
    with open(out, "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:55s} {v:.10f}")
            fh.write(f"{k}\t{v:.10e}\n")
        fh.write(f"agrees with the Rust values (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN superfluid_python -->
Execution record of the program `superfluid_python`:

```
program         superfluid_python
language        Python
command         timeout -k 10 360 python3 code/python/superfluid.py
started (UTC)   2026-12-05T09:03:48Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    9
output sha256   6da3fd8a029c1c3eefee23d9e006ac8253d838d3eb717cc9ac3477f346cbecfc
```

Complete output of this execution (standard output and error output):

~~~~
Delta_0 (minimum of V_HS)                               0.0943713424
V_HS(Delta_0)                                           -0.0001153706
first excited state 2 Delta_0                           0.1887426848
density n_N                                             0.0070383618
dn/dmu                                                  0.0706929728
c_s^2                                                   0.1659373286
c_s                                                     0.4073540581
check: residual of the gap equation at the minimum      0.0000000007
AGREES WITH THE RUST PROGRAM: True
~~~~
<!-- GQ:END -->

### A.4 The Wolfram program `superfluid.wls`, and the figure

Adaptive numerical integration, a root of the gap equation and a minimum of $V^{\rm CJT}_{\rm eff}$; the program compares its
values of $V^{\rm HS}_{\rm eff}$ and $V^{\rm CJT}_{\rm eff}$ with the table of the Rust program and draws the figure of Section 4.

<!-- GQ:FILE code/wolfram/superfluid.wls -->
File `code/wolfram/superfluid.wls`:

```
lines    61
bytes    5810
sha256   51bc23f8db9722b93a3cfb16f338d984e0cb07397243f93b0c73a5ee6659db2e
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
   superfluid.wls -- PROJECT gq, items [4],[5]: third, independent computation
   of the spin-zero superfluid of pairs of dark spinors, and the figure of the
   three effective potentials V_HS, V_CJT, V_KS.

   MODEL (units k_max = 1): eps(k) = Sqrt[k^2 + mstar^2]; xi-+ = eps -+ mu;
   E-+ = Sqrt[xi-+^2 + Delta^2];  I[f] = (1/(2 Pi^2)) Int_0^1 k^2 f dk;
     gap equation  1/G = I[1/E- + 1/E+];
     V_HS(Delta) = Delta^2/G - 2 I[(E- - |xi-|) + (E+ - xi+)];
     V_CJT(Delta) = 2 I[xi-(1 - xi-/E-) - (xi- - |xi-|) + xi+(1 - xi+/E+)] - G chi^2,
     chi = I[Delta/E- + Delta/E+];   n = 2 I[(1 - xi-/E-) - (1 - xi+/E+)].
   METHOD: NIntegrate with the Fermi momentum given as a break point; FindRoot
   on the gap equation; FindMinimum on V_CJT (an independent route to Delta_0).
   The KS curve of the figure is read from the table written by the Rust
   program (reports/superfluid/potentials_rust.tsv); the HS and CJT curves are
   computed here and compared with that table.
   RUN: code/scripts/wolfram_run.sh code/wolfram/superfluid.wls   (from the top folder of the repository)
   OUTPUT: reports/superfluid/results_wolfram.tsv; figures/fig_superfluid_potentials.pdf, .png
   =========================================================================== *)
mstar = 0.428345287865; mu = 0.6; g = 12.; kF = Sqrt[mu^2 - mstar^2];
eps[k_] := Sqrt[k^2 + mstar^2];
int[f_] := NIntegrate[k^2 f[k], {k, 0, kF, 1}, PrecisionGoal -> 11, AccuracyGoal -> 14, MaxRecursion -> 30]/(2 Pi^2);
En[x_, d_] := Sqrt[x^2 + d^2];
gapRhs[d_?NumericQ] := int[Function[k, 1/En[eps[k] - mu, d] + 1/En[eps[k] + mu, d]]];
vHS[d_?NumericQ] := d^2/g - 2 int[Function[k, (En[eps[k] - mu, d] - Abs[eps[k] - mu]) + (En[eps[k] + mu, d] - (eps[k] + mu))]];
chi[d_?NumericQ] := int[Function[k, d/En[eps[k] - mu, d] + d/En[eps[k] + mu, d]]];
vCJT[d_?NumericQ] := 2 int[Function[k, With[{xm = eps[k] - mu, xp = eps[k] + mu},
      xm (1 - xm/En[xm, d]) - (xm - Abs[xm]) + xp (1 - xp/En[xp, d])]]] - g chi[d]^2;
dens[d_?NumericQ] := 2 int[Function[k, (1 - (eps[k] - mu)/En[eps[k] - mu, d]) - (1 - (eps[k] + mu)/En[eps[k] + mu, d])]];
d0 = dd /. FindRoot[gapRhs[dd] == 1/g, {dd, 0.08, 0.12}];
d0cjt = dd /. Last[FindMinimum[vCJT[dd], {dd, 0.08, 0.05, 0.15}]];
rows = {{"Delta_0 (gap equation)", d0}, {"Delta_0 (minimum of V_CJT)", d0cjt}, {"V_HS(Delta_0)", vHS[d0]}, {"V_CJT(Delta_0)", vCJT[d0]},
   {"first excited state 2 Delta_0", 2 d0}, {"density n_N", dens[d0]}};
Scan[Print[StringPadRight[#[[1]], 34], ToString[#[[2]], InputForm]] &, rows];
tab = Select[Import["reports/superfluid/potentials_rust.tsv", "TSV"], Length[#] == 4 && VectorQ[#, NumericQ] &];   (* numeric rows only *)
maxDiff = Max[Table[Max[Abs[vHS[t[[1]]] - t[[2]]], Abs[If[t[[1]] > 0, vCJT[t[[1]]], 0] - t[[3]]]], {t, tab[[1 ;; ;; 6]]}]];
Print["largest difference from the Rust table of V_HS and V_CJT: ", ToString[maxDiff, InputForm]];
ok = Abs[d0 - 0.0943713398] < 10^-7 && Abs[d0cjt - d0] < 10^-5 && Abs[vHS[d0] + 1.153706*^-4] < 10^-9 && maxDiff < 10^-8;
Print["AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/superfluid/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"largest difference from the Rust table", ToString[maxDiff, InputForm]}, {"agrees with the Rust values (1 = yes)", If[ok, 1, 0]}}], "TSV"];
(* the labels of the figure are typeset with the symbols of the project: k_max in sans-serif, italic letters with roman labels *)
it[s_] := Style[s, Italic]; kmaxS = Subscript[Style["k", FontFamily -> "Helvetica"], "max"];
fig = ListLinePlot[{Transpose[{tab[[All, 1]], 10^4 tab[[All, 2]]}], Transpose[{tab[[All, 1]], 10^4 tab[[All, 3]]}], Transpose[{tab[[All, 1]], 10^4 tab[[All, 4]]}]},
   PlotStyle -> {Directive[RGBColor[0, 0.447, 0.698], AbsoluteThickness[2]], Directive[RGBColor[0.835, 0.369, 0], AbsoluteThickness[2], Dashed],
     Directive[RGBColor[0, 0.62, 0.451], AbsoluteThickness[2], DotDashed]},
   Frame -> True, FrameLabel -> {Row[{"pair field  |", "\[CapitalDelta]", "| / ", kmaxS}], Row[{Superscript["10", "4"], " ", Subscript[it["V"], "eff"], "(|", "\[CapitalDelta]", "|) / ", Superscript[kmaxS, "4"]}]},
   PlotRange -> {{0, 0.3}, {-2.5, 6}}, LabelStyle -> Directive[Black, 13], ImageSize -> 520,
   PlotLegends -> Placed[LineLegend[{Row[{"HS (fixed ", Subscript["\[Mu]", "N"], ")"}], Row[{"CJT (fixed ", Subscript["\[Mu]", "N"], ")"}], Row[{"KS (fixed density ", Subscript[it["n"], "N"], ")"}]}, LabelStyle -> 12], {0.3, 0.8}],
   Epilog -> {Black, PointSize[0.016], Point[{d0, 10^4 vHS[d0]}], Text[Style[Row[{"HS and CJT stationary point |", "\[CapitalDelta]", "| = ", ToString[NumberForm[d0, {3, 4}]], " ", kmaxS}], 11], {0.19, -2.1}]},
   PlotLabel -> Style[Row[{"Effective potentials of the pair field (", Subscript[it["G"], "pair"], " = 12/", Superscript[kmaxS, "2"], ", ", Subscript["\[Mu]", "N"], " = 0.6 ", kmaxS, ")"}], 12, Black]];
Export["figures/fig_superfluid_potentials.pdf", fig];
Export["figures/fig_superfluid_potentials.png", fig, ImageResolution -> 200];
Print["written figures/fig_superfluid_potentials.pdf and .png"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN superfluid_wolfram -->
Execution record of the program `superfluid_wolfram`:

```
program         superfluid_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/superfluid.wls
started (UTC)   2026-12-05T09:03:48Z
run time        4 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    11
output sha256   c9134e1f7cb57cb7571cb96e91d43a65d8c7714c835d0ff19c684234abf42d29
```

Complete output of this execution (standard output and error output):

~~~~
Delta_0 (gap equation)            0.0943713398272915
Delta_0 (minimum of V_CJT)        0.09437132809695882
V_HS(Delta_0)                     -0.00011537061124978901
V_CJT(Delta_0)                    -0.00011537061124979194
first excited state 2 Delta_0     0.188742679654583
density n_N                       0.007038361759118488
largest difference from the Rust table of V_HS and V_CJT: 3.784471217307961*^-12
AGREES WITH THE RUST PROGRAM: True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_superfluid_potentials.pdf and .png
~~~~
<!-- GQ:END -->
