# The condensation of dark spinor pairs into a spin-zero superfluid, by the methods of Hubbard-Stratonovich, Cornwall-Jackiw-Tomboulis and Kohn-Sham
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1

## 0. What this document is

This document answers item [4] and the first part of item [5] of the task of PROJECT gq. It describes how pairs of dark
spinors, attracted by the zeugon, condense into a superfluid whose order parameter has spin zero; it does so by three
methods and shows by three independent programs that the three methods give the same ground state, the same first
excited state and the same gap; it defines an effective Lagrangian for each method and splits it into a kinetic and a
potential part. Section 8 says plainly what is established and what is not. Every symbol used is defined in Section 1.

## 1. Symbols and words

**Units.** $c=\hbar=1$; the unit of mass is the momentum cutoff $\mathsf k_{\max}$.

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
| $(+)$, $(-)$ | the two members of the dark spinor $\hat\Psi_{\rm ds}$ (third dark-isospin component $\pm\tfrac12$) |
| $m_\star$ | their common mass after the first breaking; here $m_\star=0.428345\,\mathsf k_{\max}$ |
| $\mu_{\rm N}$ | chemical potential of dark fermion number (the energy needed to add one dark spinor) |
| $\vec{\mathsf k}$, $k$ | a momentum and its magnitude; $\int_k$ stands for $\int\frac{d^3\mathsf k}{(2\pi)^3}=\frac1{2\pi^2}\int_0^{\mathsf k_{\max}}k^2dk$ |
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
$\hat c^{(\pm)}_{\vec{\mathsf k},s}$ of particles of momentum $\vec{\mathsf k}$ and spin $s=\pm\tfrac12$, its part that pairs opposite momenta is
$$\hat P=\sum_{\vec{\mathsf k},s}\hat c^{(-)}_{-\vec{\mathsf k},-s}\,\hat c^{(+)}_{\vec{\mathsf k},s}\quad(\text{and the same for antiparticles}),$$
two pairs for each $\vec{\mathsf k}$. The zeugon attracts $(+)$ and $(-)$, and the fermion-number boson repels them; at
distances larger than the screening length of the medium their net effect in this channel is represented by the *reduced
pairing interaction*
$$\hat H=\sum_{\vec{\mathsf k},s,\pm}\xi^-_k\,\hat c^{(\pm)\dagger}_{\vec{\mathsf k},s}\hat c^{(\pm)}_{\vec{\mathsf k},s}+(\text{antiparticles with }\xi^+_k)-\frac{G_{\rm pair}}{{\rm Vol}}\hat P^\dagger\hat P,\qquad G_{\rm pair}>0 ,$$
with momenta up to $\mathsf k_{\max}$. This is the model of Bardeen, Cooper and Schrieffer for the pair channel of gq; the
value of $G_{\rm pair}$ in terms of the gauge couplings is not derived here (Section 8).

## 3. The three methods

### 3.1 Hubbard-Stratonovich (HS)

The quartic term is rewritten with an auxiliary complex field $\Delta$:
$-\frac{G_{\rm pair}}{\rm Vol}\hat P^\dagger\hat P\to\frac{{\rm Vol}}{G_{\rm pair}}\vert\Delta\vert^2-\Delta^*\hat P-\Delta\hat P^\dagger$ (complete the square). For a
constant $\Delta$ the Hamiltonian is quadratic; each pair $(\vec{\mathsf k},s;-\vec{\mathsf k},-s)$ is a two-level problem with the energies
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
$$V^{\rm KS}_{\rm eff}(\vert\Delta\vert)=\Big[2\int_k\Big(\xi^-_k(1-\tfrac{\xi^-_k}{E^-_k})+\xi^+_k(1-\tfrac{\xi^+_k}{E^+_k})\Big)-G_{\rm pair}\chi^2+\mu\,n_{\rm N}\Big]_{\mu=\mu(\vert\Delta\vert;n_{\rm N})}-\big[\text{the same at }\Delta=0\big].$$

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
pressure $P$ of the superfluid evaluated at the invariant
$\sqrt{(\mu_{\rm N}-\tfrac12\partial_t\varphi_\Delta)^2-(\tfrac12\nabla\varphi_\Delta)^2}$ (Son 2002). Expanding to second order, with $dP/d\mu_{\rm N}=n_{\rm N}$,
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

## 9. Provenance

| item | value |
|:--|:--|
| programs | `code/rust/superfluid` (1 s); `code/python/superfluid.py` (under 1 s); `code/wolfram/superfluid.wls` (5 s, also the figure) |
| how to run | `cd code/rust/superfluid && cargo run --release`; `python3 code/python/superfluid.py`; `timeout -k 10 360 wolframscript -file code/wolfram/superfluid.wls` (the Rust program first: the Wolfram figure reads its table) |
| reports | `reports/superfluid/results_rust.tsv`, `recursion_rust.tsv`, `potentials_rust.tsv`, `results_python.tsv`, `results_wolfram.tsv` |
| figure | `figures/fig_superfluid_potentials.pdf` and `.png` |
| software | Rust 1.100.1; Python 3.15.2 (standard library); Mathematica 15.0.1 with WolframScript 1.14.0; computer M5MAX |
| a correction made | the first run of the Wolfram program compared against a table row that was not numeric; the import now keeps numeric rows only |
| written by | the assistant of PROJECT gq, for Patrick Lee Nash, Ph.D.; 5 December 2026 |

**References.** J. Bardeen, L. N. Cooper and J. R. Schrieffer, Phys. Rev. 108, 1175 (1957). J. M. Cornwall, R. Jackiw and
E. Tomboulis, Phys. Rev. D 10, 2428 (1974). J. Hubbard, Phys. Rev. Lett. 3, 77 (1959). W. Kohn and L. J. Sham, Phys. Rev.
140, A1133 (1965). L. N. Oliveira, E. K. U. Gross and W. Kohn, Phys. Rev. Lett. 60, 2430 (1988). D. T. Son,
arXiv:hep-ph/0204199 (2002).
