# The condensation of dark spinor pairs into a spin-zero superfluid, by the methods of Hubbard-Stratonovich, Cornwall-Jackiw-Tomboulis and Kohn-Sham
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 7

## 0. What this document is

This document answers item [4] and the first part of item [5] of the task of PROJECT gq. It describes how pairs of dark
spinors (one member of each kind, the pair that the zeugon attracts) condense into a superfluid whose order parameter has spin zero; it does so by three
methods and shows by three independent programs that the three methods give the same ground state, the same first
excited state and the same gap; it defines an effective Lagrangian for each method and splits it into a kinetic and a
potential part. The forces that hold a pair together enter this document through one number, the coupling of the
model of Section 2. Section 5.1 states what the potential of the dark spinor itself contributes to that number; the
statement that stood there until version 4 was false, and version 5 corrects it. A sentence that version 5 wrote in
its place, that at low density the forces of the model select the pair of this document, is false as well: a pair of
spin one is bound more strongly; version 6 corrects that. Version 7 adds what the same forces do in the states with
orbital angular momentum (the sixth consequence of Section 5.1). Section 8 says plainly what is established and what is not. Every symbol used is defined in Section 1,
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
${\rm U}(1)_{\rm N}$, with the coupling $g_{\rm N}$, repels them; the net force is attractive when $g_{\rm N}<g_{\rm I}/2$. (These are the
forces of the two massless gauge bosons, which act at every distance. Two more forces act between two dark spinors at short
distance: that of the potential of the dark spinor itself and that of the two gauge bosons of dark isospin which
the first breaking makes massive. Section 5.1 is about them.) In this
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
| $\tau_1$, $\tau_2$ | the Pauli matrices $\begin{pmatrix}0&1\\1&0\end{pmatrix}$ and $\begin{pmatrix}0&-i\\i&0\end{pmatrix}$ acting on the dark-isospin label; $\tau_\iota$ with $\iota=1,2,3$ is any of the three |
| $\gamma^0_{\rm LL}$, $\gamma^{\rm ch}_{\rm LL}$ | two of the $4\times4$ Dirac matrices of the project, in blocks of $2\times2$ matrices: $\gamma^0_{\rm LL}=\begin{pmatrix}0&1\\1&0\end{pmatrix}$, and the *chirality matrix* $\gamma^{\rm ch}_{\rm LL}={\rm diag}(-1,-1,1,1)$; they anticommute. A bar over a spinor field means its Hermitian conjugate times $\gamma^0_{\rm LL}$: $\bar{\hat\Psi}_{\rm ds}=\hat\Psi_{\rm ds}^\dagger\gamma^0_{\rm LL}$, and the same for $\hat\Psi_\star$ (Section 5.1 only) |
| $\mathsf E_{\rm LL}$ | the matrix $\begin{pmatrix}0&1\\-1&0\end{pmatrix}$ |
| $\mathsf{Sing}$ | the pairing matrix, the $4\times4$ matrix $-{\rm diag}(\mathsf E_{\rm LL},\mathsf E_{\rm LL})$ acting on the Dirac index; it is antisymmetric, and $\psi^{\mathsf T}\mathsf{Sing}\,\psi'$ is unchanged by Lorentz transformations of two Dirac spinors $\psi$, $\psi'$ |
| $\hat{\mathcal K}$ | the pair operator of the dark spinor (Section 2) |
| $\hat c^{(\pm)}_{\vec k,s}$ | the operator that removes a particle of the member $(\pm)$ with momentum $\vec k$ and spin component $s=\pm\tfrac12$; a dagger marks the operator that adds it |
| $g_{\rm I}$, $g_{\rm N}$, $G_{\rm P}$ | the gauge couplings of dark isospin and of dark fermion number; the quartic coupling of the self-interaction that causes the first breaking |
| $m_\star$ | their common mass after the first breaking; here $m_\star=0.428345\,\mathsf k_{\max}$ |
| $V_{\rm ds}$, $m_{\rm ds}$, $\upsilon_\star$ | the potential of the dark spinor (Section 5.1); its mass parameter, $0.05\,\mathsf k_{\max}$ in the benchmark; the value of the order parameter of the first breaking, with $m_\star^2=m_{\rm ds}^2+\upsilon_\star^2$ |
| $\theta_\star$ | the *mixing angle* of the first breaking: $\cos\theta_\star=m_{\rm ds}/m_\star$, $\sin\theta_\star=\upsilon_\star/m_\star$; for the benchmark $\cos^2\theta_\star=0.0025/0.183480=0.013625$ and $\sin^2\theta_\star=0.986375$ |
| $\hat\Psi_\star$ | the dark spinor in the *mass basis*: the field, obtained from $\hat\Psi_{\rm ds}$ by a rotation (Section 5.1), whose mass matrix is the number $m_\star$; the particles of this document are its quanta |
| $\vec k'$, $k'$ | a second momentum and its magnitude |
| $\mathsf Q$, $\mathsf Q_{(1)}$, $\mathsf Q_{(2)}$ | an $8\times8$ matrix that stands between $\hat\Psi_\star^\dagger$ and $\hat\Psi_\star$ in a density; the same matrix acting on the first and on the second of two particles (Section 5.1) |
| $\vec r$, $\delta^3(\vec r)$ | the vector from one particle to another; the delta function of that vector, which stands for a force of zero range |
| $\vert\vec k\rangle$, $\vert0\rangle$ | the normalized state of one pair with the member $(+)$ at the momentum $\vec k$ and the member $(-)$ at $-\vec k$; the state without particles (Section 5.1) |
| $G^{\rm ds}_{\rm pair}$, $G^{\rm ds}_{\rm like}$ | the coupling that the potential $V_{\rm ds}$ itself provides, in the convention of $G_{\rm pair}$, to the pair of this document and to a pair of two like members (Section 5.1) |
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
$\vert\Delta\vert$, and the sign can be moved into the definition of one of the operators.) All the forces between a member $(+)$ and a member $(-)$ in this state (the zeugon, which attracts them; the boson of
dark fermion number, which repels them; the two heavy bosons of dark isospin; and the potential of the dark spinor
itself, Section 5.1) are represented in this document by one term, the *reduced
pairing interaction*
$$\hat H=\sum_{\vec k,s,\pm}\xi^-_k\,\hat c^{(\pm)\dagger}_{\vec k,s}\hat c^{(\pm)}_{\vec k,s}+(\text{antiparticles with }\xi^+_k)-\frac{G_{\rm pair}}{{\rm Vol}}\hat P^\dagger\hat P,\qquad G_{\rm pair}>0 ,$$
with momenta up to $\mathsf k_{\max}$. This is the model of Bardeen, Cooper and Schrieffer for the pair channel of gq.
$G_{\rm pair}$ is a parameter of this document: the total coupling in this channel, taken to be the same for all momenta.
It is not derived from the forces of the model here; Section 5.1 gives the part that the potential contributes, and
Section 8 lists what is missing.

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

The task prescribes that the potential of the dark spinor be changed step by step until all three methods give a
superfluid. In this document the change is the reduced pairing interaction of Section 2, and its strength $G_{\rm pair}$
was raised step by step:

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
$G_{\rm pair}=0$ is not a run of the program: without any attraction in the pair channel the gap equation has only the
solution zero. $G_{\rm pair}=12/\mathsf k_{\max}^2$ is the benchmark.

### 5.1 What the potential of the dark spinor itself does in the pair channels (corrected in version 5)

Versions 1 to 4 of this document said at this place that the potential $V_{\rm ds}$ of the dark spinor "has no attraction
in the pair channel: with it alone $G_{\rm pair}=0$". That sentence had been written without a computation, and it is
false. What follows is the computation.

**The potential after the first breaking.** The potential of the dark spinor is
$$V_{\rm ds}=m_{\rm ds}\,\bar{\hat\Psi}_{\rm ds}\hat\Psi_{\rm ds}-\frac{G_{\rm P}}{2}\sum_{\iota=1}^{3}\Big(\bar{\hat\Psi}_{\rm ds}\,i\gamma^{\rm ch}_{\rm LL}\tau_\iota\,\hat\Psi_{\rm ds}\Big)^2 ,$$
a mass term and a term of fourth order in the field (the matrices act on the eight components as $\gamma^{\rm ch}_{\rm LL}\otimes\tau_\iota$).
The first breaking gives the dark spinor the mass matrix $m_{\rm ds}+i\upsilon_\star\gamma^{\rm ch}_{\rm LL}\otimes\tau_3$. The field $\hat\Psi_\star$ defined by
$$\hat\Psi_{\rm ds}=\exp\!\big(-\tfrac i2\,\theta_\star\,\gamma^{\rm ch}_{\rm LL}\otimes\tau_3\big)\,\hat\Psi_\star$$
has the ordinary mass $m_\star$, and the particles of Section 2 are its quanta. Written with it, the term of fourth order is
(check F1 of the Wolfram program of Appendix A.5)
$$-\frac{G_{\rm P}}{2}\Big[\big(\bar{\hat\Psi}_\star\,i\gamma^{\rm ch}_{\rm LL}\tau_1\,\hat\Psi_\star\big)^2+\big(\bar{\hat\Psi}_\star\,i\gamma^{\rm ch}_{\rm LL}\tau_2\,\hat\Psi_\star\big)^2+\big(\bar{\hat\Psi}_\star\,(\cos\theta_\star\,i\gamma^{\rm ch}_{\rm LL}\tau_3+\sin\theta_\star)\,\hat\Psi_\star\big)^2\Big].$$
The third density has acquired a part without any matrix: $\sin\theta_\star\,\bar{\hat\Psi}_\star\hat\Psi_\star$, which for slow particles is $\sin\theta_\star$
times their number density.

**A term of fourth order is a force between two particles.** A term $-\tfrac12G_{\rm P}\,(\hat\Psi_\star^\dagger\mathsf Q\,\hat\Psi_\star)^2$ of the energy density,
with an $8\times8$ matrix $\mathsf Q$, is a force of zero range between two dark spinors at the distance $\vec r$: the potential
$-G_{\rm P}\,\mathsf Q_{(1)}\mathsf Q_{(2)}\,\delta^3(\vec r)$, in which $\mathsf Q_{(1)}$ acts on the eight internal components of the first particle and $\mathsf Q_{(2)}$ on those of
the second. Here $\mathsf Q=\gamma^0_{\rm LL}$ times one of the three matrices in the round brackets above.

**Its matrix element between two pairs.** Let $\vert\vec k\rangle$ be the normalized state of one pair of this document with the
member $(+)$ at the momentum $\vec k$ and the member $(-)$ at $-\vec k$ (the state that the pair operator $\hat{\mathcal K}$ creates in
these two momenta), and let the *matrix element* of a force be Vol times its matrix element between $\vert\vec k\rangle$ and
$\vert\vec k'\rangle$. Because the two particles are identical fermions, it is the difference of a *direct* term, in which each
particle keeps its kind, and an *exchange* term, in which the two particles are interchanged in the final state. The
density with $\tau_3$ and the density without a matrix contribute to the direct term; the densities with $\tau_1$ and $\tau_2$, which turn a
member $(+)$ into a member $(-)$, contribute to the exchange term. The reduced pairing interaction of Section 2 has the
matrix element $-2G_{\rm pair}$ (with $\vert0\rangle$ the state without particles, each pair state is $\hat P^\dagger\vert0\rangle/\sqrt2$ restricted to its
momenta, and $\hat P$ applied to it gives $\sqrt2\,\vert0\rangle$). A force therefore acts like a coupling equal to minus one half of its
matrix element. For a pair of two like members the pair states at $\vec k$ and at $-\vec k$ are one and the same state (check
F2), the sum over the pair states runs over half of the momenta, and the coupling is minus one quarter of the matrix
element.

**The result.**
$$G^{\rm ds}_{\rm pair}(\vec k,\vec k')=\frac{G_{\rm P}}{4}\Big[(1+2\sin^2\theta_\star)\frac{m_\star^2}{\epsilon_k\epsilon_{k'}}-1-\frac{3\,\vec k\cdot\vec k'}{\epsilon_k\epsilon_{k'}}\Big],\qquad
G^{\rm ds}_{\rm like}(k,k')=\frac{G_{\rm P}}{4}\Big[\sin^2\theta_\star-\cos^2\theta_\star+\frac{m_\star^2}{\epsilon_k\epsilon_{k'}}\Big].$$
Three programs obtain these formulas by three routes: exact algebra with symbols (checks F3 and F4 of the Wolfram
program); numbers with explicit spinors and two-particle states at 2000 random momenta, masses and mixing angles (checks
N2 and N3 of the Rust program `pair_forces`); and numbers from the anticommutation rules of the fermion operators
alone, in which no sign and no factor is put in by hand (checks Q1 and Q2 of the Python program `pair_forces.py`). The
pair field of this document does not depend on the direction of $\vec k$, so only the average of $G^{\rm ds}_{\rm pair}$ over the
directions enters, and in it the last term drops out. For the benchmark ($G_{\rm P}=30$, $\mu_{\rm N}=0.6$, $\mathsf k_{\rm F}=0.420143$, in
units of $\mathsf k_{\max}$; numbers printed by the Rust program):

| | slow particles | at the Fermi surface ($k=k'=\mathsf k_{\rm F}$) | at the cutoff ($k=k'=\mathsf k_{\max}$) |
|:--|:--|:--|:--|
| $G^{\rm ds}_{\rm pair}\,\mathsf k_{\max}^2$ (the pair of this document) | 14.7956 | 3.8633 | $-4.0434$ |
| $G^{\rm ds}_{\rm like}\,\mathsf k_{\max}^2$ (two like members) | 14.7956 | 11.1181 | 8.4584 |

Positive numbers mean attraction. **Reading the table.** For slow particles only the density without a matrix
survives: the contact attraction $-G_{\rm P}\sin^2\theta_\star\,\delta^3(\vec r)$ between any two dark spinors, that is, the coupling
$\tfrac12G_{\rm P}\sin^2\theta_\star=14.7956$ in every pair channel (check F7). For fast particles the densities with $\gamma^{\rm ch}_{\rm LL}$ act as well. In
the pair of this document the two with $\tau_1$ and $\tau_2$ repel, through the exchange term; this is why the first row falls
below the second as the momentum grows, and changes sign at $k=k'=\sqrt2\,\sin\theta_\star\,m_\star=0.6016\,\mathsf k_{\max}$.

**What this means for this document.**

1. *The numbers of this document are not affected.* They are computed for the model of Section 2, whose coupling is
   a parameter. No program used the false sentence.
2. *The coupling of the model is the total coupling of the pair channel,* and the potential itself contributes to it:
   3.8633 at the Fermi surface of the benchmark, where the model takes the total $G_{\rm pair}$ to be 12.
3. *At the density of the benchmark the potential attracts two like members more strongly (11.1181) than the pair of
   this document (3.8633).* A pair of two like members carries the charge of the zeugon; a condensate of such
   pairs would give the zeugon a mass. That the pair of this document is the one that condenses is therefore an
   assumption of the model at this density, and the forces of the model as far as they are computed speak against
   it: the two couplings differ by 7.2548, the zeugon adds its own coupling to the one and takes the same amount
   from the other (the two like members have charges of the same sign; check F5), so it would have to provide 3.63
   or more; and the two heavy gauge bosons of dark isospin act against the pair of this document and not against the
   like pairs (check F6).
4. *For slow particles, that is, at low density, the potential does not distinguish the three pairs of spin zero,* and
   among them the zeugon decides: it attracts the pair of this document and repels the like pairs.
5. *But the pair of this document is not the pair that the forces of the model bind most strongly at low density
   (corrected in version 6).* Version 5 said at this place: "At low density the forces of the model select exactly
   the pair that this document describes." That sentence had been written after a comparison of the three pairs of
   spin zero only, and it is false. A member $(+)$ and a member $(-)$ without orbital angular momentum have four
   spin states: the state of spin zero, which is the pair of this document, and three states of spin one. (Two like
   members have the state of spin zero only, by the exclusion principle.) Three programs computed the forces in all
   four (Appendix A.6). For slow particles the potential gives the same contact attraction in all four (check W3 of
   the Wolfram program of that appendix), and the zeugon attracts equally in all four (check W4). The two heavy
   gauge bosons of dark isospin do not: up to the distance of their range they repel the pair of spin zero with the
   strength $2(1+\sin^2\theta_\star)=3.9727$ in units of the zeugon's attraction, and the pair of spin one with the strength
   $\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star=1.2879$; their repulsion of zero range is three times weaker in the states of spin one; and
   in the states of spin one they add a tensor force, a force that depends on the directions of the two spins
   relative to the line that joins the particles and that has the average zero in a state without orbital angular
   momentum (checks W5 to W8). The difference of the two strengths is $2+\tfrac23\sin^2\theta_\star+2\cos^2\theta_\star$, positive for every
   mixing angle. So for every wave function without orbital angular momentum the energy is lower in the state of
   spin one than in the state of spin zero, and among the states without orbital angular momentum the lowest state of
   two slow dark spinors is a pair of spin one.
   *That the pair of this document, of spin zero, is the pair that condenses is therefore an assumption of the model
   at low density as well as at the density of the benchmark.*
6. *States with orbital angular momentum (added in version 7).* In a state that changes its sign when the two
   particles exchange their places, as every state with odd orbital angular momentum does, the force of the heavy
   bosons has the opposite sign, because it is an exchange force (check J4 confirms this with the fermion operators
   themselves). In the state of spin one with the orbital angular momentum one and the total angular momentum zero
   the spin vector points along the line that joins the two particles; the tensor operator has the value $-4$ there
   (check W11), and the tensor force, with its sign reversed, attracts like the inverse cube of the distance, twice
   as strongly as in the pair of spin one without orbital angular momentum. The centrifugal term grows only like the
   inverse square of the distance and cannot balance it. If the forces are followed down to short enough distances,
   this state therefore lies below all the others, with an energy that is no longer small compared with the mass.
   At which distance this happens, and whether it happens within the model, whose forces are cut off at the momentum
   $\mathsf k_{\max}$, is not evaluated in this document.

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

**Established about the forces (exact algebra and two numerical programs).** The coupling that the potential
$V_{\rm ds}$ provides in the pair channel of this document and in the channels of like pairs; and, for slow particles,
that the two heavy gauge bosons repel a pair of spin one of a member $(+)$ and a member $(-)$ less than the pair of
this document, so that the pair of spin one is bound more strongly (Section 5.1).

**Assumed.** That the pair of one member $(+)$ and one member $(-)$ in the state of spin zero is the pair that
condenses (Section 5.1 shows that this is not what the forces of the model favour: at the density of the benchmark
the potential favours pairs of like members, and for slow particles the heavy bosons favour the pair of spin one). The reduced pairing interaction with a constant $G_{\rm pair}$ and a sharp cutoff; the lowest order of the
two-particle-irreducible part in CJT; the simplest exchange-correlation functional in KS. At this order the three methods
are three formulations of one mean-field theory, which is why they agree; differences between them appear at the next
order (fluctuations of $\Delta$ in HS, higher diagrams of $\Gamma_2$ in CJT, a better functional in KS) and are not computed.

**Not done.** The derivation of the total coupling of the pair channel from all the forces of the model (the potential,
whose part is given in Section 5.1; the zeugon; the two heavy bosons of dark isospin; the boson of dark fermion number),
with screening, and the comparison with the channels of like pairs and of the pair of spin one; the superfluid at low density;
a condensate of pairs of spin one, whose order parameter is a vector; the energies of the states with orbital angular
momentum, and whether one of them is the lowest state of two dark spinors when the forces are cut off at the
momentum $\mathsf k_{\max}$ (the sixth consequence of Section 5.1);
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
| version 5 of this document (5 December 2026) | corrects a false statement. Versions 1 to 4 said in Section 5 that the potential $V_{\rm ds}$ "has no attraction in the pair channel: with it alone $G_{\rm pair}=0$". The assistant had written that without computing it. Section 5.1 now gives the coupling that the potential provides, for the pair of this document and for pairs of like members, obtained by three programs (Appendix A.5), and says what it means for the model; Sections 0, 1, 2, 8 were brought into line. No number of the earlier versions changes. The incident is recorded in the provenance note `provenance/deviations/D3_pair_channel` of the repository |
| version 6 of this document (5 December 2026) | corrects a second false statement, which version 5 had put in the place of the first: "At low density the forces of the model select exactly the pair that this document describes." Only the three pairs of spin zero had been compared. The fifth consequence of Section 5.1 now gives the comparison with the pair of spin one, obtained by three programs (Appendix A.6); Sections 0 and 8 were brought into line. No number of the earlier versions changes. The incident is recorded in the provenance note `provenance/deviations/D4_spin_one_pair` of the repository |
| version 7 of this document (5 December 2026) | adds the sixth consequence of Section 5.1, on the states with orbital angular momentum, which version 6 named in a bracket as not examined. The sign of the force of the heavy bosons in the odd states: an argument in the text, confirmed by check J4 of the Python program `pair_spin1.py`; the value $-4$ of the tensor operator: check W11 of the Wolfram program `check_pair_spin1.wls`; that an attraction like the inverse cube of the distance is not balanced by a centrifugal term: from the literature. No number of the earlier versions changes |
| the fifth consequence of Section 5.1 | checks W1 to W8 of the Wolfram program `check_pair_spin1.wls` (exact), H2 of the Rust program `pair_spin1`, J2 of the Python program `pair_spin1.py`; the two strengths 3.9727 and 1.2879: output of the Rust program; the conclusion about the lowest state: an argument in the text (the energy of every wave function without orbital angular momentum is lower in the state of spin one; the lowest energy can then only be lower) |
| the formulas and numbers of Section 5.1 | the formulas: checks F1 to F7 of the Wolfram program `check_pair_forces.wls` (exact), N2, N3 of the Rust program `pair_forces`, Q1, Q2 of the Python program `pair_forces.py`; the numbers of the table and the momentum 0.6016: output of the Rust program; the differences 7.2548 and its half 3.63: arithmetic on those numbers |
| written by | the assistant of PROJECT gq (an artificial-intelligence model), for Patrick Lee Nash, Ph.D.; 5 December 2026 |

**References** (for credit; nothing in this document depends on the reader consulting them). J. Bardeen, L. N. Cooper and
J. R. Schrieffer, Phys. Rev. 108, 1175 (1957). J. M. Cornwall, R. Jackiw and E. Tomboulis, Phys. Rev. D 10, 2428 (1974).
J. Hubbard, Phys. Rev. Lett. 3, 77 (1959). W. Kohn and L. J. Sham, Phys. Rev. 140, A1133 (1965). L. N. Oliveira,
E. K. U. Gross and W. Kohn, Phys. Rev. Lett. 60, 2430 (1988). D. T. Son, arXiv:hep-ph/0204199 (2002).

## Appendix A. The programs of this document: complete source code, how to run them, and their complete output

Every number quoted in this document was produced by one of the programs printed here. Each subsection gives the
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
started (UTC)   2026-12-05T13:47:29Z
run time        0 s   (limit of the project: 360 s)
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
started (UTC)   2026-12-05T13:47:29Z
run time        1 s   (limit of the project: 360 s)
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
started (UTC)   2026-12-05T13:47:30Z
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

### A.5 The forces in the pair channels (Section 5.1): three programs

**Exact algebra: the Wolfram program `check_pair_forces.wls`** (checks F1 to F8). It writes the pair states with the
projectors on particle states, carries the isospin index through, and forms the direct and the exchange term
explicitly.

<!-- GQ:FILE code/wolfram/check_pair_forces.wls -->
File `code/wolfram/check_pair_forces.wls`:

```
lines    235
bytes    17969
sha256   46736217d3fe1a3a8ecb8d7aefaf6cee5f49a24440c841110029565052367e50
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
   check_pair_forces.wls  --  PROJECT gq: the forces between two dark spinors
   in the channels of a spin-zero pair, after the first symmetry breaking.
   Exact (symbolic) algebra.  Checks F1 to F8.

   WHY THIS PROGRAM EXISTS.  Documents of the project said, until 5 December
   2026, that the potential V_ds of the dark spinor does not act in the pair
   channel.  That sentence had been written without a computation, and it is
   false.  This program computes, in exact algebra, what V_ds and the gauge
   bosons of dark isospin do in the pair channels.

   SYMBOLS (registry of the MASTER provenance)
     gamma^mu_LL  chiral Dirac matrices; g0 = gamma^0; gCh = diag(-1,-1,1,1) the chirality matrix
     al_j = g0.gamma^j , be = g0 : the matrices of the Dirac Hamiltonian  h(k) = al.k + be m
     C_LL = i gamma^2 gamma^0 ; Sing = C_LL gCh : the pairing matrix (4x4, real, antisymmetric)
     tau_iota : Pauli matrices on dark isospin; an 8x8 matrix is (Dirac) (x) (isospin), Dirac index slower
     m   : the mass m_star of the dark spinor after the first breaking;  m_ds = m c , upsilon_star = m s
     c = cos(theta) = m_ds/m_star ,  s = sin(theta) = upsilon_star/m_star
     k, q : momenta (three real components each);  ek = sqrt(k.k + m^2), eq = sqrt(q.q + m^2) : the energies
     Lam(k) = (1 + h(k)/ek)/2 : the projector on the states of positive energy (particles) of momentum k
     GP  : the quartic coupling G_P of V_ds;  gI : the gauge coupling of dark isospin
     Phi(k) = Lam(k).Sing/sqrt2 : the Dirac part of the wave function of the pair (index 1: the particle of
              momentum k, index 2: the particle of momentum -k)

   THE MODEL (flat space-time, units c = hbar = 1)
     V_ds = m_ds Psibar Psi - (GP/2) sum_iota (Psibar i gCh tau_iota Psi)^2 ; the vacuum of the first breaking gives
     the mass matrix  m_ds + i upsilon_star gCh tau_3 .  The field Psi' with  Psi = R Psi',
     R = exp(-i theta gCh (x) tau_3 / 2),  has the ordinary mass m_star (the "mass basis").  All forces are
     written for Psi'.  A two-body force is  (coupling) x (O)_1 (O')_2 x (a function of the momentum
     transferred), with 8x8 matrices O, O' acting on the two particles.

   THE PAIR STATES.  The pair of the project (one member (+), one member (-), spin zero), with the member (+)
     at momentum k and the member (-) at momentum -k, has the wave function  W(k) = Phi(k) (x) (chi_+ chi_-^T)
     in the internal indices of particle 1 and particle 2, times exp(i k.(x1-x2)), made antisymmetric under the
     exchange of the two particles.  A pair of two like members: W(k) = Phi(k) (x) (chi_+ chi_+^T).
     Matrix element of a force between the pair at k and the pair at q (times the volume):
        M = coupling x ( D(q-k) dir - D(q+k) exc ),
        dir = Tr[ W(q)^dagger . O . W(k) . O'^T ],   exc = Tr[ W(q)^dagger . O . W(k)^T . O'^T ]
     (the second term is the exchange term of two identical fermions; D is the function of the momentum
     transferred, which is q-k in the first term and q+k in the second).
     The pairing coupling in the convention of the project (reduced interaction -(G/Vol) P^dagger P, in which
     a contact potential V_c corresponds to G = -V_c/2) is  G = -M/2 for the pair of the project and
     G = -M/4 for a pair of like members (their pair states at k and at -k are one and the same state).

   CHECKS
     F1  the mass basis: R turns the mass matrix into m_star; it leaves the vertices i gCh tau_1, i gCh tau_2
         and the zeugon current unchanged, turns i gCh tau_3 into  c i gCh tau_3 + s , and turns the currents
         of Y^1, Y^2 into  gamma^mu ( c tau_1/2 - s gCh tau_2/2 ),  gamma^mu ( c tau_2/2 + s gCh tau_1/2 );
         the pair matrix Sing (x) E tau_3 is unchanged.
     F2  the pair wave function: Sing h(-k) Sing^-1 = h(k)^T; Lam(k) Sing Lam(-k)^T = Lam(k) Sing (so Phi is the
         part of the pair matrix that lies in the particle states of both particles); norm 1; the wave function
         of a pair of like members at -k equals the one at k.
     F3  V_ds between pairs of the project:  M = -(GP/2) [ (1+2 s^2) m^2/(ek eq) - 1 - 3 k.q/(ek eq) ].
     F4  V_ds between pairs of like members:  M = -GP [ (s^2 - c^2) + m^2/(ek eq) ].
     F5  the zeugon (charges +gI/2, -gI/2): no exchange term;  density-density factor
         F_L = (1/2)(1 + (k.q + m^2)/(ek eq));  current-current factor, transverse to p = q-k,
         -F_T with  F_T = 1 - (m^2 + (k.p)(q.p)/p^2)/(ek eq).  Between two like members (charges of
         equal sign) the density-density term has the opposite sign: direct term +(1/4) F_L(k,q),
         exchange term +(1/4) F_L(-k,q).
     F6  the heavy bosons Y^1, Y^2 between pairs of the project: no direct term; with p = k+q the exchange term
         has the factors (time, space, longitudinal)
           T = (1/4)[1 + (m^2 (c^2-s^2) - k.q)/(ek eq)]
           S = -(1/4)[3 + (k.q - 3 m^2 (c^2-s^2))/(ek eq)]
           L = -(1/4)[p^2 + (p^2 k.q - 2 (p.k)(p.q) - p^2 m^2 (c^2-s^2))/(ek eq)]
         and for |k| = |q|:  L = -(1/2) s^2 p^2 m^2/ek^2.  Pairs of like members: no term at all.
     F7  slow particles (k, q -> 0): V_ds acts with the same strength in all three pair channels; the static
         force of the gauge bosons in the pair of the project is
           -(gI^2/4)/p^2 + (gI^2/2)(c^2 + 3 s^2 + s^2 p^2/mY^2)/(p^2 + mY^2)
           = -(gI^2/4)/p^2 + (gI^2/2)(1 + s^2)/(p^2 + mY^2) + gI^2 s^2/(2 mY^2).
     F8  the function exp(-M r)/(4 pi r) is the Fourier transform of 1/(p^2 + M^2): it solves
         (-Laplace + M^2) f = 0 for r > 0, its integral over space is 1/M^2, and r f -> 1/(4 pi) at r -> 0.
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_pair_forces.wls   (from the top folder of the repository)
   OUTPUT: reports/pair/checks_wolfram.tsv  (columns: id, what, verdict)
   =========================================================================== *)

results = {};
record[id_, what_, verdict_] := (AppendTo[results, {id, what, verdict}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]);
ok[b_] := If[TrueQ[b], "verified", "FAILS"];

(* ---- matrices ---- *)
s0 = IdentityMatrix[2]; sg = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
z2 = ConstantArray[0, {2, 2}];
g0 = ArrayFlatten[{{z2, s0}, {s0, z2}}];
gs = Table[ArrayFlatten[{{z2, sg[[j]]}, {-sg[[j]], z2}}], {j, 3}];
gCh = DiagonalMatrix[{-1, -1, 1, 1}];
i4 = IdentityMatrix[4]; i8 = IdentityMatrix[8];
cLL = I gs[[2]] . g0; sing = cLL . gCh;
al = Table[g0 . gs[[j]], {j, 3}]; be = g0;
e2 = {{0, 1}, {-1, 0}};
kp[a_, b_] := KroneckerProduct[a, b];

(* ---- symbols ---- *)
kv = {k1, k2, k3}; qv = {q1, q2, q3};
c = Cos[th]; s = Sin[th];
onshell = {ek -> Sqrt[k1^2 + k2^2 + k3^2 + m^2], eq -> Sqrt[q1^2 + q2^2 + q3^2 + m^2]};
assum = Element[{k1, k2, k3, q1, q2, q3, th, GP, gI, mY}, Reals] && m > 0 && ek > 0 && eq > 0;
zeroQ[x_] := Union[Flatten[{Simplify[x, assum]}]] === {0};
zeroShellQ[x_] := Union[Flatten[{Simplify[x /. onshell, assum]}]] === {0};
h[kk_] := Sum[kk[[j]] al[[j]], {j, 3}] + m be;
lam[kk_, e_] := (i4 + h[kk]/e)/2;
phi[kk_, e_] := lam[kk, e] . sing/Sqrt[2];
chiP = {1, 0}; chiM = {0, 1};
wPM[kk_, e_] := kp[phi[kk, e], Outer[Times, chiP, chiM]];     (* the pair of the project *)
wPP[kk_, e_] := kp[phi[kk, e], Outer[Times, chiP, chiP]];     (* a pair of like members *)
dir[wq_, wk_, o_, op_] := Tr[ConjugateTranspose[wq] . o . wk . Transpose[op]];
exc[wq_, wk_, o_, op_] := Tr[ConjugateTranspose[wq] . o . Transpose[wk] . Transpose[op]];
(* the wave functions contain only real symbols and explicit factors of i, so the conjugate is taken with ComplexExpand *)
ct[w_] := ComplexExpand[ConjugateTranspose[w]];
dirC[wq_, wk_, o_, op_] := Tr[ct[wq] . o . wk . Transpose[op]];
excC[wq_, wk_, o_, op_] := Tr[ct[wq] . o . Transpose[wk] . Transpose[op]];

(* ---- F1: the mass basis ---- *)
Module[{gt3, rr, rbar, mass, v1, v2, v3, t1, t2, t3, pm, okA, okB, okC, okD, cur},
  gt3 = kp[gCh, sg[[3]]];
  rr = Cos[th/2] i8 - I Sin[th/2] gt3;                  (* R = exp(-i theta gCh(x)tau_3/2), since (gCh(x)tau_3)^2 = 1 *)
  rbar = kp[g0, s0] . ConjugateTranspose[rr /. th -> Conjugate[th]] . kp[g0, s0] /. Conjugate[th] -> th;   (* Psibar = Psibar' Rbar *)
  rbar = kp[g0, s0] . (Cos[th/2] i8 + I Sin[th/2] gt3) . kp[g0, s0];
  mass = m Cos[th] i8 + I m Sin[th] gt3;                 (* m_ds + i upsilon gCh tau_3 *)
  okA = zeroQ[rbar . mass . rr - m i8];
  v1 = I kp[gCh, sg[[1]]]; v2 = I kp[gCh, sg[[2]]]; v3 = I kp[gCh, sg[[3]]];
  okB = zeroQ[rbar . v1 . rr - v1] && zeroQ[rbar . v2 . rr - v2] && zeroQ[rbar . v3 . rr - (c v3 + s i8)];
  cur[mu_, t_] := kp[If[mu == 0, g0, gs[[mu]]], t];
  t1 = sg[[1]]/2; t2 = sg[[2]]/2; t3 = sg[[3]]/2;
  okC = And @@ Table[
      zeroQ[rbar . cur[mu, t3] . rr - cur[mu, t3]] &&
      zeroQ[rbar . cur[mu, t1] . rr - kp[If[mu == 0, g0, gs[[mu]]], s0] . (c kp[i4, t1] - s kp[gCh, t2])] &&
      zeroQ[rbar . cur[mu, t2] . rr - kp[If[mu == 0, g0, gs[[mu]]], s0] . (c kp[i4, t2] + s kp[gCh, t1])], {mu, 0, 3}];
  pm = kp[sing, e2 . sg[[3]]];
  okD = zeroQ[Transpose[rr] . pm . rr - pm];
  record["F1", "mass basis: R = exp(-i theta gCh tau_3/2) gives the mass m_star; vertices i gCh tau_1, i gCh tau_2 and the zeugon current unchanged; i gCh tau_3 -> c i gCh tau_3 + s; currents of Y^1, Y^2 -> gamma^mu(c tau_1/2 - s gCh tau_2/2), gamma^mu(c tau_2/2 + s gCh tau_1/2); pair matrix unchanged",
   ok[okA && okB && okC && okD]]];

(* ---- F2: the pair wave function ---- *)
Module[{okA, okB, okC, okD, okE},
  okA = zeroQ[sing . h[-kv] . Inverse[sing] - Transpose[h[kv]]];
  okB = zeroShellQ[lam[kv, ek] . sing . Transpose[lam[-kv, ek]] - lam[kv, ek] . sing];
  okC = zeroShellQ[Tr[ct[phi[kv, ek]] . phi[kv, ek]] - 1];
  okD = zeroShellQ[Transpose[phi[-kv, ek]] + phi[kv, ek]];           (* Phi(-k)^T = -Phi(k) *)
  okE = zeroShellQ[lam[kv, ek] . lam[kv, ek] - lam[kv, ek]] && zeroQ[Transpose[sing] + sing] && zeroQ[sing . sing + i4];
  record["F2", "pair wave function: Sing h(-k) Sing^-1 = h(k)^T; Lam(k) Sing Lam(-k)^T = Lam(k) Sing; norm 1; Phi(-k)^T = -Phi(k), so a pair of like members at -k is the same state as at k",
   ok[okA && okB && okC && okD && okE]]];

(* ---- vertices of V_ds in the mass basis (8x8, including gamma^0 of Psibar) ---- *)
b8 = kp[g0, s0];
oV = {b8 . (I kp[gCh, sg[[1]]]), b8 . (I kp[gCh, sg[[2]]]), b8 . (c I kp[gCh, sg[[3]]] + s i8)};

(* ---- F3: V_ds between pairs of the project ---- *)
kq = kv . qv;
mV = -GP Sum[dirC[wPM[qv, eq], wPM[kv, ek], oV[[n]], oV[[n]]] - excC[wPM[qv, eq], wPM[kv, ek], oV[[n]], oV[[n]]], {n, 3}];
mVform = -(GP/2) ((1 + 2 s^2) m^2/(ek eq) - 1 - 3 kq/(ek eq));
record["F3", "V_ds between pairs of the project: M = -(GP/2)[(1+2 s^2) m^2/(ek eq) - 1 - 3 k.q/(ek eq)]; so the pairing coupling is G = -M/2 = (GP/4)[(1+2 s^2) m^2/(ek eq) - 1 - 3 k.q/(ek eq)], not zero",
  ok[zeroQ[mV - mVform]]];

(* ---- F4: V_ds between pairs of like members ---- *)
mVlike = -GP Sum[dirC[wPP[qv, eq], wPP[kv, ek], oV[[n]], oV[[n]]] - excC[wPP[qv, eq], wPP[kv, ek], oV[[n]], oV[[n]]], {n, 3}];
mVlikeform = -GP ((s^2 - c^2) + m^2/(ek eq));
record["F4", "V_ds between pairs of like members: M = -GP[(s^2 - c^2) + m^2/(ek eq)]; pairing coupling G = -M/4 = (GP/4)[(s^2 - c^2) + m^2/(ek eq)]",
  ok[zeroQ[mVlike - mVlikeform]]];

(* ---- F5: the zeugon ---- *)
Module[{t3 = kp[i4, sg[[3]]/2], rho, jj, pv, fl, ft, okA, okB, okC, okD, jdir},
  pv = qv - kv;
  rho = dirC[wPM[qv, eq], wPM[kv, ek], t3, t3];                        (* density-density, with the charges +1/2, -1/2 *)
  okA = zeroQ[rho - (-(1/4)) (1/2) (1 + (kq + m^2)/(ek eq))];
  okB = zeroQ[excC[wPM[qv, eq], wPM[kv, ek], t3, t3]] &&
        And @@ Flatten[Table[zeroQ[excC[wPM[qv, eq], wPM[kv, ek], kp[al[[i]], sg[[3]]/2], kp[al[[j]], sg[[3]]/2]]], {i, 3}, {j, 3}]];
  jdir = Table[dirC[wPM[qv, eq], wPM[kv, ek], kp[al[[i]], sg[[3]]/2], kp[al[[j]], sg[[3]]/2]], {i, 3}, {j, 3}];
  jj = Sum[jdir[[i, j]] (KroneckerDelta[i, j] (pv . pv) - pv[[i]] pv[[j]]), {i, 3}, {j, 3}];   (* times p^2 *)
  ft = (pv . pv) (1 - m^2/(ek eq)) - (kv . pv) (qv . pv)/(ek eq);                                (* F_T times p^2 *)
  okC = zeroQ[jj - (-(1/4)) (-ft)];
  (* two like members: charges (+1/2)(+1/2); the direct term (momentum transferred q-k) and the exchange term (q+k) *)
  okD = zeroQ[dirC[wPP[qv, eq], wPP[kv, ek], t3, t3] - (1/4) (1/2) (1 + (kq + m^2)/(ek eq))] &&
        zeroQ[-excC[wPP[qv, eq], wPP[kv, ek], t3, t3] - (1/4) (1/2) (1 + (-kq + m^2)/(ek eq))];
  record["F5", "zeugon between pairs of the project: no exchange term; density-density factor (1/2)(1 + (k.q + m^2)/(ek eq)); current-current factor, transverse to p = q-k: -[1 - (m^2 + (k.p)(q.p)/p^2)/(ek eq)]; with the charges (+1/2)(-1/2) both parts attract; between two like members the density-density term has the opposite sign (it repels): direct term +(1/8)(1 + (k.q + m^2)/(ek eq)), exchange term +(1/8)(1 + (-k.q + m^2)/(ek eq))",
   ok[okA && okB && okC && okD]]];

(* ---- F6: the heavy bosons Y^1, Y^2 ---- *)
Module[{vy, pv, tt, ss, ll, tform, sform, lform, okA, okB, okC, okD, okE, sij, okLike, lshell},
  pv = kv + qv;
  vy = {(c kp[i4, sg[[1]]] - s kp[gCh, sg[[2]]])/2, (c kp[i4, sg[[2]]] + s kp[gCh, sg[[1]]])/2};   (* Psi^dagger vy Psi: time components *)
  (* direct terms vanish *)
  okA = And @@ Table[zeroQ[dirC[wPM[qv, eq], wPM[kv, ek], vy[[a]], vy[[a]]]], {a, 2}] &&
        And @@ Flatten[Table[zeroQ[dirC[wPM[qv, eq], wPM[kv, ek], kp[al[[i]], s0] . vy[[a]], kp[al[[j]], s0] . vy[[a]]]], {a, 2}, {i, 3}, {j, 3}]];
  tt = -Sum[excC[wPM[qv, eq], wPM[kv, ek], vy[[a]], vy[[a]]], {a, 2}];
  sij = Table[-Sum[excC[wPM[qv, eq], wPM[kv, ek], kp[al[[i]], s0] . vy[[a]], kp[al[[j]], s0] . vy[[a]]], {a, 2}], {i, 3}, {j, 3}];
  ss = Tr[sij];
  ll = Sum[pv[[i]] pv[[j]] sij[[i, j]], {i, 3}, {j, 3}];
  tform = (1/4) (1 + (m^2 (c^2 - s^2) - kq)/(ek eq));
  sform = -(1/4) (3 + (kq - 3 m^2 (c^2 - s^2))/(ek eq));
  lform = -(1/4) (pv . pv + ((pv . pv) kq - 2 (pv . kv) (pv . qv) - (pv . pv) m^2 (c^2 - s^2))/(ek eq));
  okB = zeroQ[tt - tform]; okC = zeroQ[ss - sform]; okD = zeroQ[ll - lform];
  (* on the energy shell |k| = |q| : take q = a rotation of k, here q = (k3, k1, k2) and q = (-k1, k2, k3), which have the same length *)
  lshell[qq_] := Module[{pp = kv + qq}, Simplify[(lform /. Thread[qv -> qq] /. eq -> ek) + (1/2) s^2 (pp . pp) m^2/ek^2 /. ek -> Sqrt[kv . kv + m^2], assum]];
  okE = (lshell[{k3, k1, k2}] === 0) && (lshell[{-k1, k2, k3}] === 0) && (lshell[{k2, -k3, k1}] === 0);
  okLike = And @@ Table[zeroQ[dirC[wPP[qv, eq], wPP[kv, ek], vy[[a]], vy[[a]]]] && zeroQ[excC[wPP[qv, eq], wPP[kv, ek], vy[[a]], vy[[a]]]], {a, 2}] &&
           And @@ Flatten[Table[zeroQ[dirC[wPP[qv, eq], wPP[kv, ek], kp[al[[i]], s0] . vy[[a]], kp[al[[j]], s0] . vy[[a]]]] &&
                                zeroQ[excC[wPP[qv, eq], wPP[kv, ek], kp[al[[i]], s0] . vy[[a]], kp[al[[j]], s0] . vy[[a]]]], {a, 2}, {i, 3}, {j, 3}]];
  record["F6", "heavy bosons Y^1, Y^2 between pairs of the project: no direct term; exchange factors T = (1/4)[1 + (m^2(c^2-s^2) - k.q)/(ek eq)], S = -(1/4)[3 + (k.q - 3 m^2(c^2-s^2))/(ek eq)], L = -(1/4)[p^2 + (p^2 k.q - 2(p.k)(p.q) - p^2 m^2(c^2-s^2))/(ek eq)] with p = k+q; for |k| = |q|: L = -(1/2) s^2 p^2 m^2/ek^2; between pairs of like members: no term",
   ok[okA && okB && okC && okD && okE && okLike]]];

(* ---- F7: slow particles ---- *)
Module[{slow, gT, gL, okA, okB, okC, p2, tS, sS, lS, force},
  slow = {ek -> m, eq -> m, k1 -> 0, k2 -> 0, k3 -> 0, q1 -> 0, q2 -> 0, q3 -> 0};
  gT = Simplify[-(mVform /. slow)/2]; gL = Simplify[-(mVlikeform /. slow)/4];
  okA = zeroQ[gT - GP s^2/2] && zeroQ[gL - GP s^2/2];
  (* the factors of F6 for slow particles: T -> c^2/2, -S -> 3 s^2/2, -L -> s^2 p^2/2 *)
  tS = (1/4) (1 + (c^2 - s^2)); sS = -(1/4) (3 - 3 (c^2 - s^2)); lS = -(1/4) (p2 - p2 (c^2 - s^2));
  okB = zeroQ[tS - c^2/2] && zeroQ[sS + 3 s^2/2] && zeroQ[lS + s^2 p2/2];
  force = -(gI^2/4)/p2 + gI^2 (tS - sS - lS/mY^2)/(p2 + mY^2);
  okC = zeroQ[force - (-(gI^2/4)/p2 + (gI^2/2) (c^2 + 3 s^2 + s^2 p2/mY^2)/(p2 + mY^2))] &&
        zeroQ[force - (-(gI^2/4)/p2 + (gI^2/2) (1 + s^2)/(p2 + mY^2) + gI^2 s^2/(2 mY^2))];
  record["F7", "slow particles: V_ds gives the same coupling GP s^2/2 in the channel of the project and in the channels of like members; the static force of the gauge bosons in the pair of the project is -(gI^2/4)/p^2 + (gI^2/2)(1 + s^2)/(p^2 + mY^2) + gI^2 s^2/(2 mY^2)",
   ok[okA && okB && okC]]];

(* ---- F8: the Fourier transform of 1/(p^2 + M^2) ---- *)
Module[{f, r, mm, okA, okB, okC},
  f = Exp[-mm r]/(4 Pi r);
  okA = Simplify[-(D[r^2 D[f, r], r]/r^2) + mm^2 f] === 0;
  okB = Integrate[4 Pi r^2 f, {r, 0, Infinity}, Assumptions -> mm > 0] === 1/mm^2;
  okC = Limit[r f, r -> 0] === 1/(4 Pi);
  record["F8", "exp(-M r)/(4 pi r) is the Fourier transform of 1/(p^2 + M^2): (-Laplace + M^2) f = 0 for r > 0, integral over space 1/M^2, r f -> 1/(4 pi) at r -> 0",
   ok[okA && okB && okC]]];

If[! DirectoryQ["reports/pair"], CreateDirectory["reports/pair"]];
Export["reports/pair/checks_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/pair/checks_wolfram.tsv"];
Print[If[And @@ (#[[3]] === "verified" & /@ results), "ALL CHECKS VERIFIED", "SOME CHECK FAILS"]];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_forces_wolfram -->
Execution record of the program `pair_forces_wolfram`:

```
program         pair_forces_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_pair_forces.wls
started (UTC)   2026-12-05T13:48:59Z
run time        3 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    10
output sha256   7ce1cc7e6b77487dba2ec567b887dca940dc5f9e548d68bb7213471206f397d2
```

Complete output of this execution (standard output and error output):

~~~~
F1   verified  mass basis: R = exp(-i theta gCh tau_3/2) gives the mass m_star; vertices i gCh tau_1, i gCh tau_2 and the zeugon current unchanged; i gCh tau_3 -> c i gCh tau_3 + s; currents of Y^1, Y^2 -> gamma^mu(c tau_1/2 - s gCh tau_2/2), gamma^mu(c tau_2/2 + s gCh tau_1/2); pair matrix unchanged
F2   verified  pair wave function: Sing h(-k) Sing^-1 = h(k)^T; Lam(k) Sing Lam(-k)^T = Lam(k) Sing; norm 1; Phi(-k)^T = -Phi(k), so a pair of like members at -k is the same state as at k
F3   verified  V_ds between pairs of the project: M = -(GP/2)[(1+2 s^2) m^2/(ek eq) - 1 - 3 k.q/(ek eq)]; so the pairing coupling is G = -M/2 = (GP/4)[(1+2 s^2) m^2/(ek eq) - 1 - 3 k.q/(ek eq)], not zero
F4   verified  V_ds between pairs of like members: M = -GP[(s^2 - c^2) + m^2/(ek eq)]; pairing coupling G = -M/4 = (GP/4)[(s^2 - c^2) + m^2/(ek eq)]
F5   verified  zeugon between pairs of the project: no exchange term; density-density factor (1/2)(1 + (k.q + m^2)/(ek eq)); current-current factor, transverse to p = q-k: -[1 - (m^2 + (k.p)(q.p)/p^2)/(ek eq)]; with the charges (+1/2)(-1/2) both parts attract; between two like members the density-density term has the opposite sign (it repels): direct term +(1/8)(1 + (k.q + m^2)/(ek eq)), exchange term +(1/8)(1 + (-k.q + m^2)/(ek eq))
F6   verified  heavy bosons Y^1, Y^2 between pairs of the project: no direct term; exchange factors T = (1/4)[1 + (m^2(c^2-s^2) - k.q)/(ek eq)], S = -(1/4)[3 + (k.q - 3 m^2(c^2-s^2))/(ek eq)], L = -(1/4)[p^2 + (p^2 k.q - 2(p.k)(p.q) - p^2 m^2(c^2-s^2))/(ek eq)] with p = k+q; for |k| = |q|: L = -(1/2) s^2 p^2 m^2/ek^2; between pairs of like members: no term
F7   verified  slow particles: V_ds gives the same coupling GP s^2/2 in the channel of the project and in the channels of like members; the static force of the gauge bosons in the pair of the project is -(gI^2/4)/p^2 + (gI^2/2)(1 + s^2)/(p^2 + mY^2) + gI^2 s^2/(2 mY^2)
F8   verified  exp(-M r)/(4 pi r) is the Fourier transform of 1/(p^2 + M^2): (-Laplace + M^2) f = 0 for r > 0, integral over space 1/M^2, r f -> 1/(4 pi) at r -> 0
written reports/pair/checks_wolfram.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

**Numbers with explicit spinors: the Rust program `pair_forces`** (checks N1 to N5, and the numbers of the benchmark).

<!-- GQ:FILE code/rust/pair_forces/Cargo.toml -->
File `code/rust/pair_forces/Cargo.toml`:

```
lines    16
bytes    493
sha256   f365410c26e37504286b6a8973aa3755fb3e42b63cfe054a2abc4ce102445fe4
```

~~~~
# PROJECT gq: the forces between two dark spinors in the channels of a spin-zero
# pair (the potential V_ds, the zeugon, the heavy bosons of dark isospin),
# computed with explicit spinors and two-particle states.
# The program uses the Rust standard library only (no dependency).
[package]
name = "pair_forces"
version = "1.0.0"
edition = "2021"

[dependencies]

[profile.release]
opt-level = 3

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/pair_forces/src/main.rs -->
File `code/rust/pair_forces/src/main.rs`:

```
lines    578
bytes    25306
sha256   6bc10a34890c133ee9c9c73a777404124ca411951497c4f7782ee201f5168572
```

~~~~
//! pair_forces -- PROJECT gq: the forces between two dark spinors in the channels of a
//! spin-zero pair, after the first symmetry breaking.  Numerical computation with explicit
//! spinors and explicit two-particle states (the Wolfram program check_pair_forces.wls does
//! the same in exact algebra with projectors; the Python program pair_forces.py does it with
//! the fermion operators themselves).
//!
//! WHY THIS PROGRAM EXISTS.  Documents of the project said, until 5 December 2026, that the
//! potential V_ds of the dark spinor does not act in the pair channel.  That sentence had been
//! written without a computation, and it is false.
//!
//! THE MODEL (flat space-time, units c = hbar = 1, momentum cutoff k_max = 1).
//!   V_ds = m_ds Psibar Psi - (G_P/2) sum_iota (Psibar i gCh tau_iota Psi)^2 .
//!   After the first breaking (vacuum value upsilon_star in the isospin direction 3) and in the
//!   "mass basis" (the field with the ordinary mass m_star = sqrt(m_ds^2 + upsilon_star^2)):
//!     quartic term:  -(G_P/2) [ (Psibar i gCh tau_1 Psi)^2 + (Psibar i gCh tau_2 Psi)^2
//!                               + (Psibar (c i gCh tau_3 + s) Psi)^2 ],
//!     c = m_ds/m_star,  s = upsilon_star/m_star   (cosine and sine of the mixing angle);
//!     zeugon current:            g_I Psibar gamma^mu (tau_3/2) Psi          (charges +1/2, -1/2);
//!     currents of Y^1 and Y^2:   g_I Psibar gamma^mu (c tau_1/2 - s gCh tau_2/2) Psi,
//!                                g_I Psibar gamma^mu (c tau_2/2 + s gCh tau_1/2) Psi .
//!   (These forms are check F1 of the Wolfram program.)
//!
//! DIRAC MATRICES (chiral basis, as everywhere in the project).
//!   gamma^0 = [[0,1],[1,0]], gamma^j = [[0,sigma_j],[-sigma_j,0]], gCh = diag(-1,-1,1,1),
//!   alpha_j = gamma^0 gamma^j = diag(-sigma_j, sigma_j), beta = gamma^0,
//!   Dirac Hamiltonian h(k) = alpha.k + beta m,   C = i gamma^2 gamma^0,   Sing = C gCh.
//!
//! PARTICLE STATES.  A particle of momentum k (length |k|, direction n) and helicity h = +1 or -1
//!   has the spinor  u_h(k) = ( sqrt((eps - h|k|)/(2 eps)) chi_h(n), sqrt((eps + h|k|)/(2 eps)) chi_h(n) ),
//!   eps = sqrt(|k|^2 + m^2), with the two-component spinor chi_h(n) of spin h/2 along n.
//!
//! PAIR STATES.  The pair operator of the project, Psi^T (Sing (x) E tau_3) Psi, contains, for the
//!   member (+) at momentum k and the member (-) at momentum -k, the coefficients
//!       N_{h h'} = u_h(k)^T Sing u_h'(-k)        (a 2x2 matrix; the program checks that it is unitary).
//!   The normalized pair state is  |pair k> = (1/sqrt 2) sum_{h h'} conj(N_{h h'}) |(+) k h ; (-) -k h'> .
//!   A pair of two like members has the same coefficients with both particles of the kind (+).
//!
//! MATRIX ELEMENTS.  For a two-body force  coupling x (O)_1 (O')_2 x D(momentum transferred)  between two
//!   identical fermions, <c d|V|a b> = V_{cd,ab} - V_{dc,ab} (direct term minus exchange term).
//!   The isospin matrix elements are put in by hand here:
//!     pair of the project, vertex with tau_3 or 1:   direct term only;
//!     pair of the project, vertex with tau_1, tau_2: exchange term only (the member (+) becomes (-));
//!       <-|tau_1|+><+|tau_1|-> = 1,  <-|tau_2|+><+|tau_2|-> = (i)(-i) = 1;
//!     pair of like members, vertex with tau_3 or 1:  direct and exchange term.
//!   M denotes the matrix element times the volume.  Pairing coupling in the convention of the project
//!   (reduced interaction -(G/Vol) P^dagger P; a contact potential V_c corresponds to G = -V_c/2):
//!     G = -M/2 for the pair of the project,  G = -M/4 for a pair of like members.
//!
//! WHAT IS COMPUTED.
//!   Part 1: at 2000 random momenta, masses and mixing angles the explicit matrix elements are compared
//!           with the closed forms (checks N1 to N5):
//!     N1  N is unitary
//!     N2  V_ds, pair of the project:  M = -(G_P/2)[(1+2s^2) m^2/(ek eq) - 1 - 3 k.q/(ek eq)]
//!     N3  V_ds, pair of like members: M = -G_P[(s^2-c^2) + m^2/(ek eq)]
//!     N4  zeugon: density-density factor (1/2)(1+(k.q+m^2)/(ek eq)); current-current factor, transverse
//!         to p = q-k: -[1 - (m^2 + (k.p)(q.p)/p^2)/(ek eq)]
//!     N5  heavy bosons, with p = k+q: T = (1/4)[1+(m^2(c^2-s^2)-k.q)/(ek eq)],
//!         S = -(1/4)[3+(k.q-3m^2(c^2-s^2))/(ek eq)],
//!         L = -(1/4)[p^2+(p^2 k.q-2(p.k)(p.q)-p^2 m^2(c^2-s^2))/(ek eq)]
//!           (That the heavy bosons do not act between two like members is a statement about isospin
//!           matrix elements, <+|tau_1|+> = <+|tau_2|+> = 0; this program puts the isospin in by hand and
//!           therefore cannot test it.  It is tested by check F6 of the Wolfram program and by the Python
//!           program, which both carry the isospin index through the computation.)
//!   Part 2: the numbers for the benchmark of the project (read from reports/dark/first_breaking_rust.tsv).
//!
//! RUN (from the folder code/rust/pair_forces):  cargo run --release
//! OUTPUT: reports/pair/forces_rust.tsv (columns: quantity, value); the same numbers on the screen.
//! The program uses the Rust standard library only.

use std::fs;
use std::io::Write;
use std::ops::{Add, Mul, Neg, Sub};

// ----------------------------------------------------------------------------------------
// complex numbers and 4x4 matrices
// ----------------------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
struct Cx {
    re: f64,
    im: f64,
}
const ZERO: Cx = Cx { re: 0.0, im: 0.0 };
const ONE: Cx = Cx { re: 1.0, im: 0.0 };
const IM: Cx = Cx { re: 0.0, im: 1.0 };
impl Cx {
    fn conj(self) -> Cx {
        Cx { re: self.re, im: -self.im }
    }
    fn abs(self) -> f64 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
}
impl Add for Cx {
    type Output = Cx;
    fn add(self, o: Cx) -> Cx {
        Cx { re: self.re + o.re, im: self.im + o.im }
    }
}
impl Sub for Cx {
    type Output = Cx;
    fn sub(self, o: Cx) -> Cx {
        Cx { re: self.re - o.re, im: self.im - o.im }
    }
}
impl Mul for Cx {
    type Output = Cx;
    fn mul(self, o: Cx) -> Cx {
        Cx { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }
}
impl Mul<f64> for Cx {
    type Output = Cx;
    fn mul(self, o: f64) -> Cx {
        Cx { re: self.re * o, im: self.im * o }
    }
}
impl Neg for Cx {
    type Output = Cx;
    fn neg(self) -> Cx {
        Cx { re: -self.re, im: -self.im }
    }
}
type M4 = [[Cx; 4]; 4];
type V4 = [Cx; 4];
const Z4: M4 = [[ZERO; 4]; 4];

fn mmul(a: &M4, b: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            let mut s = ZERO;
            for k in 0..4 {
                s = s + a[i][k] * b[k][j];
            }
            c[i][j] = s;
        }
    }
    c
}
fn madd(a: &M4, b: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            c[i][j] = a[i][j] + b[i][j];
        }
    }
    c
}
fn mscale(x: Cx, a: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            c[i][j] = x * a[i][j];
        }
    }
    c
}
fn ident() -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        c[i][i] = ONE;
    }
    c
}
/// u^dagger . A . v
fn sandwich(u: &V4, a: &M4, v: &V4) -> Cx {
    let mut s = ZERO;
    for i in 0..4 {
        for j in 0..4 {
            s = s + u[i].conj() * a[i][j] * v[j];
        }
    }
    s
}
/// u^T . A . v  (no complex conjugation)
fn bilinear(u: &V4, a: &M4, v: &V4) -> Cx {
    let mut s = ZERO;
    for i in 0..4 {
        for j in 0..4 {
            s = s + u[i] * a[i][j] * v[j];
        }
    }
    s
}

// ----------------------------------------------------------------------------------------
// the Dirac matrices of the project (chiral basis)
// ----------------------------------------------------------------------------------------
struct Dirac {
    g0: M4,
    gch: M4,
    al: [M4; 3],
    sing: M4,
    one: M4,
}
fn dirac() -> Dirac {
    let sig: [[[Cx; 2]; 2]; 3] = [
        [[ZERO, ONE], [ONE, ZERO]],
        [[ZERO, -IM], [IM, ZERO]],
        [[ONE, ZERO], [ZERO, -ONE]],
    ];
    let mut g0 = Z4;
    for i in 0..2 {
        g0[i][i + 2] = ONE;
        g0[i + 2][i] = ONE;
    }
    let mut gam = [Z4; 3];
    for j in 0..3 {
        for a in 0..2 {
            for b in 0..2 {
                gam[j][a][b + 2] = sig[j][a][b];
                gam[j][a + 2][b] = -sig[j][a][b];
            }
        }
    }
    let mut gch = Z4;
    gch[0][0] = -ONE;
    gch[1][1] = -ONE;
    gch[2][2] = ONE;
    gch[3][3] = ONE;
    let al = [mmul(&g0, &gam[0]), mmul(&g0, &gam[1]), mmul(&g0, &gam[2])];
    let c_ll = mscale(IM, &mmul(&gam[1], &g0)); // C = i gamma^2 gamma^0
    let sing = mmul(&c_ll, &gch);
    Dirac { g0, gch, al, sing, one: ident() }
}

/// the spinor of a particle of momentum k and helicity hel (+1 or -1), mass m
fn spinor(k: [f64; 3], hel: i32, m: f64) -> V4 {
    let kk = (k[0] * k[0] + k[1] * k[1] + k[2] * k[2]).sqrt();
    let eps = (kk * kk + m * m).sqrt();
    // direction; for |k| = 0 any direction serves
    let (th, ph) = if kk > 0.0 { ((k[2] / kk).clamp(-1.0, 1.0).acos(), k[1].atan2(k[0])) } else { (0.0, 0.0) };
    let (ch, sh) = ((th / 2.0).cos(), (th / 2.0).sin());
    let eip = Cx { re: ph.cos(), im: ph.sin() };
    let chi: [Cx; 2] = if hel > 0 { [ONE * ch, eip * sh] } else { [-(eip.conj()) * sh, ONE * ch] };
    let h = hel as f64;
    let a = ((eps - h * kk) / (2.0 * eps)).max(0.0).sqrt();
    let b = ((eps + h * kk) / (2.0 * eps)).max(0.0).sqrt();
    [chi[0] * a, chi[1] * a, chi[0] * b, chi[1] * b]
}
fn neg(k: [f64; 3]) -> [f64; 3] {
    [-k[0], -k[1], -k[2]]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// the particle states of a pair: spinors of the first particle (momentum k), of the second
/// (momentum -k), and the normalized coefficients conj(N)/sqrt(2); also the deviation of N from a
/// unitary matrix
struct Pair {
    u: [V4; 2],
    w: [V4; 2],
    a: [[Cx; 2]; 2],
    unitarity: f64,
}
fn pair(d: &Dirac, k: [f64; 3], m: f64) -> Pair {
    let u = [spinor(k, 1, m), spinor(k, -1, m)];
    let w = [spinor(neg(k), 1, m), spinor(neg(k), -1, m)];
    let mut n = [[ZERO; 2]; 2];
    for s in 0..2 {
        for t in 0..2 {
            n[s][t] = bilinear(&u[s], &d.sing, &w[t]);
        }
    }
    // N N^dagger - 1
    let mut dev: f64 = 0.0;
    for s in 0..2 {
        for t in 0..2 {
            let mut x = ZERO;
            for r in 0..2 {
                x = x + n[s][r] * n[t][r].conj();
            }
            if s == t {
                x = x - ONE;
            }
            dev = dev.max(x.abs());
        }
    }
    let mut a = [[ZERO; 2]; 2];
    let f = 1.0 / 2.0_f64.sqrt();
    for s in 0..2 {
        for t in 0..2 {
            a[s][t] = n[s][t].conj() * f;
        }
    }
    Pair { u, w, a, unitarity: dev }
}

/// sum over the spin states of  conj(Aq) Ak [ <u_q|X|u_k> <w_q|Y|w_k> ]   (direct term), and of
/// conj(Aq) Ak [ <w_q|X|u_k> <u_q|Y|w_k> ]   (exchange term: the first particle ends at -q)
fn direct(pq: &Pair, pk: &Pair, x: &M4, y: &M4) -> Cx {
    let mut tot = ZERO;
    for a in 0..2 {
        for b in 0..2 {
            for t in 0..2 {
                for u in 0..2 {
                    tot = tot + pq.a[t][u].conj() * pk.a[a][b] * sandwich(&pq.u[t], x, &pk.u[a]) * sandwich(&pq.w[u], y, &pk.w[b]);
                }
            }
        }
    }
    tot
}
fn exchange(pq: &Pair, pk: &Pair, x: &M4, y: &M4) -> Cx {
    let mut tot = ZERO;
    for a in 0..2 {
        for b in 0..2 {
            for t in 0..2 {
                for u in 0..2 {
                    tot = tot + pq.a[t][u].conj() * pk.a[a][b] * sandwich(&pq.w[u], x, &pk.u[a]) * sandwich(&pq.u[t], y, &pk.w[b]);
                }
            }
        }
    }
    tot
}

/// everything that is compared, computed with explicit states
struct Explicit {
    m_v: Cx,       // V_ds, pair of the project, divided by G_P
    m_like: Cx,    // V_ds, pair of like members, divided by G_P
    z_rho: Cx,     // zeugon, density-density factor (without the charges)
    z_jj: Cx,      // zeugon, current-current factor transverse to q-k (without the charges)
    y_t: Cx,       // heavy bosons, time
    y_s: Cx,       // heavy bosons, space
    y_l: Cx,       // heavy bosons, longitudinal
    unit: f64,
}
fn explicit(d: &Dirac, k: [f64; 3], q: [f64; 3], m: f64, c: f64, s: f64) -> Explicit {
    let pk = pair(d, k, m);
    let pq = pair(d, q, m);
    let ig = mscale(IM, &d.gch);
    // vertices of V_ds, with the gamma^0 of Psibar: beta (s + i c gCh) on (+), beta (s - i c gCh) on (-), beta i gCh
    let vp = mmul(&d.g0, &madd(&mscale(ONE * s, &d.one), &mscale(ONE * c, &ig)));
    let vm = mmul(&d.g0, &madd(&mscale(ONE * s, &d.one), &mscale(ONE * (-c), &ig)));
    let vx = mmul(&d.g0, &ig);
    // pair of the project: direct term with tau_3-type vertex, exchange term with tau_1 and tau_2 (factor 2)
    let m_v = -(direct(&pq, &pk, &vp, &vm) - exchange(&pq, &pk, &vx, &vx) * 2.0);
    // pair of like members (both (+)): direct minus exchange with the vertex vp
    let m_like = -(direct(&pq, &pk, &vp, &vp) - exchange(&pq, &pk, &vp, &vp));
    // zeugon
    let z_rho = direct(&pq, &pk, &d.one, &d.one);
    let p = [q[0] - k[0], q[1] - k[1], q[2] - k[2]];
    let p2 = dot3(p, p);
    let mut z_jj = ZERO;
    for i in 0..3 {
        for j in 0..3 {
            let proj = (if i == j { 1.0 } else { 0.0 }) - if p2 > 0.0 { p[i] * p[j] / p2 } else { 0.0 };
            z_jj = z_jj + direct(&pq, &pk, &d.al[i], &d.al[j]) * proj;
        }
    }
    // heavy bosons.  Y^1: vertex (c tau_1 - s gCh tau_2)/2; the matrix element "(-) from (+)" is (c - i s gCh)/2,
    // "(+) from (-)" is (c + i s gCh)/2.  Y^2 gives the same product (factors i and -i).  Exchange term, sign -1.
    let v_mp = madd(&mscale(ONE * (c / 2.0), &d.one), &mscale(IM * (-s / 2.0), &d.gch));
    let v_pm = madd(&mscale(ONE * (c / 2.0), &d.one), &mscale(IM * (s / 2.0), &d.gch));
    let pp = [k[0] + q[0], k[1] + q[1], k[2] + q[2]];
    let y_t = -(exchange(&pq, &pk, &v_mp, &v_pm) * 2.0);
    let mut y_s = ZERO;
    let mut y_l = ZERO;
    for i in 0..3 {
        for j in 0..3 {
            let e = -(exchange(&pq, &pk, &mmul(&d.al[i], &v_mp), &mmul(&d.al[j], &v_pm)) * 2.0);
            if i == j {
                y_s = y_s + e;
            }
            y_l = y_l + e * (pp[i] * pp[j]);
        }
    }
    Explicit { m_v, m_like, z_rho, z_jj, y_t, y_s, y_l, unit: pk.unitarity.max(pq.unitarity) }
}

/// the closed forms (checks F3 to F6 of the Wolfram program)
struct Closed {
    m_v: f64,
    m_like: f64,
    z_rho: f64,
    z_jj: f64,
    y_t: f64,
    y_s: f64,
    y_l: f64,
}
fn closed(k: [f64; 3], q: [f64; 3], m: f64, c: f64, s: f64) -> Closed {
    let ek = (dot3(k, k) + m * m).sqrt();
    let eq = (dot3(q, q) + m * m).sqrt();
    let ee = ek * eq;
    let kq = dot3(k, q);
    let c2s2 = c * c - s * s;
    let p = [q[0] - k[0], q[1] - k[1], q[2] - k[2]];
    let p2 = dot3(p, p);
    let pp = [k[0] + q[0], k[1] + q[1], k[2] + q[2]];
    let pp2 = dot3(pp, pp);
    Closed {
        m_v: -0.5 * ((1.0 + 2.0 * s * s) * m * m / ee - 1.0 - 3.0 * kq / ee),
        m_like: -((s * s - c * c) + m * m / ee),
        z_rho: 0.5 * (1.0 + (kq + m * m) / ee),
        z_jj: -(1.0 - (m * m + if p2 > 0.0 { dot3(k, p) * dot3(q, p) / p2 } else { 0.0 }) / ee),
        y_t: 0.25 * (1.0 + (m * m * c2s2 - kq) / ee),
        y_s: -0.25 * (3.0 + (kq - 3.0 * m * m * c2s2) / ee),
        y_l: -0.25 * (pp2 + (pp2 * kq - 2.0 * dot3(pp, k) * dot3(pp, q) - pp2 * m * m * c2s2) / ee),
    }
}

// ----------------------------------------------------------------------------------------
// a small random number generator (xorshift64*), so that the run can be repeated exactly
// ----------------------------------------------------------------------------------------
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = self.0.wrapping_mul(0x2545F4914F6CDD1D);
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    fn vec(&mut self, rmax: f64) -> [f64; 3] {
        loop {
            let v = [2.0 * self.next() - 1.0, 2.0 * self.next() - 1.0, 2.0 * self.next() - 1.0];
            let r2 = dot3(v, v);
            if r2 <= 1.0 && r2 > 1e-6 {
                return [v[0] * rmax, v[1] * rmax, v[2] * rmax];
            }
        }
    }
}

fn read_value(text: &str, key: &str) -> f64 {
    for line in text.lines() {
        let mut it = line.split('\t');
        if let (Some(a), Some(b)) = (it.next(), it.next()) {
            if a == key {
                return b.trim().parse::<f64>().expect("a number in the table of the first breaking");
            }
        }
    }
    panic!("the table of the first breaking has no row '{}'", key);
}

fn main() {
    let d = dirac();
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut all_ok = true;

    // ---------------- Part 1: explicit states against the closed forms ----------------
    println!("PART 1. Explicit two-particle states against the closed forms, 2000 random cases");
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let mut dev = [0.0_f64; 8];
    let ntest = 2000;
    for it in 0..ntest {
        let m = 0.1 + 0.9 * rng.next();
        let th = 0.5 * std::f64::consts::PI * rng.next();
        let (c, s) = (th.cos(), th.sin());
        let k = rng.vec(1.5);
        // every fourth case on the energy shell |q| = |k|
        let q = if it % 4 == 0 {
            let v = rng.vec(1.0);
            let f = (dot3(k, k) / dot3(v, v)).sqrt();
            [v[0] * f, v[1] * f, v[2] * f]
        } else {
            rng.vec(1.5)
        };
        let e = explicit(&d, k, q, m, c, s);
        let f = closed(k, q, m, c, s);
        dev[0] = dev[0].max(e.unit);
        dev[1] = dev[1].max((e.m_v.re - f.m_v).abs()).max(e.m_v.im.abs());
        dev[2] = dev[2].max((e.m_like.re - f.m_like).abs()).max(e.m_like.im.abs());
        dev[3] = dev[3].max((e.z_rho.re - f.z_rho).abs()).max(e.z_rho.im.abs());
        dev[4] = dev[4].max((e.z_jj.re - f.z_jj).abs()).max(e.z_jj.im.abs());
        dev[5] = dev[5].max((e.y_t.re - f.y_t).abs()).max(e.y_t.im.abs());
        dev[6] = dev[6].max((e.y_s.re - f.y_s).abs()).max(e.y_s.im.abs());
        dev[7] = dev[7].max((e.y_l.re - f.y_l).abs()).max(e.y_l.im.abs());
    }
    let tol = 1e-11;
    let checks = [
        ("N1", "the coefficients N of the pair form a unitary 2x2 matrix", dev[0]),
        ("N2", "V_ds, pair of the project: M/G_P = -(1/2)[(1+2s^2)m^2/(ek eq) - 1 - 3k.q/(ek eq)]", dev[1]),
        ("N3", "V_ds, pair of like members: M/G_P = -[(s^2-c^2) + m^2/(ek eq)]", dev[2]),
        ("N4", "zeugon: density-density and transverse current-current factors", dev[3].max(dev[4])),
        ("N5", "heavy bosons, pair of the project: the factors T, S, L", dev[5].max(dev[6]).max(dev[7])),
    ];
    for (id, what, x) in checks.iter() {
        let v = if *x < tol { "verified" } else { all_ok = false; "FAILS" };
        println!("{:<4} {:<9} largest deviation {:9.2e}   {}", id, v, x, what);
        rows.push((format!("check {}: largest deviation ({})", id, what), format!("{:.3e}", x)));
    }

    // ---------------- Part 2: the benchmark of the project ----------------
    println!();
    println!("PART 2. The benchmark of the project");
    let text = fs::read_to_string("../../../reports/dark/first_breaking_rust.tsv")
        .expect("run from code/rust/pair_forces; the table reports/dark/first_breaking_rust.tsv must exist");
    let m_ds = read_value(&text, "m_ds");
    let ups = read_value(&text, "upsilon_star");
    let m = read_value(&text, "m_star = sqrt(m_ds^2+upsilon_star^2)");
    let gp = read_value(&text, "G_P (broken benchmark)");
    let f = read_value(&text, "f(m_star)");
    let my_g = read_value(&text, "m_Y / g_I = (upsilon_star/m_star) f");
    let (c, s) = (m_ds / m, ups / m);
    let mu = 0.6_f64; // the chemical potential of the benchmark
    let kf = (mu * mu - m * m).sqrt();
    let pi = std::f64::consts::PI;
    let put = |name: &str, x: f64, rows: &mut Vec<(String, String)>| {
        println!("{:<78} {:>18.12}", name, x);
        rows.push((name.to_string(), format!("{:.12e}", x)));
    };
    put("m_ds", m_ds, &mut rows);
    put("upsilon_star", ups, &mut rows);
    put("m_star", m, &mut rows);
    put("G_P", gp, &mut rows);
    put("cosine of the mixing angle, m_ds/m_star", c, &mut rows);
    put("sine of the mixing angle, upsilon_star/m_star", s, &mut rows);
    put("cosine squared", c * c, &mut rows);
    put("sine squared", s * s, &mut rows);
    put("mu_N (benchmark)", mu, &mut rows);
    put("k_F = sqrt(mu_N^2 - m_star^2)", kf, &mut rows);
    put("m_star^2/mu_N^2", m * m / (mu * mu), &mut rows);
    // V_ds in the pair of the project, s-wave (the term with k.q averages to zero)
    let g_pm = |k: f64, q: f64| -> f64 {
        let ee = ((k * k + m * m) * (q * q + m * m)).sqrt();
        0.25 * gp * ((1.0 + 2.0 * s * s) * m * m / ee - 1.0)
    };
    let g_pp = |k: f64, q: f64| -> f64 {
        let ee = ((k * k + m * m) * (q * q + m * m)).sqrt();
        0.25 * gp * ((s * s - c * c) + m * m / ee)
    };
    put("V_ds, pair of the project, coupling for slow particles: G_P s^2/2", g_pm(0.0, 0.0), &mut rows);
    put("V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)", g_pm(kf, kf), &mut rows);
    put("V_ds, pair of the project, coupling at the cutoff (k = q = 1)", g_pm(1.0, 1.0), &mut rows);
    put("V_ds, pair of the project: momentum at which the coupling (k = q) changes sign, sqrt(2) s m_star", 2.0_f64.sqrt() * s * m, &mut rows);
    put("V_ds, pair of the project: coefficient (G_P/4)(1+2s^2) of m_star^2/(ek eq)", 0.25 * gp * (1.0 + 2.0 * s * s), &mut rows);
    put("V_ds, pair of the project: constant term -G_P/4", -0.25 * gp, &mut rows);
    put("V_ds, pair of the project: coefficient -3G_P/4 of k.q/(ek eq)", -0.75 * gp, &mut rows);
    put("V_ds, pair of the project, at the Fermi surface, forward (q = k)", g_pm(kf, kf) - 0.75 * gp * kf * kf / (mu * mu), &mut rows);
    put("V_ds, pair of the project, at the Fermi surface, backward (q = -k)", g_pm(kf, kf) + 0.75 * gp * kf * kf / (mu * mu), &mut rows);
    put("V_ds, pair of like members, coupling for slow particles", g_pp(0.0, 0.0), &mut rows);
    put("V_ds, pair of like members, coupling at the Fermi surface", g_pp(kf, kf), &mut rows);
    put("V_ds, pair of like members, coupling at the cutoff", g_pp(1.0, 1.0), &mut rows);
    put("V_ds at the Fermi surface: like members minus pair of the project", g_pp(kf, kf) - g_pm(kf, kf), &mut rows);
    // the same two numbers from the explicit states (one configuration with q perpendicular to k)
    let e = explicit(&d, [0.0, 0.0, kf], [kf, 0.0, 0.0], m, c, s);
    put("the same from explicit states, pair of the project (q perpendicular to k): -M/2", -0.5 * gp * e.m_v.re, &mut rows);
    put("the same from explicit states, pair of like members: -M/4", -0.25 * gp * e.m_like.re, &mut rows);
    if (-0.5 * gp * e.m_v.re - g_pm(kf, kf)).abs() > 1e-10 || (-0.25 * gp * e.m_like.re - g_pp(kf, kf)).abs() > 1e-10 {
        all_ok = false;
    }
    // gauge bosons, slow particles
    put("f(m_star)", f, &mut rows);
    put("m_Y/g_I", my_g, &mut rows);
    put("check: m_Y/g_I - s f", my_g - s * f, &mut rows);
    put("heavy bosons, slow particles: strength of their Yukawa repulsion in units of the zeugon attraction, 2(1+s^2)", 2.0 * (1.0 + s * s), &mut rows);
    put("gauge bosons, slow particles: the zeugon wins beyond the distance ln(2(1+s^2)) / m_Y; ln(2(1+s^2))", (2.0 * (1.0 + s * s)).ln(), &mut rows);
    put("largest momentum transferred at the Fermi surface, 2 k_F", 2.0 * kf, &mut rows);
    put("half of the difference of the two couplings of V_ds at the Fermi surface", 0.5 * (g_pp(kf, kf) - g_pm(kf, kf)), &mut rows);
    put("heavy bosons, slow particles: contact term g_I^2 s^2/(2 m_Y^2) = 1/(2 f^2)", 1.0 / (2.0 * f * f), &mut rows);
    put("V_ds, slow particles: contact potential -G_P s^2", -gp * s * s, &mut rows);
    put("sum of the two contact terms for slow particles, 1/(2f^2) - G_P s^2", 1.0 / (2.0 * f * f) - gp * s * s, &mut rows);
    put("zeugon: alpha_Z/g_I^2 = 1/(16 pi)", 1.0 / (16.0 * pi), &mut rows);
    put("Bohr radius times g_I^2: 32 pi/m_star", 32.0 * pi / m, &mut rows);
    put("Rydberg energy divided by g_I^4: m_star/(1024 pi^2)", m / (1024.0 * pi * pi), &mut rows);
    put("(mass of the heavy bosons) x (Bohr radius) x g_I", my_g * 32.0 * pi / m, &mut rows);
    if (my_g - s * f).abs() > 1e-10 {
        all_ok = false;
    }

    fs::create_dir_all("../../../reports/pair").expect("create reports/pair");
    let mut out = fs::File::create("../../../reports/pair/forces_rust.tsv").expect("create forces_rust.tsv");
    writeln!(out, "quantity\tvalue").unwrap();
    for (a, b) in rows.iter() {
        writeln!(out, "{}\t{}", a, b).unwrap();
    }
    writeln!(out, "all checks pass (1 = yes)\t{}", if all_ok { 1 } else { 0 }).unwrap();
    println!();
    println!("written reports/pair/forces_rust.tsv");
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECK FAILS" });
    if !all_ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_forces_rust -->
Execution record of the program `pair_forces_rust`:

```
program         pair_forces_rust
language        Rust
command         cd code/rust/pair_forces && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T13:49:02Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    51
output sha256   a2d099324bc7560de53b1f4be6494aca15d147d86fdb93cb4a0a7fc3b95833df
```

Complete output of this execution (standard output and error output):

~~~~
PART 1. Explicit two-particle states against the closed forms, 2000 random cases
N1   verified  largest deviation  8.88e-16   the coefficients N of the pair form a unitary 2x2 matrix
N2   verified  largest deviation  1.06e-14   V_ds, pair of the project: M/G_P = -(1/2)[(1+2s^2)m^2/(ek eq) - 1 - 3k.q/(ek eq)]
N3   verified  largest deviation  1.55e-15   V_ds, pair of like members: M/G_P = -[(s^2-c^2) + m^2/(ek eq)]
N4   verified  largest deviation  4.00e-15   zeugon: density-density and transverse current-current factors
N5   verified  largest deviation  1.78e-15   heavy bosons, pair of the project: the factors T, S, L

PART 2. The benchmark of the project
m_ds                                                                               0.050000000000
upsilon_star                                                                       0.425417072572
m_star                                                                             0.428345287865
G_P                                                                               30.000000000000
cosine of the mixing angle, m_ds/m_star                                            0.116728259693
sine of the mixing angle, upsilon_star/m_star                                      0.993163890498
cosine squared                                                                     0.013625486611
sine squared                                                                       0.986374513389
mu_N (benchmark)                                                                   0.600000000000
k_F = sqrt(mu_N^2 - m_star^2)                                                      0.420143206971
m_star^2/mu_N^2                                                                    0.509665793434
V_ds, pair of the project, coupling for slow particles: G_P s^2/2                 14.795617700838
V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)             3.863313685593
V_ds, pair of the project, coupling at the cutoff (k = q = 1)                     -4.043419395818
V_ds, pair of the project: momentum at which the coupling (k = q) changes sign, sqrt(2) s m_star     0.601630593697
V_ds, pair of the project: coefficient (G_P/4)(1+2s^2) of m_star^2/(ek eq)        22.295617700838
V_ds, pair of the project: constant term -G_P/4                                   -7.500000000000
V_ds, pair of the project: coefficient -3G_P/4 of k.q/(ek eq)                    -22.500000000000
V_ds, pair of the project, at the Fermi surface, forward (q = k)                  -7.169205962148
V_ds, pair of the project, at the Fermi surface, backward (q = -k)                14.895833333334
V_ds, pair of like members, coupling for slow particles                           14.795617700837
V_ds, pair of like members, coupling at the Fermi surface                         11.118111151590
V_ds, pair of like members, coupling at the cutoff                                 8.458373309550
V_ds at the Fermi surface: like members minus pair of the project                  7.254797465998
the same from explicit states, pair of the project (q perpendicular to k): -M/2     3.863313685593
the same from explicit states, pair of like members: -M/4                         11.118111151591
f(m_star)                                                                          0.068822744001
m_Y/g_I                                                                            0.068352264187
check: m_Y/g_I - s f                                                              -0.000000000000
heavy bosons, slow particles: strength of their Yukawa repulsion in units of the zeugon attraction, 2(1+s^2)     3.972749026778
gauge bosons, slow particles: the zeugon wins beyond the distance ln(2(1+s^2)) / m_Y; ln(2(1+s^2))     1.379458305136
largest momentum transferred at the Fermi surface, 2 k_F                           0.840286413942
half of the difference of the two couplings of V_ds at the Fermi surface           3.627398732999
heavy bosons, slow particles: contact term g_I^2 s^2/(2 m_Y^2) = 1/(2 f^2)       105.561617436744
V_ds, slow particles: contact potential -G_P s^2                                 -29.591235401675
sum of the two contact terms for slow particles, 1/(2f^2) - G_P s^2               75.970382035069
zeugon: alpha_Z/g_I^2 = 1/(16 pi)                                                  0.019894367886
Bohr radius times g_I^2: 32 pi/m_star                                            234.696091594586
Rydberg energy divided by g_I^4: m_star/(1024 pi^2)                                0.000042383253
(mass of the heavy bosons) x (Bohr radius) x g_I                                  16.042009256346

written reports/pair/forces_rust.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

**Numbers from the fermion operators: the Python program `pair_forces.py`** (checks Q1 to Q6).

<!-- GQ:FILE code/python/pair_forces.py -->
File `code/python/pair_forces.py`:

```
lines    390
bytes    18396
sha256   ad7ec1649e2a9b5a15cd4079792cbee10f0363abfb9f671b4b5ba6304476c3b7
```

~~~~
#!/usr/bin/env python3
"""
pair_forces.py -- PROJECT gq: the forces between two dark spinors in the channels of a
spin-zero pair, after the first symmetry breaking, computed with the fermion operators
themselves (second quantization), independently of the Wolfram program
check_pair_forces.wls (exact algebra with projectors) and of the Rust program pair_forces
(explicit spinors, isospin put in by hand).

WHY THIS PROGRAM EXISTS.  Documents of the project said, until 5 December 2026, that the
potential V_ds of the dark spinor does not act in the pair channel.  That sentence had been
written without a computation, and it is false.

THE MODEL (flat space-time, units c = hbar = 1), in the "mass basis" (the field with the
ordinary mass m_star = sqrt(m_ds^2 + upsilon_star^2)); c = m_ds/m_star, s = upsilon_star/m_star:
  quartic term of V_ds:  -(G_P/2) sum_n (Psi^dagger O_n Psi)^2 ,
      O_1 = beta i gCh (x) tau_1,  O_2 = beta i gCh (x) tau_2,  O_3 = beta (c i gCh (x) tau_3 + s)
  zeugon:        density  Psi^dagger (1 (x) tau_3/2) Psi,   current  Psi^dagger (alpha_j (x) tau_3/2) Psi
  heavy bosons:  densities Psi^dagger Y_a Psi, currents Psi^dagger alpha_j Y_a Psi  (a = 1, 2) with
      Y_1 = (c 1 (x) tau_1 - s gCh (x) tau_2)/2,   Y_2 = (c 1 (x) tau_2 + s gCh (x) tau_1)/2 .
An 8-component index is (Dirac index, isospin index), Dirac index slower.

METHOD.  Sixteen one-particle states ("modes"): momentum k, -k, q or -q; member (+) or (-);
helicity +1 or -1.  Each has an 8-component wave function U = (Dirac spinor) (x) (isospin).
A two-body force  V = (1/2) sum v[a,b,c,d] c^dagger_a c^dagger_b c_d c_c  with
    v[a,b,c,d] = sum_terms  coupling x (U_a^dagger O U_c) (U_b^dagger O' U_d) x D(p_a - p_c)
has, between the two-particle states |k,l> = c^dagger_k c^dagger_l |0>, the matrix element
    <i,j| V |k,l> = (1/2) ( v[i,j,k,l] - v[i,j,l,k] - v[j,i,k,l] + v[j,i,l,k] ),
which follows from the anticommutation rules alone.  No sign and no isospin factor is put in
by hand.  The pair state is the one that the pair operator of the project creates:
    |pair k> = sum conj(N[i,j]) c^dagger_i c^dagger_j |0> / norm,   N[i,j] = U_i^T Pmat U_j,
with Pmat = Sing (x) E tau_3 for the pair of the project (i: member (+) at k, j: member (-) at -k)
and Pmat = Sing (x) diag(1, 0) for a pair of two like members (+).

CHECKS (at random momenta, masses and mixing angles; the closed forms are those of the
checks F3 to F6 of the Wolfram program):
  Q1  V_ds, pair of the project:  M/G_P = -(1/2)[(1+2s^2) m^2/(ek eq) - 1 - 3 k.q/(ek eq)]
  Q2  V_ds, pair of like members: M/G_P = -[(s^2-c^2) + m^2/(ek eq)]
  Q3  zeugon, pair of the project: density-density -(1/4)(1/2)(1+(k.q+m^2)/(ek eq));
      current-current transverse to the momentum transferred: +(1/4)[1-(m^2+(k.p)(q.p)/p^2)/(ek eq)], p = q-k
  Q4  zeugon, pair of like members, density-density: +(1/4)(1 + m^2/(ek eq))   (it repels them)
  Q5  heavy bosons, pair of the project: T, S, L (p = k+q)
  Q6  heavy bosons, pair of like members: every term is zero
Then the numbers of the benchmark are computed and compared with those of the Rust program.

USE:    python3 code/python/pair_forces.py      (standard library only; about ten seconds)
OUTPUT: reports/pair/forces_python.tsv  (quantity, value)
"""
import cmath
import math
import random
import sys
from pathlib import Path

# ---------------------------------------------------------------------------
# small matrix tools (lists of lists of complex numbers)
# ---------------------------------------------------------------------------
Matrix = list[list[complex]]


def zeros(n: int, m: int) -> Matrix:
    return [[0j] * m for _ in range(n)]


def mul(a: Matrix, b: Matrix) -> Matrix:
    n, m, p = len(a), len(b), len(b[0])
    out = zeros(n, p)
    for i in range(n):
        ai = a[i]
        for k in range(m):
            x = ai[k]
            if x != 0:
                bk = b[k]
                oi = out[i]
                for j in range(p):
                    oi[j] += x * bk[j]
    return out


def add(a: Matrix, b: Matrix, fb: complex = 1.0) -> Matrix:
    return [[a[i][j] + fb * b[i][j] for j in range(len(a[0]))] for i in range(len(a))]


def scale(x: complex, a: Matrix) -> Matrix:
    return [[x * y for y in row] for row in a]


def kron(a: Matrix, b: Matrix) -> Matrix:
    n, m, p, q = len(a), len(a[0]), len(b), len(b[0])
    out = zeros(n * p, m * q)
    for i in range(n):
        for j in range(m):
            for k in range(p):
                for l in range(q):
                    out[i * p + k][j * q + l] = a[i][j] * b[k][l]
    return out


def apply(a: Matrix, v: list[complex]) -> list[complex]:
    return [sum(x * y for x, y in zip(row, v)) for row in a]


# ---------------------------------------------------------------------------
# the matrices of the project (chiral basis)
# ---------------------------------------------------------------------------
S0: Matrix = [[1, 0], [0, 1]]
SIG: list[Matrix] = [[[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]]
Z2: Matrix = [[0, 0], [0, 0]]


def blocks(a: Matrix, b: Matrix, c: Matrix, d: Matrix) -> Matrix:
    return [a[0] + b[0], a[1] + b[1], c[0] + d[0], c[1] + d[1]]


G0 = blocks(Z2, S0, S0, Z2)
GAM = [blocks(Z2, sg, scale(-1, sg), Z2) for sg in SIG]
GCH: Matrix = [[-1, 0, 0, 0], [0, -1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]
I4: Matrix = [[1 if i == j else 0 for j in range(4)] for i in range(4)]
ALPHA = [mul(G0, g) for g in GAM]
C_LL = scale(1j, mul(GAM[1], G0))
SING = mul(C_LL, GCH)
E2: Matrix = [[0, 1], [-1, 0]]


def helicity_spinor(k: tuple[float, float, float], hel: int, m: float) -> list[complex]:
    """Dirac spinor of a particle of momentum k, helicity hel = +1 or -1, mass m (chiral basis)."""
    kk = math.sqrt(sum(x * x for x in k))
    eps = math.sqrt(kk * kk + m * m)
    th = math.acos(max(-1.0, min(1.0, k[2] / kk)))
    ph = math.atan2(k[1], k[0])
    if hel > 0:
        chi = [math.cos(th / 2), cmath.exp(1j * ph) * math.sin(th / 2)]
    else:
        chi = [-cmath.exp(-1j * ph) * math.sin(th / 2), math.cos(th / 2)]
    a = math.sqrt(max(0.0, (eps - hel * kk) / (2 * eps)))
    b = math.sqrt(max(0.0, (eps + hel * kk) / (2 * eps)))
    return [a * chi[0], a * chi[1], b * chi[0], b * chi[1]]


class Mode:
    """One one-particle state: momentum, member (0: (+), 1: (-)), helicity, 8-component wave function."""

    def __init__(self, p: tuple[float, float, float], member: int, hel: int, m: float) -> None:
        self.p = p
        self.member = member
        self.hel = hel
        u = helicity_spinor(p, hel, m)
        iso = [1.0, 0.0] if member == 0 else [0.0, 1.0]
        self.wave = [u[a] * iso[i] for a in range(4) for i in range(2)]


def sandwich_table(modes: list[Mode], op: Matrix) -> Matrix:
    """table[a][c] = U_a^dagger . op . U_c for all pairs of modes."""
    n = len(modes)
    out = zeros(n, n)
    for c_ in range(n):
        v = apply(op, modes[c_].wave)
        for a_ in range(n):
            out[a_][c_] = sum(x.conjugate() * y for x, y in zip(modes[a_].wave, v))
    return out


def neg(p: tuple[float, float, float]) -> tuple[float, float, float]:
    return (-p[0], -p[1], -p[2])


def dot(a: tuple[float, float, float], b: tuple[float, float, float]) -> float:
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def pair_state(modes: list[Mode], p: tuple[float, float, float], pmat: Matrix, members: tuple[int, int]) -> dict[tuple[int, int], complex]:
    """The state created by the pair operator Psi^T pmat Psi: first particle at p, second at -p."""
    first = [i for i, md in enumerate(modes) if md.p == p and md.member == members[0]]
    second = [i for i, md in enumerate(modes) if md.p == neg(p) and md.member == members[1]]
    amp: dict[tuple[int, int], complex] = {}
    for i in first:
        pw = apply([list(r) for r in zip(*pmat)], modes[i].wave)      # pmat^T . U_i
        for j in second:
            n_ij = sum(x * y for x, y in zip(pw, modes[j].wave))       # U_i^T pmat U_j
            amp[(i, j)] = n_ij.conjugate()
    norm = math.sqrt(sum(abs(x) ** 2 for x in amp.values()))
    return {key: x / norm for key, x in amp.items()}


class Term:
    """One term of a two-body force: tables of the two vertices and the kind of momentum factor."""

    def __init__(self, ta: Matrix, tb: Matrix, kind: str, i: int = 0, j: int = 0) -> None:
        self.ta, self.tb, self.kind, self.i, self.j = ta, tb, kind, i, j


def element(modes: list[Mode], terms: list[Term], bra: dict[tuple[int, int], complex], ket: dict[tuple[int, int], complex]) -> complex:
    """<bra| V |ket> from the anticommutation rules: (1/2)(v[ijkl] - v[ijlk] - v[jikl] + v[jilk])."""

    def v(a: int, b: int, c_: int, d: int) -> complex:
        tot = 0j
        pa, pc = modes[a].p, modes[c_].p
        t = (pa[0] - pc[0], pa[1] - pc[1], pa[2] - pc[2])        # the momentum transferred
        t2 = dot(t, t)
        for term in terms:
            x = term.ta[a][c_] * term.tb[b][d]
            if x == 0:
                continue
            if term.kind == "one":
                fac = 1.0
            elif term.kind == "transverse":                       # delta_ij - t_i t_j / t^2
                fac = (1.0 if term.i == term.j else 0.0) - t[term.i] * t[term.j] / t2
            elif term.kind == "delta":
                fac = 1.0 if term.i == term.j else 0.0
            else:                                                 # "long": t_i t_j
                fac = t[term.i] * t[term.j]
            tot += x * fac
        return tot

    total = 0j
    for (i, j), aq in bra.items():
        for (k, l), ak in ket.items():
            total += aq.conjugate() * ak * 0.5 * (v(i, j, k, l) - v(i, j, l, k) - v(j, i, k, l) + v(j, i, l, k))
    return total


def all_quantities(k: tuple[float, float, float], q: tuple[float, float, float], m: float, c: float, s: float) -> dict[str, complex]:
    modes = [Mode(p, member, hel, m) for p in (k, neg(k), q, neg(q)) for member in (0, 1) for hel in (1, -1)]
    b8 = kron(G0, S0)
    one8 = kron(I4, S0)
    v_ds = [mul(b8, scale(1j, kron(GCH, SIG[0]))), mul(b8, scale(1j, kron(GCH, SIG[1]))),
            mul(b8, add(scale(1j * c, kron(GCH, SIG[2])), scale(s, one8)))]
    t3 = kron(I4, scale(0.5, SIG[2]))
    y_a = [add(scale(c / 2, kron(I4, SIG[0])), scale(-s / 2, kron(GCH, SIG[1]))),
           add(scale(c / 2, kron(I4, SIG[1])), scale(s / 2, kron(GCH, SIG[0])))]
    al8 = [kron(a, S0) for a in ALPHA]
    tab = lambda op: sandwich_table(modes, op)
    t_vds = [tab(o) for o in v_ds]
    t_t3 = tab(t3)
    t_j3 = [tab(mul(al8[i], t3)) for i in range(3)]
    t_y = [tab(y) for y in y_a]
    t_jy = [[tab(mul(al8[i], y)) for i in range(3)] for y in y_a]
    force_vds = [Term(t, t, "one") for t in t_vds]
    force_zrho = [Term(t_t3, t_t3, "one")]
    force_zjj = [Term(t_j3[i], t_j3[j], "transverse", i, j) for i in range(3) for j in range(3)]
    force_yt = [Term(t, t, "one") for t in t_y]
    force_ys = [Term(t_jy[a][i], t_jy[a][j], "delta", i, j) for a in range(2) for i in range(3) for j in range(3)]
    force_yl = [Term(t_jy[a][i], t_jy[a][j], "long", i, j) for a in range(2) for i in range(3) for j in range(3)]
    p_project = kron(SING, mul(E2, SIG[2]))
    p_like = kron(SING, [[1, 0], [0, 0]])
    bra, ket = pair_state(modes, q, p_project, (0, 1)), pair_state(modes, k, p_project, (0, 1))
    bra_l, ket_l = pair_state(modes, q, p_like, (0, 0)), pair_state(modes, k, p_like, (0, 0))
    return {
        "vds": -element(modes, force_vds, bra, ket),
        "vds_like": -element(modes, force_vds, bra_l, ket_l),
        "z_rho": element(modes, force_zrho, bra, ket),
        "z_jj": element(modes, force_zjj, bra, ket),
        "z_rho_like": element(modes, force_zrho, bra_l, ket_l),
        "y_t": element(modes, force_yt, bra, ket),
        "y_s": element(modes, force_ys, bra, ket),
        "y_l": element(modes, force_yl, bra, ket),
        "y_like": abs(element(modes, force_yt, bra_l, ket_l)) + abs(element(modes, force_ys, bra_l, ket_l)) + abs(element(modes, force_yl, bra_l, ket_l)),
    }


def closed_forms(k: tuple[float, float, float], q: tuple[float, float, float], m: float, c: float, s: float) -> dict[str, float]:
    ek, eq = math.sqrt(dot(k, k) + m * m), math.sqrt(dot(q, q) + m * m)
    ee, kq, c2s2 = ek * eq, dot(k, q), c * c - s * s
    p = (q[0] - k[0], q[1] - k[1], q[2] - k[2])
    pp = (q[0] + k[0], q[1] + k[1], q[2] + k[2])
    p2, pp2 = dot(p, p), dot(pp, pp)
    return {
        "vds": -0.5 * ((1 + 2 * s * s) * m * m / ee - 1 - 3 * kq / ee),
        "vds_like": -((s * s - c * c) + m * m / ee),
        "z_rho": -0.25 * 0.5 * (1 + (kq + m * m) / ee),
        "z_jj": 0.25 * (1 - (m * m + dot(k, p) * dot(q, p) / p2) / ee),
        "z_rho_like": 0.25 * (1 + m * m / ee),
        "y_t": 0.25 * (1 + (m * m * c2s2 - kq) / ee),
        "y_s": -0.25 * (3 + (kq - 3 * m * m * c2s2) / ee),
        "y_l": -0.25 * (pp2 + (pp2 * kq - 2 * dot(pp, k) * dot(pp, q) - pp2 * m * m * c2s2) / ee),
        "y_like": 0.0,
    }


def random_vector(rng: random.Random, rmax: float) -> tuple[float, float, float]:
    while True:
        v = (rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(-1, 1))
        r2 = dot(v, v)
        if 1e-3 < r2 <= 1.0:
            return (v[0] * rmax, v[1] * rmax, v[2] * rmax)


def read_table(path: Path) -> dict[str, float]:
    out: dict[str, float] = {}
    for line in path.read_text().splitlines()[1:]:
        parts = line.split("\t")
        if len(parts) == 2:
            try:
                out[parts[0]] = float(parts[1])
            except ValueError:
                pass
    return out


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    rows: list[tuple[str, str]] = []
    all_ok = True

    print("PART 1. The fermion operators against the closed forms, 120 random cases")
    rng = random.Random(20261205)
    dev: dict[str, float] = {}
    for it in range(120):
        m = rng.uniform(0.1, 1.0)
        th = rng.uniform(0.0, math.pi / 2)
        c, s = math.cos(th), math.sin(th)
        k = random_vector(rng, 1.5)
        q = random_vector(rng, 1.5)
        if it % 4 == 0:                                   # every fourth case with |q| = |k|
            f = math.sqrt(dot(k, k) / dot(q, q))
            q = (q[0] * f, q[1] * f, q[2] * f)
        num, form = all_quantities(k, q, m, c, s), closed_forms(k, q, m, c, s)
        for key, val in num.items():
            dev[key] = max(dev.get(key, 0.0), abs(val - form[key]))
    checks = [
        ("Q1", "V_ds, pair of the project: M/G_P = -(1/2)[(1+2s^2)m^2/(ek eq) - 1 - 3k.q/(ek eq)]", dev["vds"]),
        ("Q2", "V_ds, pair of like members: M/G_P = -[(s^2-c^2) + m^2/(ek eq)]", dev["vds_like"]),
        ("Q3", "zeugon, pair of the project: density-density and transverse current-current factors", max(dev["z_rho"], dev["z_jj"])),
        ("Q4", "zeugon, pair of like members: density-density factor +(1/4)(1 + m^2/(ek eq))", dev["z_rho_like"]),
        ("Q5", "heavy bosons, pair of the project: the factors T, S, L", max(dev["y_t"], dev["y_s"], dev["y_l"])),
        ("Q6", "heavy bosons, pair of like members: every term is zero", dev["y_like"]),
    ]
    for ident, what, x in checks:
        verdict = "verified" if x < 1e-11 else "FAILS"
        all_ok = all_ok and x < 1e-11
        print(f"{ident:<4} {verdict:<9} largest deviation {x:9.2e}   {what}")
        rows.append((f"check {ident}: largest deviation ({what})", f"{x:.3e}"))

    print()
    print("PART 2. The benchmark of the project (first breaking as computed by the Python program dark_breaking.py)")
    fb = read_table(root / "reports" / "dark" / "first_breaking_python.tsv")
    m_ds, ups, m, gp = fb["m_ds"], fb["upsilon_star (minimum of V)"], fb["m_star"], fb["G_P (broken benchmark)"]
    c, s = m_ds / m, ups / m
    mu = 0.6
    kf = math.sqrt(mu * mu - m * m)

    def put(name: str, x: float) -> None:
        print(f"{name:<78} {x:18.12f}")
        rows.append((name, f"{x:.12e}"))

    put("cosine squared", c * c)
    put("sine squared", s * s)
    put("k_F = sqrt(mu_N^2 - m_star^2)", kf)
    # the pairing couplings from the operators: one configuration with q perpendicular to k (so that k.q = 0)
    num = all_quantities((0.0, 0.0, kf), (kf, 0.0, 0.0), m, c, s)
    g_project = -0.5 * gp * num["vds"].real
    g_like = -0.25 * gp * num["vds_like"].real
    put("V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)", g_project)
    put("V_ds, pair of like members, coupling at the Fermi surface", g_like)
    put("V_ds at the Fermi surface: like members minus pair of the project", g_like - g_project)
    slow = all_quantities((0.0, 0.0, 1e-4), (1e-4, 0.0, 0.0), m, c, s)
    put("V_ds, pair of the project, coupling for slow particles (|k| = |q| = 0.0001)", -0.5 * gp * slow["vds"].real)
    put("V_ds, pair of like members, coupling for slow particles (|k| = |q| = 0.0001)", -0.25 * gp * slow["vds_like"].real)
    put("heavy bosons, slow particles (|k| = |q| = 0.0001): T - S, to be compared with c^2/2 + 3 s^2/2", (slow["y_t"] - slow["y_s"]).real)
    put("c^2/2 + 3 s^2/2", c * c / 2 + 1.5 * s * s)

    rust_path = root / "reports" / "pair" / "forces_rust.tsv"
    if rust_path.exists():
        rust = read_table(rust_path)
        pairs = [
            ("V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)", g_project),
            ("V_ds, pair of like members, coupling at the Fermi surface", g_like),
        ]
        worst = max(abs(rust[name] - val) for name, val in pairs)
        put("largest difference from the Rust program (two couplings at the Fermi surface)", worst)
        # the two programs take upsilon_star from two different programs of the first breaking, which agree to 1e-9
        all_ok = all_ok and worst < 1e-6
    else:
        print("the table of the Rust program is not there; comparison skipped")
        all_ok = False

    out = root / "reports" / "pair"
    out.mkdir(parents=True, exist_ok=True)
    with open(out / "forces_python.tsv", "w") as fh:
        fh.write("quantity\tvalue\n")
        for a, b in rows:
            fh.write(f"{a}\t{b}\n")
        fh.write(f"all checks pass (1 = yes)\t{1 if all_ok else 0}\n")
    print()
    print("written reports/pair/forces_python.tsv")
    print("ALL CHECKS VERIFIED" if all_ok else "SOME CHECK FAILS")
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_forces_python -->
Execution record of the program `pair_forces_python`:

```
program         pair_forces_python
language        Python
command         timeout -k 10 360 python3 code/python/pair_forces.py
started (UTC)   2026-12-05T13:49:02Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    23
output sha256   b2e515b2373228d2f00731a8d7fd5fcc76e2febe9062a058d667c04752697280
```

Complete output of this execution (standard output and error output):

~~~~
PART 1. The fermion operators against the closed forms, 120 random cases
Q1   verified  largest deviation  1.78e-15   V_ds, pair of the project: M/G_P = -(1/2)[(1+2s^2)m^2/(ek eq) - 1 - 3k.q/(ek eq)]
Q2   verified  largest deviation  8.88e-16   V_ds, pair of like members: M/G_P = -[(s^2-c^2) + m^2/(ek eq)]
Q3   verified  largest deviation  2.78e-16   zeugon, pair of the project: density-density and transverse current-current factors
Q4   verified  largest deviation  1.67e-16   zeugon, pair of like members: density-density factor +(1/4)(1 + m^2/(ek eq))
Q5   verified  largest deviation  1.03e-15   heavy bosons, pair of the project: the factors T, S, L
Q6   verified  largest deviation  0.00e+00   heavy bosons, pair of like members: every term is zero

PART 2. The benchmark of the project (first breaking as computed by the Python program dark_breaking.py)
cosine squared                                                                     0.013625486654
sine squared                                                                       0.986374513347
k_F = sqrt(mu_N^2 - m_star^2)                                                      0.420143207657
V_ds, pair of the project, coupling at the Fermi surface (k = q = k_F)             3.863313649550
V_ds, pair of like members, coupling at the Fermi surface                         11.118111138935
V_ds at the Fermi surface: like members minus pair of the project                  7.254797489385
V_ds, pair of the project, coupling for slow particles (|k| = |q| = 0.0001)       14.795616485043
V_ds, pair of like members, coupling for slow particles (|k| = |q| = 0.0001)      14.795617291433
heavy bosons, slow particles (|k| = |q| = 0.0001): T - S, to be compared with c^2/2 + 3 s^2/2     1.486374486838
c^2/2 + 3 s^2/2                                                                    1.486374513347
largest difference from the Rust program (two couplings at the Fermi surface)      0.000000036043

written reports/pair/forces_python.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

### A.6 The forces in all four spin states of a member (+) and a member (-) (the fifth consequence of Section 5.1): three programs

The commands, from the top folder of the repository, in this order (the Python and the Wolfram program compare
their numbers with the table that the Rust program writes):

```
(cd code/rust/pair_spin1 && cargo run --release)
python3 code/python/pair_spin1.py
code/scripts/wolfram_run.sh code/wolfram/check_pair_spin1.wls
```

**Exact algebra: the Wolfram program `check_pair_spin1.wls`** (checks W1 to W12; the last two give the tensor operator in the states with orbital angular momentum one and two). It treats the state of spin zero and
the three states of spin one of two particles at rest in the same way as the program of A.5, and compares numbers
for moving particles with the Rust program.

<!-- GQ:FILE code/wolfram/check_pair_spin1.wls -->
File `code/wolfram/check_pair_spin1.wls`:

```
lines    399
bytes    34553
sha256   43af33d708ba4baac6c5cbc7e3ada37e67e25a9ed5bee263c5a765cb88e99fc6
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
   check_pair_spin1.wls  --  PROJECT gq: the forces between a member (+) and a
   member (-) of the dark spinor in the state of SPIN ONE, after the first
   symmetry breaking.  Exact (symbolic) algebra, checks W1 to W8, W10, W11 and W12;
   and one numerical comparison with the Rust program pair_spin1 for moving
   particles, check W9.

   WHY THIS PROGRAM EXISTS.  Until 5 December 2026 the documents of the project
   examined only pairs of spin zero: the pair of the project (one member (+),
   one member (-)) and the pairs of two like members.  A member (+) and a
   member (-) can also form a pair of spin one, which no document had examined.
   This program computes, in exact algebra, the forces in that state.

   SYMBOLS (registry of the MASTER provenance)
     gamma^mu_LL  chiral Dirac matrices; g0 = gamma^0; gCh = diag(-1,-1,1,1) the chirality matrix
     al_j = g0.gamma^j , be = g0 : the matrices of the Dirac Hamiltonian  h(k) = al.k + be m
     Sig_a = gCh.al_a = diag(sigma_a, sigma_a) : twice the spin matrix of a Dirac particle, a = 1, 2, 3
     C_LL = i gamma^2 gamma^0 ; Sing = C_LL gCh : the pairing matrix of spin zero (4x4, real, antisymmetric)
     tau_iota : Pauli matrices on dark isospin; an 8x8 matrix is (Dirac) (x) (isospin), Dirac index slower
     m   : the mass m_star of the dark spinor after the first breaking
     c = cos(theta) = m_ds/m_star ,  s = sin(theta) = upsilon_star/m_star
     k, q : momenta;  ek, eq : the energies;  Lam(k) = (1 + h(k)/ek)/2 : projector on the particle states
     GP  : the quartic coupling G_P of V_ds;  gI : the gauge coupling of dark isospin;  mY : mass of Y^1, Y^2
     p   : the momentum transferred (three components p1, p2, p3)

   THE PAIR STATES.  Two particles at rest, the member (+) and the member (-), have four spin states:
     one of spin zero, with the Dirac wave function  Phi0 = Lam(0).Sing/sqrt2 , and three of spin one,
         Phi1_a = Lam(0).Sig_a.Sing/sqrt2 ,   a = 1, 2, 3
     (in two-component language Phi0 is i sigma_2/sqrt2 and Phi1_a is sigma_a i sigma_2/sqrt2: the three
     states of spin one in the Cartesian basis; a rotation turns the index a like a vector).
     For two moving particles, with the spins measured in the rest frame of each particle (the spinor of a
     moving particle is  u(k) = sqrt(2 ek/(ek+m)) Lam(k) u(0) ):
         Phi1_a(k) = (2 ek/(ek+m)) Lam(k).Phi1_a.Lam(-k)^T ,   and the same formula gives Phi0(k) = Lam(k).Sing/sqrt2 .
     The wave function of the pair in the internal indices of particle 1 and particle 2 is
         W(k) = Phi(k) (x) (chi_+ chi_-^T)   (member (+) with momentum k, member (-) with momentum -k),
     made antisymmetric under the exchange of the two particles.  Phi0 is antisymmetric and Phi1_a is
     symmetric under the exchange of the two Dirac indices; so, for two particles at rest, the pair of spin
     zero is symmetric and the pair of spin one antisymmetric in the dark-isospin labels.

   MATRIX ELEMENTS (as in the program check_pair_forces.wls).  For a force  (coupling) x (O)_1 (O')_2 x D:
        M = coupling x ( D(q-k) dir - D(q+k) exc ),
        dir = Tr[ W(q)^dagger . O . W(k) . O'^T ],   exc = Tr[ W(q)^dagger . O . W(k)^T . O'^T ] .
     M is the potential energy as a function of the momenta (times the volume).

   CHECKS
     W1  the states: Sig_a = diag(sigma_a, sigma_a) commutes with be; Phi0 antisymmetric, Phi1_a symmetric;
         the four states at rest are orthonormal; for moving particles the formula above reproduces
         Phi0(k) = Lam(k).Sing/sqrt2, and the three Phi1_a(k) are orthonormal, orthogonal to Phi0(k), and
         Phi1_a(-k)^T = Phi1_a(k).
     W2  the matrix of sigma_i (particle 1) sigma_j (particle 2) between the states of spin one b and a is
         delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai   (so sigma1.sigma2 = +1), and it is
         -delta_ij in the state of spin zero (sigma1.sigma2 = -3).
     W3  V_ds between two particles at rest:  M = -GP s^2 delta_ab  in the states of spin one, the same value
         -GP s^2 as in the state of spin zero; no element between spin zero and spin one.
     W4  the zeugon between two particles at rest: density-density  -(1/4) delta_ab  (attraction, the same as
         for spin zero); no exchange term.
     W5  the heavy bosons Y^1, Y^2 between two particles at rest, spin one: no direct term; the exchange term
         has the factors   T_ab = -(1/2) c^2 delta_ab   (time components) and
         S_ij,ab = -(1/2) s^2 (delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai)   (space components);
         for spin zero the same computation gives  T = +(1/2) c^2 ,  S_ij = -(1/2) s^2 delta_ij  (check F7 of
         check_pair_forces.wls).  The sign is opposite because the pair of spin one is antisymmetric in the
         dark-isospin labels.  Between the state of spin zero and a state of spin one the time factor is
         zero and the space factor is antisymmetric in i, j; the force contains only delta_ij and p_i p_j,
         so it has no element between spin zero and spin one.
     W6  the static force of the gauge bosons in the state of spin one, with the field of a massive vector
         boson  gI^2 [T - S_ii - p_i p_j S_ij/mY^2]/(p^2 + mY^2):
           -(gI^2/4) delta_ab/p^2 + gI^2 (s^2/3 - c^2/2) delta_ab/(p^2 + mY^2) + gI^2 s^2 delta_ab/(6 mY^2)
           - gI^2 s^2 (p_a p_b - p^2 delta_ab/3)/(mY^2 (p^2 + mY^2)) .
         The first three terms are a central force; the last is a tensor force (its average over the
         directions of p vanishes).
     W7  the tensor force in space: with f = exp(-M r)/(4 pi r),
           (d_a d_b - delta_ab Laplace/3) f = (x_a x_b/r^2 - delta_ab/3) M^2 (1 + 3/(M r) + 3/(M r)^2) f   (r > 0),
         so that the last term of W6 is  + gI^2 s^2 (x_a x_b/r^2 - delta_ab/3)(1 + 3/(mY r) + 3/(mY r)^2) exp(-mY r)/(4 pi r).
     W8  the tensor operator: the matrix  Ten_ab(n) = 2 delta_ab - 6 n_a n_b  (n a unit vector) is the matrix of
         3 (sigma1.n)(sigma2.n) - sigma1.sigma2 in the states of spin one; Ten.Ten = 8 - 2 Ten; its average over
         the directions is zero; n_a n_b - delta_ab/3 = -Ten_ab/6; x_a x_b - r^2 delta_ab/3 is a solution of
         Laplace's equation of degree two (orbital angular momentum two).  With a constant vector e (a state of
         spin one without orbital angular momentum) and  d = Ten.e/sqrt8:  the average of d.d over the directions
         is e.e, and  Ten.d = sqrt8 e - 2 d.  Hence the tensor force couples the state without orbital angular
         momentum to one state with orbital angular momentum two, with the matrix {{0, sqrt8}, {sqrt8, -2}}.
     W9  moving particles: for the benchmark of the project and three pairs of momenta, the matrix elements of
         V_ds, of the zeugon and of the heavy bosons between all four spin states (4 x 4 states, five quantities,
         real and imaginary parts), computed here with the projectors, agree with the numbers of the Rust program
         pair_spin1 (explicit spinors) to 10^-10.  The Rust program must have run before; the mass and the mixing
         angle are read from its table, so that both programs use exactly the same numbers.
     W10 the pair matrix of spin one:  P1_a = (Sing.Sig_a) (x) E  with the antisymmetric 2x2 matrix E = {{0,1},{-1,0}}
         on the dark-isospin label (the pair is Psi^T P1_a Psi).  P1_a is antisymmetric, as a pair matrix of
         anticommuting fields must be.  It is unchanged by every transformation of dark isospin: for each of the
         three generators,  (1 (x) tau_iota)^T P1_a + P1_a (1 (x) tau_iota) = 0 ; so the pair of spin one carries no
         charge of the zeugon and none of the heavy bosons.  (The pair matrix of spin zero, Sing (x) E tau_3, obeys
         this for tau_3 only.)  It is unchanged by the rotation R of check F1 of check_pair_forces.wls that leads
         to the field of mass m_star:  R^T P1_a R = P1_a.  And between two particles at rest it gives the three
         states of spin one:  Lam(0)^T (Sing.Sig_a) Lam(0) = -sqrt2 conj(Phi1_a).
     W11 the states of spin one with orbital angular momentum one.  THE SIGN.  The heavy bosons have no direct
         term (W5): the matrix element of their force between a pair with the relative momentum k and a pair with
         the relative momentum q is  -D(q+k) E,  where D is the function of the momentum transferred and E the
         exchange factor in the spin states, which for slow particles does not depend on the momenta.  For a state
         that is even under k -> -k this is the matrix element of a force  -D E  that acts at the distance r; for
         a state that is odd under k -> -k (odd orbital angular momentum) it is that of the force  +D E.  So for
         odd orbital angular momentum the force of the heavy bosons has the opposite sign: its central part
         attracts, and the tensor operator is multiplied by  -V_ten.  THE VALUES OF THE TENSOR OPERATOR.  A state
         of spin one is a vector function psi_a(n) of the direction n; orbital angular momentum one means that its
         components are linear in n.  Total angular momentum zero: psi = n, and Ten.n = -4 n.  Total angular
         momentum one: psi = e x n with a constant vector e, and Ten.(e x n) = +2 (e x n).  Total angular momentum
         two: psi_P = S.n with a constant symmetric traceless matrix S; the tensor operator couples it to the
         function psi_F = n (n.S.n) - (2/5) S.n, which has orbital angular momentum three:
             Ten.psi_P = -(2/5) psi_P - 6 psi_F ,      Ten.psi_F = -(8/5) psi_F - (36/25) psi_P ,
         and the average of psi_F.psi_F over the directions is 6/25 of that of psi_P.psi_P, so that between the
         two normalized functions the tensor operator is the matrix {{-2/5, -6 sqrt6/5}, {-6 sqrt6/5, -8/5}},
         whose eigenvalues are 2 and -4.  THE RADIAL EQUATION.  x, e x x and S.x solve Laplace's equation (orbital
         angular momentum one), and so does x (x.S.x) - (2/5) r^2 S.x (orbital angular momentum three);
         Laplace[(f(r)/r) psi] = ((f'' - L(L+1) f/r^2)/r) psi  with L(L+1) = 2 and 12.
     W12 the states of spin one with orbital angular momentum two, and the general rule.  THE RULE: the tensor
         operator is the matrix Ten = 2 - 6 n n; on a vector along n it is -4, on a vector perpendicular to n it is +2.
         So, whatever the orbital angular momentum, a state whose spin vector points along n everywhere has the
         value -4 and a state whose spin vector is perpendicular to n everywhere has the value +2; every state is a
         sum of the two kinds.  Total angular momentum two, orbital angular momentum two (the state 3D2):
         psi = n x (S.n) with a constant symmetric traceless matrix S; it is perpendicular to n, so Ten.psi = +2 psi.
         Total angular momentum three (the coupled state 3D3-3G3): psi_D = T.n.n with a constant symmetric traceless
         tensor T of three indices, and psi_G = n (T.n.n.n) - (3/7) T.n.n with orbital angular momentum four:
             Ten.psi_D = -(4/7) psi_D - 6 psi_G ,      Ten.psi_G = -(10/7) psi_G - (72/49) psi_D ,
         the average of psi_G.psi_G over the directions is 12/49 of that of psi_D.psi_D, so that between the two
         normalized functions the tensor operator is {{-4/7, -6 sqrt12/7}, {-6 sqrt12/7, -10/7}}.  The general
         matrix for the total angular momentum J,
             {{-2(J-1)/(2J+1), 6 sqrt(J(J+1))/(2J+1)}, {6 sqrt(J(J+1))/(2J+1), -2(J+2)/(2J+1)}},
         has the trace -2 and the determinant -8 for every J, hence the eigenvalues 2 and -4, and it gives the
         matrices of the checks W8 (J = 1), W11 (J = 2) and of this check (J = 3), up to the sign of the function
         psi_G or psi_F, which is a matter of convention.  THE RADIAL EQUATION: the functions solve Laplace's
         equation, and Laplace[(f(r)/r) psi] = ((f'' - L(L+1) f/r^2)/r) psi with L(L+1) = 6 and 20.
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_pair_spin1.wls   (from the top folder of the repository)
   OUTPUT: reports/pair/spin1_checks_wolfram.tsv  (columns: id, what, verdict)
   =========================================================================== *)

results = {};
record[id_, what_, verdict_] := (AppendTo[results, {id, what, verdict}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]);
ok[b_] := If[TrueQ[b], "verified", "FAILS"];

(* ---- matrices ---- *)
s0 = IdentityMatrix[2]; sg = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
z2 = ConstantArray[0, {2, 2}];
g0 = ArrayFlatten[{{z2, s0}, {s0, z2}}];
gs = Table[ArrayFlatten[{{z2, sg[[j]]}, {-sg[[j]], z2}}], {j, 3}];
gCh = DiagonalMatrix[{-1, -1, 1, 1}];
i4 = IdentityMatrix[4]; i8 = IdentityMatrix[8];
cLL = I gs[[2]] . g0; sing = cLL . gCh;
al = Table[g0 . gs[[j]], {j, 3}]; be = g0;
sig = Table[gCh . al[[a]], {a, 3}];
kp[a_, b_] := KroneckerProduct[a, b];
kd[a_, b_] := KroneckerDelta[a, b];

(* ---- symbols ---- *)
kv = {k1, k2, k3}; pv = {p1, p2, p3};
c = Cos[th]; s = Sin[th];
assum = Element[{k1, k2, k3, p1, p2, p3, th, GP, gI}, Reals] && m > 0 && ek > 0 && mY > 0;
onshell = {ek -> Sqrt[k1^2 + k2^2 + k3^2 + m^2]};
zeroQ[x_] := Union[Flatten[{Simplify[x, assum]}]] === {0};
zeroShellQ[x_] := Union[Flatten[{Simplify[x /. onshell, assum]}]] === {0};
h[kk_] := Sum[kk[[j]] al[[j]], {j, 3}] + m be;
lam[kk_, e_] := (i4 + h[kk]/e)/2;
lam0 = (i4 + be)/2;
phi0 = lam0 . sing/Sqrt[2];
phi1 = Table[lam0 . sig[[a]] . sing/Sqrt[2], {a, 3}];
ct[w_] := ComplexExpand[ConjugateTranspose[w]];
chiP = {1, 0}; chiM = {0, 1};
w0 = kp[phi0, Outer[Times, chiP, chiM]];
w1 = Table[kp[phi1[[a]], Outer[Times, chiP, chiM]], {a, 3}];
dirC[wq_, wk_, o_, op_] := Tr[ct[wq] . o . wk . Transpose[op]];
excC[wq_, wk_, o_, op_] := Tr[ct[wq] . o . Transpose[wk] . Transpose[op]];

(* ---- W1: the states ---- *)
Module[{okA, okB, okC, okD, okE, moving0, moving1},
  okA = And @@ Table[sig[[a]] === ArrayFlatten[{{sg[[a]], z2}, {z2, sg[[a]]}}] && zeroQ[sig[[a]] . be - be . sig[[a]]], {a, 3}];
  okB = zeroQ[Transpose[phi0] + phi0] && And @@ Table[zeroQ[Transpose[phi1[[a]]] - phi1[[a]]], {a, 3}];
  okC = zeroQ[Tr[ct[phi0] . phi0] - 1] && And @@ Flatten[Table[zeroQ[Tr[ct[phi1[[b]]] . phi1[[a]]] - kd[a, b]], {a, 3}, {b, 3}]] &&
        And @@ Table[zeroQ[Tr[ct[phi0] . phi1[[a]]]], {a, 3}];
  moving0 = (2 ek/(ek + m)) lam[kv, ek] . phi0 . Transpose[lam[-kv, ek]];
  moving1 = Table[(2 ek/(ek + m)) lam[kv, ek] . phi1[[a]] . Transpose[lam[-kv, ek]], {a, 3}];
  okD = zeroShellQ[moving0 - lam[kv, ek] . sing/Sqrt[2]];
  okE = And @@ Flatten[Table[zeroShellQ[Tr[ct[moving1[[b]]] . moving1[[a]]] - kd[a, b]], {a, 3}, {b, 3}]] &&
        And @@ Table[zeroShellQ[Tr[ct[moving0] . moving1[[a]]]], {a, 3}] &&
        And @@ Table[zeroShellQ[Transpose[moving1[[a]] /. Thread[kv -> -kv]] - moving1[[a]]], {a, 3}];
  record["W1", "states: Sig_a = diag(sigma_a, sigma_a) commutes with be; Phi0 antisymmetric, Phi1_a symmetric; the four states at rest orthonormal; for moving particles (2 ek/(ek+m)) Lam(k).Phi.Lam(-k)^T gives Phi0(k) = Lam(k).Sing/sqrt2 and three orthonormal Phi1_a(k), orthogonal to Phi0(k), with Phi1_a(-k)^T = Phi1_a(k)",
   ok[okA && okB && okC && okD && okE]]];

(* ---- W2: the spin matrices in the pair states ---- *)
Module[{sp0, sp1, me, okA, okB},
  sp0 = I sg[[2]]/Sqrt[2]; sp1 = Table[sg[[a]] . (I sg[[2]])/Sqrt[2], {a, 3}];
  me[bra_, ket_, i_, j_] := Tr[ConjugateTranspose[bra] . sg[[i]] . ket . Transpose[sg[[j]]]];
  okA = And @@ Flatten[Table[me[sp1[[b]], sp1[[a]], i, j] === kd[a, b] kd[i, j] - kd[b, i] kd[a, j] - kd[b, j] kd[a, i], {a, 3}, {b, 3}, {i, 3}, {j, 3}]];
  okB = And @@ Flatten[Table[me[sp0, sp0, i, j] === -kd[i, j], {i, 3}, {j, 3}]];
  record["W2", "spin matrices: <b| sigma_i(1) sigma_j(2) |a> = delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai in the states of spin one (sigma1.sigma2 = +1), and -delta_ij in the state of spin zero (sigma1.sigma2 = -3)",
   ok[okA && okB]]];

(* ---- vertices in the mass basis (8x8, including gamma^0 of Psibar) ---- *)
b8 = kp[g0, s0];
oV = {b8 . (I kp[gCh, sg[[1]]]), b8 . (I kp[gCh, sg[[2]]]), b8 . (c I kp[gCh, sg[[3]]] + s i8)};
mVds[wq_, wk_] := -GP Sum[dirC[wq, wk, oV[[n]], oV[[n]]] - excC[wq, wk, oV[[n]], oV[[n]]], {n, 3}];

(* ---- W3: V_ds at rest ---- *)
Module[{okA, okB, okC},
  okA = And @@ Flatten[Table[zeroQ[mVds[w1[[b]], w1[[a]]] + GP s^2 kd[a, b]], {a, 3}, {b, 3}]];
  okB = zeroQ[mVds[w0, w0] + GP s^2];
  okC = And @@ Table[zeroQ[mVds[w0, w1[[a]]]] && zeroQ[mVds[w1[[a]], w0]], {a, 3}];
  record["W3", "V_ds between a member (+) and a member (-) at rest: M = -GP s^2 delta_ab in the states of spin one, -GP s^2 in the state of spin zero, no element between them: the same attraction of zero range in all four spin states",
   ok[okA && okB && okC]]];

(* ---- W4: the zeugon at rest ---- *)
Module[{t3 = kp[i4, sg[[3]]/2], okA, okB},
  okA = And @@ Flatten[Table[zeroQ[dirC[w1[[b]], w1[[a]], t3, t3] + kd[a, b]/4], {a, 3}, {b, 3}]] && zeroQ[dirC[w0, w0, t3, t3] + 1/4];
  okB = And @@ Flatten[Table[zeroQ[excC[w1[[b]], w1[[a]], t3, t3]], {a, 3}, {b, 3}]];
  record["W4", "zeugon between a member (+) and a member (-) at rest: density-density -(1/4) delta_ab in the states of spin one, -(1/4) in the state of spin zero; no exchange term: the zeugon attracts equally in all four spin states",
   ok[okA && okB]]];

(* ---- W5: the heavy bosons at rest ---- *)
vy = {(c kp[i4, sg[[1]]] - s kp[gCh, sg[[2]]])/2, (c kp[i4, sg[[2]]] + s kp[gCh, sg[[1]]])/2};
tt1 = Table[-Sum[excC[w1[[b]], w1[[a]], vy[[n]], vy[[n]]], {n, 2}], {b, 3}, {a, 3}];
ss1 = Table[-Sum[excC[w1[[b]], w1[[a]], kp[al[[i]], s0] . vy[[n]], kp[al[[j]], s0] . vy[[n]]], {n, 2}], {b, 3}, {a, 3}, {i, 3}, {j, 3}];
tt0 = -Sum[excC[w0, w0, vy[[n]], vy[[n]]], {n, 2}];
ss0 = Table[-Sum[excC[w0, w0, kp[al[[i]], s0] . vy[[n]], kp[al[[j]], s0] . vy[[n]]], {n, 2}], {i, 3}, {j, 3}];
Module[{okA, okB, okC, okD, okE},
  okA = And @@ Flatten[Table[zeroQ[dirC[w1[[b]], w1[[a]], vy[[n]], vy[[n]]]], {a, 3}, {b, 3}, {n, 2}]] &&
        And @@ Flatten[Table[zeroQ[dirC[w1[[b]], w1[[a]], kp[al[[i]], s0] . vy[[n]], kp[al[[j]], s0] . vy[[n]]]], {a, 3}, {b, 3}, {n, 2}, {i, 3}, {j, 3}]];
  okB = And @@ Flatten[Table[zeroQ[tt1[[b, a]] + c^2 kd[a, b]/2], {a, 3}, {b, 3}]];
  okC = And @@ Flatten[Table[zeroQ[ss1[[b, a, i, j]] + (s^2/2) (kd[a, b] kd[i, j] - kd[b, i] kd[a, j] - kd[b, j] kd[a, i])], {a, 3}, {b, 3}, {i, 3}, {j, 3}]];
  okD = zeroQ[tt0 - c^2/2] && And @@ Flatten[Table[zeroQ[ss0[[i, j]] + (s^2/2) kd[i, j]], {i, 3}, {j, 3}]];
  (* between spin zero and spin one: the time factor vanishes and the space factor is antisymmetric in i, j *)
  okE = And @@ Flatten[Table[zeroQ[Sum[excC[w0, w1[[a]], vy[[n]], vy[[n]]], {n, 2}]] &&
        zeroQ[Sum[excC[w0, w1[[a]], kp[al[[i]], s0] . vy[[n]], kp[al[[j]], s0] . vy[[n]]] +
                  excC[w0, w1[[a]], kp[al[[j]], s0] . vy[[n]], kp[al[[i]], s0] . vy[[n]]], {n, 2}]], {a, 3}, {i, 3}, {j, 3}]];
  record["W5", "heavy bosons between a member (+) and a member (-) at rest: no direct term; exchange factors in the states of spin one T_ab = -(1/2) c^2 delta_ab, S_ij,ab = -(1/2) s^2 (delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai); in the state of spin zero T = +(1/2) c^2, S_ij = -(1/2) s^2 delta_ij; between spin zero and spin one the time factor is zero and the space factor is antisymmetric in i, j, so that it drops out of the force",
   ok[okA && okB && okC && okD && okE]]];

(* ---- W6: the static force in the state of spin one ---- *)
Module[{p2, force, form, cen, ten, okA, okB, okC, force0},
  p2 = pv . pv;
  force = Table[-(gI^2/4) kd[a, b]/p2 + gI^2 (tt1[[b, a]] - Sum[ss1[[b, a, i, i]], {i, 3}] - Sum[pv[[i]] pv[[j]] ss1[[b, a, i, j]], {i, 3}, {j, 3}]/mY^2)/(p2 + mY^2), {b, 3}, {a, 3}];
  cen = -(gI^2/4)/p2 + gI^2 (s^2/3 - c^2/2)/(p2 + mY^2) + gI^2 s^2/(6 mY^2);
  ten = Table[-gI^2 s^2 (pv[[a]] pv[[b]] - p2 kd[a, b]/3)/(mY^2 (p2 + mY^2)), {b, 3}, {a, 3}];
  okA = zeroQ[force - (cen IdentityMatrix[3] + ten)];
  okB = zeroQ[Tr[ten]];
  (* the same construction for spin zero reproduces the force of check F7 *)
  force0 = -(gI^2/4)/p2 + gI^2 (tt0 - Sum[ss0[[i, i]], {i, 3}] - Sum[pv[[i]] pv[[j]] ss0[[i, j]], {i, 3}, {j, 3}]/mY^2)/(p2 + mY^2);
  okC = zeroQ[force0 - (-(gI^2/4)/p2 + (gI^2/2) (1 + s^2)/(p2 + mY^2) + gI^2 s^2/(2 mY^2))];
  record["W6", "static force of the gauge bosons in the states of spin one: -(gI^2/4) delta_ab/p^2 + gI^2 (s^2/3 - c^2/2) delta_ab/(p^2 + mY^2) + gI^2 s^2 delta_ab/(6 mY^2) - gI^2 s^2 (p_a p_b - p^2 delta_ab/3)/(mY^2 (p^2 + mY^2)); the last term has no trace (tensor force); the same construction gives for spin zero -(gI^2/4)/p^2 + (gI^2/2)(1 + s^2)/(p^2 + mY^2) + gI^2 s^2/(2 mY^2)",
   ok[okA && okB && okC]]];

(* ---- W7: the tensor force in space ---- *)
Module[{xv = {x1, x2, x3}, r, f, mm, lhs, rhs, okA},
  r = Sqrt[x1^2 + x2^2 + x3^2];
  f = Exp[-mm r]/(4 Pi r);
  lhs = Table[D[f, xv[[a]], xv[[b]]] - kd[a, b] Sum[D[f, {xv[[i]], 2}], {i, 3}]/3, {a, 3}, {b, 3}];
  rhs = Table[(xv[[a]] xv[[b]]/r^2 - kd[a, b]/3) mm^2 (1 + 3/(mm r) + 3/(mm r)^2) f, {a, 3}, {b, 3}];
  okA = Union[Flatten[Simplify[lhs - rhs, Element[{x1, x2, x3}, Reals] && mm > 0]]] === {0};
  record["W7", "tensor force in space: (d_a d_b - delta_ab Laplace/3) exp(-M r)/(4 pi r) = (x_a x_b/r^2 - delta_ab/3) M^2 (1 + 3/(M r) + 3/(M r)^2) exp(-M r)/(4 pi r) for r > 0; so the tensor term of W6 is + gI^2 s^2 (x_a x_b/r^2 - delta_ab/3)(1 + 3/(mY r) + 3/(mY r)^2) exp(-mY r)/(4 pi r)",
   ok[okA]]];

(* ---- W8: the tensor operator ---- *)
Module[{nv, ten, sp1, s12, okA, okB, okC, okD, okE, okF, ev = {e1, e2, e3}, dv, avg, xv = {x1, x2, x3}, poly},
  nv = {Sin[tha] Cos[pha], Sin[tha] Sin[pha], Cos[tha]};
  ten = Table[2 kd[a, b] - 6 nv[[a]] nv[[b]], {a, 3}, {b, 3}];
  sp1 = Table[sg[[a]] . (I sg[[2]])/Sqrt[2], {a, 3}];
  s12 = Table[3 Sum[nv[[i]] nv[[j]] Tr[ConjugateTranspose[sp1[[b]]] . sg[[i]] . sp1[[a]] . Transpose[sg[[j]]]], {i, 3}, {j, 3}] -
              Sum[Tr[ConjugateTranspose[sp1[[b]]] . sg[[i]] . sp1[[a]] . Transpose[sg[[i]]]], {i, 3}], {b, 3}, {a, 3}];
  okA = Union[Flatten[Simplify[s12 - ten]]] === {0};
  okB = Union[Flatten[Simplify[ten . ten - (8 IdentityMatrix[3] - 2 ten)]]] === {0};
  avg[x_] := Integrate[x Sin[tha], {tha, 0, Pi}, {pha, 0, 2 Pi}]/(4 Pi);
  okC = Union[Flatten[Map[avg, ten, {2}]]] === {0};
  dv = ten . ev/Sqrt[8];
  okD = Simplify[avg[Expand[dv . dv]] - ev . ev] === 0;
  okE = Union[Flatten[Simplify[ten . dv - (Sqrt[8] ev - 2 dv)]]] === {0};
  poly = Table[xv[[a]] xv[[b]] - (xv . xv) kd[a, b]/3, {a, 3}, {b, 3}];
  okF = Union[Flatten[Simplify[Sum[D[poly, {xv[[i]], 2}], {i, 3}]]]] === {0};
  record["W8", "tensor operator: Ten_ab(n) = 2 delta_ab - 6 n_a n_b is the matrix of 3 (sigma1.n)(sigma2.n) - sigma1.sigma2 in the states of spin one; Ten.Ten = 8 - 2 Ten; average over the directions zero; x_a x_b - r^2 delta_ab/3 solves Laplace's equation (orbital angular momentum two); with d = Ten.e/sqrt8: average of d.d is e.e and Ten.d = sqrt8 e - 2 d, so the tensor force couples the two states with the matrix {{0, sqrt8}, {sqrt8, -2}}",
   ok[okA && okB && okC && okD && okE && okF]]];

(* ---- W9: moving particles, numbers, against the Rust program ---- *)
Module[{file = "reports/pair/spin1_forces_rust.tsv", rust, mN, cN, sN, cases, worst = 0, count = 0, movingN, wN, t3 = kp[i4, sg[[3]]/2], vyN, oVN, eN,
        kq, qq, pp, wk, wq, vds, zrho, yt, ysm, tr, lo, tag, cmp},
  If[! FileExistsQ[file],
   record["W9", "moving particles: the table of the Rust program pair_spin1 is not there; run that program first", "FAILS"],
   rust = Association[Rule @@@ Select[Rest[Import[file, "TSV"]], Length[#] == 2 &]];
   mN = SetPrecision[rust["m_star"], 30]; cN = SetPrecision[rust["cosine of the mixing angle, m_ds/m_star"], 30];
   sN = SetPrecision[rust["sine of the mixing angle, upsilon_star/m_star"], 30];
   cases = {{{1/10, -1/5, 3/10}, {1/4, 3/20, -1/10}}, {{0, 0, 2/5}, {2/5, 0, 0}}, {{3/10, 2/5, 1/2}, {-3/5, 1/5, 7/10}}};
   eN[kk_] := Sqrt[kk . kk + mN^2];
   (* the wave functions of the four spin states for a pair with the member (+) at momentum kk *)
   movingN[n_, kk_] := (2 eN[kk]/(eN[kk] + mN)) (lam[kk, eN[kk]] /. m -> mN) . If[n == 0, phi0, phi1[[n]]] . Transpose[lam[-kk, eN[kk]] /. m -> mN];
   wN[n_, kk_] := kp[movingN[n, kk], Outer[Times, chiP, chiM]];
   vyN = {(cN kp[i4, sg[[1]]] - sN kp[gCh, sg[[2]]])/2, (cN kp[i4, sg[[2]]] + sN kp[gCh, sg[[1]]])/2};
   oVN = {b8 . (I kp[gCh, sg[[1]]]), b8 . (I kp[gCh, sg[[2]]]), b8 . (cN I kp[gCh, sg[[3]]] + sN i8)};
   cmp[name_, x_] := (worst = Max[worst, Abs[Re[x] - rust[name <> " re"]], Abs[Im[x] - rust[name <> " im"]]]; count += 2);
   Do[
    {kq, qq} = cases[[ic]]; pp = kq + qq;
    Do[
     wk = wN[na, kq]; wq = wN[nb, qq];
     vds = -Sum[dirC[wq, wk, oVN[[n]], oVN[[n]]] - excC[wq, wk, oVN[[n]], oVN[[n]]], {n, 3}];
     zrho = dirC[wq, wk, t3, t3] - excC[wq, wk, t3, t3];
     yt = Sum[dirC[wq, wk, vyN[[n]], vyN[[n]]] - excC[wq, wk, vyN[[n]], vyN[[n]]], {n, 2}];
     ysm = Table[Sum[dirC[wq, wk, kp[al[[i]], s0] . vyN[[n]], kp[al[[j]], s0] . vyN[[n]]] - excC[wq, wk, kp[al[[i]], s0] . vyN[[n]], kp[al[[j]], s0] . vyN[[n]]], {n, 2}], {i, 3}, {j, 3}];
     tr = Tr[ysm]; lo = pp . ysm . pp;
     tag = "case " <> ToString[ic] <> " <" <> ToString[nb] <> "|" <> ToString[na] <> ">";
     cmp[tag <> " vds", vds]; cmp[tag <> " zrho", zrho]; cmp[tag <> " yt", yt]; cmp[tag <> " ys trace", tr]; cmp[tag <> " ys longitudinal", lo],
     {nb, 0, 3}, {na, 0, 3}],
    {ic, 3}];
   Print["W9: ", count, " numbers compared with the Rust program; largest difference ", ToString[N[worst], InputForm]];
   record["W9", "moving particles, benchmark, three pairs of momenta, 4 x 4 spin states, five quantities (" <> ToString[count] <> " numbers): the projector computation agrees with the Rust program pair_spin1 to 10^-10",
    ok[worst < 10^-10]]]];

(* ---- W10: the pair matrix of spin one ---- *)
Module[{e2 = {{0, 1}, {-1, 0}}, p1, p0, gen, rr, okA, okB, okC, okD, okE},
  p1 = Table[kp[sing . sig[[a]], e2], {a, 3}];
  p0 = kp[sing, e2 . sg[[3]]];
  gen = Table[kp[i4, sg[[n]]], {n, 3}];
  okA = And @@ Table[zeroQ[Transpose[p1[[a]]] + p1[[a]]], {a, 3}] && zeroQ[Transpose[p0] + p0];
  okB = And @@ Flatten[Table[zeroQ[Transpose[gen[[n]]] . p1[[a]] + p1[[a]] . gen[[n]]], {a, 3}, {n, 3}]];
  okC = zeroQ[Transpose[gen[[3]]] . p0 + p0 . gen[[3]]] && ! zeroQ[Transpose[gen[[1]]] . p0 + p0 . gen[[1]]] && ! zeroQ[Transpose[gen[[2]]] . p0 + p0 . gen[[2]]];
  rr = Cos[th/2] i8 - I Sin[th/2] kp[gCh, sg[[3]]];
  okD = And @@ Table[zeroQ[Transpose[rr] . p1[[a]] . rr - p1[[a]]], {a, 3}];
  okE = And @@ Table[zeroQ[Transpose[lam0] . sing . sig[[a]] . lam0 + Sqrt[2] Conjugate[phi1[[a]]]], {a, 3}];
  record["W10", "pair matrix of spin one, P1_a = (Sing.Sig_a) (x) E: antisymmetric; unchanged by all three generators of dark isospin (no charge of the zeugon, none of the heavy bosons), whereas the pair matrix of spin zero is unchanged by tau_3 only; unchanged by the rotation to the field of mass m_star; between two particles at rest it gives the three states of spin one, Lam(0)^T (Sing.Sig_a) Lam(0) = -sqrt2 conj(Phi1_a)",
   ok[okA && okB && okC && okD && okE]]];

(* ---- W11: the states of spin one with orbital angular momentum one ---- *)
Module[{nv, xv = {x1, x2, x3}, ev = {e1, e2, e3}, r, ten, sm, psiP, psiF, avg, nP, nF, polyF, zer, f, lap, okA, okB, okC, okD, okE, okF, okG},
  nv = {Sin[tha] Cos[pha], Sin[tha] Sin[pha], Cos[tha]};
  ten = Table[2 kd[a, b] - 6 nv[[a]] nv[[b]], {a, 3}, {b, 3}];
  zer[x_] := Union[Flatten[{Simplify[x]}]] === {0};
  okA = zer[ten . nv + 4 nv];
  okB = zer[ten . Cross[ev, nv] - 2 Cross[ev, nv]];
  sm = {{s11, s12, s13}, {s12, s22, s23}, {s13, s23, -s11 - s22}};
  psiP = sm . nv; psiF = nv (nv . sm . nv) - (2/5) sm . nv;
  okC = zer[ten . psiP - (-(2/5) psiP - 6 psiF)] && zer[ten . psiF - (-(8/5) psiF - (36/25) psiP)];
  avg[x_] := Integrate[x Sin[tha], {tha, 0, Pi}, {pha, 0, 2 Pi}]/(4 Pi);
  nP = avg[Expand[psiP . psiP]]; nF = avg[Expand[psiF . psiF]];
  okD = Simplify[nF - (6/25) nP] === 0 && Simplify[avg[Expand[psiP . psiF]]] === 0;
  (* between the normalized functions: off-diagonal elements -6 sqrt(nF/nP) and -(36/25) sqrt(nP/nF), both -6 sqrt6/5 *)
  okE = Simplify[-6 Sqrt[6/25] + 6 Sqrt[6]/5] === 0 && Simplify[-(36/25) Sqrt[25/6] + 6 Sqrt[6]/5] === 0 &&
        Sort[Eigenvalues[{{-2/5, -6 Sqrt[6]/5}, {-6 Sqrt[6]/5, -8/5}}]] === {-4, 2};
  (* Laplace's equation, and the radial Laplacian *)
  r = Sqrt[x1^2 + x2^2 + x3^2];
  polyF = xv (xv . sm . xv) - (2/5) (xv . xv) sm . xv;
  lap[v_] := Table[Sum[D[v[[a]], {xv[[i]], 2}], {i, 3}], {a, 3}];
  okF = zer[lap[xv]] && zer[lap[Cross[ev, xv]]] && zer[lap[sm . xv]] && zer[lap[polyF]];
  okG = Union[Flatten[Simplify[lap[(f[r]/r) xv/r] - ((f''[r] - 2 f[r]/r^2)/r) xv/r, Element[{x1, x2, x3}, Reals]]]] === {0} &&
        Union[Flatten[Simplify[lap[(f[r]/r) polyF/r^3] - ((f''[r] - 12 f[r]/r^2)/r) polyF/r^3, Element[{x1, x2, x3, s11, s12, s13, s22, s23}, Reals]]]] === {0};
  record["W11", "spin one with orbital angular momentum one: the tensor operator is -4 for total angular momentum zero (psi = n), +2 for total angular momentum one (psi = e x n), and for total angular momentum two it couples psi_P = S.n to psi_F = n (n.S.n) - (2/5) S.n: Ten.psi_P = -(2/5) psi_P - 6 psi_F, Ten.psi_F = -(8/5) psi_F - (36/25) psi_P, norms in the ratio 6/25, so that between normalized functions it is {{-2/5, -6 sqrt6/5}, {-6 sqrt6/5, -8/5}} with the eigenvalues 2 and -4; the functions solve Laplace's equation with orbital angular momentum one and three, and Laplace[(f/r) psi] = ((f'' - L(L+1) f/r^2)/r) psi with L(L+1) = 2 and 12",
   ok[okA && okB && okC && okD && okE && okF && okG]]];

(* ---- W12: the states of spin one with orbital angular momentum two, and the general rule ---- *)
Module[{nv, xv = {x1, x2, x3}, vv = {v1, v2, v3}, r, ten, sm, tsym, t3, psi2, psiD, psiG, tnnn, avg, nD, nG, polyD, polyG, poly2, zer, f, lap, jj, mat,
   okA, okB, okC, okD, okE, okF, okG},
  nv = {Sin[tha] Cos[pha], Sin[tha] Sin[pha], Cos[tha]};
  ten = Table[2 kd[a, b] - 6 nv[[a]] nv[[b]], {a, 3}, {b, 3}];
  zer[x_] := Union[Flatten[{Simplify[x]}]] === {0};
  (* the rule: -4 along n, +2 perpendicular to n, for an arbitrary vector v *)
  okA = zer[ten . (nv (nv . vv)) + 4 nv (nv . vv)] && zer[ten . (vv - nv (nv . vv)) - 2 (vv - nv (nv . vv))];
  (* 3D2 *)
  sm = {{s11, s12, s13}, {s12, s22, s23}, {s13, s23, -s11 - s22}};
  psi2 = Cross[nv, sm . nv];
  okB = zer[nv . psi2] && zer[ten . psi2 - 2 psi2];
  (* 3D3-3G3: a symmetric traceless tensor of three indices has seven independent components *)
  tsym = Table[tt @@ Sort[{a, b, c}], {a, 3}, {b, 3}, {c, 3}];
  t3 = tsym /. First[Solve[Table[Sum[tsym[[a, a, b]], {a, 3}], {b, 3}] == {0, 0, 0}, {tt[1, 3, 3], tt[2, 3, 3], tt[3, 3, 3]}]];
  psiD = (t3 . nv) . nv; tnnn = psiD . nv; psiG = nv tnnn - (3/7) psiD;
  okC = zer[ten . psiD - (-(4/7) psiD - 6 psiG)] && zer[ten . psiG - (-(10/7) psiG - (72/49) psiD)];
  avg[x_] := Integrate[x Sin[tha], {tha, 0, Pi}, {pha, 0, 2 Pi}]/(4 Pi);
  nD = avg[Expand[psiD . psiD]]; nG = avg[Expand[psiG . psiG]];
  okD = Simplify[nG - (12/49) nD] === 0 && Simplify[avg[Expand[psiD . psiG]]] === 0 &&
        Simplify[-6 Sqrt[12/49] + 6 Sqrt[12]/7] === 0 && Simplify[-(72/49) Sqrt[49/12] + 6 Sqrt[12]/7] === 0;
  (* the general matrix: trace -2 and determinant -8 for every J; its values for J = 1, 2, 3 *)
  mat[j_] := {{-2 (j - 1)/(2 j + 1), 6 Sqrt[j (j + 1)]/(2 j + 1)}, {6 Sqrt[j (j + 1)]/(2 j + 1), -2 (j + 2)/(2 j + 1)}};
  okE = Simplify[Tr[mat[jj]] + 2] === 0 && Simplify[Det[mat[jj]] + 8, jj > 0] === 0 &&
        Simplify[mat[1] - {{0, Sqrt[8]}, {Sqrt[8], -2}}] === {{0, 0}, {0, 0}} &&
        Simplify[mat[2] - {{-2/5, 6 Sqrt[6]/5}, {6 Sqrt[6]/5, -8/5}}] === {{0, 0}, {0, 0}} &&
        Simplify[mat[3] - {{-4/7, 6 Sqrt[12]/7}, {6 Sqrt[12]/7, -10/7}}] === {{0, 0}, {0, 0}};
  (* Laplace's equation, and the radial Laplacian *)
  r = Sqrt[x1^2 + x2^2 + x3^2];
  poly2 = Cross[xv, sm . xv]; polyD = (t3 . xv) . xv; polyG = xv (polyD . xv) - (3/7) (xv . xv) polyD;
  lap[v_] := Table[Sum[D[v[[a]], {xv[[i]], 2}], {i, 3}], {a, 3}];
  okF = zer[lap[poly2]] && zer[lap[polyD]] && zer[lap[polyG]];
  okG = Union[Flatten[Simplify[lap[(f[r]/r) polyD/r^2] - ((f''[r] - 6 f[r]/r^2)/r) polyD/r^2]]] === {0} &&
        Union[Flatten[Simplify[lap[(f[r]/r) poly2/r^2] - ((f''[r] - 6 f[r]/r^2)/r) poly2/r^2]]] === {0} &&
        Union[Flatten[Simplify[lap[(f[r]/r) polyG/r^4] - ((f''[r] - 20 f[r]/r^2)/r) polyG/r^4]]] === {0};
  record["W12", "spin one with orbital angular momentum two, and the rule: Ten = 2 - 6 n n is -4 on a vector along n and +2 on a vector perpendicular to n; the state 3D2, psi = n x (S.n), is perpendicular to n and has Ten = +2; for the total angular momentum three, psi_D = T.n.n and psi_G = n (T.n.n.n) - (3/7) T.n.n obey Ten.psi_D = -(4/7) psi_D - 6 psi_G, Ten.psi_G = -(10/7) psi_G - (72/49) psi_D, norms in the ratio 12/49, so that between normalized functions the matrix is {{-4/7, -6 sqrt12/7}, {-6 sqrt12/7, -10/7}}; the general matrix for the total angular momentum J has the trace -2 and the determinant -8 and gives the matrices for J = 1, 2, 3; the functions solve Laplace's equation, and Laplace[(f/r) psi] = ((f'' - L(L+1) f/r^2)/r) psi with L(L+1) = 6 and 20",
   ok[okA && okB && okC && okD && okE && okF && okG]];
  If[! (okA && okB && okC && okD && okE && okF && okG), Print["   parts of W12: ", {okA, okB, okC, okD, okE, okF, okG}]]];

If[! DirectoryQ["reports/pair"], CreateDirectory["reports/pair"]];
Export["reports/pair/spin1_checks_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/pair/spin1_checks_wolfram.tsv"];
Print[If[And @@ (#[[3]] === "verified" & /@ results), "ALL CHECKS VERIFIED", "SOME CHECK FAILS"]];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_spin1_wolfram -->
Execution record of the program `pair_spin1_wolfram`:

```
program         pair_spin1_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/check_pair_spin1.wls
started (UTC)   2026-12-05T13:49:03Z
run time        57 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    15
output sha256   1cb64110f5f1aa91b9d2287bc7a27c175389c0fe24bb24456627707a9565a5b9
```

Complete output of this execution (standard output and error output):

~~~~
W1   verified  states: Sig_a = diag(sigma_a, sigma_a) commutes with be; Phi0 antisymmetric, Phi1_a symmetric; the four states at rest orthonormal; for moving particles (2 ek/(ek+m)) Lam(k).Phi.Lam(-k)^T gives Phi0(k) = Lam(k).Sing/sqrt2 and three orthonormal Phi1_a(k), orthogonal to Phi0(k), with Phi1_a(-k)^T = Phi1_a(k)
W2   verified  spin matrices: <b| sigma_i(1) sigma_j(2) |a> = delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai in the states of spin one (sigma1.sigma2 = +1), and -delta_ij in the state of spin zero (sigma1.sigma2 = -3)
W3   verified  V_ds between a member (+) and a member (-) at rest: M = -GP s^2 delta_ab in the states of spin one, -GP s^2 in the state of spin zero, no element between them: the same attraction of zero range in all four spin states
W4   verified  zeugon between a member (+) and a member (-) at rest: density-density -(1/4) delta_ab in the states of spin one, -(1/4) in the state of spin zero; no exchange term: the zeugon attracts equally in all four spin states
W5   verified  heavy bosons between a member (+) and a member (-) at rest: no direct term; exchange factors in the states of spin one T_ab = -(1/2) c^2 delta_ab, S_ij,ab = -(1/2) s^2 (delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai); in the state of spin zero T = +(1/2) c^2, S_ij = -(1/2) s^2 delta_ij; between spin zero and spin one the time factor is zero and the space factor is antisymmetric in i, j, so that it drops out of the force
W6   verified  static force of the gauge bosons in the states of spin one: -(gI^2/4) delta_ab/p^2 + gI^2 (s^2/3 - c^2/2) delta_ab/(p^2 + mY^2) + gI^2 s^2 delta_ab/(6 mY^2) - gI^2 s^2 (p_a p_b - p^2 delta_ab/3)/(mY^2 (p^2 + mY^2)); the last term has no trace (tensor force); the same construction gives for spin zero -(gI^2/4)/p^2 + (gI^2/2)(1 + s^2)/(p^2 + mY^2) + gI^2 s^2/(2 mY^2)
W7   verified  tensor force in space: (d_a d_b - delta_ab Laplace/3) exp(-M r)/(4 pi r) = (x_a x_b/r^2 - delta_ab/3) M^2 (1 + 3/(M r) + 3/(M r)^2) exp(-M r)/(4 pi r) for r > 0; so the tensor term of W6 is + gI^2 s^2 (x_a x_b/r^2 - delta_ab/3)(1 + 3/(mY r) + 3/(mY r)^2) exp(-mY r)/(4 pi r)
W8   verified  tensor operator: Ten_ab(n) = 2 delta_ab - 6 n_a n_b is the matrix of 3 (sigma1.n)(sigma2.n) - sigma1.sigma2 in the states of spin one; Ten.Ten = 8 - 2 Ten; average over the directions zero; x_a x_b - r^2 delta_ab/3 solves Laplace's equation (orbital angular momentum two); with d = Ten.e/sqrt8: average of d.d is e.e and Ten.d = sqrt8 e - 2 d, so the tensor force couples the two states with the matrix {{0, sqrt8}, {sqrt8, -2}}
W9: 480 numbers compared with the Rust program; largest difference 3.1952218648712005*^-13
W9   verified  moving particles, benchmark, three pairs of momenta, 4 x 4 spin states, five quantities (480 numbers): the projector computation agrees with the Rust program pair_spin1 to 10^-10
W10  verified  pair matrix of spin one, P1_a = (Sing.Sig_a) (x) E: antisymmetric; unchanged by all three generators of dark isospin (no charge of the zeugon, none of the heavy bosons), whereas the pair matrix of spin zero is unchanged by tau_3 only; unchanged by the rotation to the field of mass m_star; between two particles at rest it gives the three states of spin one, Lam(0)^T (Sing.Sig_a) Lam(0) = -sqrt2 conj(Phi1_a)
W11  verified  spin one with orbital angular momentum one: the tensor operator is -4 for total angular momentum zero (psi = n), +2 for total angular momentum one (psi = e x n), and for total angular momentum two it couples psi_P = S.n to psi_F = n (n.S.n) - (2/5) S.n: Ten.psi_P = -(2/5) psi_P - 6 psi_F, Ten.psi_F = -(8/5) psi_F - (36/25) psi_P, norms in the ratio 6/25, so that between normalized functions it is {{-2/5, -6 sqrt6/5}, {-6 sqrt6/5, -8/5}} with the eigenvalues 2 and -4; the functions solve Laplace's equation with orbital angular momentum one and three, and Laplace[(f/r) psi] = ((f'' - L(L+1) f/r^2)/r) psi with L(L+1) = 2 and 12
W12  verified  spin one with orbital angular momentum two, and the rule: Ten = 2 - 6 n n is -4 on a vector along n and +2 on a vector perpendicular to n; the state 3D2, psi = n x (S.n), is perpendicular to n and has Ten = +2; for the total angular momentum three, psi_D = T.n.n and psi_G = n (T.n.n.n) - (3/7) T.n.n obey Ten.psi_D = -(4/7) psi_D - 6 psi_G, Ten.psi_G = -(10/7) psi_G - (72/49) psi_D, norms in the ratio 12/49, so that between normalized functions the matrix is {{-4/7, -6 sqrt12/7}, {-6 sqrt12/7, -10/7}}; the general matrix for the total angular momentum J has the trace -2 and the determinant -8 and gives the matrices for J = 1, 2, 3; the functions solve Laplace's equation, and Laplace[(f/r) psi] = ((f'' - L(L+1) f/r^2)/r) psi with L(L+1) = 6 and 20
written reports/pair/spin1_checks_wolfram.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

**Numbers with explicit spinors: the Rust program `pair_spin1`** (checks H1 to H3).

<!-- GQ:FILE code/rust/pair_spin1/Cargo.toml -->
File `code/rust/pair_spin1/Cargo.toml`:

```
lines    17
bytes    559
sha256   cde0ee810f6afb3d0cf605776a0ccf287474e6db46275e24756f6356fcfb2fd0
```

~~~~
# PROJECT gq: the forces between a member (+) and a member (-) of the dark spinor
# in all four spin states of the two particles (spin zero and spin one): the
# potential V_ds, the zeugon, the heavy bosons of dark isospin, computed with
# explicit spinors and two-particle states.
# The program uses the Rust standard library only (no dependency).
[package]
name = "pair_spin1"
version = "1.0.0"
edition = "2021"

[dependencies]

[profile.release]
opt-level = 3

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/pair_spin1/src/main.rs -->
File `code/rust/pair_spin1/src/main.rs`:

```
lines    605
bytes    25969
sha256   5ee8fbeaf9911c3684303308c77ea631d857ad098ffa64817e52101a6057ba28
```

~~~~
//! pair_spin1 -- PROJECT gq: the forces between a member (+) and a member (-) of the dark
//! spinor in ALL FOUR SPIN STATES of the two particles: the state of spin zero (the pair of
//! the project) and the three states of spin one.  Numerical computation with explicit
//! spinors and explicit two-particle states.  (The Wolfram program check_pair_spin1.wls does
//! the same in exact algebra with projectors; the Python program pair_spin1.py does it with
//! the fermion operators themselves.)
//!
//! WHY THIS PROGRAM EXISTS.  Until 5 December 2026 the documents of the project examined only
//! pairs of spin zero.  A member (+) and a member (-) can also form a pair of spin one, which
//! no document had examined.  This program computes the forces in all four spin states.
//!
//! THE MODEL (flat space-time, units c = hbar = 1), after the first breaking, written with the
//! field of the ordinary mass m_star ("mass basis"); c = m_ds/m_star, s = upsilon_star/m_star:
//!     quartic term of V_ds:  -(G_P/2) [ (Psibar i gCh tau_1 Psi)^2 + (Psibar i gCh tau_2 Psi)^2
//!                                       + (Psibar (c i gCh tau_3 + s) Psi)^2 ],
//!     zeugon current:            g_I Psibar gamma^mu (tau_3/2) Psi          (charges +1/2, -1/2);
//!     currents of Y^1 and Y^2:   g_I Psibar gamma^mu (c tau_1/2 - s gCh tau_2/2) Psi,
//!                                g_I Psibar gamma^mu (c tau_2/2 + s gCh tau_1/2) Psi .
//!
//! DIRAC MATRICES (chiral basis, as everywhere in the project).
//!   gamma^0 = [[0,1],[1,0]], gamma^j = [[0,sigma_j],[-sigma_j,0]], gCh = diag(-1,-1,1,1),
//!   alpha_j = gamma^0 gamma^j = diag(-sigma_j, sigma_j), beta = gamma^0,
//!   Dirac Hamiltonian h(k) = alpha.k + beta m,   C = i gamma^2 gamma^0,   Sing = C gCh,
//!   Sig_a = gCh alpha_a = diag(sigma_a, sigma_a)  (twice the spin matrix).
//!
//! PARTICLE STATES.  A particle at rest with the spin component t = +1/2 or -1/2 along the third
//!   axis has the spinor u(0,t) = (chi_t, chi_t)/sqrt2 with chi_+ = (1,0), chi_- = (0,1).  A
//!   particle of momentum k has  u(k,t) = (eps + m + alpha.k) u(0,t) / sqrt(2 eps (eps + m)),
//!   eps = sqrt(k^2 + m^2): the spin is measured in the rest frame of the particle.
//!
//! PAIR STATES.  The member (+) has the momentum k, the member (-) the momentum -k:
//!       |k; n> = sum_{t t'} A^n_{t t'} |(+) k t ; (-) -k t'> ,     n = 0, 1, 2, 3,
//!       A^0 = -i sigma_2/sqrt2  (spin zero),   A^a = -sigma_a i sigma_2/sqrt2  (spin one, a = 1, 2, 3).
//!   Check H1 shows that this is the wave function  (2 eps/(eps+m)) Lam(k) Phi_n Lam(-k)^T  of the Wolfram
//!   program, with Phi_0 = Lam(0) Sing/sqrt2, Phi_a = Lam(0) Sig_a Sing/sqrt2, Lam(k) = (1 + h(k)/eps)/2.
//!
//! MATRIX ELEMENTS.  For a two-body force  coupling x (O)_1 (O')_2 x D(momentum transferred),
//!   <q; n'| V |k; n> = (direct term) - (exchange term); the isospin matrix elements are put in by hand:
//!     vertex with tau_3 or 1:    direct term only (the member (+) stays the member (+));
//!     vertex with tau_1, tau_2:  exchange term only (the member (+) becomes the member (-));
//!       <-|tau_1|+><+|tau_1|-> = 1,  <-|tau_2|+><+|tau_2|-> = (i)(-i) = 1 .
//!   Quantities (each a 4x4 matrix in the spin states n', n):
//!     vds   = M/G_P of the quartic term of V_ds (M: the matrix element times the volume)
//!     zrho  = density-density factor of the zeugon, with the charges (+1/2)(-1/2)
//!     yt    = time factor T of the heavy bosons;  ys[i][j] = space factor S_ij of the heavy bosons
//!             (the force of the heavy bosons is g_I^2 [T - S_ii - p_i p_j S_ij/m_Y^2]/(p^2 + m_Y^2), p = k + q)
//!
//! CHECKS
//!   H1  the spinors are normalized states of positive energy, and the pair wave functions agree with
//!       the projector formula of the Wolfram program (2000 random momenta and masses)
//!   H2  particles at rest (both momenta exactly zero; 200 random masses and mixing angles): vds = -s^2 on
//!       the diagonal for all four spin states;
//!       zrho = -1/4 on the diagonal; yt = +c^2/2 for spin zero and -c^2/2 for spin one;
//!       ys[i][j] = -(s^2/2) delta_ij for spin zero and -(s^2/2)(delta_ab delta_ij - delta_bi delta_aj
//!       - delta_bj delta_ai) for spin one; nothing off the diagonal between spin zero and spin one except
//!       a part of ys that is antisymmetric in i, j   (the checks W3, W4, W5 of the Wolfram program)
//!   H3  the state of spin zero, moving particles: vds, yt, ys reproduce the closed forms F3 and F6 of the
//!       program check_pair_forces.wls (2000 random cases)
//!   Part 2 writes all the quantities for the benchmark of the project at three pairs of momenta into a
//!   table, with which the Python and the Wolfram program compare their own numbers.
//!
//! RUN (from the folder code/rust/pair_spin1):  cargo run --release
//! OUTPUT: reports/pair/spin1_forces_rust.tsv (columns: quantity, value); the same numbers on the screen.
//! The program uses the Rust standard library only.

use std::fs;
use std::io::Write;
use std::ops::{Add, Mul, Neg, Sub};

// ----------------------------------------------------------------------------------------
// complex numbers and 4x4 matrices
// ----------------------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
struct Cx {
    re: f64,
    im: f64,
}
const ZERO: Cx = Cx { re: 0.0, im: 0.0 };
const ONE: Cx = Cx { re: 1.0, im: 0.0 };
const IM: Cx = Cx { re: 0.0, im: 1.0 };
impl Cx {
    fn conj(self) -> Cx {
        Cx { re: self.re, im: -self.im }
    }
    fn abs(self) -> f64 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
}
impl Add for Cx {
    type Output = Cx;
    fn add(self, o: Cx) -> Cx {
        Cx { re: self.re + o.re, im: self.im + o.im }
    }
}
impl Sub for Cx {
    type Output = Cx;
    fn sub(self, o: Cx) -> Cx {
        Cx { re: self.re - o.re, im: self.im - o.im }
    }
}
impl Mul for Cx {
    type Output = Cx;
    fn mul(self, o: Cx) -> Cx {
        Cx { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }
}
impl Mul<f64> for Cx {
    type Output = Cx;
    fn mul(self, o: f64) -> Cx {
        Cx { re: self.re * o, im: self.im * o }
    }
}
impl Neg for Cx {
    type Output = Cx;
    fn neg(self) -> Cx {
        Cx { re: -self.re, im: -self.im }
    }
}
type M2 = [[Cx; 2]; 2];
type M4 = [[Cx; 4]; 4];
type V4 = [Cx; 4];
const Z4: M4 = [[ZERO; 4]; 4];

fn mmul(a: &M4, b: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            let mut s = ZERO;
            for k in 0..4 {
                s = s + a[i][k] * b[k][j];
            }
            c[i][j] = s;
        }
    }
    c
}
fn madd(a: &M4, b: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            c[i][j] = a[i][j] + b[i][j];
        }
    }
    c
}
fn mscale(x: Cx, a: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            c[i][j] = x * a[i][j];
        }
    }
    c
}
fn transpose(a: &M4) -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        for j in 0..4 {
            c[i][j] = a[j][i];
        }
    }
    c
}
fn ident() -> M4 {
    let mut c = Z4;
    for i in 0..4 {
        c[i][i] = ONE;
    }
    c
}
fn apply(a: &M4, v: &V4) -> V4 {
    let mut out = [ZERO; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i] = out[i] + a[i][j] * v[j];
        }
    }
    out
}
/// u^dagger . A . v
fn sandwich(u: &V4, a: &M4, v: &V4) -> Cx {
    let mut s = ZERO;
    for i in 0..4 {
        for j in 0..4 {
            s = s + u[i].conj() * a[i][j] * v[j];
        }
    }
    s
}

// ----------------------------------------------------------------------------------------
// the Dirac matrices of the project (chiral basis)
// ----------------------------------------------------------------------------------------
struct Dirac {
    g0: M4,
    gch: M4,
    al: [M4; 3],
    sig: [M4; 3],
    sing: M4,
    one: M4,
}
fn pauli() -> [M2; 3] {
    [[[ZERO, ONE], [ONE, ZERO]], [[ZERO, -IM], [IM, ZERO]], [[ONE, ZERO], [ZERO, -ONE]]]
}
fn dirac() -> Dirac {
    let sg = pauli();
    let mut g0 = Z4;
    for i in 0..2 {
        g0[i][i + 2] = ONE;
        g0[i + 2][i] = ONE;
    }
    let mut gam = [Z4; 3];
    for j in 0..3 {
        for a in 0..2 {
            for b in 0..2 {
                gam[j][a][b + 2] = sg[j][a][b];
                gam[j][a + 2][b] = -sg[j][a][b];
            }
        }
    }
    let mut gch = Z4;
    gch[0][0] = -ONE;
    gch[1][1] = -ONE;
    gch[2][2] = ONE;
    gch[3][3] = ONE;
    let al = [mmul(&g0, &gam[0]), mmul(&g0, &gam[1]), mmul(&g0, &gam[2])];
    let sig = [mmul(&gch, &al[0]), mmul(&gch, &al[1]), mmul(&gch, &al[2])];
    let c_ll = mscale(IM, &mmul(&gam[1], &g0)); // C = i gamma^2 gamma^0
    let sing = mmul(&c_ll, &gch);
    Dirac { g0, gch, al, sig, sing, one: ident() }
}
fn neg(k: [f64; 3]) -> [f64; 3] {
    [-k[0], -k[1], -k[2]]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// the Dirac Hamiltonian h(k) = alpha.k + beta m
fn hamiltonian(d: &Dirac, k: [f64; 3], m: f64) -> M4 {
    let mut h = mscale(ONE * m, &d.g0);
    for j in 0..3 {
        h = madd(&h, &mscale(ONE * k[j], &d.al[j]));
    }
    h
}
/// the spinor of a particle of momentum k whose spin component in its rest frame is t (0: +1/2, 1: -1/2)
fn spinor(d: &Dirac, k: [f64; 3], t: usize, m: f64) -> V4 {
    let eps = (dot3(k, k) + m * m).sqrt();
    let f = 1.0 / 2.0_f64.sqrt();
    let mut rest = [ZERO; 4];
    rest[t] = ONE * f;
    rest[t + 2] = ONE * f;
    // (eps + m + alpha.k) u(0,t) = (eps + h(k)) u(0,t), because beta u(0,t) = u(0,t)
    let boost = madd(&mscale(ONE * eps, &d.one), &hamiltonian(d, k, m));
    let v = apply(&boost, &rest);
    let norm = 1.0 / (2.0 * eps * (eps + m)).sqrt();
    [v[0] * norm, v[1] * norm, v[2] * norm, v[3] * norm]
}
/// the spin coefficients A^n of the four pair states: n = 0 spin zero, n = 1, 2, 3 spin one
fn spin_states() -> [M2; 4] {
    let sg = pauli();
    let f = 1.0 / 2.0_f64.sqrt();
    // -i sigma_2 = [[0,-1],[1,0]]
    let e: M2 = [[ZERO, -ONE], [ONE, ZERO]];
    let mut out = [[[ZERO; 2]; 2]; 4];
    for t in 0..2 {
        for u in 0..2 {
            out[0][t][u] = e[t][u] * f;
            for a in 0..3 {
                let mut x = ZERO;
                for r in 0..2 {
                    x = x + sg[a][t][r] * e[r][u];
                }
                out[a + 1][t][u] = x * f;
            }
        }
    }
    out
}

/// the particle states of a pair: spinors of the member (+) (momentum k) and of the member (-) (momentum -k)
struct Pair {
    u: [V4; 2],
    w: [V4; 2],
}
fn pair(d: &Dirac, k: [f64; 3], m: f64) -> Pair {
    Pair { u: [spinor(d, k, 0, m), spinor(d, k, 1, m)], w: [spinor(d, neg(k), 0, m), spinor(d, neg(k), 1, m)] }
}
/// direct term:  sum conj(Aq) Ak <u_q|X|u_k> <w_q|Y|w_k>
fn direct(pq: &Pair, aq: &M2, pk: &Pair, ak: &M2, x: &M4, y: &M4) -> Cx {
    let mut tot = ZERO;
    for a in 0..2 {
        for b in 0..2 {
            for t in 0..2 {
                for u in 0..2 {
                    tot = tot + aq[t][u].conj() * ak[a][b] * sandwich(&pq.u[t], x, &pk.u[a]) * sandwich(&pq.w[u], y, &pk.w[b]);
                }
            }
        }
    }
    tot
}
/// exchange term:  sum conj(Aq) Ak <w_q|X|u_k> <u_q|Y|w_k>   (the particle that was the member (+) ends at -q)
fn exchange(pq: &Pair, aq: &M2, pk: &Pair, ak: &M2, x: &M4, y: &M4) -> Cx {
    let mut tot = ZERO;
    for a in 0..2 {
        for b in 0..2 {
            for t in 0..2 {
                for u in 0..2 {
                    tot = tot + aq[t][u].conj() * ak[a][b] * sandwich(&pq.w[u], x, &pk.u[a]) * sandwich(&pq.u[t], y, &pk.w[b]);
                }
            }
        }
    }
    tot
}

/// all quantities for one pair of momenta: 4x4 matrices in the spin states (bra n', ket n)
struct Forces {
    vds: [[Cx; 4]; 4],
    zrho: [[Cx; 4]; 4],
    yt: [[Cx; 4]; 4],
    ys: [[[[Cx; 3]; 3]; 4]; 4],
}
fn forces(d: &Dirac, k: [f64; 3], q: [f64; 3], m: f64, c: f64, s: f64) -> Forces {
    let pk = pair(d, k, m);
    let pq = pair(d, q, m);
    let st = spin_states();
    let ig = mscale(IM, &d.gch);
    // vertices of V_ds with the gamma^0 of Psibar: beta (s + i c gCh) on (+), beta (s - i c gCh) on (-), beta i gCh
    let vp = mmul(&d.g0, &madd(&mscale(ONE * s, &d.one), &mscale(ONE * c, &ig)));
    let vm = mmul(&d.g0, &madd(&mscale(ONE * s, &d.one), &mscale(ONE * (-c), &ig)));
    let vx = mmul(&d.g0, &ig);
    // heavy bosons: "(-) from (+)" is (c - i s gCh)/2, "(+) from (-)" is (c + i s gCh)/2; Y^1 and Y^2 give the same product
    let v_mp = madd(&mscale(ONE * (c / 2.0), &d.one), &mscale(IM * (-s / 2.0), &d.gch));
    let v_pm = madd(&mscale(ONE * (c / 2.0), &d.one), &mscale(IM * (s / 2.0), &d.gch));
    let mut out = Forces { vds: [[ZERO; 4]; 4], zrho: [[ZERO; 4]; 4], yt: [[ZERO; 4]; 4], ys: [[[[ZERO; 3]; 3]; 4]; 4] };
    for nb in 0..4 {
        for na in 0..4 {
            let (aq, ak) = (&st[nb], &st[na]);
            out.vds[nb][na] = -(direct(&pq, aq, &pk, ak, &vp, &vm) - exchange(&pq, aq, &pk, ak, &vx, &vx) * 2.0);
            out.zrho[nb][na] = direct(&pq, aq, &pk, ak, &d.one, &d.one) * (-0.25);
            out.yt[nb][na] = -(exchange(&pq, aq, &pk, ak, &v_mp, &v_pm) * 2.0);
            for i in 0..3 {
                for j in 0..3 {
                    out.ys[nb][na][i][j] = -(exchange(&pq, aq, &pk, ak, &mmul(&d.al[i], &v_mp), &mmul(&d.al[j], &v_pm)) * 2.0);
                }
            }
        }
    }
    out
}

// ----------------------------------------------------------------------------------------
// a small random number generator (xorshift64*), so that the run can be repeated exactly
// ----------------------------------------------------------------------------------------
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = self.0.wrapping_mul(0x2545F4914F6CDD1D);
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    fn vec(&mut self, rmax: f64) -> [f64; 3] {
        loop {
            let v = [2.0 * self.next() - 1.0, 2.0 * self.next() - 1.0, 2.0 * self.next() - 1.0];
            let r2 = dot3(v, v);
            if r2 <= 1.0 && r2 > 1e-6 {
                return [v[0] * rmax, v[1] * rmax, v[2] * rmax];
            }
        }
    }
}

fn read_value(text: &str, key: &str) -> f64 {
    for line in text.lines() {
        let mut it = line.split('\t');
        if let (Some(a), Some(b)) = (it.next(), it.next()) {
            if a == key {
                return b.trim().parse::<f64>().expect("a number in the table of the first breaking");
            }
        }
    }
    panic!("the table of the first breaking has no row '{}'", key);
}
fn kd(a: usize, b: usize) -> f64 {
    if a == b {
        1.0
    } else {
        0.0
    }
}

fn main() {
    let d = dirac();
    let st = spin_states();
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut all_ok = true;

    // ---------------- H1: the spinors and the pair wave functions ----------------
    println!("PART 1. Checks");
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let mut dev1: f64 = 0.0;
    for _ in 0..2000 {
        let m = 0.1 + 0.9 * rng.next();
        let k = rng.vec(1.5);
        let eps = (dot3(k, k) + m * m).sqrt();
        let h = hamiltonian(&d, k, m);
        let p = pair(&d, k, m);
        // normalized states of positive energy, orthogonal to each other
        for t in 0..2 {
            for u in 0..2 {
                dev1 = dev1.max((sandwich(&p.u[t], &d.one, &p.u[u]) - ONE * kd(t, u)).abs());
                dev1 = dev1.max((sandwich(&p.u[t], &h, &p.u[u]) - ONE * (eps * kd(t, u))).abs());
            }
        }
        // the pair wave function sum A u(k,t) u(-k,t')^T against (2 eps/(eps+m)) Lam(k) Phi_n Lam(-k)^T
        let lam = |kk: [f64; 3]| -> M4 { mscale(ONE * 0.5, &madd(&d.one, &mscale(ONE * (1.0 / eps), &hamiltonian(&d, kk, m)))) };
        let lam0 = mscale(ONE * 0.5, &madd(&d.one, &d.g0));
        let f = 1.0 / 2.0_f64.sqrt();
        for n in 0..4 {
            let rest = if n == 0 { mscale(ONE * f, &mmul(&lam0, &d.sing)) } else { mscale(ONE * f, &mmul(&lam0, &mmul(&d.sig[n - 1], &d.sing))) };
            let formula = mscale(ONE * (2.0 * eps / (eps + m)), &mmul(&lam(k), &mmul(&rest, &transpose(&lam(neg(k))))));
            for al in 0..4 {
                for be in 0..4 {
                    let mut x = ZERO;
                    for t in 0..2 {
                        for u in 0..2 {
                            x = x + st[n][t][u] * p.u[t][al] * p.w[u][be];
                        }
                    }
                    dev1 = dev1.max((x - formula[al][be]).abs());
                }
            }
        }
    }

    // ---------------- H2: particles at rest ----------------
    let mut dev2: f64 = 0.0;
    for _ in 0..200 {
        let m = 0.1 + 0.9 * rng.next();
        let th = 0.5 * std::f64::consts::PI * rng.next();
        let (c, s) = (th.cos(), th.sin());
        let f = forces(&d, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], m, c, s);
        for nb in 0..4 {
            for na in 0..4 {
                dev2 = dev2.max((f.vds[nb][na] - ONE * (-s * s * kd(na, nb))).abs());
                dev2 = dev2.max((f.zrho[nb][na] - ONE * (-0.25 * kd(na, nb))).abs());
                let sign = if na == 0 { 1.0 } else { -1.0 };
                dev2 = dev2.max((f.yt[nb][na] - ONE * (sign * 0.5 * c * c * kd(na, nb))).abs());
                for i in 0..3 {
                    for j in 0..3 {
                        if na == 0 && nb == 0 {
                            dev2 = dev2.max((f.ys[0][0][i][j] - ONE * (-0.5 * s * s * kd(i, j))).abs());
                        } else if na > 0 && nb > 0 {
                            let (a, b) = (na - 1, nb - 1);
                            let form = -0.5 * s * s * (kd(a, b) * kd(i, j) - kd(b, i) * kd(a, j) - kd(b, j) * kd(a, i));
                            dev2 = dev2.max((f.ys[nb][na][i][j] - ONE * form).abs());
                        } else {
                            // between spin zero and spin one: only a part antisymmetric in i, j
                            dev2 = dev2.max((f.ys[nb][na][i][j] + f.ys[nb][na][j][i]).abs());
                        }
                    }
                }
            }
        }
    }

    // ---------------- H3: spin zero, moving particles, against the closed forms F3 and F6 ----------------
    let mut dev3: f64 = 0.0;
    for it in 0..2000 {
        let m = 0.1 + 0.9 * rng.next();
        let th = 0.5 * std::f64::consts::PI * rng.next();
        let (c, s) = (th.cos(), th.sin());
        let k = rng.vec(1.5);
        let q = if it % 4 == 0 {
            let v = rng.vec(1.0);
            let f = (dot3(k, k) / dot3(v, v)).sqrt();
            [v[0] * f, v[1] * f, v[2] * f]
        } else {
            rng.vec(1.5)
        };
        let f = forces(&d, k, q, m, c, s);
        let ek = (dot3(k, k) + m * m).sqrt();
        let eq = (dot3(q, q) + m * m).sqrt();
        let (ee, kq, c2s2) = (ek * eq, dot3(k, q), c * c - s * s);
        let pp = [k[0] + q[0], k[1] + q[1], k[2] + q[2]];
        let pp2 = dot3(pp, pp);
        let m_v = -0.5 * ((1.0 + 2.0 * s * s) * m * m / ee - 1.0 - 3.0 * kq / ee);
        let y_t = 0.25 * (1.0 + (m * m * c2s2 - kq) / ee);
        let y_s = -0.25 * (3.0 + (kq - 3.0 * m * m * c2s2) / ee);
        let y_l = -0.25 * (pp2 + (pp2 * kq - 2.0 * dot3(pp, k) * dot3(pp, q) - pp2 * m * m * c2s2) / ee);
        let z_r = -0.25 * 0.5 * (1.0 + (kq + m * m) / ee);
        let mut tr = ZERO;
        let mut lo = ZERO;
        for i in 0..3 {
            tr = tr + f.ys[0][0][i][i];
            for j in 0..3 {
                lo = lo + f.ys[0][0][i][j] * (pp[i] * pp[j]);
            }
        }
        dev3 = dev3.max((f.vds[0][0] - ONE * m_v).abs());
        dev3 = dev3.max((f.zrho[0][0] - ONE * z_r).abs());
        dev3 = dev3.max((f.yt[0][0] - ONE * y_t).abs());
        dev3 = dev3.max((tr - ONE * y_s).abs());
        dev3 = dev3.max((lo - ONE * y_l).abs());
    }
    let checks = [
        ("H1", "spinors: normalized states of positive energy; pair wave functions equal to (2 eps/(eps+m)) Lam(k) Phi_n Lam(-k)^T", dev1, 1e-12),
        ("H2", "particles at rest: V_ds -s^2 and zeugon -1/4 in all four spin states; heavy bosons T = +c^2/2 (spin zero), -c^2/2 (spin one), S_ij as in check W5", dev2, 1e-13),
        ("H3", "spin zero, moving particles: the closed forms F3, F5 and F6 of check_pair_forces.wls", dev3, 1e-11),
    ];
    for (id, what, x, tol) in checks.iter() {
        let v = if *x < *tol { "verified" } else { all_ok = false; "FAILS" };
        println!("{:<4} {:<9} largest deviation {:9.2e}   {}", id, v, x, what);
        rows.push((format!("check {}: largest deviation ({})", id, what), format!("{:.3e}", x)));
    }

    // ---------------- Part 2: the benchmark of the project at three pairs of momenta ----------------
    println!();
    println!("PART 2. The benchmark of the project: all quantities at three pairs of momenta");
    let text = fs::read_to_string("../../../reports/dark/first_breaking_rust.tsv")
        .expect("run from code/rust/pair_spin1; the table reports/dark/first_breaking_rust.tsv must exist");
    let m_ds = read_value(&text, "m_ds");
    let ups = read_value(&text, "upsilon_star");
    let m = read_value(&text, "m_star = sqrt(m_ds^2+upsilon_star^2)");
    let gp = read_value(&text, "G_P (broken benchmark)");
    let f = read_value(&text, "f(m_star)");
    let (c, s) = (m_ds / m, ups / m);
    let put = |name: &str, x: f64, rows: &mut Vec<(String, String)>| {
        println!("{:<86} {:>19.12}", name, x);
        rows.push((name.to_string(), format!("{:.12e}", x)));
    };
    put("m_star", m, &mut rows);
    put("cosine of the mixing angle, m_ds/m_star", c, &mut rows);
    put("sine of the mixing angle, upsilon_star/m_star", s, &mut rows);
    // momenta with a finite number of decimals, so that the three programs use exactly the same numbers
    let cases: [([f64; 3], [f64; 3]); 3] = [
        ([0.1, -0.2, 0.3], [0.25, 0.15, -0.1]),
        ([0.0, 0.0, 0.4], [0.4, 0.0, 0.0]),
        ([0.3, 0.4, 0.5], [-0.6, 0.2, 0.7]),
    ];
    let names = ["0", "1", "2", "3"];
    for (ic, (k, q)) in cases.iter().enumerate() {
        let fo = forces(&d, *k, *q, m, c, s);
        for nb in 0..4 {
            for na in 0..4 {
                let tag = format!("case {} <{}|{}>", ic + 1, names[nb], names[na]);
                let mut tr = ZERO;
                let mut lo = ZERO;
                let pp = [k[0] + q[0], k[1] + q[1], k[2] + q[2]];
                for i in 0..3 {
                    tr = tr + fo.ys[nb][na][i][i];
                    for j in 0..3 {
                        lo = lo + fo.ys[nb][na][i][j] * (pp[i] * pp[j]);
                    }
                }
                for (qn, x) in [("vds", fo.vds[nb][na]), ("zrho", fo.zrho[nb][na]), ("yt", fo.yt[nb][na]), ("ys trace", tr), ("ys longitudinal", lo)] {
                    rows.push((format!("{} {} re", tag, qn), format!("{:.12e}", x.re)));
                    rows.push((format!("{} {} im", tag, qn), format!("{:.12e}", x.im)));
                }
            }
        }
        // a few of them on the screen
        println!("case {}: k = {:?}, q = {:?}", ic + 1, k, q);
        for n in 0..4 {
            println!("   <{n}|{n}>: vds {:>16.12}  zrho {:>16.12}  yt {:>16.12}", fo.vds[n][n].re, fo.zrho[n][n].re, fo.yt[n][n].re);
        }
    }

    // ---------------- Part 3: the forces between slow particles in the two spin states ----------------
    println!();
    println!("PART 3. Slow particles: the strengths in the state of spin zero and in the states of spin one");
    let s2 = s * s;
    let c2 = c * c;
    put("sine squared of the mixing angle", s2, &mut rows);
    put("spin zero: Yukawa repulsion of the heavy bosons in units of the zeugon attraction, 2 (1 + s^2)", 2.0 * (1.0 + s2), &mut rows);
    put("spin one: central Yukawa term of the heavy bosons in units of the zeugon attraction, (4/3) s^2 - 2 c^2", 4.0 * s2 / 3.0 - 2.0 * c2, &mut rows);
    put("ratio of the two (spin one over spin zero)", (4.0 * s2 / 3.0 - 2.0 * c2) / (2.0 * (1.0 + s2)), &mut rows);
    put("spin zero: contact term of the heavy bosons, 1/(2 f^2)", 1.0 / (2.0 * f * f), &mut rows);
    put("spin one: contact term of the heavy bosons, 1/(6 f^2)", 1.0 / (6.0 * f * f), &mut rows);
    put("contact term of V_ds in all four spin states, -G_P s^2", -gp * s2, &mut rows);
    put("spin zero: sum of the contact terms, 1/(2 f^2) - G_P s^2", 1.0 / (2.0 * f * f) - gp * s2, &mut rows);
    put("spin one: sum of the contact terms, 1/(6 f^2) - G_P s^2", 1.0 / (6.0 * f * f) - gp * s2, &mut rows);
    put("spin one: strength of the tensor force in units of the zeugon attraction, (4/3) s^2", 4.0 * s2 / 3.0, &mut rows);
    put("spin one: coefficient of the tensor force at short distance, 1/(2 f^2)/(4 pi)", 1.0 / (2.0 * f * f) / (4.0 * std::f64::consts::PI), &mut rows);
    // difference of the Yukawa strengths for any mixing angle: 2 + (2/3) s^2 + 2 c^2 > 0
    put("difference of the Yukawa strengths, spin zero minus spin one: 2 + (2/3) s^2 + 2 c^2", 2.0 + 2.0 * s2 / 3.0 + 2.0 * c2, &mut rows);

    fs::create_dir_all("../../../reports/pair").expect("create reports/pair");
    let mut out = fs::File::create("../../../reports/pair/spin1_forces_rust.tsv").expect("create spin1_forces_rust.tsv");
    writeln!(out, "quantity\tvalue").unwrap();
    for (a, b) in rows.iter() {
        writeln!(out, "{}\t{}", a, b).unwrap();
    }
    writeln!(out, "all checks pass (1 = yes)\t{}", if all_ok { 1 } else { 0 }).unwrap();
    println!();
    println!("written reports/pair/spin1_forces_rust.tsv");
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECK FAILS" });
    if !all_ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_spin1_rust -->
Execution record of the program `pair_spin1_rust`:

```
program         pair_spin1_rust
language        Rust
command         cd code/rust/pair_spin1 && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T13:49:02Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    41
output sha256   ad8b14d1e603736b6b5f22f461e6c46835bdc314dc3ff301688dfa91e41d4371
```

Complete output of this execution (standard output and error output):

~~~~
PART 1. Checks
H1   verified  largest deviation  1.55e-15   spinors: normalized states of positive energy; pair wave functions equal to (2 eps/(eps+m)) Lam(k) Phi_n Lam(-k)^T
H2   verified  largest deviation  1.22e-15   particles at rest: V_ds -s^2 and zeugon -1/4 in all four spin states; heavy bosons T = +c^2/2 (spin zero), -c^2/2 (spin one), S_ij as in check W5
H3   verified  largest deviation  2.44e-15   spin zero, moving particles: the closed forms F3, F5 and F6 of check_pair_forces.wls

PART 2. The benchmark of the project: all quantities at three pairs of momenta
m_star                                                                                      0.428345287865
cosine of the mixing angle, m_ds/m_star                                                     0.116728259693
sine of the mixing angle, upsilon_star/m_star                                               0.993163890498
case 1: k = [0.1, -0.2, 0.3], q = [0.25, 0.15, -0.1]
   <0|0>: vds  -0.583568445715  zrho  -0.186838192401  yt   0.130488372965
   <1|1>: vds  -0.974779692092  zrho  -0.181835848178  yt   0.099278841771
   <2|2>: vds  -0.565414033349  zrho  -0.184719295503  yt   0.012818723435
   <3|3>: vds  -0.699249752885  zrho  -0.183408637628  yt  -0.004865586764
case 2: k = [0.0, 0.0, 0.4], q = [0.4, 0.0, 0.0]
   <0|0>: vds  -0.293990270339  zrho  -0.191772393430  yt   0.120094438551
   <1|1>: vds  -0.720917067513  zrho  -0.182718900815  yt  -0.004979267873
   <2|2>: vds  -0.287643234549  zrho  -0.191772393430  yt   0.109642469835
   <3|3>: vds  -0.720917067513  zrho  -0.182718900815  yt  -0.004979267873
case 3: k = [0.3, 0.4, 0.5], q = [-0.6, 0.2, 0.7]
   <0|0>: vds   0.619407883602  zrho  -0.188258522208  yt   0.124942274769
   <1|1>: vds   0.651342480822  zrho  -0.160461170131  yt  -0.095375529415
   <2|2>: vds   0.231801705589  zrho  -0.178540167755  yt   0.095084660119
   <3|3>: vds  -0.927130977746  zrho  -0.165034513403  yt   0.114321022244

PART 3. Slow particles: the strengths in the state of spin zero and in the states of spin one
sine squared of the mixing angle                                                            0.986374513389
spin zero: Yukawa repulsion of the heavy bosons in units of the zeugon attraction, 2 (1 + s^2)      3.972749026778
spin one: central Yukawa term of the heavy bosons in units of the zeugon attraction, (4/3) s^2 - 2 c^2      1.287915044631
ratio of the two (spin one over spin zero)                                                  0.324187366468
spin zero: contact term of the heavy bosons, 1/(2 f^2)                                    105.561617436744
spin one: contact term of the heavy bosons, 1/(6 f^2)                                      35.187205812248
contact term of V_ds in all four spin states, -G_P s^2                                    -29.591235401675
spin zero: sum of the contact terms, 1/(2 f^2) - G_P s^2                                   75.970382035069
spin one: sum of the contact terms, 1/(6 f^2) - G_P s^2                                     5.595970410573
spin one: strength of the tensor force in units of the zeugon attraction, (4/3) s^2         1.315166017852
spin one: coefficient of the tensor force at short distance, 1/(2 f^2)/(4 pi)               8.400326607917
difference of the Yukawa strengths, spin zero minus spin one: 2 + (2/3) s^2 + 2 c^2         2.684833982148

written reports/pair/spin1_forces_rust.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

**Numbers from the fermion operators: the Python program `pair_spin1.py`** (checks J1 to J5; check J4 shows the opposite sign of the force of the heavy bosons between pair states that are odd under the exchange of the two places).

<!-- GQ:FILE code/python/pair_spin1.py -->
File `code/python/pair_spin1.py`:

```
lines    531
bytes    28415
sha256   5424f48304719c5ae685bdedc7c9c8e1e85df1d1f5e6103651cd8c186aa31a4c
```

~~~~
#!/usr/bin/env python3
"""
pair_spin1.py -- PROJECT gq: the forces between a member (+) and a member (-) of the dark
spinor in ALL FOUR SPIN STATES of the two particles (the state of spin zero, which is the
pair of the project, and the three states of spin one), computed with the fermion operators
themselves (second quantization).  Independent of the Wolfram program check_pair_spin1.wls
(exact algebra with projectors) and of the Rust program pair_spin1 (explicit spinors, the
isospin and the sign of the exchange term put in by hand): here no sign and no isospin
factor is put in by hand.

WHY THIS PROGRAM EXISTS.  Until 5 December 2026 the documents of the project examined only
pairs of spin zero.  A member (+) and a member (-) can also form a pair of spin one, which
no document had examined.

THE MODEL (flat space-time, units c = hbar = 1), in the "mass basis" (the field with the
ordinary mass m_star = sqrt(m_ds^2 + upsilon_star^2)); c = m_ds/m_star, s = upsilon_star/m_star:
  quartic term of V_ds:  -(G_P/2) sum_n (Psi^dagger O_n Psi)^2 ,
      O_1 = beta i gCh (x) tau_1,  O_2 = beta i gCh (x) tau_2,  O_3 = beta (c i gCh (x) tau_3 + s)
  zeugon:        density  Psi^dagger (1 (x) tau_3/2) Psi
  heavy bosons:  densities Psi^dagger Y_a Psi, currents Psi^dagger alpha_j Y_a Psi  (a = 1, 2) with
      Y_1 = (c 1 (x) tau_1 - s gCh (x) tau_2)/2,   Y_2 = (c 1 (x) tau_2 + s gCh (x) tau_1)/2 .
An 8-component index is (Dirac index, isospin index), Dirac index slower.

METHOD.  Sixteen one-particle states ("modes"): four places for the momentum (k, -k, q, -q);
member (+) or (-); spin component +1/2 or -1/2 in the rest frame of the particle.  The spinor of
a moving particle is  u(k,t) = sqrt(2 eps/(eps+m)) Lam(k) u(0,t),  Lam(k) = (1 + h(k)/eps)/2,
h(k) = alpha.k + beta m,  u(0,t) = (chi_t, chi_t)/sqrt2.  Each mode has the 8-component wave
function U = (Dirac spinor) (x) (isospin).  A two-body force
    V = (1/2) sum v[a,b,c,d] c^dagger_a c^dagger_b c_d c_c ,
    v[a,b,c,d] = sum_terms (U_a^dagger O U_c) (U_b^dagger O' U_d) ,
has, between the two-particle states |k,l> = c^dagger_k c^dagger_l |0>, the matrix element
    <i,j| V |k,l> = (1/2) ( v[i,j,k,l] - v[i,j,l,k] - v[j,i,k,l] + v[j,i,l,k] ),
which follows from the anticommutation rules alone.

THE PAIR STATES are taken from the wave functions of the Wolfram program,
    Phi_n(k) = (2 eps/(eps+m)) Lam(k) Phi_n Lam(-k)^T ,   Phi_0 = Lam(0) Sing/sqrt2  (spin zero),
    Phi_a = Lam(0) Sig_a Sing/sqrt2  (spin one, a = 1, 2, 3),   Sig_a = gCh alpha_a :
    |k; n> = sum_{i,j} [ U_i^dagger Phi_n(k) conj(U_j) ] c^dagger_i c^dagger_j |0>,
with i running over the modes "member (+), momentum k" and j over "member (-), momentum -k".

QUANTITIES (each a 4x4 matrix in the spin states n', n):
    vds  = M/G_P of the quartic term of V_ds;  zrho = density-density factor of the zeugon with the
    charges (+1/2)(-1/2);  yt = time factor T of the heavy bosons;  ys[i][j] = their space factor S_ij.

CHECKS
  J1  the four pair states are orthonormal (at rest and for moving particles)
  J2  particles at rest, 20 random masses and mixing angles: vds = -s^2 and zrho = -1/4 on the diagonal
      for all four spin states; yt = +c^2/2 for spin zero and -c^2/2 for spin one; ys[i][j] =
      -(s^2/2) delta_ij for spin zero and -(s^2/2)(delta_ab delta_ij - delta_bi delta_aj - delta_bj delta_ai)
      for spin one; between spin zero and spin one only a part of ys antisymmetric in i, j
      (the checks W3, W4, W5 of the Wolfram program)
  J3  moving particles, the benchmark of the project at three pairs of momenta: all quantities agree
      with the table of the Rust program (which must have run before; the mass and the mixing angle are
      read from that table, so that both programs use exactly the same numbers)
  J4  THE SIGN OF THE FORCE OF THE HEAVY BOSONS IN STATES WITH ODD ORBITAL ANGULAR MOMENTUM.  Here the force
      is built with its dependence on the momentum that the boson carries: for the modes c -> a at the
      first vertex and d -> b at the second, with p = (momentum of c) - (momentum of a),
          v[a,b,c,d] = sum_bosons [ rho rho - j.j - (p.j)(p.j)/m_Y^2 ] / (p^2 + m_Y^2) ,
      rho = U_a^dagger Y U_c, j_i = U_a^dagger alpha_i Y U_c (and the same with b, d), the static field of a
      massive vector boson; nothing else is put in.  For two slow pairs the program verifies, at two speeds
      (momenta of 3.5e-5 and of 3.5e-3 times the mass; mass of the boson 1.5 times the unit of these momenta):
      (a) <q; n'| V |k; n> = F_n'n(k + q), where F(p) = [T - S_ii - p_i p_j S_ij/m_Y^2]/(p^2 + m_Y^2) is built
          from the factors T, S_ij of particles at rest (check J2): the boson carries the SUM of the two
          relative momenta, because it turns the member (+) into the member (-);
      (b) between the combinations |k; n; even> = (|k; n> + |-k; n>)/sqrt2 the element is F(q-k) + F(q+k), which
          is the element of a force of the strength +F acting at the distance of the two particles; between
          the combinations |k; n; odd> = (|k; n> - |-k; n>)/sqrt2 it is -[F(q-k) - F(q+k)], the element of
          a force of the strength -F: THE OPPOSITE SIGN; between an even and an odd combination it vanishes;
      (c) for comparison, the zeugon (which leaves each member what it is): its element is Z(k - q), and it
          has the same sign between even and between odd combinations.
      (|-k; n> is the pair with the member (+) at -k and the member (-) at k.  A state with even orbital
      angular momentum is made of even combinations, a state with odd orbital angular momentum of odd ones.)
      These statements hold for slow particles, and the program measures how well.  Between two even or two
      odd combinations the deviations are of second order in the speed (ten thousand times smaller at the
      hundred times smaller momenta), for the heavy bosons and for the zeugon alike: the opposite sign in the
      states with odd orbital angular momentum is exact up to that order.  The deviation of (a), and the
      element between an even and an odd combination, are of first order in the speed (a hundred times
      smaller at the hundred times smaller momenta): the force of the heavy bosons has a correction of first
      order in the speed that connects even with odd combinations.  It is not part of the force for slow
      particles that the project uses.  Between the state of spin zero and the states of spin one there is no
      force at the speeds of Part 2 either (the entries <0|n> of the table of Part 2 vanish).

  J5  moving particles (the three pairs of momenta of J3): none of the five quantities has an element
      between the state of spin zero and a state of spin one (the two currents enter through their trace and
      through their part along k + q, as in the force)

USE:    python3 code/python/pair_spin1.py      (standard library only; a few seconds)
OUTPUT: reports/pair/spin1_forces_python.tsv  (quantity, value)
"""
import math
import random
import sys
from pathlib import Path

Matrix = list[list[complex]]
Vec3 = tuple[float, float, float]


def zeros(n: int, m: int) -> Matrix:
    return [[0j] * m for _ in range(n)]


def mul(a: Matrix, b: Matrix) -> Matrix:
    n, m, p = len(a), len(b), len(b[0])
    out = zeros(n, p)
    for i in range(n):
        for k in range(m):
            x = a[i][k]
            if x != 0:
                for j in range(p):
                    out[i][j] += x * b[k][j]
    return out


def add(a: Matrix, b: Matrix, fb: complex = 1.0) -> Matrix:
    return [[a[i][j] + fb * b[i][j] for j in range(len(a[0]))] for i in range(len(a))]


def scale(x: complex, a: Matrix) -> Matrix:
    return [[x * y for y in row] for row in a]


def transpose(a: Matrix) -> Matrix:
    return [list(r) for r in zip(*a)]


def kron(a: Matrix, b: Matrix) -> Matrix:
    n, m, p, q = len(a), len(a[0]), len(b), len(b[0])
    out = zeros(n * p, m * q)
    for i in range(n):
        for j in range(m):
            for k in range(p):
                for l in range(q):
                    out[i * p + k][j * q + l] = a[i][j] * b[k][l]
    return out


def apply(a: Matrix, v: list[complex]) -> list[complex]:
    return [sum(x * y for x, y in zip(row, v)) for row in a]


# ---------------------------------------------------------------------------
# the matrices of the project (chiral basis)
# ---------------------------------------------------------------------------
S0: Matrix = [[1, 0], [0, 1]]
SIG: list[Matrix] = [[[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]]
Z2: Matrix = [[0, 0], [0, 0]]


def blocks(a: Matrix, b: Matrix, c: Matrix, d: Matrix) -> Matrix:
    return [a[0] + b[0], a[1] + b[1], c[0] + d[0], c[1] + d[1]]


G0 = blocks(Z2, S0, S0, Z2)
GAM = [blocks(Z2, sg, scale(-1, sg), Z2) for sg in SIG]
GCH: Matrix = [[-1, 0, 0, 0], [0, -1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]
I4: Matrix = [[1 if i == j else 0 for j in range(4)] for i in range(4)]
ALPHA = [mul(G0, g) for g in GAM]
SIGMA4 = [mul(GCH, a) for a in ALPHA]                 # Sig_a = diag(sigma_a, sigma_a)
C_LL = scale(1j, mul(GAM[1], G0))
SING = mul(C_LL, GCH)
LAM0 = scale(0.5, add(I4, G0))
ROOT2 = math.sqrt(2.0)
PHI_REST: list[Matrix] = [scale(1 / ROOT2, mul(LAM0, SING))] + [scale(1 / ROOT2, mul(LAM0, mul(SIGMA4[a], SING))) for a in range(3)]


def dot(a: Vec3, b: Vec3) -> float:
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def neg(p: Vec3) -> Vec3:
    return (-p[0], -p[1], -p[2])


def projector(k: Vec3, m: float) -> Matrix:
    """Lam(k) = (1 + h(k)/eps)/2, the projector on the particle states of momentum k."""
    eps = math.sqrt(dot(k, k) + m * m)
    h = scale(m, G0)
    for j in range(3):
        h = add(h, ALPHA[j], k[j])
    return scale(0.5, add(I4, h, 1 / eps))


def spinor(k: Vec3, t: int, m: float) -> list[complex]:
    """Spinor of a particle of momentum k with the spin component t (0: +1/2, 1: -1/2) in its rest frame."""
    eps = math.sqrt(dot(k, k) + m * m)
    rest = [0j] * 4
    rest[t] = rest[t + 2] = 1 / ROOT2
    return [math.sqrt(2 * eps / (eps + m)) * x for x in apply(projector(k, m), rest)]


def pair_wave(k: Vec3, n: int, m: float) -> Matrix:
    """Phi_n(k) = (2 eps/(eps+m)) Lam(k) Phi_n Lam(-k)^T ."""
    eps = math.sqrt(dot(k, k) + m * m)
    return scale(2 * eps / (eps + m), mul(projector(k, m), mul(PHI_REST[n], transpose(projector(neg(k), m)))))


class Mode:
    """One one-particle state: place of the momentum (0: k, 1: -k, 2: q, 3: -q), member (0: (+), 1: (-)), spin."""

    def __init__(self, place: int, p: Vec3, member: int, t: int, m: float) -> None:
        self.place, self.p, self.member, self.t = place, p, member, t
        self.dirac = spinor(p, t, m)
        iso = [1.0, 0.0] if member == 0 else [0.0, 1.0]
        self.wave = [self.dirac[a] * iso[i] for a in range(4) for i in range(2)]


def sandwich_table(modes: list[Mode], op: Matrix) -> Matrix:
    n = len(modes)
    out = zeros(n, n)
    for c_ in range(n):
        v = apply(op, modes[c_].wave)
        for a_ in range(n):
            out[a_][c_] = sum(x.conjugate() * y for x, y in zip(modes[a_].wave, v))
    return out


State = dict[tuple[int, int], complex]


def pair_state(modes: list[Mode], place: int, n: int, m: float, mirrored: bool = False) -> State:
    """|p; n>: the member (+) at the place `place` (momentum p), the member (-) at the place place+1 (momentum -p).
    mirrored: the member (+) at the place place+1 (momentum -p) and the member (-) at the place `place`."""
    place_plus, place_minus = (place + 1, place) if mirrored else (place, place + 1)
    first = [i for i, md in enumerate(modes) if md.place == place_plus and md.member == 0]
    second = [i for i, md in enumerate(modes) if md.place == place_minus and md.member == 1]
    phi = pair_wave(modes[first[0]].p, n, m)
    amp: State = {}
    for i in first:
        for j in second:
            amp[(i, j)] = sum(modes[i].dirac[a].conjugate() * phi[a][b] * modes[j].dirac[b].conjugate() for a in range(4) for b in range(4))
    return amp


def overlap(bra: State, ket: State) -> complex:
    return sum(x.conjugate() * ket.get(key, 0j) for key, x in bra.items())


def element(terms: list[tuple[Matrix, Matrix]], bra: State, ket: State) -> complex:
    """<bra| V |ket> from the anticommutation rules: (1/2)(v[ijkl] - v[ijlk] - v[jikl] + v[jilk])."""

    def v(a: int, b: int, c_: int, d: int) -> complex:
        return sum(ta[a][c_] * tb[b][d] for ta, tb in terms)

    total = 0j
    for (i, j), aq in bra.items():
        for (k, l), ak in ket.items():
            total += aq.conjugate() * ak * 0.5 * (v(i, j, k, l) - v(i, j, l, k) - v(j, i, k, l) + v(j, i, l, k))
    return total


class Forces:
    """All quantities for one pair of momenta."""

    def __init__(self, k: Vec3, q: Vec3, m: float, c: float, s: float) -> None:
        places = [k, neg(k), q, neg(q)]
        modes = [Mode(pl, places[pl], member, t, m) for pl in range(4) for member in (0, 1) for t in (0, 1)]
        b8 = kron(G0, S0)
        one8 = kron(I4, S0)
        v_ds = [mul(b8, scale(1j, kron(GCH, SIG[0]))), mul(b8, scale(1j, kron(GCH, SIG[1]))),
                mul(b8, add(scale(1j * c, kron(GCH, SIG[2])), scale(s, one8)))]
        t3 = kron(I4, scale(0.5, SIG[2]))
        y_a = [add(scale(c / 2, kron(I4, SIG[0])), scale(-s / 2, kron(GCH, SIG[1]))),
               add(scale(c / 2, kron(I4, SIG[1])), scale(s / 2, kron(GCH, SIG[0])))]
        al8 = [kron(a, S0) for a in ALPHA]
        tab = lambda op: sandwich_table(modes, op)
        t_vds = [tab(o) for o in v_ds]
        t_t3 = tab(t3)
        t_y = [tab(y) for y in y_a]
        t_jy = [[tab(mul(al8[i], y)) for i in range(3)] for y in y_a]
        self.kets = [pair_state(modes, 0, n, m) for n in range(4)]
        self.bras = [pair_state(modes, 2, n, m) for n in range(4)]
        rng4 = range(4)
        self.vds = [[-element([(t, t) for t in t_vds], self.bras[nb], self.kets[na]) for na in rng4] for nb in rng4]
        self.zrho = [[element([(t_t3, t_t3)], self.bras[nb], self.kets[na]) for na in rng4] for nb in rng4]
        self.yt = [[element([(t, t) for t in t_y], self.bras[nb], self.kets[na]) for na in rng4] for nb in rng4]
        self.ys = [[[[element([(t_jy[a][i], t_jy[a][j]) for a in range(2)], self.bras[nb], self.kets[na])
                      for j in range(3)] for i in range(3)] for na in rng4] for nb in rng4]


def kd(a: int, b: int) -> float:
    return 1.0 if a == b else 0.0


def combine(x: State, y: State, sign: float) -> State:
    """(x + sign y)/sqrt2 for two pair states."""
    out: State = {}
    for key, val in x.items():
        out[key] = out.get(key, 0j) + val / ROOT2
    for key, val in y.items():
        out[key] = out.get(key, 0j) + sign * val / ROOT2
    return out


def sign_check(k: Vec3, q: Vec3, m: float, c: float, s: float, m_y: float) -> tuple[float, float, float, float, float]:
    """Check J4 (see the head of the file).  Returns the largest deviations of (a), of (b) between combinations of
    the same kind, of (b) between an even and an odd combination, and of (c), each divided by the largest element
    of F(k+q) (for (c): of Z(k-q)); and for (a) the same deviation when k - q is put in the place of k + q."""
    places = [k, neg(k), q, neg(q)]
    modes = [Mode(pl, places[pl], member, t, m) for pl in range(4) for member in (0, 1) for t in (0, 1)]
    t3 = kron(I4, scale(0.5, SIG[2]))
    y_a = [add(scale(c / 2, kron(I4, SIG[0])), scale(-s / 2, kron(GCH, SIG[1]))),
           add(scale(c / 2, kron(I4, SIG[1])), scale(s / 2, kron(GCH, SIG[0])))]
    al8 = [kron(a, S0) for a in ALPHA]
    t_t3 = sandwich_table(modes, t3)
    t_y = [sandwich_table(modes, y) for y in y_a]
    t_jy = [[sandwich_table(modes, mul(al8[i], y)) for i in range(3)] for y in y_a]
    my2 = m_y * m_y

    def carried(a: int, c_: int) -> Vec3:
        return (modes[c_].p[0] - modes[a].p[0], modes[c_].p[1] - modes[a].p[1], modes[c_].p[2] - modes[a].p[2])

    def v_heavy(a: int, b: int, c_: int, d: int) -> complex:
        p = carried(a, c_)
        out = 0j
        for n in range(2):
            out += t_y[n][a][c_] * t_y[n][b][d]
            pj_a = 0j
            pj_b = 0j
            for i in range(3):
                out -= t_jy[n][i][a][c_] * t_jy[n][i][b][d]
                pj_a += p[i] * t_jy[n][i][a][c_]
                pj_b += p[i] * t_jy[n][i][b][d]
            out -= pj_a * pj_b / my2
        return out / (dot(p, p) + my2)

    def v_zeugon(a: int, b: int, c_: int, d: int) -> complex:
        p = carried(a, c_)
        x = t_t3[a][c_] * t_t3[b][d]
        return x / dot(p, p) if x != 0 else 0j

    def element_of(vfun, bra: State, ket: State) -> complex:
        total = 0j
        for (i, j), aq in bra.items():
            for (kk, l), ak in ket.items():
                total += aq.conjugate() * ak * 0.5 * (vfun(i, j, kk, l) - vfun(i, j, l, kk) - vfun(j, i, kk, l) + vfun(j, i, l, kk))
        return total

    # the factors of particles at rest, and the force F(p) built from them
    zero: Vec3 = (0.0, 0.0, 0.0)
    rest = Forces(zero, zero, m, c, s)

    def force(pv: Vec3, nb: int, na: int) -> complex:
        tr = sum(rest.ys[nb][na][i][i] for i in range(3))
        lo = sum(rest.ys[nb][na][i][j] * pv[i] * pv[j] for i in range(3) for j in range(3))
        return (rest.yt[nb][na] - tr - lo / my2) / (dot(pv, pv) + my2)

    def coulomb(pv: Vec3, nb: int, na: int) -> complex:
        return rest.zrho[nb][na] / dot(pv, pv)

    psum = (k[0] + q[0], k[1] + q[1], k[2] + q[2])
    pdif = (q[0] - k[0], q[1] - k[1], q[2] - k[2])
    rng4 = range(4)
    ket = [pair_state(modes, 0, n, m) for n in rng4]
    ket_m = [pair_state(modes, 0, n, m, mirrored=True) for n in rng4]
    bra = [pair_state(modes, 2, n, m) for n in rng4]
    bra_m = [pair_state(modes, 2, n, m, mirrored=True) for n in rng4]
    scale_f = max(abs(force(psum, nb, na)) for nb in rng4 for na in rng4)
    scale_z = max(abs(coulomb(pdif, nb, na)) for nb in rng4 for na in rng4)
    dev_a = dev_wrong = dev_same = dev_mixed = dev_c = 0.0
    for nb in rng4:
        for na in rng4:
            e = element_of(v_heavy, bra[nb], ket[na])
            dev_a = max(dev_a, abs(e - force(psum, nb, na)) / scale_f)
            dev_wrong = max(dev_wrong, abs(e - force(pdif, nb, na)) / scale_f)
            f_sum, f_dif = force(psum, nb, na), force(pdif, nb, na)
            z_sum, z_dif = coulomb(psum, nb, na), coulomb(pdif, nb, na)
            for sb in (1.0, -1.0):
                for sa in (1.0, -1.0):
                    eh = element_of(v_heavy, combine(bra[nb], bra_m[nb], sb), combine(ket[na], ket_m[na], sa))
                    ez = element_of(v_zeugon, combine(bra[nb], bra_m[nb], sb), combine(ket[na], ket_m[na], sa))
                    if sb != sa:
                        want_h, want_z = 0j, 0j
                    elif sa > 0:
                        want_h, want_z = f_dif + f_sum, z_dif + z_sum
                    else:
                        want_h, want_z = -(f_dif - f_sum), z_dif - z_sum
                    if sb == sa:
                        dev_same = max(dev_same, abs(eh - want_h) / scale_f)
                    else:
                        dev_mixed = max(dev_mixed, abs(eh - want_h) / scale_f)
                    dev_c = max(dev_c, abs(ez - want_z) / scale_z)
    return dev_a, dev_same, dev_mixed, dev_c, dev_wrong


def read_table(path: Path) -> dict[str, float]:
    out: dict[str, float] = {}
    for line in path.read_text().splitlines()[1:]:
        parts = line.split("\t")
        if len(parts) == 2:
            try:
                out[parts[0]] = float(parts[1])
            except ValueError:
                pass
    return out


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    rows: list[tuple[str, str]] = []
    all_ok = True
    rng = random.Random(20261205)

    def record(ident: str, what: str, x: float, tol: float) -> None:
        nonlocal all_ok
        good = x < tol
        all_ok = all_ok and good
        print(f"{ident:<4} {'verified' if good else 'FAILS':<9} largest deviation {x:9.2e}   {what}")
        rows.append((f"check {ident}: largest deviation ({what})", f"{x:.3e}"))

    print("PART 1. Checks")
    # ---- J2 (and J1 at rest): particles at rest ----
    dev1 = 0.0
    dev2 = 0.0
    zero: Vec3 = (0.0, 0.0, 0.0)
    for _ in range(20):
        m = rng.uniform(0.1, 1.0)
        th = rng.uniform(0.0, math.pi / 2)
        c, s = math.cos(th), math.sin(th)
        f = Forces(zero, zero, m, c, s)
        for nb in range(4):
            for na in range(4):
                dev1 = max(dev1, abs(overlap(f.kets[nb], f.kets[na]) - kd(na, nb)))
                dev2 = max(dev2, abs(f.vds[nb][na] + s * s * kd(na, nb)), abs(f.zrho[nb][na] + 0.25 * kd(na, nb)))
                sign = 1.0 if na == 0 else -1.0
                dev2 = max(dev2, abs(f.yt[nb][na] - sign * 0.5 * c * c * kd(na, nb)))
                for i in range(3):
                    for j in range(3):
                        if na == 0 and nb == 0:
                            dev2 = max(dev2, abs(f.ys[0][0][i][j] + 0.5 * s * s * kd(i, j)))
                        elif na > 0 and nb > 0:
                            a, b = na - 1, nb - 1
                            form = -0.5 * s * s * (kd(a, b) * kd(i, j) - kd(b, i) * kd(a, j) - kd(b, j) * kd(a, i))
                            dev2 = max(dev2, abs(f.ys[nb][na][i][j] - form))
                        else:
                            dev2 = max(dev2, abs(f.ys[nb][na][i][j] + f.ys[nb][na][j][i]))

    # ---- J3: the benchmark at three pairs of momenta, against the table of the Rust program ----
    rust_path = root / "reports" / "pair" / "spin1_forces_rust.tsv"
    dev3 = float("inf")
    dev5 = float("inf")
    cases: list[tuple[Vec3, Vec3]] = [((0.1, -0.2, 0.3), (0.25, 0.15, -0.1)), ((0.0, 0.0, 0.4), (0.4, 0.0, 0.0)), ((0.3, 0.4, 0.5), (-0.6, 0.2, 0.7))]
    shown: list[str] = []
    if rust_path.exists():
        rust = read_table(rust_path)
        m, c, s = rust["m_star"], rust["cosine of the mixing angle, m_ds/m_star"], rust["sine of the mixing angle, upsilon_star/m_star"]
        dev3 = 0.0
        dev5 = 0.0
        for ic, (k, q) in enumerate(cases):
            f = Forces(k, q, m, c, s)
            pp = (k[0] + q[0], k[1] + q[1], k[2] + q[2])
            for nb in range(4):
                for na in range(4):
                    dev1 = max(dev1, abs(overlap(f.kets[nb], f.kets[na]) - kd(na, nb)), abs(overlap(f.bras[nb], f.bras[na]) - kd(na, nb)))
                    tr = sum(f.ys[nb][na][i][i] for i in range(3))
                    lo = sum(f.ys[nb][na][i][j] * pp[i] * pp[j] for i in range(3) for j in range(3))
                    tag = f"case {ic + 1} <{nb}|{na}>"
                    for qn, x in (("vds", f.vds[nb][na]), ("zrho", f.zrho[nb][na]), ("yt", f.yt[nb][na]), ("ys trace", tr), ("ys longitudinal", lo)):
                        dev3 = max(dev3, abs(x.real - rust[f"{tag} {qn} re"]), abs(x.imag - rust[f"{tag} {qn} im"]))
                        if (na == 0) != (nb == 0):
                            dev5 = max(dev5, abs(x))
                        rows.append((f"{tag} {qn} re", f"{x.real:.12e}"))
                        rows.append((f"{tag} {qn} im", f"{x.imag:.12e}"))
            shown.append(f"case {ic + 1}: k = {k}, q = {q}")
            for n in range(4):
                shown.append(f"   <{n}|{n}>: vds {f.vds[n][n].real:16.12f}  zrho {f.zrho[n][n].real:16.12f}  yt {f.yt[n][n].real:16.12f}")
    else:
        print("the table of the Rust program is not there: run the Rust program pair_spin1 first")

    # ---- J4: the sign of the force of the heavy bosons between odd combinations (slow particles) ----
    dev4 = float("inf")
    j4_lines: list[str] = []
    j4_good = False
    if rust_path.exists():
        results4 = []
        for unit in (1.0e-5, 1.0e-3):
            k_slow: Vec3 = (0.6 * unit, -0.8 * unit, 1.1 * unit)
            q_slow: Vec3 = (-0.9 * unit, 0.5 * unit, 0.7 * unit)
            res = sign_check(k_slow, q_slow, m, c, s, 1.5 * unit)
            results4.append(res)
            speed = math.sqrt(dot(k_slow, k_slow)) / m
            j4_lines.append(f"     momenta of {speed:.2e} times the mass: (a) {res[0]:.2e}   (b) same kind {res[1]:.2e}, even with odd {res[2]:.2e}   (c) {res[3]:.2e}   with F(k-q) in the place of F(k+q): {res[4]:.3f}")
            tag = f"check J4, momenta of {speed:.2e} times the mass: "
            rows.append((tag + "(a) <q|V|k> of the heavy bosons minus F(k+q), largest deviation relative to the largest element", f"{res[0]:.3e}"))
            rows.append((tag + "(a) the same with F(k-q) in the place of F(k+q) (it must be large)", f"{res[4]:.3e}"))
            rows.append((tag + "(b) heavy bosons between two even or two odd combinations, largest relative deviation", f"{res[1]:.3e}"))
            rows.append((tag + "(b) heavy bosons between an even and an odd combination, largest relative size", f"{res[2]:.3e}"))
            rows.append((tag + "(c) zeugon between even and odd combinations, largest relative deviation", f"{res[3]:.3e}"))
        slow, fast = results4
        dev4 = max(slow[0], slow[1], slow[2], slow[3])
        # at the hundred times larger momenta a deviation of first order in the speed is a hundred times larger,
        # one of second order ten thousand times
        ratios = [fast[i] / slow[i] for i in (0, 1, 2, 3)]
        j4_good = (50.0 < ratios[0] < 200.0 and 5.0e3 < ratios[1] < 2.0e4 and 50.0 < ratios[2] < 200.0 and 5.0e3 < ratios[3] < 2.0e4
                   and slow[4] > 0.1 and fast[4] > 0.1 and max(fast[:4]) < 1e-3)
        j4_lines.append(f"     ratios of the two rows: (a) {ratios[0]:.1f}   (b) same kind {ratios[1]:.0f}, even with odd {ratios[2]:.1f}   (c) {ratios[3]:.0f}   (100: first order in the speed; 10000: second order)")
        rows.append(("check J4: ratio of the deviations (a) at the two speeds (100: first order in the speed)", f"{ratios[0]:.3e}"))
        rows.append(("check J4: ratio of the deviations (b), two even or two odd combinations, at the two speeds (10000: second order in the speed)", f"{ratios[1]:.3e}"))
        rows.append(("check J4: ratio of the sizes (b), even with odd, at the two speeds (100: first order)", f"{ratios[2]:.3e}"))
        rows.append(("check J4: ratio of the deviations (c), zeugon, at the two speeds (10000: second order)", f"{ratios[3]:.3e}"))

    record("J1", "the four pair states are orthonormal (at rest and for moving particles)", dev1, 1e-12)
    record("J2", "particles at rest: V_ds -s^2 and zeugon -1/4 in all four spin states; heavy bosons T = +c^2/2 (spin zero), -c^2/2 (spin one), S_ij as in check W5", dev2, 1e-12)
    record("J3", "moving particles, benchmark, three pairs of momenta, 4x4 spin states, five quantities: difference from the Rust program", dev3, 1e-10)
    record("J4", "slow particles, heavy bosons with the momentum they carry: <q|V|k> = F(k+q); between even combinations the force +F, between odd combinations the force -F (the opposite sign); the zeugon has the same sign in both (deviation at the lower speed)", dev4, 1e-5)
    record("J5", "moving particles, three pairs of momenta: largest element of the five quantities between the state of spin zero and a state of spin one", dev5, 1e-12)
    for line in j4_lines:
        print(line)
    print(f"     J4: the deviations between combinations of the same kind are of second order in the speed, the others of first order, and F(k-q) in the place of F(k+q) fails at both speeds: {'yes' if j4_good else 'NO'}")
    all_ok = all_ok and j4_good
    rows.append(("check J4: orders in the speed as stated, and the formula with k - q fails (1 = yes)", f"{1 if j4_good else 0}"))
    print()
    print("PART 2. The benchmark of the project at three pairs of momenta (to be compared with the output of the Rust program)")
    for line in shown:
        print(line)

    out = root / "reports" / "pair"
    out.mkdir(parents=True, exist_ok=True)
    with open(out / "spin1_forces_python.tsv", "w") as fh:
        fh.write("quantity\tvalue\n")
        for a, b in rows:
            fh.write(f"{a}\t{b}\n")
        fh.write(f"all checks pass (1 = yes)\t{1 if all_ok else 0}\n")
    print()
    print("written reports/pair/spin1_forces_python.tsv")
    print("ALL CHECKS VERIFIED" if all_ok else "SOME CHECK FAILS")
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_spin1_python -->
Execution record of the program `pair_spin1_python`:

```
program         pair_spin1_python
language        Python
command         timeout -k 10 360 python3 code/python/pair_spin1.py
started (UTC)   2026-12-05T13:49:03Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    30
output sha256   7e634069670bbcee76682c166195c23268669494a09d36088114c1411f873620
```

Complete output of this execution (standard output and error output):

~~~~
PART 1. Checks
J1   verified  largest deviation  1.11e-15   the four pair states are orthonormal (at rest and for moving particles)
J2   verified  largest deviation  8.88e-16   particles at rest: V_ds -s^2 and zeugon -1/4 in all four spin states; heavy bosons T = +c^2/2 (spin zero), -c^2/2 (spin one), S_ij as in check W5
J3   verified  largest deviation  3.20e-13   moving particles, benchmark, three pairs of momenta, 4x4 spin states, five quantities: difference from the Rust program
J4   verified  largest deviation  2.81e-06   slow particles, heavy bosons with the momentum they carry: <q|V|k> = F(k+q); between even combinations the force +F, between odd combinations the force -F (the opposite sign); the zeugon has the same sign in both (deviation at the lower speed)
J5   verified  largest deviation  5.95e-17   moving particles, three pairs of momenta: largest element of the five quantities between the state of spin zero and a state of spin one
     momenta of 3.47e-05 times the mass: (a) 1.76e-06   (b) same kind 1.20e-09, even with odd 2.81e-06   (c) 1.12e-09   with F(k-q) in the place of F(k+q): 0.608
     momenta of 3.47e-03 times the mass: (a) 1.77e-04   (b) same kind 1.20e-05, even with odd 2.81e-04   (c) 1.12e-05   with F(k-q) in the place of F(k+q): 0.608
     ratios of the two rows: (a) 100.7   (b) same kind 10000, even with odd 100.0   (c) 10000   (100: first order in the speed; 10000: second order)
     J4: the deviations between combinations of the same kind are of second order in the speed, the others of first order, and F(k-q) in the place of F(k+q) fails at both speeds: yes

PART 2. The benchmark of the project at three pairs of momenta (to be compared with the output of the Rust program)
case 1: k = (0.1, -0.2, 0.3), q = (0.25, 0.15, -0.1)
   <0|0>: vds  -0.583568445715  zrho  -0.186838192401  yt   0.130488372965
   <1|1>: vds  -0.974779692092  zrho  -0.181835848178  yt   0.099278841771
   <2|2>: vds  -0.565414033349  zrho  -0.184719295503  yt   0.012818723435
   <3|3>: vds  -0.699249752885  zrho  -0.183408637628  yt  -0.004865586764
case 2: k = (0.0, 0.0, 0.4), q = (0.4, 0.0, 0.0)
   <0|0>: vds  -0.293990270339  zrho  -0.191772393430  yt   0.120094438551
   <1|1>: vds  -0.720917067513  zrho  -0.182718900815  yt  -0.004979267873
   <2|2>: vds  -0.287643234549  zrho  -0.191772393430  yt   0.109642469835
   <3|3>: vds  -0.720917067513  zrho  -0.182718900815  yt  -0.004979267873
case 3: k = (0.3, 0.4, 0.5), q = (-0.6, 0.2, 0.7)
   <0|0>: vds   0.619407883602  zrho  -0.188258522208  yt   0.124942274769
   <1|1>: vds   0.651342480822  zrho  -0.160461170131  yt  -0.095375529415
   <2|2>: vds   0.231801705589  zrho  -0.178540167755  yt   0.095084660119
   <3|3>: vds  -0.927130977746  zrho  -0.165034513403  yt   0.114321022244

written reports/pair/spin1_forces_python.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->
