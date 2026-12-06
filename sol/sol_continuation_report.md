# Continuation of the restart calculation: relativistic bounds, screening, collective response, and sourced gravity
Author: PROJECT gq

This is a research report, not a submission manuscript. It extends the restart calculation of the dark-spinor pairing requirement with tests of relativistic corrections, medium screening, collective dynamics, sourced gravity, and thermal freeze-out. The spin-zero superfluid remains a requirement of the project.

## 1. Model, units and committed starting point

[[d]]Set the speed of light and the reduced Planck constant to unity. The model is the restart trial: a dark Dirac doublet of mass $m$ under a compact gauge group ${\rm SU}(2)_{\rm d}$ with coupling $g$, broken by a fundamental scalar doublet and an aligned adjoint scalar so that the neutral vector (the zeugon of this trial) has squared mass $M_{\mathcal Z}^2=g^2v_h^2/4$ and the two charged vectors $M_{\mathcal W}^2=g^2(v_h^2/4+v_a^2)$, where $v_h$ and $v_a$ are the two vacuum scales. Momenta are in units of the relative-momentum cutoff $\mathsf k_{\max}$ and energies in $\mathcal E_\star=\mathsf k_{\max}^2/m$, so the one-particle dispersion is $\xi_p=p^2/2-\mu$ with chemical potential $\mu$. Benchmark values: $m/\mathsf k_{\max}=10^6$, $s_{\mathcal Z}=M_{\mathcal Z}/\mathsf k_{\max}=8$, $s_{\mathcal W}=24$, dimensionless neutral strength $a_{\mathcal Z}=8/5$, charged strength $a_{\mathcal W}=a_{\mathcal Z}s_{\mathcal Z}^2/s_{\mathcal W}^2$, repulsive triplet contact $c_{\rm T}=6a_{\mathcal W}$, and Fermi momentum $k_{\rm F}=1/10$ so that $\mu=1/200$. The static S-wave attractions on the cutoff ball are built from the angular averages of $a_Xs_X^2/(s_X^2+q^2)$ with momentum transfer $q$: the opposite-flavor spin-singlet channel is the neutral exchange minus twice the charged exchange; the spin-triplet channel is the neutral plus twice the charged minus the contact. The committed vacuum channel thresholds, the committed unscreened onset temperature and the committed saddle pair-breaking threshold are cited where they enter below.[[/d]]

## 2. Relativistic tree corrections cannot reorder the channels

[[d]]The static kernel treats the fermions nonrelativistically. The full positive-energy tree amplitude for one-vector exchange between particles of momenta $\pm\vec p\to\pm\vec k$ is the contraction of the two Dirac currents $\bar u(\vec k)\gamma^\mu u(\vec p)/\sqrt{4E_pE_k}$ with the propagator $1/(M^2+|\vec q|^2-q_0^2)$, where $q_0=E_p-E_k$ is the retardation. The deviation is the largest difference, over all sixteen spin channels, between this amplitude multiplied by $M^2+|\vec q|^2$ and the static spin-diagonal reference.[[/d]]

[[c:SRD2-REL]]The measured deviations at fermion masses $10^2$, $10^3$ and $10^4$ cutoff units scale as the inverse squared mass with a relative spread below five percent, and exact arithmetic reproduces the same deviation and scaling at the benchmark mass directly. The resulting benchmark bound on the absolute amplitude deviation is $2.2\times10^{-12}$. Both projected channel kernels are positive, so dividing the magnitude kernel by them converts this absolute bound into a fractional entrywise kernel bound below $10^{-10}$; an entrywise fractional perturbation $\delta$ of a positive kernel moves its Perron root by at most the factor $1\pm\delta$, and the spin-flip couplings between the channels add at most a computed shift of the same order by the symmetric eigenvalue inequality. Both computed bounds are smaller than the committed channel margins by more than nine orders of magnitude: the channel ordering and the singlet binding of the static calculation persist under relativistic tree kinematics at this benchmark.[[/c]]

[[n]]NOT COMPUTED: loop corrections, crossed and annihilation topologies, and relativistic corrections to the condensate itself rather than to the two-body kernel.[[/n]]

## 3. Screening weakens but does not remove the pairing onset

[[d]]In the normal medium the exchanged vectors are screened. The static random-phase polarization of the scaled gas per flavor (two spin states) is
$\chi_0(q,\mathcal T)=\frac{1}{\pi^2q}\int_0^\infty dk\,k\,f(\xi_k)\ln\left|\frac{2k+q}{2k-q}\right|$,
with $f$ the Fermi function at temperature $\mathcal T$; its $q\to0$ limit is the compressibility $dn/d\mu$ and its degenerate limit is the Lindhard function. Both vector propagators receive the squared-mass shift $\delta(q)=C_{\rm scr}\chi_0(q,\mathcal T)$ with $C_{\rm scr}=8\pi^2a_{\mathcal Z}s_{\mathcal Z}^2\times\frac12$, where the one half is the summed squared charge over the two degenerate flavors, equal for the neutral and the charged generators. The screened onset is the temperature at which the largest eigenvalue of the screened singlet kernel with the thermal pair susceptibility crosses one, with the polarization evaluated at the same temperature.[[/d]]

[[c:SRD2-SCRFORM]]The one-dimensional polarization reduction deviates from the direct two-dimensional integral by less than one part in a thousand, from the degenerate Lindhard limit by less than one part in a thousand, and from its zero-momentum compressibility limit by less than one part in a billion; at zero polarization the screened kernel builder reproduces the committed unscreened kernel to machine precision.[[/c]]

![Static squared-mass shift of both vector propagators at the screened onset.](sol/figures/screening_shift.pdf)

[[c:SRD2-SCRTC]]The self-consistently screened pairing onset is $\mathcal T_{\rm c}=0.00809$, reduced from the unscreened $0.0189$; two independent implementations with different quadratures agree on it to better than one part in a thousand, and halving all grids moves it by less than one part in five hundred.[[/c]]

[[c:SRD2-SCRORD]]At the screened onset the singlet kernel exceeds the triplet kernel entrywise by at least $0.3591$, stays positive everywhere, and the Perron bound on the triplet channel stays below threshold: screening does not change which channel condenses, in both implementations.[[/c]]

The first-frequency extension is tested in Section 7. [[n]]NOT COMPUTED: Landau damping, vertex corrections, screening by the condensate itself below the onset, and the feedback of the gap on the polarization. The equal static screening of the neutral and charged vectors rests on the degenerate-flavor charge sums stated in the definition and is not separately computed.[[/n]]

## 4. The zero-momentum collective response at the condensed saddle

[[d]]At the committed zero-temperature saddle with gap field $d(p)$ and quasiparticle energy $E_p=\sqrt{\xi_p^2+d(p)^2}$, each momentum is an independent two-level system of splitting $2E_p$. For perturbations of the pair field split into real (amplitude) and imaginary (phase) parts, the exact two-level responses at zero total momentum are $\chi_{11}=(\xi_p/E_p)^2\,2E_p/(4E_p^2-\omega^2)$, $\chi_{22}=2E_p/(4E_p^2-\omega^2)$ and the coupling $\chi_{12}=-\chi_{21}=i(\xi_p/E_p)\,\omega/(4E_p^2-\omega^2)$, normalized so that the static phase response reproduces the gap equation. Collective modes at frequency $\omega$ are zeros of the determinant of one minus the kernel times this response, taken in the real form obtained by conjugating the phase block with the imaginary unit.[[/d]]

[[c:SRD2-GOLD]]The static phase-channel operator has a null direction to saddle precision while the same operator at three tenths of the pair-breaking threshold is regular by more than three orders of magnitude, in both implementations: the Goldstone zero of the projected global phase symmetry sits at zero frequency.[[/c]]

[[c:SRD2-NOMODE]]The coupled amplitude-phase determinant keeps one sign at the sampled nonzero frequencies up to $0.9975$ of the pair-breaking threshold in both implementations, with its recorded magnitude floor agreeing between them. The scan detected no additional sign change on that grid.[[/c]]

[[c:SRD2-DECOUP]]For the amplitude channel artificially decoupled from the phase, both implementations detect a crossing below threshold, at $\omega=0.0320$ against the threshold $0.0330$, with agreement on the crossing to two parts in ten thousand.[[/c]]

[[n]]NOT COMPUTED: zeros between sample points or without a sign change, damping beyond the collisionless approximation, and the full relativistic response.[[/n]]

## 5. The Goldstone branch at finite momentum, against the sound prediction

[[d]]At total pair momentum $Q$ the two quasiparticles of a fluctuation carry $\vec k\pm\vec Q/2$. With $u_i^2=(1+\xi_i/E_i)/2$ and $v_i^2=(1-\xi_i/E_i)/2$, all positive on this negative-chemical-potential saddle, and the pair energy $\Omega=E_1+E_2$, the responses generalize the zero-momentum forms with the coherence combinations $u_1u_2\mp v_1v_2$. The kernel is an S-wave function of the relative momenta alone, so the gap perturbation stays angle-independent and the responses are averaged over the angle between $\vec k$ and $\vec Q$. The saddle gap at arbitrary momentum is evaluated through the gap equation itself. The leading projected-action prediction for the branch slope is the Bogoliubov speed $\sqrt{(e+2\mu)/2}$ at the stationary background, as recorded in the cited checks.[[/d]]

[[c:SRD2-SOUND]]At vanishing total momentum the averaged responses reduce to the committed zero-momentum forms within machine rounding. The coupled determinant acquires a zero that moves linearly with the total momentum: at the benchmark saddle the measured branch sits far below the continuum edge at each sampled momentum, its phase speed changes by under one part in a thousand of itself across the sampled momenta, and the extrapolated speed is $0.0619$ in both implementations, which agree on it to better than one part in a thousand. Against the leading projected-action prediction $0.0638$ the measured speed shows a relative difference of $0.0296$.[[/c]]

![Measured Goldstone branch against the leading projected-action slope.](sol/figures/sound_branch.pdf)

[[c:SRD2-SOUNDTREND]]At a thinner condensate, with the chemical potential moved toward the vacuum pole, the measured speed shows a relative difference of $0.016$ from the corresponding prediction: smaller than at the benchmark, consistent with the leading matching improving toward the dilute limit.[[/c]]

[[n]]NOT COMPUTED: the beyond-leading-order coefficients that would predict the measured deviation quantitatively; branch damping outside the collisionless truncation; and the branch at momenta comparable to the cutoff.[[/n]]

## 6. The dilute paired fluid as a gravitational source

[[d]]The committed dilute equation of state of the condensed pairs is energy density $\rho=m_{\rm B}n+\lambda_{\rm B}n^2$ and pressure $P=\lambda_{\rm B}n^2$ for pair density $n$, rest energy $m_{\rm B}$ and quartic coefficient $\lambda_{\rm B}$, so that $\rho=\rho_{\rm m}+P$ with rest-mass density $\rho_{\rm m}=m_{\rm B}n$ and $P=K\rho_{\rm m}^2$, $K=\lambda_{\rm B}/m_{\rm B}^2$. The gravity programs use geometric units: Newton's constant and $K$ equal one, and for the expansion the reduced-Planck Friedmann constraint $H^2=\rho/3$ with scale factor $a_{\rm sc}$ and $A=m_{\rm B}n_0$, $B=\lambda_{\rm B}n_0^2$ at unit scale factor.[[/d]]

[[c:SRD2-FLRW]]With the pair number conserved, the continuity equation holds exactly as an algebraic identity, the acceleration equation follows exactly from the Friedmann constraint, and the flat sourced expansion has the closed form $a_{\rm sc}^3=(3A/4)(t+c)^2-B/A$. At unit $A$ and $B$, Wolfram IDA and the independent pure-Rust CVODE integration both match the closed form to below a billionth in absolute scale factor on the sampled grid. Tightening the CVODE tolerance reduces the maximum sampled error.[[/c]]

[[c:SRD2-EOSW]]The pair-fluid pressure-to-density ratio is $w=B/(Aa_{\rm sc}^3+B)$. At unit $A$ and $B$ the recorded check evaluates it exactly at twice the unit scale, above four fifths at half the unit scale, and below one percent at ten times it.[[/c]] The stiff small-volume regime of this formula lies where the quartic dominates the rest term. [[n]]NOT COMPUTED: the validity of the dilute equation of state in that stiff regime; the formula is a property of the assumed form there, not a derived prediction.[[/n]]

[[c:SRD2-SPHERE]]At the weak-field benchmark the computed surface radius $1.2530$ matches the index-one Lane-Emden value $\sqrt{\pi/2}$ and the computed total mass matches $4\pi^2\rho_{\rm c}/(2\pi)^{3/2}$, each to better than one part in a thousand in two independent integrations.[[/c]]

![Computed sphere profile against the exact Lane-Emden solution.](sol/figures/sphere_profile.pdf)

[[c:SRD2-STRONG]]At one hundred times the weak central density the relativistic integration gives the radius $1.2198$, deviating measurably from the density-independent Newtonian radius while remaining outside its own horizon, with the two implementations agreeing to one part in ten thousand.[[/c]]

[[c:SRD2-MAXMASS]]Across central rest-mass densities spanning four decades the gravitational mass of the static sphere rises and then falls: the curve peaks at the mass $0.1637$ in geometric units, at the central density $0.3182$ and compactness $0.4289$, with the two independent integrations agreeing on the peak mass to one part in ten thousand and the peak location stable under tighter CVODE tolerances. At the peak the central quartic-to-rest pressure ratio is about one third, so the peak characterizes the extrapolated fluid rather than the dilute matched regime.[[/c]]

![Mass of the static pair-fluid spheres against the central density.](sol/figures/mass_curve.pdf)

[[c:SRD2-CUSP]]The computed central densities of the gravitational-mass and proper rest-mass maxima agree within two parts in ten thousand in the sampled CVODE curve with quadratic peak fits, and within one part in a million in the Wolfram IDA integration with direct peak searches. In the CVODE grid every sampled configuration has gravitational mass below its proper rest-mass count.[[/c]]

### 6.1 Radial pulsations of the extrapolated fluid

[[d]]Write the material displacement of a spherical shell as $e^{i\omega t}\eta(r)$, with radius $r$, radial amplitude $\eta$, frequency $\omega$, and exterior Schwarzschild time $t$. The fluid has interior mass $m(r)$, rest density $\rho_{\rm m}(r)$, pressure $P=\rho_{\rm m}^2$, and energy density $\rho=\rho_{\rm m}+P$. Write $e^{-2\ell}=1-2m/r$ for the radial metric inverse and $e^\Phi$ for the lapse. For radial adiabatic changes in this barotrope $\Gamma_1=(\rho+P)(dP/d\rho)/P=2$. Define $\zeta=r^2e^{-\Phi}\eta$, $B_r=\Gamma_1P e^{\ell+3\Phi}/r^2$, $D_r=(\rho+P)e^{3\ell+\Phi}/r^2$, and $C_r=e^{\ell+3\Phi}[P'^2/(\rho+P)-4P'/r-8\pi e^{2\ell}P(\rho+P)]/r^2$, with primes denoting radial derivatives. The linear adiabatic problem is $(B_r\zeta')'+(C_r+\omega^2D_r)\zeta=0$, with $\zeta$ proportional to $r^3$ near the center and material pressure perturbation zero at the surface. Equivalently it is a first-order system for $\eta/r$ and the material pressure perturbation. Numerically the surface is approached by lowering the density threshold; the lapse normalization uses the exterior metric there. The standard radial-fluid formulation is credited to K. D. Kokkotas and J. Ruoff, Astron. Astrophys. 366, 565 (2001).[[/d]]

[[c:SRD2-RADIAL]]At the two sampled central densities on opposite sides of the mass maximum, the squared frequency of the mode with zero sampled interior nodes is positive on the lower-density side and negative on the higher-density side. The mode with one sampled node has positive squared frequency at both samples. CVODE displacement-flux shooting and Wolfram IDA displacement-pressure shooting give the same sampled node counts and agree on the squared frequencies to better than one part in ten thousand. The zero-frequency shooting root is at central density $0.31824$, within one part in ten thousand of the independently located mass maximum for the extrapolated fluid.[[/c]]

![Radial fundamental and first overtone squared frequencies; points are computed, not an interpolated spectrum.](sol/figures/radial_modes.pdf)

[[n]]NOT COMPUTED: the rest of the pulsation spectrum, the microscopic equation of state at the peak densities, rotation, accretion, and observational tests.[[/n]]

## 7. The medium at nonzero frequency transfer

[[d]]The committed screened onset used the static polarization at every momentum transfer. The exchanged boson also carries bosonic Matsubara frequency transfers $\nu_n=2\pi n\mathcal T$. Two scales separate exactly at the benchmark: in the boson propagator the retardation enters physical squared-momentum units suppressed by $(\mathsf k_{\max}/m)^2$, while in the polarization the fermion energies are of the same order as $\nu_n$. The imaginary-frequency polarization obeys the one-dimensional reduction with the regularized logarithm $\ln[((k+q/2)^2+(\nu/q)^2)/((k-q/2)^2+(\nu/q)^2)]$, which reduces to the committed static form at $\nu=0$.[[/d]]

[[c:SRD2-DYN]]At zero frequency the dynamic reduction reproduces the static polarization to floating-point rounding at the sampled momentum transfers. At those transfers the polarization decreases over the sampled Matsubara frequencies. At the first Matsubara frequency the neutral propagator's retardation share of its squared mass is below ten to the minus sixteen. The static root is close to one at the screened onset; replacing the entire static kernel by the first-transfer kernel instead gives about $1.0417$, a shift of about $0.0417$, with singlet higher than triplet entrywise on both computed grids.[[/c]]

### 7.1 Linearized frequency-coupled gap equation

[[d]]Let $V_j(p,k)$ be the angularly averaged attraction with transfer frequency $2\pi j\mathcal T$. In the singlet it combines the neutral exchange minus twice the charged exchange; the triplet reverses that charged sign and subtracts the repulsive contact. The exchanges use the screened denominators with their Euclidean retardation term and are reciprocal in $p,k$. Positive fermion frequencies are $\omega_m=(2m+1)\pi\mathcal T$ for $m\ge0$. With $\xi_k=k^2/2-\mu$ and radial quadrature weight $w_k$, reflection gives even and odd blocks $V_{|n-m|}\pm V_{n+m+1}$ with right weights $D_{mk}=\mathcal T k^2 w_k/(\omega_m^2+\xi_k^2)$. The leading eigenvalue reaches one at a linear instability. The similarity $VD\mapsto D^{1/2}(VD)D^{-1/2}$ makes the weighted operator symmetric. The even principal matrix gives a lower bound on the largest eigenvalue on the same radial grid. The exact scalar sum over positive frequencies is $\tanh(\xi_k/(2\mathcal T))/(4\xi_k)$ before the radial measure. If $S$ and $U$ are the sums of radial-frequency weights in the retained block and its tail and $b$ bounds the absolute attraction, the tail diagonal and off-diagonal norms are bounded by $2bU$ and $2b\sqrt{SU}$. The top eigenvalue of the symmetric two-by-two comparison matrix gives the upper bound. In the odd core the entrywise spread of the single-transfer attractions times $S$ bounds the weighted norm.[[/d]]

[[c:SRD2-FREQUENCY]]For the frequency-coupled projected equation, the even singlet has a principal-matrix eigenvalue above one at $\mathcal T=0.011$. At $\mathcal T=0.0135$ its upper bound including all Matsubara frequencies is below one. Both quadrature implementations give these threshold verdicts on both tested resolutions. The odd-singlet and triplet bounds are below one at both temperatures.[[/c]]

![Lower and upper eigenvalue bounds at the two temperatures on the finer Python radial grid.](sol/figures/pair_frequency_bounds.pdf)

[[n]]NOT COMPUTED: a unique crossing temperature or rigorous momentum-continuum error bars, nonlinear pair fields with frequency dependence, vertex corrections, and real-frequency damping.[[/n]]

## 8. A conditional relic benchmark

[[d]]The dark fermions annihilate to two neutral vectors through t- and u-channel fermion exchange with the vertex coupling $g/2$. The freeze-out stage solves $dY/dx=-(\lambda/x^2)(Y^2-Y_{\rm eq}^2)$ with $x=m/T$, $\lambda=s(m)\,\sigma v/H(m)$ in the standard radiation background, and $Y_{\rm eq}=0.145\,(g_\chi/g_s)x^{3/2}e^{-x}$. Here $Y$ is number density divided by entropy density, $s(m)$ and $H(m)$ are the entropy density and Hubble rate at $T=m$, and $\sigma v$ is the annihilation cross section times relative velocity. CVODE evolves $Y$; Wolfram IDA independently evolves its logarithm for the same equation and initial equilibrium condition. Stated inputs, not results: thermal contact with a bath of fixed effective degrees of freedom $g_s=g_*=61.75$, one Dirac flavor $g_\chi=4$, no asymmetry, the Planck mass, the present entropy density and the critical density, and the two-neutral-vector channel only. Masses are in GeV with the benchmark ratios fixed.[[/d]]

[[c:SRD2-RELIC]]The spinor machinery passes the Dirac equation and transversality checks to machine rounding. The cross-section times relative velocity approaches a constant at small velocity, and its exact-algebra threshold value agrees with the independent numerical threshold extrapolation at both sampled vector-to-fermion mass ratios. Under the stated inputs the CVODE calculation matches the target abundance at the fermion mass $4.72$ GeV with the two-neutral-vector channel alone. Tightening the integration tolerance changes the yield by less than one part in a million relative, and Wolfram IDA reproduces the target within one part in a million at that same mass.[[/c]]

[[n]]NOT COMPUTED: the charged-vector and scalar annihilation channels, the dark-sector temperature relative to the photon bath, the sensitivity to the chosen degrees of freedom, any asymmetric component, and direct, indirect or structure-formation constraints at this mass.[[/n]]

### 8.1 Population and association limits at that benchmark

[[d]]The relic abundance alone sets the mass density in the assumed thermal history. For a check at fixed mass, use the mean density $\Omega h^2\rho_{\rm crit}/h^2$ and an illustrative local density of $0.3\ {\rm GeV\,cm^{-3}}$, with $\Omega h^2=0.12$ and $\rho_{\rm crit}/h^2=1.0537\times10^{-5}\ {\rm GeV\,cm^{-3}}$. The benchmark normal-state number density for four internal spin-flavor states at Fermi momentum $p_{\rm F}=\mathsf k_{\max}/10$ is $4p_{\rm F}^3/(6\pi^2)$ in units $\hbar=c=1$. Number density follows from dividing mass density by particle rest mass. The ideal preformed-pair test uses $T_{\rm B}=2\pi(n_{\rm B}/\zeta(3/2))^{2/3}/m_{\rm B}$, where $n_{\rm B}$ and $m_{\rm B}$ are pair number density and rest mass, and $\zeta$ is the Riemann zeta function. It compares with Maxwell temperature $T_{\rm h}=m_{\rm B}v_{\rm rms}^2/3$ at assumed root-mean-square speed $v_{\rm rms}=10^{-3}$. Total energy for incident relative momentum $p$ is $2\sqrt{m^2+p^2}$; the threshold for one dimer and a real zeugon is $m_{\rm B}+M_{\mathcal Z}$. The screened benchmark and the local Maxwell gas are separate assumptions, not an evolution linking their densities.[[/d]]

[[c:SRD2-POPULATION]]At the conditional relic mass, both illustrative unpaired number densities lie below one part in $10^{20}$ of the benchmark onset density. Assigning all the illustrative halo density to ideal preformed pairs gives a Bose critical temperature below one part in $10^{19}$ of the assumed Maxwell temperature. The single-real-zeugon association threshold requires incident relative momentum greater than two thousand cutoffs, outside the regulated collision states. Independent evaluations agree on these tests.[[/c]]

![Density ratios and the ideal-halo pair temperature ratio at the stated inputs.](sol/figures/relic_dilution.pdf)

[[n]]NOT COMPUTED: a low-density interacting onset, a nonthermal cold pair population, off-shell or multi-particle formation rates, and the thermal history of the rest of the dark sector. These conditional comparisons do not exclude every history.[[/n]]

## 9. What these stages establish, and what remains

| Question | Computed answer | Outstanding |
|:--|:--|:--|
| Do relativistic tree kinematics change the channel ordering? | Bounded far below every channel margin (claim SRD2-REL). | [[n]]NOT COMPUTED: loop and crossed topologies.[[/n]] |
| Does static screening remove the spin-zero onset? | The onset survives with the singlet dominant (claims SRD2-SCRTC, SRD2-SCRORD). | [[n]]NOT COMPUTED: condensate feedback.[[/n]] |
| What does the zero-momentum response contain? | Goldstone null direction; single-signed coupled samples and a detected decoupled crossing (claims SRD2-GOLD, SRD2-NOMODE, SRD2-DECOUP). | [[n]]NOT COMPUTED: intervening roots and damping.[[/n]] |
| Does the condensate carry sound? | An approximately linear branch on the sampled momenta, with smaller disagreement from the leading prediction at one thinner point (claims SRD2-SOUND, SRD2-SOUNDTREND). | [[n]]NOT COMPUTED: beyond-leading-order speed coefficients and damping.[[/n]] |
| How does the paired fluid gravitate? | The weak-field radius and mass agree with Lane-Emden; the extrapolated fluid's fundamental radial mode changes sign across its mass peak (claims SRD2-SPHERE, SRD2-MAXMASS, SRD2-RADIAL). | [[n]]NOT COMPUTED: the microscopic equation of state at peak densities, rotation, observations.[[/n]] |
| What changes with Matsubara frequency transfer? | The first-transfer test changes the kernel and the full frequency-coupled equation brackets an even-singlet crossing (claims SRD2-DYN, SRD2-FREQUENCY). | [[n]]NOT COMPUTED: the nonlinear frequency-dependent gap and real-frequency damping.[[/n]] |
| Can the dark fermions be a thermal relic? | Under the stated cosmological inputs the benchmark coupling matches the observed abundance near five GeV (claim SRD2-RELIC). | [[n]]NOT COMPUTED: further channels, dark-sector temperature, observational constraints.[[/n]] |

## 10. Reproduction

Run from the project root. Use `/Applications/WolframScript.app` and `/Applications/Wolfram.app` through the
guarded launcher, with IDA in Wolfram NDSolve for differential equations. The Python stages use the owner's
pure-Rust CVODE from <https://github.com/once-ere/rustSolveIt_macos-silicon_SUNDIALS_7_8_0.git>, pinned by the build
script. RK4 is prohibited for these calculations.

~~~~
bash sol/build_sundials.sh
python3 sol/relativistic.py
code/scripts/wolfram_run.sh sol/relativistic.wls
python3 sol/screening.py
rustc --edition=2021 -O sol/screening.rs -o build/sol-bin/screening && build/sol-bin/screening
python3 sol/modes.py
code/scripts/wolfram_run.sh sol/modes.wls
code/scripts/wolfram_run.sh sol/sourced_gravity.wls
python3 sol/sourced_gravity.py
python3 sol/sound.py
code/scripts/wolfram_run.sh sol/sound.wls
python3 sol/maxmass.py
code/scripts/wolfram_run.sh sol/maxmass.wls
python3 sol/radial_modes.py
code/scripts/wolfram_run.sh sol/radial_modes.wls
python3 sol/cusp.py
code/scripts/wolfram_run.sh sol/cusp.wls
python3 sol/dynamic.py
rustc --edition=2021 -O sol/dynamic.rs -o build/sol-bin/dynamic && build/sol-bin/dynamic
python3 sol/pair_frequency.py
rustc --edition=2021 -O sol/pair_frequency.rs -o build/sol-bin/pair_frequency
build/sol-bin/pair_frequency
python3 sol/relic.py
code/scripts/wolfram_run.sh sol/relic.wls
python3 sol/relic_population.py
code/scripts/wolfram_run.sh sol/relic_population.wls
python3 sol/summarize2.py
code/scripts/wolfram_run.sh sol/figures2.wls
~~~~
