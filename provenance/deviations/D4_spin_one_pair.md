# Provenance note D4: the pair of spin one had not been examined, and the sentence that the forces of the model select the pair of the project at low density is false
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 2 (version 2 adds Section 10: the states with orbital angular momentum, which version 1 named as not examined, were computed)

## 1. The rule

Rule 2 of PROJECT gq says, in the words of its author: "DO NOT LIE! WHEN you LIE, explain in a provenance why you made
up an answer or a response and then pause for further instructions. YOU MUST FOLLOW INSTRUCTIONS EXACTLY, or explain in
a provenance why you cannot, and then pause for further instructions. YOU MUST NOT TAKE SHORTCUTS!" This note is the
explanation that the rule asks for. Section 9 says how the assistant handled the pause, and why.

## 2. The symbols of this note

Units: $c=\hbar=1$; masses, energies and momenta are measured in units of the momentum cutoff $\mathsf k_{\max}$ of the
model, lengths in units of $1/\mathsf k_{\max}$.

| symbol | meaning |
|:--|:--|
| $\hat\Psi_{\rm ds}$; $(+)$, $(-)$ | the dark spinor: a field with eight components, a four-component Dirac spinor that carries a two-valued label of *dark isospin*; its two members |
| $V_{\rm ds}$, $G_{\rm P}$ | the potential of the dark spinor, a mass term and a term of fourth order in the field with the coupling $G_{\rm P}$ |
| $m_\star$, $\theta_\star$ | the mass of the dark spinor after the first symmetry breaking; the *mixing angle* of that breaking ($\cos\theta_\star$ is the ratio of the mass parameter of $V_{\rm ds}$ to $m_\star$). For the benchmark of the project $m_\star=0.428345$ and $\sin^2\theta_\star=0.986375$ |
| $\mathcal Z_\mu$; $\mathcal Y^1_\mu$, $\mathcal Y^2_\mu$; $m_{\mathcal Y}$ | the zeugon (the massless gauge boson of dark isospin that survives the first breaking); the two gauge bosons of dark isospin that become massive, here called the heavy bosons; their mass |
| $g_{\rm I}$, $\alpha_{\mathcal Z}$, $f$ | the gauge coupling of dark isospin; $\alpha_{\mathcal Z}=g_{\rm I}^2/(16\pi)$, the strength of the zeugon force between a member $(+)$ and a member $(-)$; the decay constant of the first breaking, with $m_{\mathcal Y}=g_{\rm I}\sin\theta_\star\,f$ and $1/(2f^2)=105.56$ |
| $\vec r$, $r$; $\delta^3(\vec r)$ | the vector from one particle to the other and its length; the delta function, which stands for a force of zero range |
| $\vec\sigma_{(+)}$, $\vec\sigma_{(-)}$ | the Pauli matrices that act on the spin of the member $(+)$ and of the member $(-)$ |
| $\mathsf{Ten}$, $V_{\rm ten}(r)$ | the *tensor operator* $3(\vec\sigma_{(+)}\cdot\vec r)(\vec\sigma_{(-)}\cdot\vec r)/r^2-\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}$; the function of the distance that multiplies it in the potential energy |
| the pair of the project | one member $(+)$ and one member $(-)$ in the state of total spin zero |
| the pair of spin one | one member $(+)$ and one member $(-)$ in one of the three states of total spin one |
| a pair of like members | two members $(+)$, or two members $(-)$; without orbital angular momentum the exclusion principle allows them the state of spin zero only |
| $r_{\rm B}$, $E_{\rm Ry}$ | the Bohr radius $2/(\alpha_{\mathcal Z}m_\star)=234.70/g_{\rm I}^2$ and the Rydberg energy $\alpha_{\mathcal Z}^2m_\star/4=4.2383\times10^{-5}\,g_{\rm I}^4$ of a member $(+)$ and a member $(-)$ held together by the zeugon: the size and the binding energy that the pair would have if only the zeugon acted |
| $E_{\rm b}$, $r_{\rm c}$ | the binding energy of a pair; the radius of a *hard core*, a force that keeps two particles from coming closer than $r_{\rm c}$ |

## 3. What happened

**The sentences.** On 5 December 2026 the assistant corrected a false statement about the forces between two dark
spinors (provenance note D3 of the project). In the course of that correction it wrote, into three documents, into
the manuscript and into its records, that at low density the forces of the model select the pair of the project.
The sentences, as they entered the repository on that day at 10:33 UTC (commit 42f2ced):

| where | the sentence |
|:--|:--|
| the document on the superfluid (`docs/S4_superfluid`, version 5), Section 5.1 | "For slow particles, that is, at low density, the potential does not distinguish the three channels, and the zeugon alone decides: it attracts the pair of this document and repels the like pairs. At low density the forces of the model select exactly the pair that this document describes." |
| the document on the motion of the superfluid (`docs/S5_superfluid_modes`, version 4), Section 7 | "there the zeugon selects and binds the pair of the project." |
| the document on the dark sector (`docs/S1_dark_sector`, version 7), Section 6 | "So the sentence "the zeugon selects the pair" is true for slow particles at large distances, that is, at low density." |
| the manuscript "Toward Quantum Gravity": abstract; summary of the introduction; section on the pairing strength; conclusions | "for slow particles it is the force that selects their pair of spin zero"; "the zeugon attracts exactly the pair of spin zero made of the two members of the doublet, and ... for slow particles it is the force that selects this pair"; "the zeugon selects and binds the pair ...: there the custodial superfluid is what the forces of the model produce"; "the forces of the model itself select the pair of the two unlike members at low density, where the zeugon decides" |
| the cover letter; the submission information, which repeats the abstract | "Its massless gauge boson attracts the two members of the doublet and, for slow particles, selects their pair of spin zero." |
| provenance note D3, Sections 6 and 8 | "The statement of the project that "the zeugon selects the pair" is true at low density"; "the regime in which the model's own forces produce exactly this pair: low density" |
| the message of the assistant to the owner at 10:33 UTC | "The forces of the model select the pair of the project only at low density" |

**What had been examined.** Three pairs: the pair of the project and the two pairs of like members, all of spin
zero. Among these three the sentences are true: for slow particles the potential acts alike in all three, and the
zeugon attracts the first and repels the other two.

**What had not been examined.** A member $(+)$ and a member $(-)$ without orbital angular momentum have four spin
states, not one: the state of spin zero and three states of spin one. (Two like members have only the state of spin
zero, by the exclusion principle.) No document of the project had asked what the forces do in the three states of
spin one.

**The truth.** Between a slow member $(+)$ and a slow member $(-)$, at the distance $r$ (the gauge coupling of dark
fermion number set to zero):
$$\text{spin zero:}\quad -\frac{\alpha_{\mathcal Z}}{r}\Big[1-2(1+\sin^2\theta_\star)\,e^{-m_{\mathcal Y}r}\Big]+\Big[\frac{1}{2f^2}-G_{\rm P}\sin^2\theta_\star\Big]\delta^3(\vec r) ,$$
$$\text{spin one:}\quad -\frac{\alpha_{\mathcal Z}}{r}\Big[1-\big(\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star\big)\,e^{-m_{\mathcal Y}r}\Big]+\Big[\frac{1}{6f^2}-G_{\rm P}\sin^2\theta_\star\Big]\delta^3(\vec r)+V_{\rm ten}(r)\,\mathsf{Ten} ,$$
$$V_{\rm ten}(r)=-\frac23\sin^2\theta_\star\,\frac{\alpha_{\mathcal Z}}{r}\Big(1+\frac{3}{m_{\mathcal Y}r}+\frac{3}{(m_{\mathcal Y}r)^2}\Big)e^{-m_{\mathcal Y}r} .$$
The zeugon attracts with the same strength in all four spin states, and so does the potential ($-G_{\rm P}\sin^2\theta_\star=-29.59$ at
contact). The heavy bosons act differently:

| | spin zero (the pair of the project) | spin one |
|:--|:--|:--|
| repulsion by the heavy bosons up to the distance $1/m_{\mathcal Y}$, in units of the zeugon's attraction | $2(1+\sin^2\theta_\star)=3.9727$ | $\tfrac43\sin^2\theta_\star-2\cos^2\theta_\star=1.2879$ |
| contact term of the heavy bosons | $1/(2f^2)=105.56$ | $1/(6f^2)=35.19$ |
| sum of the two contact terms | $+75.97$ | $+5.60$ |
| tensor force | none | $V_{\rm ten}(r)\,\mathsf{Ten}$; for $r$ well below $1/m_{\mathcal Y}$ it is $-8.400\,\mathsf{Ten}/r^3$, whatever $g_{\rm I}$ is |

The difference of the two strengths of the first row is $2+\tfrac23\sin^2\theta_\star+2\cos^2\theta_\star$, which is positive for every
mixing angle: **the heavy bosons always repel the pair of spin zero more than the pair of spin one.** The reason is the
exclusion principle: without orbital angular momentum the pair of spin zero is symmetric and the pair of spin one
antisymmetric in the dark-isospin labels of the two particles, and the gauge bosons of dark isospin attract the
antisymmetric state and repel the symmetric one.

**The consequence.** The pair of spin one is bound more strongly than the pair of the project. This follows without
any number: the tensor operator has the average zero in a state without orbital angular momentum, so for every wave
function of that kind the energy in the state of spin one is the energy in the state of spin zero minus a positive
amount; the lowest energy of the pair of spin one can therefore only lie lower, and the tensor force, by mixing in
orbital angular momentum two, lowers it further. In numbers, for two gauge couplings (binding energies in units of
the Rydberg energy; both spin states with the same hard core, which stands for what the model cuts off at the
momentum $\mathsf k_{\max}$; Section 5 names the programs):

| $g_{\rm I}$ | radius of the hard core | spin zero | spin one, without the tensor force | spin one, with the tensor force |
|:--|:--|:--|:--|:--|
| 1 | $1/\mathsf k_{\max}$ | 0.922560 | 0.960257 | 1.335574 |
| 1 | $1.5/\mathsf k_{\max}$ | 0.919327 | 0.954626 | 0.993894 |
| 1 | $2/\mathsf k_{\max}$ | 0.916002 | 0.949075 | 0.970234 |
| 1 | $3/\mathsf k_{\max}$ | 0.909143 | 0.938220 | 0.948295 |
| 2 | $1/\mathsf k_{\max}$ | 0.812273 | 0.886982 | 1.498014 |
| 2 | $1.5/\mathsf k_{\max}$ | 0.805966 | 0.872072 | 0.947559 |
| 2 | $2/\mathsf k_{\max}$ | 0.799181 | 0.857668 | 0.894178 |
| 2 | $3/\mathsf k_{\max}$ | 0.784590 | 0.830379 | 0.844562 |

How much the tensor force adds depends strongly on the radius of the hard core. Below a radius of $0.918/\mathsf k_{\max}$ (for
$g_{\rm I}=1$; between $0.937$ and $0.792$ for the couplings from $0.5$ to $4$) the forces of short range alone, without the zeugon,
bind the pair of spin one; the treatment for slow particles cannot describe such a state. The binding energy of the
pair of spin one is therefore known only as an estimate. That it lies above the binding energy of the pair of the
project is not an estimate.

The sentences of the table at the head of this section are therefore false as they stand. What is true: at low
density the zeugon binds a member $(+)$ and a member $(-)$, in both spin states; among the pairs of spin zero it
selects the pair of the project; and the forces of the model as a whole prefer the pair of spin one to the pair of
spin zero. (All of this is for states without orbital angular momentum. When version 1 of this note was written the
states with orbital angular momentum had not been computed; Section 10 says what was found when they were.)

## 4. Why the assistant did it

Without excuse.

The first document of the project on the dark sector begins its section on the pair with the question "which
spin-zero pairs exist". The restriction to spin zero is a requirement there: a condensate of pairs that leaves
rotations and Lorentz transformations unbroken must be built from a pair without spin. As a requirement it is
legitimate. The assistant then answered every later question about "the pair channels" inside that restriction,
without saying so and without noticing it. When, after the fault of note D3, it had to say which pair the forces of
the model select, it compared the three pairs of spin zero, because those were the pairs that the documents listed.
It did not ask in which states two dark spinors can be. A requirement of the project had silently become a
statement about the forces.

There were warnings that the assistant did not heed, and it had written them itself. The document on the dark
sector and the manuscript say that the gauge bosons of unbroken dark isospin have the strength $-\tfrac34$ in the
antisymmetric isospin state of two particles and $+\tfrac14$ in the symmetric states, and then set the antisymmetric
state aside with the words "A spin-zero pair of the dark spinor is necessarily an isovector of dark isospin". The state that was
set aside is the pair of spin one, and the number $-\tfrac34$ says that the gauge bosons attract it most. And the
section of the manuscript on torsion distinguishes "the singlet" and "the triplet" of the two spins of a member
$(+)$ and a member $(-)$.

Note D3, written one hour earlier, names this very failure for the list of the forces: the assistant "did not go
through the Lagrangian term by term". The assistant drew the lesson for the forces and not for the states. It is the
same shortcut a second time: a conclusion ("the forces select this pair") was written down after an examination
that did not cover the cases it speaks about.

## 5. How it was found, and how the truth was established

The assistant found the fault itself, on 5 December 2026 at about 11:05 UTC. It had written the first draft of a new
document on the pair as a bound state of two slow particles and was checking that draft against the outputs of the
programs. At the passage on the first excited states of a pair it asked which states of two particles exist besides
the one that had been computed, went through them by orbital angular momentum and by spin, and saw that the state of
spin one without orbital angular momentum had never been examined. It worked out the force of the heavy bosons in
that state on paper, found it weaker, reported this to the owner at 11:15 UTC, and then wrote the programs:

| program | route | result |
|:--|:--|:--|
| `code/wolfram/check_pair_spin1.wls` | exact algebra with symbols: the four spin states of a member $(+)$ and a member $(-)$ written with the projectors on particle states, the isospin index carried through, direct and exchange term formed explicitly (checks W1 to W8); the same for moving particles in numbers (check W9); the pair matrix of spin one and its behaviour under dark isospin (check W10) | all ten checks verified |
| `code/rust/pair_spin1` | numbers: explicit spinors, two-particle states, the isospin factors and the sign of the exchange term put in by hand (checks H1 to H3) | at rest: agreement with the exact forms to $1.2\times10^{-15}$ |
| `code/python/pair_spin1.py` | numbers: sixteen one-particle states; the matrix elements follow from the anticommutation rules of the fermion operators alone, so that no sign and no isospin factor is put in by hand (checks J1 to J3) | at rest: agreement to $8.9\times10^{-16}$; for moving particles 480 numbers agree with the Rust program to $3.2\times10^{-13}$, and so do those of the Wolfram program |
| `code/rust/pair_bound` | the binding energies: Numerov's recurrence for one state, and in Johnson's form for the two coupled states of the pair of spin one (checks K1 to K6) | the table of Section 3 |
| `code/python/pair_bound.py` | the same binding energies by the variational method (checks V1 to V6) | 96 values agree with the Rust program to $6.1\times10^{-9}$ |
| `code/wolfram/pair_bound.wls` | exact checks U1 to U9 of the formulas; the same binding energies with the solver IDA | agreement with the Rust program to $3.05\times10^{-9}$ for the 24 coupled states and to $2\times10^{-8}$ for the others |

**The derivation in a few lines** (so that this note can be checked without the programs). For slow particles the
current of the heavy bosons is $\cos\theta_\star$ times the density of the particles plus $\sin\theta_\star$ times their spin
density, and the heavy bosons turn a member $(+)$ into a member $(-)$. Their force between a member $(+)$ and a
member $(-)$ is therefore an exchange force: it is the force between two charges, $\cos^2\theta_\star$ for the densities and
$-\sin^2\theta_\star\,\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}$ for the spin densities, times the operator that exchanges the dark-isospin labels
of the two particles. That operator is $+1$ in a symmetric and $-1$ in an antisymmetric isospin state. Without orbital
angular momentum the pair of spin zero (antisymmetric in the spins, $\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}=-3$) is symmetric in the isospin
labels: the strength is $\cos^2\theta_\star+3\sin^2\theta_\star$, a repulsion. The pair of spin one (symmetric in the spins,
$\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}=+1$) is antisymmetric in the isospin labels: the strength is $-(\cos^2\theta_\star-\sin^2\theta_\star)$, which for the
benchmark is a repulsion three times weaker. With the remaining part of the field of a massive vector boson (the
part that the heavy bosons received when they absorbed the Goldstone modes of the first breaking), which adds
$\sin^2\theta_\star$ times a term of the form of the exchange of a pion between two nucleons, these become the two formulas of
Section 3. The pair of spin one of the dark spinor is the counterpart of the deuteron: the state of two nucleons of
spin one that is antisymmetric in isospin, and that the tensor force of pion exchange helps to bind.

## 6. What is affected, and what is not

**Not affected.** Every number that the project has computed for its superfluid: those numbers belong to a model
that the documents state as an assumption (a reduced pairing interaction with a constant coupling in the channel of
the pair of the project). The forces in the pairs of spin zero computed for note D3. The statement that the zeugon
attracts a member $(+)$ and a member $(-)$ and repels two like members, and that for slow particles it is the force
that distinguishes the pair of the project from the two pairs of like members.

**Affected.**

1. The sentence that the forces of the model select the pair of the project at low density is withdrawn. They
   select a pair of one member $(+)$ and one member $(-)$; between its two spin states the heavy bosons decide, and
   they decide for spin one.
2. With note D3 this means: the pair of the project, of spin zero, is not the pair that the forces of the model
   prefer in either regime that has been examined. At the density of the benchmark the potential prefers pairs of
   like members (as far as the forces are computed there); at low density the heavy bosons prefer the pair of spin
   one. That the pair of spin zero condenses is an assumption of the project's model of the superfluid in both
   regimes.
3. Two of the three ways forward that note D3 put to the owner rested on the withdrawn sentence (to add the regime
   of low density as the regime "in which the model's own forces produce exactly this pair", and to move the
   benchmark there). They no longer do what they were meant to do.
4. What the requirement of item [3] of the task asks, that the new gauge boson mediates the pairing of two dark
   spinors, holds at low density: the zeugon binds a member $(+)$ and a member $(-)$ for every gauge coupling that
   was tried, in both spin states.
5. The pair of spin one is unchanged by all transformations of dark isospin (check W10): it carries no charge of
   the zeugon and none of the heavy bosons. A condensate of such pairs would break the dark fermion number, as the
   superfluid of the project does, and in addition the symmetry under rotations of space, because its order
   parameter is a vector.
6. Not examined yet: the states with orbital angular momentum. In them the force of the heavy bosons has the
   opposite sign, because it is an exchange force. In the state of spin one with orbital angular momentum one and
   total angular momentum zero the tensor operator has the value $-4$, so that the tensor force attracts there, twice
   as strongly as in the pair of spin one without orbital angular momentum. For a small hard core that state may
   lie lower still. This is the next computation. (Done since: Section 10.)

## 7. What was corrected

| file | correction |
|:--|:--|
| `docs/S4_superfluid` (version 6) | Section 5.1: the fourth consequence is restricted to the pairs of spin zero, and a fifth gives the comparison of all four spin states and says that the pair of that document is an assumption at low density too; Sections 0, 8 and 9 follow |
| `docs/S5_superfluid_modes` (version 5) | Section 7: point (c) is restricted to the pairs of spin zero, and a point (d) gives the same comparison |
| `docs/S1_dark_sector` (version 8) | Section 6: the sentence on when the zeugon selects the pair is restricted to the pairs of spin zero, and the pair of spin one is added, with its forces; the paragraph on the first breaking says that the antisymmetric isospin state is a pair of spin one |
| the manuscript `manuscript/toward_quantum_gravity` | abstract, summary, the section on the pair, the section on the pairing strength, and the limitations named in the conclusions: the same correction; a new subsection states the forces in the pair of spin one and the binding energies of both pairs, with one table and one figure |
| the cover letter and the submission information | the third result is reworded |
| provenance note D3 (version 2) | a section is added that states this correction in full, because D3 itself contains the withdrawn sentence |
| a new document, `docs/S9_pair_bound_state` | the bound pairs of two slow dark spinors in both spin states: forces, binding energies by three programs, and what the three methods of the project say at low density |
| the provenance files of these documents, the MASTER provenance (version 10), the task record, the handoff file | record the fault, the new symbols and the six new programs |

The wrong versions remain in the history of the repository; the assistant does not rewrite that history unless the
owner tells it to.

## 8. What this leaves to the owner

The question that note D3 put to the owner must be put again, because the answer "low density" that the assistant
had offered is gone. The pair of the project has spin zero. The forces of the model, as far as they are computed,
prefer other pairs. Three ways forward:

1. **Keep the superfluid of the project as a model with a stated assumption:** that the pair which condenses is the
   pair of spin zero, with a coupling that is put in. The documents and the manuscript then say plainly that the
   forces of the model prefer pairs of like members at the density of the benchmark and the pair of spin one at low
   density. This changes least. It is what the corrected documents now say.
2. **Take the pair that the forces of the model do select at low density, the pair of spin one, as the pair of the
   project,** and work out its condensate: a superfluid whose order parameter is a vector. Its ground state, its
   modes and its gravitation differ from those computed so far. Before that, its binding energy must be settled,
   which needs the forces at the cutoff (the computation of the next paragraph).
3. **Change the model so that its forces favour the pair of spin zero,** as items [3] and [5] of the task allow
   (a new potential, or a new gauge group). Two possibilities that the assistant can name, neither of which it has
   examined: a term of the potential that attracts in the channel of the pair of spin zero, in which case the
   potential and not the zeugon alone causes the pairing; or a second two-valued label on the dark spinor, so that a
   pair which is antisymmetric in dark isospin, the state that the gauge bosons attract, can have spin zero.

The assistant has not decided this. It continues with what all three ways need: the two-body problem and the gap
equation with the momentum cutoff of the model itself in place of the hard core, with all the forces, for the pair
of spin zero, for the pair of spin one and for pairs of like members, at low density and at the density of the
benchmark.

## 9. The pause that rule 2 prescribes

After the incident of provenance note D2 (a made-up number, earlier on the same day) the assistant paused and asked
the owner for instructions. He answered: "push everything you have to repo NOW , then continue all stages and do not
stop", and he repeated the same order at 08:55 UTC. As after the fault of note D3, the assistant reads that answer as
the owner's instruction for an incident of this kind: report it at once, explain it in a provenance note, correct
it, and do not stop the remaining stages. It reported the present fault to the owner at 11:15 UTC, before the
programs were written, and it did not pause. This is the third incident under rule 2 on one day, and the second in
one matter. The reading is stated here as a reading, so that the owner can overrule it; if he says that rule 2 means
a pause every time, the assistant pauses. What it holds back until he decides is everything that would change the
model or the conclusions of the manuscript beyond the corrections of Section 7.

## 10. Added in version 2: the states with orbital angular momentum

**Why this section exists.** Point 6 of Section 6 said that the states with orbital angular momentum had not been
examined and that one of them might lie lower for a small hard core. They were computed on the same day, in this
order: first the exact checks, then the three programs, and only then the sentences. Nothing of what follows was
written into a document before the programs agreed.

**What was computed.** The lowest state of each of the nine kinds of state of a member $(+)$ and a member $(-)$ in which
a part of the wave function has the orbital angular momentum zero, one or two, for six gauge couplings and with a
hard core of a chosen radius, by the three programs of Section 5 for the binding energies (`code/rust/pair_bound`,
`code/python/pair_bound.py`, `code/wolfram/pair_bound.wls`), after two new exact checks of the tensor operator in
these states (W11 and W12 of `code/wolfram/check_pair_spin1.wls`) and a new check, with the fermion operators and no
sign put in by hand, that the force of the heavy bosons has the opposite sign between pair states that are odd under
the exchange of the two places (J4 of `code/python/pair_spin1.py`).

**What was found.**

1. In the states with odd orbital angular momentum the force of the heavy bosons has the opposite sign (check J4:
   up to corrections of second order in the speed of the particles).
2. In the state of spin one with the orbital angular momentum one and the total angular momentum zero the tensor
   operator has the value $-4$ (check W11). The tensor force, with its sign reversed, attracts there like
   $-33.60/(\mathsf k_{\max}^2r^3)$ at distances below $1/m_{\mathcal Y}$, twice as strongly as in the pair of spin one.
3. With a hard core of one and a half cutoff lengths or more, the states with orbital angular momentum one are bound
   by about a quarter of a Rydberg energy and those with two by about a ninth, as with the zeugon alone. The pair of
   spin one remains the most strongly bound of the nine kinds of state, and the pair of the project the second.
4. With a smaller hard core the state of point 2 falls below all the others. It is bound as strongly as the pair of
   spin one when the radius of the core is between $1.42$ and $1.47$ cutoff lengths (for the gauge couplings from $0.5$
   to $4$); the forces of short range alone, without the zeugon, bind it when the core is smaller than $1.41$ to $1.31$
   cutoff lengths. Its binding energy then grows very fast: for $g_{\rm I}=1$ it is $0.105\,m_\star$ at $1.3$ cutoff lengths and
   $1.50\,m_\star$ at one cutoff length; for $g_{\rm I}=2$ it is $0.120\,m_\star$ and $1.53\,m_\star$.
5. The three programs agree: the Python program with all 168 binding energies of the seven kinds of state with
   orbital angular momentum to $7.1\times10^{-9}$ of their values, the Wolfram program with the 120 of them that it computes
   to $6.7\times10^{-9}$; ten of the radii of point 4 were computed again by the Python program and twelve by the Wolfram
   program, with relative differences below $5.0\times10^{-9}$.

**What this changes.** The sentence of Section 3 that the forces of the model prefer the pair of spin one to the pair
of spin zero stays true. What is no longer known is which state of two slow dark spinors is the lowest: it is the
pair of spin one if the hard core that stands for the cutoff is larger than about $1.4$ cutoff lengths, and the state
of point 2 if it is smaller. The model does not fix that radius, and where the state of point 2 is the lowest its
binding energy is of the order of the mass, where the treatment for slow particles does not hold. For the three ways
forward of Section 8: the first is unchanged. The second, to build the project on the pair of spin one, now needs
first the answer to the question whether the pair of spin one is the lowest state. The third is unchanged. The
computation that all three need, and that the last paragraph of Section 8 names, has become more urgent: the
two-body problem with the momentum cutoff of the model itself and with the forces for particles of any speed.

**A correction of numbers.** The same work showed that six numbers which the Rust program printed for the critical
radius of the hard core of the pair of spin one were wrong in their fifth and sixth decimals (the search for the
state of zero binding energy had not gone far enough out). This note gives these radii with three decimals
(Section 3), which did not change.

**Under rule 2.** No sentence of the documents was false in this matter: they said that these states had not been
examined and that one might lie lower. The fault that this note records, a conclusion drawn before the list of the
states was complete, would have been repeated if the words "the lowest state is a pair of spin one" had stood
without the condition "among the states without orbital angular momentum"; the last build before the push of
version 1 had put that condition into every such sentence.
