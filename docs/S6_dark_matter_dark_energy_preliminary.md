# Dark matter and dark energy: a first analysis of the candidates of PROJECT gq
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1 (preliminary)

## 0. What this document is

Items [3] and [6] of the task ask which of the new fields of PROJECT gq can be dark matter or dark energy. This
document gives a first, partial answer: it computes how the superfluid of pairs of dark spinors gravitates (its equation
of state), lists every new field with its possible cosmological role, and states plainly that, with the present potential
and gauge group, a candidate for dark matter exists but **no viable candidate for dark energy has been found**. It is
marked preliminary because the coupling to gravity, the history of the universe and the observational bounds have not yet
been worked out. Every symbol used is defined in Section 1.

## 1. Symbols and words

**Units.** $c=\hbar=1$; the unit of mass is the momentum cutoff $\mathsf k_{\max}$.

**Words.** For a uniform fluid at rest, $\rho_{\rm E}$ is its energy density and $P_{\rm E}$ its pressure; the *equation of state*
is the relation between them, summarized by $w_{\rm E}=P_{\rm E}/\rho_{\rm E}$. In Einstein's equations a fluid enters through
$\rho_{\rm E}$ and $P_{\rm E}$ only. *Dark matter* is the unseen matter that clusters under gravity like ordinary cold matter; it needs
$w_{\rm E}\approx0$ and a small speed of sound. *Dark energy* is the component that makes the expansion of the universe
accelerate; it needs $w_{\rm E}<-\tfrac13$, and observations give $w_{\rm E}\approx-1$. A *cosmological constant* $\Lambda$ is the case
$w_{\rm E}=-1$ exactly, with a positive, constant energy density. *Vacuum energy* is the energy density of the state without
particles. *Radiation* has $w_{\rm E}=\tfrac13$.

| symbol | meaning |
|:--|:--|
| $m_\star$ | mass of the two members of the dark spinor after the first breaking, $0.428345\,\mathsf k_{\max}$ |
| $\mu_{\rm N}$ | chemical potential of dark fermion number |
| $\mathsf k_{\rm F}$ | Fermi momentum $\sqrt{\mu_{\rm N}^2-m_\star^2}$ |
| $\epsilon_k$, $\xi^\mp_k$, $E^\mp_k$ | $\sqrt{k^2+m_\star^2}$; $\epsilon_k\mp\mu_{\rm N}$; $\sqrt{(\xi^\mp_k)^2+\Delta_0^2}$ |
| $\int_k$ | $\frac{1}{2\pi^2}\int_0^{\mathsf k_{\max}}k^2dk$ |
| $G_{\rm pair}$ | coupling of the pairing interaction, here $12/\mathsf k_{\max}^2$ |
| $\Delta_0$ | the gap of the superfluid, the solution of $1/G_{\rm pair}=\int_k[1/E^-_k+1/E^+_k]$ |
| $n_{\rm N}$ | density of dark fermion number |
| $c_{\rm s}$ | speed of the phase mode (the sound of the superfluid) |
| $\upsilon_\star$ | order parameter of the first breaking |
| $\mathcal Z_\mu$, $\mathcal Y^{1,2}_\mu$, $\mathcal B_\mu$ | the zeugon; the two massive dark-isospin gauge fields; the fermion-number gauge field |

## 2. The equation of state of the superfluid

At zero temperature the pressure of the superfluid, measured from the state without particles, is the pressure of the
free Fermi gas of the four fermion modes (two members, two spins) plus the condensation energy:
$$P_{\rm E}(\mu_{\rm N})=4\int_k\theta(\mathsf k_{\rm F}-k)(\mu_{\rm N}-\epsilon_k)-\Big\{\frac{\Delta_0^2}{G_{\rm pair}}-2\int_k\big[(E^-_k-\vert\xi^-_k\vert)+(E^+_k-\xi^+_k)\big]\Big\},$$
where $\theta$ is the step function (1 for a positive argument, 0 otherwise). Then
$$n_{\rm N}=\frac{dP_{\rm E}}{d\mu_{\rm N}}=2\int_k\Big[\Big(1-\frac{\xi^-_k}{E^-_k}\Big)-\Big(1-\frac{\xi^+_k}{E^+_k}\Big)\Big],\qquad
\rho_{\rm E}=\mu_{\rm N}n_{\rm N}-P_{\rm E},\qquad w_{\rm E}=\frac{P_{\rm E}}{\rho_{\rm E}},\qquad c_{\rm s}^2=\frac{dP_{\rm E}}{d\rho_{\rm E}}=\frac{n_{\rm N}}{\mu_{\rm N}\,dn_{\rm N}/d\mu_{\rm N}} .$$
The first relation is the thermodynamic identity for the density, the second the definition of the energy density at
zero temperature. The Rust program `eos` evaluates these formulas and checks the two identities numerically (the density
against the numerical derivative of the pressure, and the two forms of $c_{\rm s}^2$): the largest relative differences are
$1.1\times10^{-5}$.

| $\mu_{\rm N}$ | $\mathsf k_{\rm F}$ | $\Delta_0$ | $n_{\rm N}$ | $P_{\rm E}$ | $\rho_{\rm E}$ | $w_{\rm E}$ | $c_{\rm s}^2$ |
|:--|:--|:--|:--|:--|:--|:--|:--|
| 0.44 | 0.1006 | 0.000679 | $6.928\times10^{-5}$ | $3.198\times10^{-7}$ | $3.017\times10^{-5}$ | 0.0106 | 0.0172 |
| 0.46 | 0.1677 | 0.006763 | $3.444\times10^{-4}$ | $4.150\times10^{-6}$ | $1.543\times10^{-4}$ | 0.0269 | 0.0407 |
| 0.50 | 0.2579 | 0.029367 | $1.463\times10^{-3}$ | $3.777\times10^{-5}$ | $6.938\times10^{-4}$ | 0.0544 | 0.0784 |
| 0.55 | 0.3450 | 0.062793 | $3.837\times10^{-3}$ | $1.662\times10^{-4}$ | $1.944\times10^{-3}$ | 0.0855 | 0.1232 |
| 0.60 | 0.4201 | 0.094371 | $7.038\times10^{-3}$ | $4.352\times10^{-4}$ | $3.788\times10^{-3}$ | 0.1149 | 0.1659 |
| 0.70 | 0.5536 | 0.144610 | $1.511\times10^{-2}$ | $1.528\times10^{-3}$ | $9.053\times10^{-3}$ | 0.1687 | 0.2419 |
| 0.80 | 0.6757 | 0.175971 | $2.468\times10^{-2}$ | $3.507\times10^{-3}$ | $1.623\times10^{-2}$ | 0.2160 | 0.3048 |

(All quantities in units of the appropriate power of $\mathsf k_{\max}$.)

**Reading the table.** $w_{\rm E}$ is positive at every density and falls towards zero as the superfluid becomes dilute
($\mu_{\rm N}\to m_\star$, $\mathsf k_{\rm F}\to0$); the speed of sound falls with it. A dilute superfluid of pairs of dark spinors is
therefore *cold, almost pressureless matter*. At no density is $w_{\rm E}$ negative.

## 3. The candidates, one by one

| new field | what it is for gravity | possible role | status |
|:--|:--|:--|:--|
| superfluid of pairs (order parameter $\Delta$) | a fluid with $0<w_{\rm E}\ll1$ when dilute | **dark matter** | viable as far as computed here: correct equation of state in the dilute regime; it carries no Standard-Model charge. Not yet checked: its abundance, its self-interaction through the zeugon against the bounds from colliding clusters, the formation of structure |
| phase mode of the superfluid | sound waves of the dark matter | part of the dark matter fluid | not a separate component; if ${\rm U}(1)_{\rm N}$ is gauged it is absorbed by $\mathcal B_\mu$ |
| zeugon $\mathcal Z_\mu$ (massless) | radiation, $w_{\rm E}=\tfrac13$, if present as a gas | dark radiation; a long-range force between unpaired dark spinors | neither dark matter nor dark energy; its density is bounded by observations of the early universe (not evaluated here) |
| $\mathcal Y^{1,2}_\mu$, $\mathcal B_\mu$ (massive) | heavy particles | none identified | not evaluated |
| vacuum energy of the two breakings | a constant energy density, $w_{\rm E}=-1$ | dark energy would need a **positive** value | both contributions computed by gq are **negative**: $-5.83\times10^{-4}\mathsf k_{\max}^4$ from the first breaking and $-1.15\times10^{-4}\mathsf k_{\max}^4$ from the condensation (the breakings lower the energy). A negative constant decelerates the expansion; it cannot be dark energy |

## 4. Conclusion, stated plainly

1. **Dark matter.** The dilute superfluid of pairs of dark spinors has the equation of state of cold matter and interacts
   with ordinary matter only through gravity. It is a candidate for dark matter. This is not yet a demonstration: the
   items listed as "not yet checked" in Section 3 are open.
2. **Dark energy.** No field of the present model has $w_{\rm E}\approx-1$ with a positive energy density. The energies released
   by the two symmetry breakings have the wrong sign. With the potential $V_{\rm ds}$ and the group
   ${\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}\times{\rm ISL}(2,\mathbb C)$ of version 1, PROJECT gq has therefore **not** found a viable
   identification of dark energy.
3. **What the task prescribes in this case.** The task says that, if no viable identification of dark matter and dark
   energy exists, a new potential or a new gauge group must be chosen. Before that is done, three things remain to be
   examined within the present model, because they could change the conclusion: (a) the total vacuum energy including the
   zero-point energies of all fields (only the two condensation energies were computed here); (b) the gravitational
   sector itself (the breaking of the translations, torsion induced by the spin of the dark spinor, which acts as a
   spin-spin contact interaction); (c) a slow evolution of the order parameters in an expanding universe. These belong to
   item [7](v)-(vi) of the task and are not done yet.

## 5. Provenance

| item | value |
|:--|:--|
| program | `code/rust/eos` (Rust 1.100.1, standard library only; about 1 s) |
| how to run | `cd code/rust/eos && cargo run --release` |
| report | `reports/eos/eos_rust.tsv` (columns: mu_N, k_F, Delta_0, n_N, P_E, rho_E, w_E, cs2) |
| checks made by the program | density against the numerical derivative of the pressure; two forms of the speed of sound; both pass (relative difference $1.1\times10^{-5}$) |
| not done | an independent computation in Python and in the Wolfram Language, and a figure, are still to be added for this stage; the vacuum energies of Section 3 are taken from the programs `dark_breaking` and `superfluid` of the project |
| written by | the assistant of PROJECT gq, for Patrick Lee Nash, Ph.D.; 5 December 2026 |
