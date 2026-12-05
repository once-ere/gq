# Two slow dark spinors held together by the zeugon: the bound pairs of spin zero and of spin one, and the regime of low density
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1

## 0. What this document is

Item [3] of the task of PROJECT gq demands that the new gauge boson of the project, the zeugon, mediates the pairing of
two dark spinors and the condensation of the pairs; item [4] asks for the ground state, the first excited state and
the gap of the condensate by the methods of Hubbard and Stratonovich, of Cornwall, Jackiw and Tomboulis, and of Kohn and
Sham. The earlier documents of the project describe a superfluid of pairs of spin zero at one density, with a pairing
coupling that is put in as a parameter. This document asks what the forces of the model themselves do between two dark
spinors that move slowly, which is the situation at low density. It contains:

1. the list of the forces between two slow dark spinors, made by going through the Lagrangian of the model term by
   term, and what each force does in each state of the two spins (Section 2);
2. **the pair of spin zero** of one member $(+)$ and one member $(-)$, which is the pair of the project, as a bound
   state held by the zeugon: its binding energy and its size (Sections 3 to 5);
3. **the pair of spin one** of the same two members (Section 6). **It is bound more strongly than the pair of the
   project.** This is the main finding of the document, and it corrects a sentence of the earlier documents of the
   project, which said that at low density the forces of the model select the pair of the project. That sentence had
   been written after an examination of the pairs of spin zero only;
4. many pairs at low density (Section 7): the three methods of item [4] all lead to the equation of one pair; the
   gap is half the binding energy of the pair;
5. where the density used elsewhere in the project stands in the units of the pair (Section 8): far outside this
   regime.

Every symbol is defined in Section 1. Every number was produced by a program that is printed in full in Appendix A
with its command and its complete output; the binding energies were computed by three programs in three languages
with three different methods. Section 10 says what is established, what is assumed, what is an estimate and what was
not done.

## 1. Symbols and words

**Units.** $c=\hbar=1$. Masses, energies and momenta are measured in units of the momentum cutoff $\mathsf k_{\max}$ of the
model, lengths in units of $1/\mathsf k_{\max}$. Section 3 introduces the units of the pair.

**What is taken as given.** The *dark spinor* $\hat\Psi_{\rm ds}$ of PROJECT gq is a quantized fermion field with eight
anticommuting components: a four-component Dirac spinor that is also a doublet of a new gauge group ${\rm SU}(2)_{\rm I}$, called
*dark isospin*, with the gauge coupling $g_{\rm I}$ and the three gauge fields $\mathcal Y^1_\mu$, $\mathcal Y^2_\mu$, $\mathcal Y^3_\mu$. Its two
members, written $(+)$ and $(-)$, are Dirac fields with the third component of dark isospin $+\tfrac12$ and $-\tfrac12$. It has
no charge of the Standard Model. Its potential is
$$V_{\rm ds}=m_{\rm ds}\,\bar{\hat\Psi}_{\rm ds}\hat\Psi_{\rm ds}-\frac{G_{\rm P}}{2}\sum_{\iota=1}^{3}\Big(\bar{\hat\Psi}_{\rm ds}\,i\gamma^{\rm ch}_{\rm LL}\tau_\iota\,\hat\Psi_{\rm ds}\Big)^2 ,$$
a mass term and a term of fourth order in the field ($\bar{\hat\Psi}_{\rm ds}=\hat\Psi_{\rm ds}^\dagger\gamma^0_{\rm LL}$; $\gamma^0_{\rm LL}$ and the chirality matrix
$\gamma^{\rm ch}_{\rm LL}={\rm diag}(-1,-1,1,1)$ are Dirac matrices; $\tau_\iota$ are the Pauli matrices acting on the dark-isospin
label). The term of fourth order breaks ${\rm SU}(2)_{\rm I}$ spontaneously down to the group ${\rm U}(1)_{\rm cust}$ of the rotations about the
third axis of dark isospin (the *first breaking*): an order parameter takes the value $\upsilon_\star$, both members acquire
the same mass $m_\star=\sqrt{m_{\rm ds}^2+\upsilon_\star^2}$, the gauge boson $\mathcal Z_\mu=\mathcal Y^3_\mu$ of ${\rm U}(1)_{\rm cust}$, called the
*zeugon*, stays massless, and the other two gauge bosons $\mathcal Y^1_\mu$, $\mathcal Y^2_\mu$, here called the *heavy bosons*,
acquire the mass $m_{\mathcal Y}=g_{\rm I}\sin\theta_\star\,f$, with the decay constant $f$ of the first breaking and the *mixing angle*
$\theta_\star$ defined by $\cos\theta_\star=m_{\rm ds}/m_\star$, $\sin\theta_\star=\upsilon_\star/m_\star$. The benchmark values of the project are

| quantity | value (units of $\mathsf k_{\max}$) |
|:--|:--|
| $m_{\rm ds}$, $G_{\rm P}$ | $0.05$, $30$ |
| $\upsilon_\star$, $m_\star$ | $0.425417072572$, $0.428345287865$ |
| $\sin^2\theta_\star$ | $0.986374513$ |
| $f$, $m_{\mathcal Y}/g_{\rm I}$ | $0.068822744$, $0.068352264$ |

The dark spinor also carries the charge of a second gauge group, the dark fermion number, with a gauge coupling
$g_{\rm N}$; in this document $g_{\rm N}=0$ (Section 2.1 says what a non-zero value changes).

**Words.** A *bound state* of two particles is a state in which they stay together: its energy lies below the energy of
the two particles at rest far apart, by the *binding energy*. The *Bohr radius* and the *Rydberg energy* are the natural
length and energy of two particles that attract each other with a force like that between two electric charges; they
are named after the hydrogen atom, where the same formulas give the size of the atom and its binding energy. The
*radial function* is the wave function of the relative motion times the distance. A *node* is a distance at which the
radial function vanishes. The *scattering length* of a force of short range is the one length through which that force
acts on slow particles; a *hard core* of a given radius is a force that keeps two particles from coming closer than
that radius, and its scattering length is its radius. The *variational method*: the energy of any trial wave function lies above the
true energy of the lowest state, so the lowest energy found among many trial functions is an upper bound. A *central
force* depends on the distance only; a *tensor force* depends also on the directions of the two spins relative to the
line that joins the two particles, and it mixes states whose orbital angular momenta differ by two. A
*Bose-Einstein condensate* is a state in which a macroscopic number of bosons (here: pairs) occupy the same state.
The *chemical potential* is the energy needed to add one particle. A *quasi-particle* is the elementary fermionic
excitation of a condensate of pairs; the *gap* is the smallest energy of a quasi-particle. *Spin zero* and *spin one*:
the two values that the total spin of two particles of spin one half can have; there is one state of spin zero and
there are three of spin one.

| symbol | meaning |
|:--|:--|
| $\hat\Psi_{\rm ds}$; $(+)$, $(-)$ | the dark spinor; its two members |
| $g_{\rm I}$; $\alpha_{\mathcal Z}$ | the gauge coupling of dark isospin; $\alpha_{\mathcal Z}=g_{\rm I}^2/(16\pi)$, the strength of the zeugon force between a member $(+)$ and a member $(-)$ (they have the zeugon charges $+\tfrac12g_{\rm I}$ and $-\tfrac12g_{\rm I}$) |
| $\mathcal Z_\mu$; $\mathcal Y^1_\mu$, $\mathcal Y^2_\mu$; $m_{\mathcal Y}$ | the zeugon; the two heavy bosons; their mass |
| $V_{\rm ds}$, $m_{\rm ds}$, $G_{\rm P}$ | the potential of the dark spinor, its mass parameter, its quartic coupling |
| $\upsilon_\star$, $m_\star$, $\theta_\star$, $f$ | the order parameter of the first breaking at its minimum; the mass of the dark spinor after it; the mixing angle; the decay constant |
| $\vec r$, $r$; $\delta^3(\vec r)$ | the vector from one particle to the other and its length, the distance; the delta function, which stands for a force of zero range |
| $\vec\sigma_{(+)}$, $\vec\sigma_{(-)}$ | the three Pauli matrices that act on the spin of the member $(+)$ and on the spin of the member $(-)$; $\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}$ is $-3$ in the state of spin zero and $+1$ in the states of spin one |
| $\mathsf{Ten}$ | the *tensor operator* $3(\vec\sigma_{(+)}\cdot\vec r)(\vec\sigma_{(-)}\cdot\vec r)/r^2-\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}$ |
| $V_{(+)(-)}(r)$, $V_{(+)(+)}(r)$ | the potential energy of a slow member $(+)$ and a slow member $(-)$ at the distance $r$ (in the state of spin that is named with it); the same for two like members |
| $V_{\rm ten}(r)$ | the function of the distance that multiplies $\mathsf{Ten}$ in the potential energy of the states of spin one |
| $\mathsf q$ | the magnitude of the momentum that one particle transfers to the other |
| $V_{\rm c}$, $r_{\rm c}$ | the strength of a contact potential $V_{\rm c}\,\delta^3(\vec r)$; the radius of a hard core |
| $r_{\rm B}$, $E_{\rm Ry}$ | the Bohr radius and the Rydberg energy of the pair (Section 3) |
| $\varrho$ | the distance in units of the Bohr radius, $\varrho=r/r_{\rm B}$ |
| $v_{\rm cen}(\varrho)$, $v_{\rm ten}(\varrho)$ | the central potential energy of the pair of spin one, and $V_{\rm ten}$, each in units of the Rydberg energy and as a function of $\varrho$ (Section 3) |
| $\mathsf u(\varrho)$, $\mathsf d(\varrho)$ | the radial functions of the pair: of its part without orbital angular momentum, and of its part with orbital angular momentum two, which occurs for spin one only (the programs call them u and w) |
| $E_{\rm b}$, $E'_{\rm b}$ | the binding energy of a pair in its lowest state, and in its next state without orbital angular momentum |
| $\mu_{\rm N}$, $n_{\rm N}$ | the chemical potential and the density of dark fermion number (each dark spinor counts one) |
| $\vec k$, $k$; $\vec k'$ | a momentum and its magnitude; a second momentum; $\int_k$ stands for $\int\frac{d^3k}{(2\pi)^3}$ over $k\le\mathsf k_{\max}$ |
| $\epsilon_k$, $\xi^-_k$ | $\sqrt{k^2+m_\star^2}$, the energy of a dark spinor of momentum $\vec k$; $\epsilon_k-\mu_{\rm N}$ |
| $G_{\rm pair}(\vec k,\vec k')$ | the pairing coupling as a function of the momenta of the two pairs (Section 7); a contact potential $V_{\rm c}\,\delta^3(\vec r)$ corresponds to the constant $-V_{\rm c}/2$ |
| $\hat c^{(\pm)}_{\vec k,s}$, $\hat P_{\vec k}$, $\hat H$, Vol | the operator that removes a particle of the member $(\pm)$ with momentum $\vec k$ and spin component $s=\uparrow,\downarrow$; the operator that removes a pair of spin zero with the momenta $\vec k,-\vec k$; the Hamiltonian of the pairing model (Section 7); the volume |
| $\Delta_k$, $\chi_k$, $E^-_k$ | the pair field, the pair amplitude and the quasi-particle energy at the momentum $k$ (Section 7) |
| $V^{\rm HS}_{\rm eff}$, $V^{\rm CJT}_{\rm eff}$, $\mu_{\rm KS}$ | the effective potentials of the methods of Hubbard and Stratonovich and of Cornwall, Jackiw and Tomboulis; the chemical potential of the Kohn-Sham scheme |
| $\mathsf k_{\rm F}$ | the Fermi momentum of an unpaired gas |
| $G_{\rm Newton}$, $M_{\rm Pl}$, $\kappa_{\rm E}$ | Newton's constant of gravitation; the Planck mass $G_{\rm Newton}^{-1/2}$; Einstein's coupling $8\pi G_{\rm Newton}$ |
| F1 to F8, W1 to W10, H1 to H3, J1 to J3, U1 to U9, K1 to K6, V1 to V6 | names of checks made by the programs of Appendix A |

## 2. The forces between two slow dark spinors

### 2.1 The list of the forces

**The particles.** After the first breaking the mass matrix of the dark spinor is $m_{\rm ds}+i\upsilon_\star\gamma^{\rm ch}_{\rm LL}\otimes\tau_3$. The field
that is obtained from $\hat\Psi_{\rm ds}$ by the rotation $\exp(\tfrac i2\theta_\star\gamma^{\rm ch}_{\rm LL}\otimes\tau_3)$ has the ordinary mass $m_\star$, and the
particles of this document are its quanta (check F1).

**The list.** The Lagrangian of the model has the following terms that act between two dark spinors. For each the
table says what it is for two slow particles.

| term of the Lagrangian | force between two slow dark spinors |
|:--|:--|
| the mass term of $V_{\rm ds}$ | none |
| the term of fourth order of $V_{\rm ds}$ | an attraction of zero range, $-G_{\rm P}\sin^2\theta_\star\,\delta^3(\vec r)$, the same between any two dark spinors in any state of their spins (checks F7 and W3). It comes from the third of the three densities, which after the rotation is $\cos\theta_\star\,i\gamma^{\rm ch}_{\rm LL}\tau_3+\sin\theta_\star$ and for slow particles is $\sin\theta_\star$ times their number density |
| the zeugon $\mathcal Z_\mu$ | Coulomb's law for the charges $\pm\tfrac12g_{\rm I}$: the potential energy $-\alpha_{\mathcal Z}/r$ between a member $(+)$ and a member $(-)$, in any state of their spins (checks F5 and W4), and $+\alpha_{\mathcal Z}/r$ between two like members |
| the heavy bosons $\mathcal Y^1_\mu$, $\mathcal Y^2_\mu$ | they turn a member $(+)$ into a member $(-)$ and back, and written with the field of mass $m_\star$ they couple to $\cos\theta_\star$ times the density plus $\sin\theta_\star$ times the spin density of the particles. Between a member $(+)$ and a member $(-)$ they give a force that reaches to the distance $1/m_{\mathcal Y}$, a contact term, and in the states of spin one a tensor force; all three depend on the spin state (Sections 2.3 and 2.4). Between two like members they do not act (check F6) |
| the gauge boson of dark fermion number | a repulsion $+g_{\rm N}^2/(4\pi r)$ between any two dark spinors, in any state of their spins. It is left out here ($g_{\rm N}=0$); a non-zero $g_{\rm N}$ replaces $\alpha_{\mathcal Z}$ by $\alpha_{\mathcal Z}-g_{\rm N}^2/(4\pi)$ in the force between a member $(+)$ and a member $(-)$ |
| gravitation | the attraction of Newton, $-G_{\rm Newton}m_\star^2/r$, between any two; and, because the spin connection is an independent field in the project, the contact term that torsion leaves, $+\tfrac38\kappa_{\rm E}\,\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}\,\delta^3(\vec r)$ between a member $(+)$ and a member $(-)$. Both are left out here; Section 2.5 says what the second would do |

The forces that the model has beyond one exchange of a boson and one action of the term of fourth order are not in
this list; Section 10 names them.

### 2.2 The states of two slow dark spinors without orbital angular momentum

A member $(+)$ and a member $(-)$ are different particles (they differ in the charge of the zeugon), so all four
states of their two spins are allowed: the state of spin zero and the three states of spin one. The pair operator of
the project, $\hat\Psi^{\mathsf T}_{\rm ds}(\mathsf{Sing}\otimes\mathsf E_{\rm LL}\tau_3)\hat\Psi_{\rm ds}$ with the antisymmetric matrices $\mathsf{Sing}$ (acting on the Dirac
index) and $\mathsf E_{\rm LL}$ (acting on the dark-isospin label), makes the state of spin zero: **the pair of the project is
the pair of spin zero.** It is symmetric under the exchange of the dark-isospin labels of the two particles. The
three states of spin one are antisymmetric under that exchange; they are unchanged by every transformation of dark
isospin, and so carry no charge of the zeugon and none of the heavy bosons (checks W1 and W10).

Two like members are identical particles. Without orbital angular momentum the exclusion principle allows them the
state of spin zero only.

### 2.3 The state of spin zero

A vector boson of mass $m_{\mathcal Y}$ gives, between two static sources, a force that is the product of the two charge
densities, minus the product of the two currents, minus a term with the divergences of the two currents divided by
$m_{\mathcal Y}^2$, all divided by $\mathsf q^2+m_{\mathcal Y}^2$ (this static field follows from the field equations of a massive vector field
and is taken here from the literature, as Coulomb's law is). For the pair of spin zero the three terms are
$\tfrac12\cos^2\theta_\star$, $\tfrac32\sin^2\theta_\star$ and $\tfrac12\sin^2\theta_\star\,\mathsf q^2/m_{\mathcal Y}^2$ times $g_{\rm I}^2$ (checks F6, F7 and W5): a repulsion.
Together with the zeugon and the potential, as a function of the momentum transferred (check F7) and of the
distance (checks F8 and U7):
$$-\frac{g_{\rm I}^2}{4\,\mathsf q^2}+\frac{g_{\rm I}^2}{2}\,\frac{1+\sin^2\theta_\star}{\mathsf q^2+m_{\mathcal Y}^2}+\frac{g_{\rm I}^2\sin^2\theta_\star}{2\,m_{\mathcal Y}^2}-G_{\rm P}\sin^2\theta_\star ,$$
$$\text{spin zero:}\qquad V_{(+)(-)}(r)=-\frac{\alpha_{\mathcal Z}}{r}\Big[1-2(1+\sin^2\theta_\star)\,e^{-m_{\mathcal Y}r}\Big]+V_{\rm c}\,\delta^3(\vec r),$$
$$V_{\rm c}=\frac{1}{2f^2}-G_{\rm P}\sin^2\theta_\star=\frac{75.9704}{\mathsf k_{\max}^2}$$
($g_{\rm I}^2\sin^2\theta_\star/(2m_{\mathcal Y}^2)=1/(2f^2)=105.56$, whatever $g_{\rm I}$ is). The repulsion by the heavy bosons is
$2(1+\sin^2\theta_\star)=3.9727$ times as strong as the attraction of the zeugon and reaches to the distance $1/m_{\mathcal Y}$; the
bracket changes sign at $r=\ln(3.9727)/m_{\mathcal Y}=1.38/m_{\mathcal Y}$. The delta function stands for forces that the model cuts off at
the momentum $\mathsf k_{\max}$. Figure 1 shows the first term.

![Figure 1. The potential energy of a slow member (+) and a slow member (-) of the dark spinor in the state of spin zero, without the contact terms, in units of the Rydberg energy of the pair, as a function of their distance in units of its Bohr radius (logarithmic scale), for three values of the gauge coupling of dark isospin. Dotted: the attraction of the zeugon alone. Inside a distance that grows with the coupling the two heavy gauge bosons turn the force into a repulsion. Made by the program pair_bound.wls from a table of the Rust program pair_bound.](figures/fig_pair_potential.pdf)

**Two like members** in the state of spin zero: the zeugon repels, the heavy bosons do not act, the potential attracts
at contact,
$$V_{(+)(+)}(r)=+\frac{\alpha_{\mathcal Z}}{r}-G_{\rm P}\sin^2\theta_\star\,\delta^3(\vec r) .$$
Among the three pairs of spin zero it is therefore the zeugon that distinguishes, for slow particles, the pair of one
member $(+)$ and one member $(-)$ from the two pairs of like members.

### 2.4 The states of spin one

The same computation in the three states of spin one (checks W5, W6, W7 and W8; three programs, Appendix A.3) gives
$$-\frac{g_{\rm I}^2}{4\,\mathsf q^2}+g_{\rm I}^2\,\frac{\tfrac13\sin^2\theta_\star-\tfrac12\cos^2\theta_\star}{\mathsf q^2+m_{\mathcal Y}^2}+\frac{g_{\rm I}^2\sin^2\theta_\star}{6\,m_{\mathcal Y}^2}-G_{\rm P}\sin^2\theta_\star\quad+\quad\text{a tensor force},$$
$$\text{spin one:}\qquad V_{(+)(-)}(r)=-\frac{\alpha_{\mathcal Z}}{r}\Big[1-\big(\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star\big)\,e^{-m_{\mathcal Y}r}\Big]+V_{\rm c}\,\delta^3(\vec r)+V_{\rm ten}(r)\,\mathsf{Ten},$$
$$V_{\rm c}=\frac{1}{6f^2}-G_{\rm P}\sin^2\theta_\star=\frac{5.5960}{\mathsf k_{\max}^2},$$
$$V_{\rm ten}(r)=-\frac23\sin^2\theta_\star\,\frac{\alpha_{\mathcal Z}}{r}\Big(1+\frac{3}{m_{\mathcal Y}r}+\frac{3}{(m_{\mathcal Y}r)^2}\Big)e^{-m_{\mathcal Y}r} .$$
Three things differ from the state of spin zero.

1. *The repulsion that reaches to the distance of the heavy bosons is weaker:* $\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star=1.2879$ in units of
   the zeugon's attraction, in place of $3.9727$. The difference of the two numbers is $2+\tfrac23\sin^2\theta_\star+2\cos^2\theta_\star$
   (check U8), which is positive whatever the mixing angle is.
2. *The contact term of the heavy bosons is three times weaker,* $1/(6f^2)=35.19$ in place of $105.56$, so that the
   sum of the two contact terms is $5.60$ in place of $75.97$.
3. *There is a tensor force.* The tensor operator $\mathsf{Ten}$ has the average zero over the directions of $\vec r$, so it does
   nothing in a state without orbital angular momentum taken by itself; it couples that state to a state with
   orbital angular momentum two. At distances well below $1/m_{\mathcal Y}$,
   $V_{\rm ten}(r)\to-\dfrac{1}{2f^2}\,\dfrac{1}{4\pi r^3}=-\dfrac{8.400}{\mathsf k_{\max}^2\,r^3}$, whatever $g_{\rm I}$ is.

**Why the heavy bosons treat the two spin states differently.** They turn a member $(+)$ into a member $(-)$, so their
force between the two is an exchange force: the force between the two sources ($\cos^2\theta_\star$ for the densities,
$-\sin^2\theta_\star\,\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}$ for the spin densities) times the operator that exchanges the dark-isospin labels. That
operator is $+1$ in the state of spin zero and $-1$ in the states of spin one (Section 2.2). With
$\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}=-3$ and $+1$ this gives the strengths $\cos^2\theta_\star+3\sin^2\theta_\star$ and $\sin^2\theta_\star-\cos^2\theta_\star$; the term with the
divergences of the currents, which has the form of the force that the exchange of a pion produces between two
nucleons, adds the rest. The pair of spin one is the counterpart, in this model, of the deuteron: the bound state
of two nucleons that has spin one and is antisymmetric in isospin.

### 2.5 The pair of spin one lies below the pair of spin zero

Take any wave function of the relative motion without orbital angular momentum. In it the tensor operator has the
average zero. The zeugon and the potential give the same energy in both spin states. The heavy bosons give less
energy in the state of spin one, both through the force of finite range and through the contact term. So the energy
of that wave function is lower in the state of spin one than in the state of spin zero. By the variational method
the lowest energy of the pair of spin one is lower still, and the tensor force, which mixes in orbital angular
momentum two, can only lower it further. **For every gauge coupling and every mixing angle, among the states
without orbital angular momentum, the lowest state of a member $(+)$ and a member $(-)$ is a state of spin one.**
Sections 4 to 6 give the numbers.

**States with orbital angular momentum were not computed, and one of them may matter.** The force of the heavy bosons
is an exchange force: in a state that changes sign when the two particles are exchanged in space, as every state
with odd orbital angular momentum does, it has the opposite sign. With the zeugon alone such states are bound by a
quarter of a Rydberg energy at most. But check W8 gives the tensor operator, in the three states of spin one, as the
matrix $2\delta_{ab}-6r_ar_b/r^2$ (the indices $a$, $b$ number the three states and the three components of $\vec r$). In the
state of spin one with orbital angular momentum one and total angular momentum zero the spin points along $\vec r$, and
the matrix applied to $\vec r$ gives $2\vec r-6\vec r=-4\vec r$: the tensor operator has the value $-4$ there, and the tensor
force, with its sign reversed, attracts twice as strongly as in the attracting combination of Section 6.2. For a
small hard core that state may lie lower than the states of this document. This is named in Section 10 as not
done.

**What torsion would change.** The contact term of torsion is $-\tfrac98\kappa_{\rm E}=-9\pi/M_{\rm Pl}^2$ in the state of spin zero and
$+\tfrac38\kappa_{\rm E}=+3\pi/M_{\rm Pl}^2$ in the states of spin one: it prefers spin zero, by $12\pi/M_{\rm Pl}^2=37.70\,(\mathsf k_{\max}/M_{\rm Pl})^2/\mathsf k_{\max}^2$. The
contact terms of the heavy bosons prefer spin one by $1/(2f^2)-1/(6f^2)=70.37/\mathsf k_{\max}^2$, and their force of finite range
prefers it in addition. Torsion therefore does not reverse the order unless the cutoff lies above the Planck mass.

## 3. The equation of a pair and its units

Two slow particles of mass $m_\star$ have the reduced mass $m_\star/2$. The wave function of their relative motion in a state
of energy $2m_\star-E_{\rm b}$ obeys the equation of Schroedinger
$$-\frac{1}{m_\star}\nabla^2(\text{wave function})+V_{(+)(-)}\,(\text{wave function})=-E_{\rm b}\,(\text{wave function}) ,$$
and $E_{\rm b}>0$ is the binding energy. The natural units are the *Bohr radius* and the *Rydberg energy* of the pair,
$$r_{\rm B}=\frac{2}{\alpha_{\mathcal Z}m_\star}=\frac{32\pi}{g_{\rm I}^2m_\star}=\frac{234.696}{g_{\rm I}^2\,\mathsf k_{\max}},\qquad
E_{\rm Ry}=\frac{\alpha_{\mathcal Z}^2m_\star}{4}=\frac{1}{m_\star r_{\rm B}^2}=4.2383\times10^{-5}\,g_{\rm I}^4\,\mathsf k_{\max} .$$
**One state.** For a state without orbital angular momentum write the wave function as $\mathsf u(\varrho)/\varrho$ with $\varrho=r/r_{\rm B}$.
Leaving the contact terms to Section 5, the equation of the pair of spin zero becomes (check U1)
$$-\frac{d^2\mathsf u}{d\varrho^2}-\frac{2}{\varrho}\Big[1-2(1+\sin^2\theta_\star)\,e^{-m_{\mathcal Y}r_{\rm B}\,\varrho}\Big]\mathsf u=-\frac{E_{\rm b}}{E_{\rm Ry}}\,\mathsf u,\qquad \mathsf u(0)=0,\quad\mathsf u(\varrho)\to0\ \text{for}\ \varrho\to\infty .$$
For the pair of spin one without its tensor force (Section 6.1) the strength $2(1+\sin^2\theta_\star)=3.9727$ is replaced by
$\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star=1.2879$, and nothing else changes. The equation contains one more number, the mass of the
heavy bosons times the Bohr radius,
$$m_{\mathcal Y}r_{\rm B}=\frac{16.042}{g_{\rm I}} .$$
*Without the heavy bosons* this is the equation of the hydrogen atom: the lowest state is $\mathsf u=\varrho\,e^{-\varrho}$ with
$E_{\rm b}=E_{\rm Ry}$ and the mean distance $\tfrac32r_{\rm B}$, and the next state without orbital angular momentum is
$\mathsf u=\varrho(1-\varrho/2)e^{-\varrho/2}$ with the binding energy $\tfrac14E_{\rm Ry}$ (check U2). *A weak repulsion by the heavy bosons*
of the strength $2(1+\sin^2\theta_\star)$ lowers the binding energy of the lowest state in first order to
$E_{\rm Ry}[1-16(1+\sin^2\theta_\star)/(2+m_{\mathcal Y}r_{\rm B})^2]$ (check U3). For the couplings of interest this first order is not enough
(for $g_{\rm I}=1$ it gives $0.9024$ where the equation gives $0.9286$), because the wave function gives way to the
repulsion. The equation is solved numerically.

**Two coupled states.** In a state of spin one the tensor force adds to the part without orbital angular momentum
(radial function $\mathsf u$) a part with orbital angular momentum two (radial function $\mathsf d$). The tensor operator acts on
these two parts as the matrix with the rows $(0,\sqrt8)$ and $(\sqrt8,-2)$ (check W8), and the equations are (check U9)
$$-\frac{d^2\mathsf u}{d\varrho^2}+v_{\rm cen}\,\mathsf u+\sqrt8\,v_{\rm ten}\,\mathsf d=-\frac{E_{\rm b}}{E_{\rm Ry}}\,\mathsf u,\qquad
-\frac{d^2\mathsf d}{d\varrho^2}+\Big(\frac{6}{\varrho^2}+v_{\rm cen}-2\,v_{\rm ten}\Big)\mathsf d+\sqrt8\,v_{\rm ten}\,\mathsf u=-\frac{E_{\rm b}}{E_{\rm Ry}}\,\mathsf d,$$
with the two functions (the central potential energy and the function of the tensor force, in units of the Rydberg
energy)
$$v_{\rm cen}=-\frac{2}{\varrho}\Big[1-\big(\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star\big)e^{-m_{\mathcal Y}r_{\rm B}\varrho}\Big],$$
$$v_{\rm ten}=\frac{V_{\rm ten}}{E_{\rm Ry}}=-\frac43\sin^2\theta_\star\,\frac1\varrho\Big(1+\frac{3}{m_{\mathcal Y}r_{\rm B}\varrho}+\frac{3}{(m_{\mathcal Y}r_{\rm B}\varrho)^2}\Big)e^{-m_{\mathcal Y}r_{\rm B}\varrho}$$
(check U8). Both radial functions vanish at a hard core of the radius $r_{\rm c}$, that is, at $\varrho=r_{\rm c}/r_{\rm B}$, and far outside.

**Three methods.** (i) *Rust:* written for the function $\mathsf u/\sqrt\varrho$ of the logarithm of $\varrho$, the equation has no
singular point; it is solved by the three-term recurrence of Numerov on a uniform grid in that logarithm. For a
trial value of the binding energy the
nodes of the solution are counted; the binding energy of the lowest state is the value at which the count changes
from 0 to 1, and that of the next state the value at which it changes from 1 to 2. They are found by bisection,
with three grids and an extrapolation in the step. For the two coupled states the same recurrence is used in the
form of Johnson, which counts the bound states above a trial binding energy. (ii) *Python:* the variational method.
For one state the radial function is a sum of 96 functions of the form (distance) times (a polynomial) times (a
falling exponential); for the two coupled states it is made of pieces of cubic polynomials on a grid that is uniform
in the logarithm of the distance. The binding energy is minus the lowest eigenvalue of a matrix, and it is a lower
bound that rises towards the true value as the basis grows. (iii) *Wolfram:* the equations are integrated by the
solver IDA (backward differentiation formulas) outward from the origin or from the hard core and inward from far
outside; the binding energy is the value for which the solutions fit together. No Runge-Kutta method is used in any
of the three.

## 4. The pair of spin zero, the pair of the project: its binding energy and its size

| $g_{\rm I}$ | $\alpha_{\mathcal Z}$ | $m_{\mathcal Y}r_{\rm B}$ | $r_{\rm B}\mathsf k_{\max}$ | $E_{\rm Ry}/\mathsf k_{\max}$ | $E_{\rm b}/E_{\rm Ry}$ | $E'_{\rm b}/E_{\rm Ry}$ | mean distance $/r_{\rm B}$ | mean distance $\times m_{\mathcal Y}$ |
|:--|:--|:--|:--|:--|:--|:--|:--|:--|
| 0.5 | 0.00497 | 32.084 | 938.78 | $2.6490\times10^{-6}$ | 0.976554 | 0.247045 | 1.5360 | 49.28 |
| 1 | 0.01989 | 16.042 | 234.70 | $4.2383\times10^{-5}$ | 0.928625 | 0.240844 | 1.6151 | 25.91 |
| 1.5 | 0.04476 | 10.695 | 104.31 | $2.1457\times10^{-4}$ | 0.874975 | 0.233633 | 1.7138 | 18.33 |
| 2 | 0.07958 | 8.021 | 58.674 | $6.7813\times10^{-4}$ | 0.822787 | 0.226321 | 1.8220 | 14.61 |
| 3 | 0.17905 | 5.347 | 26.077 | $3.4330\times10^{-3}$ | 0.730587 | 0.212597 | 2.0503 | 10.96 |
| 4 | 0.31831 | 4.011 | 14.669 | $1.0850\times10^{-2}$ | 0.655305 | 0.200514 | 2.2839 | 9.16 |

(Spin zero, without the contact terms. The numbers are those of the Rust program; the Python program differs from
them by at most $2.4\times10^{-9}$ and the Wolfram program by at most $1.6\times10^{-9}$ in the three binding energies of each row, the
third being that of Section 5.)

**Reading the table.**

1. *The zeugon binds the pair for every coupling.* This must be so: at large distances the potential energy is
   $-\alpha_{\mathcal Z}/r$, and such a force always has bound states. The table says how strongly.
2. *The heavy bosons weaken the binding moderately:* from one Rydberg energy to $0.977$ of it for $g_{\rm I}=0.5$ and to
   $0.655$ for $g_{\rm I}=4$. They weaken it more for a larger coupling, because the mass of the heavy bosons grows like
   $g_{\rm I}$ while the Bohr radius shrinks like $1/g_{\rm I}^2$, so that the region of repulsion takes a larger part of the pair.
3. *The pair is much larger than the range of the heavy bosons:* its mean distance is between 49 and 9 times
   $1/m_{\mathcal Y}$. The probability of finding the two particles inside the distance $1.38/m_{\mathcal Y}$, where the force is
   repulsive, is between $7\times10^{-5}$ ($g_{\rm I}=0.5$) and $3.3\times10^{-3}$ ($g_{\rm I}=4$). The repulsion at short distance lowers the binding
   energy by the amounts of the table, and it does not prevent the binding.
4. *In absolute terms the binding is weak:* $E_{\rm b}=3.94\times10^{-5}\,\mathsf k_{\max}$ for $g_{\rm I}=1$, that is, $9.2\times10^{-5}$ of the mass $m_\star$
   of one dark spinor, and it grows roughly like $g_{\rm I}^4$.

![Figure 2. The probability density of the distance between the two members of the pair of spin zero in its lowest state, for three values of the gauge coupling of dark isospin; dotted: with the zeugon alone (the lowest state of the hydrogen problem). The heavy gauge bosons push the two members apart. Made by the program pair_bound.wls from a table of the Rust program pair_bound.](figures/fig_pair_density.pdf)

![Figure 3. The binding energy of the pair of spin zero in units of its Rydberg energy as a function of the gauge coupling of dark isospin: lowest state (solid) and next state without orbital angular momentum (dashed), without the contact terms; circles: the lowest state with the contact terms (Section 5). The two horizontal lines are the values 1 and 1/4 of the zeugon alone. Beyond a coupling of about 3 the assumptions of the computation (slow particles, weakly coupled gauge bosons) are no longer good. Made by the program pair_bound.wls from tables of the Rust program pair_bound.](figures/fig_pair_binding.pdf)

**The conditions.** The two particles of the pair move with a relative velocity of the order $\alpha_{\mathcal Z}$ ($0.02$ for
$g_{\rm I}=1$, $0.32$ for $g_{\rm I}=4$), so the treatment as slow particles is good for the smaller couplings and poor for the
largest. The mean distance of the two members is at least $33.5/\mathsf k_{\max}$ (last row), which is 14 times $1/m_\star=2.33/\mathsf k_{\max}$,
so the forms of the forces for slow particles apply over most of the pair. The gauge theory of dark isospin must be
weakly coupled at the scale $m_{\mathcal Y}$, which fails for $g_{\rm I}$ of 3 and more ($g_{\rm I}^2/(4\pi)=0.72$ for $g_{\rm I}=3$): the last two rows
are given to show the trend and are not claimed.

## 5. The contact terms (an estimate)

In the state of spin zero the two contact terms add up to the repulsion $V_{\rm c}\,\delta^3(\vec r)$ with $V_{\rm c}=75.97/\mathsf k_{\max}^2$. A force of
zero range acts on slow particles only through its scattering length. With the momenta cut off at $\mathsf k_{\max}$, the
repeated action of the contact force between two particles of relative kinetic energy $\mathsf q^2/m_\star$ sums to (check U5)
$$r_{\rm c}=\frac{m_\star V_{\rm c}/(4\pi)}{1+m_\star V_{\rm c}\,\mathsf k_{\max}/(2\pi^2)}=\frac{0.9777}{\mathsf k_{\max}} ;$$
the same sum with the kinetic energy $2(\sqrt{\mathsf q^2+m_\star^2}-m_\star)$ of two fast particles gives $0.8219/\mathsf k_{\max}$. The contact
terms therefore act like a hard core about one cutoff length wide, and how wide exactly depends on how the fast
particles are treated: this is why the section is an estimate. A hard core changes the equation of Section 3 in one
place: the condition $\mathsf u(0)=0$ becomes $\mathsf u(r_{\rm c}/r_{\rm B})=0$. (For the hydrogen problem a small hard core lowers the
binding energy to $E_{\rm Ry}(1-4r_{\rm c}/r_{\rm B})$ in first order; check U4, which also compares the Rust program with the exact
solution of that problem: they agree to $5.2\times10^{-12}$.)

| $g_{\rm I}$ | $r_{\rm c}/r_{\rm B}$ | $E_{\rm b}/E_{\rm Ry}$ without the contact terms | with the hard core $0.9777/\mathsf k_{\max}$ | lowering | with the hard core $0.8219/\mathsf k_{\max}$ | $E_{\rm b}/\mathsf k_{\max}$ with the hard core |
|:--|:--|:--|:--|:--|:--|:--|
| 0.5 | 0.001041 | 0.976554 | 0.974104 | 0.25 per cent | 0.974499 | $2.5804\times10^{-6}$ |
| 1 | 0.004166 | 0.928625 | 0.922702 | 0.64 per cent | 0.923685 | $3.9107\times10^{-5}$ |
| 1.5 | 0.009373 | 0.874975 | 0.866446 | 0.97 per cent | 0.867915 | $1.8591\times10^{-4}$ |
| 2 | 0.016664 | 0.822787 | 0.812540 | 1.25 per cent | 0.814378 | $5.5101\times10^{-4}$ |
| 3 | 0.037493 | 0.730587 | 0.718558 | 1.65 per cent | 0.720907 | $2.4668\times10^{-3}$ |
| 4 | 0.066655 | 0.655305 | 0.642533 | 1.95 per cent | 0.645239 | $6.9716\times10^{-3}$ |

(Spin zero.) The contact terms lower the binding energy by one quarter of a per cent to two per cent. The effect is
small because the hard core is much smaller than the pair, and smaller than the $4r_{\rm c}/r_{\rm B}$ of the hydrogen problem
(1.7 per cent for $g_{\rm I}=1$) because the heavy bosons already keep the two particles apart.

**Two like members have no bound state in this estimate.** Their potential energy (Section 2.3) is a repulsion by the
zeugon and the contact attraction $-G_{\rm P}\sin^2\theta_\star\,\delta^3(\vec r)$ of the strength $29.59/\mathsf k_{\max}^2$. A contact attraction
binds two particles only if its strength exceeds $2\pi^2/(m_\star\mathsf k_{\max})=46.08/\mathsf k_{\max}^2$ (the denominator of the formula above
then vanishes); with the kinetic energy of fast particles the number is $35.32/\mathsf k_{\max}^2$. The contact attraction is
below both, so two like members do not bind, and the zeugon repels them besides. The margin is not large, and this
too is an estimate (Section 10 names a force that could change it).

## 6. The pair of spin one

### 6.1 With the central force alone: a lower bound of its binding energy

If the tensor force is left out, the pair of spin one obeys the equation for one state of Section 3 with the
strength $1.2879$ in place of $3.9727$, and its contact terms, $V_{\rm c}=5.596/\mathsf k_{\max}^2$, have the scattering length
$0.1701/\mathsf k_{\max}$ by the formula of Section 5 ($0.1647/\mathsf k_{\max}$ with the kinetic energy of fast particles). By the variational
method (Section 2.5) the binding energy found in this way is a lower bound of the binding energy of the pair of
spin one.

| $g_{\rm I}$ | $E_{\rm b}/E_{\rm Ry}$ | $E'_{\rm b}/E_{\rm Ry}$ | mean distance $/r_{\rm B}$ | $E_{\rm b}/E_{\rm Ry}$ with the hard core $0.1701/\mathsf k_{\max}$ | with the hard core $0.1647/\mathsf k_{\max}$ | the pair of spin zero, with its hard core (Section 5) |
|:--|:--|:--|:--|:--|:--|:--|
| 0.5 | 0.991589 | 0.248946 | 1.5127 | 0.990988 | 0.991007 | 0.974104 |
| 1 | 0.971744 | 0.246443 | 1.5434 | 0.969772 | 0.969834 | 0.922702 |
| 1.5 | 0.946174 | 0.243179 | 1.5846 | 0.942520 | 0.942636 | 0.866446 |
| 2 | 0.918174 | 0.239556 | 1.6320 | 0.912767 | 0.912940 | 0.812540 |
| 3 | 0.861359 | 0.232035 | 1.7363 | 0.852646 | 0.852924 | 0.718558 |
| 4 | 0.807936 | 0.224735 | 1.8459 | 0.796377 | 0.796746 | 0.642533 |

(Spin one, central force only. Numbers of the Rust program; the Python program differs by at most $2.4\times10^{-10}$ and the
Wolfram program by at most $1.8\times10^{-9}$.) Already at this level the pair of spin one is bound more strongly than the
pair of the project: by 0.047 Rydberg energies for $g_{\rm I}=1$ and by 0.100 for $g_{\rm I}=2$ (differences of the fifth and the
last column).

### 6.2 With the tensor force: an estimate that depends on what happens at the cutoff

**A force that attracts like the inverse cube of the distance.** The matrix through which the tensor operator acts on
the two parts of the wave function (Section 3) has the eigenvalues $2$ and $-4$. In the combination of the two parts
that belongs to the first, the tensor force is twice $V_{\rm ten}$, an attraction: $-16.80/(\mathsf k_{\max}^2r^3)$ at distances below
$1/m_{\mathcal Y}$. It equals the kinetic energy $1/(m_\star r^2)$ of the relative motion at $r=7.20/\mathsf k_{\max}$ and exceeds it inside. A
force that attracts like $1/r^3$ has no lowest state unless something stops it at short distance (a result of quantum
mechanics that is taken here from the literature). In the model that is the cutoff: the forces are not defined for
momenta above $\mathsf k_{\max}$, that is, at distances below about $1/\mathsf k_{\max}$. A hard core of a chosen radius $r_{\rm c}$ stands for the
cutoff here, in both spin states alike, and the result is shown as a function of that radius.

| $g_{\rm I}$ | radius of the hard core | spin zero | spin one, central force only | spin one, with the tensor force | the same, next state |
|:--|:--|:--|:--|:--|:--|
| 0.5 | $1/\mathsf k_{\max}$ | 0.974047 | 0.988065 | 1.107446 | 0.262878 |
| 0.5 | $1.5/\mathsf k_{\max}$ | 0.972769 | 0.986315 | 1.000306 | 0.250040 |
| 0.5 | $2/\mathsf k_{\max}$ | 0.971478 | 0.984575 | 0.992660 | 0.249081 |
| 0.5 | $3/\mathsf k_{\max}$ | 0.968868 | 0.981122 | 0.985448 | 0.248171 |
| 1 | $1/\mathsf k_{\max}$ | 0.922560 | 0.960257 | 1.335574 | 0.287062 |
| 1 | $1.5/\mathsf k_{\max}$ | 0.919327 | 0.954626 | 0.993894 | 0.249252 |
| 1 | $2/\mathsf k_{\max}$ | 0.916002 | 0.949075 | 0.970234 | 0.246248 |
| 1 | $3/\mathsf k_{\max}$ | 0.909143 | 0.938220 | 0.948295 | 0.243410 |
| 1.5 | $1/\mathsf k_{\max}$ | 0.866234 | 0.924999 | 1.482151 | 0.300811 |
| 1.5 | $1.5/\mathsf k_{\max}$ | 0.861304 | 0.914751 | 0.976017 | 0.247037 |
| 1.5 | $2/\mathsf k_{\max}$ | 0.856120 | 0.904751 | 0.935873 | 0.241819 |
| 1.5 | $3/\mathsf k_{\max}$ | 0.845192 | 0.885498 | 0.898825 | 0.236847 |
| 2 | $1/\mathsf k_{\max}$ | 0.812273 | 0.886982 | 1.498014 | 0.302381 |
| 2 | $1.5/\mathsf k_{\max}$ | 0.805966 | 0.872072 | 0.947559 | 0.243447 |
| 2 | $2/\mathsf k_{\max}$ | 0.799181 | 0.857668 | 0.894178 | 0.236282 |
| 2 | $3/\mathsf k_{\max}$ | 0.784590 | 0.830379 | 0.844562 | 0.229323 |
| 3 | $1/\mathsf k_{\max}$ | 0.718211 | 0.811381 | 1.353375 | 0.289472 |
| 3 | $1.5/\mathsf k_{\max}$ | 0.709789 | 0.788033 | 0.871499 | 0.233415 |
| 3 | $2/\mathsf k_{\max}$ | 0.700344 | 0.765929 | 0.803220 | 0.223488 |
| 3 | $3/\mathsf k_{\max}$ | 0.679402 | 0.725348 | 0.737488 | 0.213340 |
| 4 | $1/\mathsf k_{\max}$ | 0.642128 | 0.741851 | 1.171255 | 0.271164 |
| 4 | $1.5/\mathsf k_{\max}$ | 0.632027 | 0.711639 | 0.787990 | 0.221565 |
| 4 | $2/\mathsf k_{\max}$ | 0.620318 | 0.683601 | 0.715500 | 0.210070 |
| 4 | $3/\mathsf k_{\max}$ | 0.593950 | 0.633686 | 0.642502 | 0.197669 |

(Binding energies of the lowest state in units of the Rydberg energy; last column: the next state of the coupled
problem. Numbers of the Rust program. The Python program agrees with all 96 numbers to $6.1\times10^{-9}$ and exceeds none by
more than $2.9\times10^{-10}$; the Wolfram program agrees with the first two columns to $1.8\times10^{-9}$ and with the third to
$3.05\times10^{-9}$.)

**Reading the table.**

1. *In every row the pair of spin one is bound more strongly than the pair of spin zero, already without the tensor
   force, and the tensor force adds to it* (check K6). This is what Section 2.5 proved in general.
2. *How much the tensor force adds depends strongly on the radius of the hard core.* For $g_{\rm I}=1$ it adds 0.010 Rydberg
   energies for a core of three cutoff lengths, 0.021 for two, 0.039 for one and a half, and 0.375 for one.
3. *Below a certain radius of the core the forces of short range bind the pair by themselves.* With the zeugon
   switched off, a bound state of the pair of spin one appears when the hard core is smaller than

   | $g_{\rm I}$ | 0.5 | 1 | 1.5 | 2 | 3 | 4 |
   |:--|:--|:--|:--|:--|:--|:--|
   | critical radius of the core, in units of $1/\mathsf k_{\max}$ | 0.937 | 0.918 | 0.896 | 0.874 | 0.831 | 0.792 |

   (the dotted vertical lines of Figure 4). As the core shrinks towards this radius the binding energy of the table
   grows steeply, and for a smaller core the lowest state is no longer a pair held by the zeugon. With the zeugon
   switched on again, for $g_{\rm I}=1$:

   | radius of the hard core | $1/\mathsf k_{\max}$ | $0.9/\mathsf k_{\max}$ | $0.8/\mathsf k_{\max}$ | $0.7/\mathsf k_{\max}$ |
   |:--|:--|:--|:--|:--|
   | binding energy of the lowest state of spin one, in units of $\mathsf k_{\max}$ | $5.66\times10^{-5}$ | $2.51\times10^{-3}$ | $0.0462$ | $0.242$ |
   | the same in units of the mass $m_\star$ | $1.3\times10^{-4}$ | $0.0059$ | $0.108$ | $0.566$ |

   A change of the radius of the core from $1$ to $0.7$ cutoff lengths changes the binding energy four thousand times,
   and for the smallest core it is more than half of the mass of one particle. The treatment for slow particles
   cannot describe such a state, and the forces at distances of one cutoff length are not determined by the model in
   the form used here.

![Figure 4. The binding energy of a member (+) and a member (-) in units of the Rydberg energy, as a function of the radius of the hard core that stands for the cutoff of the model, for the gauge couplings 1 (left) and 2 (right): the pair of spin zero (solid), the pair of spin one with the central force only (dashed) and with the tensor force (dash-dotted). Dotted vertical line: the radius below which the forces of short range alone bind the pair of spin one. The pair of spin one lies above the pair of spin zero everywhere. Made by the program pair_bound.wls from a table of the Rust program pair_bound.](figures/fig_pair_spin.pdf)

**What can be said, and what cannot.** Within the forces of Section 2 it is established that, without orbital angular
momentum, the pair of spin one lies below the pair of spin zero. Its binding energy is not established: it lies above the lower bound of Section 6.1, and how far above depends
on the forces at distances of about one cutoff length. The computation that could settle it within the model uses
the momentum cutoff $\mathsf k_{\max}$ itself in place of a hard core, with the forces for particles of any speed; it was not
done here.

## 7. Many pairs at low density: what the three methods say

**The model.** The earlier documents of the project describe the superfluid by a pairing interaction with one
coupling. With a force that depends on the distance the coupling depends on the momenta. For slow particles (no
antiparticles) and for the pair of spin zero, with the operator $\hat P_{\vec k}=\hat c^{(-)}_{-\vec k,\downarrow}\hat c^{(+)}_{\vec k,\uparrow}-\hat c^{(-)}_{-\vec k,\uparrow}\hat c^{(+)}_{\vec k,\downarrow}$ that
removes a pair of spin zero,
$$\hat H=\sum_{\vec k,s,\pm}\xi^-_k\,\hat c^{(\pm)\dagger}_{\vec k,s}\hat c^{(\pm)}_{\vec k,s}-\frac{1}{\rm Vol}\sum_{\vec k,\vec k'}G_{\rm pair}(\vec k,\vec k')\,\hat P^\dagger_{\vec k}\hat P_{\vec k'},\qquad \xi^-_k=\epsilon_k-\mu_{\rm N}\approx m_\star+\frac{k^2}{2m_\star}-\mu_{\rm N},$$
and $2G_{\rm pair}(\vec k,\vec k')$ is minus the potential energy of the state of spin zero as a function of the momentum
$\vec k-\vec k'$ transferred (the first formula of Section 2.3 with $\mathsf q=\vert\vec k-\vec k'\vert$; the factor 2 is the convention that a contact
potential $V_{\rm c}$ counts as the coupling $-V_{\rm c}/2$). In the mean field every pair feels the *pair field*
$$\Delta_k=\int_{k'}G_{\rm pair}(\vec k,\vec k')\,\chi_{k'},\qquad\chi_k=\frac{\Delta_k}{E^-_k},\qquad E^-_k=\sqrt{(\xi^-_k)^2+\Delta_k^2},\qquad n_{\rm N}=2\int_k\Big(1-\frac{\xi^-_k}{E^-_k}\Big),$$
where $\chi_k$ is the *pair amplitude* and $E^-_k$ the energy of a quasi-particle. The first equation is the *gap equation*;
the last gives the density.

**The three methods**, for a pair field that depends on the momentum:

* *Hubbard and Stratonovich (HS):* the pair field is an auxiliary field, and its effective potential is
  $V^{\rm HS}_{\rm eff}=\int_k\int_{k'}\Delta_k\,[G_{\rm pair}^{-1}](\vec k,\vec k')\,\Delta_{k'}-2\int_k(E^-_k-\vert\xi^-_k\vert)$, where $G_{\rm pair}^{-1}$ is the inverse of the coupling as
  an operator on functions of the momentum. It is stationary where the gap equation holds. (The coupling used here
  attracts at large and repels at short distance; where it repels, the auxiliary field is integrated along the
  imaginary direction, and the stationary point is the same.)
* *Cornwall, Jackiw and Tomboulis (CJT):* the effective action is a functional of the propagator of the fermions. For a
  trial propagator with the pair field $\Delta_k$ it is minus the volume of space-time times the energy density
  $V^{\rm CJT}_{\rm eff}=2\int_k\big[\xi^-_k(1-\xi^-_k/E^-_k)-(\xi^-_k-\vert\xi^-_k\vert)\big]-\int_k\int_{k'}\chi_k\,G_{\rm pair}(\vec k,\vec k')\,\chi_{k'}$, which is stationary where
  the gap equation holds.
* *Kohn and Sham (KS):* the density $n_{\rm N}$ is held fixed, and the gap equation is solved together with the equation
  for the density, which fixes the chemical potential $\mu_{\rm KS}$.

**Low density.** Let the chemical potential lie below the mass, $\mu_{\rm N}<m_\star$. Then $\xi^-_k>0$ for every momentum: without
pairs there would be no particles at all. For a small pair field (check U6)
$$\chi_k=\frac{\Delta_k}{\xi^-_k},\qquad 1-\frac{\xi^-_k}{E^-_k}=\frac{\chi_k^2}{2},\qquad n_{\rm N}=\int_k\chi_k^2 ,$$
and the gap equation, $\xi^-_k\chi_k=\int_{k'}G_{\rm pair}\chi_{k'}$, reads
$$\Big[\frac{k^2}{m_\star}+2(m_\star-\mu_{\rm N})\Big]\chi_k=2\int_{k'}G_{\rm pair}(\vec k,\vec k')\,\chi_{k'} .$$
**This is the equation of Schroedinger of Section 3, written for the momenta:** $k^2/m_\star$ is the kinetic energy of the
relative motion, the right side is minus the potential energy acting on the wave function $\chi_k$, and the energy
is $-2(m_\star-\mu_{\rm N})$. It has a solution that is not zero only if $2(m_\star-\mu_{\rm N})$ is one of the binding energies of the
pair. So, in the limit of low density:

| | what each method gives |
|:--|:--|
| HS | the point of $V^{\rm HS}_{\rm eff}$ at which the pair field vanishes stops being a minimum, and the potential acquires its hat shape, when the chemical potential reaches $\mu_{\rm N}=m_\star-\tfrac12E_{\rm b}$ |
| CJT | $V^{\rm CJT}_{\rm eff}=\tfrac12n_{\rm N}\,[\,(\text{energy of the relative motion in the state }\chi_k)+2(m_\star-\mu_{\rm N})\,]$; the lowest energy of the relative motion is $-E_{\rm b}$, reached for the wave function of the lowest state of the pair. This is the variational method for one pair |
| KS | at a fixed small density the chemical potential is $\mu_{\rm KS}=m_\star-\tfrac12E_{\rm b}$, and the equation for the density, $n_{\rm N}=\int_k\chi_k^2$, fixes the size of the wave function |

and, from any of the three:

* **The ground state of the model** is a condensate of bound pairs, all in the lowest state of Sections 3 to 5. Its
  energy density is $n_{\rm N}m_\star-\tfrac12n_{\rm N}E_{\rm b}$: each pair has the energy $2m_\star-E_{\rm b}$. The pair field is
  $\Delta_k=(\tfrac{k^2}{2m_\star}+\tfrac12E_{\rm b})\chi_k$; it is proportional to $\sqrt{n_{\rm N}}$ and vanishes with the density.
* **The gap.** The energy of a quasi-particle is $E^-_k=\tfrac{k^2}{2m_\star}+\tfrac12E_{\rm b}$ up to terms that vanish with the
  density. Its smallest value, the gap, is $\tfrac12E_{\rm b}$, at $k=0$. In this regime the gap is not the size of the pair
  field: it is half the binding energy, and it stays when the density goes to zero.
* **The first excited states.** To break one pair into two free dark spinors at rest costs twice the gap, $E_{\rm b}$.
  Below that lie the excited states of a single pair: when the pairs do not overlap, each is a system of two
  particles with the bound states of Section 4, and to lift one pair into its next state without orbital angular
  momentum costs $E_{\rm b}-E'_{\rm b}$ (the linear gap equation above has one solution for each bound state of the pair). The
  states of a pair with orbital angular momentum were not computed; for the zeugon alone the lowest of them has the
  same binding energy $\tfrac14E_{\rm Ry}$ as the next state without orbital angular momentum. Below all of these lies the
  sound wave of the condensate, which costs as little energy as one likes at long wavelength.

| $g_{\rm I}$ | $\mu_{\rm N}$ at which pairs appear | gap $\tfrac12E_{\rm b}$ | energy to excite one pair, $E_{\rm b}-E'_{\rm b}$ | energy to break one pair, $E_{\rm b}$ |
|:--|:--|:--|:--|:--|
| 0.5 | $0.428343998$ | $1.290\times10^{-6}$ | $1.932\times10^{-6}$ | $2.580\times10^{-6}$ |
| 1 | $0.428325734$ | $1.955\times10^{-5}$ | $2.915\times10^{-5}$ | $3.911\times10^{-5}$ |
| 1.5 | $0.428252333$ | $9.295\times10^{-5}$ | $1.376\times10^{-4}$ | $1.859\times10^{-4}$ |
| 2 | $0.428069783$ | $2.755\times10^{-4}$ | $4.045\times10^{-4}$ | $5.510\times10^{-4}$ |

(The pair of spin zero. Units of $\mathsf k_{\max}$; $E_{\rm b}$ and the chemical potential with the hard core of Section 5; the gap is
half of the last column; the energy to excite one pair is the difference of the two binding energies of the table
of Section 4, without the hard core.)

**This is the ground state of the pairing model, and the pairing model contains the pair of spin zero only.** The
steps above do not use the spin of the pair except through the pair operator. For a pair field of spin one (three
components, each with a part of orbital angular momentum two) the same steps lead to the two coupled equations of
Section 3; this was not written out. Because the pair of spin one is bound more strongly (Section 6), a dilute gas
of pairs of spin zero is not the state of lowest energy of the dark spinors: the conservation laws allow two pairs of
spin zero to become two pairs of spin one (two spins one can add up to zero, and both kinds of pair carry no charge
of the zeugon), and energy is set free. How fast this happens was not computed. In a condensate of pairs of spin one the gap would be half the binding
energy of that pair, which Section 6 leaves open.

**The condition for "low density".** The pairs must not overlap: $n_{\rm N}r_{\rm B}^3$ must be small compared with one. What
happens at the next order in the density (the force between two pairs; the exchange of fermions between them) is not
computed here.

## 8. Where the benchmark of the project stands

The superfluid of the earlier documents of the project is computed at the chemical potential $\mu_{\rm N}=0.6\,\mathsf k_{\max}$, where
an unpaired gas has the Fermi momentum $\mathsf k_{\rm F}=0.420143\,\mathsf k_{\max}$ and the density $2\mathsf k_{\rm F}^3/(3\pi^2)=5.0096\times10^{-3}\,\mathsf k_{\max}^3$. In the
units of the pair:

| $g_{\rm I}$ | density of the benchmark $\times\,r_{\rm B}^3$ | $\mathsf k_{\rm F}r_{\rm B}$ at the benchmark | density $2/r_{\rm B}^3$ at which one pair fills the volume $r_{\rm B}^3$ | Fermi momentum of an unpaired gas of that density |
|:--|:--|:--|:--|:--|
| 0.5 | $4.14\times10^{6}$ | 394 | $2.42\times10^{-9}$ | $0.0033$ |
| 1 | $6.48\times10^{4}$ | 98.6 | $1.55\times10^{-7}$ | $0.0132$ |
| 1.5 | $5.69\times10^{3}$ | 43.8 | $1.76\times10^{-6}$ | $0.0297$ |
| 2 | $1.01\times10^{3}$ | 24.7 | $9.90\times10^{-6}$ | $0.0527$ |
| 3 | $88.8$ | 11.0 | $1.13\times10^{-4}$ | $0.119$ |
| 4 | $15.8$ | 6.16 | $6.34\times10^{-4}$ | $0.211$ |

At the benchmark density there are between sixteen and four million dark spinors in the volume $r_{\rm B}^3$ of one pair. The
bound pairs of this document do not exist there as separate objects, the particles are fast, and the forces of
Section 2 in their form for slow particles do not apply. The regime of this document is reached at densities several
powers of ten below the benchmark.

## 9. Worked example: the two pairs for the gauge coupling one

For $g_{\rm I}=1$: $\alpha_{\mathcal Z}=1/(16\pi)=0.019894$; $r_{\rm B}=234.696/\mathsf k_{\max}$; $E_{\rm Ry}=4.2383\times10^{-5}\,\mathsf k_{\max}$; the heavy bosons have the
mass $0.068352\,\mathsf k_{\max}$, and $m_{\mathcal Y}r_{\rm B}=16.042$.

*Spin zero.* The force changes from repulsion to attraction at the distance $1.38/m_{\mathcal Y}=0.0860\,r_{\rm B}$. The lowest state has
the binding energy $0.928625\,E_{\rm Ry}=3.9358\times10^{-5}\,\mathsf k_{\max}$ (with the zeugon alone it would be $E_{\rm Ry}$), and with the contact terms
$0.922702\,E_{\rm Ry}=3.9107\times10^{-5}\,\mathsf k_{\max}$. The mean distance of the two members is $1.6151\,r_{\rm B}=379.06/\mathsf k_{\max}$, that is, $25.9$ times
the range $1/m_{\mathcal Y}$ of the heavy bosons, and the probability of finding them inside the repulsive region is $3.6\times10^{-4}$.
In a dilute gas of such pairs the chemical potential is $m_\star-\tfrac12E_{\rm b}=0.428325734\,\mathsf k_{\max}$; the gap is
$\tfrac12E_{\rm b}=1.955\times10^{-5}\,\mathsf k_{\max}$; to lift one pair into its next state costs $0.687781\,E_{\rm Ry}=2.915\times10^{-5}\,\mathsf k_{\max}$, and to break it
$3.911\times10^{-5}\,\mathsf k_{\max}$. "Dilute" means a density well below $2/r_{\rm B}^3=1.55\times10^{-7}\,\mathsf k_{\max}^3$; the benchmark of the project is
$6.5\times10^{4}$ times $1/r_{\rm B}^3$.

*Spin one.* With the central force alone the binding energy is $0.971744\,E_{\rm Ry}$, and $0.969772\,E_{\rm Ry}$ with its contact
terms: $0.047\,E_{\rm Ry}=2.0\times10^{-6}\,\mathsf k_{\max}$ more than the pair of spin zero. The mean distance is $1.5434\,r_{\rm B}$, smaller than that of
the pair of spin zero. With the tensor force and a hard core of two cutoff lengths the binding energy is
$0.970234\,E_{\rm Ry}$, where the pair of spin zero with the same core has $0.916002\,E_{\rm Ry}$; with a hard core of one cutoff
length it is $1.335574\,E_{\rm Ry}$ against $0.922560\,E_{\rm Ry}$; and with a core smaller than $0.918/\mathsf k_{\max}$ the pair of spin one is
bound by the forces of short range alone.

## 10. What is established here, and what is not

**Established by exact computation.** The forces of Section 2 in all four spin states of a member $(+)$ and a member
$(-)$ and between two like members (checks F1 to F8 and W1 to W10, with numerical programs that confirm them: for
moving particles 480 numbers agree between three programs to $3.2\times10^{-13}$). That the heavy bosons repel the pair of spin
zero more than the pair of spin one for every mixing angle (check U8). The equations of the pair in its units, the
hydrogen limit, the first order in the repulsion, the solution with a hard core, the sum of the repeated contact
scatterings, the expansions for low density, the Fourier transform of the potential energy, the two coupled
equations of the pair of spin one (checks U1 to U9).

**Established by an argument given in the text.** That, among the states without orbital angular momentum, the lowest
state of a member $(+)$ and a member $(-)$ has spin one (Section 2.5), within the forces of Section 2.

**Established by three agreeing numerical programs.** The binding energies of the pair of spin zero for six gauge
couplings, with and without its hard core; those of the pair of spin one with the central force only; and those of
both pairs with a common hard core of four radii, the pair of spin one with and without the tensor force (agreement
to $6.1\times10^{-9}$).

**Assumed.** That the two particles are slow (good for the small couplings). That the heavy bosons have a mass that
does not depend on the momentum, and the static field of a massive vector boson (the mass of the heavy bosons comes
from a composite order parameter and is itself an estimate of the project). That the gauge coupling of dark fermion
number is zero. Zero temperature. For Section 7: the mean field, and a pairing model that contains the pair of spin
zero only.

**Estimates, not results.** The effect of the contact terms (Section 5): they are replaced by a hard core whose radius
depends on the treatment of fast particles (two values are given). That two like members have no bound state. The
binding energy of the pair of spin one beyond its lower bound (Section 6.2): it depends on the radius of the hard
core that stands for the cutoff. The last two rows of the tables ($g_{\rm I}=3$ and $4$).

**Not done.** The two-body problem with the momentum cutoff of the model itself and with the forces for particles of
any speed, which could settle the binding energy of the pair of spin one. What the repeated action of the term of
fourth order adds to the forces (the exchange of the collective modes of the first breaking between two dark
spinors): its part without a spin matrix is an attraction of short range in every state, which does not change the
order of the two spin states but changes the contact terms, and could change the statement about two like members.
The condensate of pairs of spin one: its order parameter is a vector, and its ground state, gap and excited states
were not worked out. The forces between two pairs, and with them: whether a dilute gas of pairs is stable, whether
two pairs bind to a larger object, the rate at which pairs of spin zero turn into pairs of spin one, and the next
order in the density. Whether dense drops of dark spinors have a lower energy for each particle than separate
pairs. The temperature at which the pairs condense. The passage from this regime to high density. The states with
orbital angular momentum, of which one (spin one, orbital angular momentum one, total angular momentum zero) has a
tensor force that attracts twice as strongly as the one of Section 6.2 and may lie lower for a small hard core
(Section 2.5).

## 11. How the results of this document were obtained

| item | value |
|:--|:--|
| programs | seven programs, printed in full in Appendix A. For the forces: `check_pair_forces.wls` (Wolfram Language, exact checks F1 to F8, pairs of spin zero); `check_pair_spin1.wls` (Wolfram Language, exact checks W1 to W10, all four spin states); `pair_spin1` (Rust, explicit spinors, checks H1 to H3); `pair_spin1.py` (Python, fermion operators, checks J1 to J3). For the bound pairs: `pair_bound` (Rust: the recurrence of Numerov, checks K1 to K6, all tables); `pair_bound.py` (Python: the variational method, checks V1 to V6); `pair_bound.wls` (Wolfram Language: exact checks U1 to U9, the solver IDA, the four figures) |
| the formulas of Section 2 | checks F1, F5 to F8, W3 to W8, W10, U7 and U8. The static field of a massive vector boson, Coulomb's law and Newton's law are taken from the literature. The contact term of torsion is a result of the project's computation of the coupling of the dark spinor to gravitation; its checks are not repeated here, and it enters no number of this document except the comparison at the end of Section 2.5 |
| the argument of Section 2.5 | given in the text; it uses the forces of Section 2 and the variational method; check K6 confirms it in every case that was computed |
| the numbers of Sections 1 to 6, 8 and 9 | the output of the Rust program `pair_bound`; the benchmark values of Section 1 are read by it from the table of the first breaking of the project. The numbers $37.70$, $70.37$ and $16.80$ of Sections 2.5 and 6.2 are $12\pi$, the difference of the two printed contact terms $105.5616-35.1872$, and twice the printed coefficient $8.4003$; the differences of binding energies quoted in the text are differences of numbers of the tables; the ratio $9.2\times10^{-5}$ of Section 4 is the printed binding energy divided by the printed mass; in the small table of Section 6.2 the entry for the core $1/\mathsf k_{\max}$ is the printed binding energy $5.6606\times10^{-5}$ and its ratio to the mass, and the other entries are printed by the program |
| the agreement of the three programs | the outputs of the Python and of the Wolfram program, which compare themselves with the tables of the Rust program |
| the table of Section 7 | the output of the Rust program: the chemical potential and the binding energy with the hard core; the gap is half of that binding energy (arithmetic); the energy to excite one pair is printed by the program |
| derived by hand in the text | the passage from the gap equation to the equation of the pair (Section 7), with the expansions of check U6; the reading of the three methods at low density |
| how the pair of spin one came into this document | it was not in the first draft. That draft treated the pair of spin zero only and said, as the earlier documents of the project did, that at low density the zeugon selects the pair of the project. While the draft was checked against the outputs of the programs, at the passage on the first excited states, the states of two particles were gone through by orbital angular momentum and by spin; the state of spin one without orbital angular momentum had never been examined. Its forces were then computed by three programs and its binding energy by three programs. The false sentence of the earlier documents was corrected in them, and a provenance note of the project records the fault |
| errors on the way | the first form of the Rust program used a uniform grid in the distance. Its eigenvalues without the hard core were right, but (i) the mean distance came out as 39 Bohr radii because the diverging tail of the numerical solution was not cut off correctly, and (ii) for a small hard core the series that starts the recurrence did not converge. Both were seen at once (the hydrogen value of the mean distance is 1.5; the accuracy check K3 failed), and the program was rewritten with the logarithmic grid; check U4 compares its hard-core result with an exact solution. The first form of the Python program used basis functions that fall off as slowly as the wave function; for $g_{\rm I}=0.5$ its binding energy was still $1.5\times10^{-7}$ too low with 48 functions, which the comparison with the Rust program showed; the basis now falls off faster. For the two coupled states that basis was tried and given up: with 64 functions the binding energy was still 0.005 too low for $g_{\rm I}=0.5$, because the tensor force acts at distances a thousand times smaller than the pair; the piecewise cubic functions took its place. The first form of the Wolfram program asked the solver IDA for more accuracy than it can deliver; it failed for some trial energies and returned wrong eigenvalues in six of eighteen cases, which the comparison with the Rust program showed; the tolerances were changed, a short list of tolerances is now tried in turn, and the program stops if the solver does not reach the matching radius. For the two coupled states the first form of the Wolfram program followed two solutions outward over the whole distance; they became almost parallel, the kernel reported a badly conditioned matrix, and two eigenvalues differed from those of the Rust program by $3.4\times10^{-4}$ and $1.1\times10^{-5}$; the solutions are now made orthogonal after each of fourteen pieces of the way. In the Rust program the count of the bound states of the coupled problem gave nonsense for trial binding energies of a thousand Rydberg energies and more (needed only below the critical radius of the core), because far outside the step of the recurrence was then too large; the count now ends where that happens, and the values of the tables did not change. A first form of the check W5 demanded that the space factor of the heavy bosons vanish between the state of spin zero and the states of spin one; it does not vanish but is antisymmetric in its two indices and drops out of the force; the check failed and was restated. A first form of the check H2 used particles of the small momentum 0.00001 instead of particles at rest; a force that is linear in the momentum and couples spin zero to spin one made it fail by $4.6\times10^{-5}$; the check now uses particles exactly at rest |
| a message in the output of the Wolfram program | the line "RegisterFormat::interr ... ImageMetadataTools could not be installed" is printed by the Wolfram kernel when it writes the image files; the files are written, and the four figures were looked at |
| written by | the assistant of PROJECT gq (an artificial-intelligence model), for Patrick Lee Nash, Ph.D.; 5 December 2026 |

**References** (for credit; nothing in this document depends on the reader consulting them; none was opened during this
work, and what is said about them is from the assistant's knowledge of the literature). E. Schroedinger, Ann. Phys.
(Leipzig) 79, 361 (1926) (the equation and the hydrogen atom). B. V. Numerov, Mon. Not. R. Astron. Soc. 84, 592 (1924)
(the recurrence). B. R. Johnson, J. Chem. Phys. 69, 4678 (1978) (its form for coupled equations, with the count of the
bound states). W. Ritz, J. Reine Angew. Math. 135, 1 (1909) (the variational method). W. Rarita and J. Schwinger, Phys.
Rev. 59, 436 (1941) (the tensor force and the deuteron). L. D. Landau and E. M. Lifshitz, *Quantum Mechanics*, 3rd edition
(Pergamon, 1977), Section 35 (a particle in a field that attracts more strongly than the inverse square of the
distance). A. J. Leggett, in *Modern Trends in the Theory of Condensed Matter* (Springer, 1980), p. 13, and P. Nozieres
and S. Schmitt-Rink, J. Low Temp. Phys. 59, 195 (1985) (the passage from a condensate of bound pairs to a superfluid of
the Bardeen-Cooper-Schrieffer kind). C. Comte and P. Nozieres, J. Phys. (Paris) 43, 1069 (1982) (the same for particles
that attract each other with Coulomb's law). A. C. Hindmarsh et al., ACM Trans. Math. Softw. 31, 363 (2005) (the solver
IDA).

## Appendix A. The programs of this document: complete source code, how to run them, and their complete output

Every number and every check quoted in this document was produced by one of the seven programs printed here. Each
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

Commands, given from the top folder of the repository (each Rust program before the Python and the Wolfram program
of the same name, which read its tables):

```
code/scripts/wolfram_run.sh code/wolfram/check_pair_forces.wls
cd code/rust/pair_spin1 && cargo run --release && cd ../../..
python3 code/python/pair_spin1.py
code/scripts/wolfram_run.sh code/wolfram/check_pair_spin1.wls
cd code/rust/pair_bound && cargo run --release && cd ../../..
python3 code/python/pair_bound.py
code/scripts/wolfram_run.sh code/wolfram/pair_bound.wls
```

A Wolfram program of the project is started only through the script `wolfram_run.sh`, which names the two
applications WolframScript and Wolfram of the folder `/Applications` by their full paths and limits the run to 360
seconds:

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

### A.2 The forces in the pairs of spin zero: the Wolfram program `check_pair_forces.wls` (checks F1 to F8)

Exact algebra with symbols: the pair states are written with the projectors on particle states, the isospin index is
carried through, and the direct and the exchange term of two identical fermions are formed explicitly.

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
started (UTC)   2026-12-05T12:18:16Z
run time        2 s   (limit of the project: 360 s)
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

### A.3 The forces in all four spin states of a member (+) and a member (-): three programs

**The Wolfram program `check_pair_spin1.wls` (checks W1 to W10).** Exact algebra, as in A.2, for the state of spin zero
and the three states of spin one; check W9 compares numbers for moving particles with the Rust program.

<!-- GQ:FILE code/wolfram/check_pair_spin1.wls -->
File `code/wolfram/check_pair_spin1.wls`:

```
lines    298
bytes    24362
sha256   0fb93a59cf151bc36cbc24beef57da62592c2a7ad5be25ce21ec5bd4fd8e574d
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
   symmetry breaking.  Exact (symbolic) algebra, checks W1 to W8 and W10; and
   one numerical comparison with the Rust program pair_spin1 for moving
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
started (UTC)   2026-12-05T12:18:19Z
run time        9 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    13
output sha256   dbc4b9fe9293c2973016cf845c7e91682eba639186b9ad308c51e76e0910abc8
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
written reports/pair/spin1_checks_wolfram.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

**The Rust program `pair_spin1` (checks H1 to H3).** Numbers with explicit spinors and two-particle states.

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
started (UTC)   2026-12-05T12:18:19Z
run time        0 s   (limit of the project: 360 s)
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

**The Python program `pair_spin1.py` (checks J1 to J3).** Numbers from the anticommutation rules of the fermion
operators alone.

<!-- GQ:FILE code/python/pair_spin1.py -->
File `code/python/pair_spin1.py`:

```
lines    354
bytes    16411
sha256   b1b6996e29950cfd662684187a6f6cce72163afa1b1359c81df2bcded910ecb5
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


def pair_state(modes: list[Mode], place: int, n: int, m: float) -> State:
    """|p; n>: the member (+) at the place `place` (momentum p), the member (-) at the place place+1 (momentum -p)."""
    first = [i for i, md in enumerate(modes) if md.place == place and md.member == 0]
    second = [i for i, md in enumerate(modes) if md.place == place + 1 and md.member == 1]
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
    cases: list[tuple[Vec3, Vec3]] = [((0.1, -0.2, 0.3), (0.25, 0.15, -0.1)), ((0.0, 0.0, 0.4), (0.4, 0.0, 0.0)), ((0.3, 0.4, 0.5), (-0.6, 0.2, 0.7))]
    shown: list[str] = []
    if rust_path.exists():
        rust = read_table(rust_path)
        m, c, s = rust["m_star"], rust["cosine of the mixing angle, m_ds/m_star"], rust["sine of the mixing angle, upsilon_star/m_star"]
        dev3 = 0.0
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
                        rows.append((f"{tag} {qn} re", f"{x.real:.12e}"))
                        rows.append((f"{tag} {qn} im", f"{x.imag:.12e}"))
            shown.append(f"case {ic + 1}: k = {k}, q = {q}")
            for n in range(4):
                shown.append(f"   <{n}|{n}>: vds {f.vds[n][n].real:16.12f}  zrho {f.zrho[n][n].real:16.12f}  yt {f.yt[n][n].real:16.12f}")
    else:
        print("the table of the Rust program is not there: run the Rust program pair_spin1 first")

    record("J1", "the four pair states are orthonormal (at rest and for moving particles)", dev1, 1e-12)
    record("J2", "particles at rest: V_ds -s^2 and zeugon -1/4 in all four spin states; heavy bosons T = +c^2/2 (spin zero), -c^2/2 (spin one), S_ij as in check W5", dev2, 1e-12)
    record("J3", "moving particles, benchmark, three pairs of momenta, 4x4 spin states, five quantities: difference from the Rust program", dev3, 1e-10)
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
started (UTC)   2026-12-05T12:18:19Z
run time        0 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    24
output sha256   bf8588437f18fb5dff4204753c899997d69f4a05492d7b62bd1841d5fdf657b8
```

Complete output of this execution (standard output and error output):

~~~~
PART 1. Checks
J1   verified  largest deviation  1.11e-15   the four pair states are orthonormal (at rest and for moving particles)
J2   verified  largest deviation  8.88e-16   particles at rest: V_ds -s^2 and zeugon -1/4 in all four spin states; heavy bosons T = +c^2/2 (spin zero), -c^2/2 (spin one), S_ij as in check W5
J3   verified  largest deviation  3.20e-13   moving particles, benchmark, three pairs of momenta, 4x4 spin states, five quantities: difference from the Rust program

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

### A.4 The bound pairs by the recurrence of Numerov: the Rust program `pair_bound` (checks K1 to K6)

<!-- GQ:FILE code/rust/pair_bound/Cargo.toml -->
File `code/rust/pair_bound/Cargo.toml`:

```
lines    17
bytes    562
sha256   3c6e8cf11a93cfa9a3491fcfcd7d78274020d0bc5aa93b47f2c5c12598481131
```

~~~~
# PROJECT gq: the pair of two dark spinors as a bound state (low density):
# the Schroedinger equation of the relative motion with the attraction of the
# zeugon and the repulsion of the heavy bosons, solved by Numerov's three-term
# recurrence with bisection on the number of nodes.
# The program uses the Rust standard library only (no dependency).
[package]
name = "pair_bound"
version = "1.0.0"
edition = "2021"

[dependencies]

[profile.release]
opt-level = 3

# its own workspace, so that cargo does not search the folders above the repository
[workspace]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/rust/pair_bound/src/main.rs -->
File `code/rust/pair_bound/src/main.rs`:

```
lines    860
bytes    47906
sha256   8f8b4dbda1bb5595c6bef0900c252faba0824dc9d2e70d789e36fcd23fedf161
```

~~~~
//! pair_bound -- PROJECT gq: one member (+) and one member (-) of the dark spinor as a bound state
//! of two slow particles held together by the zeugon, in the state of spin zero (the pair of the
//! project) and in the state of spin one.
//!
//! THE FORCES (checks F7, F8 of the Wolfram program check_pair_forces.wls and W3 to W8 of
//! check_pair_spin1.wls; the gauge coupling g_N of dark fermion number is set to zero).  At the distance r,
//! without orbital angular momentum:
//!     spin zero:  V(r) = -(alpha_Z/r) [1 - gamma_0 exp(-m_Y r)] + V_c0 delta^3(r),
//!                 gamma_0 = 2 (1 + sin^2 theta_star),          V_c0 = 1/(2 f^2) - G_P sin^2 theta_star ;
//!     spin one:   V(r) = -(alpha_Z/r) [1 - gamma_1 exp(-m_Y r)] + V_c1 delta^3(r) + (tensor force),
//!                 gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star,   V_c1 = 1/(6 f^2) - G_P sin^2 theta_star ;
//!     alpha_Z = g_I^2/(16 pi): the attraction of the zeugon is the same in both; the repulsion of the two heavy
//!     bosons of mass m_Y and their contact term are about three times weaker for spin one.
//!     The tensor force acts in the states of spin one only.  It is  V_T(r) Ten  with the tensor operator
//!     Ten = 3 (sigma1.n)(sigma2.n) - sigma1.sigma2  (n: the direction from one particle to the other) and
//!         V_T(r) = -(2/3) sin^2 theta_star (alpha_Z/r) (1 + 3/(m_Y r) + 3/(m_Y r)^2) exp(-m_Y r) ;
//!     it couples the state without orbital angular momentum (radial function u) to the state with orbital
//!     angular momentum two (radial function w), with the matrix {{0, sqrt8}, {sqrt8, -2}} (check W8).
//! With the reduced mass m_star/2 the Schroedinger equation of the relative motion is
//!     -(1/m_star) Laplace psi + V psi = -E_b psi      (E_b > 0: the binding energy).
//! UNITS OF THE PAIR.  Length: the Bohr radius r_B = 2/(alpha_Z m_star) = 32 pi/(g_I^2 m_star);
//! energy: the Rydberg energy E_Ry = alpha_Z^2 m_star/4 = 1/(m_star r_B^2).  With rho = r/r_B,
//! eps = E_b/E_Ry, sigma = m_Y r_B = 32 pi (m_Y/g_I)/(g_I m_star), and without the contact terms:
//!     one state:   u'' = [ -(2/rho)(1 - gamma exp(-sigma rho)) + eps ] u,     u(0) = 0,  u -> 0 at infinity;
//!     spin one with the tensor force, v_C = -(2/rho)(1 - gamma_1 exp(-sigma rho)),
//!                  v_T = -(4/3) sin^2 theta_star (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho):
//!         u'' = [ v_C + eps ] u + sqrt8 v_T w ,
//!         w'' = [ 6/rho^2 + v_C - 2 v_T + eps ] w + sqrt8 v_T u .
//! For gamma = 0 the first is the hydrogen problem: eps = 1 for the ground state and 1/4 for the next state.
//!
//! THE CONTACT TERMS (an estimate).  A force of zero range acts on slow particles only through its
//! scattering length.  For the contact potential V_c delta^3(r), cut off at the momentum k_max = 1 and
//! with the kinetic energy q^2/m_star of the relative motion, the sum of all repeated scatterings gives
//!     r_c = (m_star V_c/(4 pi)) / (1 + m_star V_c k_max/(2 pi^2)) ;
//! a second value is computed with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star) in its place, to show
//! how much the estimate depends on the treatment of the fast particles.  A positive scattering length r_c
//! acts like a hard core of that radius: the boundary condition u(0) = 0 is replaced by u(r_c/r_B) = 0.
//! THE TENSOR FORCE AND THE HARD CORE.  At distances below 1/m_Y the tensor force grows like 1/r^3:
//! V_T -> -[1/(2 f^2)]/(4 pi r^3), the same for every g_I.  A force that attracts like 1/r^3 has no lowest
//! state unless something stops it at short distance; in the model that is the momentum cutoff k_max.  Here a
//! hard core of a chosen radius (1, 1.5, 2 and 3 times 1/k_max) stands for it, in both spin states alike, and
//! the result is shown as a function of that radius: it is an estimate, and it depends on the radius.
//! TWO LIKE MEMBERS (for comparison).  Their potential energy is +alpha_Z/r - G_P sin^2 theta_star delta^3(r):
//! the zeugon repels them at every distance, the heavy bosons do not act between them (check F6), and the
//! potential attracts at contact.  A contact attraction of the strength V binds two particles only if
//! 1 + m_star V k_max/(2 pi^2) < 0, that is, if |V| > 2 pi^2/(m_star k_max); the program prints both numbers.
//!
//! METHOD, ONE STATE.  The radius is written rho = exp(t) and the function w(t) = u(rho)/sqrt(rho) is used; then
//!     d^2 w/dt^2 = Q(t) w,      Q = rho^2 F(rho) + 1/4,      F = -(2/rho)(1 - gamma exp(-sigma rho)) + eps,
//! an equation without a singular point.  It is solved by Numerov's three-term recurrence on a uniform
//! grid in t of step dt,
//!     w[n+1] (1 - dt^2 Q[n+1]/12) = 2 w[n] (1 + 5 dt^2 Q[n]/12) - w[n-1] (1 - dt^2 Q[n-1]/12),
//! started at rho = 1e-8 from the power series of the regular solution (or at the hard core, where w = 0).
//! For a trial value of eps the solution is followed outward and its nodes are counted; the eigenvalue
//! number n (0: the ground state) is the value of eps at which the count changes from n to n+1, found by
//! bisection.  Every eigenvalue is computed with the steps dt, dt/2 and dt/4 (dt = 0.004) and extrapolated
//! (the error of the recurrence is of the order dt^4), and once more with a larger outer radius.
//! METHOD, TWO COUPLED STATES.  The same recurrence for the pair y = (u, w)/sqrt(rho), where Q is a symmetric
//! 2x2 matrix, in the form of Johnson: with T[n] = dt^2 Q[n]/12 and F[n] = (1 - T[n]) y[n] for two independent
//! solutions that vanish at the hard core (F is then a 2x2 matrix), the ratio R[n] = F[n+1] F[n]^-1 obeys
//!     R[n] = U[n] - R[n-1]^-1 ,      U[n] = 12 (1 - T[n])^-1 - 10 ,      R[1] = U[1] ,
//! and R[n] is a symmetric matrix.  The number of states that are bound more strongly than the trial value eps
//! is the number of negative eigenvalues of all the R[n] together (for one state: the number of nodes).
//! No Runge-Kutta method is used.
//!
//! CHECKS printed by the program:
//!   K1  gamma = 0 (hydrogen): eps = 1 and 1/4
//!   K2  a weak heavy-boson term (gamma = 0.01): eps = 1 - 8 gamma/(2 + sigma)^2 to first order
//!   K3  the two extrapolated values of every eigenvalue differ by less than 2e-9, and a larger outer radius
//!       changes no eigenvalue by more than 2e-9
//!   K4  a small hard core in the hydrogen problem: eps = 1 - 4 (r_c/r_B) to first order
//!   K5  the program for two coupled states, with the tensor force switched off, gives the same eigenvalues as
//!       the program for one state (to 2e-9), and it finds the state with orbital angular momentum two of the
//!       hydrogen problem at eps = 1/9
//!   K6  for every gauge coupling and every radius of the hard core the pair of spin one is bound more
//!       strongly than the pair of spin zero, already without the tensor force; and the tensor force
//!       increases its binding energy further (as the variational principle demands)
//!
//! RUN (from the folder code/rust/pair_bound):  cargo run --release
//! OUTPUT: reports/pair/bound_rust.tsv (quantity, value), reports/pair/bound_table_rust.tsv (one row for each
//! gauge coupling), reports/pair/bound_scan_rust.tsv (the binding energy as a function of sigma),
//! reports/pair/bound_wave_rust.tsv (potential and radial function for the figure),
//! reports/pair/bound_spin_rust.tsv (spin zero and spin one for each gauge coupling and each radius of the core),
//! reports/pair/bound_spin1_central_rust.tsv (spin one with the central force only, one row for each gauge coupling),
//! reports/pair/bound_core_scan_rust.tsv (the binding energies as functions of the radius of the hard core, for a figure).
//! The program uses the Rust standard library only.

use std::fs;
use std::io::Write;

const PI: f64 = std::f64::consts::PI;

/// The problem: strength gamma and inverse range sigma of the heavy-boson term, radius of the hard core.
#[derive(Clone, Copy)]
struct Problem {
    gamma: f64,
    sigma: f64,
    core: f64,
}
impl Problem {
    /// the potential in units of the Rydberg energy: -(2/rho)(1 - gamma exp(-sigma rho))
    fn pot(&self, rho: f64) -> f64 {
        -(2.0 / rho) * (1.0 - self.gamma * (-self.sigma * rho).exp())
    }
    /// its derivative with respect to rho
    fn dpot(&self, rho: f64) -> f64 {
        let e = (-self.sigma * rho).exp();
        (2.0 / (rho * rho)) * (1.0 - self.gamma * e) - (2.0 / rho) * self.gamma * self.sigma * e
    }
}

/// The regular solution near the origin as a power series: u = rho + a2 rho^2 + ..., from the expansion
/// F = c[-1]/rho + c[0] + c[1] rho + ...  of  F = -(2/rho)(1 - gamma exp(-sigma rho)) + eps.
fn series_u(p: &Problem, eps: f64, rho: f64) -> f64 {
    const NT: usize = 14;
    // c[j] is the coefficient of rho^(j-1) in F, j = 0..NT
    let mut c = [0.0_f64; NT + 1];
    c[0] = -2.0 * (1.0 - p.gamma);
    let mut term = 2.0 * p.gamma; // 2 gamma (-sigma)^j / j!  for the power rho^(j-1)
    for j in 1..=NT {
        term *= -p.sigma / (j as f64);
        c[j] = term;
    }
    c[1] += eps;
    // a[n] is the coefficient of rho^n in u, a[1] = 1;  n (n-1) a[n] = sum_{j=0}^{n-2} c[j] a[n-1-j]
    let mut a = [0.0_f64; NT + 2];
    a[1] = 1.0;
    for n in 2..=NT {
        let mut s = 0.0;
        for j in 0..=(n - 2) {
            s += c[j] * a[n - 1 - j];
        }
        a[n] = s / ((n * (n - 1)) as f64);
    }
    let mut s = 0.0;
    for n in (1..=NT).rev() {
        s = s * rho + a[n];
    }
    s * rho
}

/// The grid.  The radius is rho = exp(t), and t runs with the uniform step dt from t0 = ln(rho_start)
/// to ln(rho_max).  For the function w(t) = u(rho)/sqrt(rho) the equation u'' = F u becomes
///     d^2 w/dt^2 = Q(t) w,      Q = rho^2 F(rho) + 1/4 ,
/// which has no singular point, so that the error of Numerov's recurrence is a smooth function of dt.
/// rho_start is the radius of the hard core, or 1e-8 when there is none.
struct Grid {
    dt: f64,
    rho: Vec<f64>,
    qa: Vec<f64>, // rho^2 V + 1/4
    qb: Vec<f64>, // rho^2  (the coefficient of eps in Q)
}
const RHO_MIN: f64 = 1.0e-8;
fn grid(p: &Problem, dt: f64, rho_max: f64) -> Grid {
    let start = if p.core > 0.0 { p.core } else { RHO_MIN };
    let t0 = start.ln();
    let m = ((rho_max.ln() - t0) / dt).round() as usize;
    let mut rho = Vec::with_capacity(m + 1);
    let mut qa = Vec::with_capacity(m + 1);
    let mut qb = Vec::with_capacity(m + 1);
    for i in 0..=m {
        let r = (t0 + (i as f64) * dt).exp();
        rho.push(r);
        qa.push(r * r * p.pot(r) + 0.25);
        qb.push(r * r);
    }
    Grid { dt, rho, qa, qb }
}

/// Follow the solution outward for the trial value eps; return the number of nodes.  If store is given,
/// the values of u = sqrt(rho) w on the grid are written into it.
fn shoot(p: &Problem, g: &Grid, eps: f64, mut store: Option<&mut Vec<f64>>) -> usize {
    let m = g.rho.len() - 1;
    let dt = g.dt;
    let q = |i: usize| g.qa[i] + eps * g.qb[i];
    // the first two values
    let (w0, w1) = if p.core > 0.0 {
        // w(t0) = 0, slope 1:  w = s + Q s^3/6 + Q' s^4/12,  Q' = dQ/dt = rho (2 rho (V + eps) + rho^2 V')
        let r = p.core;
        let q0 = q(0);
        let dq = r * (2.0 * r * (p.pot(r) + eps) + r * r * p.dpot(r));
        (0.0, dt + q0 * dt * dt * dt / 6.0 + dq * dt * dt * dt * dt / 12.0)
    } else {
        (series_u(p, eps, g.rho[0]) / g.rho[0].sqrt(), series_u(p, eps, g.rho[1]) / g.rho[1].sqrt())
    };
    let h2 = dt * dt / 12.0;
    let mut wm = w0;
    let mut wc = w1;
    let mut nodes = 0usize;
    if let Some(s) = store.as_deref_mut() {
        s.clear();
        s.push(w0 * g.rho[0].sqrt());
        s.push(w1 * g.rho[1].sqrt());
    }
    let mut qm = q(0);
    let mut qc = q(1);
    for i in 2..=m {
        let qp = q(i);
        let wp = (2.0 * wc * (1.0 + 5.0 * h2 * qc) - wm * (1.0 - h2 * qm)) / (1.0 - h2 * qp);
        if (wp > 0.0) != (wc > 0.0) && wc != 0.0 {
            nodes += 1;
        }
        wm = wc;
        wc = wp;
        qm = qc;
        qc = qp;
        if wc.abs() > 1e120 {
            wm *= 1e-120;
            wc *= 1e-120;
            if let Some(s) = store.as_deref_mut() {
                for x in s.iter_mut() {
                    *x *= 1e-120;
                }
            }
        }
        if let Some(s) = store.as_deref_mut() {
            s.push(wc * g.rho[i].sqrt());
        }
    }
    nodes
}

/// The eigenvalue number `level` (0: ground state) for the step dt and the outer radius rho_max.
fn eigen_h(p: &Problem, level: usize, dt: f64, rho_max: f64) -> f64 {
    let g = grid(p, dt, rho_max);
    let mut lo = 1e-6; // at least level+1 nodes
    let mut hi = 4.0; // no node
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if shoot(p, &g, mid, None) <= level {
            hi = mid;
        } else {
            lo = mid;
        }
        if hi - lo < 1e-14 * hi.max(1e-3) {
            break;
        }
    }
    0.5 * (lo + hi)
}

/// Eigenvalue with extrapolation in the step.  Three steps dt, dt/2, dt/4 give two extrapolated values
/// (the error of the recurrence is of the order dt^4, so e(dt/2) + (e(dt/2) - e(dt))/15 removes its
/// leading term); the second is returned.  Also returned: the difference of the two extrapolated values (an
/// estimate of the error that is left), and the change of the value at the step dt/2 when the outer radius
/// is made larger by one quarter.
fn eigen(p: &Problem, level: usize, dt: f64) -> (f64, f64, f64) {
    // a first rough value fixes the outer radius: the solution decays like exp(-sqrt(eps) rho)
    let rough = eigen_h(p, level, 2.0 * dt, 60.0);
    let rho_max = (34.0 / rough.sqrt()).max(40.0);
    let e1 = eigen_h(p, level, dt, rho_max);
    let e2 = eigen_h(p, level, 0.5 * dt, rho_max);
    let e4 = eigen_h(p, level, 0.25 * dt, rho_max);
    let ex_a = e2 + (e2 - e1) / 15.0;
    let ex_b = e4 + (e4 - e2) / 15.0;
    let e2_far = eigen_h(p, level, 0.5 * dt, 1.25 * rho_max);
    (ex_b, (ex_b - ex_a).abs(), (e2_far - e2).abs())
}

/// The normalized radial function of the ground state on the grid (cut where its divergent tail begins),
/// the mean radius, and the probability to find the pair at a distance smaller than rho_inner.
struct State {
    rho: Vec<f64>,
    u: Vec<f64>,
    mean_radius: f64,
    prob_inner: f64,
}
fn state(p: &Problem, eps: f64, dt: f64, rho_inner: f64) -> State {
    let rho_max = (34.0 / eps.sqrt()).max(40.0);
    let g = grid(p, dt, rho_max);
    let mut u: Vec<f64> = Vec::new();
    shoot(p, &g, eps, Some(&mut u));
    // The ground state rises from the origin to one maximum and then falls.  Because eps is known to a
    // finite accuracy only, the numerical solution turns into the growing solution far outside; it is cut
    // off at the point where its absolute value stops falling.
    let mut i = 1;
    while i + 1 < u.len() && u[i + 1].abs() >= u[i].abs() {
        i += 1; // the rise to the maximum
    }
    while i + 1 < u.len() && u[i + 1].abs() < u[i].abs() {
        i += 1; // the fall
    }
    u.truncate(i + 1);
    let rho: Vec<f64> = g.rho[..u.len()].to_vec();
    // integrals over rho = integrals over t with the weight rho (trapezoidal rule in t; the integrand
    // vanishes at both ends to the accuracy needed)
    let mut norm = 0.0;
    let mut r1 = 0.0;
    let mut pin = 0.0;
    for (x, r) in u.iter().zip(rho.iter()) {
        let w = x * x * r * dt;
        norm += w;
        r1 += w * r;
        if *r < rho_inner {
            pin += w;
        }
    }
    let s = 1.0 / norm.sqrt();
    for x in u.iter_mut() {
        *x *= s;
    }
    State { rho, u, mean_radius: r1 / norm, prob_inner: pin / norm }
}
impl State {
    /// u at the radius r (linear interpolation in the logarithm of the radius; zero outside the grid)
    fn at(&self, r: f64) -> f64 {
        if r <= self.rho[0] || r >= self.rho[self.rho.len() - 1] {
            return 0.0;
        }
        let mut lo = 0;
        let mut hi = self.rho.len() - 1;
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.rho[mid] <= r {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let w = (r.ln() - self.rho[lo].ln()) / (self.rho[hi].ln() - self.rho[lo].ln());
        self.u[lo] * (1.0 - w) + self.u[hi] * w
    }
}

/// The problem of two coupled states (spin one with the tensor force): central strength gamma, strength
/// `ten` of the tensor force (v_T = -ten (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho)),
/// inverse range sigma, radius of the hard core (it must be positive), and a switch for the attraction of
/// the zeugon (1: on; 0: off, to ask whether the forces of short range alone bind the pair).
#[derive(Clone, Copy)]
struct Coupled {
    gamma: f64,
    ten: f64,
    sigma: f64,
    core: f64,
    zeugon: f64,
}
impl Coupled {
    fn v_c(&self, rho: f64) -> f64 {
        -(2.0 / rho) * (self.zeugon - self.gamma * (-self.sigma * rho).exp())
    }
    fn v_t(&self, rho: f64) -> f64 {
        let x = self.sigma * rho;
        -self.ten * (1.0 / rho) * (1.0 + 3.0 / x + 3.0 / (x * x)) * (-x).exp()
    }
}
/// The number of states of the coupled problem that are bound more strongly than eps: the number of
/// negative eigenvalues of the matrices R[n] of Johnson's form of Numerov's recurrence (see the head of the file).
fn count_coupled(p: &Coupled, eps: f64, dt: f64, rho_max: f64) -> usize {
    let t0 = p.core.ln();
    let m = ((rho_max.ln() - t0) / dt).round() as usize;
    let h2 = dt * dt / 12.0;
    let root8 = 8.0_f64.sqrt();
    let mut count = 0usize;
    // the inverse of R[0] is zero, because the solutions vanish at the hard core
    let (mut ia, mut ib, mut id) = (0.0_f64, 0.0_f64, 0.0_f64);
    for i in 1..=m {
        let rho = (t0 + (i as f64) * dt).exp();
        let (vc, vt) = (p.v_c(rho), p.v_t(rho));
        // Q = rho^2 (V + eps) + 1/4, V = {{vc, sqrt8 vt}, {sqrt8 vt, vc - 2 vt + 6/rho^2}}
        let qa = rho * rho * (vc + eps) + 0.25;
        let qb = rho * rho * root8 * vt;
        let qd = rho * rho * (vc - 2.0 * vt + eps) + 6.25;
        // Far outside, for a large trial binding energy, dt^2 Q/12 approaches 1 and the recurrence loses its
        // meaning.  There both solutions only grow (Q is huge and positive), no further bound state can be
        // counted, and the count ends.  (For the binding energies of the tables this point is never reached.)
        if h2 * qa.max(qd) > 0.5 {
            break;
        }
        // 1 - T and its inverse
        let (ta, tb, td) = (1.0 - h2 * qa, -h2 * qb, 1.0 - h2 * qd);
        let det = ta * td - tb * tb;
        let (ua, ub, ud) = (12.0 * td / det - 10.0, -12.0 * tb / det, 12.0 * ta / det - 10.0);
        let (ra, rb, rd) = (ua - ia, ub - ib, ud - id);
        let dr = ra * rd - rb * rb;
        if dr < 0.0 {
            count += 1; // one negative eigenvalue
        } else if ra + rd < 0.0 {
            count += 2; // two negative eigenvalues
        }
        ia = rd / dr;
        ib = -rb / dr;
        id = ra / dr;
    }
    count
}
/// Eigenvalue number `level` of the coupled problem for the step dt.
fn eigen_coupled_h(p: &Coupled, level: usize, dt: f64, rho_max: f64) -> f64 {
    let mut lo = 1e-6;
    let mut hi = 4.0;
    // a strongly bound state can lie above 4: widen the interval until no more than `level` states lie above hi
    while count_coupled(p, hi, dt, rho_max) > level {
        hi *= 4.0;
        if hi > 1e12 {
            return f64::INFINITY;
        }
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if count_coupled(p, mid, dt, rho_max) <= level {
            hi = mid;
        } else {
            lo = mid;
        }
        if hi - lo < 1e-14 * hi.max(1e-3) {
            break;
        }
    }
    0.5 * (lo + hi)
}
/// Eigenvalue of the coupled problem with extrapolation in the step (as in `eigen`): the value, the difference
/// of the two extrapolated values, and the change by a larger outer radius.
fn eigen_coupled(p: &Coupled, level: usize, dt: f64) -> (f64, f64, f64) {
    let rough = eigen_coupled_h(p, level, 2.0 * dt, 60.0);
    let rho_max = (34.0 / rough.sqrt()).max(40.0);
    let e1 = eigen_coupled_h(p, level, dt, rho_max);
    let e2 = eigen_coupled_h(p, level, 0.5 * dt, rho_max);
    let e4 = eigen_coupled_h(p, level, 0.25 * dt, rho_max);
    let ex_a = e2 + (e2 - e1) / 15.0;
    let ex_b = e4 + (e4 - e2) / 15.0;
    let e2_far = eigen_coupled_h(p, level, 0.5 * dt, 1.25 * rho_max);
    (ex_b, (ex_b - ex_a).abs(), (e2_far - e2).abs())
}
/// The radius of the hard core (in units of r_B) below which the forces of short range alone, without the
/// attraction of the zeugon, bind the pair of spin one: the radius at which a state of zero binding energy
/// appears.  Found by bisection on the count of states at a very small binding energy.
fn critical_core(gamma: f64, ten: f64, sigma: f64, dt: f64) -> f64 {
    let bound = |core: f64| -> bool {
        let p = Coupled { gamma, ten, sigma, core, zeugon: 0.0 };
        // without the zeugon the forces end at a few times 1/sigma; a state of almost zero energy is seen
        // as a node of the solution far outside
        count_coupled(&p, 1e-12, dt, 4000.0 / sigma) > 0
    };
    let mut lo = 1e-3 / sigma; // bound
    let mut hi = 20.0 / sigma; // not bound
    if !bound(lo) || bound(hi) {
        return f64::NAN;
    }
    for _ in 0..60 {
        let mid = (lo * hi).sqrt();
        if bound(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
        if hi / lo - 1.0 < 1e-10 {
            break;
        }
    }
    (lo * hi).sqrt()
}

fn read_value(text: &str, key: &str) -> f64 {
    for line in text.lines() {
        let mut it = line.split('\t');
        if let (Some(a), Some(b)) = (it.next(), it.next()) {
            if a == key {
                return b.trim().parse::<f64>().expect("a number in the table");
            }
        }
    }
    panic!("no row '{}'", key);
}

fn main() {
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut all_ok = true;
    let h = 4.0e-3; // the step dt of the grid in t = ln(rho)

    // ---------------- the constants of the model ----------------
    let fb = fs::read_to_string("../../../reports/dark/first_breaking_rust.tsv")
        .expect("run from code/rust/pair_bound; reports/dark/first_breaking_rust.tsv must exist");
    let m_ds = read_value(&fb, "m_ds");
    let ups = read_value(&fb, "upsilon_star");
    let m = read_value(&fb, "m_star = sqrt(m_ds^2+upsilon_star^2)");
    let gp = read_value(&fb, "G_P (broken benchmark)");
    let f = read_value(&fb, "f(m_star)");
    let my_g = read_value(&fb, "m_Y / g_I = (upsilon_star/m_star) f");
    let s2 = (ups / m) * (ups / m);
    let _ = m_ds;
    let gamma = 2.0 * (1.0 + s2);
    let sigma_g = 32.0 * PI * my_g / m; // sigma times g_I
    let rb_g2 = 32.0 * PI / m; // Bohr radius times g_I^2
    let ery_g4 = m / (1024.0 * PI * PI); // Rydberg energy divided by g_I^4
    let v_c = 1.0 / (2.0 * f * f) - gp * s2;
    // scattering length of the contact terms: sum of the repeated scatterings with the cutoff k_max = 1
    let rc_nr = (m * v_c / (4.0 * PI)) / (1.0 + m * v_c / (2.0 * PI * PI));
    // the same with the kinetic energy 2 (sqrt(q^2+m^2) - m): Int d^3q/(2 pi)^3 1/(2 (eps_q - m))
    //   = (1/(4 pi^2)) Int_0^1 (eps_q + m) dq = (1/(4 pi^2)) [ m + (1/2)(sqrt(1+m^2) + m^2 asinh(1/m)) ]
    let loop_rel = (m + 0.5 * ((1.0 + m * m).sqrt() + m * m * (1.0 / m).asinh())) / (4.0 * PI * PI);
    let rc_rel = (m * v_c / (4.0 * PI)) / (1.0 + v_c * loop_rel);

    println!("THE PAIR OF TWO DARK SPINORS AS A BOUND STATE");
    println!();
    println!("Constants of the model (units: momentum cutoff k_max = 1)");
    let put = |name: &str, x: f64, rows: &mut Vec<(String, String)>| {
        println!("{:<92} {:>18.10}", name, x);
        rows.push((name.to_string(), format!("{:.12e}", x)));
    };
    put("m_star", m, &mut rows);
    put("sine squared of the mixing angle", s2, &mut rows);
    put("gamma = 2 (1 + sin^2 theta_star): strength of the heavy-boson term", gamma, &mut rows);
    put("sigma times g_I = 32 pi (m_Y/g_I)/m_star: (mass of the heavy bosons) x (Bohr radius) x g_I", sigma_g, &mut rows);
    put("Bohr radius times g_I^2: 32 pi/m_star", rb_g2, &mut rows);
    put("Rydberg energy divided by g_I^4: m_star/(1024 pi^2)", ery_g4, &mut rows);
    put("contact strength V_c = 1/(2 f^2) - G_P sin^2 theta_star", v_c, &mut rows);
    put("scattering length of the contact terms, kinetic energy q^2/m_star: r_c", rc_nr, &mut rows);
    put("the same with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star)", rc_rel, &mut rows);
    put("r_c divided by the Bohr radius and by g_I^2", rc_nr / rb_g2, &mut rows);
    // two like members: the zeugon repels them, the heavy bosons do not act, the potential attracts at contact
    let v_like = -gp * s2;
    let v_crit = 2.0 * PI * PI / m;
    let a_like = (m * v_like / (4.0 * PI)) / (1.0 + m * v_like / (2.0 * PI * PI));
    put("two like members: contact potential -G_P sin^2 theta_star", v_like, &mut rows);
    put("strength at which a contact attraction binds two particles (cutoff k_max, kinetic energy q^2/m_star): 2 pi^2/m_star", v_crit, &mut rows);
    put("two like members: scattering length of the contact attraction (negative: attraction without a bound state)", a_like, &mut rows);
    put("the same strength with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star)", 1.0 / loop_rel, &mut rows);
    put("two like members: scattering length with that kinetic energy", (m * v_like / (4.0 * PI)) / (1.0 + v_like * loop_rel), &mut rows);

    // ---------------- checks of the method ----------------
    println!();
    println!("Checks of the method");
    let hyd = Problem { gamma: 0.0, sigma: 1.0, core: 0.0 };
    let (e0, d0a, d0b) = eigen(&hyd, 0, h);
    let (e1, d1a, d1b) = eigen(&hyd, 1, h);
    let k1 = (e0 - 1.0).abs().max((e1 - 0.25).abs());
    println!("K1  {}  hydrogen: eps = {:.12} (exact 1), {:.12} (exact 1/4); largest error {:.2e}", if k1 < 1e-9 { "verified" } else { "FAILS  " }, e0, e1, k1);
    all_ok &= k1 < 1e-9;
    rows.push(("check K1: hydrogen, largest error of the two lowest eigenvalues".into(), format!("{:.3e}", k1)));
    let weak = Problem { gamma: 0.01, sigma: sigma_g, core: 0.0 };
    let (ew, _, _) = eigen(&weak, 0, h);
    let first_order = 1.0 - 8.0 * weak.gamma / ((2.0 + weak.sigma) * (2.0 + weak.sigma));
    // the second order is of the size (8 gamma/(2+sigma)^2)^2
    let k2 = (ew - first_order).abs();
    let k2_tol = 10.0 * (1.0 - first_order) * (1.0 - first_order);
    println!("K2  {}  weak heavy-boson term (gamma = 0.01, sigma = {:.4}): eps = {:.12}, first order {:.12}, difference {:.2e} (allowed: {:.2e})",
        if k2 < k2_tol { "verified" } else { "FAILS  " }, weak.sigma, ew, first_order, k2, k2_tol);
    all_ok &= k2 < k2_tol;
    rows.push(("check K2: weak heavy-boson term, eigenvalue minus first-order formula".into(), format!("{:.3e}", k2)));
    let small_core = Problem { gamma: 0.0, sigma: 1.0, core: 1.0e-3 };
    let (ec, _, _) = eigen(&small_core, 0, h);
    let k4 = (ec - (1.0 - 4.0e-3)).abs();
    println!("K4  {}  hydrogen with a hard core of radius 0.001: eps = {:.12}, first order {:.12}, difference {:.2e} (allowed: 1e-4)",
        if k4 < 1e-4 { "verified" } else { "FAILS  " }, ec, 1.0 - 4.0e-3, k4);
    all_ok &= k4 < 1e-4;
    rows.push(("check K4: hydrogen with a small hard core, eigenvalue minus first-order formula".into(), format!("{:.3e}", k4)));
    rows.push(("check K4: hydrogen with a hard core of radius 0.001, eigenvalue".into(), format!("{:.12e}", ec)));
    let mut worst_num = d0a.max(d0b).max(d1a).max(d1b);

    // ---------------- the pair for several gauge couplings ----------------
    println!();
    println!("The pair for several gauge couplings g_I (energies in units of k_max, lengths in units of 1/k_max)");
    let couplings = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0];
    let mut table: Vec<Vec<f64>> = Vec::new();
    let mut states: Vec<(f64, State, Problem)> = Vec::new();
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let p = Problem { gamma, sigma, core: 0.0 };
        let (eps0, a0, b0) = eigen(&p, 0, h);
        let (eps1, a1, b1) = eigen(&p, 1, h);
        worst_num = worst_num.max(a0).max(b0).max(a1).max(b1);
        let rho_zero = gamma.ln() / sigma; // inside this radius the force is repulsive
        let st = state(&p, eps0, 0.25 * h, rho_zero);
        // with the hard core that stands for the contact terms
        let core = rc_nr / (rb_g2 / (g * g));
        let pc = Problem { gamma, sigma, core };
        let (epsc, ac, bc) = eigen(&pc, 0, h);
        worst_num = worst_num.max(ac).max(bc);
        let pc_rel = Problem { gamma, sigma, core: rc_rel / (rb_g2 / (g * g)) };
        let (epsc_rel, _, _) = eigen(&pc_rel, 0, h);
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        let alpha = g * g / (16.0 * PI);
        println!("g_I = {:<4} alpha_Z = {:.5}  sigma = {:8.4}  r_B = {:10.3}  E_Ry = {:.4e}", g, alpha, sigma, rb, ery);
        println!("          ground state  E_b/E_Ry = {:.9}   next state {:.9}   mean radius/r_B = {:.6}   probability inside the repulsive region = {:.6}",
            eps0, eps1, st.mean_radius, st.prob_inner);
        println!("          with the hard core of the contact terms (radius/r_B = {:.6}): E_b/E_Ry = {:.9}   (other estimate of the core: {:.9})", core, epsc, epsc_rel);
        println!("          E_b = {:.6e}   with core {:.6e}   mean radius = {:.3}   m_Y x mean radius = {:.3}", eps0 * ery, epsc * ery, st.mean_radius * rb, st.mean_radius * sigma);
        let tag = format!("g_I = {}: ", g);
        let mut putq = |name: &str, x: f64| rows.push((format!("{}{}", tag, name), format!("{:.12e}", x)));
        putq("alpha_Z = g_I^2/(16 pi)", alpha);
        putq("sigma = m_Y r_B", sigma);
        putq("Bohr radius r_B", rb);
        putq("Rydberg energy E_Ry", ery);
        putq("ground state: E_b/E_Ry", eps0);
        putq("next state of the same kind: E_b/E_Ry", eps1);
        putq("ground state: mean radius in units of r_B", st.mean_radius);
        putq("ground state: probability inside the radius where the force is repulsive", st.prob_inner);
        putq("radius where the force changes sign, ln(gamma)/sigma, in units of r_B", rho_zero);
        putq("hard core of the contact terms: radius in units of r_B", core);
        putq("ground state with the hard core: E_b/E_Ry", epsc);
        putq("ground state with the hard core, second estimate of its radius: E_b/E_Ry", epsc_rel);
        putq("ground state: E_b", eps0 * ery);
        putq("ground state with the hard core: E_b", epsc * ery);
        putq("ground state: mean radius", st.mean_radius * rb);
        putq("chemical potential at which pairs appear, m_star - E_b/2 (with the hard core)", m - 0.5 * epsc * ery);
        putq("ground state: mean radius times the mass of the heavy bosons", st.mean_radius * sigma);
        putq("lowering of the binding energy by the hard core, in per cent", 100.0 * (1.0 - epsc / eps0));
        putq("excitation energy of the next state: difference of the two binding energies, in units of E_Ry", eps0 - eps1);
        putq("excitation energy of the next state: difference of the two binding energies", (eps0 - eps1) * ery);
        putq("first-order formula for the ground state, 1 - 8 gamma/(2 + sigma)^2", 1.0 - 8.0 * gamma / ((2.0 + sigma) * (2.0 + sigma)));
        putq("Fermi momentum of an unpaired gas of the density 2/r_B^3: (3 pi^2)^(1/3)/r_B", (3.0 * PI * PI).powf(1.0 / 3.0) / rb);
        table.push(vec![g, alpha, sigma, rb, ery, eps0, eps1, st.mean_radius, st.prob_inner, core, epsc, epsc_rel, eps0 * ery, epsc * ery, st.mean_radius * rb]);
        states.push((g, st, p));
    }
    // ---------------- the pair of spin one ----------------
    println!();
    println!("THE PAIR OF SPIN ONE (one member (+) and one member (-))");
    let c2 = 1.0 - s2;
    let gamma1 = 4.0 * s2 / 3.0 - 2.0 * c2; // central term of the heavy bosons in units of the zeugon attraction
    let ten = 4.0 * s2 / 3.0; // strength of the tensor force in the same units
    let v_c1 = 1.0 / (6.0 * f * f) - gp * s2;
    let rc1_nr = (m * v_c1 / (4.0 * PI)) / (1.0 + m * v_c1 / (2.0 * PI * PI));
    let rc1_rel = (m * v_c1 / (4.0 * PI)) / (1.0 + v_c1 * loop_rel);
    put("spin one: gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star: strength of the central heavy-boson term", gamma1, &mut rows);
    put("spin one: strength (4/3) sin^2 theta_star of the tensor force", ten, &mut rows);
    put("spin one: contact strength V_c1 = 1/(6 f^2) - G_P sin^2 theta_star", v_c1, &mut rows);
    put("spin one: scattering length of the contact terms, kinetic energy q^2/m_star", rc1_nr, &mut rows);
    put("spin one: the same with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star)", rc1_rel, &mut rows);
    put("tensor force at short distance: V_T r^3 = -[1/(2 f^2)]/(4 pi)", -1.0 / (2.0 * f * f) / (4.0 * PI), &mut rows);
    put("tensor force: the length m_star [1/(2 f^2)]/(2 pi) at which 2 |V_T| equals the kinetic energy 1/(m_star r^2)", m / (2.0 * f * f) / (2.0 * PI), &mut rows);

    // K5: the program for two coupled states against the program for one state
    {
        let sigma = sigma_g; // g_I = 1
        let core = 1.0 / rb_g2; // a hard core of the radius 1/k_max
        let mut k5: f64 = 0.0;
        for &gam in [gamma, gamma1].iter() {
            let one = Problem { gamma: gam, sigma, core };
            let two = Coupled { gamma: gam, ten: 0.0, sigma, core, zeugon: 1.0 };
            for level in 0..2 {
                let (ea, _, _) = eigen(&one, level, h);
                let (eb, _, _) = eigen_coupled(&two, level, h);
                k5 = k5.max((ea - eb).abs());
            }
        }
        // hydrogen with a small hard core: the levels are 1 (1s), 1/4 (2s), then the state with orbital angular
        // momentum two at 1/9 (the hard core lowers the third state without orbital angular momentum below it)
        let hyd2 = Coupled { gamma: 0.0, ten: 0.0, sigma: 1.0, core: 1.0e-3, zeugon: 1.0 };
        let (ed, _, _) = eigen_coupled(&hyd2, 2, h);
        let k5d = (ed - 1.0 / 9.0).abs();
        let good = k5 < 2e-9 && k5d < 2e-9;
        println!("K5  {}  two coupled states with the tensor force switched off against one state: largest difference {:.2e}; state with orbital angular momentum two of hydrogen: eps = {:.12} (exact 1/9), error {:.2e}",
            if good { "verified" } else { "FAILS  " }, k5, ed, k5d);
        all_ok &= good;
        rows.push(("check K5: coupled program with the tensor force off minus the program for one state, largest difference".into(), format!("{:.3e}", k5)));
        rows.push(("check K5: hydrogen, state with orbital angular momentum two, error of eps = 1/9".into(), format!("{:.3e}", k5d)));
    }

    // spin one, central force only (the state without orbital angular momentum alone)
    println!();
    println!("Spin one, central force only (no tensor force): a lower bound of the binding energy of the pair of spin one");
    let mut central1: Vec<Vec<f64>> = Vec::new();
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        let p1 = Problem { gamma: gamma1, sigma, core: 0.0 };
        let (e0, a0, b0) = eigen(&p1, 0, h);
        let (e1, a1, b1) = eigen(&p1, 1, h);
        let st1 = state(&p1, e0, 0.25 * h, 0.0);
        let core1 = rc1_nr / rb;
        let (ec, ac, bc) = eigen(&Problem { gamma: gamma1, sigma, core: core1 }, 0, h);
        let (ec_rel, _, _) = eigen(&Problem { gamma: gamma1, sigma, core: rc1_rel / rb }, 0, h);
        worst_num = worst_num.max(a0).max(b0).max(a1).max(b1).max(ac).max(bc);
        println!("g_I = {:<4} ground state E_b/E_Ry = {:.9}   next state {:.9}   mean radius/r_B = {:.6}   with the hard core of its contact terms (radius/r_B = {:.6}): {:.9}   (other estimate: {:.9})",
            g, e0, e1, st1.mean_radius, core1, ec, ec_rel);
        let tag = format!("g_I = {}: spin one, central force only: ", g);
        let mut putq = |name: &str, x: f64| rows.push((format!("{}{}", tag, name), format!("{:.12e}", x)));
        putq("ground state: E_b/E_Ry", e0);
        putq("next state of the same kind: E_b/E_Ry", e1);
        putq("ground state: mean radius in units of r_B", st1.mean_radius);
        putq("hard core of the contact terms: radius in units of r_B", core1);
        putq("ground state with the hard core: E_b/E_Ry", ec);
        putq("ground state with the hard core, second estimate of its radius: E_b/E_Ry", ec_rel);
        putq("ground state: E_b", e0 * ery);
        putq("ground state with the hard core: E_b", ec * ery);
        central1.push(vec![g, e0, e1, st1.mean_radius, core1, ec, ec_rel]);
    }

    // spin zero and spin one with the same hard core; spin one with and without the tensor force
    println!();
    println!("Spin zero and spin one with the same hard core (radius in units of 1/k_max); E_b/E_Ry of the ground state");
    println!("{:<6} {:<6} {:>14} {:>22} {:>22} {:>26}", "g_I", "core", "spin zero", "spin one, central", "spin one, tensor", "spin one, tensor, next");
    let cores = [1.0, 1.5, 2.0, 3.0];
    let mut spin_table: Vec<Vec<f64>> = Vec::new();
    let mut worst_cpl: f64 = 0.0;
    let mut k6 = true;
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        for &rc in cores.iter() {
            let core = rc / rb;
            let (e_s0, a0, b0) = eigen(&Problem { gamma, sigma, core }, 0, h);
            let (e_s1, a1, b1) = eigen(&Problem { gamma: gamma1, sigma, core }, 0, h);
            let cp = Coupled { gamma: gamma1, ten, sigma, core, zeugon: 1.0 };
            let (e_t0, at0, bt0) = eigen_coupled(&cp, 0, h);
            let (e_t1, at1, bt1) = eigen_coupled(&cp, 1, h);
            worst_num = worst_num.max(a0).max(b0).max(a1).max(b1);
            worst_cpl = worst_cpl.max(at0).max(bt0).max(at1).max(bt1);
            k6 = k6 && e_s1 > e_s0 && e_t0 > e_s1;
            println!("{:<6} {:<6} {:>14.9} {:>22.9} {:>22.9} {:>26.9}", g, rc, e_s0, e_s1, e_t0, e_t1);
            let tag = format!("g_I = {}, hard core {}/k_max: ", g, rc);
            let mut putq = |name: &str, x: f64| rows.push((format!("{}{}", tag, name), format!("{:.12e}", x)));
            putq("radius of the core in units of r_B", core);
            putq("spin zero: E_b/E_Ry", e_s0);
            putq("spin one, central force only: E_b/E_Ry", e_s1);
            putq("spin one with the tensor force: E_b/E_Ry", e_t0);
            putq("spin one with the tensor force, next state: E_b/E_Ry", e_t1);
            putq("spin one with the tensor force: E_b", e_t0 * ery);
            putq("spin one with the tensor force minus spin zero, in units of E_Ry", e_t0 - e_s0);
            spin_table.push(vec![g, rc, core, e_s0, e_s1, e_t0, e_t1]);
        }
    }
    println!("K6  {}  for every gauge coupling and every radius of the hard core: spin one (central force only) is bound more strongly than spin zero, and the tensor force increases the binding energy; accuracy of the coupled eigenvalues (difference of two extrapolations, larger outer radius): {:.2e}",
        if k6 && worst_cpl < 2e-8 { "verified" } else { "FAILS  " }, worst_cpl);
    all_ok &= k6 && worst_cpl < 2e-8;
    rows.push(("check K6: accuracy of the eigenvalues of the coupled problem (largest difference of two extrapolations or change by a larger outer radius)".into(), format!("{:.3e}", worst_cpl)));

    // the radius of the hard core below which the forces of short range alone bind the pair of spin one
    println!();
    println!("The radius of the hard core below which the forces of short range alone (zeugon switched off) bind the pair of spin one");
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let rstar = critical_core(gamma1, ten, sigma, h) * rb;
        println!("g_I = {:<4} critical radius of the core = {:.6} / k_max", g, rstar);
        rows.push((format!("g_I = {}: spin one: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)", g), format!("{:.12e}", rstar)));
    }

    // below the critical radius: the lowest state for three smaller cores, to show where the treatment for slow particles ends
    println!();
    println!("Below the critical radius: the lowest state of the pair of spin one (zeugon switched on)");
    for &g in [1.0_f64, 2.0].iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        for &rc in [0.9_f64, 0.8, 0.7].iter() {
            let (e, _, _) = eigen_coupled(&Coupled { gamma: gamma1, ten, sigma, core: rc / rb, zeugon: 1.0 }, 0, h);
            println!("g_I = {:<4} core {:.1}/k_max:  E_b/E_Ry = {:>14.4}   E_b = {:.6} k_max = {:.4} m_star", g, rc, e, e * ery, e * ery / m);
            let tag = format!("g_I = {}, hard core {}/k_max: spin one with the tensor force: ", g, rc);
            rows.push((format!("{}E_b/E_Ry", tag), format!("{:.12e}", e)));
            rows.push((format!("{}E_b", tag), format!("{:.12e}", e * ery)));
            rows.push((format!("{}E_b divided by m_star", tag), format!("{:.12e}", e * ery / m)));
        }
    }

    println!();
    println!("K3  {}  largest difference of the two extrapolated values of an eigenvalue, or change by a larger outer radius: {:.2e}",
        if worst_num < 2e-9 { "verified" } else { "FAILS  " }, worst_num);
    all_ok &= worst_num < 2e-9;
    rows.push(("check K3: largest difference of the two extrapolated values of an eigenvalue, or change by a larger outer radius".into(), format!("{:.3e}", worst_num)));

    // ---------------- the density at which the pairs overlap, and the benchmark ----------------
    println!();
    println!("The density of the benchmark in the units of the pair");
    let mu = 0.6_f64;
    let kf = (mu * mu - m * m).sqrt();
    let n_bench = 2.0 * kf.powi(3) / (3.0 * PI * PI); // unpaired gas at mu_N = 0.6: two members, two spin states
    put("benchmark: Fermi momentum k_F", kf, &mut rows);
    put("benchmark: density of the unpaired gas, 2 k_F^3/(3 pi^2)", n_bench, &mut rows);
    for &g in couplings.iter() {
        let rb = rb_g2 / (g * g);
        let x = n_bench * rb.powi(3);
        println!("g_I = {:<4} (density of the benchmark) x r_B^3 = {:.4e}     k_F r_B = {:.3}", g, x, kf * rb);
        rows.push((format!("g_I = {}: (density of the benchmark) x r_B^3", g), format!("{:.12e}", x)));
        rows.push((format!("g_I = {}: k_F r_B at the benchmark", g), format!("{:.12e}", kf * rb)));
        rows.push((format!("g_I = {}: density at which one pair fills the volume r_B^3, 2/r_B^3", g), format!("{:.12e}", 2.0 / rb.powi(3))));
    }

    // ---------------- the binding energy as a function of sigma ----------------
    let mut scan: Vec<(f64, f64, f64)> = Vec::new();
    let nscan = 44;
    for i in 0..=nscan {
        let sigma = 2.0 * (64.0_f64 / 2.0).powf(i as f64 / nscan as f64);
        let p = Problem { gamma, sigma, core: 0.0 };
        let (e0s, _, _) = eigen(&p, 0, h);
        let (e1s, _, _) = eigen(&p, 1, h);
        scan.push((sigma, e0s, e1s));
    }

    // ---------------- spin zero and spin one as functions of the radius of the hard core (for a figure) ----------------
    let mut core_scan: Vec<Vec<f64>> = Vec::new();
    for &g in [1.0_f64, 2.0].iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let nsc = 40;
        for i in 0..=nsc {
            let rc = 0.96 * (4.0_f64 / 0.96).powf(i as f64 / nsc as f64); // from 0.96 to 4 cutoff lengths
            let core = rc / rb;
            let (e_s0, _, _) = eigen(&Problem { gamma, sigma, core }, 0, h);
            let (e_s1, _, _) = eigen(&Problem { gamma: gamma1, sigma, core }, 0, h);
            let (e_t0, _, _) = eigen_coupled(&Coupled { gamma: gamma1, ten, sigma, core, zeugon: 1.0 }, 0, h);
            core_scan.push(vec![g, rc, e_s0, e_s1, e_t0]);
        }
    }

    // ---------------- files ----------------
    fs::create_dir_all("../../../reports/pair").expect("create reports/pair");
    let mut out = fs::File::create("../../../reports/pair/bound_rust.tsv").expect("bound_rust.tsv");
    writeln!(out, "quantity\tvalue").unwrap();
    for (a, b) in rows.iter() {
        writeln!(out, "{}\t{}", a, b).unwrap();
    }
    writeln!(out, "all checks pass (1 = yes)\t{}", if all_ok { 1 } else { 0 }).unwrap();
    let mut out = fs::File::create("../../../reports/pair/bound_table_rust.tsv").expect("bound_table_rust.tsv");
    writeln!(out, "g_I\talpha_Z\tsigma\tr_B\tE_Ry\teps_ground\teps_next\tmean_radius_rB\tprob_inner\tcore_rB\teps_core\teps_core_rel\tE_b\tE_b_core\tmean_radius").unwrap();
    for r in table.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_scan_rust.tsv").expect("bound_scan_rust.tsv");
    writeln!(out, "sigma\tg_I\teps_ground\teps_next").unwrap();
    for (s, a, b) in scan.iter() {
        writeln!(out, "{:.10e}\t{:.10e}\t{:.10e}\t{:.10e}", s, sigma_g / s, a, b).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_spin_rust.tsv").expect("bound_spin_rust.tsv");
    writeln!(out, "g_I\tcore_kmax\tcore_rB\teps_spin0\teps_spin1_central\teps_spin1_tensor\teps_spin1_tensor_next").unwrap();
    for r in spin_table.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_core_scan_rust.tsv").expect("bound_core_scan_rust.tsv");
    writeln!(out, "g_I\tcore_kmax\teps_spin0\teps_spin1_central\teps_spin1_tensor").unwrap();
    for r in core_scan.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_spin1_central_rust.tsv").expect("bound_spin1_central_rust.tsv");
    writeln!(out, "g_I\teps_ground\teps_next\tmean_radius_rB\tcore_rB\teps_core\teps_core_rel").unwrap();
    for r in central1.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    // potential and squared radial function for g_I = 1, 2, 3 on a logarithmic set of radii
    let mut out = fs::File::create("../../../reports/pair/bound_wave_rust.tsv").expect("bound_wave_rust.tsv");
    writeln!(out, "rho\tV_g1\tu2_g1\tV_g2\tu2_g2\tV_g3\tu2_g3").unwrap();
    let pick = [1.0, 2.0, 3.0];
    let npts = 240;
    for i in 0..=npts {
        let rho = 1.0e-3 * (30.0_f64 / 1.0e-3).powf(i as f64 / npts as f64);
        let mut cells: Vec<String> = vec![format!("{:.8e}", rho)];
        for g in pick.iter() {
            for (gg, st, p) in states.iter() {
                if (gg - g).abs() < 1e-12 {
                    let u = st.at(rho);
                    cells.push(format!("{:.8e}", p.pot(rho)));
                    cells.push(format!("{:.8e}", u * u));
                }
            }
        }
        writeln!(out, "{}", cells.join("\t")).unwrap();
    }
    println!();
    println!("written reports/pair/bound_rust.tsv, bound_table_rust.tsv, bound_scan_rust.tsv, bound_wave_rust.tsv, bound_spin_rust.tsv, bound_spin1_central_rust.tsv, bound_core_scan_rust.tsv");
    println!("{}", if all_ok { "ALL CHECKS VERIFIED" } else { "SOME CHECK FAILS" });
    if !all_ok {
        std::process::exit(1);
    }
}
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_bound_rust -->
Execution record of the program `pair_bound_rust`:

```
program         pair_bound_rust
language        Rust
command         cd code/rust/pair_bound && timeout -k 10 360 cargo run --release -q
started (UTC)   2026-12-05T12:18:28Z
run time        3 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    126
output sha256   b399370b81ea74b7bdea3ff788c477b338596e5162557f3337f9954bac2b4971
```

Complete output of this execution (standard output and error output):

~~~~
THE PAIR OF TWO DARK SPINORS AS A BOUND STATE

Constants of the model (units: momentum cutoff k_max = 1)
m_star                                                                                             0.4283452879
sine squared of the mixing angle                                                                   0.9863745134
gamma = 2 (1 + sin^2 theta_star): strength of the heavy-boson term                                 3.9727490268
sigma times g_I = 32 pi (m_Y/g_I)/m_star: (mass of the heavy bosons) x (Bohr radius) x g_I        16.0420092563
Bohr radius times g_I^2: 32 pi/m_star                                                            234.6960915946
Rydberg energy divided by g_I^4: m_star/(1024 pi^2)                                                0.0000423833
contact strength V_c = 1/(2 f^2) - G_P sin^2 theta_star                                           75.9703820351
scattering length of the contact terms, kinetic energy q^2/m_star: r_c                             0.9777239551
the same with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star)                                 0.8219169698
r_c divided by the Bohr radius and by g_I^2                                                        0.0041659149
two like members: contact potential -G_P sin^2 theta_star                                        -29.5912354017
strength at which a contact attraction binds two particles (cutoff k_max, kinetic energy q^2/m_star): 2 pi^2/m_star      46.0824698237
two like members: scattering length of the contact attraction (negative: attraction without a bound state)      -2.8185763833
the same strength with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star)                       35.3243424001
two like members: scattering length with that kinetic energy                                      -6.2148587862

Checks of the method
K1  verified  hydrogen: eps = 0.999999999997 (exact 1), 0.249999999999 (exact 1/4); largest error 3.17e-12
K2  verified  weak heavy-boson term (gamma = 0.01, sigma = 16.0420): eps = 0.999754464723, first order 0.999754234915, difference 2.30e-7 (allowed: 6.04e-7)
K4  verified  hydrogen with a hard core of radius 0.001: eps = 0.996064100778, first order 0.996000000000, difference 6.41e-5 (allowed: 1e-4)

The pair for several gauge couplings g_I (energies in units of k_max, lengths in units of 1/k_max)
g_I = 0.5  alpha_Z = 0.00497  sigma =  32.0840  r_B =    938.784  E_Ry = 2.6490e-6
          ground state  E_b/E_Ry = 0.976554226   next state 0.247044584   mean radius/r_B = 1.535996   probability inside the repulsive region = 0.000069
          with the hard core of the contact terms (radius/r_B = 0.001041): E_b/E_Ry = 0.974104074   (other estimate of the core: 0.974499463)
          E_b = 2.586847e-6   with core 2.580356e-6   mean radius = 1441.969   m_Y x mean radius = 49.281
g_I = 1    alpha_Z = 0.01989  sigma =  16.0420  r_B =    234.696  E_Ry = 4.2383e-5
          ground state  E_b/E_Ry = 0.928624825   next state 0.240843890   mean radius/r_B = 1.615126   probability inside the repulsive region = 0.000356
          with the hard core of the contact terms (radius/r_B = 0.004166): E_b/E_Ry = 0.922701932   (other estimate of the core: 0.923685182)
          E_b = 3.935814e-5   with core 3.910711e-5   mean radius = 379.064   m_Y x mean radius = 25.910
g_I = 1.5  alpha_Z = 0.04476  sigma =  10.6947  r_B =    104.309  E_Ry = 2.1457e-4
          ground state  E_b/E_Ry = 0.874975322   next state 0.233632996   mean radius/r_B = 1.713805   probability inside the repulsive region = 0.000802
          with the hard core of the contact terms (radius/r_B = 0.009373): E_b/E_Ry = 0.866446322   (other estimate of the core: 0.867915102)
          E_b = 1.877393e-4   with core 1.859092e-4   mean radius = 178.766   m_Y x mean radius = 18.329
g_I = 2    alpha_Z = 0.07958  sigma =   8.0210  r_B =     58.674  E_Ry = 6.7813e-4
          ground state  E_b/E_Ry = 0.822787072   next state 0.226320804   mean radius/r_B = 1.821958   probability inside the repulsive region = 0.001324
          with the hard core of the contact terms (radius/r_B = 0.016664): E_b/E_Ry = 0.812540355   (other estimate of the core: 0.814378400)
          E_b = 5.579583e-4   with core 5.510097e-4   mean radius = 106.902   m_Y x mean radius = 14.614
g_I = 3    alpha_Z = 0.17905  sigma =   5.3473  r_B =     26.077  E_Ry = 3.4330e-3
          ground state  E_b/E_Ry = 0.730587366   next state 0.212596741   mean radius/r_B = 2.050310   probability inside the repulsive region = 0.002374
          with the hard core of the contact terms (radius/r_B = 0.037493): E_b/E_Ry = 0.718557990   (other estimate of the core: 0.720906778)
          E_b = 2.508138e-3   with core 2.466841e-3   mean radius = 53.467   m_Y x mean radius = 10.964
g_I = 4    alpha_Z = 0.31831  sigma =   4.0105  r_B =     14.669  E_Ry = 1.0850e-2
          ground state  E_b/E_Ry = 0.655305429   next state 0.200513819   mean radius/r_B = 2.283923   probability inside the repulsive region = 0.003311
          with the hard core of the contact terms (radius/r_B = 0.066655): E_b/E_Ry = 0.642532616   (other estimate of the core: 0.645238626)
          E_b = 7.110138e-3   with core 6.971551e-3   mean radius = 33.502   m_Y x mean radius = 9.160

THE PAIR OF SPIN ONE (one member (+) and one member (-))
spin one: gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star: strength of the central heavy-boson term       1.2879150446
spin one: strength (4/3) sin^2 theta_star of the tensor force                                      1.3151660179
spin one: contact strength V_c1 = 1/(6 f^2) - G_P sin^2 theta_star                                 5.5959704106
spin one: scattering length of the contact terms, kinetic energy q^2/m_star                        0.1700927839
spin one: the same with the kinetic energy 2 (sqrt(q^2 + m_star^2) - m_star)                       0.1646624905
tensor force at short distance: V_T r^3 = -[1/(2 f^2)]/(4 pi)                                     -8.4003266079
tensor force: the length m_star [1/(2 f^2)]/(2 pi) at which 2 |V_T| equals the kinetic energy 1/(m_star r^2)       7.1964806381
K5  verified  two coupled states with the tensor force switched off against one state: largest difference 3.43e-11; state with orbital angular momentum two of hydrogen: eps = 0.111111111111 (exact 1/9), error 5.96e-14

Spin one, central force only (no tensor force): a lower bound of the binding energy of the pair of spin one
g_I = 0.5  ground state E_b/E_Ry = 0.991589323   next state 0.248946416   mean radius/r_B = 1.512707   with the hard core of its contact terms (radius/r_B = 0.000181): 0.990987608   (other estimate: 0.991006806)
g_I = 1    ground state E_b/E_Ry = 0.971743601   next state 0.246442614   mean radius/r_B = 1.543430   with the hard core of its contact terms (radius/r_B = 0.000725): 0.969771580   (other estimate: 0.969834449)
g_I = 1.5  ground state E_b/E_Ry = 0.946174016   next state 0.243179338   mean radius/r_B = 1.584633   with the hard core of its contact terms (radius/r_B = 0.001631): 0.942519621   (other estimate: 0.942636067)
g_I = 2    ground state E_b/E_Ry = 0.918173622   next state 0.239556088   mean radius/r_B = 1.632007   with the hard core of its contact terms (radius/r_B = 0.002899): 0.912767401   (other estimate: 0.912939649)
g_I = 3    ground state E_b/E_Ry = 0.861359049   next state 0.232034514   mean radius/r_B = 1.736262   with the hard core of its contact terms (radius/r_B = 0.006523): 0.852645693   (other estimate: 0.852923559)
g_I = 4    ground state E_b/E_Ry = 0.807935636   next state 0.224734860   mean radius/r_B = 1.845854   with the hard core of its contact terms (radius/r_B = 0.011596): 0.796376752   (other estimate: 0.796746141)

Spin zero and spin one with the same hard core (radius in units of 1/k_max); E_b/E_Ry of the ground state
g_I    core        spin zero      spin one, central       spin one, tensor     spin one, tensor, next
0.5    1         0.974047422            0.988064608            1.107445545                0.262878385
0.5    1.5       0.972768604            0.986315103            1.000305774                0.250039673
0.5    2         0.971477744            0.984574738            0.992659887                0.249081071
0.5    3         0.968867714            0.981122108            0.985448223                0.248171454
1      1         0.922560396            0.960257192            1.335573750                0.287061900
1      1.5       0.919327239            0.954625930            0.993893560                0.249252376
1      2         0.916001855            0.949075337            0.970233857                0.246248319
1      3         0.909142536            0.938220322            0.948295298                0.243410325
1.5    1         0.866233657            0.924999310            1.482150854                0.300811215
1.5    1.5       0.861303857            0.914751148            0.976017230                0.247037242
1.5    2         0.856119798            0.904750648            0.935873330                0.241819372
1.5    3         0.845192344            0.885498477            0.898825026                0.236846642
2      1         0.812272526            0.886982145            1.498013632                0.302380888
2      1.5       0.805965654            0.872071714            0.947559282                0.243447167
2      2         0.799181415            0.857668339            0.894177721                0.236281604
2      3         0.784590486            0.830378938            0.844562460                0.229323344
3      1         0.718211266            0.811381001            1.353375457                0.289471559
3      1.5       0.709788939            0.788033458            0.871498657                0.233414670
3      2         0.700344189            0.765928633            0.803220446                0.223488105
3      3         0.679402374            0.725347795            0.737487630                0.213340183
4      1         0.642128237            0.741850961            1.171254926                0.271164408
4      1.5       0.632026863            0.711639418            0.787989513                0.221565022
4      2         0.620317714            0.683600954            0.715500132                0.210070247
4      3         0.593950295            0.633685588            0.642502154                0.197669442
K6  verified  for every gauge coupling and every radius of the hard core: spin one (central force only) is bound more strongly than spin zero, and the tensor force increases the binding energy; accuracy of the coupled eigenvalues (difference of two extrapolations, larger outer radius): 4.48e-10

The radius of the hard core below which the forces of short range alone (zeugon switched off) bind the pair of spin one
g_I = 0.5  critical radius of the core = 0.936853 / k_max
g_I = 1    critical radius of the core = 0.917942 / k_max
g_I = 1.5  critical radius of the core = 0.896365 / k_max
g_I = 2    critical radius of the core = 0.874231 / k_max
g_I = 3    critical radius of the core = 0.831445 / k_max
g_I = 4    critical radius of the core = 0.792282 / k_max

Below the critical radius: the lowest state of the pair of spin one (zeugon switched on)
g_I = 1    core 0.9/k_max:  E_b/E_Ry =        59.3100   E_b = 0.002514 k_max = 0.0059 m_star
g_I = 1    core 0.8/k_max:  E_b/E_Ry =      1090.8351   E_b = 0.046233 k_max = 0.1079 m_star
g_I = 1    core 0.7/k_max:  E_b/E_Ry =      5716.1193   E_b = 0.242268 k_max = 0.5656 m_star
g_I = 2    core 0.9/k_max:  E_b/E_Ry =         6.0164   E_b = 0.004080 k_max = 0.0095 m_star
g_I = 2    core 0.8/k_max:  E_b/E_Ry =        63.7214   E_b = 0.043212 k_max = 0.1009 m_star
g_I = 2    core 0.7/k_max:  E_b/E_Ry =       341.7827   E_b = 0.231774 k_max = 0.5411 m_star

K3  verified  largest difference of the two extrapolated values of an eigenvalue, or change by a larger outer radius: 1.67e-11

The density of the benchmark in the units of the pair
benchmark: Fermi momentum k_F                                                                      0.4201432070
benchmark: density of the unpaired gas, 2 k_F^3/(3 pi^2)                                           0.0050095767
g_I = 0.5  (density of the benchmark) x r_B^3 = 4.1448e6     k_F r_B = 394.424
g_I = 1    (density of the benchmark) x r_B^3 = 6.4762e4     k_F r_B = 98.606
g_I = 1.5  (density of the benchmark) x r_B^3 = 5.6855e3     k_F r_B = 43.825
g_I = 2    (density of the benchmark) x r_B^3 = 1.0119e3     k_F r_B = 24.651
g_I = 3    (density of the benchmark) x r_B^3 = 8.8836e1     k_F r_B = 10.956
g_I = 4    (density of the benchmark) x r_B^3 = 1.5811e1     k_F r_B = 6.163

written reports/pair/bound_rust.tsv, bound_table_rust.tsv, bound_scan_rust.tsv, bound_wave_rust.tsv, bound_spin_rust.tsv, bound_spin1_central_rust.tsv, bound_core_scan_rust.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

### A.5 The bound pairs by the variational method: the Python program `pair_bound.py` (checks V1 to V6)

<!-- GQ:FILE code/python/pair_bound.py -->
File `code/python/pair_bound.py`:

```
lines    532
bytes    26965
sha256   5f4fac6787b009113bef449880bb3d7fd40017f62d3d199acc60a7293e507a14
```

~~~~
#!/usr/bin/env python3
"""
pair_bound.py -- PROJECT gq: one member (+) and one member (-) of the dark spinor as a bound state
of two slow particles held together by the zeugon, in the state of spin zero (the pair of the
project) and in the state of spin one.  The method is different from that of the Rust program
pair_bound (which follows the solution of the differential equation outward and counts its nodes):
here the wave function is a sum of basis functions and the energy is the lowest eigenvalue of a
matrix (the variational method of Rayleigh and Ritz).

THE EQUATIONS (units of the pair: length = the Bohr radius r_B = 32 pi/(g_I^2 m_star), energy = the
Rydberg energy E_Ry = 1/(m_star r_B^2); rho = r/r_B; eps = E_b/E_Ry the binding energy; sigma = m_Y r_B):
  one state (spin zero; or spin one with the central force only), u(rho) = rho x wave function:
    -u'' + V(rho) u = -eps u,     V(rho) = -(2/rho) (1 - gamma exp(-sigma rho)),
    u(rho_c) = 0 (rho_c = 0, or the radius of a hard core),
    gamma = 2 (1 + sin^2 theta_star) for spin zero, (4/3) sin^2 theta_star - 2 cos^2 theta_star for spin one;
  spin one with the tensor force, which couples the state without orbital angular momentum (u) to the
  state with orbital angular momentum two (w), v_C = V with the gamma of spin one,
  v_T = -(4/3) sin^2 theta_star (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho):
    -u'' + v_C u + sqrt8 v_T w = -eps u ,
    -w'' + (6/rho^2 + v_C - 2 v_T) w + sqrt8 v_T u = -eps w ,       u(rho_c) = w(rho_c) = 0 .
  (The forces are the checks F7, F8 of check_pair_forces.wls and W3 to W8 of check_pair_spin1.wls.)

METHOD A (one state): functions of Laguerre type.  With t = rho - rho_c and z = 2 beta t the basis is
    S_n(z) = z exp(-z/2) L_n(z),    n = 0, 1, ..., N-1,
where L_n is the Laguerre polynomial with upper index 1 (L_0 = 1, L_1 = 2 - z,
(n+1) L_{n+1} = (2n+2-z) L_n - (n+1) L_{n-1}).  They vanish at z = 0 and obey
    S_n'' = (1/4 - (n+1)/z) S_n,   Int S_m S_n dz/z = (n+1) delta_mn,
    O_mn = Int S_m S_n dz = (2n+2)(n+1) delta_mn - (n+1)(n+2) delta_{m,n+1} - n(n+1) delta_{m,n-1}.
In this basis  -u'' + V u = E u  becomes  (K + W) c = E O c  with
    K_mn = beta^2 (4 (n+1)^2 delta_mn - O_mn),      W_mn = Int S_m(z) S_n(z) V(rho_c + z/(2 beta)) dz.
W is computed by Gauss-Legendre quadrature on many panels; for rho_c = 0 the part -2/rho of V is
put in exactly, W = -4 beta (n+1) delta_mn.

METHOD B (two coupled states with a hard core): piecewise cubic functions of the logarithm of the radius.
With x = ln(rho/rho_c) and (u, w) = sqrt(rho) y(x) the equations are
    -y'' + P(x) y = -eps rho^2 y,     P = rho^2 {{v_C, sqrt8 v_T}, {sqrt8 v_T, v_C - 2 v_T + 6/rho^2}} + 1/4,
with y = 0 at x = 0 (the hard core) and at x = ln(rho_max/rho_c) (far outside; a trial function that vanishes
there is allowed, so the bound stays a bound).  On a uniform grid in x the trial functions are the cubic
polynomials on each interval that are fixed by the values and the slopes of y at the grid points (Hermite
finite elements).  The eigenvalue problem  A c = E B c,  A = Int (y'.y' + y.P y) dx,  B = Int rho^2 y.y dx,
has matrices with a narrow band.  The same method with the tensor force switched off treats one state.

IN BOTH METHODS the eigenvalues are found by bisection: the number of eigenvalues below a trial value E is
the number of negative pivots in the elimination of H - E O (Sylvester's law of inertia).  The lowest
eigenvalue of a variational calculation lies above the true energy, so the binding energy found here is a
LOWER bound that rises towards the true value as the basis grows; the program prints it for several sizes.

CHECKS
  V1  hydrogen (gamma = 0, rho_c = 0): eps = 1 and 1/4, exactly in the basis A for beta = 1 and 1/2
  V2  the binding energy grows with N (variational principle) and its last change is below 5e-8
  V3  the values agree with those of the Rust program to 5e-8 or better, and never exceed them by more
      than 1e-9 (the Rust values are not bounds; their own error estimate is 1e-11; the elements of the
      matrices here reach 10^6, so that rounding errors of the elimination of the size 1e-10 are expected)
  V4  method B on the hydrogen problem with a hard core of radius 0.001: agreement with the Rust program to 1e-8
  V5  spin one, central force only (method A): agreement with the Rust program as in V3
  V6  spin zero and spin one with the same hard core (1, 1.5, 2 and 3 times 1/k_max), spin one with and
      without the tensor force (method B): every value agrees with the Rust program to 2e-7, none exceeds it
      by more than 2e-9, and none falls when the grid is made finer

The scale beta of the basis A is 5 for the ground states and 2.5 for the next state: a basis function then
falls off faster than the wave function, which costs more functions at large distances but resolves the
small region near the origin in which the heavy bosons and the hard core act.  (With beta = 1.5 and 48
functions the binding energy for g_I = 0.5 was still 1.5e-7 too low; this was seen in the comparison
with the Rust program and is the reason for the larger scale.)  For the coupled problem the basis A needs
far more functions than can be handled here, because the tensor force acts at distances a thousand times
smaller than the size of the pair (with 64 functions the binding energy was still 0.005 too low for
g_I = 0.5); this is the reason for method B, whose grid is uniform in the logarithm of the radius.

USE:    python3 code/python/pair_bound.py      (standard library only; about one minute)
OUTPUT: reports/pair/bound_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path


def gauss_legendre(n: int) -> tuple[list[float], list[float]]:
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


GL_X, GL_W = gauss_legendre(24)


def quadrature_points(z_small: float, z_max: float) -> tuple[list[float], list[float]]:
    """Panels: [0, z_small], then panels that grow by the factor 1.5 until they are 5 wide, then width 5."""
    edges = [0.0, z_small]
    while edges[-1] < z_max:
        width = min(0.5 * edges[-1], 5.0)
        edges.append(edges[-1] + width)
    zs, ws = [], []
    for a, b in zip(edges[:-1], edges[1:]):
        half, mid = 0.5 * (b - a), 0.5 * (a + b)
        for x, w in zip(GL_X, GL_W):
            zs.append(mid + half * x)
            ws.append(half * w)
    return zs, ws


def basis_values(n_basis: int, zs: list[float]) -> list[list[float]]:
    """values[n][q] = S_n(z_q) = z exp(-z/2) L_n(z), by the recurrence of the Laguerre polynomials."""
    out = [[0.0] * len(zs) for _ in range(n_basis)]
    for q, z in enumerate(zs):
        pref = z * math.exp(-0.5 * z)
        l0, l1 = 1.0, 2.0 - z
        out[0][q] = pref * l0
        if n_basis > 1:
            out[1][q] = pref * l1
        for n in range(1, n_basis - 1):
            l0, l1 = l1, ((2 * n + 2 - z) * l1 - (n + 1) * l0) / (n + 1)
            out[n + 1][q] = pref * l1
    return out


def overlap(n_basis: int) -> list[list[float]]:
    o = [[0.0] * n_basis for _ in range(n_basis)]
    for n in range(n_basis):
        o[n][n] = (2 * n + 2) * (n + 1)
        if n + 1 < n_basis:
            o[n + 1][n] = o[n][n + 1] = -(n + 1) * (n + 2)
    return o


def matrices(n_basis: int, beta: float, gamma: float, sigma: float, core: float):
    """The matrices H = K + W, O, and R (the radius rho), all in the basis S_n."""
    z_max = 4.0 * n_basis + 80.0
    z_small = 0.25 * min(1.0 / n_basis, 2.0 * beta / max(sigma, 1.0))
    zs, ws = quadrature_points(z_small, z_max)
    vals = basis_values(n_basis, zs)
    o = overlap(n_basis)
    if core == 0.0:
        pot = [(2.0 * gamma / (z / (2.0 * beta))) * math.exp(-sigma * z / (2.0 * beta)) * w for z, w in zip(zs, ws)]
    else:
        pot = [-(2.0 / (core + z / (2.0 * beta))) * (1.0 - gamma * math.exp(-sigma * (core + z / (2.0 * beta)))) * w
               for z, w in zip(zs, ws)]
    rad = [(core + z / (2.0 * beta)) * w for z, w in zip(zs, ws)]
    h = [[0.0] * n_basis for _ in range(n_basis)]
    r = [[0.0] * n_basis for _ in range(n_basis)]
    weighted_pot = [[v * p for v, p in zip(vals[n], pot)] for n in range(n_basis)]
    weighted_rad = [[v * p for v, p in zip(vals[n], rad)] for n in range(n_basis)]
    for m in range(n_basis):
        for n in range(m, n_basis):
            w_mn = math.sumprod(vals[m], weighted_pot[n])
            k_mn = beta * beta * ((4.0 * (n + 1) ** 2 if m == n else 0.0) - o[m][n])
            if core == 0.0 and m == n:
                w_mn += -4.0 * beta * (n + 1)
            h[m][n] = h[n][m] = k_mn + w_mn
            r[m][n] = r[n][m] = math.sumprod(vals[m], weighted_rad[n])
    return h, o, r


def count_below(h: list[list[float]], o: list[list[float]], energy: float) -> int:
    """Number of eigenvalues of H c = E O c below `energy`: negative pivots of H - energy O."""
    n = len(h)
    a = [[h[i][j] - energy * o[i][j] for j in range(n)] for i in range(n)]
    negative = 0
    for k in range(n):
        piv = a[k][k]
        if piv == 0.0:
            piv = 1e-300
        if piv < 0.0:
            negative += 1
        row_k = a[k]
        for i in range(k + 1, n):
            f = a[i][k] / piv
            if f != 0.0:
                row_i = a[i]
                for j in range(k + 1, n):
                    row_i[j] -= f * row_k[j]
    return negative


def eigenvalue(h, o, level: int) -> float:
    """The eigenvalue number `level` (0: lowest), by bisection on the count."""
    lo, hi = -4.0, 0.0
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        if count_below(h, o, mid) > level:
            hi = mid
        else:
            lo = mid
    return 0.5 * (lo + hi)


def solve(a: list[list[float]], b: list[float]) -> list[float]:
    """Gaussian elimination with partial pivoting."""
    n = len(b)
    m = [row[:] + [b[i]] for i, row in enumerate(a)]
    for k in range(n):
        p = max(range(k, n), key=lambda i: abs(m[i][k]))
        m[k], m[p] = m[p], m[k]
        for i in range(k + 1, n):
            f = m[i][k] / m[k][k]
            if f != 0.0:
                for j in range(k, n + 1):
                    m[i][j] -= f * m[k][j]
    x = [0.0] * n
    for i in range(n - 1, -1, -1):
        x[i] = (m[i][n] - sum(m[i][j] * x[j] for j in range(i + 1, n))) / m[i][i]
    return x


def mean_radius(h, o, r, energy: float) -> float:
    """<rho> in the eigenvector that belongs to `energy` (two steps of inverse iteration)."""
    n = len(h)
    shifted = [[h[i][j] - (energy - 1e-7) * o[i][j] for j in range(n)] for i in range(n)]
    c = [1.0] * n
    for _ in range(3):
        rhs = [sum(o[i][j] * c[j] for j in range(n)) for i in range(n)]
        c = solve(shifted, rhs)
        norm = math.sqrt(sum(c[i] * o[i][j] * c[j] for i in range(n) for j in range(n)))
        c = [x / norm for x in c]
    return sum(c[i] * r[i][j] * c[j] for i in range(n) for j in range(n))


# ---------------------------------------------------------------------------
# method B: piecewise cubic functions of x = ln(rho/rho_c) for two coupled states
# ---------------------------------------------------------------------------
ROOT8 = math.sqrt(8.0)
GL6_X, GL6_W = gauss_legendre(6)
BAND = 7        # each grid point has four unknowns (two functions, value and slope), coupled to those of its neighbours


def banded_matrices(gamma: float, ten: float, sigma: float, core: float, rho_max: float, dx: float):
    """The band matrices A and B of method B; a[i][k] is the element (i, i+k)."""
    n_el = int(round(math.log(rho_max / core) / dx))
    dx = math.log(rho_max / core) / n_el
    # unknown number of (grid point, function, kind); kind 0: value, 1: slope; the values at the two ends are zero
    index: dict[tuple[int, int, int], int] = {}
    for node in range(n_el + 1):
        for fn in (0, 1):
            for kind in (0, 1):
                if kind == 0 and node in (0, n_el):
                    continue
                index[(node, fn, kind)] = len(index)
    n = len(index)
    a = [[0.0] * (BAND + 1) for _ in range(n)]
    b = [[0.0] * (BAND + 1) for _ in range(n)]
    for el in range(n_el):
        for xg, wg in zip(GL6_X, GL6_W):
            xi = 0.5 * (xg + 1.0)
            weight = 0.5 * wg * dx
            rho = core * math.exp((el + xi) * dx)
            e = math.exp(-sigma * rho)
            v_c = -(2.0 / rho) * (1.0 - gamma * e)
            sr = sigma * rho
            v_t = -ten * (1.0 / rho) * (1.0 + 3.0 / sr + 3.0 / (sr * sr)) * e
            r2 = rho * rho
            pot = ((r2 * v_c + 0.25, r2 * ROOT8 * v_t), (r2 * ROOT8 * v_t, r2 * (v_c - 2.0 * v_t) + 6.25))
            # the four cubic functions of one interval and their derivatives: value and slope at the left end, at the right end
            hv = (1 - 3 * xi ** 2 + 2 * xi ** 3, dx * (xi - 2 * xi ** 2 + xi ** 3), 3 * xi ** 2 - 2 * xi ** 3, dx * (-xi ** 2 + xi ** 3))
            hd = ((-6 * xi + 6 * xi ** 2) / dx, 1 - 4 * xi + 3 * xi ** 2, (6 * xi - 6 * xi ** 2) / dx, -2 * xi + 3 * xi ** 2)
            local = [(index.get((el + s // 2, fn, s % 2), -1), s, fn) for fn in (0, 1) for s in range(4)]
            for i, si, fi in local:
                if i < 0:
                    continue
                for j, sj, fj in local:
                    if j < i:
                        continue
                    val = hv[si] * hv[sj] * pot[fi][fj]
                    if fi == fj:
                        val += hd[si] * hd[sj]
                        b[i][j - i] += weight * r2 * hv[si] * hv[sj]
                    a[i][j - i] += weight * val
    return a, b


def count_below_banded(a, b, energy: float) -> int:
    """Number of eigenvalues of A c = E B c below `energy` (band matrices): negative pivots of A - energy B."""
    n = len(a)
    m = [[x - energy * y for x, y in zip(ra, rb)] for ra, rb in zip(a, b)]
    negative = 0
    for i in range(n):
        row = m[i]
        piv = row[0]
        if piv == 0.0:
            piv = 1e-300
        if piv < 0.0:
            negative += 1
        for k in range(1, min(BAND, n - 1 - i) + 1):
            f = row[k] / piv
            if f != 0.0:
                target = m[i + k]
                for l in range(k, BAND + 1):
                    target[l - k] -= f * row[l]
    return negative


def eigenvalue_banded(a, b, level: int) -> float:
    lo, hi = -8.0, 0.0
    for _ in range(46):
        mid = 0.5 * (lo + hi)
        if count_below_banded(a, b, mid) > level:
            hi = mid
        else:
            lo = mid
    return 0.5 * (lo + hi)


def binding_b(gamma: float, ten: float, sigma: float, core: float, level: int, dx: float) -> float:
    """Binding energy number `level` by method B."""
    rho_max = 45.0 if level == 0 else 90.0
    a, b = banded_matrices(gamma, ten, sigma, core, rho_max, dx)
    return -eigenvalue_banded(a, b, level)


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

    fb = read_table(root / "reports" / "dark" / "first_breaking_python.tsv")
    m = fb["m_star"]
    ups = fb["upsilon_star (minimum of V)"]
    gp = fb["G_P (broken benchmark)"]
    # the decay constant f and the mass of the heavy bosons, from the formulas of the model
    f2 = (m * m / (4.0 * math.pi ** 2)) * (math.log(1.0 + 1.0 / (m * m)) - 1.0 / (1.0 + m * m))
    my_g = (ups / m) * math.sqrt(f2)
    s2 = (ups / m) ** 2
    gamma = 2.0 * (1.0 + s2)
    sigma_g = 32.0 * math.pi * my_g / m
    rb_g2 = 32.0 * math.pi / m
    v_c = 1.0 / (2.0 * f2) - gp * s2
    r_c = (m * v_c / (4.0 * math.pi)) / (1.0 + m * v_c / (2.0 * math.pi ** 2))

    print("THE PAIR OF TWO DARK SPINORS AS A BOUND STATE: variational computation")
    print()

    def put(name: str, x: float) -> None:
        print(f"{name:<98} {x:16.10f}")
        rows.append((name, f"{x:.12e}"))

    put("gamma = 2 (1 + sin^2 theta_star)", gamma)
    put("sigma times g_I", sigma_g)
    put("contact strength V_c = 1/(2 f^2) - G_P sin^2 theta_star", v_c)
    put("scattering length of the contact terms, kinetic energy q^2/m_star: r_c", r_c)

    # ---- V1: hydrogen ----
    h, o, _ = matrices(8, 1.0, 0.0, 1.0, 0.0)
    e_1s = -eigenvalue(h, o, 0)
    h, o, _ = matrices(8, 0.5, 0.0, 1.0, 0.0)
    e_2s = -eigenvalue(h, o, 1)
    v1 = max(abs(e_1s - 1.0), abs(e_2s - 0.25))
    print(f"V1  {'verified' if v1 < 1e-12 else 'FAILS'}  hydrogen: eps = {e_1s:.14f} (exact 1), {e_2s:.14f} (exact 1/4); largest error {v1:.2e}")
    all_ok = all_ok and v1 < 1e-12
    rows.append(("check V1: hydrogen, largest error of the two lowest eigenvalues", f"{v1:.3e}"))

    rust_path = root / "reports" / "pair" / "bound_rust.tsv"
    rust = read_table(rust_path) if rust_path.exists() else {}
    worst_growth, worst_last, worst_diff, worst_above = 0.0, 0.0, 0.0, 0.0
    sizes = (48, 72, 96)
    print()
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        core = r_c / (rb_g2 / (g * g))
        tag = f"g_I = {g:g}: "
        results: dict[str, list[float]] = {"ground": [], "next": [], "core": []}
        radius = 0.0
        for n_basis in sizes:
            h, o, r = matrices(n_basis, 5.0, gamma, sigma, 0.0)
            e0 = eigenvalue(h, o, 0)
            results["ground"].append(-e0)
            if n_basis == sizes[-1]:
                radius = mean_radius(h, o, r, e0)
            h, o, _ = matrices(n_basis, 2.5, gamma, sigma, 0.0)
            results["next"].append(-eigenvalue(h, o, 1))
            h, o, _ = matrices(n_basis, 5.0, gamma, sigma, core)
            results["core"].append(-eigenvalue(h, o, 0))
        print(f"g_I = {g:<4g} sigma = {sigma:8.4f}")
        for key, label in (("ground", "ground state: E_b/E_Ry"), ("next", "next state of the same kind: E_b/E_Ry"),
                           ("core", "ground state with the hard core: E_b/E_Ry")):
            vals = results[key]
            print(f"          {label:<42} N = {sizes[0]}: {vals[0]:.10f}   N = {sizes[1]}: {vals[1]:.10f}   N = {sizes[2]}: {vals[2]:.10f}")
            rows.append((tag + label, f"{vals[2]:.12e}"))
            # variational principle: the binding energy may not fall when the basis grows
            worst_growth = max(worst_growth, vals[0] - vals[1], vals[1] - vals[2])
            worst_last = max(worst_last, abs(vals[2] - vals[1]))
            name = tag + {"ground": "ground state: E_b/E_Ry", "next": "next state of the same kind: E_b/E_Ry",
                          "core": "ground state with the hard core: E_b/E_Ry"}[key]
            if name in rust:
                worst_diff = max(worst_diff, abs(vals[2] - rust[name]))
                worst_above = max(worst_above, vals[2] - rust[name])
        print(f"          ground state: mean radius in units of r_B   {radius:.8f}")
        rows.append((tag + "ground state: mean radius in units of r_B", f"{radius:.12e}"))
        name = tag + "ground state: mean radius in units of r_B"
        if name in rust:
            worst_diff = max(worst_diff, abs(radius - rust[name]) * 1e-2)   # the radius is compared to 1e-5

    print()
    v2 = worst_growth < 1e-11 and worst_last < 5e-8
    print(f"V2  {'verified' if v2 else 'FAILS'}  the binding energy never falls when the basis grows (largest fall {max(worst_growth, 0.0):.1e}); last change at most {worst_last:.2e}")
    all_ok = all_ok and v2
    rows.append(("check V2: largest change of a binding energy between the two largest bases", f"{worst_last:.3e}"))
    if rust:
        v3 = worst_diff < 5e-8 and worst_above < 1e-9
        print(f"V3  {'verified' if v3 else 'FAILS'}  largest difference from the Rust program {worst_diff:.2e}; largest excess over it {max(worst_above, 0.0):.2e}")
        all_ok = all_ok and v3
        rows.append(("check V3: largest difference of a binding energy from the Rust program", f"{worst_diff:.3e}"))
    else:
        print("the table of the Rust program is not there; comparison skipped")
        all_ok = False

    # ---- the pair of spin one ----
    print()
    print("THE PAIR OF SPIN ONE")
    c2 = 1.0 - s2
    gamma1 = 4.0 * s2 / 3.0 - 2.0 * c2
    ten = 4.0 * s2 / 3.0
    v_c1 = 1.0 / (6.0 * f2) - gp * s2
    r_c1 = (m * v_c1 / (4.0 * math.pi)) / (1.0 + m * v_c1 / (2.0 * math.pi ** 2))
    put("spin one: gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star", gamma1)
    put("spin one: strength (4/3) sin^2 theta_star of the tensor force", ten)
    put("spin one: contact strength V_c1 = 1/(6 f^2) - G_P sin^2 theta_star", v_c1)
    put("spin one: scattering length of the contact terms, kinetic energy q^2/m_star", r_c1)

    # ---- V4: method B on hydrogen with a hard core ----
    name = "check K4: hydrogen with a hard core of radius 0.001, eigenvalue"
    e_b = binding_b(0.0, 0.0, 1.0, 1.0e-3, 0, 0.04)
    if name in rust:
        v4 = abs(e_b - rust[name])
        print(f"V4  {'verified' if v4 < 1e-8 else 'FAILS'}  method B, hydrogen with a hard core of radius 0.001: eps = {e_b:.12f}, Rust program {rust[name]:.12f}, difference {v4:.2e}")
        all_ok = all_ok and v4 < 1e-8
        rows.append(("check V4: method B, hydrogen with a hard core of radius 0.001, difference from the Rust program", f"{v4:.3e}"))
    else:
        all_ok = False

    # ---- V5: spin one, central force only, method A ----
    print()
    print("Spin one, central force only (method A)")
    w5_diff, w5_above, w5_last, w5_growth = 0.0, 0.0, 0.0, 0.0
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        core1 = r_c1 / (rb_g2 / (g * g))
        tag = f"g_I = {g:g}: spin one, central force only: "
        res: dict[str, list[float]] = {"ground state: E_b/E_Ry": [], "next state of the same kind: E_b/E_Ry": [], "ground state with the hard core: E_b/E_Ry": []}
        for n_basis in sizes:
            h, o, _ = matrices(n_basis, 5.0, gamma1, sigma, 0.0)
            res["ground state: E_b/E_Ry"].append(-eigenvalue(h, o, 0))
            h, o, _ = matrices(n_basis, 2.5, gamma1, sigma, 0.0)
            res["next state of the same kind: E_b/E_Ry"].append(-eigenvalue(h, o, 1))
            h, o, _ = matrices(n_basis, 5.0, gamma1, sigma, core1)
            res["ground state with the hard core: E_b/E_Ry"].append(-eigenvalue(h, o, 0))
        print(f"g_I = {g:<4g}")
        for label, vals in res.items():
            print(f"          {label:<42} N = {sizes[0]}: {vals[0]:.10f}   N = {sizes[1]}: {vals[1]:.10f}   N = {sizes[2]}: {vals[2]:.10f}")
            rows.append((tag + label, f"{vals[2]:.12e}"))
            w5_growth = max(w5_growth, vals[0] - vals[1], vals[1] - vals[2])
            w5_last = max(w5_last, abs(vals[2] - vals[1]))
            if tag + label in rust:
                w5_diff = max(w5_diff, abs(vals[2] - rust[tag + label]))
                w5_above = max(w5_above, vals[2] - rust[tag + label])
            else:
                all_ok = False
    v5 = w5_diff < 5e-8 and w5_above < 1e-9 and w5_growth < 1e-11 and w5_last < 5e-8
    print(f"V5  {'verified' if v5 else 'FAILS'}  spin one, central force only: largest difference from the Rust program {w5_diff:.2e}; largest excess over it {max(w5_above, 0.0):.2e}; last change with the size of the basis {w5_last:.2e}")
    all_ok = all_ok and v5
    rows.append(("check V5: spin one, central force only, largest difference of a binding energy from the Rust program", f"{w5_diff:.3e}"))

    # ---- V6: spin zero and spin one with the same hard core, method B ----
    print()
    print("Spin zero and spin one with the same hard core (radius in units of 1/k_max), method B; E_b/E_Ry")
    print(f"{'g_I':<5} {'core':<5} {'spin zero':>14} {'spin one, central':>20} {'spin one, tensor':>20} {'the same, coarser grid':>24} {'tensor, next state':>20}")
    w6_diff, w6_above, w6_fall = 0.0, 0.0, 0.0
    fine, coarse = 0.04, 0.08
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        for rc in (1.0, 1.5, 2.0, 3.0):
            core = rc / rb
            tag = f"g_I = {g:g}, hard core {rc:g}/k_max: "
            e_s0 = binding_b(gamma, 0.0, sigma, core, 0, fine)
            e_s1 = binding_b(gamma1, 0.0, sigma, core, 0, fine)
            e_t0 = binding_b(gamma1, ten, sigma, core, 0, fine)
            e_t0c = binding_b(gamma1, ten, sigma, core, 0, coarse)
            e_t1 = binding_b(gamma1, ten, sigma, core, 1, fine)
            print(f"{g:<5g} {rc:<5g} {e_s0:14.9f} {e_s1:20.9f} {e_t0:20.9f} {e_t0c:24.9f} {e_t1:20.9f}")
            w6_fall = max(w6_fall, e_t0c - e_t0)
            for label, val in (("spin zero: E_b/E_Ry", e_s0), ("spin one, central force only: E_b/E_Ry", e_s1),
                               ("spin one with the tensor force: E_b/E_Ry", e_t0), ("spin one with the tensor force, next state: E_b/E_Ry", e_t1)):
                rows.append((tag + label, f"{val:.12e}"))
                if tag + label in rust:
                    w6_diff = max(w6_diff, abs(val - rust[tag + label]))
                    w6_above = max(w6_above, val - rust[tag + label])
                else:
                    all_ok = False
    v6 = w6_diff < 2e-7 and w6_above < 2e-9 and w6_fall < 1e-11
    print(f"V6  {'verified' if v6 else 'FAILS'}  spin zero and spin one with the same hard core: largest difference from the Rust program {w6_diff:.2e}; largest excess over it {max(w6_above, 0.0):.2e}; no value falls on the finer grid (largest fall {max(w6_fall, 0.0):.1e})")
    all_ok = all_ok and v6
    rows.append(("check V6: spin zero and spin one with the same hard core, largest difference of a binding energy from the Rust program", f"{w6_diff:.3e}"))

    out = root / "reports" / "pair"
    out.mkdir(parents=True, exist_ok=True)
    with open(out / "bound_python.tsv", "w") as fh:
        fh.write("quantity\tvalue\n")
        for a, b in rows:
            fh.write(f"{a}\t{b}\n")
        fh.write(f"all checks pass (1 = yes)\t{1 if all_ok else 0}\n")
    print()
    print("written reports/pair/bound_python.tsv")
    print("ALL CHECKS VERIFIED" if all_ok else "SOME CHECK FAILS")
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_bound_python -->
Execution record of the program `pair_bound_python`:

```
program         pair_bound_python
language        Python
command         timeout -k 10 360 python3 code/python/pair_bound.py
started (UTC)   2026-12-05T12:18:31Z
run time        30 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    106
output sha256   0747a76c96cf735508caadeba5944da51e0cf7ebb6340ab1d6ab517b2cbdf7e6
```

Complete output of this execution (standard output and error output):

~~~~
THE PAIR OF TWO DARK SPINORS AS A BOUND STATE: variational computation

gamma = 2 (1 + sin^2 theta_star)                                                                       3.9727490267
sigma times g_I                                                                                       16.0420092737
contact strength V_c = 1/(2 f^2) - G_P sin^2 theta_star                                               75.9703821357
scattering length of the contact terms, kinetic energy q^2/m_star: r_c                                 0.9777239550
V1  verified  hydrogen: eps = 1.00000000000000 (exact 1), 0.25000000000000 (exact 1/4); largest error 0.00e+00

g_I = 0.5  sigma =  32.0840
          ground state: E_b/E_Ry                     N = 48: 0.9765542261   N = 72: 0.9765542261   N = 96: 0.9765542261
          next state of the same kind: E_b/E_Ry      N = 48: 0.2470445842   N = 72: 0.2470445842   N = 96: 0.2470445842
          ground state with the hard core: E_b/E_Ry  N = 48: 0.9741040592   N = 72: 0.9741040686   N = 96: 0.9741040716
          ground state: mean radius in units of r_B   1.53599558
g_I = 1    sigma =  16.0420
          ground state: E_b/E_Ry                     N = 48: 0.9286248251   N = 72: 0.9286248251   N = 96: 0.9286248251
          next state of the same kind: E_b/E_Ry      N = 48: 0.2408438896   N = 72: 0.2408438896   N = 96: 0.2408438896
          ground state with the hard core: E_b/E_Ry  N = 48: 0.9227019233   N = 72: 0.9227019305   N = 96: 0.9227019318
          ground state: mean radius in units of r_B   1.61512595
g_I = 1.5  sigma =  10.6947
          ground state: E_b/E_Ry                     N = 48: 0.8749753223   N = 72: 0.8749753223   N = 96: 0.8749753223
          next state of the same kind: E_b/E_Ry      N = 48: 0.2336329963   N = 72: 0.2336329963   N = 96: 0.2336329963
          ground state with the hard core: E_b/E_Ry  N = 48: 0.8664463201   N = 72: 0.8664463217   N = 96: 0.8664463218
          ground state: mean radius in units of r_B   1.71380454
g_I = 2    sigma =   8.0210
          ground state: E_b/E_Ry                     N = 48: 0.8227870721   N = 72: 0.8227870721   N = 96: 0.8227870721
          next state of the same kind: E_b/E_Ry      N = 48: 0.2263208041   N = 72: 0.2263208041   N = 96: 0.2263208041
          ground state with the hard core: E_b/E_Ry  N = 48: 0.8125403553   N = 72: 0.8125403555   N = 96: 0.8125403555
          ground state: mean radius in units of r_B   1.82195799
g_I = 3    sigma =   5.3473
          ground state: E_b/E_Ry                     N = 48: 0.7305873659   N = 72: 0.7305873659   N = 96: 0.7305873659
          next state of the same kind: E_b/E_Ry      N = 48: 0.2125967411   N = 72: 0.2125967412   N = 96: 0.2125967412
          ground state with the hard core: E_b/E_Ry  N = 48: 0.7185579902   N = 72: 0.7185579902   N = 96: 0.7185579902
          ground state: mean radius in units of r_B   2.05030968
g_I = 4    sigma =   4.0105
          ground state: E_b/E_Ry                     N = 48: 0.6553054294   N = 72: 0.6553054295   N = 96: 0.6553054295
          next state of the same kind: E_b/E_Ry      N = 48: 0.2005138184   N = 72: 0.2005138186   N = 96: 0.2005138186
          ground state with the hard core: E_b/E_Ry  N = 48: 0.6425326165   N = 72: 0.6425326166   N = 96: 0.6425326166
          ground state: mean radius in units of r_B   2.28392300

V2  verified  the binding energy never falls when the basis grows (largest fall 0.0e+00); last change at most 2.98e-09
V3  verified  largest difference from the Rust program 2.37e-09; largest excess over it 2.95e-10

THE PAIR OF SPIN ONE
spin one: gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star                                        1.2879150445
spin one: strength (4/3) sin^2 theta_star of the tensor force                                          1.3151660178
spin one: contact strength V_c1 = 1/(6 f^2) - G_P sin^2 theta_star                                     5.5959704450
spin one: scattering length of the contact terms, kinetic energy q^2/m_star                            0.1700927846
V4  verified  method B, hydrogen with a hard core of radius 0.001: eps = 0.996064100782, Rust program 0.996064100778, difference 3.72e-12

Spin one, central force only (method A)
g_I = 0.5 
          ground state: E_b/E_Ry                     N = 48: 0.9915893231   N = 72: 0.9915893231   N = 96: 0.9915893231
          next state of the same kind: E_b/E_Ry      N = 48: 0.2489464163   N = 72: 0.2489464163   N = 96: 0.2489464163
          ground state with the hard core: E_b/E_Ry  N = 48: 0.9909876081   N = 72: 0.9909876081   N = 96: 0.9909876081
g_I = 1   
          ground state: E_b/E_Ry                     N = 48: 0.9717436013   N = 72: 0.9717436013   N = 96: 0.9717436013
          next state of the same kind: E_b/E_Ry      N = 48: 0.2464426139   N = 72: 0.2464426139   N = 96: 0.2464426139
          ground state with the hard core: E_b/E_Ry  N = 48: 0.9697715795   N = 72: 0.9697715796   N = 96: 0.9697715796
g_I = 1.5 
          ground state: E_b/E_Ry                     N = 48: 0.9461740157   N = 72: 0.9461740157   N = 96: 0.9461740157
          next state of the same kind: E_b/E_Ry      N = 48: 0.2431793379   N = 72: 0.2431793379   N = 96: 0.2431793379
          ground state with the hard core: E_b/E_Ry  N = 48: 0.9425196212   N = 72: 0.9425196213   N = 96: 0.9425196213
g_I = 2   
          ground state: E_b/E_Ry                     N = 48: 0.9181736222   N = 72: 0.9181736222   N = 96: 0.9181736222
          next state of the same kind: E_b/E_Ry      N = 48: 0.2395560881   N = 72: 0.2395560881   N = 96: 0.2395560881
          ground state with the hard core: E_b/E_Ry  N = 48: 0.9127674006   N = 72: 0.9127674007   N = 96: 0.9127674007
g_I = 3   
          ground state: E_b/E_Ry                     N = 48: 0.8613590492   N = 72: 0.8613590492   N = 96: 0.8613590492
          next state of the same kind: E_b/E_Ry      N = 48: 0.2320345137   N = 72: 0.2320345137   N = 96: 0.2320345137
          ground state with the hard core: E_b/E_Ry  N = 48: 0.8526456932   N = 72: 0.8526456932   N = 96: 0.8526456932
g_I = 4   
          ground state: E_b/E_Ry                     N = 48: 0.8079356361   N = 72: 0.8079356361   N = 96: 0.8079356361
          next state of the same kind: E_b/E_Ry      N = 48: 0.2247348601   N = 72: 0.2247348601   N = 96: 0.2247348601
          ground state with the hard core: E_b/E_Ry  N = 48: 0.7963767522   N = 72: 0.7963767522   N = 96: 0.7963767522
V5  verified  spin one, central force only: largest difference from the Rust program 2.33e-10; largest excess over it 2.33e-10; last change with the size of the basis 3.04e-11

Spin zero and spin one with the same hard core (radius in units of 1/k_max), method B; E_b/E_Ry
g_I   core       spin zero    spin one, central     spin one, tensor   the same, coarser grid   tensor, next state
0.5   1        0.974047422          0.988064608          1.107445543              1.107445542          0.262878384
0.5   1.5      0.972768604          0.986315103          1.000305774              1.000305773          0.250039673
0.5   2        0.971477744          0.984574738          0.992659887              0.992659887          0.249081071
0.5   3        0.968867714          0.981122108          0.985448223              0.985448223          0.248171454
1     1        0.922560397          0.960257192          1.335573745              1.335573741          0.287061900
1     1.5      0.919327239          0.954625930          0.993893560              0.993893560          0.249252376
1     2        0.916001855          0.949075338          0.970233857              0.970233857          0.246248319
1     3        0.909142536          0.938220322          0.948295298              0.948295298          0.243410325
1.5   1        0.866233658          0.924999310          1.482150848              1.482150843          0.300811215
1.5   1.5      0.861303857          0.914751148          0.976017230              0.976017230          0.247037242
1.5   2        0.856119798          0.904750648          0.935873330              0.935873330          0.241819372
1.5   3        0.845192344          0.885498477          0.898825026              0.898825026          0.236846642
2     1        0.812272526          0.886982145          1.498013627              1.498013623          0.302380888
2     1.5      0.805965654          0.872071714          0.947559282              0.947559282          0.243447167
2     2        0.799181416          0.857668340          0.894177721              0.894177721          0.236281604
2     3        0.784590486          0.830378938          0.844562460              0.844562460          0.229323344
3     1        0.718211266          0.811381001          1.353375454              1.353375451          0.289471559
3     1.5      0.709788939          0.788033458          0.871498657              0.871498657          0.233414671
3     2        0.700344189          0.765928633          0.803220447              0.803220447          0.223488105
3     3        0.679402374          0.725347795          0.737487630              0.737487630          0.213340183
4     1        0.642128237          0.741850961          1.171254925              1.171254923          0.271164408
4     1.5      0.632026863          0.711639419          0.787989513              0.787989513          0.221565022
4     2        0.620317715          0.683600955          0.715500132              0.715500132          0.210070247
4     3        0.593950295          0.633685588          0.642502154              0.642502154          0.197669442
V6  verified  spin zero and spin one with the same hard core: largest difference from the Rust program 6.06e-09; largest excess over it 2.86e-10; no value falls on the finer grid (largest fall 0.0e+00)

written reports/pair/bound_python.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

### A.6 The exact checks U1 to U9, the solver IDA, and the figures: the Wolfram program `pair_bound.wls`

<!-- GQ:FILE code/wolfram/pair_bound.wls -->
File `code/wolfram/pair_bound.wls`:

```
lines    347
bytes    31613
sha256   736ef887617e881768a106913035b52be353e2f512e1275fb0dcbab826dc0b73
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
   pair_bound.wls  --  PROJECT gq: one member (+) and one member (-) of the dark
   spinor as a bound state of two slow particles held together by the zeugon,
   in the state of spin zero (the pair of the project) and in the state of spin one.
     Part 1: exact checks U1 to U9 of the formulas;
     Part 2: the binding energies by a third method (the solver IDA), compared
             with the Rust program pair_bound;
     Part 3: the four figures.

   SYMBOLS (registry of the MASTER provenance; names inside this program in brackets)
     m_star [m]      mass of the dark spinor after the first breaking
     alpha_Z [al]    g_I^2/(16 pi): strength of the zeugon force between a member (+) and a member (-)
     m_Y [mY]        mass of the two heavy gauge bosons of dark isospin;  f: the decay constant, m_Y = g_I sin(theta_star) f
     gamma [gam]     strength of the central force of the heavy bosons in units of the zeugon's attraction:
                     2 (1 + sin^2 theta_star) for spin zero (check F7 of check_pair_forces.wls),
                     (4/3) sin^2 theta_star - 2 cos^2 theta_star for spin one (check W6 of check_pair_spin1.wls)
     r_B [rB]        the Bohr radius of the pair, 2/(alpha_Z m_star)
     E_Ry            the Rydberg energy of the pair, alpha_Z^2 m_star/4 = 1/(m_star r_B^2)
     rho             r/r_B;   u(rho) = rho x (wave function of the relative motion without orbital angular momentum);
                     w(rho): the same for the part with orbital angular momentum two (spin one only)
     eps             E_b/E_Ry, the binding energy in units of the Rydberg energy
     sigma [sig]     m_Y r_B
     V_c [vc]        strength of the contact potential; r_c: its scattering length; rho_c = r_c/r_B
     Ten             the tensor operator 3 (sigma1.n)(sigma2.n) - sigma1.sigma2; V_T(r): the function that multiplies it

   THE EQUATIONS.  -(1/m_star) Laplace psi + V psi = -E_b psi.
     One state (spin zero; or spin one with the central force only):
       V(r) = -(alpha_Z/r)(1 - gamma exp(-m_Y r))     (+ contact terms, replaced by a hard core of radius r_c),
       u''(rho) = [ -(2/rho)(1 - gamma exp(-sigma rho)) + eps ] u(rho),   u(rho_c) = 0,  u -> 0 at infinity.
     Spin one with the tensor force  V_T(r) Ten,
       V_T(r) = -(2/3) sin^2 theta_star (alpha_Z/r)(1 + 3/(m_Y r) + 3/(m_Y r)^2) exp(-m_Y r):
       u'' = [ v_C + eps ] u + sqrt8 v_T w ,     w'' = [ 6/rho^2 + v_C - 2 v_T + eps ] w + sqrt8 v_T u ,
       v_C = -(2/rho)(1 - gamma exp(-sigma rho)),  v_T = -(4/3) sin^2 theta_star (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho).

   CHECKS (exact or with 30 digits)
     U1  the change to the units of the pair gives the equation for one state
     U2  hydrogen (gamma = 0): u = rho exp(-rho) with eps = 1 and mean radius 3/2;
         u = rho (1 - rho/2) exp(-rho/2) with eps = 1/4
     U3  first order in gamma: the shift of eps is -8 gamma/(2 + sigma)^2
     U4  hydrogen with a hard core: the decaying solution is rho exp(-kappa rho) U(1 - 1/kappa, 2, 2 kappa rho)
         (U: the confluent hypergeometric function of the second kind), eps = kappa^2; its zero at rho_c gives
         eps = 1 - 4 rho_c to first order; the exact value for rho_c = 0.001 is compared with the Rust program
     U5  the contact terms: with the momentum integral cut off at k_max the repeated scatterings sum to
         T = V_c/(1 + V_c I),  I = Int d^3q/(2 pi)^3 m/q^2 = m k_max/(2 pi^2), and the scattering length is
         m T/(4 pi); with the kinetic energy 2 (sqrt(q^2+m^2) - m) the integral is
         (1/(4 pi^2)) [ m k_max + (1/2)(k_max sqrt(k_max^2+m^2) + m^2 arcsinh(k_max/m)) ]
     U6  low density: for a small pair field D and xi > 0,  1 - xi/sqrt(xi^2+D^2) = D^2/(2 xi^2) + ...,
         D/sqrt(xi^2+D^2) = D/xi + ..., and the energy of a pair state  2 xi (1 - xi/E)/2 ... = D^2/(2 xi) + ...
     U7  the Fourier transform of V(r) is -4 pi alpha_Z [1/p^2 - gamma/(p^2+m_Y^2)], which is the force
         -(g_I^2/4)/p^2 + (g_I^2/2)(1+sin^2 theta_star)/(p^2+m_Y^2) of check F7
     U8  spin one, from the checks W6, W7 and W8 of check_pair_spin1.wls: the central term of the heavy bosons
         g_I^2 (sin^2/3 - cos^2/2) exp(-m_Y r)/(4 pi r) is gamma_1 (alpha_Z/r) exp(-m_Y r) with
         gamma_1 = (4/3) sin^2 - 2 cos^2; the tensor term is V_T(r) Ten with the V_T above; in the units of the pair
         it is the v_T above; at short distance V_T r^3 -> -[1/(2 f^2)]/(4 pi); the contact term
         g_I^2 sin^2/(6 m_Y^2) is 1/(6 f^2); and gamma_0 - gamma_1 = 2 + (2/3) sin^2 + 2 cos^2 > 0
     U9  spin one, the two radial equations: for a wave function  (u(r)/r) e + (w(r)/r) d  with a constant vector e
         and d = Ten.e/sqrt8:  Laplace[(u/r) e] = (u''/r) e,  Laplace[(w/r) d] = ((w'' - 6 w/r^2)/r) d,
         Ten.e = sqrt8 d,  Ten.d = sqrt8 e - 2 d;  these give the two coupled equations above
   RUN (after the Rust program, whose tables it reads):
        code/scripts/wolfram_run.sh code/wolfram/pair_bound.wls   (from the top folder of the repository)
   OUTPUT: reports/pair/bound_checks_wolfram.tsv (id, what, verdict), reports/pair/bound_wolfram.tsv (quantity, value),
           figures/fig_pair_potential, fig_pair_density, fig_pair_binding, fig_pair_spin (each .pdf and .png)
   =========================================================================== *)

results = {};
record[id_, what_, verdict_] := (AppendTo[results, {id, what, verdict}];
   Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]);
ok[b_] := If[TrueQ[b], "verified", "FAILS"];

(* ---- U1: the units of the pair ---- *)
Module[{m, al, mY, gam, eb, rB, eRy, lhs, u, rho, r, eq1, eq2},
  rB = 2/(al m); eRy = al^2 m/4;
  (* the radial equation in r for U(r) = r psi:  -(1/m) U'' - (al/r)(1 - gam Exp[-mY r]) U = -eb U ; put U(r) = u(r/rB) *)
  eq1 = -(1/m) D[u[r/rB], {r, 2}] - (al/r) (1 - gam Exp[-mY r]) u[r/rB] + eb u[r/rB] /. r -> rB rho;
  eq2 = -u''[rho] - (2/rho) (1 - gam Exp[-(mY rB) rho]) u[rho] + (eb/eRy) u[rho];
  record["U1", "units of the pair: with r = r_B rho, r_B = 2/(alpha_Z m_star), E_Ry = alpha_Z^2 m_star/4 the radial equation becomes -u'' - (2/rho)(1 - gamma exp(-sigma rho)) u = -eps u with eps = E_b/E_Ry, sigma = m_Y r_B; and E_Ry = 1/(m_star r_B^2)",
   ok[Simplify[eq1/eRy - eq2] === 0 && Simplify[eRy - 1/(m rB^2)] === 0]]];

(* ---- U2: hydrogen ---- *)
Module[{rho, u1, u2},
  u1 = rho Exp[-rho]; u2 = rho (1 - rho/2) Exp[-rho/2];
  record["U2", "hydrogen: u = rho exp(-rho) solves the equation with eps = 1, its mean radius is 3/2; u = rho (1 - rho/2) exp(-rho/2) solves it with eps = 1/4",
   ok[Simplify[D[u1, {rho, 2}] - (-2/rho + 1) u1] === 0 && Simplify[D[u2, {rho, 2}] - (-2/rho + 1/4) u2] === 0 &&
      Integrate[rho u1^2, {rho, 0, Infinity}]/Integrate[u1^2, {rho, 0, Infinity}] === 3/2]]];

(* ---- U3: first order in gamma ---- *)
Module[{rho, u1, gam, sig, shift},
  u1 = rho Exp[-rho];
  shift = Integrate[(2 gam/rho) Exp[-sig rho] u1^2, {rho, 0, Infinity}, Assumptions -> sig > 0]/Integrate[u1^2, {rho, 0, Infinity}];
  record["U3", "first order in gamma: the heavy-boson term raises the energy of the hydrogen ground state by 8 gamma/(2 + sigma)^2, so eps = 1 - 8 gamma/(2 + sigma)^2",
   ok[Simplify[shift - 8 gam/(2 + sig)^2] === 0]]];

(* ---- U4: hydrogen with a hard core ---- *)
rustB = Association[Rule @@@ Select[Rest[Import["reports/pair/bound_rust.tsv", "TSV"]], Length[#] == 2 &]];
Module[{uu, res, kap, epsOf, e4, e3, rustK4},
  uu[rho_, kappa_] := rho Exp[-kappa rho] HypergeometricU[1 - 1/kappa, 2, 2 kappa rho];
  (* the function solves u'' = (-2/rho + kappa^2) u : residual at a point, with 40 digits *)
  res = With[{k = N[87/100, 60], x = N[137/100, 60]}, ((D[uu[rho, k], {rho, 2}] - (-2/rho + k^2) uu[rho, k]) /. rho -> x)/uu[x, k]];
  epsOf[rc_] := Module[{k}, (k /. FindRoot[HypergeometricU[1 - 1/k, 2, 2 k rc], {k, 1 - 2 rc}, WorkingPrecision -> 40, AccuracyGoal -> 30])^2];
  e4 = epsOf[1/10000]; e3 = epsOf[1/1000];
  (* the Rust check K4 used rho_c = 0.001 *)
  rustK4 = rustB["check K4: hydrogen with a hard core of radius 0.001, eigenvalue"];
  Print["      exact eps for rho_c = 0.0001: ", ToString[NumberForm[N[e4, 20], {16, 14}]], "   for rho_c = 0.001: ", ToString[NumberForm[N[e3, 20], {16, 14}]],
   "   Rust (rho_c = 0.001): ", ToString[NumberForm[rustK4, {14, 12}]], "   difference: ", ToString[N[Abs[e3 - rustK4], 3], InputForm]];
  record["U4", "hydrogen with a hard core: rho exp(-kappa rho) U(1-1/kappa, 2, 2 kappa rho) solves the equation with eps = kappa^2; its zero at rho_c gives eps = 1 - 4 rho_c to first order (rho_c = 0.0001: difference below 10^-6); the exact value for rho_c = 0.001 agrees with the Rust program to 10^-10",
   ok[Abs[res] < 10^-30 && Abs[e4 - (1 - 4/10000)] < 10^-6 && Abs[e3 - rustK4] < 10^-10]]];

(* ---- U5: the scattering length of the contact terms ---- *)
Module[{m, vc, kmax, q, loop, loopRel, tsum, n},
  loop = Integrate[4 Pi q^2/(2 Pi)^3 m/q^2, {q, 0, kmax}];
  loopRel = Integrate[4 Pi q^2/(2 Pi)^3/(2 (Sqrt[q^2 + m^2] - m)), {q, 0, kmax}, Assumptions -> m > 0 && kmax > 0];
  (* T = V - V I T: the geometric series of the repeated scatterings *)
  tsum = Sum[vc (-vc loop)^n, {n, 0, Infinity}];
  record["U5", "contact terms: Int d^3q/(2 pi)^3 m/q^2 up to k_max is m k_max/(2 pi^2); the repeated scatterings sum to V_c/(1 + V_c m k_max/(2 pi^2)); with the kinetic energy 2(sqrt(q^2+m^2) - m) the integral is [m k_max + (k_max sqrt(k_max^2+m^2) + m^2 arcsinh(k_max/m))/2]/(4 pi^2)",
   ok[Simplify[loop - m kmax/(2 Pi^2)] === 0 && Simplify[tsum - vc/(1 + vc loop)] === 0 &&
      FullSimplify[loopRel - (m kmax + (kmax Sqrt[kmax^2 + m^2] + m^2 ArcSinh[kmax/m])/2)/(4 Pi^2), m > 0 && kmax > 0] === 0]]];

(* ---- U6: low density ---- *)
Module[{xi, d, s1, s2, s3},
  s1 = Series[1 - xi/Sqrt[xi^2 + d^2], {d, 0, 3}] // Normal;
  s2 = Series[d/Sqrt[xi^2 + d^2], {d, 0, 2}] // Normal;
  s3 = Series[2 xi (1 - xi/Sqrt[xi^2 + d^2]), {d, 0, 3}] // Normal;
  record["U6", "low density (pair field D small, xi > 0): the occupation 1 - xi/E = D^2/(2 xi^2), the pair amplitude D/E = D/xi, the kinetic term 2 xi (1 - xi/E) = D^2/xi, each up to higher orders in D",
   ok[Simplify[s1 - d^2/(2 xi^2), xi > 0] === 0 && Simplify[s2 - d/xi, xi > 0] === 0 && Simplify[s3 - d^2/xi, xi > 0] === 0]]];

(* ---- U7: the potential in momentum space ---- *)
Module[{al, gam, mY, p, r, gI, s2, ft, yuk},
  (* Int d^3r exp(-i p.r) exp(-M r)/r = 4 pi/(p^2 + M^2) : radial integral  (4 pi/p) Int_0^inf sin(p r) exp(-M r) dr *)
  yuk[mm_] := (4 Pi/p) Integrate[Sin[p r] Exp[-mm r], {r, 0, Infinity}, Assumptions -> p > 0 && mm > 0];
  ft = -al (Limit[yuk[mm], mm -> 0, Direction -> "FromAbove", Assumptions -> p > 0] - gam yuk[mY]);
  record["U7", "the Fourier transform of -(alpha_Z/r)(1 - gamma exp(-m_Y r)) is -4 pi alpha_Z [1/p^2 - gamma/(p^2 + m_Y^2)]; with alpha_Z = g_I^2/(16 pi) and gamma = 2 (1 + sin^2 theta_star) it is the force -(g_I^2/4)/p^2 + (g_I^2/2)(1 + sin^2 theta_star)/(p^2 + m_Y^2) of check F7",
   ok[Simplify[ft - (-4 Pi al (1/p^2 - gam/(p^2 + mY^2))), p > 0 && mY > 0] === 0 &&
      Simplify[(-4 Pi al (1/p^2 - gam/(p^2 + mY^2)) /. {al -> gI^2/(16 Pi), gam -> 2 (1 + s2)}) - (-(gI^2/4)/p^2 + (gI^2/2) (1 + s2)/(p^2 + mY^2))] === 0]]];

(* ---- U8: the forces in the state of spin one, in the units of the pair ---- *)
Module[{gI, s, c2, al, mY, r, f, m, rB, eRy, rho, sig, vT, vTal, ok1, ok2, ok3, ok4, ok5, ok6},
  (* check W7: the tensor term is + gI^2 s^2 (n_a n_b - delta_ab/3)(1 + 3/(mY r) + 3/(mY r)^2) exp(-mY r)/(4 pi r); check W8: n_a n_b - delta_ab/3 = -Ten_ab/6 *)
  vT = -(gI^2 s^2/6) (1 + 3/(mY r) + 3/(mY r)^2) Exp[-mY r]/(4 Pi r);
  vTal = -(2/3) s^2 (al/r) (1 + 3/(mY r) + 3/(mY r)^2) Exp[-mY r];
  ok1 = Simplify[vT - (vTal /. al -> gI^2/(16 Pi))] === 0;
  rB = 2/(al m); eRy = al^2 m/4;
  ok2 = Simplify[(vTal /. r -> rB rho)/eRy - ((-(4/3) s^2 (1/rho) (1 + 3/(sig rho) + 3/(sig rho)^2) Exp[-sig rho]) /. sig -> mY rB)] === 0;
  ok3 = Simplify[gI^2 (s^2/3 - c2/2)/(4 Pi) - ((4/3) s^2 - 2 c2) gI^2/(16 Pi)] === 0;
  ok4 = Simplify[(Limit[vT r^3, r -> 0] /. mY -> gI s f) + (1/(2 f^2))/(4 Pi)] === 0;
  ok5 = Simplify[(gI^2 s^2/(6 mY^2) /. mY -> gI s f) - 1/(6 f^2)] === 0;
  ok6 = Simplify[2 (1 + s^2) - ((4/3) s^2 - 2 c2) - (2 + (2/3) s^2 + 2 c2)] === 0;
  record["U8", "spin one: the central term of the heavy bosons is gamma_1 (alpha_Z/r) exp(-m_Y r) with gamma_1 = (4/3) sin^2 - 2 cos^2; the tensor term is V_T Ten with V_T = -(2/3) sin^2 (alpha_Z/r)(1 + 3/(m_Y r) + 3/(m_Y r)^2) exp(-m_Y r), in the units of the pair -(4/3) sin^2 (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho); V_T r^3 -> -[1/(2 f^2)]/(4 pi) at short distance; contact term g_I^2 sin^2/(6 m_Y^2) = 1/(6 f^2); gamma_0 - gamma_1 = 2 + (2/3) sin^2 + 2 cos^2",
   ok[ok1 && ok2 && ok3 && ok4 && ok5 && ok6]]];

(* ---- U9: the two radial equations of the pair of spin one ---- *)
Module[{xv = {x1, x2, x3}, ev = {e1, e2, e3}, r, ten, dvec, u, w, lapS, lapD, zero, okA, okB, okC},
  r = Sqrt[x1^2 + x2^2 + x3^2];
  ten = Table[2 KroneckerDelta[a, b] - 6 xv[[a]] xv[[b]]/r^2, {a, 3}, {b, 3}];
  dvec = ten . ev/Sqrt[8];
  zero[x_] := Union[Flatten[{Simplify[x, Element[{x1, x2, x3, e1, e2, e3}, Reals]]}]] === {0};
  lapS = Table[Sum[D[(u[r]/r) ev[[a]], {xv[[i]], 2}], {i, 3}], {a, 3}];
  lapD = Table[Sum[D[(w[r]/r) dvec[[a]], {xv[[i]], 2}], {i, 3}], {a, 3}];
  okA = zero[lapS - (u''[r]/r) ev];
  okB = zero[lapD - ((w''[r] - 6 w[r]/r^2)/r) dvec];
  okC = zero[ten . ev - Sqrt[8] dvec] && zero[ten . dvec - (Sqrt[8] ev - 2 dvec)];
  record["U9", "spin one, the radial equations: Laplace[(u/r) e] = (u''/r) e; Laplace[(w/r) d] = ((w'' - 6 w/r^2)/r) d for d = Ten.e/sqrt8; Ten.e = sqrt8 d and Ten.d = sqrt8 e - 2 d; hence -u''/m + V_C u + sqrt8 V_T w = E u and -(w'' - 6 w/r^2)/m + (V_C - 2 V_T) w + sqrt8 V_T u = E w",
   ok[okA && okB && okC]]];

If[! DirectoryQ["reports/pair"], CreateDirectory["reports/pair"]];
Export["reports/pair/bound_checks_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];

(* =========================== Part 2: the solver IDA =========================== *)
(* For a trial eps the equation is solved outward from the origin (or from the hard core) and inward from far
   outside, both with NDSolve, Method -> "IDA" (the backward differentiation solver of the SUNDIALS library).
   At the radius rhoM the two solutions fit together when  u_out u_in' - u_out' u_in = 0 ; the zeros of this
   function of eps are the eigenvalues.  They are located by a scan in eps and then by Brent's method. *)
gamma0 = rustB["gamma = 2 (1 + sin^2 theta_star): strength of the heavy-boson term"];
sigmaG = rustB["sigma times g_I = 32 pi (m_Y/g_I)/m_star: (mass of the heavy bosons) x (Bohr radius) x g_I"];
vpot[rho_, gam_, sig_] := -(2/rho) (1 - gam Exp[-sig rho]);
(* One call of the solver IDA from the radius ra to the radius rb.  For some trial values of eps the solver stops
   with an "error test failure" at one setting of its tolerances and runs through at another one; so a short list
   of settings is tried in turn, and the first solution that reaches rb is taken.  If none does, the program stops.
   (The accuracy of the eigenvalues does not rest on these settings: every eigenvalue is compared with the Rust program.) *)
idaSettings = {{16, 10}, {14, 9}, {15, 10}, {13, 9}, {12, 8}};          (* {AccuracyGoal, PrecisionGoal} *)
idaSolve[eqs_, vars_, r_, ra_, rb_] := Module[{sol = $Failed, s, k = 1},
   While[sol === $Failed && k <= Length[idaSettings],
    s = Quiet[NDSolve[eqs, vars, {r, ra, rb}, Method -> "IDA", AccuracyGoal -> idaSettings[[k, 1]], PrecisionGoal -> idaSettings[[k, 2]], MaxSteps -> 10^6]];
    If[MatchQ[s, {{__Rule}}] && Abs[(First[vars] /. s[[1]])["Domain"][[1, If[rb > ra, 2, 1]]] - rb] < 10.^-9, sol = s[[1]]];
    k++];
   If[sol === $Failed, Print["STOP: the solver IDA did not reach the radius ", rb, " from ", ra, " with any of its settings"]; Exit[1]];
   sol];
mismatch[eps_?NumericQ, gam_, sig_, core_, rhoM_] := Module[{r0, u0, v0, a2, a3, so, si, kap, r1, uo, vo, ui, vi, u, v, r},
   If[core > 0, r0 = core; u0 = 0.; v0 = 1.,
    r0 = 10.^-6; a2 = gam - 1.; a3 = (2. (gam - 1.) a2 + eps - 2. gam sig)/6.;
    u0 = r0 + a2 r0^2 + a3 r0^3; v0 = 1. + 2. a2 r0 + 3. a3 r0^2];
   so = idaSolve[{u'[r] == v[r], v'[r] == (vpot[r, gam, sig] + eps) u[r], u[r0] == u0, v[r0] == v0}, {u, v}, r, r0, rhoM];
   (* inward: start where the solution has fallen by exp(-22) from its value at rhoM, with the logarithmic
      derivative of the decaying solution of the Coulomb problem, -kappa + 1/(kappa rho) *)
   kap = Sqrt[eps]; r1 = rhoM + 22./kap;
   si = idaSolve[{u'[r] == v[r], v'[r] == (vpot[r, gam, sig] + eps) u[r], u[r1] == 1., v[r1] == -(kap - 1./(kap r1))}, {u, v}, r, r1, rhoM];
   {uo, vo} = {u[rhoM], v[rhoM]} /. so; {ui, vi} = {u[rhoM], v[rhoM]} /. si;
   (uo vi - vo ui)/Sqrt[(uo^2 + vo^2) (ui^2 + vi^2)]];
(* the eigenvalue number level (0: ground state): scan downward from eps = 1.3 for the changes of sign *)
eigen[gam_, sig_, core_, level_] := Module[{rhoM = If[level == 0, 1.2, 5.], grid, vals, pos, e},
   grid = Table[1.3 0.94^j, {j, 0, 40}];
   vals = mismatch[#, gam, sig, core, rhoM] & /@ grid;
   pos = Flatten[Position[Sign[Most[vals]] Sign[Rest[vals]], -1]];
   e /. FindRoot[mismatch[e, gam, sig, core, rhoM], {e, grid[[pos[[level + 1]]]], grid[[pos[[level + 1]] + 1]]}, Method -> "Brent", AccuracyGoal -> 9, PrecisionGoal -> 9]];

rows = {}; worst = 0.; worstOne = 0.;
compare[name_, value_, reference_, tol_] := Module[{diff = Abs[value - reference]},
   worst = Max[worst, diff/tol]; If[tol < 10.^-7, worstOne = Max[worstOne, diff]]; AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": difference from the Rust program", diff}];
   Print[StringPadRight[name, 82], StringPadRight[ToString[NumberForm[value, {12, 10}]], 16], " difference from the Rust program: ", ToString[diff, InputForm]]];
Print[];
Print["PART 2. The binding energy with the solver IDA (in units of the Rydberg energy)"];
hyd0 = eigen[0., 1., 0., 0]; hyd1 = eigen[0., 1., 0., 1];
Print["hydrogen: ", ToString[NumberForm[hyd0, {12, 10}]], " (exact 1), ", ToString[NumberForm[hyd1, {12, 10}]], " (exact 1/4)"];
AppendTo[rows, {"hydrogen, ground state, error", Abs[hyd0 - 1]}]; AppendTo[rows, {"hydrogen, next state, error", Abs[hyd1 - 1/4]}];
worst = Max[worst, Abs[hyd0 - 1]/(2.*10^-8), Abs[hyd1 - 1/4]/(2.*10^-8)];
Do[Module[{g = gg, sig, tag, core},
   sig = sigmaG/g; tag = "g_I = " <> ToString[g] <> ": ";
   core = rustB[tag <> "hard core of the contact terms: radius in units of r_B"];
   compare[tag <> "ground state: E_b/E_Ry", eigen[gamma0, sig, 0., 0], rustB[tag <> "ground state: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "next state of the same kind: E_b/E_Ry", eigen[gamma0, sig, 0., 1], rustB[tag <> "next state of the same kind: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "ground state with the hard core: E_b/E_Ry", eigen[gamma0, sig, core, 0], rustB[tag <> "ground state with the hard core: E_b/E_Ry"], 2.*10^-8]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}];
(* ---- the pair of spin one ---- *)
gamma1 = rustB["spin one: gamma_1 = (4/3) sin^2 theta_star - 2 cos^2 theta_star: strength of the central heavy-boson term"];
tenS = rustB["spin one: strength (4/3) sin^2 theta_star of the tensor force"];
Print[];
Print["Spin one, central force only"];
Do[Module[{g = gg, sig, tag, core},
   sig = sigmaG/g; tag = "g_I = " <> ToString[g] <> ": spin one, central force only: ";
   core = rustB[tag <> "hard core of the contact terms: radius in units of r_B"];
   compare[tag <> "ground state: E_b/E_Ry", eigen[gamma1, sig, 0., 0], rustB[tag <> "ground state: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "next state of the same kind: E_b/E_Ry", eigen[gamma1, sig, 0., 1], rustB[tag <> "next state of the same kind: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "ground state with the hard core: E_b/E_Ry", eigen[gamma1, sig, core, 0], rustB[tag <> "ground state with the hard core: E_b/E_Ry"], 2.*10^-8]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}];
(* Two coupled states.  For a trial eps two independent solutions (u, u', w, w') are followed outward from the hard
   core (where u = w = 0; the slopes are (1, 0) and (0, 1)), and two inward from far outside, where the tensor force
   has died out and the two states are independent (decaying solutions; an error of the starting slope there dies
   out on the way in).  At the radius rhoM the four solutions fit together when their determinant vanishes.
   Near the hard core one of the two outward solutions grows much faster than the other, so that after a long way
   both would point in almost the same direction and the determinant would lose its accuracy.  The way is therefore
   divided into pieces, and after each piece the two solutions are replaced by two orthogonal combinations of
   them (which span the same solutions).  (Without this step the eigenvalues for the smallest hard cores differed
   from those of the Rust program by up to 3 x 10^-4, and the kernel reported a badly conditioned matrix.) *)
vten[rho_, sig_] := -tenS (1/rho) (1 + 3/(sig rho) + 3/(sig rho)^2) Exp[-sig rho];
root8 = Sqrt[8.];
(* the determinant of a 4x4 matrix as the sum over the 24 permutations (at an eigenvalue the matrix is singular, which
   is what is looked for; the built-in function, which eliminates, then reports a badly conditioned matrix) *)
det4[mat_] := Total[(Signature[#] Product[mat[[i, #[[i]]]], {i, 4}]) & /@ Permutations[Range[4]]];
mismatch2[eps_?NumericQ, sig_, core_, rhoM_] := Module[{eqs, piece, follow, kap, r1, outs, ins, u, p, w, q, r},
   eqs = {u'[r] == p[r], p'[r] == (vpot[r, gamma1, sig] + eps) u[r] + root8 vten[r, sig] w[r],
          w'[r] == q[r], q'[r] == (6/r^2 + vpot[r, gamma1, sig] - 2 vten[r, sig] + eps) w[r] + root8 vten[r, sig] u[r]};
   (* one solution over one piece: from the values c = (u, u', w, w') at ra to the values at rb *)
   piece[c_, ra_, rb_] := {u[rb], p[rb], w[rb], q[rb]} /. idaSolve[Join[eqs, {u[ra] == c[[1]], p[ra] == c[[2]], w[ra] == c[[3]], q[ra] == c[[4]]}], {u, p, w, q}, r, ra, rb];
   (* two solutions over n pieces whose end points form a geometric sequence, made orthogonal after each piece *)
   follow[cols_, ra_, rb_, n_] := Fold[Function[{cc, j}, Orthogonalize[piece[#, ra (rb/ra)^((j - 1)/n), ra (rb/ra)^(j/n)] & /@ cc]], cols, Range[n]];
   outs = follow[{{0., 1., 0., 0.}, {0., 0., 0., 1.}}, core, rhoM, 14];
   kap = Sqrt[eps]; r1 = rhoM + 22./kap;
   ins = follow[{{1., -(kap - 1./(kap r1)), 0., 0.}, {0., 0., 1., -kap}}, r1, rhoM, 4];
   det4[Transpose[Join[outs, ins]]]];
eigen2[sig_, core_] := Module[{rhoM = 1.2, grid, vals, pos, e},
   grid = Table[1.9 0.95^j, {j, 0, 24}];          (* from 1.9 down to 0.55: the ground state lies in this range for the cores used here *)
   vals = mismatch2[#, sig, core, rhoM] & /@ grid;
   pos = Flatten[Position[Sign[Most[vals]] Sign[Rest[vals]], -1]];
   e /. FindRoot[mismatch2[e, sig, core, rhoM], {e, grid[[pos[[1]]]], grid[[pos[[1]] + 1]]}, Method -> "Brent", AccuracyGoal -> 9, PrecisionGoal -> 9]];
Print[];
Print["Spin zero and spin one with the same hard core (radius in units of 1/k_max)"];
worst2 = 0.;
Do[Module[{g = gg, rc = rr, sig, tag, core, e0, e1, e2},
   sig = sigmaG/g; tag = "g_I = " <> ToString[g] <> ", hard core " <> ToString[rc] <> "/k_max: ";
   core = rustB[tag <> "radius of the core in units of r_B"];
   compare[tag <> "spin zero: E_b/E_Ry", eigen[gamma0, sig, core, 0], rustB[tag <> "spin zero: E_b/E_Ry"], 2.*10^-8];
   compare[tag <> "spin one, central force only: E_b/E_Ry", eigen[gamma1, sig, core, 0], rustB[tag <> "spin one, central force only: E_b/E_Ry"], 2.*10^-8];
   e2 = eigen2[sig, core];
   worst2 = Max[worst2, Abs[e2 - rustB[tag <> "spin one with the tensor force: E_b/E_Ry"]]];
   compare[tag <> "spin one with the tensor force: E_b/E_Ry", e2, rustB[tag <> "spin one with the tensor force: E_b/E_Ry"], 10.^-6]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}, {rr, {1, 1.5, 2, 3}}];
Print["largest difference of a binding energy of the coupled problem from the Rust program: ", ToString[worst2, InputForm]];
Print["largest difference of a binding energy of one state (all cases above that are not coupled) from the Rust program: ", ToString[worstOne, InputForm]];
AppendTo[rows, {"spin one with the tensor force: largest difference of a binding energy from the Rust program", worst2}];
AppendTo[rows, {"one state: largest difference of a binding energy from the Rust program", worstOne}];
allok = worst <= 1. && AllTrue[results, #[[3]] === "verified" &];
Print["ALL EXACT CHECKS VERIFIED AND AGREES WITH THE RUST PROGRAM (one state: to 2 x 10^-8; two coupled states: to 10^-6): ", allok];
Export["reports/pair/bound_wolfram.tsv", Join[{{"quantity", "value"}}, Map[{#[[1]], ToString[#[[2]], InputForm]} &, rows],
   {{"all exact checks verified and agreement with the Rust values (1 = yes)", If[allok, 1, 0]}}], "TSV"];

(* =========================== Part 3: the figures =========================== *)
blue = RGBColor[0, 0.447, 0.698]; verm = RGBColor[0.835, 0.369, 0]; green = RGBColor[0, 0.62, 0.451]; gray = GrayLevel[0.45];
lab[s_] := Style[s, 13, Black, FontFamily -> "Helvetica"];
it[s_] := Style[s, Italic];
numeric[tab_] := Select[tab, VectorQ[#, NumericQ] &];
common = Sequence[Frame -> True, LabelStyle -> Directive[Black, 12], ImageSize -> 520, ImagePadding -> {{78, 14}, {58, 10}}];
gI = Subscript[it["g"], "I"]; rBs = Subscript[it["r"], "B"]; eRys = Subscript[it["E"], "Ry"]; eBs = Subscript[it["E"], "b"];
wave = numeric[Import["reports/pair/bound_wave_rust.tsv", "TSV"]];       (* rho, V_g1, u2_g1, V_g2, u2_g2, V_g3, u2_g3 *)
styles = {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed], Directive[green, AbsoluteThickness[2], DotDashed]};
(* figure 1: the potential *)
fig1 = Show[
   ListLogLinearPlot[{wave[[All, {1, 2}]], wave[[All, {1, 4}]], wave[[All, {1, 6}]], Table[{x, -2/x}, {x, wave[[All, 1]]}]},
    Joined -> True, PlotStyle -> Join[styles, {Directive[gray, AbsoluteThickness[1.2], Dotted]}], PlotRange -> {{0.01, 20}, {-9, 9}},
    FrameLabel -> {lab[Row[{"distance  ", it["r"], " / ", rBs}]], lab[Row[{"potential energy  ", Subscript[it["V"], "(+)(\[Minus])"], " / ", eRys}]]},
    PlotLegends -> Placed[LineLegend[{lab[Row[{gI, " = 1"}]], lab[Row[{gI, " = 2"}]], lab[Row[{gI, " = 3"}]], lab["zeugon alone"]}], {0.78, 0.74}], common],
   Graphics[{GrayLevel[0.6], AbsoluteThickness[0.8], Line[{{Log[0.01], 0}, {Log[20], 0}}]}]];
Export["figures/fig_pair_potential.pdf", fig1]; Export["figures/fig_pair_potential.png", fig1, ImageResolution -> 200];
(* figure 2: the probability density of the distance *)
fig2 = ListLinePlot[{wave[[All, {1, 3}]], wave[[All, {1, 5}]], wave[[All, {1, 7}]], Table[{x, 4 x^2 Exp[-2 x]}, {x, 0, 8, 0.02}]},
   PlotStyle -> Join[styles, {Directive[gray, AbsoluteThickness[1.2], Dotted]}], PlotRange -> {{0, 8}, {0, 0.58}},
   FrameLabel -> {lab[Row[{"distance  ", it["r"], " / ", rBs}]], lab[Row[{"probability density of the distance  (per ", rBs, ")"}]]},
   PlotLegends -> Placed[LineLegend[{lab[Row[{gI, " = 1"}]], lab[Row[{gI, " = 2"}]], lab[Row[{gI, " = 3"}]], lab["zeugon alone"]}], {0.76, 0.7}], common];
Export["figures/fig_pair_density.pdf", fig2]; Export["figures/fig_pair_density.png", fig2, ImageResolution -> 200];
(* figure 3: the binding energy as a function of the gauge coupling *)
scan = SortBy[numeric[Import["reports/pair/bound_scan_rust.tsv", "TSV"]], #[[2]] &];       (* sigma, g_I, eps_ground, eps_next *)
tabR = numeric[Import["reports/pair/bound_table_rust.tsv", "TSV"]];                        (* g_I, ..., column 6: eps_ground, 7: eps_next, 11: eps_core *)
fig3 = Show[
   ListLinePlot[{scan[[All, {2, 3}]], scan[[All, {2, 4}]]}, PlotStyle -> {Directive[blue, AbsoluteThickness[2]], Directive[verm, AbsoluteThickness[2], Dashed]},
    PlotRange -> {{0, 8.2}, {0, 1.05}},
    FrameLabel -> {lab[Row[{"gauge coupling of dark isospin  ", gI}]], lab[Row[{"binding energy  ", eBs, " / ", eRys}]]},
    PlotLegends -> Placed[LineLegend[{lab["ground state"], lab["next state"]}], {0.76, 0.78}], common],
   ListPlot[tabR[[All, {1, 11}]], PlotStyle -> Directive[Black, PointSize[0.014]], PlotMarkers -> {Graphics[{Black, Circle[{0, 0}, 1]}], 0.022}],
   Graphics[{GrayLevel[0.6], AbsoluteThickness[0.8], Dashed, Line[{{0, 1}, {8.2, 1}}], Line[{{0, 0.25}, {8.2, 0.25}}]}],
   Graphics[{Text[lab["circles: ground state with the contact terms"], {3.3, 0.42}, {-1, 0}]}]];
Export["figures/fig_pair_binding.pdf", fig3]; Export["figures/fig_pair_binding.png", fig3, ImageResolution -> 200];
(* figure 4: the binding energies of the two spin states as functions of the radius of the hard core *)
cs = numeric[Import["reports/pair/bound_core_scan_rust.tsv", "TSV"]];          (* g_I, core in units of 1/k_max, eps spin zero, eps spin one central, eps spin one tensor *)
(* the two panels stand side by side and are printed at about half their size, so their lettering is larger than in the other figures *)
big[s_] := Style[s, 19, Black, FontFamily -> "Helvetica"];
bigStyles = {Directive[blue, AbsoluteThickness[2.6]], Directive[verm, AbsoluteThickness[2.6], Dashing[{0.03, 0.02}]], Directive[green, AbsoluteThickness[2.6], Dashing[{0.045, 0.015, 0.008, 0.015}]]};
panel[g_, withLegend_] := Module[{d = Select[cs, Abs[#[[1]] - g] < 10^-9 &], rstar, entries},
   rstar = rustB["g_I = " <> ToString[g] <> ": spin one: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)"];
   (* the legend is drawn by hand inside the first panel, so that both panels keep the same size *)
   entries = {{"spin zero", 1.9}, {"spin one, central force", 1.75}, {"spin one, tensor force", 1.6}};
   Show[
    ListLinePlot[{d[[All, {2, 3}]], d[[All, {2, 4}]], d[[All, {2, 5}]]}, PlotStyle -> bigStyles, PlotRange -> {{0.8, 4.05}, {0.7, 2.05}},
     FrameLabel -> {big[Row[{"radius of the core  (units 1/", Subscript[it["k"], "max"], ")"}]], big[Row[{"binding energy  ", eBs, " / ", eRys}]]},
     PlotLabel -> big[Row[{gI, " = ", g}]],
     Frame -> True, FrameStyle -> Directive[Black, AbsoluteThickness[1.1]], LabelStyle -> Directive[Black, 18, FontFamily -> "Helvetica"], ImageSize -> 480,
     ImagePadding -> {{92, 14}, {76, 40}}, AspectRatio -> 0.8],
    Graphics[{GrayLevel[0.4], AbsoluteThickness[1.6], Dotted, Line[{{rstar, 0.7}, {rstar, 2.05}}]}],
    If[withLegend, Graphics[Table[{bigStyles[[j]], Line[{{1.3, entries[[j, 2]]}, {1.75, entries[[j, 2]]}}], Text[big[entries[[j, 1]]], {1.85, entries[[j, 2]]}, {-1, 0}]}, {j, 3}]], Graphics[{}]]]];
fig4 = GraphicsRow[{panel[1, True], panel[2, False]}, ImageSize -> 980, Spacings -> 10];
Export["figures/fig_pair_spin.pdf", fig4]; Export["figures/fig_pair_spin.png", fig4, ImageResolution -> 200];
Print["written figures/fig_pair_potential, fig_pair_density, fig_pair_binding, fig_pair_spin (.pdf and .png)"];
If[! allok, Exit[1]];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_bound_wolfram -->
Execution record of the program `pair_bound_wolfram`:

```
program         pair_bound_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/pair_bound.wls
started (UTC)   2026-12-05T12:19:01Z
run time        27 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    131
output sha256   f800996ae9596c31fdf2277efe1b5f3d49e67dec1a4e41510423e4ff283c30f9
```

Complete output of this execution (standard output and error output):

~~~~
U1   verified  units of the pair: with r = r_B rho, r_B = 2/(alpha_Z m_star), E_Ry = alpha_Z^2 m_star/4 the radial equation becomes -u'' - (2/rho)(1 - gamma exp(-sigma rho)) u = -eps u with eps = E_b/E_Ry, sigma = m_Y r_B; and E_Ry = 1/(m_star r_B^2)
U2   verified  hydrogen: u = rho exp(-rho) solves the equation with eps = 1, its mean radius is 3/2; u = rho (1 - rho/2) exp(-rho/2) solves it with eps = 1/4
U3   verified  first order in gamma: the heavy-boson term raises the energy of the hydrogen ground state by 8 gamma/(2 + sigma)^2, so eps = 1 - 8 gamma/(2 + sigma)^2
      exact eps for rho_c = 0.0001: 0.99960083350397   for rho_c = 0.001: 0.99606410078360   Rust (rho_c = 0.001): 0.996064100778   difference: 5.204503494837809*^-12
U4   verified  hydrogen with a hard core: rho exp(-kappa rho) U(1-1/kappa, 2, 2 kappa rho) solves the equation with eps = kappa^2; its zero at rho_c gives eps = 1 - 4 rho_c to first order (rho_c = 0.0001: difference below 10^-6); the exact value for rho_c = 0.001 agrees with the Rust program to 10^-10
U5   verified  contact terms: Int d^3q/(2 pi)^3 m/q^2 up to k_max is m k_max/(2 pi^2); the repeated scatterings sum to V_c/(1 + V_c m k_max/(2 pi^2)); with the kinetic energy 2(sqrt(q^2+m^2) - m) the integral is [m k_max + (k_max sqrt(k_max^2+m^2) + m^2 arcsinh(k_max/m))/2]/(4 pi^2)
U6   verified  low density (pair field D small, xi > 0): the occupation 1 - xi/E = D^2/(2 xi^2), the pair amplitude D/E = D/xi, the kinetic term 2 xi (1 - xi/E) = D^2/xi, each up to higher orders in D
U7   verified  the Fourier transform of -(alpha_Z/r)(1 - gamma exp(-m_Y r)) is -4 pi alpha_Z [1/p^2 - gamma/(p^2 + m_Y^2)]; with alpha_Z = g_I^2/(16 pi) and gamma = 2 (1 + sin^2 theta_star) it is the force -(g_I^2/4)/p^2 + (g_I^2/2)(1 + sin^2 theta_star)/(p^2 + m_Y^2) of check F7
U8   verified  spin one: the central term of the heavy bosons is gamma_1 (alpha_Z/r) exp(-m_Y r) with gamma_1 = (4/3) sin^2 - 2 cos^2; the tensor term is V_T Ten with V_T = -(2/3) sin^2 (alpha_Z/r)(1 + 3/(m_Y r) + 3/(m_Y r)^2) exp(-m_Y r), in the units of the pair -(4/3) sin^2 (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho); V_T r^3 -> -[1/(2 f^2)]/(4 pi) at short distance; contact term g_I^2 sin^2/(6 m_Y^2) = 1/(6 f^2); gamma_0 - gamma_1 = 2 + (2/3) sin^2 + 2 cos^2
U9   verified  spin one, the radial equations: Laplace[(u/r) e] = (u''/r) e; Laplace[(w/r) d] = ((w'' - 6 w/r^2)/r) d for d = Ten.e/sqrt8; Ten.e = sqrt8 d and Ten.d = sqrt8 e - 2 d; hence -u''/m + V_C u + sqrt8 V_T w = E u and -(w'' - 6 w/r^2)/m + (V_C - 2 V_T) w + sqrt8 V_T u = E w

PART 2. The binding energy with the solver IDA (in units of the Rydberg energy)
hydrogen: 1.0000000002 (exact 1), 0.2500000000 (exact 1/4)
g_I = 0.5: ground state: E_b/E_Ry                                                 0.9765542275     difference from the Rust program: 1.4543289905688539*^-9
g_I = 0.5: next state of the same kind: E_b/E_Ry                                  0.2470445843     difference from the Rust program: 9.403425260678944*^-11
g_I = 0.5: ground state with the hard core: E_b/E_Ry                              0.9741040753     difference from the Rust program: 1.3666132669953868*^-9
g_I = 1: ground state: E_b/E_Ry                                                   0.9286248266     difference from the Rust program: 1.5894693339291166*^-9
g_I = 1: next state of the same kind: E_b/E_Ry                                    0.2408438898     difference from the Rust program: 1.611450139993309*^-10
g_I = 1: ground state with the hard core: E_b/E_Ry                                0.9227019331     difference from the Rust program: 9.690062086065154*^-10
g_I = 1.5: ground state: E_b/E_Ry                                                 0.8749753229     difference from the Rust program: 7.562460657695169*^-10
g_I = 1.5: next state of the same kind: E_b/E_Ry                                  0.2336329963     difference from the Rust program: 2.0988072391148194*^-11
g_I = 1.5: ground state with the hard core: E_b/E_Ry                              0.8664463219     difference from the Rust program: 2.0071555528744511*^-10
g_I = 2: ground state: E_b/E_Ry                                                   0.8227870734     difference from the Rust program: 1.5793381047402022*^-9
g_I = 2: next state of the same kind: E_b/E_Ry                                    0.2263208041     difference from the Rust program: 3.2112867920375265*^-11
g_I = 2: ground state with the hard core: E_b/E_Ry                                0.8125403554     difference from the Rust program: 1.3142642529828663*^-10
g_I = 3: ground state: E_b/E_Ry                                                   0.7305873654     difference from the Rust program: 2.1962787144502727*^-10
g_I = 3: next state of the same kind: E_b/E_Ry                                    0.2125967410     difference from the Rust program: 1.0487216650645337*^-10
g_I = 3: ground state with the hard core: E_b/E_Ry                                0.7185579905     difference from the Rust program: 6.151765763462436*^-10
g_I = 4: ground state: E_b/E_Ry                                                   0.6553054293     difference from the Rust program: 8.645717475275205*^-11
g_I = 4: next state of the same kind: E_b/E_Ry                                    0.2005138185     difference from the Rust program: 3.679936910749859*^-11
g_I = 4: ground state with the hard core: E_b/E_Ry                                0.6425326161     difference from the Rust program: 1.7748191805111446*^-10

Spin one, central force only
g_I = 0.5: spin one, central force only: ground state: E_b/E_Ry                   0.9915893245     difference from the Rust program: 1.3399540366165752*^-9
g_I = 0.5: spin one, central force only: next state of the same kind: E_b/E_Ry    0.2489464163     difference from the Rust program: 8.722830791008107*^-11
g_I = 0.5: spin one, central force only: ground state with the hard core: E_b/E_Ry0.9909876093     difference from the Rust program: 1.2581393704635957*^-9
g_I = 1: spin one, central force only: ground state: E_b/E_Ry                     0.9717436029     difference from the Rust program: 1.7240519012418076*^-9
g_I = 1: spin one, central force only: next state of the same kind: E_b/E_Ry      0.2464426140     difference from the Rust program: 1.0773784642204021*^-10
g_I = 1: spin one, central force only: ground state with the hard core: E_b/E_Ry  0.9697715812     difference from the Rust program: 1.542567518164617*^-9
g_I = 1.5: spin one, central force only: ground state: E_b/E_Ry                   0.9461740170     difference from the Rust program: 1.359225620944926*^-9
g_I = 1.5: spin one, central force only: next state of the same kind: E_b/E_Ry    0.2431793379     difference from the Rust program: 5.0014131725006905*^-11
g_I = 1.5: spin one, central force only: ground state with the hard core: E_b/E_Ry0.9425196227     difference from the Rust program: 1.4597689723672147*^-9
g_I = 2: spin one, central force only: ground state: E_b/E_Ry                     0.9181736234     difference from the Rust program: 1.374234614992531*^-9
g_I = 2: spin one, central force only: next state of the same kind: E_b/E_Ry      0.2395560881     difference from the Rust program: 1.0616219014991657*^-10
g_I = 2: spin one, central force only: ground state with the hard core: E_b/E_Ry  0.9127674015     difference from the Rust program: 8.310400145816743*^-10
g_I = 3: spin one, central force only: ground state: E_b/E_Ry                     0.8613590491     difference from the Rust program: 4.810585263470557*^-11
g_I = 3: spin one, central force only: next state of the same kind: E_b/E_Ry      0.2320345137     difference from the Rust program: 1.8705426096943256*^-11
g_I = 3: spin one, central force only: ground state with the hard core: E_b/E_Ry  0.8526456933     difference from the Rust program: 1.9924195626686014*^-10
g_I = 4: spin one, central force only: ground state: E_b/E_Ry                     0.8079356369     difference from the Rust program: 1.036213004290687*^-9
g_I = 4: spin one, central force only: next state of the same kind: E_b/E_Ry      0.2247348602     difference from the Rust program: 9.788869714810744*^-11
g_I = 4: spin one, central force only: ground state with the hard core: E_b/E_Ry  0.7963767523     difference from the Rust program: 3.054020369930299*^-10

Spin zero and spin one with the same hard core (radius in units of 1/k_max)
g_I = 0.5, hard core 1/k_max: spin zero: E_b/E_Ry                                 0.9740474237     difference from the Rust program: 1.378808067720172*^-9
g_I = 0.5, hard core 1/k_max: spin one, central force only: E_b/E_Ry              0.9880646097     difference from the Rust program: 1.3788945540937902*^-9
g_I = 0.5, hard core 1/k_max: spin one with the tensor force: E_b/E_Ry            1.1074455440     difference from the Rust program: 1.1386414033864867*^-9
g_I = 0.5, hard core 1.5/k_max: spin zero: E_b/E_Ry                               0.9727686051     difference from the Rust program: 1.4050731689252416*^-9
g_I = 0.5, hard core 1.5/k_max: spin one, central force only: E_b/E_Ry            0.9863151041     difference from the Rust program: 1.3363782302988625*^-9
g_I = 0.5, hard core 1.5/k_max: spin one with the tensor force: E_b/E_Ry          1.0003057737     difference from the Rust program: 9.663958522310168*^-11
g_I = 0.5, hard core 2/k_max: spin zero: E_b/E_Ry                                 0.9714777452     difference from the Rust program: 1.3954486455247661*^-9
g_I = 0.5, hard core 2/k_max: spin one, central force only: E_b/E_Ry              0.9845747393     difference from the Rust program: 1.274037320087018*^-9
g_I = 0.5, hard core 2/k_max: spin one with the tensor force: E_b/E_Ry            0.9926598876     difference from the Rust program: 2.3352775269103176*^-10
g_I = 0.5, hard core 3/k_max: spin zero: E_b/E_Ry                                 0.9688677153     difference from the Rust program: 1.687949224837837*^-9
g_I = 0.5, hard core 3/k_max: spin one, central force only: E_b/E_Ry              0.9811221096     difference from the Rust program: 1.199608301583055*^-9
g_I = 0.5, hard core 3/k_max: spin one with the tensor force: E_b/E_Ry            0.9854482235     difference from the Rust program: 2.3119051117959089*^-10
g_I = 1, hard core 1/k_max: spin zero: E_b/E_Ry                                   0.9225603974     difference from the Rust program: 9.700240610754918*^-10
g_I = 1, hard core 1/k_max: spin one, central force only: E_b/E_Ry                0.9602571934     difference from the Rust program: 1.4190431052441*^-9
g_I = 1, hard core 1/k_max: spin one with the tensor force: E_b/E_Ry              1.3355737498     difference from the Rust program: 8.933542794409277*^-11
g_I = 1, hard core 1.5/k_max: spin zero: E_b/E_Ry                                 0.9193272405     difference from the Rust program: 1.675350747021298*^-9
g_I = 1, hard core 1.5/k_max: spin one, central force only: E_b/E_Ry              0.9546259316     difference from the Rust program: 1.3213576899318014*^-9
g_I = 1, hard core 1.5/k_max: spin one with the tensor force: E_b/E_Ry            0.9938935598     difference from the Rust program: 1.6234646960100463*^-10
g_I = 1, hard core 2/k_max: spin zero: E_b/E_Ry                                   0.9160018557     difference from the Rust program: 9.380498600108922*^-10
g_I = 1, hard core 2/k_max: spin one, central force only: E_b/E_Ry                0.9490753388     difference from the Rust program: 1.4261237746282518*^-9
g_I = 1, hard core 2/k_max: spin one with the tensor force: E_b/E_Ry              0.9702338576     difference from the Rust program: 2.1293244945042034*^-10
g_I = 1, hard core 3/k_max: spin zero: E_b/E_Ry                                   0.9091425373     difference from the Rust program: 1.2326524245764858*^-9
g_I = 1, hard core 3/k_max: spin one, central force only: E_b/E_Ry                0.9382203232     difference from the Rust program: 1.452243325594793*^-9
g_I = 1, hard core 3/k_max: spin one with the tensor force: E_b/E_Ry              0.9482952981     difference from the Rust program: 4.586331314726522*^-13
g_I = 1.5, hard core 1/k_max: spin zero: E_b/E_Ry                                 0.8662336580     difference from the Rust program: 5.493742127882228*^-10
g_I = 1.5, hard core 1/k_max: spin one, central force only: E_b/E_Ry              0.9249993112     difference from the Rust program: 1.0638553371578041*^-9
g_I = 1.5, hard core 1/k_max: spin one with the tensor force: E_b/E_Ry            1.4821508513     difference from the Rust program: 2.333661930364883*^-9
g_I = 1.5, hard core 1.5/k_max: spin zero: E_b/E_Ry                               0.8613038572     difference from the Rust program: 9.754042018528253*^-11
g_I = 1.5, hard core 1.5/k_max: spin one, central force only: E_b/E_Ry            0.9147511493     difference from the Rust program: 9.130266542811682*^-10
g_I = 1.5, hard core 1.5/k_max: spin one with the tensor force: E_b/E_Ry          0.9760172296     difference from the Rust program: 7.310594352105682*^-10
g_I = 1.5, hard core 2/k_max: spin zero: E_b/E_Ry                                 0.8561197995     difference from the Rust program: 1.1974456981533876*^-9
g_I = 1.5, hard core 2/k_max: spin one, central force only: E_b/E_Ry              0.9047506485     difference from the Rust program: 8.693015196570286*^-10
g_I = 1.5, hard core 2/k_max: spin one with the tensor force: E_b/E_Ry            0.9358733295     difference from the Rust program: 4.862804603433801*^-10
g_I = 1.5, hard core 3/k_max: spin zero: E_b/E_Ry                                 0.8451923443     difference from the Rust program: 3.668609860341121*^-10
g_I = 1.5, hard core 3/k_max: spin one, central force only: E_b/E_Ry              0.8854984787     difference from the Rust program: 1.505531477263844*^-9
g_I = 1.5, hard core 3/k_max: spin one with the tensor force: E_b/E_Ry            0.8988250259     difference from the Rust program: 3.970894724147911*^-10
g_I = 2, hard core 1/k_max: spin zero: E_b/E_Ry                                   0.8122725258     difference from the Rust program: 1.1950496148216416*^-10
g_I = 2, hard core 1/k_max: spin one, central force only: E_b/E_Ry                0.8869821467     difference from the Rust program: 1.7123873430335834*^-9
g_I = 2, hard core 1/k_max: spin one with the tensor force: E_b/E_Ry              1.4980136314     difference from the Rust program: 3.348545885017984*^-10
g_I = 2, hard core 1.5/k_max: spin zero: E_b/E_Ry                                 0.8059656540     difference from the Rust program: 1.1371292796269472*^-10
g_I = 2, hard core 1.5/k_max: spin one, central force only: E_b/E_Ry              0.8720717150     difference from the Rust program: 1.350701328561854*^-9
g_I = 2, hard core 1.5/k_max: spin one with the tensor force: E_b/E_Ry            0.9475592807     difference from the Rust program: 1.078649725094749*^-9
g_I = 2, hard core 2/k_max: spin zero: E_b/E_Ry                                   0.7991814155     difference from the Rust program: 1.3293666167868423*^-10
g_I = 2, hard core 2/k_max: spin one, central force only: E_b/E_Ry                0.8576683399     difference from the Rust program: 6.130972396434231*^-10
g_I = 2, hard core 2/k_max: spin one with the tensor force: E_b/E_Ry              0.8941777207     difference from the Rust program: 5.719043016938485*^-10
g_I = 2, hard core 3/k_max: spin zero: E_b/E_Ry                                   0.7845904862     difference from the Rust program: 9.60308499386997*^-11
g_I = 2, hard core 3/k_max: spin one, central force only: E_b/E_Ry                0.8303789387     difference from the Rust program: 4.0534897660648994*^-10
g_I = 2, hard core 3/k_max: spin one with the tensor force: E_b/E_Ry              0.8445624599     difference from the Rust program: 2.07535544305415*^-10
g_I = 3, hard core 1/k_max: spin zero: E_b/E_Ry                                   0.7182112668     difference from the Rust program: 6.215528092212708*^-10
g_I = 3, hard core 1/k_max: spin one, central force only: E_b/E_Ry                0.8113810013     difference from the Rust program: 4.5871106912898085*^-10
g_I = 3, hard core 1/k_max: spin one with the tensor force: E_b/E_Ry              1.3533754543     difference from the Rust program: 2.33072361410791*^-9
g_I = 3, hard core 1.5/k_max: spin zero: E_b/E_Ry                                 0.7097889398     difference from the Rust program: 5.436047167961533*^-10
g_I = 3, hard core 1.5/k_max: spin one, central force only: E_b/E_Ry              0.7880334590     difference from the Rust program: 9.381326826485292*^-10
g_I = 3, hard core 1.5/k_max: spin one with the tensor force: E_b/E_Ry            0.8714986555     difference from the Rust program: 1.2070571209221725*^-9
g_I = 3, hard core 2/k_max: spin zero: E_b/E_Ry                                   0.7003441893     difference from the Rust program: 3.144481341976757*^-10
g_I = 3, hard core 2/k_max: spin one, central force only: E_b/E_Ry                0.7659286336     difference from the Rust program: 8.27941493142248*^-10
g_I = 3, hard core 2/k_max: spin one with the tensor force: E_b/E_Ry              0.8032204459     difference from the Rust program: 5.443233641599932*^-10
g_I = 3, hard core 3/k_max: spin zero: E_b/E_Ry                                   0.6794023738     difference from the Rust program: 2.8065438861801795*^-10
g_I = 3, hard core 3/k_max: spin one, central force only: E_b/E_Ry                0.7253477946     difference from the Rust program: 1.1100487196102904*^-10
g_I = 3, hard core 3/k_max: spin one with the tensor force: E_b/E_Ry              0.7374876295     difference from the Rust program: 2.7985969097699126*^-10
g_I = 4, hard core 1/k_max: spin zero: E_b/E_Ry                                   0.6421282365     difference from the Rust program: 1.6739776231844417*^-10
g_I = 4, hard core 1/k_max: spin one, central force only: E_b/E_Ry                0.7418509612     difference from the Rust program: 1.2884593392215038*^-10
g_I = 4, hard core 1/k_max: spin one with the tensor force: E_b/E_Ry              1.1712549226     difference from the Rust program: 3.0458449096215645*^-9
g_I = 4, hard core 1.5/k_max: spin zero: E_b/E_Ry                                 0.6320268623     difference from the Rust program: 2.682675193099726*^-10
g_I = 4, hard core 1.5/k_max: spin one, central force only: E_b/E_Ry              0.7116394186     difference from the Rust program: 1.4415135751733033*^-10
g_I = 4, hard core 1.5/k_max: spin one with the tensor force: E_b/E_Ry            0.7879895122     difference from the Rust program: 8.963124686900414*^-10
g_I = 4, hard core 2/k_max: spin zero: E_b/E_Ry                                   0.6203177140     difference from the Rust program: 2.7413360470518455*^-10
g_I = 4, hard core 2/k_max: spin one, central force only: E_b/E_Ry                0.6836009546     difference from the Rust program: 2.480331495746668*^-10
g_I = 4, hard core 2/k_max: spin one with the tensor force: E_b/E_Ry              0.7155001311     difference from the Rust program: 4.305886758260158*^-10
g_I = 4, hard core 3/k_max: spin zero: E_b/E_Ry                                   0.5939502946     difference from the Rust program: 3.3568048340981704*^-10
g_I = 4, hard core 3/k_max: spin one, central force only: E_b/E_Ry                0.6336855881     difference from the Rust program: 1.572015850825892*^-10
g_I = 4, hard core 3/k_max: spin one with the tensor force: E_b/E_Ry              0.6425021538     difference from the Rust program: 2.2344237571303438*^-10
largest difference of a binding energy of the coupled problem from the Rust program: 3.0458449096215645*^-9
largest difference of a binding energy of one state (all cases above that are not coupled) from the Rust program: 1.7240519012418076*^-9
ALL EXACT CHECKS VERIFIED AND AGREES WITH THE RUST PROGRAM (one state: to 2 x 10^-8; two coupled states: to 10^-6): True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_pair_potential, fig_pair_density, fig_pair_binding, fig_pair_spin (.pdf and .png)
~~~~
<!-- GQ:END -->
