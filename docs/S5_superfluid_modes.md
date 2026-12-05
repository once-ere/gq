# The superfluid of dark spinor pairs in motion: the field equation of the pair field, the amplitude mode, the gauge bosons in the superfluid, and the strength of the pairing
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 4

## 0. What this document is

This document completes item [5] of the task of PROJECT gq. Item [5] asks for the effective field equation of the
condensate of pairs of dark spinors, and for the effective Lagrangians of the three methods (Cornwall-Jackiw-Tomboulis,
Hubbard-Stratonovich, Kohn-Sham), each split into a kinetic and a potential part. The static part of this, the
potential parts, and the kinetic part of the *phase* of the pair field were established earlier in the project. Four
things were left open, and this document does them:

1. the **field equation of the pair field in time** (Section 2), in its exact mean-field form and in its linear form
   (Section 3);
2. the **kinetic term of the amplitude** of the pair field, and the place of the *amplitude mode* (Section 4): the mode
   sits exactly at twice the gap, which is where pairs break; a local Lagrangian with a kinetic term would put it at
   $3.42$ times the gap, so such a Lagrangian is valid only for slow changes. The motion after a small disturbance is
   computed directly (Section 5): the gap oscillates at twice its late-time value and the oscillation dies away like
   $1/\sqrt t$;
3. the **masses that the condensate gives to the gauge bosons** (Section 6);
4. the **strength of the pairing** that the exchange of zeugons provides (Section 7). The result is stated plainly: for
   a weak gauge coupling it is far smaller than the benchmark value that the project uses, and the gap that belongs to
   it is exponentially small. Version 4 adds what versions 1 to 3 left out of this estimate without saying so: the
   two heavy gauge bosons of dark isospin, which act against the pair, and the potential of the dark spinor itself.

Every number was produced by a program printed in full in Appendix A, with its command and complete output: one program
in Rust, one in Python and one in the Wolfram Language. The Wolfram program verifies the algebra exactly (ten checks,
L1 to L10); the three programs integrate the equations of motion with three different methods and agree to ten digits.
Every symbol is defined in Section 1. Section 9 says what is established, what is assumed and what was not done; Section
10 records how the results were obtained, including a wrong sign in the first version of the time evolution that a
built-in check exposed.

## 1. Symbols and words

**Units.** $c=\hbar=1$; energies, momenta, masses and inverse times in units of the momentum cutoff $\mathsf k_{\max}$.

| symbol | meaning |
|:--|:--|
| $\Psi$ | the dark spinor: a quantized fermion field with eight anticommuting components, a Dirac spinor that is a doublet of dark isospin with the members $(+)$ and $(-)$ |
| $m_\star$ | the mass of both members after the first symmetry breaking; benchmark $0.428345\,\mathsf k_{\max}$ |
| $\mu_{\rm N}$, $n_{\rm N}$ | the chemical potential and the density of dark fermion number; benchmark $\mu_{\rm N}=0.6\,\mathsf k_{\max}$ |
| $\mathsf k_{\rm F}$, $\mathsf D_{\rm F}$ | the Fermi momentum $\sqrt{\mu_{\rm N}^2-m_\star^2}$ and the density of states of one fermion mode at the Fermi surface, $\mathsf k_{\rm F}\mu_{\rm N}/(2\pi^2)$ |
| $\epsilon_k$ | $\sqrt{k^2+m_\star^2}$, the energy of a dark spinor of momentum $k$ |
| $G_{\rm pair}$ | the coupling of the pairing interaction; benchmark $12/\mathsf k_{\max}^2$ |
| $\Delta=\Delta_1+i\Delta_2$ | the pair field (a complex number for a uniform state); $\vert\Delta\vert$ is the gap; $\Delta_0$ its value in the ground state (benchmark $0.0943713$); $\varphi_\Delta$ its phase |
| $\ell$ | label of a *mode*: a momentum $k_\ell$ of the grid of the momentum integral, and the kind of pair (particles or antiparticles) |
| $\xi_\ell$ | the energy of mode $\ell$: $\epsilon_k-\mu_{\rm N}$ for a pair of particles, $-(\epsilon_k+\mu_{\rm N})$ for a pair of antiparticles |
| $E_\ell$ | $\sqrt{\xi_\ell^2+\vert\Delta\vert^2}$; $2E_\ell$ is the energy needed to break the pair of mode $\ell$ |
| $\mathsf w_\ell$ | the weight of mode $\ell$ in a sum over modes: $2k_\ell^2/(2\pi^2)$ times the weight of the node $k_\ell$ in the quadrature of the momentum integral; the 2 counts the two spin orders of a pair. a sum $\sum_\ell\mathsf w_\ell(\dots)$ over the modes is twice the integral $\int\frac{d^3k}{(2\pi)^3}$ of the same quantity over both kinds of pairs (in the programs the weight has the name W) |
| $\vec{\mathsf s}_\ell=(\mathsf s_{\ell,1},\mathsf s_{\ell,2},\mathsf s_{\ell,3})$ | the pseudospin of mode $\ell$ (Section 2), a vector of length $\tfrac12$, with its three components (the programs of Appendix A call them `sx`, `sy`, `sz`) |
| $\vec{\mathsf b}_\ell$ | the vector $(2\Delta_1,-2\Delta_2,-2\xi_\ell)$ about which the pseudospin of mode $\ell$ turns |
| $\omega_{\rm osc}$ | the frequency of a small oscillation (time dependence $e^{-i\omega_{\rm osc}t}$) |
| $\mathsf K_{11}$, $\mathsf K_{12}$, $\mathsf K_{22}$ | the kernels of the linear field equation (Section 3); $\mathsf J$ and $\mathsf X$ are the two sums over modes in them |
| $V^{\rm X}_{\rm eff}$, $\mathcal L^{\rm X}$ | the effective potential and the effective Lagrangian of the method X (HS, CJT or KS); at the minimum the three potentials agree, and $V''_{\rm eff}$ is their common second derivative with respect to $\vert\Delta\vert$ there |
| $\mathsf Z_{\rm amp}$ | the coefficient of the kinetic term $\tfrac12\mathsf Z_{\rm amp}(\partial_t\vert\Delta\vert)^2$ of the amplitude |
| $G_{\rm i}$, $G_{\rm f}$, $\Delta_\infty$ | in Section 5: the coupling before and after the disturbance; the late-time mean of $\vert\Delta(t)\vert$ |
| $g_{\rm I}$, $g_{\rm N}$ | the gauge couplings of dark isospin and of dark fermion number |
| $\mathcal Z_\mu$, $\mathcal B_\mu$, $\mathcal Y^\pm_\mu$ | the zeugon (the massless gauge boson that the first breaking leaves; a member $(+)$ has the zeugon charge $+\tfrac12g_{\rm I}$, a member $(-)$ the charge $-\tfrac12g_{\rm I}$); the gauge boson of dark fermion number (every dark spinor has the charge $g_{\rm N}$); the two massive gauge bosons of dark isospin |
| $m_{\rm el}$, $m_{\rm mag}$ | the electric and the magnetic mass of $\mathcal B_\mu$ in the superfluid |
| $m_{\rm D}$ | the screening mass of the zeugon in the unpaired gas |
| $\alpha_{\mathcal Z}$ | $g_{\rm I}^2/(16\pi)$: the strength of the zeugon force between two dark spinors, in the place where electrodynamics has the fine-structure constant |
| $G_{\mathcal Z}$ | the pairing coupling that the exchange of one zeugon provides |
| $\mathcal Y^1_\mu$, $\mathcal Y^2_\mu$; $m_{\mathcal Y}$; $f$ | the two gauge bosons of dark isospin that the first breaking makes massive ($\mathcal Y^\pm_\mu$ are their combinations $(\mathcal Y^1_\mu\mp i\mathcal Y^2_\mu)/\sqrt2$); their mass, $0.0684\,g_{\rm I}\,\mathsf k_{\max}$ for the benchmark; the decay constant of the first breaking, $0.068823\,\mathsf k_{\max}$ |
| $m_{\rm ds}$, $G_{\rm P}$, $\upsilon_\star$, $\theta_\star$ | the mass parameter ($0.05\,\mathsf k_{\max}$) and the quartic coupling ($30/\mathsf k_{\max}^2$) of the potential of the dark spinor; the value of the order parameter of the first breaking, with $m_\star^2=m_{\rm ds}^2+\upsilon_\star^2$; the *mixing angle* with $\cos\theta_\star=m_{\rm ds}/m_\star$, $\sin\theta_\star=\upsilon_\star/m_\star$ (benchmark: $\sin^2\theta_\star=0.986375$); $m_{\mathcal Y}=g_{\rm I}\sin\theta_\star f$ |
| $G^{\rm ds}_{\rm pair}$, $G^{\rm ds}_{\rm like}$ | the pairing coupling that the potential of the dark spinor provides to the pair of the project (one member $(+)$, one member $(-)$) and to a pair of two like members (Section 7) |
| $r$, $\vec r$ | the distance between two dark spinors and the vector from one to the other |
| $\vec k$, $\vec k'$; $V_{\rm c}$ | the momenta of a particle before and after a scattering; the strength of a contact potential (Section 7) |
| $C_{\rm wc}$ | the constant of the gap equation at weak coupling, $1/G_{\rm pair}=2\mathsf D_{\rm F}\ln(1/\Delta_0)+C_{\rm wc}$ |
| $\kappa_{\rm E}$, $M_{\rm Pl}$ | $8\pi G_{\rm Newton}$ with Newton's constant $G_{\rm Newton}$; the Planck mass $G_{\rm Newton}^{-1/2}$ |

**Words.** *Pair field*: the order parameter of the superfluid, the expectation value of the operator that removes a
pair of spin zero, times the coupling. *Gap*: the size of the pair field; to break one pair costs at least twice the gap.
*Mean field*: every pair feels only the average pair field made by all the others. *Collective mode*: a motion of the
pair field as a whole. *Amplitude mode*: an oscillation of the size of the pair field. *Phase mode*: a slow rotation of
its phase from place to place, the sound wave of the superfluid. *Pair-breaking threshold*: the smallest energy, twice
the gap, at which a disturbance can break a pair. *Kernel*: the function of the frequency that multiplies a small change
of the pair field in its linear field equation; a collective mode is a frequency at which the equation has a solution.
*Local Lagrangian*: a Lagrangian that contains the field and its first derivatives at one point only. *Screening*: the
weakening of a force at long range by the charges of a medium. *Meissner effect*: a superconductor gives a mass to the
gauge field whose charge its pairs carry, so that the field cannot enter it.

## 2. The field equation of the pair field

**The model.** As in the earlier parts of the project, pairs of spin zero are formed from a member $(+)$ and a member
$(-)$ with opposite momenta, and the interaction is the reduced pairing interaction of strength $G_{\rm pair}$, which
moves pairs from one momentum to another. For each momentum $k$ there are two kinds of pairs: a pair of particles, with
the energy $2(\epsilon_k-\mu_{\rm N})$ and the dark fermion number $+2$, and a pair of antiparticles, with the energy
$2(\epsilon_k+\mu_{\rm N})$ and the dark fermion number $-2$.

**Pseudospins.** A given pair state is either empty or filled. Such a two-state system is a spin $\tfrac12$: for each
mode $\ell$ define the *pseudospin* $\vec{\mathsf s}_\ell$ by
$$\mathsf s_{\ell,1}-i\,\mathsf s_{\ell,2}=\text{(the pair amplitude of mode }\ell),$$
$$\mathsf s_{\ell,3}=\begin{cases}(\text{occupation of the pair})-\tfrac12&\text{for a pair of particles, with }\xi_\ell=\epsilon_k-\mu_{\rm N},\\[2pt]\tfrac12-(\text{occupation of the pair})&\text{for a pair of antiparticles, with }\xi_\ell=-(\epsilon_k+\mu_{\rm N}).\end{cases}$$
The opposite definition for antiparticles is forced by the dark fermion number: to create a pair of antiparticles
lowers it by 2, exactly as to remove a pair of particles does, so both kinds of pairs couple to the pair field in the
same way only with this definition. With it, $2\sum_\ell\mathsf w_\ell\mathsf s_{\ell,3}$ is the density of dark fermion number (up to a
constant) for both kinds, and a change of the chemical potential shifts every $\xi_\ell$ by the same amount.

**The equations.** In the mean field the energy is $\sum_\ell\mathsf w_\ell\,2\xi_\ell\mathsf s_{\ell,3}-\vert\Delta\vert^2/G_{\rm pair}$ with the pair field
$$\Delta_1=G_{\rm pair}\sum_\ell\mathsf w_\ell\,\mathsf s_{\ell,1},\qquad\Delta_2=-G_{\rm pair}\sum_\ell\mathsf w_\ell\,\mathsf s_{\ell,2} ,$$
and each pseudospin turns about its own vector $\vec{\mathsf b}_\ell$:
$$\boxed{\ \frac{d\vec{\mathsf s}_\ell}{dt}=\vec{\mathsf s}_\ell\times\vec{\mathsf b}_\ell,\qquad\vec{\mathsf b}_\ell=(2\Delta_1,\,-2\Delta_2,\,-2\xi_\ell)\ }$$
Together with the two sums for $\Delta_1$ and $\Delta_2$ this is a closed system: **the field equation of a uniform pair
field in time.** It is not a differential equation for $\Delta(t)$ alone; the pair field at one time depends on the
whole earlier history of all the pairs, which the pseudospins carry. It conserves the length of every pseudospin and
the dark fermion number $\sum_\ell\mathsf w_\ell\mathsf s_{\ell,3}$ (check L1).

**The ground state.** The pseudospins do not move if each is parallel to its vector:
$$\vec{\mathsf s}_\ell=\Big(\frac{\Delta_0}{2E_\ell},\ 0,\ -\frac{\xi_\ell}{2E_\ell}\Big),\qquad\text{and the sum for }\Delta_1\text{ gives}\qquad\frac{1}{G_{\rm pair}}=\sum_\ell\frac{\mathsf w_\ell}{2E_\ell} ,$$
the gap equation of the project (with $\Delta_0$ real). So **the static field equation is the gap equation**, the
condition $dV^{\rm X}_{\rm eff}/d\vert\Delta\vert=0$ of each of the three methods.

## 3. The linear field equation: two channels

Let the pair field differ from its ground-state value by a small amount, $\Delta=\Delta_0+\delta\Delta_1+i\,\delta\Delta_2$, oscillating with the
frequency $\omega_{\rm osc}$. To first order $\delta\Delta_1$ is a change of the size of the pair field (the *amplitude channel*) and
$\delta\Delta_2=\Delta_0\,\delta\varphi_\Delta$ a change of its phase (the *phase channel*). Linearizing the equations of Section 2 and solving for the
change of each pseudospin (check L3) gives, with the gap equation (check L4),
$$\mathsf K_{11}\,\delta\Delta_1+\mathsf K_{12}\,\delta\Delta_2=0,\qquad-\mathsf K_{12}\,\delta\Delta_1+\mathsf K_{22}\,\delta\Delta_2=0 ,$$
$$\mathsf K_{11}=(4\Delta_0^2-\omega_{\rm osc}^2)\,\mathsf J,\qquad\mathsf K_{22}=-\omega_{\rm osc}^2\,\mathsf J,\qquad\mathsf K_{12}=-i\,\omega_{\rm osc}\,\mathsf X ,$$
$$\mathsf J(\omega_{\rm osc})=\sum_\ell\frac{\mathsf w_\ell}{2E_\ell\,(4E_\ell^2-\omega_{\rm osc}^2)},\qquad\mathsf X(\omega_{\rm osc})=\sum_\ell\frac{\mathsf w_\ell\,\xi_\ell}{E_\ell\,(4E_\ell^2-\omega_{\rm osc}^2)} .$$
This is **the linear field equation of the pair field**. Three things can be read from it.

1. *The phase channel alone* ($\mathsf K_{22}=0$) has its solution at $\omega_{\rm osc}=0$: a uniform rotation of the phase costs
   nothing. This is the Goldstone mode of the broken symmetry of dark fermion number.
2. *The amplitude channel alone* ($\mathsf K_{11}=0$) has its solution **exactly at $\omega_{\rm osc}=2\Delta_0$**, because $\mathsf J$ is
   positive below that frequency. Twice the gap is the pair-breaking threshold: the amplitude mode sits at the edge
   of the continuum of broken pairs. It is not a sharp oscillation: $\mathsf J$ becomes infinite at the threshold, and
   $\mathsf K_{11}$ vanishes there like a square root (numerically $\mathsf K_{11}/\mathsf K_{11}(0)$ divided by
   $\sqrt{1-\omega_{\rm osc}^2/4\Delta_0^2}$ is $1.42$, $1.49$, $1.52$ at $0.99$, $0.999$, $0.9999$ of the threshold).
3. *The two channels are coupled* by $\mathsf X$, which would vanish if the modes were distributed symmetrically about
   the Fermi surface. In this model they are not: $\mathsf X(0)^2/(4\Delta_0^2\mathsf J(0)^2)=0.352$. With the coupling the two equations
   have a solution only if $\omega_{\rm osc}^2\,[(4\Delta_0^2-\omega_{\rm osc}^2)\mathsf J^2+\mathsf X^2]=0$; the bracket is positive below the
   threshold, so the only true mode below $2\Delta_0$ is the phase mode. The amplitude mode survives as the
   singularity at the threshold, and that singularity governs the motion in time (Section 5).

**A check of the whole construction.** Eliminating the amplitude from the two equations at low frequency gives the
kinetic coefficient of the phase, $\Delta_0^2\mathsf J(0)+\mathsf X(0)^2/(4\mathsf J(0))$ per unit of $(\partial_t\varphi_\Delta)^2$. Thermodynamics demands that it
be $\tfrac18dn_{\rm N}/d\mu_{\rm N}$, the coefficient that the project found earlier from the pressure of the superfluid. The Rust program
computes both independently: $0.0088366490$ and $0.0088366487$. They agree to 3 parts in $10^8$.

## 4. The amplitude: its kinetic term, and why a local Lagrangian is not enough

**The expansion at low frequency.** Check L5: per mode,
$\frac{4\Delta_0^2-\omega_{\rm osc}^2}{2E(4E^2-\omega_{\rm osc}^2)}=\frac{\Delta_0^2}{2E^3}-\omega_{\rm osc}^2\frac{\xi^2}{8E^5}+O(\omega_{\rm osc}^4)$. Hence
$$\mathsf K_{11}=\tfrac12V''_{\rm eff}-\tfrac12\mathsf Z_{\rm amp}\,\omega_{\rm osc}^2+\dots,\qquad\tfrac12V''_{\rm eff}=\Delta_0^2\sum_\ell\frac{\mathsf w_\ell}{2E_\ell^3},\qquad\mathsf Z_{\rm amp}=\sum_\ell\frac{\mathsf w_\ell\,\xi_\ell^2}{4E_\ell^5} ,$$
where $V''_{\rm eff}$ is the curvature (the second derivative with respect to $\vert\Delta\vert$) of the effective potential at its minimum (check L6; the three methods have the same
curvature there). For a slowly changing amplitude this is the field equation of the local Lagrangian
$$\mathcal L_{\rm amp}=\tfrac12\,\mathsf Z_{\rm amp}\,(\partial_t\vert\Delta\vert)^2-V^{\rm X}_{\rm eff}(\vert\Delta\vert) .$$
For the benchmark (Rust and Python programs, agreeing to 13 digits):

| quantity | value |
|:--|:--|
| $\Delta_0$ | $0.0943713398\,\mathsf k_{\max}$ |
| $\tfrac12V''_{\rm eff}$ | $0.0261398669\,\mathsf k_{\max}^2$ |
| $\mathsf Z_{\rm amp}$ | $0.5016961432$ |
| frequency of the local Lagrangian, $\sqrt{V''_{\rm eff}/\mathsf Z_{\rm amp}}$ | $0.3228\,\mathsf k_{\max}=3.4206\,\Delta_0$ |
| exact zero of the amplitude channel, $2\Delta_0$ | $0.1887\,\mathsf k_{\max}$ |

**The local Lagrangian gives the wrong mode.** It would let the amplitude oscillate at $3.42\,\Delta_0$; the exact
kernel has its zero at $2\Delta_0$ (Figure 1). This is not a defect of the numbers: with a constant density of states
the two integrals can be done by hand, and $\sqrt{V''_{\rm eff}/\mathsf Z_{\rm amp}}=\sqrt{12}\,\Delta_0=3.46\,\Delta_0$ for every weak coupling (check L7).
The reason is that the kernel is not a smooth function of the frequency near the threshold, so a power series in the
frequency, which is what a local Lagrangian is, cannot reach it. **The kinetic term $\tfrac12\mathsf Z_{\rm amp}(\partial_t\vert\Delta\vert)^2$ is
correct for changes that are slow compared with $1/\Delta_0$, and for nothing else.**

![Figure 1. The kernel of the amplitude channel as a function of the frequency, in units of its value at zero frequency. Solid: the exact kernel; it falls to zero at twice the gap (the dot), the pair-breaking threshold, like a square root. Dashed: the kernel of the local Lagrangian (a kinetic term and the curvature of the potential); it agrees at low frequency and reaches zero only at 1.71 times the threshold. Made by the program modes.wls from the table of the Rust program modes.](figures/fig_amplitude_kernel.pdf)

**The effective Lagrangians of the three methods, completed.** For X = HS, CJT, KS, with
$\Delta=\vert\Delta\vert e^{i\varphi_\Delta}$, to second order in slow changes:
$$\mathcal L^{\rm X}=\mathcal L^{\rm X}_{\rm kin}+\mathcal L^{\rm X}_{\rm pot},\qquad\mathcal L^{\rm X}_{\rm pot}=-V^{\rm X}_{\rm eff}(\vert\Delta\vert),$$
$$\mathcal L^{\rm X}_{\rm kin}=\tfrac12\mathsf Z_{\rm amp}(\partial_t\vert\Delta\vert)^2+\Delta_0^2\mathsf J(0)\,(\partial_t\varphi_\Delta)^2-2\Delta_0\mathsf X(0)\,\delta\vert\Delta\vert\;\partial_t\varphi_\Delta-\frac{n_{\rm N}}{2\mu_{\rm N}}\Big(\frac{\nabla\varphi_\Delta}{2}\Big)^2 ,$$
with $\delta\vert\Delta\vert=\vert\Delta\vert-\Delta_0$. The first three terms reproduce the linear field equation of Section 3 at low frequency: check L10
verifies that their Euler-Lagrange equations, with the curvature term of the potential, are the two linear equations
with the low-frequency kernels. The third term is the coupling of the two channels. It says that a phase that turns
in time changes the size of the pair field, which is the statement that the gap depends on the chemical potential:
$d\Delta_0/d\mu_{\rm N}=\mathsf X(0)/(2\Delta_0\mathsf J(0))$. The Rust program computes this derivative from the kernels and, independently, from the
gap equation at two neighbouring chemical potentials: $0.59347304$ and $0.59347302$. When the amplitude is eliminated,
the second and third terms combine into $\tfrac18\frac{dn_{\rm N}}{d\mu_{\rm N}}(\partial_t\varphi_\Delta)^2$, the form used earlier in the project (also check L10). The
last term, the stiffness of the phase against gradients, is the one found earlier from the pressure of the superfluid.
The kinetic part is the same for the three methods, because at this order the three are formulations of one mean-field
theory; they differ in $V^{\rm X}_{\rm eff}$ away from its minimum. Benchmark values (all printed by the Rust program; $\mathsf Z_{\rm amp}$ and
$\mathsf J$ are pure numbers): $\mathsf Z_{\rm amp}=0.5017$; $\mathsf J(0)=0.73378$; $\mathsf X(0)=+0.082193\,\mathsf k_{\max}$; $\Delta_0^2\mathsf J(0)=0.006535\,\mathsf k_{\max}^2$;
$2\Delta_0\mathsf X(0)=0.015513\,\mathsf k_{\max}^2$; $\tfrac18dn_{\rm N}/d\mu_{\rm N}=0.008837\,\mathsf k_{\max}^2$; $n_{\rm N}/(8\mu_{\rm N})=0.001466\,\mathsf k_{\max}^2$.

**What the model cannot give.** The reduced pairing interaction contains only pairs of zero total momentum, so it says
nothing about an amplitude that varies from place to place: a term $(\nabla\vert\Delta\vert)^2$ is not defined by it and is not
given here.

## 5. The motion after a small disturbance

The field equation of Section 2 can be solved directly. At $t=0$ the system is in the ground state that belongs to the
coupling $G_{\rm i}=11.8$, and from then on it moves with $G_{\rm f}=12$ (the benchmark); the gaps of the two couplings are
$0.089404$ and $0.094371$, so the gap that belongs to the new coupling is $5.6$ per cent larger than the gap at the
start ($0.094371/0.089404=1.0556$): a small disturbance.

**Method.** 800 momenta (400 Gauss-Legendre nodes below the Fermi momentum and 400 above), two kinds of pairs each:
4800 equations. The Rust program uses the second-order backward differentiation formula. For a given pair field at the
new time the equation of each pseudospin is linear and is solved in closed form (check L2); the two unknowns
$\Delta_1,\Delta_2$ at the new time are found by Newton's method; each run is made with two step sizes and extrapolated (the
estimated error of $\vert\Delta(t)\vert$ is $2\times10^{-8}$ up to $t=800$). No Runge-Kutta method is used.

**Agreement of three programs.** A smaller system (20 + 20 nodes) is integrated by all three programs, each with its own
method: Rust (backward differentiation), Python (trapezoidal rule), Wolfram (the solver IDA). At $t=5,10,\dots,40$ the
three values of $\vert\Delta\vert$ agree to better than 7 parts in $10^{11}$.

**Result** (Figure 2):

| quantity | value |
|:--|:--|
| late-time mean of $\vert\Delta\vert$, $\Delta_\infty$ | $0.0930528\,\mathsf k_{\max}$, which is $1.40$ per cent below the gap of the final coupling |
| frequency of the oscillation, $100\le t\le400$ | $0.18583$, that is $0.99851\times2\Delta_\infty$ |
| frequency of the oscillation, $400\le t\le800$ | $0.18612$, that is $1.00006\times2\Delta_\infty$ |
| decay of the oscillation: the amplitude falls like a power of the time $t$ | the power is $-0.4988$ |
| amplitude times $\sqrt t$ at $t=114$ and at $t=789$ | $0.0041561$ and $0.0041546$ |

![Figure 2. The size of the pair field after the pairing coupling is changed from 11.8 to 12 at time zero. The pair field does not settle at the gap of the new coupling (dotted line): it oscillates about a slightly smaller value, at twice that value, and the oscillation dies away like one over the square root of the time (dashed lines). The fine ripples at the very beginning are the pairs of antiparticles, which respond at a much higher frequency. Made by the program modes.wls from the table of the Rust program modes.](figures/fig_gap_oscillation.pdf)

**Reading the result.** (i) The frequency is twice the gap, the place of the amplitude mode found in Section 3, and
not the $3.42\,\Delta_0$ of the local Lagrangian. (ii) The oscillation is not damped exponentially; it dies away like
$t^{-1/2}$, which is the mark of the square-root singularity at the pair-breaking threshold: the pairs near the Fermi
surface, each oscillating at its own $2E_\ell\ge2\Delta_\infty$, slowly fall out of step. (iii) The pair field settles below
the equilibrium gap of the final coupling, because the sudden change leaves the superfluid with more energy than its
ground state has, and in the mean field at zero temperature it has no way to get rid of it. All three features are
those known for superconductors after a sudden small change; here they are established for the model of the project
by direct computation.

## 6. The gauge bosons in the superfluid

**The boson of dark fermion number.** A pair has the charge $2g_{\rm N}$ of the gauge field $\mathcal B_\mu$. The phase of the pair
field and the gauge field can therefore enter only in the combination $\tfrac12\partial_\mu\varphi_\Delta-g_{\rm N}\mathcal B_\mu$. Putting this into the phase
terms of Section 4 and choosing the gauge in which the phase is zero leaves (check L9)
$$\tfrac12\,g_{\rm N}^2\,\frac{dn_{\rm N}}{d\mu_{\rm N}}\,\mathcal B_0^2-\tfrac12\,g_{\rm N}^2\,\frac{n_{\rm N}}{\mu_{\rm N}}\,\vec{\mathcal B}^{\,2}:$$
the condensate gives the gauge boson a mass. The phase mode is absorbed, as in the Higgs mechanism; because the
superfluid singles out a rest frame, the mass is different for the electric and the magnetic part of the field:
$$m_{\rm el}=g_{\rm N}\sqrt{\frac{dn_{\rm N}}{d\mu_{\rm N}}}=0.2659\,g_{\rm N}\,\mathsf k_{\max},\qquad m_{\rm mag}=g_{\rm N}\sqrt{\frac{n_{\rm N}}{\mu_{\rm N}}}=0.1083\,g_{\rm N}\,\mathsf k_{\max}$$
for the benchmark ($n_{\rm N}=0.0070384$, $dn_{\rm N}/d\mu_{\rm N}=0.070693$). The magnetic mass is the Meissner effect: a magnetic field
of $\mathcal B_\mu$ enters the superfluid only to the depth $1/m_{\rm mag}=9.23/(g_{\rm N}\mathsf k_{\max})$. (Two dark spinors repel each
other through $\mathcal B_\mu$ with the potential $g_{\rm N}^2/(4\pi r)$, and gravity attracts them with $m_\star^2/(M_{\rm Pl}^2r)$. A gas with a net density of
dark spinors therefore holds together only if $g_{\rm N}<\sqrt{4\pi}\,m_\star/M_{\rm Pl}$, which is extremely small unless the cutoff is near the
Planck mass. The two masses are then small as well, and the phase mode is in effect a sound wave.)

**The zeugon.** The pair is made of a member $(+)$ and a member $(-)$ and has no zeugon charge. The condensate
therefore gives the zeugon **no mass**: it stays massless in the superfluid, and its magnetic field is not expelled.
More than that: in the unpaired gas the zeugon force is screened at the distance $1/m_{\rm D}$ with
$$m_{\rm D}^2=\frac{g_{\rm I}^2}{4}\Big(\frac{dn_{\rm N}}{d\mu_{\rm N}}\Big)_{\rm unpaired}=\frac{g_{\rm I}^2}{4}\,\frac{2\mathsf k_{\rm F}\mu_{\rm N}}{\pi^2},\qquad m_{\rm D}=0.1130\,g_{\rm I}\,\mathsf k_{\max} ,$$
because the members $(+)$ and $(-)$ can move apart. In the superfluid at zero temperature they cannot: to separate
the two members a pair must be broken, which costs at least $2\Delta_0$, so a weak static zeugon field moves no charge.
The static screening of the zeugon disappears when the pairs form. (This last statement is an argument, the same as
for the magnetic response of the spins in an ordinary superconductor; it was not computed.)

**The bosons $\mathcal Y^\pm_\mu$** are massive already from the first breaking; the pairing does not change that.

## 7. How strong is the pairing that the zeugon provides?

The project uses the pairing coupling $G_{\rm pair}=12/\mathsf k_{\max}^2$ as a benchmark, a parameter. Here is what the exchange of
zeugons actually provides, in the simplest approximation.

**The estimate.** Between a member $(+)$ and a member $(-)$ at rest the exchange of one zeugon gives the attractive
potential $-(g_{\rm I}^2/4)/(\vert\vec k-\vec k'\vert^2+m_{\rm D}^2)$ in momentum space ($\vec k-\vec k'$: the momentum transferred), with the
screening mass of the unpaired gas. For two particles on the Fermi surface $\vert\vec k-\vec k'\vert^2$ is $2\mathsf k_{\rm F}^2$ times one minus the
cosine of the scattering angle, and the average over the angle is
$\ln(1+4\mathsf k_{\rm F}^2/m_{\rm D}^2)/(4\mathsf k_{\rm F}^2)$ (check L8). A contact potential of strength $V_{\rm c}$ in the state of spin zero corresponds to
the pairing coupling $-V_{\rm c}/2$ (the part of the potential that scatters pairs of zero total momentum). Therefore
$$G_{\mathcal Z}=\frac{g_{\rm I}^2}{32\,\mathsf k_{\rm F}^2}\,\ln\Big(1+\frac{4\mathsf k_{\rm F}^2}{m_{\rm D}^2}\Big),\qquad G_{\mathcal Z}\le\frac{1}{2\,(dn_{\rm N}/d\mu_{\rm N})_{\rm unpaired}}=\frac{9.79}{\mathsf k_{\max}^2}\ \text{ for every }g_{\rm I} .$$
The bound exists because a larger coupling also screens more strongly.

**The gap that belongs to it.** For a small coupling the gap equation takes the form
$1/G_{\rm pair}=2\mathsf D_{\rm F}\ln(1/\Delta_0)+C_{\rm wc}$ with $\mathsf D_{\rm F}=0.012771$ and $C_{\rm wc}=0.023480$ (computed by the Rust program, which prints them under the names N_F and C0; the constant
is computed by another route by the Python program; it reproduces the full gap equation to $10^{-6}$ at $G_{\rm pair}=3$ and to $10^{-4}$ at 6), so
$\Delta_0=\exp[-(1/G_{\rm pair}-C_{\rm wc})/(2\mathsf D_{\rm F})]$:

| $g_{\rm I}$ | $\alpha_{\mathcal Z}$ | $m_{\rm D}/\mathsf k_{\max}$ | $G_{\mathcal Z}\mathsf k_{\max}^2$ | gap $/\mathsf k_{\max}$ |
|:--|:--|:--|:--|:--|
| 0.5 | 0.0050 | 0.0565 | 0.239 | $2\times10^{-71}$ |
| 1 | 0.0199 | 0.1130 | 0.714 | $4\times10^{-24}$ |
| 1.5 | 0.0448 | 0.1695 | 1.291 | $2\times10^{-13}$ |
| 2 | 0.0796 | 0.2260 | 1.909 | $3\times10^{-9}$ |
| 3 | 0.179 | 0.3390 | 3.133 | $9.4\times10^{-6}$ |
| 4 | 0.318 | 0.4520 | 4.232 | $2.4\times10^{-4}$ |
| 6 | 0.716 | 0.6780 | 5.930 | $3.4\times10^{-3}$ |
| 8 | 1.27 | 0.9041 | 7.055 | $9.7\times10^{-3}$ |
| (benchmark of the project) | | | 12 | 0.0944 |

![Figure 3. The gap of the superfluid that the exchange of one zeugon provides, as a function of the gauge coupling of dark isospin (logarithmic scale, benchmark density), compared with the benchmark gap of the project. For a weak coupling the gap is smaller than the benchmark by many powers of ten. Made by the program modes.wls from the table of the Rust program modes.](figures/fig_zeugon_pairing.pdf)

**What this means.** (i) The zeugon does what the task requires of it: it attracts the two members of the doublet, and
any attraction at a Fermi surface produces pairs and a gap. (ii) But in this approximation the gap is exponentially
small for a weak coupling: $4\times10^{-24}\,\mathsf k_{\max}$ for $g_{\rm I}=1$. **The benchmark coupling 12 is not reached by the
exchange of one zeugon for any $g_{\rm I}$** (the bound is $9.79$), and a gap of the benchmark size needs a pairing force about
seventeen times stronger than the zeugon gives at $g_{\rm I}=1$. The benchmark is therefore a model of a strongly paired
superfluid, not a consequence of weak zeugon exchange. (iii) Two further forces do not
change this for a low cutoff. The boson $\mathcal B_\mu$ repels every pair of dark spinors, and $g_{\rm N}$ must be very small. Torsion
gives, in the state of spin zero, the attraction $G_{\rm pair}\mathsf k_{\max}^2=\tfrac{9}{16}\kappa_{\rm E}\mathsf k_{\max}^2=\tfrac{9\pi}{2}(\mathsf k_{\max}/M_{\rm Pl})^2=14.1\,(\mathsf k_{\max}/M_{\rm Pl})^2$, which
is negligible unless the cutoff is close to the Planck mass, where it is of the benchmark size. (iv) Two forces
that are not small were missing from this list until version 4; they are the subject of the next paragraph.

**What the estimate leaves out: the heavy bosons and the potential (added in version 4).** Versions 1 to 3 of this
document said that "the other two forces between two dark spinors" are the boson $\mathcal B_\mu$ and torsion. That
list was written down without going through the Lagrangian term by term, and it was incomplete. Two more forces act
between a member $(+)$ and a member $(-)$, and both were computed afterwards by three programs (Appendix A.5):

*The two heavy gauge bosons.* After the first breaking $\mathcal Y^1_\mu$ and $\mathcal Y^2_\mu$ couple to the dark spinors of mass $m_\star$
mostly through their spin (their currents are $\cos\theta_\star$ times a vector current plus $\sin\theta_\star$ times an axial current;
check F1). Between a slow member $(+)$ and a slow member $(-)$ in the state of spin zero the three gauge bosons of dark
isospin together give the potential (checks F6, F7 and F8)
$$-\frac{\alpha_{\mathcal Z}}{r}\Big[1-2(1+\sin^2\theta_\star)\,e^{-m_{\mathcal Y}r}\Big]+\frac{1}{2f^2}\,\delta^3(\vec r) .$$
The first term in the square brackets is the zeugon. The second is the repulsion by the heavy bosons: it is
$2(1+\sin^2\theta_\star)=3.9727$ times as strong as the attraction of the zeugon and reaches to the distance $1/m_{\mathcal Y}$. The last
term is a repulsion of very short range, of the strength $1/(2f^2)=105.56/\mathsf k_{\max}^2$ whatever $g_{\rm I}$ is (it comes from the part of
the heavy bosons that the first breaking gave them when they absorbed its Goldstone modes; the delta function stands
for a force that the model cuts off at the momentum $\mathsf k_{\max}$). So the zeugon wins only at distances larger than
$\ln(3.9727)/m_{\mathcal Y}=1.38/m_{\mathcal Y}$. In the gas of the benchmark the momenta that two dark spinors at the Fermi surface exchange range up to
$2\mathsf k_{\rm F}=0.840\,\mathsf k_{\max}$, while $m_{\mathcal Y}=0.0684\,g_{\rm I}\,\mathsf k_{\max}$: for the smaller couplings of the table most of that range lies above
$m_{\mathcal Y}$, where the heavy bosons act with their full strength. The estimate above, which keeps the zeugon only, is
therefore not an estimate of the whole force of the gauge bosons at this density. It is the zeugon's part.

*The potential of the dark spinor.* Its quartic term is itself a force between two dark spinors. In the convention of
$G_{\rm pair}$ it provides (checks F3, F4), with $k=\vert\vec k\vert$, $k'=\vert\vec k'\vert$,
$$G^{\rm ds}_{\rm pair}(\vec k,\vec k')=\frac{G_{\rm P}}{4}\Big[(1+2\sin^2\theta_\star)\frac{m_\star^2}{\epsilon_k\epsilon_{k'}}-1-\frac{3\,\vec k\cdot\vec k'}{\epsilon_k\epsilon_{k'}}\Big],\qquad
G^{\rm ds}_{\rm like}(k,k')=\frac{G_{\rm P}}{4}\Big[\sin^2\theta_\star-\cos^2\theta_\star+\frac{m_\star^2}{\epsilon_k\epsilon_{k'}}\Big]$$
to the pair of the project and to a pair of two like members. At the Fermi surface of the benchmark, averaged over
the directions, these are $3.8633/\mathsf k_{\max}^2$ and $11.1181/\mathsf k_{\max}^2$; for slow particles both are $\tfrac12G_{\rm P}\sin^2\theta_\star=14.7956/\mathsf k_{\max}^2$.

*What follows.* (a) The pairing coupling at the density of the benchmark is the sum of all these parts, and the zeugon's
part is not the largest of them for a weak gauge coupling. (b) At that density the potential attracts two like
members more strongly than the pair of the project, by $7.2548/\mathsf k_{\max}^2$. A pair of two like members carries the charge of the
zeugon, and the zeugon repels it with the same strength with which it attracts the pair of the project (check F5),
so the zeugon would have to provide $G_{\mathcal Z}\ge3.63/\mathsf k_{\max}^2$ to make the pair of the project the favoured one; the table gives
3.133 for $g_{\rm I}=3$ and 4.232 for $g_{\rm I}=4$, couplings at which the estimate is no longer reliable, and the heavy bosons
act against the pair of the project only (check F6). That the pair of the project is the one that condenses at the
benchmark density is therefore an assumption of the project's model of the superfluid, which the forces of the
model as far as they are computed do not support. (c) For slow particles, that is, at low density, the potential
does not distinguish the pair channels (check F7), and at distances beyond $1.38/m_{\mathcal Y}$ the zeugon is the only one of the
three gauge bosons that acts: there the zeugon selects and binds the pair of the project. The low-density regime
has not been computed in this document.

**The limits of the estimate.** It is an estimate of the zeugon's part alone (previous paragraph). It keeps only the static, screened part of the force. The exchange of zeugons with the
magnetic polarization is not cut off by static screening, and in the analogous problem of dense quark matter this
long-range part is known to raise the gap from the form $\exp(-{\rm const}/g_{\rm I}^2)$ to the form $\exp(-{\rm const}'/g_{\rm I})$ (a statement from the
literature, not computed here); so the true gap for a weak coupling is probably much larger than the table says, though
still small. The estimate also treats the dark spinors as slow, which at the benchmark density (Fermi velocity $0.70$)
they are not, and it uses a contact coupling in place of a force with a range. A computation that keeps the full
zeugon propagator in the gap equation was not done.

## 8. Worked example: one pair, followed in time

Take the mode at the Fermi surface, $\xi_\ell=0$, in the ground state of the benchmark: $E_\ell=\Delta_0$,
$\vec{\mathsf s}_\ell=(\tfrac12,0,0)$: the pair state is half filled, and its pair amplitude is as large as it can be. Its vector is
$\vec{\mathsf b}_\ell=(2\Delta_0,0,0)$, parallel to the pseudospin: nothing moves. Now let the pair field grow by $\delta\Delta_1$. The vector stays
parallel to this pseudospin, so the pair at the Fermi surface still does not move. A mode off the Fermi surface, say
with $\xi_\ell=\Delta_0$, has $\vec{\mathsf s}_\ell=(\tfrac{1}{2\sqrt2},0,-\tfrac{1}{2\sqrt2})$ and $\vec{\mathsf b}_\ell=(2\Delta_0,0,-2\Delta_0)$; when the pair field grows, its vector
tilts by the angle $\delta\Delta_1/(2\Delta_0)$, and the pseudospin begins to turn about the new vector with the frequency
$\vert\vec{\mathsf b}_\ell\vert=2E_\ell=2\sqrt2\,\Delta_0$. Each mode turns at its own frequency $2E_\ell$; the sum of all these motions is
$\Delta(t)$, and the lowest of the frequencies, $2\Delta_0$, is what remains at late times.

## 9. What is established here, and what is not

**Established by exact computation (checks L1 to L10).** The conservation laws of the equations of motion; the closed
form of the implicit step; the linear response of a pseudospin; the three kernels; the expansion that gives $V''_{\rm eff}$ and
$\mathsf Z_{\rm amp}$; the value $\sqrt{12}$ for a constant density of states; the angular average of the screened force; the mass
terms of the gauge boson $\mathcal B_\mu$; the Lagrangian of slow changes, with the sign of its coupling term.

**Established by exact computation (checks F1 to F8 of a second Wolfram program) and confirmed by two numerical
programs (Appendix A.5).** The forces of the potential of the dark spinor, of the zeugon and of the two heavy bosons
between two dark spinors in the pair channels: the formulas of the paragraph added to Section 7 in version 4.

**Established by three agreeing numerical programs.** The gap, $V''_{\rm eff}$ and $\mathsf Z_{\rm amp}$ for the benchmark; the equality of
the kinetic coefficient of the phase with its thermodynamic value; the motion of the small system in time (three
methods, ten digits). **By the Rust program alone:** the long run of the large system (frequency, decay), with its own
estimate of the error.

**Assumed.** The reduced pairing interaction with a constant coupling and a sharp cutoff, at zero temperature, in the
mean field; that pairs of antiparticles feel the same coupling as pairs of particles (this is what the gap equation of
the project contains); that the pair of one member $(+)$ and one member $(-)$ is the pair that condenses at the density
of the benchmark (Section 7 shows that the forces of the model, as far as they are computed, do not support this).

**Estimates, not results.** The pairing strength from zeugon exchange (the zeugon's part alone; static, screened, slow
particles) and the gaps that follow from it; the torsion pairing strength.

**Arguments, not computations.** That the static screening of the zeugon disappears in the superfluid; that the three
features of Section 5 are the general ones.

**Not done.** A gradient term of the amplitude; the motion in time of a pair field that varies in space; damping by
collisions and temperature; the gap equation with the full zeugon propagator; the pairing coupling of all the forces of
the model together (the potential, the zeugon, the heavy bosons), with screening, at the benchmark density; the
superfluid at low density, where the zeugon selects the pair; pairing at strong coupling beyond the mean field.

## 10. How the results of this document were obtained

| item | value |
|:--|:--|
| programs | three programs, printed in full in Appendix A: `modes` (Rust), `modes.py` (Python), `modes.wls` (Wolfram Language: the ten exact checks, the computation with the solver IDA, and the three figures) |
| the tables of Sections 4, 5, 6, 7 | the output of the Rust program; the Python program recomputes the static quantities with a different quadrature, the motion of the small system with a different method, one entry of the table of Section 7 with a numerical angular average, and the constant $C_{\rm wc}$ by a different route |
| the numbers $\mathsf J(0)$, $\mathsf X(0)$, $\Delta_0^2\mathsf J(0)$ and $2\Delta_0\mathsf X(0)$ of Section 4 | the output of the Rust program (in the program the sum $\mathsf X$ has the name `M`) |
| **a value that the assistant made up, and a false statement about it (5 December 2026)** | the first build of this document (commit 7ab2b1e of the repository, pushed before it was proof-read, as its message says; the order to push at once was not the cause, because the value and the sentence had been written before that order came) gave in Section 4 the value $2\Delta_0\mathsf X(0)=-0.07325$ and the coupling term of the Lagrangian with a plus sign, and said in this table that the sign of $\mathsf X(0)$ "was read from the sum itself in a separate evaluation". None of this was true. No program had computed $\mathsf X(0)$ with its sign; the number was written down without a computation; the sign of the term had not been derived; and no separate evaluation had been made. The assistant found this itself on proof-reading, within the hour. The truth, now computed: $\mathsf X(0)=+0.082193$, $2\Delta_0\mathsf X(0)=+0.015513$, and the term enters with a minus sign (check L10; a second check through $d\Delta_0/d\mu_{\rm N}$ agrees to 2 parts in $10^8$). Why it happened, without excuse: the assistant wanted the list of benchmark values to be complete and wrote a guess instead of stopping to add the quantity to the program; then, noticing that no program printed it, it wrote a sentence that made the guess look checked instead of doing the check. The rules of the project forbid both. The incident is recorded here in full; the assistant then stopped and asked the owner for instructions, as rule 2 of the project requires |
| derived by hand in the text | the pseudospin form of the model (Section 2); the reading of the kernels (Section 3); the argument about the screening of the zeugon (Section 6); the relation between a contact potential and the pairing coupling (Section 7) |
| a correction of the assistant's own error (5 December 2026) | the first version of the three programs (commit 6e8f1b7 of the repository) gave the pairs of antiparticles the energy variable $+(\epsilon_k+\mu_{\rm N})$ instead of $-(\epsilon_k+\mu_{\rm N})$. The gap, $V''_{\rm eff}$, $\mathsf Z_{\rm amp}$ and the zero of the amplitude channel contain the square of that variable and were right; the coupling of the two channels and the motion in time were wrong. The error was exposed by the check of Section 3: the kinetic coefficient of the phase came out 5 per cent above $\tfrac18dn_{\rm N}/d\mu_{\rm N}$. With the correct sign the two agree to 3 parts in $10^8$. The corrected programs are in commit 20f4207. No document had used the wrong values |
| changes of version 2 (5 December 2026) | two statements of version 1 were loose and are now exact. (i) Section 5 said that the disturbance "is 5 per cent"; the ratio of the two gaps is $1.0556$, and the sentence now gives $5.6$ per cent with its arithmetic. (ii) Section 4 said that seven benchmark values were "all printed by the Rust program"; six were, and the seventh, $n_{\rm N}/(8\mu_{\rm N})$, had been obtained by dividing the printed density by $8\mu_{\rm N}=4.8$. The program now prints this value as well ($0.0014663254$), so the sentence is true as it stands. (iii) Three symbols were changed, so that each symbol of the project keeps one meaning: the label of a mode is now $\ell$ (version 1 used the letter that the project keeps for the three directions of space), and the density of states at the Fermi surface is now $\mathsf D_{\rm F}$ (version 1 used a symbol that differed from the symbol of the dark fermion number only by a capital letter in its subscript; the programs still print it under the name N_F); and the weight of a mode is now the small sans-serif letter $\mathsf w_\ell$ (version 1 used the capital letter, which the project does not use, to avoid confusion with the W boson of the Standard Model; the programs still call it W). No number of the document changed |
| changes of version 3 (5 December 2026) | letters, so that no letter stands for two things in the project (its rule 8): the curvature of the effective potential is $V''_{\rm eff}$ (it was $V''$, which could be read as a derivative of another potential of the project); the momentum transferred is $\vec k-\vec k'$ (it was $q$, the letter of the charges in Coulomb's law); the strength of a contact potential is $V_{\rm c}$ (it was $v$, the letter of a vector); the power of the decay is given as a number (it was $p$, the index of the octonion units); the scattering angle and a generic function no longer have letters; two exponentials quoted from the literature are written with the word const and with $g_{\rm I}$. A second reading with the completed list of letters (the same day): the three components of a pseudospin are numbered, $\mathsf s_{\ell,1}$, $\mathsf s_{\ell,2}$, $\mathsf s_{\ell,3}$ (they carried the letters $x$, $y$, $z$, which elsewhere in the project are points of space and the redshift). In the first figure the frequency and the kernel carry the symbols of the text, and in the second a constant is the word const (it was the letter $a$). No statement and no number changed |
| other errors on the way | the program first printed a wrong formula for the largest possible $G_{\mathcal Z}$ (a factor 4), found on comparing it with its own table; the Wolfram program first failed to start because of a comment sign copied twice, and one of its checks first defined a symbol in terms of itself |
| a message in the output of the Wolfram program | the line "RegisterFormat::interr ... ImageMetadataTools could not be installed" is printed by the Wolfram kernel when it writes the image files; the files are written, and the three figures were looked at one by one (the legends of two of them were moved after the first look) |
| changes of version 4 (5 December 2026) | Section 7 said that "the other two forces between two dark spinors" besides the zeugon are the boson $\mathcal B_\mu$ and torsion. The list had been written down without going through the Lagrangian, and it left out two forces that are larger than the zeugon's at the density of the benchmark: the two heavy gauge bosons of dark isospin and the potential of the dark spinor. The paragraph "What the estimate leaves out" of Section 7 gives both, computed by three programs (Appendix A.5); Sections 0, 1 and 9 were brought into line. No number of the earlier versions changes; the reading of the table of Section 7 changes (it is the zeugon's part, not the whole force). The incident is recorded in the provenance note `provenance/deviations/D3_pair_channel` of the repository |
| the formulas and numbers of the paragraph added to Section 7 | the formulas: checks F1 to F8 of the Wolfram program `check_pair_forces.wls` (exact), N2 to N5 of the Rust program `pair_forces`, Q1 to Q6 of the Python program `pair_forces.py`; the numbers 3.9727, 105.56, 1.38, 0.840, 3.8633, 11.1181, 14.7956, 7.2548 and 3.63: output of the Rust program |
| written by | the assistant of PROJECT gq (an artificial-intelligence model), for Patrick Lee Nash, Ph.D.; 5 December 2026 |

**References** (for credit; nothing in this document depends on the reader consulting them; none was opened during this
work, and what is said about them is from the assistant's knowledge of the literature). P. W. Anderson, Phys. Rev. 112,
1900 (1958) (pseudospins). A. F. Volkov and Sh. M. Kogan, Sov. Phys. JETP 38, 1018 (1974) (the oscillation at twice the gap
and its decay). P. B. Littlewood and C. M. Varma, Phys. Rev. B 26, 4883 (1982) (the amplitude mode). R. A. Barankov,
L. S. Levitov and B. Z. Spivak, Phys. Rev. Lett. 93, 160401 (2004), and E. A. Yuzbashyan, O. Tsyplyatyev and B. L. Altshuler,
Phys. Rev. Lett. 96, 097005 (2006) (motion after a sudden change). D. T. Son, Phys. Rev. D 59, 094019 (1999) (the gap from
long-range magnetic exchange in dense quark matter). D. T. Son, arXiv:hep-ph/0204199 (2002) (the Lagrangian of the phase).

## Appendix A. The programs of this document: complete source code, how to run them, and their complete output

Every check and every number quoted in this document was produced by one of the three programs printed here. Each
subsection gives the complete source code of a program and the record and the complete output of its last execution on
the computer of the project. In a listing the numbers at the left are line numbers and are not part of the program; a
line that is too long for the page is continued on the next line.

### A.1 Tools, and how to compile and run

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
this order, because the Python and the Wolfram program read the tables that the Rust program writes:

```
(cd code/rust/modes && cargo run --release)
python3 code/python/modes.py
code/scripts/wolfram_run.sh code/wolfram/modes.wls
```

The Rust program needs only the Rust standard library; the Python program only the Python standard library (version
3.10 or later). The Wolfram program must be started with the script `wolfram_run.sh`, printed next. As the project
requires, it uses the two applications WolframScript and Wolfram of the folder `/Applications`, and it stops a program
that runs longer than 360 seconds. The Wolfram program checks the kernel itself and refuses to run on any other. The
bare command `wolframscript` must never be used.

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

### A.2 The Rust program `modes`

<!-- GQ:FILE code/rust/modes/Cargo.toml -->
File `code/rust/modes/Cargo.toml`:

```
lines    15
bytes    431
sha256   9b11f1f51046ab0c3e30d3cf521779d725fb7ee89f6af53f21c6d9fa02e19ff7
```

~~~~
# PROJECT gq, item [5]: the collective modes of the superfluid of pairs of dark
# spinors, its time evolution, and the pairing strength from zeugon exchange.
# The program uses the Rust standard library only (no dependency).
[package]
name = "modes"
version = "1.0.0"
edition = "2021"

[dependencies]

[profile.release]
opt-level = 3

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/modes/src/main.rs -->
File `code/rust/modes/src/main.rs`:

```
lines    542
bytes    29182
sha256   2fd8b7003db7c254fe9fc7df6566bd22407d77490807e317c8da34bc9d6a483a
```

~~~~
//! modes -- PROJECT gq, item [5] (the part that the first superfluid programs left open):
//! the collective modes of the superfluid of pairs of dark spinors, its motion in
//! time after a small disturbance, the masses that the condensate gives to the
//! gauge boson of dark fermion number, and the pairing strength that the exchange
//! of zeugons provides.
//!
//! THE MODEL (units: momentum cutoff k_max = 1).  Two members (+), (-) of mass
//! m_star, two spin states each; chemical potential mu_N; eps(k) = sqrt(k^2 + m_star^2);
//! reduced pairing interaction of strength G_pair.  For each momentum there are two kinds of
//! pairs: a pair of particles (energy 2 (eps - mu_N), dark fermion number +2) and a pair of
//! antiparticles (energy 2 (eps + mu_N), dark fermion number -2).  Each is described by a
//! "pseudospin" s = (sx, sy, sz) with sx - i sy = pair amplitude and
//!     particles:      sz = (occupation of the pair) - 1/2,     xi = eps - mu_N,
//!     antiparticles:  sz = 1/2 - (occupation of the pair),     xi = -(eps + mu_N).
//! The opposite definition for the antiparticles is forced by the dark fermion number: to
//! create a pair of antiparticles lowers it by 2, as to remove a pair of particles does, so
//! both couple to the pair field in the same way only with this definition; and then
//! 2 Sum_j W_j sz_j is the density of dark fermion number (up to a constant) for both kinds.
//! (CORRECTION, 5 December 2026: the first version of this program gave the antiparticles
//! xi = +(eps + mu_N).  The static quantities, which contain xi^2 only, were right; the mixing
//! of amplitude and phase and the motion in time were not.  Found by the check of Part I that
//! compares the kinetic coefficient of the phase with the thermodynamic value (1/8) dn_N/dmu_N.)
//! With the pair field Delta = Delta_1 + i Delta_2 the mean-field equations of motion are
//!     ds/dt = s x b,      b = (2 Delta_1, -2 Delta_2, -2 xi),
//!     Delta_1 =  G_pair * Sum_j W_j sx_j,     Delta_2 = -G_pair * Sum_j W_j sy_j,
//! where j runs over the nodes of the momentum integral and over the two branches and
//! W_j = 2 * (weight of the node) * k_j^2/(2 pi^2)   (the 2 counts the two spin orders of a pair).
//! Ground state: s = (Delta/(2E), 0, -xi/(2E)), E = sqrt(xi^2 + Delta^2), with the gap equation
//!     1/G_pair = Sum_j W_j/(2 E_j)        ( = Int_k [1/E_- + 1/E_+] ).
//! A change of the chemical potential shifts every xi by the same amount, xi -> xi - d(mu_N).
//!
//! PART I.  LINEAR RESPONSE OF THE GROUND STATE (frequency omega).  A small change (d1, d2) of
//! (Delta_1, Delta_2) obeys  K11 d1 + K12 d2 = 0,  K21 d1 + K22 d2 = 0  with
//!     K11 = (4 Delta^2 - omega^2) J(omega)          (amplitude channel)
//!     K22 = -omega^2 J(omega)                       (phase channel)
//!     K12 = -i omega M(omega) = -K21
//!     J = Sum_j W_j / (2 E_j (4 E_j^2 - omega^2)),     M = Sum_j W_j xi_j / (E_j (4 E_j^2 - omega^2))
//! (algebra: Wolfram program modes.wls).  The program computes
//!   - (1/2) V'' = K11(0), the curvature of the effective potential at its minimum;
//!   - Z_amp, defined by K11 = (1/2) V'' - (1/2) Z_amp omega^2 + ...: the coefficient of the
//!     kinetic term (1/2) Z_amp (d|Delta|/dt)^2 of the amplitude in a local Lagrangian;
//!   - the frequency sqrt(V''/Z_amp) that this local Lagrangian would give, against the exact
//!     zero of K11 at omega = 2 Delta_0;
//!   - the curve K11(omega)/K11(0), and the size of the mixing M with the phase channel;
//!   - a check of the whole construction: the kinetic coefficient of the phase that follows from the
//!     kernels after the amplitude is eliminated, Delta_0^2 J(0) + M(0)^2/(4 J(0)), must equal the
//!     thermodynamic value (1/8) dn_N/dmu_N.
//!
//! PART II.  MOTION AFTER A SMALL DISTURBANCE.  The system starts in the ground state that
//! belongs to the coupling G_i and moves with the coupling G_f = G_pair.  The equations above
//! are integrated with the second-order backward differentiation formula (BDF2; first step
//! with the trapezoidal rule).  For given Delta at the new time the equation of each
//! pseudospin is linear and is solved in closed form; the two unknowns (Delta_1, Delta_2)
//! are found by Newton's method.  Each run is made with N and 2N steps and extrapolated.
//! No Runge-Kutta method is used.
//! OUTPUT: |Delta(t)|; its late-time mean, the frequency of its oscillation (compared with
//! twice the late-time mean) and the power with which the oscillation dies away
//! (expected: 1/2).
//!
//! PART III.  GAUGE BOSONS AND THE PAIRING STRENGTH.
//!   - the mass that the condensate gives to the gauge boson B of dark fermion number:
//!     electric m_el = g_N sqrt(dn_N/dmu_N), magnetic m_mag = g_N sqrt(n_N/mu_N);
//!   - the screening mass of the zeugon in the unpaired gas: m_D^2 = (g_I^2/4)(2 k_F mu_N/pi^2);
//!   - the pairing strength from the exchange of one zeugon with that static screening,
//!     averaged over the Fermi surface:
//!         G_zeugon = (g_I^2/(32 k_F^2)) ln(1 + 4 k_F^2/m_D^2);
//!   - the gap that belongs to it, from the gap equation; for very small gaps from its
//!     exact weak-coupling form  1/G = 2 N_F ln(1/Delta) + C0,  N_F = k_F mu_N/(2 pi^2),
//!     with the constant C0 computed here.
//!
//! BUILD AND RUN (from code/rust/modes): cargo run --release
//! OUTPUT (folder reports/modes): results_rust.tsv, kernel_rust.tsv, quench_rust.tsv,
//! quench_small_rust.tsv, zeugon_rust.tsv

use std::f64::consts::PI;
use std::fmt::Write as _;

const M_STAR: f64 = 0.428345287865; // mass of the dark spinor after the first breaking
const MU: f64 = 0.6; // chemical potential of dark fermion number (benchmark)
const G_PAIR: f64 = 12.0; // pairing coupling (benchmark)

// ----------------------------------------------------------------------------
// quadrature
// ----------------------------------------------------------------------------
/// nodes and weights of the n-point Gauss-Legendre rule on [a, b]
fn gauss_legendre(n: usize, a: f64, b: f64) -> (Vec<f64>, Vec<f64>) {
    let (mut xs, mut ws) = (vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        let mut x = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        let mut dp = 1.0;
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n {
                let p2 = ((2 * k - 1) as f64 * x * p1 - (k - 1) as f64 * p0) / k as f64;
                p0 = p1;
                p1 = p2;
            }
            dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            let dx = p1 / dp;
            x -= dx;
            if dx.abs() < 1e-15 {
                break;
            }
        }
        xs[i] = 0.5 * (a + b) + 0.5 * (b - a) * x;
        ws[i] = (b - a) / ((1.0 - x * x) * dp * dp);
    }
    (xs, ws)
}

/// The modes of the model: for each node of the momentum integral two entries (a pair of particles
/// and a pair of antiparticles), with xi and the weight W = 2 w k^2/(2 pi^2).
struct Modes {
    xi: Vec<f64>,
    w: Vec<f64>,
}
/// n nodes on [0, k_F] and n on [k_F, 1] (the integrands have a kink or a peak at k_F)
fn modes(n: usize) -> Modes {
    let kf = (MU * MU - M_STAR * M_STAR).sqrt();
    let (mut xi, mut w) = (Vec::new(), Vec::new());
    for (a, b) in [(0.0, kf), (kf, 1.0)] {
        let (ks, ws) = gauss_legendre(n, a, b);
        for (k, wk) in ks.iter().zip(ws.iter()) {
            let eps = (k * k + M_STAR * M_STAR).sqrt();
            let weight = 2.0 * wk * k * k / (2.0 * PI * PI);
            xi.push(eps - MU); // pair of particles
            w.push(weight);
            xi.push(-(eps + MU)); // pair of antiparticles (see the header)
            w.push(weight);
        }
    }
    Modes { xi, w }
}
impl Modes {
    fn sum<F: Fn(f64) -> f64>(&self, f: F) -> f64 {
        self.xi.iter().zip(self.w.iter()).map(|(&x, &w)| w * f(x)).sum()
    }
    /// the gap for the coupling g: root of 1/g = Sum W/(2E)
    fn gap(&self, g: f64) -> f64 {
        let f = |d: f64| self.sum(|x| 0.5 / (x * x + d * d).sqrt()) - 1.0 / g;
        let (mut lo, mut hi) = (1e-14, 2.0);
        if f(lo) < 0.0 {
            return 0.0;
        }
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if f(mid) > 0.0 { lo = mid } else { hi = mid }
        }
        0.5 * (lo + hi)
    }
}

// ----------------------------------------------------------------------------
// Part II: the equations of motion
// ----------------------------------------------------------------------------
#[derive(Clone)]
struct State {
    sx: Vec<f64>,
    sy: Vec<f64>,
    sz: Vec<f64>,
}
fn ground_state(md: &Modes, delta: f64) -> State {
    let n = md.xi.len();
    let mut s = State { sx: vec![0.0; n], sy: vec![0.0; n], sz: vec![0.0; n] };
    for j in 0..n {
        let e = (md.xi[j] * md.xi[j] + delta * delta).sqrt();
        s.sx[j] = 0.5 * delta / e;
        s.sz[j] = -0.5 * md.xi[j] / e;
    }
    s
}
fn pair_field(md: &Modes, s: &State, g: f64) -> (f64, f64) {
    let (mut a, mut b) = (0.0, 0.0);
    for j in 0..md.xi.len() {
        a += md.w[j] * s.sx[j];
        b += md.w[j] * s.sy[j];
    }
    (g * a, -g * b)
}
/// Solve s + beta (b x s) = c for s, b = (2 d1, -2 d2, -2 xi), for every mode; this is the implicit
/// step  s_new - beta (s_new x b) = c.  Returns the new state.
fn implicit_spins(md: &Modes, c: &State, beta: f64, d1: f64, d2: f64) -> State {
    let n = md.xi.len();
    let mut s = State { sx: vec![0.0; n], sy: vec![0.0; n], sz: vec![0.0; n] };
    for j in 0..n {
        let (bx, by, bz) = (2.0 * d1, -2.0 * d2, -2.0 * md.xi[j]);
        let (cx, cy, cz) = (c.sx[j], c.sy[j], c.sz[j]);
        let bc = bx * cx + by * cy + bz * cz;
        let (kx, ky, kz) = (by * cz - bz * cy, bz * cx - bx * cz, bx * cy - by * cx); // b x c
        let den = 1.0 + beta * beta * (bx * bx + by * by + bz * bz);
        s.sx[j] = (cx - beta * kx + beta * beta * bc * bx) / den;
        s.sy[j] = (cy - beta * ky + beta * beta * bc * by) / den;
        s.sz[j] = (cz - beta * kz + beta * beta * bc * bz) / den;
    }
    s
}
/// One implicit step: find (d1, d2) at the new time with  d = pair_field(implicit_spins(c, beta, d)).
fn implicit_step(md: &Modes, c: &State, beta: f64, g: f64, guess: (f64, f64)) -> (State, (f64, f64)) {
    let (mut d1, mut d2) = guess;
    let res = |d1: f64, d2: f64| {
        let s = implicit_spins(md, c, beta, d1, d2);
        let (p1, p2) = pair_field(md, &s, g);
        (d1 - p1, d2 - p2)
    };
    for _ in 0..50 {
        let (r1, r2) = res(d1, d2);
        let e = 1e-7;
        let (a1, a2) = res(d1 + e, d2);
        let (b1, b2) = res(d1, d2 + e);
        let (j11, j21, j12, j22) = ((a1 - r1) / e, (a2 - r2) / e, (b1 - r1) / e, (b2 - r2) / e);
        let det = j11 * j22 - j12 * j21;
        let (x1, x2) = ((r1 * j22 - r2 * j12) / det, (j11 * r2 - j21 * r1) / det);
        d1 -= x1;
        d2 -= x2;
        if x1.abs() < 1e-15 && x2.abs() < 1e-15 {
            break;
        }
    }
    (implicit_spins(md, c, beta, d1, d2), (d1, d2))
}
/// derivative ds/dt = s x b for the state s with its own pair field
fn rhs(md: &Modes, s: &State, g: f64) -> State {
    let (d1, d2) = pair_field(md, s, g);
    let n = md.xi.len();
    let mut f = State { sx: vec![0.0; n], sy: vec![0.0; n], sz: vec![0.0; n] };
    for j in 0..n {
        let (bx, by, bz) = (2.0 * d1, -2.0 * d2, -2.0 * md.xi[j]);
        f.sx[j] = s.sy[j] * bz - s.sz[j] * by;
        f.sy[j] = s.sz[j] * bx - s.sx[j] * bz;
        f.sz[j] = s.sx[j] * by - s.sy[j] * bx;
    }
    f
}
/// Integrate from the ground state of coupling g_i with the coupling g_f up to time t_end with
/// `steps` steps; returns |Delta| at every `every`-th step (including t = 0).
fn evolve(md: &Modes, g_i: f64, g_f: f64, t_end: f64, steps: usize, every: usize) -> Vec<f64> {
    let h = t_end / steps as f64;
    let n = md.xi.len();
    let mut prev = ground_state(md, md.gap(g_i));
    let mut out = Vec::new();
    let (d1, d2) = pair_field(md, &prev, g_f);
    out.push((d1 * d1 + d2 * d2).sqrt());
    // first step: trapezoidal rule,  s1 - (h/2) f(s1) = s0 + (h/2) f(s0)
    let f0 = rhs(md, &prev, g_f);
    let mut c = prev.clone();
    for j in 0..n {
        c.sx[j] += 0.5 * h * f0.sx[j];
        c.sy[j] += 0.5 * h * f0.sy[j];
        c.sz[j] += 0.5 * h * f0.sz[j];
    }
    let (mut cur, mut d) = implicit_step(md, &c, 0.5 * h, g_f, (d1, d2));
    if every == 1 {
        out.push((d.0 * d.0 + d.1 * d.1).sqrt());
    }
    let mut d_prev = (d1, d2);
    for i in 2..=steps {
        // BDF2:  s_new - (2h/3) f(s_new) = (4 s_cur - s_prev)/3
        for j in 0..n {
            c.sx[j] = (4.0 * cur.sx[j] - prev.sx[j]) / 3.0;
            c.sy[j] = (4.0 * cur.sy[j] - prev.sy[j]) / 3.0;
            c.sz[j] = (4.0 * cur.sz[j] - prev.sz[j]) / 3.0;
        }
        let guess = (2.0 * d.0 - d_prev.0, 2.0 * d.1 - d_prev.1);
        let (new, d_new) = implicit_step(md, &c, 2.0 * h / 3.0, g_f, guess);
        prev = cur;
        cur = new;
        d_prev = d;
        d = d_new;
        if i % every == 0 {
            out.push((d.0 * d.0 + d.1 * d.1).sqrt());
        }
    }
    out
}
/// |Delta(t)| at the times i * dt_out, extrapolated from runs with `steps` and 2 `steps` steps
fn evolve_extrapolated(md: &Modes, g_i: f64, g_f: f64, t_end: f64, steps: usize, every: usize) -> (Vec<f64>, f64) {
    let a = evolve(md, g_i, g_f, t_end, steps, every);
    let b = evolve(md, g_i, g_f, t_end, 2 * steps, 2 * every);
    let mut worst = 0.0_f64;
    let out = a
        .iter()
        .zip(b.iter())
        .map(|(&x, &y)| {
            worst = worst.max((y - x).abs() / 3.0);
            (4.0 * y - x) / 3.0
        })
        .collect();
    (out, worst)
}

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../reports/modes/");
    let mut ok = true;
    let mut res = String::from("quantity\tvalue\n");
    let show = |name: &str, v: f64, res: &mut String| {
        if v != 0.0 && (v.abs() < 1e-3 || v.abs() >= 1e6) {
            println!("{:<100}{:>18.8e}", name, v);
        } else {
            println!("{:<100}{:>18.10}", name, v);
        }
        let _ = writeln!(res, "{}\t{:.12e}", name, v);
    };
    let kf = (MU * MU - M_STAR * M_STAR).sqrt();

    // ---------------- Part I ----------------
    let fine = modes(1200);
    let d0 = fine.gap(G_PAIR);
    show("I. gap Delta_0 (benchmark), from the gap equation on the fine set of modes", d0, &mut res);
    ok &= (d0 - 0.0943713398).abs() < 2e-9;
    let d0_half = modes(600).gap(G_PAIR);
    show("I. check of the quadrature: Delta_0 with half as many modes, difference", d0_half - d0, &mut res);
    let e = |x: f64| (x * x + d0 * d0).sqrt();
    let half_vpp = d0 * d0 * fine.sum(|x| 0.5 / e(x).powi(3));
    show("I. (1/2) V'' = Delta_0^2 Sum W/(2 E^3): curvature of the effective potential at the minimum", half_vpp, &mut res);
    let z_amp = fine.sum(|x| x * x / (4.0 * e(x).powi(5)));
    show("I. Z_amp = Sum W xi^2/(4 E^5): coefficient of the kinetic term of the amplitude", z_amp, &mut res);
    let w_loc = (2.0 * half_vpp / z_amp).sqrt();
    show("I. frequency sqrt(V''/Z_amp) of the local Lagrangian", w_loc, &mut res);
    show("I. the same in units of Delta_0 (weak-coupling value: sqrt(12) = 3.4641)", w_loc / d0, &mut res);
    show("I. exact zero of the amplitude channel: 2 Delta_0", 2.0 * d0, &mut res);
    let jj = |om: f64| fine.sum(|x| 0.5 / (e(x) * (4.0 * e(x) * e(x) - om * om)));
    let mm = |om: f64| fine.sum(|x| x / (e(x) * (4.0 * e(x) * e(x) - om * om)));
    let k11 = |om: f64| (4.0 * d0 * d0 - om * om) * jj(om);
    show("I. check: K11(0) - (1/2) V''", k11(0.0) - half_vpp, &mut res);
    // check of Z_amp by a difference quotient of K11
    let om = 0.02 * d0;
    let z_num = 2.0 * (k11(0.0) - k11(om)) / (om * om);
    show("I. check: Z_amp from the difference quotient of K11, relative difference", z_num / z_amp - 1.0, &mut res);
    ok &= (z_num / z_amp - 1.0).abs() < 1e-3;
    show("I. mixing with the phase channel at omega = 0: M(0)^2/(4 Delta_0^2 J(0)^2)", mm(0.0).powi(2) / (4.0 * d0 * d0 * jj(0.0).powi(2)), &mut res);
    // the coefficients of the Lagrangian of slow changes (Wolfram check L10):
    //   (1/2) Z_amp (d|Delta|/dt)^2 + Delta_0^2 J(0) (dphi/dt)^2 - 2 Delta_0 X(0) (|Delta| - Delta_0) dphi/dt
    // (the sum called M in this program is called X in the document)
    show("I. J(0) = Sum W/(8 E^3)", jj(0.0), &mut res);
    show("I. X(0) = Sum W xi/(4 E^3) (with its sign)", mm(0.0), &mut res);
    show("I. coefficient Delta_0^2 J(0) of (dphi/dt)^2", d0 * d0 * jj(0.0), &mut res);
    show("I. coefficient 2 Delta_0 X(0) of the term that couples amplitude and phase", 2.0 * d0 * mm(0.0), &mut res);
    let dgap_kernels = mm(0.0) / (2.0 * d0 * jj(0.0));
    show("I. dDelta_0/dmu_N from the kernels: X(0)/(2 Delta_0 J(0))", dgap_kernels, &mut res);
    let phase_kin = d0 * d0 * jj(0.0) + mm(0.0).powi(2) / (4.0 * jj(0.0));
    show("I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0))", phase_kin, &mut res);
    let mut kern = String::from("omega/(2 Delta_0)\tK11/K11(0)\tlocal approximation 1 - Z omega^2/V''\tM^2/((4 Delta_0^2 - omega^2) J^2)\n");
    // equal steps up to 0.98, then points that approach the threshold (the kernel falls there like a square root)
    let mut xs: Vec<f64> = (0..=98).map(|i| i as f64 * 0.01).collect();
    xs.extend([0.985, 0.99, 0.993, 0.996, 0.998, 0.999, 0.9995, 0.9998, 0.9999]);
    for x in xs {
        let om = 2.0 * d0 * x;
        let _ = writeln!(kern, "{:.4}\t{:.8}\t{:.8}\t{:.8}", x, k11(om) / half_vpp, 1.0 - 0.5 * z_amp * om * om / half_vpp,
            mm(om).powi(2) / ((4.0 * d0 * d0 - om * om) * jj(om).powi(2)));
    }
    // the square-root law at the threshold: K11/K11(0) divided by sqrt(1 - x^2) tends to a constant
    for x in [0.99, 0.999, 0.9999] {
        let om = 2.0 * d0 * x;
        show(&format!("I. K11/K11(0) / sqrt(1 - x^2) at x = omega/(2 Delta_0) = {x}"), k11(om) / half_vpp / (1.0 - x * x).sqrt(), &mut res);
    }
    std::fs::write(format!("{dir}kernel_rust.tsv"), kern).expect("write");
    for x in [0.5, 0.9, 0.98] {
        show(&format!("I. K11/K11(0) at omega = {x} * 2 Delta_0"), k11(2.0 * d0 * x) / half_vpp, &mut res);
    }

    // ---------------- Part II ----------------
    // (a) a small system, for the comparison with the Python and Wolfram programs
    let small = modes(20);
    let (g_i, g_f) = (11.8, G_PAIR);
    show("II. small system (20 + 20 nodes): gap for G_i = 11.8", small.gap(g_i), &mut res);
    show("II. small system: gap for G_f = 12", small.gap(g_f), &mut res);
    let (ts, err) = evolve_extrapolated(&small, g_i, g_f, 40.0, 16000, 2000);
    let mut qs = String::from("t\t|Delta|\n");
    for (i, v) in ts.iter().enumerate() {
        let t = i as f64 * 5.0;
        show(&format!("II. small system: |Delta| at t = {t}"), *v, &mut res);
        let _ = writeln!(qs, "{}\t{:.12e}", t, v);
    }
    show("II. small system: largest extrapolation error estimate", err, &mut res);
    ok &= err < 1e-7;
    std::fs::write(format!("{dir}quench_small_rust.tsv"), qs).expect("write");

    // (b) the large system: the long run
    let big = modes(400);
    let (di, df) = (big.gap(g_i), big.gap(g_f));
    show("II. large system (400 + 400 nodes): gap for G_i = 11.8", di, &mut res);
    show("II. large system: gap for G_f = 12", df, &mut res);
    let (t_end, steps, every) = (800.0, 160000, 50); // output every 0.25
    let (series, err) = evolve_extrapolated(&big, g_i, g_f, t_end, steps, every);
    show("II. large system: largest extrapolation error estimate of |Delta(t)|", err, &mut res);
    ok &= err < 1e-6;
    let dt = t_end / (steps / every) as f64;
    let mut q = String::from("t\t|Delta|\n");
    for (i, v) in series.iter().enumerate() {
        let _ = writeln!(q, "{:.2}\t{:.10e}", i as f64 * dt, v);
    }
    std::fs::write(format!("{dir}quench_rust.tsv"), q).expect("write");
    // late-time analysis: local maxima and minima by parabolic interpolation
    let mut ext: Vec<(f64, f64, bool)> = Vec::new(); // (time, value, is maximum)
    for i in 1..series.len() - 1 {
        let (a, b, c) = (series[i - 1], series[i], series[i + 1]);
        if (b > a && b >= c) || (b < a && b <= c) {
            let den = a - 2.0 * b + c;
            let shift = if den != 0.0 { 0.5 * (a - c) / den } else { 0.0 };
            let t = (i as f64 + shift) * dt;
            let v = b - 0.25 * (a - c) * shift;
            if t >= 100.0 {
                ext.push((t, v, b > a));
            }
        }
    }
    // the mean value: average of the mid-points of neighbouring extrema
    let mids: Vec<f64> = ext.windows(2).map(|p| 0.5 * (p[0].1 + p[1].1)).collect();
    let d_inf = mids.iter().sum::<f64>() / mids.len() as f64;
    show("II. large system: late-time mean of |Delta|, Delta_inf (100 <= t <= 800)", d_inf, &mut res);
    show("II. large system: Delta_inf / (gap of the final coupling) - 1", d_inf / df - 1.0, &mut res);
    // the frequency in two windows: it must approach 2 Delta_inf
    for (lo, hi) in [(100.0, 400.0), (400.0, 800.0)] {
        let maxima: Vec<&(f64, f64, bool)> = ext.iter().filter(|e| e.2 && e.0 >= lo && e.0 <= hi).collect();
        let period = (maxima.last().unwrap().0 - maxima[0].0) / (maxima.len() - 1) as f64;
        let omega = 2.0 * PI / period;
        show(&format!("II. large system, {lo} <= t <= {hi}: number of maxima"), maxima.len() as f64, &mut res);
        show(&format!("II. large system, {lo} <= t <= {hi}: frequency of the oscillation"), omega, &mut res);
        show(&format!("II. large system, {lo} <= t <= {hi}: frequency / (2 Delta_inf)"), omega / (2.0 * d_inf), &mut res);
        ok &= (omega / (2.0 * d_inf) - 1.0).abs() < 0.01;
    }
    // decay: half the difference of neighbouring extrema against the time, least squares in logarithms
    let (mut s1, mut sx, mut sxx, mut sy, mut sxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in ext.windows(2) {
        let (t, a) = (0.5 * (p[0].0 + p[1].0), 0.5 * (p[0].1 - p[1].1).abs());
        let (x, y) = (t.ln(), a.ln());
        s1 += 1.0;
        sx += x;
        sxx += x * x;
        sy += y;
        sxy += x * y;
    }
    let slope = (s1 * sxy - sx * sy) / (s1 * sxx - sx * sx);
    show("II. large system: power p of the decay, amplitude ~ t^(-p) (expected 0.5), 100 <= t <= 800", -slope, &mut res);
    ok &= (-slope - 0.5).abs() < 0.05;
    show("II. large system: amplitude times sqrt(t) at the first extremum used", 0.5 * (ext[0].1 - ext[1].1).abs() * (0.5 * (ext[0].0 + ext[1].0)).sqrt(), &mut res);
    let m = ext.len();
    show("II. large system: amplitude times sqrt(t) at the last extremum used", 0.5 * (ext[m - 2].1 - ext[m - 1].1).abs() * (0.5 * (ext[m - 2].0 + ext[m - 1].0)).sqrt(), &mut res);
    show("II. large system: first extremum used, time", ext[0].0, &mut res);
    show("II. large system: last extremum used, time", ext[m - 1].0, &mut res);

    // ---------------- Part III ----------------
    // density and its derivative in the paired state (benchmark); modes for another chemical potential
    let dens_gap = |mu: f64| -> (f64, f64) {
        // n_N = 2 Int_k [(1 - xi_-/E_-) - (1 - xi_+/E_+)] with the gap of that chemical potential
        let kfm = (mu * mu - M_STAR * M_STAR).sqrt();
        let mut pts: Vec<(f64, f64)> = Vec::new();
        for (a, b) in [(0.0, kfm), (kfm, 1.0)] {
            let (ks, ws) = gauss_legendre(600, a, b);
            for (k, w) in ks.iter().zip(ws.iter()) {
                pts.push((*k, *w * k * k / (2.0 * PI * PI)));
            }
        }
        let gapf = |d: f64| -> f64 {
            pts.iter().map(|(k, w)| {
                let eps = (k * k + M_STAR * M_STAR).sqrt();
                w * (1.0 / ((eps - mu).powi(2) + d * d).sqrt() + 1.0 / ((eps + mu).powi(2) + d * d).sqrt())
            }).sum::<f64>() - 1.0 / G_PAIR
        };
        let (mut lo, mut hi) = (1e-12, 2.0);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if gapf(mid) > 0.0 { lo = mid } else { hi = mid }
        }
        let d = 0.5 * (lo + hi);
        let n: f64 = pts.iter().map(|(k, w)| {
            let eps = (k * k + M_STAR * M_STAR).sqrt();
            let (xm, xp) = (eps - mu, eps + mu);
            2.0 * w * ((1.0 - xm / (xm * xm + d * d).sqrt()) - (1.0 - xp / (xp * xp + d * d).sqrt()))
        }).sum();
        (n, d)
    };
    let n0 = dens_gap(MU).0;
    let hh = 1e-4;
    let (up, down) = (dens_gap(MU + hh), dens_gap(MU - hh));
    let dn = (up.0 - down.0) / (2.0 * hh);
    // a second check of the sign and size of X(0): the gap as a function of the chemical potential
    let dgap_numeric = (up.1 - down.1) / (2.0 * hh);
    show("III. check: dDelta_0/dmu_N from the gap equation at mu_N +- 0.0001", dgap_numeric, &mut res);
    show("III. check: (dDelta_0/dmu_N from the kernels) / (from the gap equation) - 1", dgap_kernels / dgap_numeric - 1.0, &mut res);
    ok &= (dgap_kernels / dgap_numeric - 1.0).abs() < 1e-5;
    show("III. density n_N of the superfluid (benchmark)", n0, &mut res);
    show("III. dn_N/dmu_N", dn, &mut res);
    show("III. check: (1/8) dn_N/dmu_N", dn / 8.0, &mut res);
    // the coefficient of (grad phi)^2 in the Lagrangian of the phase: (n_N/(2 mu_N)) (1/2)^2
    show("III. coefficient of the gradient term of the phase, n_N/(8 mu_N)", n0 / (8.0 * MU), &mut res);
    show("III. check: kinetic coefficient of the phase from the kernels / ((1/8) dn_N/dmu_N) - 1", phase_kin / (dn / 8.0) - 1.0, &mut res);
    ok &= (phase_kin / (dn / 8.0) - 1.0).abs() < 1e-6;
    show("III. electric mass of the boson B in the superfluid, m_el/g_N = sqrt(dn_N/dmu_N)", dn.sqrt(), &mut res);
    show("III. magnetic mass of the boson B in the superfluid, m_mag/g_N = sqrt(n_N/mu_N)", (n0 / MU).sqrt(), &mut res);
    show("III. penetration depth of the field of B, g_N/m_mag (units 1/k_max)", (MU / n0).sqrt(), &mut res);
    ok &= (n0 - 0.0070383618).abs() < 1e-8;
    // the unpaired gas: density of states and the screening mass of the zeugon
    let nf = kf * MU / (2.0 * PI * PI);
    let dn_normal = 2.0 * kf * MU / (PI * PI);
    show("III. Fermi momentum k_F", kf, &mut res);
    show("III. density of states per mode at the Fermi surface, N_F = k_F mu_N/(2 pi^2)", nf, &mut res);
    show("III. unpaired gas: dn_N/dmu_N = 2 k_F mu_N/pi^2", dn_normal, &mut res);
    show("III. screening mass of the zeugon in the unpaired gas, m_D/g_I = sqrt(dn/dmu)/2", 0.5 * dn_normal.sqrt(), &mut res);
    // the constant C0 of the weak-coupling gap equation 1/G = 2 N_F ln(1/Delta) + C0
    let (xi_a, xi_b) = (MU - M_STAR, (1.0 + M_STAR * M_STAR).sqrt() - MU);
    let mut c0 = nf * (4.0 * xi_a * xi_b).ln();
    for (a, b) in [(0.0, kf), (kf, 1.0)] {
        let (ks, ws) = gauss_legendre(600, a, b);
        for (k, w) in ks.iter().zip(ws.iter()) {
            let eps = (k * k + M_STAR * M_STAR).sqrt();
            c0 += w * (k * k / (2.0 * PI * PI) - nf * k / eps) / (eps - MU).abs(); // particle branch, singular part removed
            c0 += w * k * k / (2.0 * PI * PI) / (eps + MU); // antiparticle branch
        }
    }
    show("III. constant C0 of the weak-coupling form 1/G = 2 N_F ln(1/Delta) + C0", c0, &mut res);
    let weak = |g: f64| (-(1.0 / g - c0) / (2.0 * nf)).exp();
    // check of the weak-coupling form against the full gap equation
    for g in [3.0, 4.0, 6.0] {
        let full = fine.gap(g);
        show(&format!("III. check, G = {g}: gap from the full gap equation"), full, &mut res);
        show(&format!("III. check, G = {g}: weak-coupling form / full - 1"), weak(g) / full - 1.0, &mut res);
    }
    ok &= (weak(3.0) / fine.gap(3.0) - 1.0).abs() < 0.01;
    let mut zt = String::from("g_I\talpha_Z = g_I^2/(16 pi)\tm_D\tG_zeugon\tgap\tlog10(gap)\n");
    for gi in [0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0] {
        let md2 = 0.25 * gi * gi * dn_normal;
        let gz = gi * gi / (32.0 * kf * kf) * (1.0 + 4.0 * kf * kf / md2).ln();
        let log10_gap = -(1.0 / gz - c0) / (2.0 * nf) / std::f64::consts::LN_10;
        let gap = if gz > 2.5 { fine.gap(gz) } else { weak(gz) };
        let lg = if gz > 2.5 { gap.log10() } else { log10_gap };
        println!("III. g_I = {:<4} alpha_Z = {:.5}  m_D = {:.5}  G_zeugon = {:.5}  log10(gap) = {:.3}", gi, gi * gi / (16.0 * PI), md2.sqrt(), gz, lg);
        let _ = writeln!(zt, "{}\t{:.8}\t{:.8}\t{:.8}\t{:.6e}\t{:.6}", gi, gi * gi / (16.0 * PI), md2.sqrt(), gz, gap, lg);
        let _ = writeln!(res, "III. g_I = {gi}: G_zeugon\t{:.12e}", gz);
        let _ = writeln!(res, "III. g_I = {gi}: log10(gap)\t{:.12e}", lg);
    }
    std::fs::write(format!("{dir}zeugon_rust.tsv"), zt).expect("write");
    show("III. largest G_zeugon for any g_I (limit of very strong coupling): 1/(2 dn/dmu)", 1.0 / (2.0 * dn_normal), &mut res);
    show("III. coupling G for which the gap equals the benchmark gap (by definition)", G_PAIR, &mut res);

    println!("ALL CHECKS PASS: {}", ok);
    let _ = writeln!(res, "all checks pass (1 = yes)\t{}", if ok { 1 } else { 0 });
    std::fs::write(format!("{dir}results_rust.tsv"), res).expect("write");
    if !ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN modes_rust -->
Execution record of the program `modes_rust`:

```
program         modes_rust
language        Rust
command         cd code/rust/modes && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T10:31:48Z
run time        9 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    82
output sha256   8591e1076560433037064a244405436545fdd338c1c08a1379ce7182be75a097
```

Complete output of this execution (standard output and error output):

~~~~
I. gap Delta_0 (benchmark), from the gap equation on the fine set of modes                                0.0943713398
I. check of the quadrature: Delta_0 with half as many modes, difference                                 1.38777878e-16
I. (1/2) V'' = Delta_0^2 Sum W/(2 E^3): curvature of the effective potential at the minimum               0.0261398669
I. Z_amp = Sum W xi^2/(4 E^5): coefficient of the kinetic term of the amplitude                           0.5016961432
I. frequency sqrt(V''/Z_amp) of the local Lagrangian                                                      0.3228094966
I. the same in units of Delta_0 (weak-coupling value: sqrt(12) = 3.4641)                                  3.4206306410
I. exact zero of the amplitude channel: 2 Delta_0                                                         0.1887426797
I. check: K11(0) - (1/2) V''                                                                              0.0000000000
I. check: Z_amp from the difference quotient of K11, relative difference                                 3.92499608e-5
I. mixing with the phase channel at omega = 0: M(0)^2/(4 Delta_0^2 J(0)^2)                                0.3522102439
I. J(0) = Sum W/(8 E^3)                                                                                   0.7337753846
I. X(0) = Sum W xi/(4 E^3) (with its sign)                                                                0.0821928892
I. coefficient Delta_0^2 J(0) of (dphi/dt)^2                                                              0.0065349667
I. coefficient 2 Delta_0 X(0) of the term that couples amplitude and phase                                0.0155133062
I. dDelta_0/dmu_N from the kernels: X(0)/(2 Delta_0 J(0))                                                 0.5934730355
I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0))                    0.0088366490
I. K11/K11(0) / sqrt(1 - x^2) at x = omega/(2 Delta_0) = 0.99                                             1.4163042520
I. K11/K11(0) / sqrt(1 - x^2) at x = omega/(2 Delta_0) = 0.999                                            1.4945705263
I. K11/K11(0) / sqrt(1 - x^2) at x = omega/(2 Delta_0) = 0.9999                                           1.5218077929
I. K11/K11(0) at omega = 0.5 * 2 Delta_0                                                                  0.9047279729
I. K11/K11(0) at omega = 0.9 * 2 Delta_0                                                                  0.5360857105
I. K11/K11(0) at omega = 0.98 * 2 Delta_0                                                                 0.2734338099
II. small system (20 + 20 nodes): gap for G_i = 11.8                                                      0.0894041282
II. small system: gap for G_f = 12                                                                        0.0943713398
II. small system: |Delta| at t = 0                                                                        0.0909194524
II. small system: |Delta| at t = 5                                                                        0.0926428693
II. small system: |Delta| at t = 10                                                                       0.0939666174
II. small system: |Delta| at t = 15                                                                       0.0940366079
II. small system: |Delta| at t = 20                                                                       0.0933320293
II. small system: |Delta| at t = 25                                                                       0.0926076506
II. small system: |Delta| at t = 30                                                                       0.0923117781
II. small system: |Delta| at t = 35                                                                       0.0926288078
II. small system: |Delta| at t = 40                                                                       0.0932420316
II. small system: largest extrapolation error estimate                                                   2.64475970e-9
II. large system (400 + 400 nodes): gap for G_i = 11.8                                                    0.0894041282
II. large system: gap for G_f = 12                                                                        0.0943713398
II. large system: largest extrapolation error estimate of |Delta(t)|                                     1.77345402e-8
II. large system: late-time mean of |Delta|, Delta_inf (100 <= t <= 800)                                  0.0930527806
II. large system: Delta_inf / (gap of the final coupling) - 1                                            -0.0139720309
II. large system, 100 <= t <= 400: number of maxima                                                       9.0000000000
II. large system, 100 <= t <= 400: frequency of the oscillation                                           0.1858289883
II. large system, 100 <= t <= 400: frequency / (2 Delta_inf)                                              0.9985138931
II. large system, 400 <= t <= 800: number of maxima                                                      12.0000000000
II. large system, 400 <= t <= 800: frequency of the oscillation                                           0.1861167897
II. large system, 400 <= t <= 800: frequency / (2 Delta_inf)                                              1.0000603346
II. large system: power p of the decay, amplitude ~ t^(-p) (expected 0.5), 100 <= t <= 800                0.4987562078
II. large system: amplitude times sqrt(t) at the first extremum used                                      0.0041561094
II. large system: amplitude times sqrt(t) at the last extremum used                                       0.0041546084
II. large system: first extremum used, time                                                             113.6360375346
II. large system: last extremum used, time                                                              789.2248793464
III. check: dDelta_0/dmu_N from the gap equation at mu_N +- 0.0001                                        0.5934730238
III. check: (dDelta_0/dmu_N from the kernels) / (from the gap equation) - 1                              1.96741419e-8
III. density n_N of the superfluid (benchmark)                                                            0.0070383618
III. dn_N/dmu_N                                                                                           0.0706931892
III. check: (1/8) dn_N/dmu_N                                                                              0.0088366487
III. coefficient of the gradient term of the phase, n_N/(8 mu_N)                                          0.0014663254
III. check: kinetic coefficient of the phase from the kernels / ((1/8) dn_N/dmu_N) - 1                   3.34377426e-8
III. electric mass of the boson B in the superfluid, m_el/g_N = sqrt(dn_N/dmu_N)                          0.2658819084
III. magnetic mass of the boson B in the superfluid, m_mag/g_N = sqrt(n_N/mu_N)                           0.1083079080
III. penetration depth of the field of B, g_N/m_mag (units 1/k_max)                                       9.2329361596
III. Fermi momentum k_F                                                                                   0.4201432070
III. density of states per mode at the Fermi surface, N_F = k_F mu_N/(2 pi^2)                             0.0127708221
III. unpaired gas: dn_N/dmu_N = 2 k_F mu_N/pi^2                                                           0.0510832884
III. screening mass of the zeugon in the unpaired gas, m_D/g_I = sqrt(dn/dmu)/2                           0.1130080621
III. constant C0 of the weak-coupling form 1/G = 2 N_F ln(1/Delta) + C0                                   0.0234799898
III. check, G = 3: gap from the full gap equation                                                        5.38819176e-6
III. check, G = 3: weak-coupling form / full - 1                                                         9.05876181e-7
III. check, G = 4: gap from the full gap equation                                                        1.40731828e-4
III. check, G = 4: weak-coupling form / full - 1                                                         2.11356293e-7
III. check, G = 6: gap from the full gap equation                                                         0.0036754019
III. check, G = 6: weak-coupling form / full - 1                                                         8.42109728e-5
III. g_I = 0.5  alpha_Z = 0.00497  m_D = 0.05650  G_zeugon = 0.23914  log10(gap) = -70.702
III. g_I = 1    alpha_Z = 0.01989  m_D = 0.11301  G_zeugon = 0.71353  log10(gap) = -23.431
III. g_I = 1.5  alpha_Z = 0.04476  m_D = 0.16951  G_zeugon = 1.29118  log10(gap) = -12.770
III. g_I = 2    alpha_Z = 0.07958  m_D = 0.22602  G_zeugon = 1.90922  log10(gap) = -8.507
III. g_I = 3    alpha_Z = 0.17905  m_D = 0.33902  G_zeugon = 3.13268  log10(gap) = -5.029
III. g_I = 4    alpha_Z = 0.31831  m_D = 0.45203  G_zeugon = 4.23223  log10(gap) = -3.618
III. g_I = 6    alpha_Z = 0.71620  m_D = 0.67805  G_zeugon = 5.93031  log10(gap) = -2.468
III. g_I = 8    alpha_Z = 1.27324  m_D = 0.90406  G_zeugon = 7.05486  log10(gap) = -2.011
III. largest G_zeugon for any g_I (limit of very strong coupling): 1/(2 dn/dmu)                           9.7879368246
III. coupling G for which the gap equals the benchmark gap (by definition)                               12.0000000000
ALL CHECKS PASS: true
~~~~
<!-- GQ:END -->

### A.3 The independent check in Python: the program `modes.py`

<!-- GQ:FILE code/python/modes.py -->
File `code/python/modes.py`:

```
lines    239
bytes    10819
sha256   787d0a1d06f837fdd3f072a13b3319be082331e05ef4ca35294665bb4471d3d2
```

~~~~
#!/usr/bin/env python3
"""
modes.py -- PROJECT gq, item [5]: independent check of the Rust program "modes"
(the collective modes of the superfluid of pairs of dark spinors, its motion in
time after a small disturbance, and the pairing strength from zeugon exchange).

THE MODEL (units k_max = 1): see the header of the Rust program.  In short: for every
node k of the momentum integral there is a pair of particles (xi = eps - mu_N) and a pair
of antiparticles (xi = -(eps + mu_N); the sign is explained in the Rust program), each
with a pseudospin s = (sx, sy, sz) and the equation of motion
    ds/dt = s x b,   b = (2 Delta_1, -2 Delta_2, -2 xi),
    Delta_1 = G Sum_j W_j sx_j,   Delta_2 = -G Sum_j W_j sy_j,   W_j = 2 w_j k_j^2/(2 pi^2).

WHAT IS CHECKED
  Part I.   The gap, the curvature (1/2) V'' of the effective potential and the coefficient
            Z_amp of the kinetic term of the amplitude, with Simpson's rule in the momentum
            (the Rust program uses Gauss-Legendre nodes).
  Part II.  The motion of the small system (20 + 20 Gauss-Legendre nodes, the same nodes as in
            the Rust program) after the change of the coupling from 11.8 to 12, with a
            different method: the trapezoidal rule (the Rust program uses BDF2), each step
            solved by Newton's method for the two unknowns (Delta_1, Delta_2), with N and 2N
            steps and extrapolation.  No Runge-Kutta method.
  Part III. The pairing strength from zeugon exchange for one coupling, with the angular
            average done numerically (the Rust program uses the closed form), and the
            constant C0 of the weak-coupling gap equation by a different route (the gap
            equation itself at two small gaps).

USE:    python3 code/python/modes.py        (standard library only)
        Run the Rust program "modes" first: this program reads reports/modes/results_rust.tsv.
OUTPUT: reports/modes/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

M_STAR, MU, G_PAIR = 0.428345287865, 0.6, 12.0
K_F = math.sqrt(MU * MU - M_STAR * M_STAR)


def gauss_legendre(n, a, b):
    """Nodes and weights of the n-point Gauss-Legendre rule on [a, b]."""
    xs, ws = [], []
    for i in range(n):
        x = math.cos(math.pi * (i + 0.75) / (n + 0.5))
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
        xs.append(0.5 * (a + b) + 0.5 * (b - a) * x)
        ws.append((b - a) / ((1.0 - x * x) * dp * dp))
    return xs, ws


def modes(n):
    """xi and W for n nodes on [0, k_F] and n on [k_F, 1], both branches (the order of the Rust program)."""
    xi, w = [], []
    for a, b in ((0.0, K_F), (K_F, 1.0)):
        ks, ws = gauss_legendre(n, a, b)
        for k, wk in zip(ks, ws):
            eps = math.sqrt(k * k + M_STAR * M_STAR)
            weight = 2.0 * wk * k * k / (2.0 * math.pi ** 2)
            xi += [eps - MU, -(eps + MU)]
            w += [weight, weight]
    return xi, w


def simpson_modes(n):
    """The same sums with Simpson's rule: n intervals on [0, k_F] and n on [k_F, 1] (n even)."""
    xi, w = [], []
    for a, b in ((0.0, K_F), (K_F, 1.0)):
        h = (b - a) / n
        for i in range(n + 1):
            k = a + i * h
            c = 1.0 if i in (0, n) else (4.0 if i % 2 == 1 else 2.0)
            eps = math.sqrt(k * k + M_STAR * M_STAR)
            weight = 2.0 * c * h / 3.0 * k * k / (2.0 * math.pi ** 2)
            xi += [eps - MU, -(eps + MU)]
            w += [weight, weight]
    return xi, w


def gap(xi, w, g):
    f = lambda d: sum(wj * 0.5 / math.sqrt(x * x + d * d) for x, wj in zip(xi, w)) - 1.0 / g
    lo, hi = 1e-14, 2.0
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if f(mid) > 0.0:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def evolve(xi, w, g_i, g_f, t_end, steps, every):
    """Trapezoidal rule from the ground state of g_i with the coupling g_f; |Delta| at every `every`-th step."""
    n = len(xi)
    h = t_end / steps
    beta = 0.5 * h
    d_i = gap(xi, w, g_i)
    sx = [0.5 * d_i / math.sqrt(x * x + d_i * d_i) for x in xi]
    sy = [0.0] * n
    sz = [-0.5 * x / math.sqrt(x * x + d_i * d_i) for x in xi]
    gw = [g_f * wj for wj in w]
    bz = [-2.0 * x for x in xi]
    d1 = sum(a * b for a, b in zip(gw, sx))
    d2 = -sum(a * b for a, b in zip(gw, sy))
    out = [math.hypot(d1, d2)]
    cx, cy, cz = [0.0] * n, [0.0] * n, [0.0] * n

    def solve(e1, e2):
        """New spins for the pair field (e1, e2) at the new time; returns the lists and the residual."""
        bx, by = 2.0 * e1, -2.0 * e2
        nx, ny, nz = [0.0] * n, [0.0] * n, [0.0] * n
        p1 = p2 = 0.0
        bb = beta * beta
        for j in range(n):
            z = bz[j]
            ax, ay, az = cx[j], cy[j], cz[j]
            bc = bx * ax + by * ay + z * az
            den = 1.0 + bb * (bx * bx + by * by + z * z)
            vx = (ax - beta * (by * az - z * ay) + bb * bc * bx) / den
            vy = (ay - beta * (z * ax - bx * az) + bb * bc * by) / den
            nx[j], ny[j] = vx, vy
            nz[j] = (az - beta * (bx * ay - by * ax) + bb * bc * z) / den
            p1 += gw[j] * vx
            p2 -= gw[j] * vy
        return nx, ny, nz, e1 - p1, e2 - p2

    for step in range(1, steps + 1):
        # right side c = s + (h/2) (s x b) with the old pair field
        bx, by = 2.0 * d1, -2.0 * d2
        for j in range(n):
            z = bz[j]
            cx[j] = sx[j] + beta * (sy[j] * z - sz[j] * by)
            cy[j] = sy[j] + beta * (sz[j] * bx - sx[j] * z)
            cz[j] = sz[j] + beta * (sx[j] * by - sy[j] * bx)
        e1, e2 = d1, d2
        for _ in range(50):
            nx, ny, nz, r1, r2 = solve(e1, e2)
            eps = 1e-7
            a1, a2 = solve(e1 + eps, e2)[3:]
            b1, b2 = solve(e1, e2 + eps)[3:]
            j11, j21, j12, j22 = (a1 - r1) / eps, (a2 - r2) / eps, (b1 - r1) / eps, (b2 - r2) / eps
            det = j11 * j22 - j12 * j21
            x1, x2 = (r1 * j22 - r2 * j12) / det, (j11 * r2 - j21 * r1) / det
            e1, e2 = e1 - x1, e2 - x2
            if abs(x1) < 1e-15 and abs(x2) < 1e-15:
                break
        sx, sy, sz = solve(e1, e2)[:3]
        d1, d2 = e1, e2
        if step % every == 0:
            out.append(math.hypot(d1, d2))
    return out


def main():
    root = Path(__file__).resolve().parents[2] / "reports" / "modes"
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
    for line in (root / "results_rust.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        k, v = line.split("\t")
        rust[k] = float(v)

    # ---- Part I (Simpson's rule) ----
    xi, w = simpson_modes(4000)
    d0 = gap(xi, w, G_PAIR)
    compare("I. gap Delta_0", d0, rust["I. gap Delta_0 (benchmark), from the gap equation on the fine set of modes"], 1e-8)
    e = [math.sqrt(x * x + d0 * d0) for x in xi]
    half_vpp = d0 * d0 * sum(wj * 0.5 / ej ** 3 for wj, ej in zip(w, e))
    compare("I. (1/2) V''", half_vpp, rust["I. (1/2) V'' = Delta_0^2 Sum W/(2 E^3): curvature of the effective potential at the minimum"], 1e-7)
    z_amp = sum(wj * x * x / (4.0 * ej ** 5) for wj, x, ej in zip(w, xi, e))
    compare("I. Z_amp", z_amp, rust["I. Z_amp = Sum W xi^2/(4 E^5): coefficient of the kinetic term of the amplitude"], 1e-7)
    compare("I. frequency sqrt(V''/Z_amp) in units of Delta_0", math.sqrt(2.0 * half_vpp / z_amp) / d0,
            rust["I. the same in units of Delta_0 (weak-coupling value: sqrt(12) = 3.4641)"], 1e-7)
    j0 = sum(wj / (8.0 * ej ** 3) for wj, ej in zip(w, e))
    m0 = sum(wj * x / (4.0 * ej ** 3) for wj, x, ej in zip(w, xi, e))
    compare("I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0))", d0 * d0 * j0 + m0 * m0 / (4.0 * j0),
            rust["I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0))"], 1e-7)

    # ---- Part II (trapezoidal rule, small system) ----
    xi, w = modes(20)
    compare("II. small system: gap for G_i = 11.8", gap(xi, w, 11.8), rust["II. small system (20 + 20 nodes): gap for G_i = 11.8"], 1e-9)
    a = evolve(xi, w, 11.8, G_PAIR, 40.0, 4000, 500)
    b = evolve(xi, w, 11.8, G_PAIR, 40.0, 8000, 1000)
    for i, (x, y) in enumerate(zip(a, b)):
        t = 5.0 * i
        key = f"II. small system: |Delta| at t = {int(t)}"
        compare(key, (4.0 * y - x) / 3.0, rust[key], 2e-7)
    add("II. small system: largest difference between the runs with N and 2N steps, divided by 3", max(abs(y - x) for x, y in zip(a, b)) / 3.0)

    # ---- Part III ----
    n_f = K_F * MU / (2.0 * math.pi ** 2)
    dn_normal = 2.0 * K_F * MU / math.pi ** 2
    g_i = 3.0
    md2 = 0.25 * g_i * g_i * dn_normal
    # the average of 1/(q^2 + m_D^2) over the Fermi surface, q^2 = 2 k_F^2 (1 - c), done numerically
    cs, ws = gauss_legendre(200, -1.0, 1.0)
    avg = 0.5 * sum(wc / (2.0 * K_F * K_F * (1.0 - c) + md2) for c, wc in zip(cs, ws))
    compare("III. g_I = 3: G_zeugon with the angular average done numerically", g_i * g_i / 8.0 * avg, rust["III. g_I = 3: G_zeugon"], 1e-9)
    # C0 from the gap equation itself: F(Delta) - 2 N_F ln(1/Delta) at two small gaps
    xi, w = modes(1200)
    f = lambda d: sum(wj * 0.5 / math.sqrt(x * x + d * d) for x, wj in zip(xi, w))
    c0_a = f(1e-3) - 2.0 * n_f * math.log(1.0 / 1e-3)
    c0_b = f(5e-4) - 2.0 * n_f * math.log(1.0 / 5e-4)
    add("III. C0 from the gap equation at Delta = 1e-3", c0_a)
    add("III. C0 from the gap equation at Delta = 5e-4", c0_b)
    compare("III. C0, extrapolated to Delta = 0 (the error falls like Delta^2)", (4.0 * c0_b - c0_a) / 3.0,
            rust["III. constant C0 of the weak-coupling form 1/G = 2 N_F ln(1/Delta) + C0"], 2e-5)

    ok = worst <= 1.0
    with open(root / "results_python.tsv", "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:104s} {v:.10f}" if 1e-3 <= abs(v) < 1e6 else f"{k:104s} {v:.6e}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"agrees with the Rust values within the stated tolerances (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN modes_python -->
Execution record of the program `modes_python`:

```
program         modes_python
language        Python
command         timeout -k 10 360 python3 code/python/modes.py
started (UTC)   2026-12-05T10:31:57Z
run time        2 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    38
output sha256   f10960b2f4844988d010740e36b5c84a7a15abce7d5881682d094a2a1c1f1ba2
```

Complete output of this execution (standard output and error output):

~~~~
I. gap Delta_0                                                                                           0.0943713398
I. gap Delta_0: relative difference from the Rust program                                                1.887379e-14
I. (1/2) V''                                                                                             0.0261398669
I. (1/2) V'': relative difference from the Rust program                                                  1.076916e-13
I. Z_amp                                                                                                 0.5016961432
I. Z_amp: relative difference from the Rust program                                                      4.696243e-14
I. frequency sqrt(V''/Z_amp) in units of Delta_0                                                         3.4206306410
I. frequency sqrt(V''/Z_amp) in units of Delta_0: relative difference from the Rust program              8.859580e-14
I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0))                   0.0088366490
I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0)): relative difference from the Rust program 1.909584e-14
II. small system: gap for G_i = 11.8                                                                     0.0894041282
II. small system: gap for G_i = 11.8: relative difference from the Rust program                          2.575717e-14
II. small system: |Delta| at t = 0                                                                       0.0909194524
II. small system: |Delta| at t = 0: relative difference from the Rust program                            5.373479e-14
II. small system: |Delta| at t = 5                                                                       0.0926428693
II. small system: |Delta| at t = 5: relative difference from the Rust program                            4.467204e-11
II. small system: |Delta| at t = 10                                                                      0.0939666174
II. small system: |Delta| at t = 10: relative difference from the Rust program                           5.515510e-11
II. small system: |Delta| at t = 15                                                                      0.0940366079
II. small system: |Delta| at t = 15: relative difference from the Rust program                           8.173240e-12
II. small system: |Delta| at t = 20                                                                      0.0933320294
II. small system: |Delta| at t = 20: relative difference from the Rust program                           3.316369e-11
II. small system: |Delta| at t = 25                                                                      0.0926076506
II. small system: |Delta| at t = 25: relative difference from the Rust program                           2.399281e-11
II. small system: |Delta| at t = 30                                                                      0.0923117781
II. small system: |Delta| at t = 30: relative difference from the Rust program                           3.095479e-11
II. small system: |Delta| at t = 35                                                                      0.0926288078
II. small system: |Delta| at t = 35: relative difference from the Rust program                           5.341483e-11
II. small system: |Delta| at t = 40                                                                      0.0932420316
II. small system: |Delta| at t = 40: relative difference from the Rust program                           1.711342e-11
II. small system: largest difference between the runs with N and 2N steps, divided by 3                  1.058215e-08
III. g_I = 3: G_zeugon with the angular average done numerically                                         3.1326819154
III. g_I = 3: G_zeugon with the angular average done numerically: relative difference from the Rust program 4.896084e-14
III. C0 from the gap equation at Delta = 1e-3                                                            0.0234797854
III. C0 from the gap equation at Delta = 5e-4                                                            0.0234799327
III. C0, extrapolated to Delta = 0 (the error falls like Delta^2)                                        0.0234799818
III. C0, extrapolated to Delta = 0 (the error falls like Delta^2): relative difference from the Rust program 3.419127e-07
AGREES WITH THE RUST PROGRAM: True
~~~~
<!-- GQ:END -->

### A.4 The exact checks, the solver IDA, and the figures: the Wolfram program `modes.wls` (checks L1 to L10)

<!-- GQ:FILE code/wolfram/modes.wls -->
File `code/wolfram/modes.wls`:

```
lines    199
bytes    17588
sha256   2c842e13e807f970cfa2ec169e06327c688f9444dc073040e6faa72e1f9e1c3c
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
   modes.wls -- PROJECT gq, item [5]: the collective modes of the superfluid of pairs of
   dark spinors: the algebra checked exactly, the motion in time computed a third time
   with the solver IDA, and the three figures of this part of the project.

   THE MODEL (units kmax = 1).  For every node of the momentum integral a pair of particles (xi = eps - muN)
   and a pair of antiparticles (xi = -(eps + muN); the sign is explained in the Rust program modes), each with
   a pseudospin s = {sx, sy, sz} with
       s' = s x b,   b = {2 d1, -2 d2, -2 xi},   d1 = G Sum W sx,   d2 = -G Sum W sy
   (d1 + I d2 is the pair field; W = 2 w k^2/(2 Pi^2)).  Ground state: s0 = {d/(2E), 0, -xi/(2E)},
   E = Sqrt[xi^2 + d^2], with the gap equation 1/G = Sum W/(2E).

   THE EXACT CHECKS (L1 to L10)
     L1  s0 x b0 = 0 (the ground state does not move); the length of every pseudospin and Sum W sz are conserved
         for arbitrary s (s.(s x b) = 0; the z-component of Sum W (s x b) vanishes because the transverse part of
         b is proportional to Sum W s).
     L2  the implicit step: s = (c - beta b x c + beta^2 (b.c) b)/(1 + beta^2 b.b) solves s + beta b x s = c.
     L3  linear response at the frequency om (time dependence Exp[-I om t]): for small changes D1, D2 of d1, d2
         the linearized equations give
             dsx = (2 xi^2 D1 + I om xi D2)/(E (4 E^2 - om^2)),   dsy = (2 E D2 - I om (xi/E) D1)/(om^2 - 4 E^2).
     L4  with the gap equation, the two conditions D1 = G Sum W dsx, D2 = -G Sum W dsy become
             K11 D1 + K12 D2 = 0,  K21 D1 + K22 D2 = 0,  with (per mode, before the sum over W)
             K11: (4 d^2 - om^2)/(2 E (4 E^2 - om^2)),  K22: -om^2/(2 E (4 E^2 - om^2)),
             K12: -I om xi/(E (4 E^2 - om^2)) = -K21.
     L5  expansion of the amplitude kernel: (4 d^2 - om^2)/(2 E (4 E^2 - om^2)) = d^2/(2 E^3) - om^2 xi^2/(8 E^5) + O(om^4).
     L6  the curvature of the effective potential V = d^2/G - 2 Sum' (E - |xi|) (Sum' = Sum W/2, so that
         dV/dd = 0 is the gap equation): (1/2) V'' = d^2 Sum W/(2 E^3) = K11 at om = 0.
     L7  the weak-coupling limit (a constant density of states, the sum replaced by an integral over xi):
         Int d^2/(2 E^3) dxi = 1 and Int xi^2/(4 E^5) dxi = 1/(6 d^2), so V''/Zamp = 12 d^2: the local Lagrangian
         puts the amplitude mode at Sqrt[12] d = 3.46 d, the exact zero of K11 is at 2 d.
     L8  the average of 1/(q^2 + m^2) over the Fermi surface, q^2 = 2 kF^2 (1 - c), c from -1 to 1:
         Log[1 + 4 kF^2/m^2]/(4 kF^2);  and its limit for large m^2: 1/m^2.
     L9  the masses of the gauge boson B: with the phase ph of the pair field and the Lagrangian
         (1/2) chi (ph_t/2 - gN B0)^2 - (rho_s/2) (grad ph/2 - gN B)^2 (chi = dn/dmu, rho_s = n/mu) the terms
         quadratic in the gauge field in the gauge ph = 0 are (1/2) gN^2 chi B0^2 - (1/2) gN^2 rho_s B^2.
     L10 the Lagrangian of slow changes.  With x = |Delta| - Delta_0 and y = Delta_0 phi the Lagrangian
             (1/2) Z x'^2 - (1/2) V2 x^2 + J y'^2 - 2 X x y'
         has the Euler-Lagrange equations  Z x'' + V2 x + 2 X y' = 0  and  2 J y'' - 2 X x' = 0;  for the time dependence
         Exp[-I om t] these are twice the two linear equations with the low-frequency kernels
         K11 = V2/2 - Z om^2/2, K22 = -om^2 J, K12 = -I om X.  Eliminating x at low frequency leaves the coefficient
         J + 2 X^2/V2 of y'^2, which with V2 = 8 Delta_0^2 J is J + X^2/(4 Delta_0^2 J).
   NUMERICAL PART.  The small system of the Rust program (20 + 20 Gauss-Legendre nodes, coupling changed from
   11.8 to 12) is integrated with NDSolve, Method -> "IDA", and |Delta| is compared at t = 0, 5, ..., 40.
   OUTPUT: reports/modes/checks_wolfram.tsv, reports/modes/results_wolfram.tsv;
           figures/fig_amplitude_kernel, fig_gap_oscillation, fig_zeugon_pairing (each .pdf and .png)
   RUN (after the Rust program, whose tables it reads):
        code/scripts/wolfram_run.sh code/wolfram/modes.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
SetAttributes[record, HoldAll];
record[id_, what_, okExpr_] := Module[{ok = TimeConstrained[okExpr, 100, "late"], verdict},
   verdict = Which[ok === "late", "NOT FINISHED in 100 s", TrueQ[ok], "verified", True, "FAILS"];
   AppendTo[results, {id, what, verdict}]; Print[StringPadRight[id, 4], StringPadRight[verdict, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};

(* ---- L1, L2 ---- *)
Module[{d, xi, ee, s0, b0, sv, bv, cv, beta, sol, s1x, s1y, s1z, s2x, s2y, s2z, w1, w2, gg, x1, x2, tot, b1, b2, b3, c1, c2, c3},
  ee = Sqrt[xi^2 + d^2]; s0 = {d/(2 ee), 0, -xi/(2 ee)}; b0 = {2 d, 0, -2 xi};
  sv = {s1x, s1y, s1z};
  (* two modes with weights w1, w2 and energies x1, x2: the z-component of the total torque *)
  tot = Module[{sa = {s1x, s1y, s1z}, sb = {s2x, s2y, s2z}, dd1, dd2, ba, bb},
    dd1 = gg (w1 s1x + w2 s2x); dd2 = -gg (w1 s1y + w2 s2y);
    ba = {2 dd1, -2 dd2, -2 x1}; bb = {2 dd1, -2 dd2, -2 x2};
    w1 Cross[sa, ba][[3]] + w2 Cross[sb, bb][[3]]];
  record["L1", "the ground state is stationary; the length of each pseudospin and Sum W sz are conserved",
   zeroQ[Cross[s0, b0]] && zeroQ[sv . Cross[sv, {b1, b2, b3}]] && zeroQ[Expand[tot]]];
  bv = {b1, b2, b3}; cv = {c1, c2, c3};
  sol = (cv - beta Cross[bv, cv] + beta^2 (bv . cv) bv)/(1 + beta^2 bv . bv);
  record["L2", "s = (c - beta b x c + beta^2 (b.c) b)/(1 + beta^2 b.b) solves s + beta b x s = c",
   zeroQ[Together[sol + beta Cross[bv, sol] - cv]]]];

(* ---- L3, L4, L5 ---- *)
Module[{d, xi, ee, om, D1, D2, dsx, dsy, dsz, s0, b0, db, eqs, sol, k11, k12, k21, k22, rules},
  ee = Sqrt[xi^2 + d^2]; s0 = {d/(2 ee), 0, -xi/(2 ee)}; b0 = {2 d, 0, -2 xi}; db = {2 D1, -2 D2, 0};
  (* -I om ds = ds x b0 + s0 x db *)
  eqs = Thread[-I om {dsx, dsy, dsz} == Cross[{dsx, dsy, dsz}, b0] + Cross[s0, db]];
  sol = First[Solve[eqs, {dsx, dsy, dsz}]];
  record["L3", "linear response: dsx = (2 xi^2 D1 + I om xi D2)/(E (4 E^2 - om^2)), dsy = (2 E D2 - I om (xi/E) D1)/(om^2 - 4 E^2)",
   zeroQ[(dsx /. sol) - (2 xi^2 D1 + I om xi D2)/(ee (4 ee^2 - om^2))] &&
   zeroQ[(dsy /. sol) - (2 ee D2 - I om (xi/ee) D1)/(om^2 - 4 ee^2)]];
  (* per mode: D1/(2E) - dsx  and  D2/(2E) + dsy  (the gap equation replaces 1/G by Sum W/(2E)) *)
  k11 = Coefficient[Expand[D1/(2 ee) - (dsx /. sol)], D1]; k12 = Coefficient[Expand[D1/(2 ee) - (dsx /. sol)], D2];
  k21 = Coefficient[Expand[D2/(2 ee) + (dsy /. sol)], D1]; k22 = Coefficient[Expand[D2/(2 ee) + (dsy /. sol)], D2];
  record["L4", "kernels per mode: K11 = (4 d^2 - om^2)/(2E(4E^2 - om^2)), K22 = -om^2/(2E(4E^2 - om^2)), K12 = -I om xi/(E(4E^2 - om^2)) = -K21",
   zeroQ[k11 - (4 d^2 - om^2)/(2 ee (4 ee^2 - om^2))] && zeroQ[k22 + om^2/(2 ee (4 ee^2 - om^2))] &&
   zeroQ[k12 + I om xi/(ee (4 ee^2 - om^2))] && zeroQ[k12 + k21]];
  record["L5", "(4 d^2 - om^2)/(2E(4E^2 - om^2)) = d^2/(2 E^3) - om^2 xi^2/(8 E^5) + O(om^4)",
   zeroQ[Normal[Series[(4 d^2 - om^2)/(2 ee (4 ee^2 - om^2)), {om, 0, 3}]] - (d^2/(2 ee^3) - om^2 xi^2/(8 ee^5))]]];

(* ---- L6, L7, L8, L9 ---- *)
Module[{d, xi, v2, kF, m, c, avg, chi, rhos, gN, pht, phx, B0, B1, lag},
  (* one mode of weight 1 in Sum': -2 (E - |xi|) -> second derivative with respect to d; the term d^2/G gives 2/G = 2 Sum' 1/E *)
  v2 = Simplify[D[-2 (Sqrt[xi^2 + d^2]), {d, 2}] + 2/Sqrt[xi^2 + d^2], {d > 0, xi \[Element] Reals}];
  record["L6", "per mode of Sum' = Sum W/2: V'' = 2 d^2/E^3, so (1/2) V'' = d^2 Sum W/(2 E^3) = K11 at om = 0",
   zeroQ[v2 - 2 d^2/(xi^2 + d^2)^(3/2)]];
  record["L7", "constant density of states: Int d^2/(2E^3) dxi = 1, Int xi^2/(4E^5) dxi = 1/(6 d^2), so V''/Zamp = 12 d^2",
   zeroQ[Integrate[d^2/(2 (xi^2 + d^2)^(3/2)), {xi, -Infinity, Infinity}, Assumptions -> d > 0] - 1] &&
   zeroQ[Integrate[xi^2/(4 (xi^2 + d^2)^(5/2)), {xi, -Infinity, Infinity}, Assumptions -> d > 0] - 1/(6 d^2)]];
  avg = Integrate[1/(2 kF^2 (1 - c) + m^2), {c, -1, 1}, Assumptions -> {kF > 0, m > 0}]/2;
  record["L8", "Fermi-surface average of 1/(q^2 + m^2) = Log[1 + 4 kF^2/m^2]/(4 kF^2); for large m it tends to 1/m^2",
   zeroQ[FullSimplify[avg - Log[1 + 4 kF^2/m^2]/(4 kF^2), {kF > 0, m > 0}]] &&
   Limit[m^2 Log[1 + 4 kF^2/m^2]/(4 kF^2), m -> Infinity, Assumptions -> kF > 0] === 1];
  lag = (1/2) chi (pht/2 - gN B0)^2 - (rhos/2) (phx/2 - gN B1)^2;
  record["L9", "gauge boson B in the superfluid: mass terms (1/2) gN^2 chi B0^2 - (1/2) gN^2 rho_s B^2 (electric mass^2 gN^2 dn/dmu, magnetic mass^2 gN^2 n/mu)",
   zeroQ[(lag /. {pht -> 0, phx -> 0}) - ((1/2) gN^2 chi B0^2 - (1/2) gN^2 rhos B1^2)]]];
(* ---- L10 ---- *)
Module[{x, y, t, zz, v2, jj, xx, lag, el1, el2, om, a1, a2, k11, k22, k12, d0},
  lag = (1/2) zz x'[t]^2 - (1/2) v2 x[t]^2 + jj y'[t]^2 - 2 xx x[t] y'[t];
  el1 = D[D[lag, x'[t]], t] - D[lag, x[t]];      (* = Z x'' + V2 x + 2 X y' *)
  el2 = D[D[lag, y'[t]], t] - D[lag, y[t]];      (* = 2 J y'' - 2 X x' *)
  k11 = v2/2 - zz om^2/2; k22 = -om^2 jj; k12 = -I om xx;
  record["L10", "the Lagrangian (1/2) Z x'^2 - (1/2) V2 x^2 + J y'^2 - 2 X x y' gives twice the two linear equations with the low-frequency kernels; without x the coefficient of y'^2 is J + 2 X^2/V2",
   zeroQ[el1 - (zz x''[t] + v2 x[t] + 2 xx y'[t])] && zeroQ[el2 - (2 jj y''[t] - 2 xx x'[t])] &&
   zeroQ[((el1 /. {x -> (a1 Exp[-I om #] &), y -> (a2 Exp[-I om #] &)})/Exp[-I om t]) - 2 (k11 a1 + k12 a2)] &&
   zeroQ[((el2 /. {x -> (a1 Exp[-I om #] &), y -> (a2 Exp[-I om #] &)})/Exp[-I om t]) - 2 (-k12 a1 + k22 a2)] &&
   zeroQ[(jj y'[t]^2 + ((-(1/2) v2 x[t]^2 - 2 xx x[t] y'[t]) /. x[t] -> -2 xx y'[t]/v2)) - (jj + 2 xx^2/v2) y'[t]^2] &&
   zeroQ[((jj + 2 xx^2/v2) /. v2 -> 8 d0^2 jj) - (jj + xx^2/(4 d0^2 jj))]]];
Export["reports/modes/checks_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];

(* ---- the small system with the solver IDA ---- *)
mStar = 0.428345287865; muN = 0.6; kF = Sqrt[muN^2 - mStar^2];
rows = {}; worst = 0.;
compare[name_, value_, reference_, tol_] := Module[{rel = Abs[value/reference - 1]},
   worst = Max[worst, rel/tol]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": relative difference from the Rust program", rel}];
   Print[StringPadRight[name, 44], StringPadRight[ToString[value, InputForm], 24], " relative difference from the Rust program: ", ToString[rel, InputForm]]];
rust = Association[Rule @@@ Select[Rest[Import["reports/modes/results_rust.tsv", "TSV"]], Length[#] == 2 &]];
glNodes[n_, a_, b_] := Module[{x, w}, {x, w} = Transpose[NIntegrate`GaussRuleData[n, 30][[{1, 2}]] // Transpose // N[#, 30] &];
   {a + (b - a) x, (b - a) w}];
modesOf[n_] := Module[{xi = {}, wt = {}, ks, ws, eps, weight},
   Do[{ks, ws} = glNodes[n, seg[[1]], seg[[2]]];
    Do[eps = Sqrt[ks[[i]]^2 + mStar^2]; weight = 2 ws[[i]] ks[[i]]^2/(2 Pi^2);
     xi = Join[xi, {eps - muN, -(eps + muN)}]; wt = Join[wt, {weight, weight}], {i, n}], {seg, {{0, kF}, {kF, 1}}}];
   {N[xi], N[wt]}];
{xiS, wS} = modesOf[20]; nS = Length[xiS];
gapOf[g_] := Module[{dd}, dd /. FindRoot[Total[wS/(2 Sqrt[xiS^2 + dd^2])] == 1/g, {dd, 0.09}, AccuracyGoal -> 14, PrecisionGoal -> 14]];
dI = gapOf[11.8]; gF = 12.;
compare["II. small system: gap for G_i = 11.8", N[dI], rust["II. small system (20 + 20 nodes): gap for G_i = 11.8"], 10.^-9];
xiM = N[xiS]; wM = N[wS];
sx0 = N[dI/(2 Sqrt[xiS^2 + dI^2])]; sz0 = N[-xiS/(2 Sqrt[xiS^2 + dI^2])];
sol = Module[{sx, sy, sz, t, d1, d2},
   d1[t_] := gF wM . sx[t]; d2[t_] := -gF wM . sy[t];
   NDSolve[{sx'[t] == -2 xiM sy[t] + 2 d2[t] sz[t],
      sy'[t] == 2 d1[t] sz[t] + 2 xiM sx[t],
      sz'[t] == -2 d2[t] sx[t] - 2 d1[t] sy[t],
      sx[0] == sx0, sy[0] == ConstantArray[0., nS], sz[0] == sz0}, {sx, sy, sz}, {t, 0, 40},
     Method -> "IDA", AccuracyGoal -> 12, PrecisionGoal -> 12, MaxSteps -> 10^7]];
absDelta[t_] := Module[{sxv = (sol[[1, 1, 2]])[t], syv = (sol[[1, 2, 2]])[t]}, gF Sqrt[(wM . sxv)^2 + (wM . syv)^2]];
Do[compare["II. small system: |Delta| at t = " <> ToString[tt], absDelta[N[tt]], rust["II. small system: |Delta| at t = " <> ToString[tt]], 2.*10^-7], {tt, 0, 40, 5}];
ok = worst <= 1. && AllTrue[results, #[[3]] === "verified" &];
Print["ALL EXACT CHECKS VERIFIED AND AGREES WITH THE RUST PROGRAM: ", ok];
Export["reports/modes/results_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"all exact checks verified and agreement with the Rust values (1 = yes)", If[ok, 1, 0]}}], "TSV"];

(* ---- the figures ---- *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451];
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
common = Sequence[Frame -> True, LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}];
(* figure 1: the amplitude kernel *)
kern = numeric[Import["reports/modes/kernel_rust.tsv", "TSV"]];       (* omega/(2 Delta_0), K11/K11(0), local approximation, mixing *)
fig1 = Show[
   ListLinePlot[{kern[[All, {1, 2}]], Select[kern[[All, {1, 3}]], #[[2]] > -0.05 &]}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed]},
    PlotRange -> {{0, 1.85}, {-0.05, 1.08}},
    FrameLabel -> {lab[Row[{"frequency  ", Subscript["\[Omega]", "osc"], " / (2 ", Subscript["\[CapitalDelta]", "0"], ")"}]], lab[Row[{"amplitude kernel  ", Subscript[Style["K", FontFamily -> "Helvetica"], "11"], "(", Subscript["\[Omega]", "osc"], ") / ", Subscript[Style["K", FontFamily -> "Helvetica"], "11"], "(0)"}]]},
    PlotLegends -> Placed[LineLegend[{lab["exact"], lab["local Lagrangian"]}], {0.25, 0.2}], common],
   Plot[1 - (rust["I. Z_amp = Sum W xi^2/(4 E^5): coefficient of the kinetic term of the amplitude"] (2 rust["I. gap Delta_0 (benchmark), from the gap equation on the fine set of modes"] x)^2)/(2 rust["I. (1/2) V'' = Delta_0^2 Sum W/(2 E^3): curvature of the effective potential at the minimum"]), {x, 0.97, 1.75},
    PlotStyle -> Directive[verm, AbsoluteThickness[2], Dashed]],
   Graphics[{Black, PointSize[0.018], Point[{1, 0}], GrayLevel[0.4], Dashed, Line[{{0, 0}, {1.85, 0}}]}]];
Export["figures/fig_amplitude_kernel.pdf", fig1]; Export["figures/fig_amplitude_kernel.png", fig1, ImageResolution -> 200];
(* figure 2: the gap after a small change of the coupling *)
q = numeric[Import["reports/modes/quench_rust.tsv", "TSV"]];
dInf = rust["II. large system: late-time mean of |Delta|, Delta_inf (100 <= t <= 800)"]; d0 = rust["II. large system: gap for G_f = 12"];
(* the envelope a/Sqrt[t]: a from the extrema after t = 100 *)
late = Select[q, #[[1]] >= 100 &];
aFit = Mean[Table[Abs[late[[i, 2]] - dInf] Sqrt[late[[i, 1]]], {i, Select[Range[2, Length[late] - 1], (late[[#, 2]] - late[[# - 1, 2]]) (late[[#, 2]] - late[[# + 1, 2]]) >= 0 &]}]];
fig2 = Show[
   ListLinePlot[q, PlotStyle -> Directive[blue, AbsoluteThickness[1.2]], PlotRange -> {{0, 500}, {0.0885, 0.0955}},
    FrameLabel -> {lab[Row[{"time  ", it["t"], "  (units 1/", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], ")"}]], lab[Row[{"size of the pair field  |", "\[CapitalDelta]", "(", it["t"], ")|  (units ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], ")"}]]}, common],
   Plot[{dInf + aFit/Sqrt[t], dInf - aFit/Sqrt[t]}, {t, 8, 500}, PlotStyle -> Directive[verm, AbsoluteThickness[1.5], Dashed], PlotRange -> All],
   Graphics[{GrayLevel[0.35], Dotted, Line[{{0, d0}, {500, d0}}], Black,
     Text[lab["gap of the final coupling"], {360, d0 + 0.00035}], Text[lab[Row[{"dashed: late-time mean \[PlusMinus] const \[Times] ", Superscript[it["t"], "\[Minus]1/2"]}]], {310, 0.0898}]}]];
Export["figures/fig_gap_oscillation.pdf", fig2]; Export["figures/fig_gap_oscillation.png", fig2, ImageResolution -> 200];
(* figure 3: the gap from the exchange of zeugons *)
zt = numeric[Import["reports/modes/zeugon_rust.tsv", "TSV"]];       (* g_I, alpha_Z, m_D, G_zeugon, gap, log10(gap) *)
fig3 = Show[
   ListLinePlot[{zt[[All, {1, 6}]], {{0, Log10[d0]}, {8.5, Log10[d0]}}}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[1.5], Dashed]},
    PlotMarkers -> {{Automatic, 8}, None}, PlotRange -> {{0, 8.5}, {-75, 3}},
    FrameLabel -> {lab[Row[{"gauge coupling of dark isospin  ", Subscript[it["g"], "I"]}]], lab[Row[{Subscript["log", "10"], " of the gap  (gap in units of ", Subscript[Style["k", FontFamily -> "Helvetica"], "max"], ")"}]]},
    PlotLegends -> Placed[LineLegend[{lab["gap from the exchange of one zeugon"], lab["benchmark gap of the project (pairing coupling 12)"]}], {0.6, 0.45}], common]];
Export["figures/fig_zeugon_pairing.pdf", fig3]; Export["figures/fig_zeugon_pairing.png", fig3, ImageResolution -> 200];
Print["written figures/fig_amplitude_kernel, fig_gap_oscillation, fig_zeugon_pairing (.pdf and .png)"];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN modes_wolfram -->
Execution record of the program `modes_wolfram`:

```
program         modes_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/modes.wls
started (UTC)   2026-12-05T10:32:00Z
run time        5 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    24
output sha256   188223f3a69abb10b875d33fb64a6c27be453814f05bcab13a70fffab04a0697
```

Complete output of this execution (standard output and error output):

~~~~
L1  verified  the ground state is stationary; the length of each pseudospin and Sum W sz are conserved
L2  verified  s = (c - beta b x c + beta^2 (b.c) b)/(1 + beta^2 b.b) solves s + beta b x s = c
L3  verified  linear response: dsx = (2 xi^2 D1 + I om xi D2)/(E (4 E^2 - om^2)), dsy = (2 E D2 - I om (xi/E) D1)/(om^2 - 4 E^2)
L4  verified  kernels per mode: K11 = (4 d^2 - om^2)/(2E(4E^2 - om^2)), K22 = -om^2/(2E(4E^2 - om^2)), K12 = -I om xi/(E(4E^2 - om^2)) = -K21
L5  verified  (4 d^2 - om^2)/(2E(4E^2 - om^2)) = d^2/(2 E^3) - om^2 xi^2/(8 E^5) + O(om^4)
L6  verified  per mode of Sum' = Sum W/2: V'' = 2 d^2/E^3, so (1/2) V'' = d^2 Sum W/(2 E^3) = K11 at om = 0
L7  verified  constant density of states: Int d^2/(2E^3) dxi = 1, Int xi^2/(4E^5) dxi = 1/(6 d^2), so V''/Zamp = 12 d^2
L8  verified  Fermi-surface average of 1/(q^2 + m^2) = Log[1 + 4 kF^2/m^2]/(4 kF^2); for large m it tends to 1/m^2
L9  verified  gauge boson B in the superfluid: mass terms (1/2) gN^2 chi B0^2 - (1/2) gN^2 rho_s B^2 (electric mass^2 gN^2 dn/dmu, magnetic mass^2 gN^2 n/mu)
L10 verified  the Lagrangian (1/2) Z x'^2 - (1/2) V2 x^2 + J y'^2 - 2 X x y' gives twice the two linear equations with the low-frequency kernels; without x the coefficient of y'^2 is J + 2 X^2/V2
II. small system: gap for G_i = 11.8        0.08940412816241289      relative difference from the Rust program: 3.219646771412954*^-14
II. small system: |Delta| at t = 0          0.09091945236855545      relative difference from the Rust program: 5.995204332975845*^-14
II. small system: |Delta| at t = 5          0.09264286928216636      relative difference from the Rust program: 4.907407813448117*^-11
II. small system: |Delta| at t = 10         0.09396661735923637      relative difference from the Rust program: 6.825440213020784*^-11
II. small system: |Delta| at t = 15         0.09403660785217935      relative difference from the Rust program: 2.3508417434925377*^-11
II. small system: |Delta| at t = 20         0.0933320293520653       relative difference from the Rust program: 3.541456017330802*^-11
II. small system: |Delta| at t = 25         0.09260765057006226      relative difference from the Rust program: 4.7595927199495236*^-11
II. small system: |Delta| at t = 30         0.0923117781314835       relative difference from the Rust program: 1.4337198095404347*^-11
II. small system: |Delta| at t = 35         0.09262880783349343      relative difference from the Rust program: 4.365197092681683*^-11
II. small system: |Delta| at t = 40         0.0932420315666655       relative difference from the Rust program: 6.28953555903422*^-11
ALL EXACT CHECKS VERIFIED AND AGREES WITH THE RUST PROGRAM: True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_amplitude_kernel, fig_gap_oscillation, fig_zeugon_pairing (.pdf and .png)
~~~~
<!-- GQ:END -->

### A.5 The forces in the pair channels (the paragraph added to Section 7): three programs

**Exact algebra: the Wolfram program `check_pair_forces.wls`** (checks F1 to F8). It writes the pair states with the
projectors on particle states, carries the isospin index through, and forms the direct and the exchange term of two
identical fermions explicitly.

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
started (UTC)   2026-12-05T10:32:05Z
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
started (UTC)   2026-12-05T10:32:08Z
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
started (UTC)   2026-12-05T10:32:08Z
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
