# Provenance of the document "Two slow dark spinors held together by the zeugon: the bound pairs of spin zero and of spin one, the states with orbital angular momentum, and the regime of low density"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 2 (for version 2 of the document, which adds the states with orbital angular momentum)

## 0. What this file is

This is the provenance file of one document of PROJECT gq: the document with the title above, whose three versions are
the files `docs/S9_pair_bound_state.md`, `docs/S9_pair_bound_state.tex` and `docs/S9_pair_bound_state.pdf`. A *provenance
file* is the record of how a document came to be: who wrote it, when, from which inputs and with which tools; where
each of its statements comes from (a program, a derivation by hand, or the published literature); the complete source
code of every program, the command that runs it, and the complete output of its execution; and what went wrong on the
way and how it was corrected. This file is complete in itself: every symbol it uses is defined in Section 4, and every
program and output it speaks of is printed in Section 6.

## 1. The document

| item | value |
|:--|:--|
| title | Two slow dark spinors held together by the zeugon: the bound pairs of spin zero and of spin one, the states with orbital angular momentum, and the regime of low density |
| what it answers | items [3] and [4] of the task of PROJECT gq, for the regime of low density (Section 2 of this file states them and says what the document does not do) |
| version described here | version 2, of 5 December 2026. Version 1, of the same day, had no states with orbital angular momentum (its Sections 2.6 and 6.3 and its Figure 5 are new); Section 8 of this file lists what else changed |
| author of the task and of its rules | Patrick Lee Nash, Ph.D. |
| writer of the text and of the programs | the assistant of PROJECT gq, an artificial-intelligence model (Claude, made by Anthropic), working on the author's computer at his request |
| how the three versions are made | the Markdown file is written by hand; the LaTeX file is made from it by the program `md2tex.py` of the project; the PDF file is made from the LaTeX file by pdfLaTeX, run by `latexmk` |

The files of the document and the tables written by its programs, as they were when this provenance was made (SHA-256 is
a fingerprint of the content of a file: two files with the same SHA-256 have the same content). The PDF file of the
document and the files of its five figures (`figures/fig_pair_potential`, `fig_pair_density`, `fig_pair_binding`,
`fig_pair_spin` and `fig_pair_orbital`, each `.pdf` and `.png`) are not in the list, because each carries the date and time at which it was made
and so changes its fingerprint each time it is made again, although its content stays the same.

<!-- GQ:HASH docs/S9_pair_bound_state.md docs/S9_pair_bound_state.tex reports/pair/checks_wolfram.tsv reports/pair/spin1_checks_wolfram.tsv reports/pair/spin1_forces_rust.tsv reports/pair/spin1_forces_python.tsv reports/pair/bound_rust.tsv reports/pair/bound_table_rust.tsv reports/pair/bound_scan_rust.tsv reports/pair/bound_wave_rust.tsv reports/pair/bound_spin_rust.tsv reports/pair/bound_spin1_central_rust.tsv reports/pair/bound_core_scan_rust.tsv reports/pair/bound_orbital_rust.tsv reports/pair/bound_orbital_scan_rust.tsv reports/pair/bound_critical_rust.tsv reports/pair/bound_python.tsv reports/pair/bound_checks_wolfram.tsv reports/pair/bound_wolfram.tsv -->
```
docs/S9_pair_bound_state.md   (470499 bytes)
    sha256 125d2ffb2c0a5c8f2a93c64fdfe89695b07aaae7f2808a1b0fdc9c5a12740142
docs/S9_pair_bound_state.tex   (487043 bytes)
    sha256 2b409821798cf862cbcba68c24c23a6adaccf2c99e2937a15c1ae5a4cbc46b3a
reports/pair/checks_wolfram.tsv   (2120 bytes)
    sha256 df7d37b060e28704569b005536044a83d77df41fd2aa3dab23f7c7256e652127
reports/pair/spin1_checks_wolfram.tsv   (4683 bytes)
    sha256 dc2eb9a3808833602f4727429cf728d400d154956558fc3540bb12f68273c2b3
reports/pair/spin1_forces_rust.tsv   (21965 bytes)
    sha256 3473031c2561308e73b6e9cf2b9fd6b608961c29d23b278f594b29645d45e992
reports/pair/spin1_forces_python.tsv   (23413 bytes)
    sha256 02112d1dd50b2e4be5e27c5926556cdd2c5cc6b53bd3753b69263bee421b9cea
reports/pair/bound_rust.tsv   (67073 bytes)
    sha256 76cc78cca4e7e2a994be0e2f1da3b30f0028c7c4f6e3e2bde1f9f2f50a1f5c96
reports/pair/bound_table_rust.tsv   (1539 bytes)
    sha256 57ddb6c68a1163b10b0e30b1a2d1ceabe0196825c8724014a6c48832b5a6bc5c
reports/pair/bound_scan_rust.tsv   (2838 bytes)
    sha256 7623f3aadf7f1ed9ff350ecde3f084e5cca04c8b344617976869ce90bb5872fd
reports/pair/bound_wave_rust.tsv   (23416 bytes)
    sha256 79ab0a2e93914990edcdd2fbbc23e4be64b944a1fa8ae588dcef52c939c3c667
reports/pair/bound_spin_rust.tsv   (2726 bytes)
    sha256 91adb2e56ad6c82d89f40513a767372ec0160174ac4b8095020cdbb2793a818b
reports/pair/bound_spin1_central_rust.tsv   (730 bytes)
    sha256 d596c3f9068e023c660994247f6295a8f6db8faafa60054494c042eaa7426ab7
reports/pair/bound_core_scan_rust.tsv   (6438 bytes)
    sha256 4246b39ec989b079ba5523fe6414cc42504fd6715f634b224f3ebc96a38eb5f6
reports/pair/bound_orbital_rust.tsv   (3876 bytes)
    sha256 a9ce0ae97f4161415dc1028264641d8a405d4e855ce70188926e8eb1660a896d
reports/pair/bound_orbital_scan_rust.tsv   (33689 bytes)
    sha256 9314c500a4bbfb2e80c93784828f257d4ccf02aaeef6351bf765a57d177ab290
reports/pair/bound_critical_rust.tsv   (626 bytes)
    sha256 94bfa678c3cb1a3b615d2ac33664ecec5de58c4b48f2acbd70fe0cd7d8ebf508
reports/pair/bound_python.tsv   (28762 bytes)
    sha256 1ed18962e0fd82a643f291e5171f08a9b8a9e807969d2a7c61a54bc7740f78c6
reports/pair/bound_checks_wolfram.tsv   (2827 bytes)
    sha256 b1aea2a9ee97f9503fb7ad9e6997ed20301e5583bb075a07aa5b2126156517b0
reports/pair/bound_wolfram.tsv   (54226 bytes)
    sha256 fa234666e9dbb3c8854ee30f24a4548e76e403b5279e7d109a706893a617c6da
```
<!-- GQ:END -->

The command that makes the `.tex` and the `.pdf` from the `.md` (given from the top folder of the repository):

```
code/scripts/build_doc.sh docs/S9_pair_bound_state.md
```

It first makes the listings and outputs printed inside the document identical to the files of the repository (program
`fill_blocks.py`), then converts the Markdown to LaTeX (program `md2tex.py`), then runs `latexmk -pdf` with a time limit of
360 seconds, and reports errors, undefined references and lines that are too wide.

## 2. What was asked (the items of the task that the document answers)

In the words of this file, not of the task: **[3]** the new gauge boson of the project must mediate the pairing of two
dark spinors and the condensation of the pairs; if that cannot be had, the potential or the gauge group is to be
changed. **[4]** analyse the condensation of the pairs, mediated by the zeugon, by three techniques: (a) the effective
action of Cornwall, Jackiw and Tomboulis (CJT), (b) the transformation of Hubbard and Stratonovich (HS), (c) the scheme
of Kohn and Sham of density-functional theory (KS); compute the ground state, the first excited state and the gap.

**What the document does of these items.** It computes what the forces of the model do between two dark spinors that
move slowly: the zeugon binds a member $(+)$ and a member $(-)$ for every gauge coupling that was tried, in the state
of spin zero, in the states of spin one and in the states with orbital angular momentum. It shows what the three
techniques give in the limit of low density for the pair of spin zero.

**What the document does not do of these items** (it says so in its Section 10). It does not show that the pair of spin
zero, the pair of the project, is the pair that condenses: it shows that the pair of spin one is bound more strongly,
and that for a hard core below about 1.4 cutoff lengths a state with orbital angular momentum one is bound more
strongly still. It does not decide which of these is the lowest state in the model, because that depends on the
forces at the cutoff. It does not work out the condensate of pairs of spin one or of pairs with orbital angular
momentum. It does not treat the density of the benchmark of the project. The binding energy of the pair of spin one
is given as an estimate that depends on the forces at the cutoff.

## 3. Inputs

| input | what it was used for |
|:--|:--|
| the task of PROJECT gq, a message of the author of 4 December 2026 | what is asked; the rules |
| the result of the mean-field treatment of the self-interaction of the dark spinor, for the mass parameter $0.05\,\mathsf k_{\max}$ and the quartic coupling $30/\mathsf k_{\max}^2$: the order parameter $\upsilon_\star=0.425417072572\,\mathsf k_{\max}$, the mass $m_\star=0.428345287865\,\mathsf k_{\max}$, the decay constant $f=0.068822744\,\mathsf k_{\max}$ and the mass $0.068352264\,g_{\rm I}\mathsf k_{\max}$ of the heavy bosons, computed by three programs of the project in agreement | the constants of the forces; the programs of the document read them from the tables `reports/dark/first_breaking_rust.tsv` and `reports/dark/first_breaking_python.tsv` of the repository |
| the result of the project's computation of the coupling of the dark spinor to gravitation: the contact term that torsion leaves, $+\tfrac38\kappa_{\rm E}\,\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}\,\delta^3(\vec r)$ | the last row of the list of the forces and the comparison at the end of Section 2.5 of the document; no number of a table depends on it |

No file of the author and no published work was read for this document. The works that the document lists under
"References" were **not opened** during this work; what the document says about them comes from the assistant's knowledge
of the literature and is marked as such in Section 7 of this file.

## 4. Symbols used in this file

Units: $c=\hbar=1$; masses, energies and momenta in units of the momentum cutoff $\mathsf k_{\max}$, lengths in units of $1/\mathsf k_{\max}$.

| symbol | meaning |
|:--|:--|
| $(+)$, $(-)$ | the two members of the dark spinor, a quantized fermion field with eight anticommuting components (a four-component Dirac spinor that is a doublet of the new gauge group of dark isospin); each member is a four-component Dirac field |
| $V_{\rm ds}$, $G_{\rm P}$ | the potential of the dark spinor; the coupling of its term of fourth order ($30/\mathsf k_{\max}^2$) |
| $\upsilon_\star$, $m_\star$, $\theta_\star$, $f$ | the order parameter of the first symmetry breaking at its minimum; the mass of the dark spinor after it; the mixing angle, $\sin\theta_\star=\upsilon_\star/m_\star$ ($\sin^2\theta_\star=0.986375$); the decay constant |
| $g_{\rm I}$, $\alpha_{\mathcal Z}$, $m_{\mathcal Y}$ | the gauge coupling of dark isospin; $g_{\rm I}^2/(16\pi)$, the strength of the force of the zeugon (the massless gauge boson of dark isospin) between a member $(+)$ and a member $(-)$; the mass $g_{\rm I}\sin\theta_\star f$ of the two heavy gauge bosons of dark isospin |
| $\vec r$, $r$, $\delta^3(\vec r)$ | the vector from one particle to the other, its length, the delta function |
| $\vec\sigma_{(+)}$, $\vec\sigma_{(-)}$; $\mathsf{Ten}$ | the Pauli matrices that act on the spins of the two members; the tensor operator $3(\vec\sigma_{(+)}\cdot\vec r)(\vec\sigma_{(-)}\cdot\vec r)/r^2-\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}$ |
| $V_{\rm ten}(r)$ | the function that multiplies $\mathsf{Ten}$ in the potential energy of the states of spin one |
| $V_{\rm c}$, $r_{\rm c}$ | the strength of a contact potential $V_{\rm c}\,\delta^3(\vec r)$; the radius of a hard core |
| $r_{\rm B}$, $E_{\rm Ry}$, $\varrho$ | the Bohr radius $2/(\alpha_{\mathcal Z}m_\star)$ and the Rydberg energy $\alpha_{\mathcal Z}^2m_\star/4$ of the pair; the distance in units of the Bohr radius |
| $E_{\rm b}$, $E'_{\rm b}$ | the binding energy of a pair in its lowest state, and in its next state without orbital angular momentum |
| ${}^1{\rm S}_0$, ${}^3{\rm S}_1$-${}^3{\rm D}_1$, ${}^1{\rm P}_1$, ${}^3{\rm P}_0$, ${}^3{\rm P}_1$, ${}^3{\rm P}_2$-${}^3{\rm F}_2$, ${}^1{\rm D}_2$, ${}^3{\rm D}_2$, ${}^3{\rm D}_3$-${}^3{\rm G}_3$ | the names of the nine kinds of state of a member $(+)$ and a member $(-)$: the upper number is twice the total spin plus one; the upright letter S, P, D, F, G stands for the orbital angular momentum 0, 1, 2, 3, 4; the lower number is the total angular momentum; two names joined by a dash name one state with two parts that the tensor force couples. ${}^1{\rm S}_0$ is the pair of the project, ${}^3{\rm S}_1$-${}^3{\rm D}_1$ the pair of spin one |
| $J_3$, $J_5$ | the Bessel functions of the first kind of the orders 3 and 5 |
| $\mu_{\rm N}$, $n_{\rm N}$, $\mathsf k_{\rm F}$ | the chemical potential and the density of dark fermion number; the Fermi momentum of an unpaired gas |
| $G_{\rm pair}(\vec k,\vec k')$, $\Delta_k$, $\chi_k$ | the pairing coupling, the pair field and the pair amplitude as functions of the momenta |
| $\kappa_{\rm E}$, $M_{\rm Pl}$ | Einstein's coupling, $8\pi$ times Newton's constant; the Planck mass, with $\kappa_{\rm E}=8\pi/M_{\rm Pl}^2$ |
| F1 to F8; W1 to W12; H1 to H3; J1 to J5; K1 to K11; V1 to V10; U1 to U10 | names of the checks of the seven programs (Section 6) |

## 5. Every statement of the document and the evidence for it

"Rust", "Python" and "Wolfram" name the outputs printed in Section 6. Where a section of the document gives a table,
every row of the table was made again from the result tables by a small script and compared with the row of the
document, character by character (Section 8, last row of the table).

| statement of the document | section | evidence |
|:--|:--|:--|
| what is taken as given about the dark spinor; the benchmark values | 1 | Section 3 of this file; Rust (`pair_bound`) prints $m_\star$, $\sin^2\theta_\star$; the table of the first breaking gives $\upsilon_\star$, $f$ and $m_{\mathcal Y}/g_{\rm I}$ |
| the field of mass $m_\star$; the three densities of the potential | 2.1 | check F1 (exact) |
| the list of the forces, term by term | 2.1 | made by going through the Lagrangian of the model: the two terms of the potential, the three gauge bosons of dark isospin, the gauge boson of dark fermion number, gravitation with torsion. What lies beyond one exchange and one action of the term of fourth order is named in Section 10 of the document as not done |
| the potential gives the same attraction of zero range between any two dark spinors, in any state of the spins | 2.1 | checks F7 and W3 (exact); H2, J2 (numbers, at rest) |
| the zeugon attracts a member $(+)$ and a member $(-)$ equally in all four spin states; it repels two like members | 2.1 | checks F5 and W4 (exact); H2, J2 |
| the heavy bosons do not act between two like members | 2.1 | check F6 (exact) |
| the four spin states; the pair of the project is the state of spin zero, symmetric in the isospin labels; the states of spin one are antisymmetric in them and unchanged by dark isospin | 2.2 | checks W1 and W10 (exact). That two like members have only the state of spin zero without orbital angular momentum is the exclusion principle |
| the force in the state of spin zero, in momentum and in distance; $V_{\rm c}=75.9704$; $1/(2f^2)=105.56$; the strength $3.9727$; the change of sign at $1.38/m_{\mathcal Y}$ | 2.3 | checks F6, F7, F8, W5, U7 (exact); Rust: 75.970382035069, 105.561617436744, 3.972749026778; $\ln(3.972749)=1.379458$ |
| the force in the states of spin one; the strength $1.2879$; the contact terms $35.19$ and $5.5960$; the tensor force and its short-distance form $-8.400/r^3$ | 2.4 | checks W5, W6, W7, W8, U8 (exact); H2, J2; for moving particles 480 numbers of the three programs agree to $3.2\times10^{-13}$ (W9, J3); Rust: 1.287915044631, 35.187205812248, 5.595970410573, 8.400326607917 |
| the difference of the two strengths is $2+\tfrac23\sin^2\theta_\star+2\cos^2\theta_\star$, positive for every mixing angle | 2.4 | check U8 (exact); Rust (`pair_spin1`) prints 2.684833982148 for the benchmark |
| why the heavy bosons treat the two spin states differently | 2.4 | an explanation in words of the checks W2, W5 and W1; the comparison with the deuteron is from the literature (Section 7) |
| among the states without orbital angular momentum, the lowest state of a member $(+)$ and a member $(-)$ has spin one, for every coupling and every mixing angle | 2.5 | an argument given in the text (the variational method, with the forces of Sections 2.3 and 2.4); check K6 confirms it in each of the 24 cases computed, and Figure 4 over the whole range of the radius of the core |
| which states with orbital angular momentum there are, and their symmetry in the dark-isospin labels | 2.6 | the rule that the exchange of the places, of the spins and of the labels together changes the sign of a state of two fermions; the same rule gave the labels of Section 2.2, which the checks W1 and W10 confirm for the states without orbital angular momentum |
| the contact terms do not act in a part of the wave function that has orbital angular momentum | 2.6 | such a part vanishes at zero distance; for slow particles, where a contact term acts through the wave function at zero distance only. No program checks this for the cutoff of the model |
| the force of the heavy bosons has the opposite sign in the states with odd orbital angular momentum; the two formulas | 2.6 | an argument in the text: the heavy bosons have no direct term (checks F6, W5), and the boson carries the sum of the two relative momenta. Check J4 (Python, fermion operators, no sign put in by hand) confirms both: the element between two pair states is the force at the sum of the momenta (deviation $1.8\times10^{-6}$ of the largest element at momenta of $3.5\times10^{-5}$ of the mass; with the difference of the momenta in its place the deviation is 0.61), and between two odd combinations it has the opposite sign, with deviations of second order in the speed ($1.2\times10^{-9}$ and $1.2\times10^{-5}$ at the two speeds tried) |
| the tensor operator is $-4$ along the line that joins the particles and $+2$ across it; the table of the nine kinds of state with their matrices; each matrix has the eigenvalues $2$ and $-4$ | 2.6 | checks W8, W11, W12 (exact) |
| $4V_{\rm ten}\to-33.60/(\mathsf k_{\max}^2r^3)$ | 2.6 | four times the printed coefficient: Rust 8.400326607917 |
| what remains true for moving particles: a correction of first order in the speed that connects even with odd wave functions; no force between spin zero and spin one | 2.6 | check J4: the element between an even and an odd combination is $2.8\times10^{-6}$ and $2.8\times10^{-4}$ of the largest element at the two speeds (ratio 100.0); check J5: the largest element between the state of spin zero and a state of spin one at the three pairs of momenta of the table is $6.0\times10^{-17}$. The document draws no further conclusion from the correction |
| two like members with orbital angular momentum feel only a repulsion | 2.6 | that they cannot exchange one heavy boson follows from the charge of the zeugon (check F6 computes it for spin zero); the rest is the list of Section 2.1 |
| the radial equation of a state with orbital angular momentum; the hydrogen values $\tfrac14$, $\tfrac19$, $\tfrac1{16}$ | 3 | checks W11, W12 (the functions of the direction and the centrifugal terms 2, 6, 12, 20); K7, K9, V7 (the programs reproduce the hydrogen values to $1.3\times10^{-10}$) |
| what torsion would change: $-9\pi/M_{\rm Pl}^2$ and $+3\pi/M_{\rm Pl}^2$; $37.70$ against $70.37$ | 2.5 | arithmetic from the contact term of torsion (Section 3 of this file) with $\vec\sigma_{(+)}\cdot\vec\sigma_{(-)}=-3$ and $+1$ (check W2), and from the two printed contact terms |
| the units of the pair; the equation for one state; hydrogen; the first order | 3 | checks U1, U2, U3 (exact); Rust: 234.6960915946, 4.238325349033e-5, 16.04200925635; first order 0.9023636997 |
| the two coupled equations | 3 | checks W8, U8, U9 (exact) |
| the three methods | 3 | the three programs, Section 6; each is described in the head of its source file |
| the table of the pair of spin zero | 4 | Rust (every number); Python and Wolfram agree with the three binding energies of each row to $2.4\times10^{-9}$ and $1.6\times10^{-9}$ (checks V3, and the lines of the Wolfram output) |
| the readings of that table; the conditions | 4 | numbers of the table and of the Rust output (probabilities inside the repulsive region: 6.88e-5 to 3.31e-3); $1/m_\star=2.3346$, $33.50/2.3346=14.3$, $9/(4\pi)=0.716$ are arithmetic |
| the scattering length of the contact terms, $0.9777$ and $0.8219$ | 5 | check U5 (exact formulas); Rust: 0.9777239551, 0.8219169698 |
| the hard core in the hydrogen problem; agreement with the exact solution to $5.2\times10^{-12}$ | 5 | check U4; the Wolfram output prints the difference 5.2045e-12 |
| the table of the contact terms | 5 | Rust (every number); Python and Wolfram as above |
| two like members do not bind in this estimate: $29.59$ against $46.08$ and $35.32$ | 5 | Rust: 29.5912354017, 46.0824698237, 35.3243424001; the criterion is the vanishing of the denominator of check U5 |
| the pair of spin one with the central force only: a lower bound; the table | 6.1 | the argument of Section 2.5; Rust (every number; scattering lengths 0.1700927839 and 0.1646624905); Python agrees to $2.4\times10^{-10}$ (check V5), Wolfram to $1.8\times10^{-9}$ |
| the attracting combination of the tensor force; $16.80$; the distance $7.20$ | 6.2 | the eigenvalues $2$ and $-4$ of the matrix of check W8 (arithmetic); Rust: 8.4003266079 and 7.1964806381 |
| a force that attracts like $1/r^3$ has no lowest state without a cut | 6.2 | from the literature (Section 7); the dependence on the radius of the core that the document shows is computed |
| the table of both pairs with a common hard core | 6.2 | Rust (every number); Python agrees with all 96 numbers to $6.1\times10^{-9}$ and exceeds none by more than $2.9\times10^{-10}$ (check V6); Wolfram agrees to $1.8\times10^{-9}$ (one state) and $3.05\times10^{-9}$ (two coupled states) |
| the critical radius of the core; the lowest state for smaller cores | 6.2 | Rust: 0.936864, 0.917960, 0.896388, 0.874258, 0.831475, 0.792314 (version 1 of this file gave six decimals that were wrong in the last two: Section 8); Python finds those for $g_{\rm I}=1$ and $2$ again to $5.0\times10^{-9}$ (check V10). And Rust: 0.002514, 0.046233, 0.242268 (units of $\mathsf k_{\max}$) with the ratios 0.0059, 0.1079, 0.5656 to the mass; these three were computed by the Rust program only |
| Figure 4 | 6.2 | drawn by the Wolfram program from a table of the Rust program (82 points); inspected by eye |
| the table of the four kinds of state with orbital angular momentum one; the bounds for the three kinds with two | 6.3 | Rust (every number; the 72 values for orbital angular momentum two lie between 0.1111037878 and 0.1111134482); Python agrees with all 168 numbers to $7.1\times10^{-9}$ of the larger of the number and one and exceeds none by more than $6.8\times10^{-12}$ of it (check V8); Wolfram agrees with the 120 that it computes to $6.7\times10^{-9}$ (one radial function) and $1.1\times10^{-10}$ (two) |
| the reading of that table | 6.3 | entries of the table and of the table of Section 6.2 (0.593950 and 1.000306 are its smallest and largest entries for the cores of one and a half cutoff lengths and more) |
| the critical radii of the five kinds of state in which the tensor force attracts; no such radius for the other four | 6.3 | Rust (every number; check K11 for the outer radius of the search); Python for $g_{\rm I}=1$ and $2$: ten radii to $5.0\times10^{-9}$ (check V10); Wolfram for the states ${}^3{\rm P}_0$ and ${}^3{\rm D}_2$, six couplings: twelve radii to $6.8\times10^{-10}$. That the states ${}^1{\rm P}_1$, ${}^3{\rm P}_1$ and ${}^1{\rm D}_2$ have no bound state without the zeugon for a core of a thousandth of $1/m_{\mathcal Y}$: the Rust program tests it for each coupling. For the pair of the project it is the statement that a force which repels everywhere binds nothing |
| the check with a formula: $14.393$, $6.380162$, $1.4143$; $8.771484$, $0.37414$ | 6.3 | check U10 (exact: the Bessel solution, its behaviour far outside, the first zeros with 30 digits); check K8 (the Rust program finds the critical radius of a pure inverse-cube force to $1.4\times10^{-10}$ of the formula); Rust: 3.598240319028, 1.414316962852, 0.3741398947929, 6.380161895924, 8.77148381596 |
| the radius at which the state ${}^3{\rm P}_0$ and the pair of spin one are bound equally | 6.3 | Rust (bisection on the difference of the two binding energies); Python: at 0.999999 times that radius the state ${}^3{\rm P}_0$ is bound more strongly, at 1.000001 times less strongly, for all six couplings (check V9). Not computed by the Wolfram program |
| the binding energy of the state ${}^3{\rm P}_0$ below its critical radius, in units of the cutoff and of the mass | 6.3 | Rust (every number); Python and Wolfram agree with the values in Rydberg energies to $4.4\times10^{-8}$ and $3.5\times10^{-8}$ of them (checks V9 and the lines of the Wolfram output). The ratios to the mass are printed by the Rust program |
| Figure 5 | 6.3 | drawn by the Wolfram program from a table of the Rust program (97 radii for each of two couplings, nine kinds of state); the dashed line is a tenth of the printed mass divided by the printed Rydberg energy; inspected by eye |
| what this means: the order of the states depends on the radius of the core; the model does not fix that radius; no binding energy can be given where the state ${}^3{\rm P}_0$ is the lowest; states with higher orbital angular momentum | 6.3 | conclusions drawn in the text from the tables. That the order changes at the radius of the table holds for the nine kinds of state that were computed. That states with higher orbital angular momentum have smaller critical radii is an expectation, marked as such |
| a condensate of such pairs in nature | 6.3 | from the literature (Section 7) |
| the pairing model with a coupling that depends on the momenta; the gap equation; the three effective potentials | 7 | written by hand in the text, as the extension of the model of the earlier documents of the project to a force with a range; no program evaluates them |
| the low-density forms and the passage to the equation of the pair | 7 | derived by hand in the text, with the expansions of check U6 (exact) |
| the table of the gap and of the excitation energies | 7 | Rust: chemical potentials and binding energies with the hard core; the gap is half of the binding energy (arithmetic) |
| the pairing model contains the pair of spin zero only; a gas of pairs of spin zero is not the state of lowest energy | 7 | follows from Section 6; that the conservation laws allow two pairs of spin zero to become two pairs of spin one is an argument in words, and no rate was computed |
| the benchmark in the units of the pair | 8 | Rust (every number) |
| the worked example | 9 | numbers of the tables and of the Rust output; $0.047\times4.2383\times10^{-5}=2.0\times10^{-6}$ is arithmetic; its last paragraph: entries of the tables of Section 6.3 (15152 is the printed 15152.2302) |

## 6. The programs: source code, commands, outputs and execution records

### 6.1 Tools, and how to compile and run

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

All programs of the repository are run, and their executions recorded, by one script:

<!-- GQ:FILE code/scripts/run_all.sh -->
File `code/scripts/run_all.sh`:

```
lines    125
bytes    8764
sha256   d7673a7982c782408a5c09529cf45ceb7720aa0d4a33256cceeb6ad23ac636f9
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# run_all.sh -- PROJECT gq: execute every program of the repository and record
# the execution (rule 9 of the project: the code must be executed, with
# provenance).
#
# For each program the script records, in the table reports/runs/RUNS.tsv,
#   name, language, command, started_utc, seconds, exit_code, sha256_stdout
# and keeps the complete standard output (and error output) of the run in
# reports/runs/<name>.out.txt.  Before anything is started, the script
# check_wolfram_lock.sh makes sure that no program of the repository can start a
# Wolfram kernel other than the one of /Applications/Wolfram.app; if that check
# fails, nothing is run.  Each program is limited to 360 seconds (rule 0:
# stop signal at 360 s, kill signal 10 s later).  Wolfram programs are run by
# code/scripts/wolfram_run.sh, i.e. with /Applications/WolframScript.app and
# /Applications/Wolfram.app.  Rust programs are compiled first (the compile
# time is not part of the recorded run time).
#
# The script also writes reports/runs/TOOLS.tsv: the tools that were used
# (operating system, Wolfram programs, Rust, Python, LaTeX) with their versions
# and the files they are run from, as found at the time of the run.
#
# USE (from any folder):   code/scripts/run_all.sh
# The order matters in eight places: superfluid_wolfram reads the table written
# by superfluid_rust; gravity_python and gravity_wolfram read the results
# written by gravity_rust; darkenergy_python and darkenergy_wolfram read the
# results written by darkenergy_rust; modes_python and modes_wolfram read the
# results written by modes_rust; pair_forces_rust and pair_forces_python read
# the tables of the first breaking (written by dark_breaking_rust and
# dark_breaking_python), and pair_forces_python compares itself with the table
# written by pair_forces_rust; pair_spin1_python and pair_spin1_wolfram compare
# themselves with the table written by pair_spin1_rust (which reads the table of
# dark_breaking_rust); pair_bound_python and pair_bound_wolfram compare
# themselves with the tables written by pair_bound_rust, and pair_bound_wolfram
# draws its figures from them; and the four programs of the manuscript come
# last, in this order: manuscript_numbers reads the result tables of all other
# programs and writes the registry of the numbers of the manuscript,
# manuscript_figures reads the result tables and that registry and draws the
# thirteen figures, manuscript_make puts the numbers into the text, and
# manuscript_symbols lists every letter of that text and of the other documents
# (for rule 8).
# -----------------------------------------------------------------------------
set -uo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$root"
mkdir -p reports/runs
tsv=reports/runs/RUNS.tsv
printf 'name\tlanguage\tcommand\tstarted_utc\tseconds\texit_code\tsha256_stdout\n' > "$tsv"
fail=0
# ---- before anything is started: only the two Wolfram applications of /Applications may be used ----
code/scripts/check_wolfram_lock.sh || { echo "run_all: stopped, nothing was run"; exit 1; }
# ---- the tools and their versions --------------------------------------------
tools=reports/runs/TOOLS.tsv
WSBIN="/Applications/WolframScript.app/Contents/MacOS/wolframscript"
WKBIN="/Applications/Wolfram.app/Contents/MacOS/WolframKernel"
tool() { printf '%s\t%s\t%s\n' "$1" "$2" "$3" >> "$tools"; }
printf 'tool\tversion\tpath\n' > "$tools"
tool "operating system"  "$(sw_vers -productName) $(sw_vers -productVersion), $(uname -sr), $(uname -m)" "-"
tool "WolframScript"     "$("$WSBIN" -version 2>&1 | head -1)" "$WSBIN"
tool "Wolfram kernel"    "$(timeout -k 10 360 "$WSBIN" -local "$WKBIN" -code '$Version' 2>&1 | head -1)" "$WKBIN"
tool "Rust compiler"     "$(rustc --version)" "$(command -v rustc)"
tool "Cargo"             "$(cargo --version)" "$(command -v cargo)"
tool "Python"            "$(python3 --version 2>&1)" "$(command -v python3)"
tool "pdfTeX"            "$(pdflatex --version | head -1)" "$(command -v pdflatex)"
tool "latexmk"           "$(latexmk -v 2>&1 | grep -m1 -i version)" "$(command -v latexmk)"
tool "timeout"           "$(timeout --version | head -1)" "$(command -v timeout)"
# ---- the programs -------------------------------------------------------------
run() {
  local name="$1" lang="$2" cmd="$3"
  local out="reports/runs/$name.out.txt" t0 t1 rc started
  started="$(date -u +%Y-%m-%dT%H:%M:%SZ)"; t0=$(date +%s)
  bash -c "$cmd" > "$out" 2>&1; rc=$?
  t1=$(date +%s)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$lang" "$cmd" "$started" "$((t1-t0))" "$rc" "$(shasum -a 256 "$out" | cut -d' ' -f1)" >> "$tsv"
  printf '%-26s %-8s %4ss  exit %s\n' "$name" "$lang" "$((t1-t0))" "$rc"
  [ "$rc" -ne 0 ] && fail=1
  return 0
}
# compile the Rust programs (not timed as runs)
for c in lord_check dark_breaking superfluid eos gravity darkenergy modes pair_forces pair_spin1 pair_bound algebra_check; do
  (cd "code/rust/$c" && timeout -k 10 360 cargo build --release -q) || { echo "build failed: $c"; fail=1; }
done
W="code/scripts/wolfram_run.sh"
run lord_part1_wolfram      Wolfram "$W code/wolfram/check_lord_part1.wls"
run lord_part2_wolfram      Wolfram "$W code/wolfram/check_lord_part2.wls"
run lord_dictionary_wolfram Wolfram "$W code/wolfram/check_lord_dictionary.wls"
run lord_check_rust         Rust    "cd code/rust/lord_check && timeout -k 10 360 cargo run --release -q"
run dark_algebra_wolfram    Wolfram "$W code/wolfram/check_dark_sector.wls"
run dark_breaking_rust      Rust    "cd code/rust/dark_breaking && timeout -k 10 360 cargo run --release -q"
run dark_breaking_python    Python  "timeout -k 10 360 python3 code/python/dark_breaking.py"
run dark_breaking_wolfram   Wolfram "$W code/wolfram/dark_breaking.wls"
run superfluid_rust         Rust    "cd code/rust/superfluid && timeout -k 10 360 cargo run --release -q"
run superfluid_python       Python  "timeout -k 10 360 python3 code/python/superfluid.py"
run superfluid_wolfram      Wolfram "$W code/wolfram/superfluid.wls"
run eos_rust                Rust    "cd code/rust/eos && timeout -k 10 360 cargo run --release -q"
run gravity_flrw_wolfram    Wolfram "$W code/wolfram/check_gravity_flrw.wls"
run gravity_coupling_wolfram Wolfram "$W code/wolfram/check_gravity_coupling.wls"
run gravity_metrics_wolfram Wolfram "$W code/wolfram/check_gravity_metrics.wls"
run torsion_wolfram         Wolfram "$W code/wolfram/check_torsion.wls"
run gravity_rust            Rust    "cd code/rust/gravity && timeout -k 10 360 cargo run --release -q"
run gravity_python          Python  "timeout -k 10 360 python3 code/python/gravity.py"
run gravity_wolfram         Wolfram "$W code/wolfram/gravity.wls"
run axial_wolfram           Wolfram "$W code/wolfram/check_axial.wls"
run darkenergy_rust         Rust    "cd code/rust/darkenergy && timeout -k 10 360 cargo run --release -q"
run darkenergy_python       Python  "timeout -k 10 360 python3 code/python/darkenergy.py"
run darkenergy_wolfram      Wolfram "$W code/wolfram/darkenergy.wls"
run modes_rust              Rust    "cd code/rust/modes && timeout -k 10 360 cargo run --release -q"
run modes_python            Python  "timeout -k 10 360 python3 code/python/modes.py"
run modes_wolfram           Wolfram "$W code/wolfram/modes.wls"
run pair_forces_wolfram     Wolfram "$W code/wolfram/check_pair_forces.wls"
run pair_forces_rust        Rust    "cd code/rust/pair_forces && timeout -k 10 360 cargo run --release -q"
run pair_forces_python      Python  "timeout -k 10 360 python3 code/python/pair_forces.py"
run pair_spin1_rust         Rust    "cd code/rust/pair_spin1 && timeout -k 10 360 cargo run --release -q"
run pair_spin1_python       Python  "timeout -k 10 360 python3 code/python/pair_spin1.py"
run pair_spin1_wolfram      Wolfram "$W code/wolfram/check_pair_spin1.wls"
run pair_bound_rust         Rust    "cd code/rust/pair_bound && timeout -k 10 360 cargo run --release -q"
run pair_bound_python       Python  "timeout -k 10 360 python3 code/python/pair_bound.py"
run pair_bound_wolfram      Wolfram "$W code/wolfram/pair_bound.wls"
run manuscript_algebra_rust Rust    "cd code/rust/algebra_check && timeout -k 10 360 cargo run --release -q"
run manuscript_algebra_wolfram Wolfram "$W code/wolfram/check_manuscript_algebra.wls"
run manuscript_numbers_python Python "timeout -k 10 360 python3 code/python/manuscript_numbers.py"
run manuscript_figures_wolfram Wolfram "$W code/wolfram/manuscript_figures.wls"
run manuscript_make_python  Python  "timeout -k 10 360 python3 code/python/manuscript_make.py"
run manuscript_symbols_python Python "timeout -k 10 360 python3 code/python/manuscript_symbols.py"
echo "table: $tsv"
exit $fail
~~~~
<!-- GQ:END -->

A Wolfram program of the project is started only through this script, which names the two applications WolframScript
and Wolfram of the folder `/Applications` by their full paths and limits the run to 360 seconds:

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

### 6.2 The forces in the pairs of spin zero: the Wolfram program `check_pair_forces.wls`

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

### 6.3 The forces in all four spin states: the Wolfram program `check_pair_spin1.wls`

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

### 6.4 The forces in all four spin states: the Rust program `pair_spin1`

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

### 6.5 The forces in all four spin states: the Python program `pair_spin1.py`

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

### 6.6 The bound pairs: the Rust program `pair_bound`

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
lines    1278
bytes    74103
sha256   484dc85db5dd40ad05ffae4b47966ecfc76fae40a87ecac5e961ea35ab0dade8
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
//! STATES WITH ORBITAL ANGULAR MOMENTUM (checks W11 and W12 of check_pair_spin1.wls).  The heavy bosons turn a
//! member (+) into a member (-): their force exchanges the two particles.  Between two states of the relative
//! motion that are even under the exchange of the two places it is the force written above; between two states
//! that are odd (odd orbital angular momentum) it has the opposite sign.  The contact terms do not act on slow
//! particles in a state with orbital angular momentum (the wave function vanishes where the particles touch).
//! With L for the orbital angular momentum, the radial equation has the centrifugal term L(L+1)/rho^2 and
//!     spin zero, L even:  v_C = -(2/rho)(1 - gamma_0 exp(-sigma rho)) ;
//!     spin zero, L odd:   v_C = -(2/rho)(1 + gamma_0 exp(-sigma rho)) ;
//!     spin one,  L even:  v_C = -(2/rho)(1 - gamma_1 exp(-sigma rho))  and the tensor force  +v_T Ten ;
//!     spin one,  L odd:   v_C = -(2/rho)(1 + gamma_1 exp(-sigma rho))  and the tensor force  -v_T Ten .
//! On the three states of spin one the tensor operator is the matrix Ten = 2 - 6 n n (n: the direction from one
//! particle to the other): it has the value -4 where the spin vector points along n, and +2 where it is
//! perpendicular to n.  NAMES OF THE STATES, in the usual way of spectroscopy: first the number 2 x (spin) + 1,
//! then a letter for the orbital angular momentum (S, P, D, F, G for 0, 1, 2, 3, 4), then the total angular
//! momentum J; two names joined by a dash are two radial functions coupled by the tensor force:
//!     1S0 (the pair of the project), 3S1-3D1, 1P1, 3P0, 3P1, 3P2-3F2, 1D2, 3D2, 3D3-3G3
//! are all the states in which a part has the orbital angular momentum zero, one or two.  Values of Ten:
//! 3P0: -4;  3P1: +2;  3D2: +2;  between the two parts (orbital angular momentum J-1 and J+1) of a coupled state:
//!     {{-2(J-1)/(2J+1), 6 sqrt(J(J+1))/(2J+1)}, {6 sqrt(J(J+1))/(2J+1), -2(J+2)/(2J+1)}} ,
//! which is {{0, sqrt8}, {sqrt8, -2}} for J = 1, {{-2/5, 6 sqrt6/5}, {6 sqrt6/5, -8/5}} for J = 2 and
//! {{-4/7, 6 sqrt12/7}, {6 sqrt12/7, -10/7}} for J = 3.  The attraction of the tensor force is therefore
//! 4 |v_T| in the state 3P0 and in one mixture of 3P2-3F2 (odd L), and 2 |v_T| in one mixture of 3S1-3D1, in 3D2
//! and in one mixture of 3D3-3G3 (even L).  Because |v_T| grows like 1/rho^3, each of these states is bound by
//! the forces of short range alone when the hard core is small enough; the program finds that radius for each.
//! METHOD, ONE STATE WITH ORBITAL ANGULAR MOMENTUM: the same recurrence in the form of Johnson for one function,
//! R[n] = U[n] - 1/R[n-1]; the number of states bound more strongly than eps is the number of negative R[n].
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
//!   K7  the program for one state with orbital angular momentum: hydrogen, eps = 1/4, 1/9, 1/16 for the lowest
//!       state with the orbital angular momentum one, two, three; and without orbital angular momentum it gives
//!       the same eigenvalues as the first program for one state with a hard core (to 2e-9)
//!   K8  a pure force -beta/rho^3 with the centrifugal term L(L+1)/rho^2 and no other force: the radius of the
//!       hard core at which a state of zero binding energy appears is 4 beta/j^2, where j is the first zero of
//!       the Bessel function of the order 2L+1 (L = 1 and 2)
//!   K9  the program for two coupled states with centrifugal terms: hydrogen gives 1/4, 1/9, 1/16, 1/16 for the
//!       parts with the orbital angular momentum one and three; and with the tensor force switched off the
//!       coupled state 3P2-3F2 gives the eigenvalue of the program for one state
//!   K10 accuracy of the eigenvalues of the states with orbital angular momentum in the table (difference of
//!       two extrapolations and change by a larger outer radius, relative to the eigenvalue): below 2e-8
//!   K11 the radii of the hard core below which the forces of short range alone bind a state do not change by
//!       more than 1e-7 of their value when the outer radius of the search is made ten times smaller
//!
//! RUN (from the folder code/rust/pair_bound):  cargo run --release
//! OUTPUT: reports/pair/bound_rust.tsv (quantity, value), reports/pair/bound_table_rust.tsv (one row for each
//! gauge coupling), reports/pair/bound_scan_rust.tsv (the binding energy as a function of sigma),
//! reports/pair/bound_wave_rust.tsv (potential and radial function for the figure),
//! reports/pair/bound_spin_rust.tsv (spin zero and spin one for each gauge coupling and each radius of the core),
//! reports/pair/bound_spin1_central_rust.tsv (spin one with the central force only, one row for each gauge coupling),
//! reports/pair/bound_core_scan_rust.tsv (the binding energies as functions of the radius of the hard core, for a figure),
//! reports/pair/bound_orbital_rust.tsv (the seven kinds of state with orbital angular momentum, for each gauge
//! coupling and each radius of the core), reports/pair/bound_orbital_scan_rust.tsv (all nine kinds of state as
//! functions of the radius of the hard core, for a figure), reports/pair/bound_critical_rust.tsv (the radius of
//! the hard core below which the forces of short range alone bind each kind of state).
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

/// The central force and the function v_T of the tensor force, in units of the Rydberg energy:
/// v_C = -(2/rho)(zeugon - gamma exp(-sigma rho)),  v_T = -ten (1/rho)(1 + 3/(sigma rho) + 3/(sigma rho)^2) exp(-sigma rho).
/// `zeugon` is a switch for the attraction of the zeugon (1: on; 0: off, to ask whether the forces of short
/// range alone bind the pair).  For odd orbital angular momentum the force of the heavy bosons has the opposite
/// sign: then gamma is given with a minus sign, and so is the value of the tensor operator.
fn v_central(gamma: f64, zeugon: f64, sigma: f64, rho: f64) -> f64 {
    -(2.0 / rho) * (zeugon - gamma * (-sigma * rho).exp())
}
fn v_tensor(ten: f64, sigma: f64, rho: f64) -> f64 {
    let x = sigma * rho;
    -ten * (1.0 / rho) * (1.0 + 3.0 / x + 3.0 / (x * x)) * (-x).exp()
}

/// The problem of two coupled states (spin one with the tensor force): central strength gamma, strength
/// `ten` of the tensor force, inverse range sigma, radius of the hard core (it must be positive), the switch
/// for the zeugon, the centrifugal terms cen[0], cen[1] (L(L+1) of the two radial functions), and the matrix
/// {{tm[0], tm[1]}, {tm[1], tm[2]}} that multiplies v_T: the matrix of the tensor operator between the two
/// parts, with the opposite sign for odd orbital angular momentum (see the head of the file).
#[derive(Clone, Copy)]
struct Coupled {
    gamma: f64,
    ten: f64,
    sigma: f64,
    core: f64,
    zeugon: f64,
    cen: [f64; 2],
    tm: [f64; 3],
}
/// The coupled state 3S1-3D1: orbital angular momentum zero and two, tensor matrix {{0, sqrt8}, {sqrt8, -2}}.
fn sd(gamma: f64, ten: f64, sigma: f64, core: f64, zeugon: f64) -> Coupled {
    Coupled { gamma, ten, sigma, core, zeugon, cen: [0.0, 6.0], tm: [0.0, 8.0_f64.sqrt(), -2.0] }
}
/// The number of states of the coupled problem that are bound more strongly than eps: the number of
/// negative eigenvalues of the matrices R[n] of Johnson's form of Numerov's recurrence (see the head of the file).
fn count_coupled(p: &Coupled, eps: f64, dt: f64, rho_max: f64) -> usize {
    let t0 = p.core.ln();
    let m = ((rho_max.ln() - t0) / dt).round() as usize;
    let h2 = dt * dt / 12.0;
    let (ca, cd) = (p.cen[0] + 0.25, p.cen[1] + 0.25);
    let mut count = 0usize;
    // the inverse of R[0] is zero, because the solutions vanish at the hard core
    let (mut ia, mut ib, mut id) = (0.0_f64, 0.0_f64, 0.0_f64);
    for i in 1..=m {
        let rho = (t0 + (i as f64) * dt).exp();
        let (vc, vt) = (v_central(p.gamma, p.zeugon, p.sigma, rho), v_tensor(p.ten, p.sigma, rho));
        // Q = rho^2 (V + eps) + 1/4,
        // V = {{vc + tm[0] vt + cen[0]/rho^2, tm[1] vt}, {tm[1] vt, vc + tm[2] vt + cen[1]/rho^2}}
        let qa = rho * rho * (vc + p.tm[0] * vt + eps) + ca;
        let qb = rho * rho * p.tm[1] * vt;
        let qd = rho * rho * (vc + p.tm[2] * vt + eps) + cd;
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

/// One state with orbital angular momentum: centrifugal term cen = L(L+1), central strength gamma, and the
/// tensor force tval * v_T, where tval is the value of the tensor operator in the state (gamma and tval with
/// the opposite sign for odd orbital angular momentum).  The radius of the hard core must be positive.
#[derive(Clone, Copy)]
struct Single {
    gamma: f64,
    ten: f64,
    sigma: f64,
    core: f64,
    zeugon: f64,
    cen: f64,
    tval: f64,
}
/// The number of states of the problem `Single` that are bound more strongly than eps: Johnson's form of
/// Numerov's recurrence for one function, R[n] = U[n] - 1/R[n-1]; every negative R[n] is one node.
fn count_single(p: &Single, eps: f64, dt: f64, rho_max: f64) -> usize {
    let t0 = p.core.ln();
    let m = ((rho_max.ln() - t0) / dt).round() as usize;
    let h2 = dt * dt / 12.0;
    let c = p.cen + 0.25;
    let mut count = 0usize;
    let mut inv = 0.0_f64; // the inverse of R[0] is zero, because the solution vanishes at the hard core
    for i in 1..=m {
        let rho = (t0 + (i as f64) * dt).exp();
        let q = rho * rho * (v_central(p.gamma, p.zeugon, p.sigma, rho) + p.tval * v_tensor(p.ten, p.sigma, rho) + eps) + c;
        if h2 * q > 0.5 {
            break; // as in the coupled problem: far outside the solution only grows
        }
        let r = 12.0 / (1.0 - h2 * q) - 10.0 - inv;
        if r < 0.0 {
            count += 1;
        }
        inv = 1.0 / r;
    }
    count
}

/// A count of the states that are bound more strongly than eps, as a function of (eps, dt, rho_max).
type Count<'a> = &'a dyn Fn(f64, f64, f64) -> usize;
/// Eigenvalue number `level` for the step dt, by bisection on such a count.
fn eigen_count_h(count: Count, level: usize, dt: f64, rho_max: f64) -> f64 {
    let mut lo = 1e-6;
    let mut hi = 4.0;
    // a strongly bound state can lie above 4: widen the interval until no more than `level` states lie above hi
    while count(hi, dt, rho_max) > level {
        hi *= 4.0;
        if hi > 1e12 {
            return f64::INFINITY;
        }
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if count(mid, dt, rho_max) <= level {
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
/// Eigenvalue with extrapolation in the step (as in `eigen`): the value, the difference of the two
/// extrapolated values, and the change by a larger outer radius.
fn eigen_count(count: Count, level: usize, dt: f64) -> (f64, f64, f64) {
    let rough = eigen_count_h(count, level, 2.0 * dt, 60.0);
    let rho_max = (34.0 / rough.sqrt()).max(40.0);
    let e1 = eigen_count_h(count, level, dt, rho_max);
    let e2 = eigen_count_h(count, level, 0.5 * dt, rho_max);
    let e4 = eigen_count_h(count, level, 0.25 * dt, rho_max);
    let ex_a = e2 + (e2 - e1) / 15.0;
    let ex_b = e4 + (e4 - e2) / 15.0;
    let e2_far = eigen_count_h(count, level, 0.5 * dt, 1.25 * rho_max);
    (ex_b, (ex_b - ex_a).abs(), (e2_far - e2).abs())
}
fn eigen_coupled(p: &Coupled, level: usize, dt: f64) -> (f64, f64, f64) {
    eigen_count(&|eps, d, r| count_coupled(p, eps, d, r), level, dt)
}
fn eigen_single(p: &Single, level: usize, dt: f64) -> (f64, f64, f64) {
    eigen_count(&|eps, d, r| count_single(p, eps, d, r), level, dt)
}
/// One of the kinds of state with orbital angular momentum: one radial function, or two coupled ones.
#[derive(Clone, Copy)]
enum Kind {
    One(Single),
    Two(Coupled),
}
impl Kind {
    fn count(&self, eps: f64, dt: f64, rho_max: f64) -> usize {
        match self {
            Kind::One(s) => count_single(s, eps, dt, rho_max),
            Kind::Two(c) => count_coupled(c, eps, dt, rho_max),
        }
    }
    fn eigen(&self, level: usize, dt: f64) -> (f64, f64, f64) {
        eigen_count(&|eps, d, r| self.count(eps, d, r), level, dt)
    }
}

/// The radius of the hard core at which a state of zero binding energy appears.  `bound(core)` says whether a
/// bound state exists for that radius; it must be true at `lo` and false at `hi`.  Bisection on a logarithmic scale.
fn critical_radius(bound: &dyn Fn(f64) -> bool, lo0: f64, hi0: f64) -> f64 {
    let (mut lo, mut hi) = (lo0, hi0);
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
/// A state of almost zero binding energy is seen as a node of the solution far outside: the states are counted
/// at the binding energy CRIT_EPS, and the solution is followed out to the radius `far`/sigma (without the zeugon
/// the forces end at a few times 1/sigma).  For a state that has a part without orbital angular momentum the radius
/// of the core found in this way differs from the true one by about (range of the forces)/(outer radius), so the
/// outer radius must be very large: CRIT_FAR.  (The first version of this program used 4000/sigma and the binding
/// energy 1e-12; its radii for the state 3S1-3D1 were too small by 1 to 4 units in the fifth decimal.  Check K11.)
const CRIT_EPS: f64 = 1.0e-18;
const CRIT_FAR: f64 = 4.0e7;
/// The radius of the hard core (in units of r_B) below which the forces of short range alone, without the
/// attraction of the zeugon, bind the pair of spin one in the state 3S1-3D1.
fn critical_core(gamma: f64, ten: f64, sigma: f64, dt: f64, far: f64) -> f64 {
    let bound = |core: f64| -> bool { count_coupled(&sd(gamma, ten, sigma, core, 0.0), CRIT_EPS, dt, far / sigma) > 0 };
    critical_radius(&bound, 1e-3 / sigma, 20.0 / sigma)
}

/// The Bessel function J_n(x) of whole order n by its power series (for the check K8 only; x below 12).
fn bessel_j(n: usize, x: f64) -> f64 {
    let half = 0.5 * x;
    let mut term = 1.0;
    for k in 1..=n {
        term *= half / (k as f64); // (x/2)^n / n!
    }
    let mut sum = term;
    for k in 1..80 {
        term *= -half * half / ((k as f64) * ((k + n) as f64));
        sum += term;
    }
    sum
}
/// The first positive zero of J_n: J_n is positive between 0 and that zero, which lies above n.
fn bessel_zero(n: usize) -> f64 {
    let mut a = n as f64;
    let mut b = a + 0.25;
    while bessel_j(n, b) > 0.0 {
        a = b;
        b += 0.25;
    }
    for _ in 0..80 {
        let mid = 0.5 * (a + b);
        if bessel_j(n, mid) > 0.0 {
            a = mid;
        } else {
            b = mid;
        }
    }
    0.5 * (a + b)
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
            let two = sd(gam, 0.0, sigma, core, 1.0);
            for level in 0..2 {
                let (ea, _, _) = eigen(&one, level, h);
                let (eb, _, _) = eigen_coupled(&two, level, h);
                k5 = k5.max((ea - eb).abs());
            }
        }
        // hydrogen with a small hard core: the levels are 1 (1s), 1/4 (2s), then the state with orbital angular
        // momentum two at 1/9 (the hard core lowers the third state without orbital angular momentum below it)
        let hyd2 = sd(0.0, 0.0, 1.0, 1.0e-3, 1.0);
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
            let cp = sd(gamma1, ten, sigma, core, 1.0);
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
        let rstar = critical_core(gamma1, ten, sigma, h, CRIT_FAR) * rb;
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
            let (e, _, _) = eigen_coupled(&sd(gamma1, ten, sigma, rc / rb, 1.0), 0, h);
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

    // ---------------- states with orbital angular momentum one and two ----------------
    println!();
    println!("STATES WITH ORBITAL ANGULAR MOMENTUM (one member (+) and one member (-); the names are explained at the head of the program)");
    let root6 = 6.0_f64.sqrt();
    let root12 = 12.0_f64.sqrt();
    let names = ["1P1", "3P0", "3P1", "3P2-3F2", "1D2", "3D2", "3D3-3G3"];
    // the state number `which` (in the order of `names`); for odd orbital angular momentum the central term of
    // the heavy bosons and the tensor operator enter with the opposite sign
    let kind = |which: usize, sigma: f64, core: f64, zeugon: f64| -> Kind {
        match which {
            0 => Kind::One(Single { gamma: -gamma, ten, sigma, core, zeugon, cen: 2.0, tval: 0.0 }),
            1 => Kind::One(Single { gamma: -gamma1, ten, sigma, core, zeugon, cen: 2.0, tval: 4.0 }),
            2 => Kind::One(Single { gamma: -gamma1, ten, sigma, core, zeugon, cen: 2.0, tval: -2.0 }),
            3 => Kind::Two(Coupled { gamma: -gamma1, ten, sigma, core, zeugon, cen: [2.0, 12.0], tm: [0.4, -1.2 * root6, 1.6] }),
            4 => Kind::One(Single { gamma, ten, sigma, core, zeugon, cen: 6.0, tval: 0.0 }),
            5 => Kind::One(Single { gamma: gamma1, ten, sigma, core, zeugon, cen: 6.0, tval: 2.0 }),
            _ => Kind::Two(Coupled { gamma: gamma1, ten, sigma, core, zeugon, cen: [6.0, 20.0], tm: [-4.0 / 7.0, 6.0 * root12 / 7.0, -10.0 / 7.0] }),
        }
    };

    // K7: the program for one state with a centrifugal term
    {
        let mut k7a: f64 = 0.0;
        let mut vals = [0.0_f64; 3];
        for (i, (cen, exact)) in [(2.0, 0.25), (6.0, 1.0 / 9.0), (12.0, 1.0 / 16.0)].iter().enumerate() {
            let (e, _, _) = eigen_single(&Single { gamma: 0.0, ten: 0.0, sigma: 1.0, core: 1.0e-3, zeugon: 1.0, cen: *cen, tval: 0.0 }, 0, h);
            vals[i] = e;
            k7a = k7a.max((e - exact).abs());
        }
        let mut k7b: f64 = 0.0;
        let core = 1.0 / rb_g2; // g_I = 1, a hard core of the radius 1/k_max
        for &gam in [gamma, gamma1].iter() {
            for level in 0..2 {
                let (ea, _, _) = eigen(&Problem { gamma: gam, sigma: sigma_g, core }, level, h);
                let (eb, _, _) = eigen_single(&Single { gamma: gam, ten: 0.0, sigma: sigma_g, core, zeugon: 1.0, cen: 0.0, tval: 0.0 }, level, h);
                k7b = k7b.max((ea - eb).abs());
            }
        }
        let good = k7a < 2e-9 && k7b < 2e-9;
        println!("K7  {}  one state with orbital angular momentum: hydrogen eps = {:.12}, {:.12}, {:.12} (exact 1/4, 1/9, 1/16), largest error {:.2e}; without orbital angular momentum against the first program: largest difference {:.2e}",
            if good { "verified" } else { "FAILS  " }, vals[0], vals[1], vals[2], k7a, k7b);
        all_ok &= good;
        rows.push(("check K7: hydrogen, lowest states with the orbital angular momentum one, two, three: largest error".into(), format!("{:.3e}", k7a)));
        rows.push(("check K7: program for one state with orbital angular momentum, set to zero, minus the first program for one state: largest difference".into(), format!("{:.3e}", k7b)));
    }
    // K8: a pure force -beta/rho^3 (beta = 1) with the centrifugal term: critical radius of the hard core 4 beta/j^2
    {
        let mut k8: f64 = 0.0;
        let mut text = String::new();
        let sig = 1.0e-4; // v_T -> -(3 ten/sigma^2)/rho^3 for sigma rho << 1; ten = sigma^2/3 gives beta = 1
        for &(ell, cen) in [(1usize, 2.0_f64), (2usize, 6.0_f64)].iter() {
            let j = bessel_zero(2 * ell + 1);
            let exact = 4.0 / (j * j);
            let bound = |core: f64| -> bool {
                count_single(&Single { gamma: 0.0, ten: sig * sig / 3.0, sigma: sig, core, zeugon: 0.0, cen, tval: 1.0 }, 1e-12, h, 1.0e7) > 0
            };
            let found = critical_radius(&bound, 1.0e-2, 1.0);
            k8 = k8.max((found / exact - 1.0).abs());
            text.push_str(&format!(" L = {}: first zero of J_{} = {:.12}, 4/j^2 = {:.10}, found {:.10};", ell, 2 * ell + 1, j, exact, found));
            rows.push((format!("check K8: first zero of the Bessel function of the order {}", 2 * ell + 1), format!("{:.12e}", j)));
            rows.push((format!("check K8: pure force -1/rho^3 with orbital angular momentum {}: critical radius of the hard core, found", ell), format!("{:.12e}", found)));
        }
        println!("K8  {}  a pure force -1/rho^3 with a centrifugal term:{} largest relative difference {:.2e} (allowed: 1e-6)",
            if k8 < 1e-6 { "verified" } else { "FAILS  " }, text, k8);
        all_ok &= k8 < 1e-6;
        rows.push(("check K8: critical radius of the hard core for a pure force -1/rho^3, largest relative difference from 4/j^2".into(), format!("{:.3e}", k8)));
    }
    // K9: the program for two coupled states with centrifugal terms
    {
        let hyd3 = Coupled { gamma: 0.0, ten: 0.0, sigma: 1.0, core: 1.0e-3, zeugon: 1.0, cen: [2.0, 12.0], tm: [0.0, 0.0, 0.0] };
        let exact = [0.25, 1.0 / 9.0, 1.0 / 16.0, 1.0 / 16.0];
        let mut k9a: f64 = 0.0;
        for (level, ex) in exact.iter().enumerate() {
            let (e, _, _) = eigen_coupled(&hyd3, level, h);
            k9a = k9a.max((e - ex).abs());
        }
        let core = 1.0 / rb_g2;
        let mut k9b: f64 = 0.0;
        for level in 0..2 {
            let (ea, _, _) = eigen_coupled(&Coupled { gamma: -gamma1, ten: 0.0, sigma: sigma_g, core, zeugon: 1.0, cen: [2.0, 12.0], tm: [0.4, -1.2 * root6, 1.6] }, level, h);
            let (eb, _, _) = eigen_single(&Single { gamma: -gamma1, ten: 0.0, sigma: sigma_g, core, zeugon: 1.0, cen: 2.0, tval: 0.0 }, level, h);
            k9b = k9b.max((ea - eb).abs());
        }
        let good = k9a < 2e-9 && k9b < 2e-9;
        println!("K9  {}  two coupled states with centrifugal terms: hydrogen (1/4, 1/9, 1/16, 1/16), largest error {:.2e}; 3P2-3F2 with the tensor force switched off against one state: largest difference {:.2e}",
            if good { "verified" } else { "FAILS  " }, k9a, k9b);
        all_ok &= good;
        rows.push(("check K9: hydrogen by the coupled program with the orbital angular momentum one and three, largest error".into(), format!("{:.3e}", k9a)));
        rows.push(("check K9: 3P2-3F2 with the tensor force off minus the program for one state, largest difference".into(), format!("{:.3e}", k9b)));
    }

    // the table: every kind of state with the same hard cores as above
    println!();
    println!("Lowest state of each kind, E_b/E_Ry, with the same hard cores (radius in units of 1/k_max)");
    println!("{:<6} {:<6} {:>16} {:>16} {:>16} {:>16} {:>16} {:>16} {:>16}", "g_I", "core", names[0], names[1], names[2], names[3], names[4], names[5], names[6]);
    let mut orbital_table: Vec<Vec<f64>> = Vec::new();
    let mut worst_orb: f64 = 0.0;
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        for &rc in cores.iter() {
            let core = rc / rb;
            let mut line = vec![g, rc, core];
            let mut text = format!("{:<6} {:<6}", g, rc);
            for (which, name) in names.iter().enumerate() {
                let (e, a, b) = kind(which, sigma, core, 1.0).eigen(0, h);
                worst_orb = worst_orb.max(a.max(b) / e.max(1.0));
                text.push_str(&format!(" {:>16.9}", e));
                line.push(e);
                rows.push((format!("g_I = {}, hard core {}/k_max: state {}: E_b/E_Ry", g, rc, name), format!("{:.12e}", e)));
                rows.push((format!("g_I = {}, hard core {}/k_max: state {}: E_b", g, rc, name), format!("{:.12e}", e * ery)));
            }
            println!("{}", text);
            orbital_table.push(line);
        }
    }
    println!("K10 {}  accuracy of these eigenvalues (difference of two extrapolations and change by a larger outer radius, relative to the eigenvalue where it exceeds 1): {:.2e}",
        if worst_orb < 2e-8 { "verified" } else { "FAILS  " }, worst_orb);
    all_ok &= worst_orb < 2e-8;
    rows.push(("check K10: accuracy of the eigenvalues of the states with orbital angular momentum".into(), format!("{:.3e}", worst_orb)));

    // the radius of the hard core below which the forces of short range alone bind each kind of state
    println!();
    println!("The radius of the hard core below which the forces of short range alone (zeugon switched off) bind the pair, in units of 1/k_max");
    println!("{:<6} {:>12} {:>12} {:>12} {:>12} {:>12}", "g_I", "3P0", "3S1-3D1", "3P2-3F2", "3D2", "3D3-3G3");
    let mut critical_table: Vec<Vec<f64>> = Vec::new();
    let mut k11: f64 = 0.0;
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let crit_far = |which: usize, far: f64| -> f64 {
            let bound = |core: f64| -> bool { kind(which, sigma, core, 0.0).count(CRIT_EPS, h, far / sigma) > 0 };
            critical_radius(&bound, 1e-3 / sigma, 20.0 / sigma) * rb
        };
        let crit = |which: usize| -> f64 { crit_far(which, CRIT_FAR) };
        let c_sd = critical_core(gamma1, ten, sigma, h, CRIT_FAR) * rb;
        let (c_p0, c_pf, c_d2, c_dg) = (crit(1), crit(3), crit(5), crit(6));
        // K11: the same radii with a ten times smaller outer radius
        k11 = k11.max((critical_core(gamma1, ten, sigma, h, 0.1 * CRIT_FAR) * rb / c_sd - 1.0).abs());
        for (which, c) in [(1usize, c_p0), (3, c_pf), (5, c_d2), (6, c_dg)].iter() {
            k11 = k11.max((crit_far(*which, 0.1 * CRIT_FAR) / c - 1.0).abs());
        }
        println!("{:<6} {:>12.6} {:>12.6} {:>12.6} {:>12.6} {:>12.6}", g, c_p0, c_sd, c_pf, c_d2, c_dg);
        for (name, x) in [("3P0", c_p0), ("3P2-3F2", c_pf), ("3D2", c_d2), ("3D3-3G3", c_dg)].iter() {
            rows.push((format!("g_I = {}: state {}: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)", g, name), format!("{:.12e}", x)));
        }
        // the states without an attraction of short range: no bound state without the zeugon even for a very small core
        let none = [0usize, 2, 4].iter().all(|&w| kind(w, sigma, 1e-3 / sigma, 0.0).count(CRIT_EPS, h, CRIT_FAR / sigma) == 0);
        rows.push((format!("g_I = {}: the states 1P1, 3P1, 1D2 have no bound state without the zeugon for a hard core of 0.001/sigma (1 = yes)", g), format!("{}", if none { 1 } else { 0 })));
        all_ok &= none;
        critical_table.push(vec![g, c_p0, c_sd, c_pf, c_d2, c_dg]);
    }
    println!("K11 {}  a ten times smaller outer radius changes none of these radii by more than 1e-7 of its value: largest relative change {:.2e}",
        if k11 < 1e-7 { "verified" } else { "FAILS  " }, k11);
    all_ok &= k11 < 1e-7;
    rows.push(("check K11: critical radii of the hard core, largest relative change by a ten times smaller outer radius".into(), format!("{:.3e}", k11)));
    // the same radii for the pure force 1/rho^3 of the tensor force at short distance, state 3P0 and state 3D2:
    // 4 beta/j^2 with beta = 4 x (3 ten/sigma^2) and 2 x (3 ten/sigma^2), in units of 1/k_max (the same for every g_I)
    {
        let beta_unit = 3.0 * ten / (sigma_g * sigma_g) * rb_g2; // (3 ten/sigma^2) r_B, the same for every g_I
        let (j3, j5) = (bessel_zero(3), bessel_zero(5));
        put("pure force 1/r^3 of the tensor force at short distance: its strength m_star |V_T| r^3 in units of 1/k_max", beta_unit, &mut rows);
        put("pure force 1/r^3: critical radius of the hard core for the state 3P0, 16 x (that strength)/j^2 with the first zero j of J_3", 16.0 * beta_unit / (j3 * j3), &mut rows);
        put("pure force 1/r^3: critical radius of the hard core for the state 3D2, 8 x (that strength)/j^2 with the first zero j of J_5", 8.0 * beta_unit / (j5 * j5), &mut rows);
    }

    // the radius of the hard core at which the state 3P0 and the state 3S1-3D1 are bound equally (zeugon on)
    println!();
    println!("The radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (zeugon switched on)");
    for &g in couplings.iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let both = |rc: f64| -> (f64, f64) {
            let core = rc / rb;
            let (ep, _, _) = kind(1, sigma, core, 1.0).eigen(0, h);
            let (es, _, _) = eigen_coupled(&sd(gamma1, ten, sigma, core, 1.0), 0, h);
            (ep, es)
        };
        let (mut lo, mut hi) = (0.95_f64, 1.6_f64);
        let (pl, sl) = both(lo);
        let (ph, sh) = both(hi);
        let good = pl > sl && ph < sh;
        all_ok &= good;
        if good {
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                let (pm, sm) = both(mid);
                if pm > sm {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
        }
        let rx = 0.5 * (lo + hi);
        let (px, sx) = both(rx);
        println!("g_I = {:<4} radius = {:.6} / k_max   there E_b/E_Ry = {:.6} (3P0) and {:.6} (3S1-3D1)", g, rx, px, sx);
        rows.push((format!("g_I = {}: radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)", g), format!("{:.12e}", rx)));
        rows.push((format!("g_I = {}: E_b/E_Ry of the state 3S1-3D1 at that radius", g), format!("{:.12e}", sx)));
    }

    // the state 3P0 below its critical radius: where the treatment for slow particles ends
    println!();
    println!("The state 3P0 for hard cores below its critical radius (zeugon switched on)");
    for &g in [1.0_f64, 2.0].iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let ery = ery_g4 * g.powi(4);
        for &rc in [1.4_f64, 1.3, 1.2, 1.1, 1.0].iter() {
            let (e, _, _) = kind(1, sigma, rc / rb, 1.0).eigen(0, h);
            println!("g_I = {:<4} core {:.1}/k_max:  E_b/E_Ry = {:>14.4}   E_b = {:.6} k_max = {:.4} m_star", g, rc, e, e * ery, e * ery / m);
            let tag = format!("g_I = {}, hard core {}/k_max: state 3P0: ", g, rc);
            if rc != 1.0 {
                rows.push((format!("{}E_b/E_Ry", tag), format!("{:.12e}", e)));
                rows.push((format!("{}E_b", tag), format!("{:.12e}", e * ery)));
            }
            rows.push((format!("{}E_b divided by m_star", tag), format!("{:.12e}", e * ery / m)));
        }
    }

    // all nine kinds of state as functions of the radius of the hard core (for a figure)
    let mut orbital_scan: Vec<Vec<f64>> = Vec::new();
    for &g in [1.0_f64, 2.0].iter() {
        let sigma = sigma_g / g;
        let rb = rb_g2 / (g * g);
        let nsc = 96;
        for i in 0..=nsc {
            let rc = 0.5 * (8.0_f64).powf(i as f64 / nsc as f64); // from 0.5 to 4 cutoff lengths
            let core = rc / rb;
            let (e_s0, _, _) = eigen(&Problem { gamma, sigma, core }, 0, h);
            let (e_sd, _, _) = eigen_coupled(&sd(gamma1, ten, sigma, core, 1.0), 0, h);
            let mut line = vec![g, rc, e_s0, e_sd];
            for which in 0..names.len() {
                let (e, _, _) = kind(which, sigma, core, 1.0).eigen(0, h);
                line.push(e);
            }
            orbital_scan.push(line);
        }
    }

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
            let (e_t0, _, _) = eigen_coupled(&sd(gamma1, ten, sigma, core, 1.0), 0, h);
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
    let mut out = fs::File::create("../../../reports/pair/bound_orbital_rust.tsv").expect("bound_orbital_rust.tsv");
    writeln!(out, "g_I\tcore_kmax\tcore_rB\teps_1P1\teps_3P0\teps_3P1\teps_3P2_3F2\teps_1D2\teps_3D2\teps_3D3_3G3").unwrap();
    for r in orbital_table.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_orbital_scan_rust.tsv").expect("bound_orbital_scan_rust.tsv");
    writeln!(out, "g_I\tcore_kmax\teps_1S0\teps_3S1_3D1\teps_1P1\teps_3P0\teps_3P1\teps_3P2_3F2\teps_1D2\teps_3D2\teps_3D3_3G3").unwrap();
    for r in orbital_scan.iter() {
        let s: Vec<String> = r.iter().map(|x| format!("{:.10e}", x)).collect();
        writeln!(out, "{}", s.join("\t")).unwrap();
    }
    let mut out = fs::File::create("../../../reports/pair/bound_critical_rust.tsv").expect("bound_critical_rust.tsv");
    writeln!(out, "g_I\tcrit_3P0\tcrit_3S1_3D1\tcrit_3P2_3F2\tcrit_3D2\tcrit_3D3_3G3").unwrap();
    for r in critical_table.iter() {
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
    println!("written reports/pair/bound_rust.tsv, bound_table_rust.tsv, bound_scan_rust.tsv, bound_wave_rust.tsv, bound_spin_rust.tsv, bound_spin1_central_rust.tsv, bound_core_scan_rust.tsv, bound_orbital_rust.tsv, bound_orbital_scan_rust.tsv, bound_critical_rust.tsv");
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
started (UTC)   2026-12-05T13:50:00Z
run time        18 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    192
output sha256   f59a0dcc01f7e15010c3a54a9fd7033190b809a0c8e54c4449b978bc5d071c4e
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
g_I = 0.5  critical radius of the core = 0.936864 / k_max
g_I = 1    critical radius of the core = 0.917960 / k_max
g_I = 1.5  critical radius of the core = 0.896388 / k_max
g_I = 2    critical radius of the core = 0.874258 / k_max
g_I = 3    critical radius of the core = 0.831475 / k_max
g_I = 4    critical radius of the core = 0.792314 / k_max

Below the critical radius: the lowest state of the pair of spin one (zeugon switched on)
g_I = 1    core 0.9/k_max:  E_b/E_Ry =        59.3100   E_b = 0.002514 k_max = 0.0059 m_star
g_I = 1    core 0.8/k_max:  E_b/E_Ry =      1090.8351   E_b = 0.046233 k_max = 0.1079 m_star
g_I = 1    core 0.7/k_max:  E_b/E_Ry =      5716.1193   E_b = 0.242268 k_max = 0.5656 m_star
g_I = 2    core 0.9/k_max:  E_b/E_Ry =         6.0164   E_b = 0.004080 k_max = 0.0095 m_star
g_I = 2    core 0.8/k_max:  E_b/E_Ry =        63.7214   E_b = 0.043212 k_max = 0.1009 m_star
g_I = 2    core 0.7/k_max:  E_b/E_Ry =       341.7827   E_b = 0.231774 k_max = 0.5411 m_star

K3  verified  largest difference of the two extrapolated values of an eigenvalue, or change by a larger outer radius: 1.67e-11

STATES WITH ORBITAL ANGULAR MOMENTUM (one member (+) and one member (-); the names are explained at the head of the program)
K7  verified  one state with orbital angular momentum: hydrogen eps = 0.249999999876, 0.111111111111, 0.062500000000 (exact 1/4, 1/9, 1/16), largest error 1.24e-10; without orbital angular momentum against the first program: largest difference 4.21e-11
K8  verified  a pure force -1/rho^3 with a centrifugal term: L = 1: first zero of J_3 = 6.380161895924, 4/j^2 = 0.0982644875, found 0.0982644874; L = 2: first zero of J_5 = 8.771483815960, 4/j^2 = 0.0519892867, found 0.0519892867; largest relative difference 1.35e-10 (allowed: 1e-6)
K9  verified  two coupled states with centrifugal terms: hydrogen (1/4, 1/9, 1/16, 1/16), largest error 1.21e-10; 3P2-3F2 with the tensor force switched off against one state: largest difference 4.59e-12

Lowest state of each kind, E_b/E_Ry, with the same hard cores (radius in units of 1/k_max)
g_I    core                1P1              3P0              3P1          3P2-3F2              1D2              3D2          3D3-3G3
0.5    1           0.250001677 240679.876019285      0.249999161      0.250000854      0.111111111      0.111111111      0.111111111
0.5    1.5         0.250001677      0.250004256      0.249999161      0.250000850      0.111111111      0.111111111      0.111111111
0.5    2           0.250001676      0.250003712      0.249999161      0.250000848      0.111111111      0.111111111      0.111111111
0.5    3           0.250001673      0.250003618      0.249999160      0.250000842      0.111111111      0.111111111      0.111111111
1      1           0.250024175  15152.230187150      0.249988010      0.250012942      0.111111108      0.111111112      0.111111109
1      1.5         0.250024144      0.250093823      0.249988008      0.250012704      0.111111108      0.111111112      0.111111109
1      2           0.250024085      0.250061243      0.249987999      0.250012555      0.111111108      0.111111112      0.111111109
1      3           0.250023849      0.250056057      0.249987937      0.250012201      0.111111108      0.111111112      0.111111109
1.5    1           0.250111008   3024.187626415      0.249945663      0.250063123      0.111111075      0.111111121      0.111111093
1.5    1.5         0.250110609      0.250686521      0.249945633      0.250060398      0.111111075      0.111111121      0.111111093
1.5    2           0.250109862      0.250320610      0.249945523      0.250058724      0.111111075      0.111111121      0.111111093
1.5    3           0.250106967      0.250269602      0.249944769      0.250054810      0.111111075      0.111111121      0.111111093
2      1           0.250320475    968.861114974      0.249846102      0.250194984      0.111110932      0.111111162      0.111111023
2      1.5         0.250317960      0.253237729      0.249845919      0.250179734      0.111110932      0.111111162      0.111111023
2      2           0.250313379      0.251040262      0.249845262      0.250170567      0.111110932      0.111111162      0.111111023
2      3           0.250296320      0.250791393      0.249840845      0.250149505      0.111110932      0.111111162      0.111111023
3      1           0.251381811    196.963450211      0.249373309      0.250974667      0.111109497      0.111111601      0.111110311
3      1.5         0.251346764      0.303245825      0.249371014      0.250804676      0.111109497      0.111111600      0.111110311
3      2           0.251287574      0.255357971      0.249363020      0.250708429      0.111109496      0.111111598      0.111110310
3      3           0.251088829      0.253200353      0.249311969      0.250498059      0.111109491      0.111111587      0.111110305
4      1           0.253810166     64.346497978      0.248404542      0.253127491      0.111103872      0.111113448      0.111107511
4      1.5         0.253578174      0.550792986      0.248391110      0.252206226      0.111103870      0.111113434      0.111107508
4      2           0.253224853      0.266005030      0.248346093      0.251728076      0.111103862      0.111113404      0.111107497
4      3           0.252188519      0.257114099      0.248078118      0.250754316      0.111103788      0.111113240      0.111107410
K10 verified  accuracy of these eigenvalues (difference of two extrapolations and change by a larger outer radius, relative to the eigenvalue where it exceeds 1): 2.04e-10

The radius of the hard core below which the forces of short range alone (zeugon switched off) bind the pair, in units of 1/k_max
g_I             3P0      3S1-3D1      3P2-3F2          3D2      3D3-3G3
0.5        1.413256     0.936864     0.741534     0.373996     0.249528
1          1.408204     0.917960     0.741685     0.373579     0.249423
1.5        1.398490     0.896388     0.741675     0.372914     0.249251
2          1.384680     0.874258     0.741371     0.372026     0.249016
3          1.348428     0.831475     0.739577     0.369672     0.248373
4          1.305992     0.792314     0.736018     0.366695     0.247521
K11 verified  a ten times smaller outer radius changes none of these radii by more than 1e-7 of its value: largest relative change 3.62e-8
pure force 1/r^3 of the tensor force at short distance: its strength m_star |V_T| r^3 in units of 1/k_max       3.5982403190
pure force 1/r^3: critical radius of the hard core for the state 3P0, 16 x (that strength)/j^2 with the first zero j of J_3       1.4143169629
pure force 1/r^3: critical radius of the hard core for the state 3D2, 8 x (that strength)/j^2 with the first zero j of J_5       0.3741398948

The radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (zeugon switched on)
g_I = 0.5  radius = 1.417084 / k_max   there E_b/E_Ry = 1.002632 (3P0) and 1.002632 (3S1-3D1)
g_I = 1    radius = 1.423254 / k_max   there E_b/E_Ry = 1.000547 (3P0) and 1.000547 (3S1-3D1)
g_I = 1.5  radius = 1.431213 / k_max   there E_b/E_Ry = 0.985991 (3P0) and 0.985991 (3S1-3D1)
g_I = 2    radius = 1.440089 / k_max   there E_b/E_Ry = 0.958831 (3P0) and 0.958831 (3S1-3D1)
g_I = 3    radius = 1.457984 / k_max   there E_b/E_Ry = 0.881015 (3P0) and 0.881015 (3S1-3D1)
g_I = 4    radius = 1.472729 / k_max   there E_b/E_Ry = 0.794184 (3P0) and 0.794184 (3S1-3D1)

The state 3P0 for hard cores below its critical radius (zeugon switched on)
g_I = 1    core 1.4/k_max:  E_b/E_Ry =       107.2228   E_b = 0.004544 k_max = 0.0106 m_star
g_I = 1    core 1.3/k_max:  E_b/E_Ry =      1065.2271   E_b = 0.045148 k_max = 0.1054 m_star
g_I = 1    core 1.2/k_max:  E_b/E_Ry =      3153.3181   E_b = 0.133648 k_max = 0.3120 m_star
g_I = 1    core 1.1/k_max:  E_b/E_Ry =      7264.2534   E_b = 0.307883 k_max = 0.7188 m_star
g_I = 1    core 1.0/k_max:  E_b/E_Ry =     15152.2302   E_b = 0.642201 k_max = 1.4993 m_star
g_I = 2    core 1.4/k_max:  E_b/E_Ry =        12.5597   E_b = 0.008517 k_max = 0.0199 m_star
g_I = 2    core 1.3/k_max:  E_b/E_Ry =        75.6887   E_b = 0.051327 k_max = 0.1198 m_star
g_I = 2    core 1.2/k_max:  E_b/E_Ry =       209.6937   E_b = 0.142200 k_max = 0.3320 m_star
g_I = 2    core 1.1/k_max:  E_b/E_Ry =       470.7816   E_b = 0.319252 k_max = 0.7453 m_star
g_I = 2    core 1.0/k_max:  E_b/E_Ry =       968.8611   E_b = 0.657016 k_max = 1.5338 m_star

The density of the benchmark in the units of the pair
benchmark: Fermi momentum k_F                                                                      0.4201432070
benchmark: density of the unpaired gas, 2 k_F^3/(3 pi^2)                                           0.0050095767
g_I = 0.5  (density of the benchmark) x r_B^3 = 4.1448e6     k_F r_B = 394.424
g_I = 1    (density of the benchmark) x r_B^3 = 6.4762e4     k_F r_B = 98.606
g_I = 1.5  (density of the benchmark) x r_B^3 = 5.6855e3     k_F r_B = 43.825
g_I = 2    (density of the benchmark) x r_B^3 = 1.0119e3     k_F r_B = 24.651
g_I = 3    (density of the benchmark) x r_B^3 = 8.8836e1     k_F r_B = 10.956
g_I = 4    (density of the benchmark) x r_B^3 = 1.5811e1     k_F r_B = 6.163

written reports/pair/bound_rust.tsv, bound_table_rust.tsv, bound_scan_rust.tsv, bound_wave_rust.tsv, bound_spin_rust.tsv, bound_spin1_central_rust.tsv, bound_core_scan_rust.tsv, bound_orbital_rust.tsv, bound_orbital_scan_rust.tsv, bound_critical_rust.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

### 6.7 The bound pairs: the Python program `pair_bound.py`

<!-- GQ:FILE code/python/pair_bound.py -->
File `code/python/pair_bound.py`:

```
lines    736
bytes    39741
sha256   3a5efb3a524856852750159a67cb19263b2c67a6982aa8eef5e473d048b79ec7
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

STATES WITH ORBITAL ANGULAR MOMENTUM (method B; checks W11 and W12 of check_pair_spin1.wls).  The force of the heavy
bosons exchanges the two particles, so that it has the opposite sign in a state with odd orbital angular momentum;
the contact terms do not act there.  With L for the orbital angular momentum the radial equation has the centrifugal
term L(L+1)/rho^2, the central force v_C = -(2/rho)(1 -/+ gamma exp(-sigma rho)) (upper sign: L even, lower sign:
L odd; gamma of spin zero or of spin one), and for spin one the tensor force +/- v_T Ten, where the tensor operator
Ten has the value -4 in the state 3P0, +2 in 3P1 and in 3D2, and between the two parts (orbital angular momentum
J-1 and J+1) of a coupled state with the total angular momentum J the matrix
    {{-2(J-1)/(2J+1), 6 sqrt(J(J+1))/(2J+1)}, {6 sqrt(J(J+1))/(2J+1), -2(J+2)/(2J+1)}} .
NAMES OF THE STATES, in the usual way of spectroscopy: first the number 2 x (spin) + 1, then a letter for the orbital
angular momentum (S, P, D, F, G for 0, 1, 2, 3, 4), then the total angular momentum J; two names joined by a dash
are two radial functions coupled by the tensor force: 1S0 (the pair of the project), 3S1-3D1, 1P1, 3P0, 3P1,
3P2-3F2, 1D2, 3D2, 3D3-3G3.  In method B the general problem is
    P = rho^2 {{v_C + t0 v_T + c0/rho^2, t1 v_T}, {t1 v_T, v_C + t2 v_T + c1/rho^2}} + 1/4
with the centrifugal terms (c0, c1) and the matrix (t0, t1, t2) of the tensor operator (with its sign); for one
radial function only the first row and column are kept.
THE RADIUS OF THE HARD CORE BELOW WHICH THE FORCES OF SHORT RANGE ALONE BIND A STATE (zeugon switched off): the
matrix A of method B, built out to a very large radius, has a negative eigenvalue if and only if a trial function
with negative energy exists; the radius of the core at which this begins is found by bisection.  (A trial function
with negative energy proves a bound state, so the radius found here cannot exceed the true one.)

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
  V7  method B with a centrifugal term on the hydrogen problem: eps = 1/4, 1/9, 1/16 for the orbital angular
      momentum one, two, three (to 1e-8)
  V8  the seven kinds of state with orbital angular momentum, with the same four hard cores: every value agrees
      with the Rust program to 2e-7 of the larger of the value and 1, and none exceeds it by more than 2e-9
      of that
  V9  the state 3P0 for hard cores below its critical radius: agreement with the Rust program to 2e-7 of the
      value; and the radius at which the states 3P0 and 3S1-3D1 are bound equally lies within one part in a
      million of the radius of the Rust program (at 0.999999 times that radius 3P0 is bound more strongly than
      3S1-3D1, at 1.000001 times less strongly; the binding energy of 3P0 changes so fast with the radius there
      that the two energies themselves need not agree closely at one given radius)
  V10 the radius of the hard core below which the forces of short range alone bind a state, for the five
      kinds of state with an attraction of short range and g_I = 1 and 2: agreement with the Rust program to
      1e-6 of the value

The scale beta of the basis A is 5 for the ground states and 2.5 for the next state: a basis function then
falls off faster than the wave function, which costs more functions at large distances but resolves the
small region near the origin in which the heavy bosons and the hard core act.  (With beta = 1.5 and 48
functions the binding energy for g_I = 0.5 was still 1.5e-7 too low; this was seen in the comparison
with the Rust program and is the reason for the larger scale.)  For the coupled problem the basis A needs
far more functions than can be handled here, because the tensor force acts at distances a thousand times
smaller than the size of the pair (with 64 functions the binding energy was still 0.005 too low for
g_I = 0.5); this is the reason for method B, whose grid is uniform in the logarithm of the radius.

USE:    python3 code/python/pair_bound.py      (standard library only; about two minutes)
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


SD_CEN = (0.0, 6.0)             # the coupled state 3S1-3D1: centrifugal terms of its two parts
SD_TM = (0.0, ROOT8, -2.0)      # and the matrix of the tensor operator between them


def banded_matrices(gamma: float, ten: float, sigma: float, core: float, rho_max: float, dx: float,
                    cen: tuple[float, float] = SD_CEN, tm: tuple[float, float, float] = SD_TM,
                    zeugon: float = 1.0, n_fn: int = 2):
    """The band matrices A and B of method B; a[i][k] is the element (i, i+k).
    cen: the centrifugal terms L(L+1) of the radial functions; tm = (t0, t1, t2): the matrix {{t0, t1}, {t1, t2}}
    that multiplies v_T; zeugon: 1 with the attraction of the zeugon, 0 without; n_fn: number of radial functions."""
    n_el = int(round(math.log(rho_max / core) / dx))
    dx = math.log(rho_max / core) / n_el
    fns = tuple(range(n_fn))
    # unknown number of (grid point, function, kind); kind 0: value, 1: slope; the values at the two ends are zero
    index: dict[tuple[int, int, int], int] = {}
    for node in range(n_el + 1):
        for fn in fns:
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
            v_c = -(2.0 / rho) * (zeugon - gamma * e)
            sr = sigma * rho
            v_t = -ten * (1.0 / rho) * (1.0 + 3.0 / sr + 3.0 / (sr * sr)) * e
            r2 = rho * rho
            pot = ((r2 * (v_c + tm[0] * v_t) + (cen[0] + 0.25), r2 * tm[1] * v_t),
                   (r2 * tm[1] * v_t, r2 * (v_c + tm[2] * v_t) + (cen[1] + 0.25)))
            # the four cubic functions of one interval and their derivatives: value and slope at the left end, at the right end
            hv = (1 - 3 * xi ** 2 + 2 * xi ** 3, dx * (xi - 2 * xi ** 2 + xi ** 3), 3 * xi ** 2 - 2 * xi ** 3, dx * (-xi ** 2 + xi ** 3))
            hd = ((-6 * xi + 6 * xi ** 2) / dx, 1 - 4 * xi + 3 * xi ** 2, (6 * xi - 6 * xi ** 2) / dx, -2 * xi + 3 * xi ** 2)
            local = [(index.get((el + s // 2, fn, s % 2), -1), s, fn) for fn in fns for s in range(4)]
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
    steps = 46
    # a strongly bound state can lie below -8: widen the interval until at most `level` eigenvalues lie below lo
    while count_below_banded(a, b, lo) > level:
        lo *= 4.0
        steps += 2
        if lo < -1e12:
            raise ArithmeticError("no lower limit of the eigenvalue found")
    for _ in range(steps):
        mid = 0.5 * (lo + hi)
        if count_below_banded(a, b, mid) > level:
            hi = mid
        else:
            lo = mid
    return 0.5 * (lo + hi)


def binding_b(gamma: float, ten: float, sigma: float, core: float, level: int, dx: float) -> float:
    """Binding energy number `level` of the coupled state 3S1-3D1 by method B (with ten = 0: of one state
    without orbital angular momentum)."""
    rho_max = 45.0 if level == 0 else 90.0
    a, b = banded_matrices(gamma, ten, sigma, core, rho_max, dx)
    return -eigenvalue_banded(a, b, level)


# the seven kinds of state with orbital angular momentum: name -> (number of radial functions, centrifugal terms,
# matrix of the tensor operator with its sign, which gamma (0: spin zero, 1: spin one), sign of gamma, outer radius)
ROOT6 = math.sqrt(6.0)
ROOT12 = math.sqrt(12.0)
KINDS = {
    "1P1": (1, (2.0, 0.0), (0.0, 0.0, 0.0), 0, -1.0, 90.0),
    "3P0": (1, (2.0, 0.0), (4.0, 0.0, 0.0), 1, -1.0, 90.0),
    "3P1": (1, (2.0, 0.0), (-2.0, 0.0, 0.0), 1, -1.0, 90.0),
    "3P2-3F2": (2, (2.0, 12.0), (0.4, -1.2 * ROOT6, 1.6), 1, -1.0, 90.0),
    "1D2": (1, (6.0, 0.0), (0.0, 0.0, 0.0), 0, 1.0, 160.0),
    "3D2": (1, (6.0, 0.0), (2.0, 0.0, 0.0), 1, 1.0, 160.0),
    "3D3-3G3": (2, (6.0, 20.0), (-4.0 / 7.0, 6.0 * ROOT12 / 7.0, -10.0 / 7.0), 1, 1.0, 160.0),
}


def binding_kind(name: str, gammas: tuple[float, float], ten: float, sigma: float, core: float, dx: float) -> float:
    """Binding energy of the lowest state of the kind `name` (gammas: gamma of spin zero and of spin one)."""
    n_fn, cen, tm, which, sign, rho_max = KINDS[name]
    a, b = banded_matrices(sign * gammas[which], ten, sigma, core, rho_max, dx, cen=cen, tm=tm, n_fn=n_fn)
    return -eigenvalue_banded(a, b, 0)


def critical_core(name: str, gammas: tuple[float, float], ten: float, sigma: float, dx: float, far: float,
                  lo: float, hi: float) -> float:
    """The radius of the hard core (units of r_B) below which the forces of short range alone bind a state of the
    kind `name` (or 3S1-3D1): bisection between lo (bound) and hi (not bound) on the question whether the matrix A,
    built out to the radius far/sigma without the zeugon, has a negative eigenvalue."""
    if name == "3S1-3D1":
        n_fn, cen, tm, gam = 2, SD_CEN, SD_TM, gammas[1]
    else:
        n_fn, cen, tm, which, sign, _ = KINDS[name]
        gam = sign * gammas[which]

    def bound(core: float) -> bool:
        a, b = banded_matrices(gam, ten, sigma, core, far / sigma, dx, cen=cen, tm=tm, zeugon=0.0, n_fn=n_fn)
        return count_below_banded(a, b, 0.0) > 0

    if not bound(lo) or bound(hi):
        return float("nan")
    while hi / lo - 1.0 > 2e-8:
        mid = math.sqrt(lo * hi)
        if bound(mid):
            lo = mid
        else:
            hi = mid
    return math.sqrt(lo * hi)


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

    # ---- V7: method B with a centrifugal term, hydrogen ----
    print()
    v7 = 0.0
    vals7 = []
    for cen_l, exact, far in ((2.0, 0.25, 90.0), (6.0, 1.0 / 9.0, 160.0), (12.0, 1.0 / 16.0, 250.0)):
        a, b = banded_matrices(0.0, 0.0, 1.0, 1.0e-3, far, fine, cen=(cen_l, 0.0), tm=(0.0, 0.0, 0.0), n_fn=1)
        e_h = -eigenvalue_banded(a, b, 0)
        vals7.append(e_h)
        v7 = max(v7, abs(e_h - exact))
    print(f"V7  {'verified' if v7 < 1e-8 else 'FAILS'}  method B with a centrifugal term, hydrogen: eps = {vals7[0]:.12f}, {vals7[1]:.12f}, {vals7[2]:.12f} (exact 1/4, 1/9, 1/16); largest error {v7:.2e}")
    all_ok = all_ok and v7 < 1e-8
    rows.append(("check V7: method B with a centrifugal term, hydrogen, largest error", f"{v7:.3e}"))

    # ---- V8: the seven kinds of state with orbital angular momentum, same hard cores ----
    print()
    print("States with orbital angular momentum, lowest state of each kind, with the same hard cores (method B); E_b/E_Ry")
    print(f"{'g_I':<5} {'core':<5} " + " ".join(f"{k:>16}" for k in KINDS))
    gammas = (gamma, gamma1)
    w8_diff, w8_above = 0.0, 0.0
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        for rc in (1.0, 1.5, 2.0, 3.0):
            core = rc / rb
            line = f"{g:<5g} {rc:<5g}"
            for kname in KINDS:
                val = binding_kind(kname, gammas, ten, sigma, core, fine)
                line += f" {val:16.9f}"
                key = f"g_I = {g:g}, hard core {rc:g}/k_max: state {kname}: E_b/E_Ry"
                rows.append((key, f"{val:.12e}"))
                if key in rust:
                    scale = max(1.0, rust[key])
                    w8_diff = max(w8_diff, abs(val - rust[key]) / scale)
                    w8_above = max(w8_above, (val - rust[key]) / scale)
                else:
                    all_ok = False
            print(line)
    v8 = w8_diff < 2e-7 and w8_above < 2e-9
    print(f"V8  {'verified' if v8 else 'FAILS'}  states with orbital angular momentum: largest difference from the Rust program {w8_diff:.2e}; largest excess over it {max(w8_above, 0.0):.2e} (both relative to the larger of the value and 1)")
    all_ok = all_ok and v8
    rows.append(("check V8: states with orbital angular momentum, largest relative difference of a binding energy from the Rust program", f"{w8_diff:.3e}"))

    # ---- V9: the state 3P0 below its critical radius; the radius at which 3P0 and 3S1-3D1 are bound equally ----
    print()
    w9_diff = 0.0
    for g in (1.0, 2.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        for rc in (1.4, 1.3, 1.2, 1.1):
            val = binding_kind("3P0", gammas, ten, sigma, rc / rb, fine)
            key = f"g_I = {g:g}, hard core {rc:g}/k_max: state 3P0: E_b/E_Ry"
            print(f"g_I = {g:<4g} core {rc:g}/k_max: state 3P0: E_b/E_Ry = {val:.6f}")
            rows.append((key, f"{val:.12e}"))
            if key in rust:
                w9_diff = max(w9_diff, abs(val / rust[key] - 1.0))
            else:
                all_ok = False
    w9_cross = True
    for g in (0.5, 1.0, 1.5, 2.0, 3.0, 4.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        key = f"g_I = {g:g}: radius of the hard core at which the states 3P0 and 3S1-3D1 are bound equally (units of 1/k_max)"
        if key in rust:
            diffs = []
            for factor in (0.999999, 1.000001):
                core = factor * rust[key] / rb
                e_p = binding_kind("3P0", gammas, ten, sigma, core, fine)
                e_s = binding_b(gamma1, ten, sigma, core, 0, fine)
                diffs.append(e_p - e_s)
                rows.append((f"g_I = {g:g}: at {factor:.6f} times the radius of the Rust program at which 3P0 and 3S1-3D1 are bound equally: E_b/E_Ry of 3P0 minus that of 3S1-3D1", f"{e_p - e_s:.6e}"))
            print(f"g_I = {g:<4g} radius of equal binding of the Rust program {rust[key]:.6f}/k_max: E_b/E_Ry of 3P0 minus that of 3S1-3D1 is {diffs[0]:+.3e} at 0.999999 times that radius and {diffs[1]:+.3e} at 1.000001 times")
            w9_cross = w9_cross and diffs[0] > 0.0 and diffs[1] < 0.0
        else:
            all_ok = False
    v9 = w9_diff < 2e-7 and w9_cross
    print(f"V9  {'verified' if v9 else 'FAILS'}  3P0 below its critical radius: largest relative difference from the Rust program {w9_diff:.2e}; the radius of equal binding lies within one part in a million of that of the Rust program: {'yes' if w9_cross else 'NO'}")
    all_ok = all_ok and v9
    rows.append(("check V9: state 3P0 below its critical radius, largest relative difference from the Rust program", f"{w9_diff:.3e}"))
    rows.append(("check V9: the radius of equal binding of 3P0 and 3S1-3D1 lies within one part in a million of that of the Rust program (1 = yes)", f"{1 if w9_cross else 0}"))

    # ---- V10: the radius of the hard core below which the forces of short range alone bind a state ----
    print()
    print("The radius of the hard core below which the forces of short range alone bind a state (units of 1/k_max), method B")
    w10 = 0.0
    far = 4.0e7
    for g in (1.0, 2.0):
        sigma = sigma_g / g
        rb = rb_g2 / (g * g)
        for kname in ("3P0", "3S1-3D1", "3P2-3F2", "3D2", "3D3-3G3"):
            if kname == "3S1-3D1":
                key = f"g_I = {g:g}: spin one: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)"
            else:
                key = f"g_I = {g:g}: state {kname}: radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)"
            val = critical_core(kname, gammas, ten, sigma, 0.06, far, 0.1 / rb, 3.0 / rb) * rb
            rows.append((key, f"{val:.12e}"))
            if key in rust:
                w10 = max(w10, abs(val / rust[key] - 1.0))
                print(f"g_I = {g:<4g} {kname:<8} {val:.7f}   Rust program {rust[key]:.7f}")
            else:
                all_ok = False
    v10 = w10 < 1e-6
    print(f"V10 {'verified' if v10 else 'FAILS'}  critical radii of the hard core: largest relative difference from the Rust program {w10:.2e}")
    all_ok = all_ok and v10
    rows.append(("check V10: critical radii of the hard core, largest relative difference from the Rust program", f"{w10:.3e}"))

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
started (UTC)   2026-12-05T13:50:19Z
run time        39 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    165
output sha256   8f70b51c2fb12361c45467670375293e11feed6e992aa1acf519286199035933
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

V7  verified  method B with a centrifugal term, hydrogen: eps = 0.249999999874, 0.111111111110, 0.062499999999 (exact 1/4, 1/9, 1/16); largest error 1.26e-10

States with orbital angular momentum, lowest state of each kind, with the same hard cores (method B); E_b/E_Ry
g_I   core               1P1              3P0              3P1          3P2-3F2              1D2              3D2          3D3-3G3
0.5   1          0.250001677 240679.875906888      0.249999161      0.250000854      0.111111111      0.111111111      0.111111111
0.5   1.5        0.250001677      0.250004256      0.249999161      0.250000850      0.111111111      0.111111111      0.111111111
0.5   2          0.250001676      0.250003712      0.249999161      0.250000848      0.111111111      0.111111111      0.111111111
0.5   3          0.250001673      0.250003618      0.249999160      0.250000842      0.111111111      0.111111111      0.111111111
1     1          0.250024175  15152.230179692      0.249988010      0.250012942      0.111111108      0.111111112      0.111111109
1     1.5        0.250024144      0.250093823      0.249988008      0.250012704      0.111111108      0.111111112      0.111111109
1     2          0.250024085      0.250061243      0.249987999      0.250012555      0.111111108      0.111111112      0.111111109
1     3          0.250023849      0.250056057      0.249987937      0.250012201      0.111111108      0.111111112      0.111111109
1.5   1          0.250111008   3024.187625044      0.249945663      0.250063123      0.111111075      0.111111121      0.111111093
1.5   1.5        0.250110609      0.250686521      0.249945633      0.250060398      0.111111075      0.111111121      0.111111093
1.5   2          0.250109862      0.250320610      0.249945523      0.250058724      0.111111075      0.111111121      0.111111093
1.5   3          0.250106967      0.250269602      0.249944769      0.250054810      0.111111075      0.111111121      0.111111093
2     1          0.250320475    968.861114494      0.249846102      0.250194984      0.111110932      0.111111162      0.111111023
2     1.5        0.250317960      0.253237729      0.249845919      0.250179734      0.111110932      0.111111162      0.111111023
2     2          0.250313379      0.251040262      0.249845262      0.250170567      0.111110932      0.111111162      0.111111023
2     3          0.250296320      0.250791393      0.249840845      0.250149505      0.111110932      0.111111162      0.111111023
3     1          0.251381811    196.963450126      0.249373309      0.250974667      0.111109497      0.111111601      0.111110311
3     1.5        0.251346764      0.303245823      0.249371014      0.250804676      0.111109497      0.111111600      0.111110311
3     2          0.251287574      0.255357971      0.249363020      0.250708429      0.111109496      0.111111598      0.111110310
3     3          0.251088829      0.253200353      0.249311969      0.250498059      0.111109491      0.111111587      0.111110305
4     1          0.253810166     64.346497951      0.248404542      0.253127491      0.111103872      0.111113448      0.111107511
4     1.5        0.253578174      0.550792979      0.248391110      0.252206226      0.111103870      0.111113434      0.111107508
4     2          0.253224853      0.266005030      0.248346093      0.251728076      0.111103862      0.111113404      0.111107497
4     3          0.252188519      0.257114099      0.248078118      0.250754316      0.111103788      0.111113240      0.111107410
V8  verified  states with orbital angular momentum: largest difference from the Rust program 7.08e-09; largest excess over it 6.71e-12 (both relative to the larger of the value and 1)

g_I = 1    core 1.4/k_max: state 3P0: E_b/E_Ry = 107.222771
g_I = 1    core 1.3/k_max: state 3P0: E_b/E_Ry = 1065.227052
g_I = 1    core 1.2/k_max: state 3P0: E_b/E_Ry = 3153.318100
g_I = 1    core 1.1/k_max: state 3P0: E_b/E_Ry = 7264.253428
g_I = 2    core 1.4/k_max: state 3P0: E_b/E_Ry = 12.559698
g_I = 2    core 1.3/k_max: state 3P0: E_b/E_Ry = 75.688696
g_I = 2    core 1.2/k_max: state 3P0: E_b/E_Ry = 209.693678
g_I = 2    core 1.1/k_max: state 3P0: E_b/E_Ry = 470.781600
g_I = 0.5  radius of equal binding of the Rust program 1.417084/k_max: E_b/E_Ry of 3P0 minus that of 3S1-3D1 is +7.285e-02 at 0.999999 times that radius and -7.270e-02 at 1.000001 times
g_I = 1    radius of equal binding of the Rust program 1.423254/k_max: E_b/E_Ry of 3P0 minus that of 3S1-3D1 is +4.203e-03 at 0.999999 times that radius and -4.206e-03 at 1.000001 times
g_I = 1.5  radius of equal binding of the Rust program 1.431213/k_max: E_b/E_Ry of 3P0 minus that of 3S1-3D1 is +7.849e-04 at 0.999999 times that radius and -7.858e-04 at 1.000001 times
g_I = 2    radius of equal binding of the Rust program 1.440089/k_max: E_b/E_Ry of 3P0 minus that of 3S1-3D1 is +2.413e-04 at 0.999999 times that radius and -2.416e-04 at 1.000001 times
g_I = 3    radius of equal binding of the Rust program 1.457984/k_max: E_b/E_Ry of 3P0 minus that of 3S1-3D1 is +4.815e-05 at 0.999999 times that radius and -4.821e-05 at 1.000001 times
g_I = 4    radius of equal binding of the Rust program 1.472729/k_max: E_b/E_Ry of 3P0 minus that of 3S1-3D1 is +1.637e-05 at 0.999999 times that radius and -1.639e-05 at 1.000001 times
V9  verified  3P0 below its critical radius: largest relative difference from the Rust program 4.39e-08; the radius of equal binding lies within one part in a million of that of the Rust program: yes

The radius of the hard core below which the forces of short range alone bind a state (units of 1/k_max), method B
g_I = 1    3P0      1.4082042   Rust program 1.4082041
g_I = 1    3S1-3D1  0.9179601   Rust program 0.9179601
g_I = 1    3P2-3F2  0.7416853   Rust program 0.7416853
g_I = 1    3D2      0.3735792   Rust program 0.3735792
g_I = 1    3D3-3G3  0.2494229   Rust program 0.2494229
g_I = 2    3P0      1.3846795   Rust program 1.3846795
g_I = 2    3S1-3D1  0.8742578   Rust program 0.8742578
g_I = 2    3P2-3F2  0.7413709   Rust program 0.7413709
g_I = 2    3D2      0.3720258   Rust program 0.3720258
g_I = 2    3D3-3G3  0.2490163   Rust program 0.2490163
V10 verified  critical radii of the hard core: largest relative difference from the Rust program 4.95e-09

written reports/pair/bound_python.tsv
ALL CHECKS VERIFIED
~~~~
<!-- GQ:END -->

### 6.8 The bound pairs: the Wolfram program `pair_bound.wls`, and the figures

<!-- GQ:FILE code/wolfram/pair_bound.wls -->
File `code/wolfram/pair_bound.wls`:

```
lines    502
bytes    47073
sha256   a35f342ecbde8143c1ff7d76c560e762dd369a6ecbc6156a196dd5b8d7941026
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
     Part 1: exact checks U1 to U10 of the formulas;
     Part 2: the binding energies by a third method (the solver IDA), compared
             with the Rust program pair_bound;
     Part 3: the five figures.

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

     States with orbital angular momentum (checks W11, W12 of check_pair_spin1.wls).  The force of the heavy bosons
       exchanges the two particles, so that it has the opposite sign in a state with odd orbital angular momentum; the
       contact terms do not act there.  With L for the orbital angular momentum:
       u'' = [ L(L+1)/rho^2 + v_C + t v_T + eps ] u ,   v_C = -(2/rho)(1 -/+ gamma exp(-sigma rho))  (upper sign: L even),
       where t is the value of the tensor operator in the state, with the opposite sign for odd L: for spin zero t = 0;
       for spin one  -Ten = +4 in the state 3P0,  -Ten = -2 in 3P1,  +Ten = +2 in 3D2;  and two coupled equations with
       the matrix  -{{-2/5, 6 sqrt6/5}, {6 sqrt6/5, -8/5}}  for 3P2-3F2  and  +{{-4/7, 6 sqrt12/7}, {6 sqrt12/7, -10/7}}
       for 3D3-3G3.  Names of the states as in spectroscopy: 2 x (spin) + 1, a letter for the orbital angular momentum
       (S, P, D, F, G for 0 to 4), the total angular momentum.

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
     U10 a force that attracts like the inverse cube of the distance, with a centrifugal term and nothing else, at
         zero energy:  u'' = [ L(L+1)/r^2 - b/r^3 ] u  is solved by  u = sqrt(r) J_(2L+1)(2 sqrt(b/r))  (J: the Bessel
         function of the first kind), which falls like r^(-L) far outside, as a state of zero binding energy does;
         it vanishes at a hard core of the radius r_c when 2 sqrt(b/r_c) is a zero of J_(2L+1), for the first time at
         r_c = 4 b/j^2 with the first zero j.  The first zeros of J_3 and J_5 are compared with those of the Rust program.
   RUN (after the Rust program, whose tables it reads):
        code/scripts/wolfram_run.sh code/wolfram/pair_bound.wls   (from the top folder of the repository)
   OUTPUT: reports/pair/bound_checks_wolfram.tsv (id, what, verdict), reports/pair/bound_wolfram.tsv (quantity, value),
           figures/fig_pair_potential, fig_pair_density, fig_pair_binding, fig_pair_spin, fig_pair_orbital (each .pdf and .png)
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

(* ---- U10: the force that attracts like the inverse cube of the distance ---- *)
Module[{u, okA, okB, okC, j3, j5, d3, d5},
  u[ell_, r_] := Sqrt[r] BesselJ[2 ell + 1, 2 Sqrt[b/r]];
  okA = AllTrue[{1, 2, 3}, FullSimplify[D[u[#, r], {r, 2}] - (# (# + 1)/r^2 - b/r^3) u[#, r], r > 0 && b > 0] === 0 &];
  (* far outside: u r^L tends to a constant, b^(L+1/2)/(2L+1)! *)
  okB = AllTrue[{1, 2, 3}, Simplify[Limit[u[#, r] r^#, r -> Infinity, Assumptions -> b > 0] - b^(# + 1/2)/(2 # + 1)!, b > 0] === 0 &];
  j3 = N[BesselJZero[3, 1], 30]; j5 = N[BesselJZero[5, 1], 30];
  d3 = Abs[j3 - rustB["check K8: first zero of the Bessel function of the order 3"]];
  d5 = Abs[j5 - rustB["check K8: first zero of the Bessel function of the order 5"]];
  okC = d3 < 10^-10 && d5 < 10^-10;
  Print["U10: first zeros of J_3 and J_5: ", ToString[NumberForm[j3, 16]], ", ", ToString[NumberForm[j5, 16]], "; differences from the Rust program: ", ToString[N[d3], InputForm], ", ", ToString[N[d5], InputForm]];
  record["U10", "a force -b/r^3 with the centrifugal term L(L+1)/r^2 at zero energy: u = sqrt(r) J_(2L+1)(2 sqrt(b/r)) solves u'' = (L(L+1)/r^2 - b/r^3) u for L = 1, 2, 3 and falls like r^(-L) far outside; it vanishes at a hard core of the radius 4 b/j^2, j the first zero of J_(2L+1); the first zeros of J_3 and J_5 agree with those of the Rust program to 10^-10",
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
(* ---- states with orbital angular momentum ---- *)
(* One state: centrifugal term cen = L(L+1), central strength gam and value tv of the tensor operator, both with
   their sign (see the head of the file).  The radius at which the outward and the inward solution are fitted moves
   with the trial value eps (not farther than 3/sqrt(eps) from the hard core), so that it stays in the small region
   in which a strongly bound state lives.  The eigenvalue is the first change of sign of the mismatch on a list of
   trial values that starts far above every binding energy found, so that the state found is the lowest one. *)
vcen[rho_, gam_, sig_, zeu_] := -(2/rho) (zeu - gam Exp[-sig rho]);
mismatchL[eps_?NumericQ, cen_, gam_, tv_, sig_, core_, rm_] := Module[{kap = Sqrt[eps], rhoM, r1, eqs, so, si, uo, vo, ui, vi, u, v, r},
   rhoM = core + Min[rm, 3./kap]; r1 = rhoM + 22./kap;
   eqs = {u'[r] == v[r], v'[r] == (cen/r^2 + vcen[r, gam, sig, 1] + tv vten[r, sig] + eps) u[r]};
   so = idaSolve[Join[eqs, {u[core] == 0., v[core] == 1.}], {u, v}, r, core, rhoM];
   si = idaSolve[Join[eqs, {u[r1] == 1., v[r1] == -(kap - 1./(kap r1))}], {u, v}, r, r1, rhoM];
   {uo, vo} = {u[rhoM], v[rhoM]} /. so; {ui, vi} = {u[rhoM], v[rhoM]} /. si;
   (uo vi - vo ui)/Sqrt[(uo^2 + vo^2) (ui^2 + vi^2)]];
(* two coupled states: centrifugal terms cen = {c0, c1}, matrix tm = {t0, t1, t2} of the tensor operator with its sign *)
mismatch2g[eps_?NumericQ, cen_, gam_, tm_, sig_, core_, rm_] := Module[{eqs, piece, follow, kap = Sqrt[eps], rhoM, r1, outs, ins, u, p, w, q, r},
   rhoM = core + Min[rm, 3./kap]; r1 = rhoM + 22./kap;
   eqs = {u'[r] == p[r], p'[r] == (cen[[1]]/r^2 + vcen[r, gam, sig, 1] + tm[[1]] vten[r, sig] + eps) u[r] + tm[[2]] vten[r, sig] w[r],
          w'[r] == q[r], q'[r] == (cen[[2]]/r^2 + vcen[r, gam, sig, 1] + tm[[3]] vten[r, sig] + eps) w[r] + tm[[2]] vten[r, sig] u[r]};
   piece[c_, ra_, rb_] := {u[rb], p[rb], w[rb], q[rb]} /. idaSolve[Join[eqs, {u[ra] == c[[1]], p[ra] == c[[2]], w[ra] == c[[3]], q[ra] == c[[4]]}], {u, p, w, q}, r, ra, rb];
   follow[cols_, ra_, rb_, n_] := Fold[Function[{cc, j}, Orthogonalize[piece[#, ra (rb/ra)^((j - 1)/n), ra (rb/ra)^(j/n)] & /@ cc]], cols, Range[n]];
   outs = follow[{{0., 1., 0., 0.}, {0., 0., 0., 1.}}, core, rhoM, 14];
   ins = follow[{{1., -(kap - 1./(kap r1)), 0., 0.}, {0., 0., 1., -kap}}, r1, rhoM, 4];
   det4[Transpose[Join[outs, ins]]]];
firstRoot[fun_, grid_] := Module[{vals = fun /@ grid, pos, e},
   pos = Flatten[Position[Sign[Most[vals]] Sign[Rest[vals]], -1]];
   If[pos === {}, Print["STOP: no eigenvalue in the range scanned"]; Exit[1]];
   e /. FindRoot[fun[e], {e, grid[[pos[[1]]]], grid[[pos[[1]] + 1]]}, Method -> "Brent", AccuracyGoal -> 9, PrecisionGoal -> 10]];
(* the same by plain bisection, for a function that jumps from one sign to the other within a very small interval *)
firstRootBisect[fun_, grid_] := Module[{vals = fun /@ grid, pos, a, b, sa, mid},
   pos = Flatten[Position[Sign[Most[vals]] Sign[Rest[vals]], -1]];
   If[pos === {}, Print["STOP: no change of sign in the range scanned"]; Exit[1]];
   a = grid[[pos[[1]]]]; b = grid[[pos[[1]] + 1]]; sa = Sign[vals[[pos[[1]]]]];
   Do[mid = (a + b)/2; If[Sign[fun[mid]] == sa, a = mid, b = mid], {44}];
   (a + b)/2];
gridP = Table[0.62 0.95^j, {j, 0, 22}];            (* from 0.62 down to 0.2 *)
gridD = Table[0.2 0.95^j, {j, 0, 18}];             (* from 0.2 down to 0.08 *)
gridHigh = Table[10.^6 0.6^j, {j, 0, 27}];         (* from 10^6 down to 1 *)
root6 = Sqrt[6.]; root12 = Sqrt[12.];
(* the lowest state of each kind: {name, function of (sig, core)} *)
kinds = {
   {"1P1", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 2, -gamma0, 0, sig, core, 4.]], Join[{100., 10., 1.5}, gridP]]]},
   {"3P0", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 2, -gamma1, 4, sig, core, 4.]], Join[gridHigh, gridP]]]},
   {"3P1", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 2, -gamma1, -2, sig, core, 4.]], Join[{100., 10., 1.5}, gridP]]]},
   {"3P2-3F2", Function[{sig, core}, firstRoot[Function[e, mismatch2g[e, {2, 12}, -gamma1, {0.4, -1.2 root6, 1.6}, sig, core, 4.]], Join[{30., 3.}, gridP]]]},
   {"1D2", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 6, gamma0, 0, sig, core, 9.]], Join[{100., 10., 1.5, 0.5}, gridD]]]},
   {"3D2", Function[{sig, core}, firstRoot[Function[e, mismatchL[e, 6, gamma1, 2, sig, core, 9.]], Join[{100., 10., 1.5, 0.5}, gridD]]]},
   {"3D3-3G3", Function[{sig, core}, firstRoot[Function[e, mismatch2g[e, {6, 20}, gamma1, {-4/7., 6 root12/7, -10/7.}, sig, core, 9.]], Join[{30., 3., 0.5}, gridD]]]}};
Print[];
Print["States with orbital angular momentum, lowest state of each kind, with the same hard cores (the kinds with orbital angular momentum two: for g_I = 1 and 2)"];
worstL1 = 0.; worstL2 = 0.; worstL3 = 0.;
(* which: 1 one radial function, 2 two coupled ones, 3 the state 3P0 below its critical radius *)
compareRel[name_, value_, which_] := Module[{ref = rustB[name], diff},
   diff = Abs[value - ref]/Max[1., Abs[ref]];
   Switch[which, 1, worstL1 = Max[worstL1, diff], 2, worstL2 = Max[worstL2, diff], 3, worstL3 = Max[worstL3, diff]];
   AppendTo[rows, {name, value}]; AppendTo[rows, {name <> ": difference from the Rust program, relative to the larger of the value and 1", diff}];
   Print[StringPadRight[name, 62], StringPadRight[ToString[NumberForm[value, {16, 9}]], 22], " relative difference from the Rust program: ", ToString[diff, InputForm]]];
Do[Module[{g = gg, rc = rr, sig, tag, core},
   sig = sigmaG/g; tag = "g_I = " <> ToString[g] <> ", hard core " <> ToString[rc] <> "/k_max: ";
   core = rustB[tag <> "radius of the core in units of r_B"];
   Do[If[k <= 4 || g == 1 || g == 2,
     compareRel[tag <> "state " <> kinds[[k, 1]] <> ": E_b/E_Ry", kinds[[k, 2]][sig, core], If[k == 4 || k == 7, 2, 1]]], {k, 7}]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}, {rr, {1, 1.5, 2, 3}}];
(* the state 3P0 for hard cores below its critical radius: there its binding energy changes very fast with the
   radius of the core (by a factor of ten between 1.4/k_max and 1.3/k_max), and the three programs agree less closely *)
Do[Module[{g = gg, rc = rr, sig, rb},
   sig = sigmaG/g; rb = rustB["Bohr radius times g_I^2: 32 pi/m_star"]/g^2;
   compareRel["g_I = " <> ToString[g] <> ", hard core " <> ToString[rc] <> "/k_max: state 3P0: E_b/E_Ry", kinds[[2, 2]][sig, rc/rb], 3]],
  {gg, {1, 2}}, {rr, {1.4, 1.3, 1.2, 1.1}}];
Print["largest relative difference from the Rust program: one state ", ToString[worstL1, InputForm], ", two coupled states ", ToString[worstL2, InputForm], ", the state 3P0 below its critical radius ", ToString[worstL3, InputForm]];
AppendTo[rows, {"state 3P0 below its critical radius: largest relative difference of a binding energy from the Rust program", worstL3}];
AppendTo[rows, {"states with orbital angular momentum, one radial function: largest relative difference of a binding energy from the Rust program", worstL1}];
AppendTo[rows, {"states with orbital angular momentum, two coupled radial functions: largest relative difference of a binding energy from the Rust program", worstL2}];
(* The radius of the hard core below which the forces of short range alone (zeugon switched off) bind a state with
   one radial function.  At zero energy, beyond the range of the forces, u = A rho^(L+1) + B rho^(-L); the state of
   zero binding energy has A = 0, that is rho u' + L u = 0.  The solution is followed from the hard core to the radius
   60/sigma; the radius of the core is lowered from 3/k_max until this quantity changes its sign for the first time.
   (Divided by its size, the quantity is +1 or -1 except in a very small interval around the radius sought, because
   the growing part exceeds the decaying one by the factor (radius reached/radius of the core)^(2L+1); hence bisection.) *)
growing[core_?NumericQ, ell_, gam_, tv_, sig_] := Module[{far = 60./sig, so, u, v, r},
   so = idaSolve[{u'[r] == v[r], v'[r] == (ell (ell + 1)/r^2 + vcen[r, gam, sig, 0] + tv vten[r, sig]) u[r], u[core] == 0., v[core] == 1.}, {u, v}, r, core, far];
   ((far v[far] + ell u[far])/Sqrt[u[far]^2 + (far v[far])^2]) /. so];
Print[];
Print["The radius of the hard core below which the forces of short range alone bind a state (units of 1/k_max)"];
worstCrit = 0.;
Do[Module[{g = gg, sig, rb, grid, val, name, ref},
   sig = sigmaG/g; rb = rustB["Bohr radius times g_I^2: 32 pi/m_star"]/g^2;
   grid = Table[3. 0.97^j, {j, 0, 80}]/rb;          (* from 3/k_max down to 0.26/k_max *)
   Do[
    val = rb firstRootBisect[Function[c, growing[c, st[[2]], st[[3]], st[[4]], sig]], grid];
    name = "g_I = " <> ToString[g] <> ": state " <> st[[1]] <> ": radius of the hard core below which the forces of short range alone bind the pair (units of 1/k_max)";
    ref = rustB[name]; worstCrit = Max[worstCrit, Abs[val/ref - 1.]];
    AppendTo[rows, {name, val}];
    Print["g_I = ", g, "   ", st[[1]], "   ", ToString[NumberForm[val, {10, 7}]], "   Rust program ", ToString[NumberForm[ref, {10, 7}]]],
    {st, {{"3P0", 1, -gamma1, 4}, {"3D2", 2, gamma1, 2}}}]],
  {gg, {0.5, 1, 1.5, 2, 3, 4}}];
Print["largest relative difference of such a radius from the Rust program: ", ToString[worstCrit, InputForm]];
AppendTo[rows, {"critical radii of the hard core (states 3P0 and 3D2): largest relative difference from the Rust program", worstCrit}];
allok = worst <= 1. && worstL1 <= 2.*10^-8 && worstL2 <= 10.^-6 && worstL3 <= 2.*10^-7 && worstCrit <= 10.^-6 && AllTrue[results, #[[3]] === "verified" &];
Print["ALL EXACT CHECKS VERIFIED AND AGREES WITH THE RUST PROGRAM (one state: to 2 x 10^-8; two coupled states: to 10^-6; the state 3P0 below its critical radius: to 2 x 10^-7; critical radii: to 10^-6): ", allok];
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
(* figure 5: the lowest state of every kind as a function of the radius of the hard core, on a logarithmic scale *)
os = numeric[Import["reports/pair/bound_orbital_scan_rust.tsv", "TSV"]];       (* g_I, core, 1S0, 3S1-3D1, 1P1, 3P0, 3P1, 3P2-3F2, 1D2, 3D2, 3D3-3G3 *)
purple = RGBColor[0.8, 0.475, 0.655];
orbStyles = {Directive[blue, AbsoluteThickness[2.6]], Directive[verm, AbsoluteThickness[2.6], Dashing[{0.03, 0.02}]],
   Directive[green, AbsoluteThickness[2.6]], Directive[purple, AbsoluteThickness[2.6], Dashing[{0.045, 0.015, 0.008, 0.015}]],
   Directive[GrayLevel[0.35], AbsoluteThickness[1.8]], Directive[GrayLevel[0.35], AbsoluteThickness[1.8], Dotted]};
mOverRy[g_] := rustB["m_star"]/(rustB["Rydberg energy divided by g_I^4: m_star/(1024 pi^2)"] g^4);       (* the mass in units of the Rydberg energy *)
term[a_, b_, c_] := Row[{Superscript["", a], Subscript[b, c]}];
orbPanel[g_, withLegend_] := Module[{d = Select[os, Abs[#[[1]] - g] < 10^-9 &], limit, entries},
   limit = 0.1 mOverRy[g];
   (* the names of the states: number 2 x spin + 1, letter of the orbital angular momentum, total angular momentum *)
   entries = {{term[1, "S", 0], 1}, {Row[{term[3, "S", 1], "\[Dash]", term[3, "D", 1]}], 2}, {term[3, "P", 0], 3},
      {Row[{term[3, "P", 2], "\[Dash]", term[3, "F", 2]}], 4}, {Row[{term[1, "P", 1], " and ", term[3, "P", 1]}], 5},
      {Row[{term[1, "D", 2], ", ", term[3, "D", 2], ", ", term[3, "D", 3], "\[Dash]", term[3, "G", 3]}], 6}};
   Show[
    ListLogPlot[{d[[All, {2, 3}]], d[[All, {2, 4}]], d[[All, {2, 6}]], d[[All, {2, 8}]], d[[All, {2, 5}]], d[[All, {2, 9}]]},
     Joined -> True, PlotStyle -> orbStyles, PlotRange -> {{0.5, 4.05}, {0.05, 2. 10^6}},
     FrameLabel -> {big[Row[{"radius of the core  (units 1/", Subscript[it["k"], "max"], ")"}]], big[Row[{"binding energy  ", eBs, " / ", eRys}]]},
     PlotLabel -> big[Row[{gI, " = ", g}]],
     Frame -> True, FrameStyle -> Directive[Black, AbsoluteThickness[1.1]], LabelStyle -> Directive[Black, 18, FontFamily -> "Helvetica"], ImageSize -> 480,
     ImagePadding -> {{92, 14}, {76, 40}}, AspectRatio -> 0.95],
    Graphics[{GrayLevel[0.4], AbsoluteThickness[1.4], Dashing[{0.012, 0.012}], Line[{{0.5, Log[limit]}, {4.05, Log[limit]}}],
      Text[big[Row[{eBs, " = ", Subscript[it["m"], "\[FivePointedStar]"], " / 10"}]], {3.95, Log[limit]}, {1, 1.4}]}],
    (* the legend is drawn by hand inside the second panel, where the space above the dashed line is free *)
    If[withLegend, Graphics[Table[{orbStyles[[e[[2]]]], Line[{{1.9, Log[10.^(6.1 - 0.55 e[[2]])]}, {2.35, Log[10.^(6.1 - 0.55 e[[2]])]}}],
        Text[big[e[[1]]], {2.45, Log[10.^(6.1 - 0.55 e[[2]])]}, {-1, 0}]}, {e, entries}]], Graphics[{}]]]];
fig5 = GraphicsRow[{orbPanel[1, False], orbPanel[2, True]}, ImageSize -> 980, Spacings -> 10];
Export["figures/fig_pair_orbital.pdf", fig5]; Export["figures/fig_pair_orbital.png", fig5, ImageResolution -> 200];
Print["written figures/fig_pair_potential, fig_pair_density, fig_pair_binding, fig_pair_spin, fig_pair_orbital (.pdf and .png)"];
If[! allok, Exit[1]];
~~~~
<!-- GQ:END -->

<!-- GQ:RUN pair_bound_wolfram -->
Execution record of the program `pair_bound_wolfram`:

```
program         pair_bound_wolfram
language        Wolfram
command         code/scripts/wolfram_run.sh code/wolfram/pair_bound.wls
started (UTC)   2026-12-05T13:50:58Z
run time        57 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    279
output sha256   78339e5c0881d16f2a175279edd02d06344ac682630a04624468a4d47cf17047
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
U10: first zeros of J_3 and J_5: 6.380161895923984, 8.771483815959954; differences from the Rust program: 1.687538997430238*^-14, 4.618527782440651*^-14
U10  verified  a force -b/r^3 with the centrifugal term L(L+1)/r^2 at zero energy: u = sqrt(r) J_(2L+1)(2 sqrt(b/r)) solves u'' = (L(L+1)/r^2 - b/r^3) u for L = 1, 2, 3 and falls like r^(-L) far outside; it vanishes at a hard core of the radius 4 b/j^2, j the first zero of J_(2L+1); the first zeros of J_3 and J_5 agree with those of the Rust program to 10^-10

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

States with orbital angular momentum, lowest state of each kind, with the same hard cores (the kinds with orbital angular momentum two: for g_I = 1 and 2)
g_I = 0.5, hard core 1/k_max: state 1P1: E_b/E_Ry             0.250001677            relative difference from the Rust program: 5.245875955850465*^-11
g_I = 0.5, hard core 1/k_max: state 3P0: E_b/E_Ry             240679.876229307       relative difference from the Rust program: 8.725585111806622*^-10
g_I = 0.5, hard core 1/k_max: state 3P1: E_b/E_Ry             0.249999161            relative difference from the Rust program: 6.110917327717402*^-12
g_I = 0.5, hard core 1/k_max: state 3P2-3F2: E_b/E_Ry         0.250000854            relative difference from the Rust program: 2.1676271888537713*^-11
g_I = 0.5, hard core 1.5/k_max: state 1P1: E_b/E_Ry           0.250001677            relative difference from the Rust program: 8.577699661671545*^-11
g_I = 0.5, hard core 1.5/k_max: state 3P0: E_b/E_Ry           0.250004256            relative difference from the Rust program: 3.1648017539964712*^-12
g_I = 0.5, hard core 1.5/k_max: state 3P1: E_b/E_Ry           0.249999161            relative difference from the Rust program: 5.7619298221567306*^-11
g_I = 0.5, hard core 1.5/k_max: state 3P2-3F2: E_b/E_Ry       0.250000850            relative difference from the Rust program: 8.442468946157078*^-12
g_I = 0.5, hard core 2/k_max: state 1P1: E_b/E_Ry             0.250001676            relative difference from the Rust program: 3.469075027240365*^-11
g_I = 0.5, hard core 2/k_max: state 3P0: E_b/E_Ry             0.250003712            relative difference from the Rust program: 4.946293374885613*^-11
g_I = 0.5, hard core 2/k_max: state 3P1: E_b/E_Ry             0.249999161            relative difference from the Rust program: 1.7731927037800688*^-11
g_I = 0.5, hard core 2/k_max: state 3P2-3F2: E_b/E_Ry         0.250000848            relative difference from the Rust program: 7.916778343997066*^-12
g_I = 0.5, hard core 3/k_max: state 1P1: E_b/E_Ry             0.250001673            relative difference from the Rust program: 3.5630665085051305*^-11
g_I = 0.5, hard core 3/k_max: state 3P0: E_b/E_Ry             0.250003618            relative difference from the Rust program: 2.1827206708735503*^-11
g_I = 0.5, hard core 3/k_max: state 3P1: E_b/E_Ry             0.249999160            relative difference from the Rust program: 1.7220244674653884*^-10
g_I = 0.5, hard core 3/k_max: state 3P2-3F2: E_b/E_Ry         0.250000842            relative difference from the Rust program: 1.694211437808235*^-11
g_I = 1, hard core 1/k_max: state 1P1: E_b/E_Ry               0.250024175            relative difference from the Rust program: 4.914924023324829*^-11
g_I = 1, hard core 1/k_max: state 3P0: E_b/E_Ry               15152.230195998        relative difference from the Rust program: 5.839204615949462*^-10
g_I = 1, hard core 1/k_max: state 3P1: E_b/E_Ry               0.249988010            relative difference from the Rust program: 1.557234896587545*^-11
g_I = 1, hard core 1/k_max: state 3P2-3F2: E_b/E_Ry           0.250012942            relative difference from the Rust program: 2.704053647661908*^-11
g_I = 1, hard core 1/k_max: state 1D2: E_b/E_Ry               0.111111108            relative difference from the Rust program: 5.588242368848029*^-11
g_I = 1, hard core 1/k_max: state 3D2: E_b/E_Ry               0.111111112            relative difference from the Rust program: 5.4560272966241996*^-11
g_I = 1, hard core 1/k_max: state 3D3-3G3: E_b/E_Ry           0.111111109            relative difference from the Rust program: 3.6618597043514*^-11
g_I = 1, hard core 1.5/k_max: state 1P1: E_b/E_Ry             0.250024144            relative difference from the Rust program: 4.640005046852025*^-11
g_I = 1, hard core 1.5/k_max: state 3P0: E_b/E_Ry             0.250093823            relative difference from the Rust program: 5.2550297446885*^-11
g_I = 1, hard core 1.5/k_max: state 3P1: E_b/E_Ry             0.249988008            relative difference from the Rust program: 7.817171909785259*^-11
g_I = 1, hard core 1.5/k_max: state 3P2-3F2: E_b/E_Ry         0.250012704            relative difference from the Rust program: 1.1623757512069233*^-11
g_I = 1, hard core 1.5/k_max: state 1D2: E_b/E_Ry             0.111111108            relative difference from the Rust program: 4.106416595650586*^-11
g_I = 1, hard core 1.5/k_max: state 3D2: E_b/E_Ry             0.111111112            relative difference from the Rust program: 5.2232315694844544*^-11
g_I = 1, hard core 1.5/k_max: state 3D3-3G3: E_b/E_Ry         0.111111109            relative difference from the Rust program: 3.017215643996707*^-11
g_I = 1, hard core 2/k_max: state 1P1: E_b/E_Ry               0.250024085            relative difference from the Rust program: 4.333866598926761*^-11
g_I = 1, hard core 2/k_max: state 3P0: E_b/E_Ry               0.250061243            relative difference from the Rust program: 6.11702355435284*^-11
g_I = 1, hard core 2/k_max: state 3P1: E_b/E_Ry               0.249987999            relative difference from the Rust program: 7.535880253151106*^-11
g_I = 1, hard core 2/k_max: state 3P2-3F2: E_b/E_Ry           0.250012555            relative difference from the Rust program: 9.375611398354522*^-12
g_I = 1, hard core 2/k_max: state 1D2: E_b/E_Ry               0.111111108            relative difference from the Rust program: 5.423533844250983*^-11
g_I = 1, hard core 2/k_max: state 3D2: E_b/E_Ry               0.111111112            relative difference from the Rust program: 5.5678101018585835*^-11
g_I = 1, hard core 2/k_max: state 3D3-3G3: E_b/E_Ry           0.111111109            relative difference from the Rust program: 2.961328404715857*^-11
g_I = 1, hard core 3/k_max: state 1P1: E_b/E_Ry               0.250023849            relative difference from the Rust program: 6.024536425286442*^-11
g_I = 1, hard core 3/k_max: state 3P0: E_b/E_Ry               0.250056057            relative difference from the Rust program: 5.5917492858270634*^-11
g_I = 1, hard core 3/k_max: state 3P1: E_b/E_Ry               0.249987937            relative difference from the Rust program: 6.400913132864616*^-11
g_I = 1, hard core 3/k_max: state 3P2-3F2: E_b/E_Ry           0.250012201            relative difference from the Rust program: 6.693012810643495*^-11
g_I = 1, hard core 3/k_max: state 1D2: E_b/E_Ry               0.111111108            relative difference from the Rust program: 5.4008408856276446*^-11
g_I = 1, hard core 3/k_max: state 3D2: E_b/E_Ry               0.111111112            relative difference from the Rust program: 5.500885857934179*^-11
g_I = 1, hard core 3/k_max: state 3D3-3G3: E_b/E_Ry           0.111111109            relative difference from the Rust program: 3.2125760385248725*^-11
g_I = 1.5, hard core 1/k_max: state 1P1: E_b/E_Ry             0.250111007            relative difference from the Rust program: 3.690420191659882*^-11
g_I = 1.5, hard core 1/k_max: state 3P0: E_b/E_Ry             3024.187628181         relative difference from the Rust program: 5.840455306980333*^-10
g_I = 1.5, hard core 1/k_max: state 3P1: E_b/E_Ry             0.249945663            relative difference from the Rust program: 7.519451727944215*^-11
g_I = 1.5, hard core 1/k_max: state 3P2-3F2: E_b/E_Ry         0.250063123            relative difference from the Rust program: 2.148559108405834*^-12
g_I = 1.5, hard core 1.5/k_max: state 1P1: E_b/E_Ry           0.250110609            relative difference from the Rust program: 6.7582328622251*^-11
g_I = 1.5, hard core 1.5/k_max: state 3P0: E_b/E_Ry           0.250686521            relative difference from the Rust program: 2.3469448606761034*^-11
g_I = 1.5, hard core 1.5/k_max: state 3P1: E_b/E_Ry           0.249945633            relative difference from the Rust program: 7.763148457406999*^-11
g_I = 1.5, hard core 1.5/k_max: state 3P2-3F2: E_b/E_Ry       0.250060398            relative difference from the Rust program: 2.1430412999734472*^-11
g_I = 1.5, hard core 2/k_max: state 1P1: E_b/E_Ry             0.250109862            relative difference from the Rust program: 6.194050827801334*^-11
g_I = 1.5, hard core 2/k_max: state 3P0: E_b/E_Ry             0.250320610            relative difference from the Rust program: 5.4218907141745376*^-11
g_I = 1.5, hard core 2/k_max: state 3P1: E_b/E_Ry             0.249945523            relative difference from the Rust program: 8.668932238720117*^-11
g_I = 1.5, hard core 2/k_max: state 3P2-3F2: E_b/E_Ry         0.250058724            relative difference from the Rust program: 2.9945101953643416*^-11
g_I = 1.5, hard core 3/k_max: state 1P1: E_b/E_Ry             0.250106967            relative difference from the Rust program: 1.441538000079845*^-10
g_I = 1.5, hard core 3/k_max: state 3P0: E_b/E_Ry             0.250269602            relative difference from the Rust program: 6.918932093924468*^-11
g_I = 1.5, hard core 3/k_max: state 3P1: E_b/E_Ry             0.249944769            relative difference from the Rust program: 3.137640147699017*^-11
g_I = 1.5, hard core 3/k_max: state 3P2-3F2: E_b/E_Ry         0.250054810            relative difference from the Rust program: 5.10853581658921*^-11
g_I = 2, hard core 1/k_max: state 1P1: E_b/E_Ry               0.250320475            relative difference from the Rust program: 9.389722332997508*^-11
g_I = 2, hard core 1/k_max: state 3P0: E_b/E_Ry               968.861115403          relative difference from the Rust program: 4.428332266773143*^-10
g_I = 2, hard core 1/k_max: state 3P1: E_b/E_Ry               0.249846102            relative difference from the Rust program: 4.5306758345020626*^-11
g_I = 2, hard core 1/k_max: state 3P2-3F2: E_b/E_Ry           0.250194984            relative difference from the Rust program: 2.2436719149254714*^-11
g_I = 2, hard core 1/k_max: state 1D2: E_b/E_Ry               0.111110932            relative difference from the Rust program: 5.6299673256710037*^-11
g_I = 2, hard core 1/k_max: state 3D2: E_b/E_Ry               0.111111162            relative difference from the Rust program: 4.9495282872236146*^-11
g_I = 2, hard core 1/k_max: state 3D3-3G3: E_b/E_Ry           0.111111023            relative difference from the Rust program: 3.822854532931075*^-11
g_I = 2, hard core 1.5/k_max: state 1P1: E_b/E_Ry             0.250317960            relative difference from the Rust program: 9.467548967023731*^-11
g_I = 2, hard core 1.5/k_max: state 3P0: E_b/E_Ry             0.253237729            relative difference from the Rust program: 2.3079260724756523*^-11
g_I = 2, hard core 1.5/k_max: state 3P1: E_b/E_Ry             0.249845918            relative difference from the Rust program: 1.8448603755771842*^-11
g_I = 2, hard core 1.5/k_max: state 3P2-3F2: E_b/E_Ry         0.250179734            relative difference from the Rust program: 2.1069923583638683*^-11
g_I = 2, hard core 1.5/k_max: state 1D2: E_b/E_Ry             0.111110932            relative difference from the Rust program: 5.69110591985833*^-11
g_I = 2, hard core 1.5/k_max: state 3D2: E_b/E_Ry             0.111111162            relative difference from the Rust program: 4.8954215681185076*^-11
g_I = 2, hard core 1.5/k_max: state 3D3-3G3: E_b/E_Ry         0.111111023            relative difference from the Rust program: 4.162789557504709*^-11
g_I = 2, hard core 2/k_max: state 1P1: E_b/E_Ry               0.250313380            relative difference from the Rust program: 3.56905061060786*^-11
g_I = 2, hard core 2/k_max: state 3P0: E_b/E_Ry               0.251040262            relative difference from the Rust program: 4.1649961257661516*^-11
g_I = 2, hard core 2/k_max: state 3P1: E_b/E_Ry               0.249845262            relative difference from the Rust program: 1.4245854496053312*^-11
g_I = 2, hard core 2/k_max: state 3P2-3F2: E_b/E_Ry           0.250170567            relative difference from the Rust program: 5.358719024073366*^-11
g_I = 2, hard core 2/k_max: state 1D2: E_b/E_Ry               0.111110932            relative difference from the Rust program: 5.304938432981743*^-11
g_I = 2, hard core 2/k_max: state 3D2: E_b/E_Ry               0.111111162            relative difference from the Rust program: 5.055846019619281*^-11
g_I = 2, hard core 2/k_max: state 3D3-3G3: E_b/E_Ry           0.111111023            relative difference from the Rust program: 4.67766381184731*^-11
g_I = 2, hard core 3/k_max: state 1P1: E_b/E_Ry               0.250296320            relative difference from the Rust program: 9.303419146178271*^-11
g_I = 2, hard core 3/k_max: state 3P0: E_b/E_Ry               0.250791393            relative difference from the Rust program: 1.1351131146142279*^-10
g_I = 2, hard core 3/k_max: state 3P1: E_b/E_Ry               0.249840845            relative difference from the Rust program: 7.13270276175848*^-11
g_I = 2, hard core 3/k_max: state 3P2-3F2: E_b/E_Ry           0.250149505            relative difference from the Rust program: 1.0048850640487217*^-10
g_I = 2, hard core 3/k_max: state 1D2: E_b/E_Ry               0.111110932            relative difference from the Rust program: 4.935989117438311*^-11
g_I = 2, hard core 3/k_max: state 3D2: E_b/E_Ry               0.111111162            relative difference from the Rust program: 4.773928474754996*^-11
g_I = 2, hard core 3/k_max: state 3D3-3G3: E_b/E_Ry           0.111111023            relative difference from the Rust program: 4.488426297299952*^-11
g_I = 3, hard core 1/k_max: state 1P1: E_b/E_Ry               0.251381811            relative difference from the Rust program: 1.4027001782324078*^-11
g_I = 3, hard core 1/k_max: state 3P0: E_b/E_Ry               196.963450408          relative difference from the Rust program: 1.0011751281940055*^-9
g_I = 3, hard core 1/k_max: state 3P1: E_b/E_Ry               0.249373309            relative difference from the Rust program: 3.828132255634387*^-12
g_I = 3, hard core 1/k_max: state 3P2-3F2: E_b/E_Ry           0.250974667            relative difference from the Rust program: 4.4345471739148934*^-11
g_I = 3, hard core 1.5/k_max: state 1P1: E_b/E_Ry             0.251346764            relative difference from the Rust program: 8.226086478657635*^-11
g_I = 3, hard core 1.5/k_max: state 3P0: E_b/E_Ry             0.303245827            relative difference from the Rust program: 2.1562735486035933*^-9
g_I = 3, hard core 1.5/k_max: state 3P1: E_b/E_Ry             0.249371014            relative difference from the Rust program: 5.841327421762799*^-12
g_I = 3, hard core 1.5/k_max: state 3P2-3F2: E_b/E_Ry         0.250804676            relative difference from the Rust program: 5.748407305716796*^-11
g_I = 3, hard core 2/k_max: state 1P1: E_b/E_Ry               0.251287574            relative difference from the Rust program: 1.0113437864944785*^-10
g_I = 3, hard core 2/k_max: state 3P0: E_b/E_Ry               0.255357971            relative difference from the Rust program: 5.93774474033637*^-11
g_I = 3, hard core 2/k_max: state 3P1: E_b/E_Ry               0.249363020            relative difference from the Rust program: 1.3356621364479793*^-11
g_I = 3, hard core 2/k_max: state 3P2-3F2: E_b/E_Ry           0.250708429            relative difference from the Rust program: 3.864741859871401*^-11
g_I = 3, hard core 3/k_max: state 1P1: E_b/E_Ry               0.251088829            relative difference from the Rust program: 6.773770433454729*^-11
g_I = 3, hard core 3/k_max: state 3P0: E_b/E_Ry               0.253200353            relative difference from the Rust program: 4.4137249410880486*^-11
g_I = 3, hard core 3/k_max: state 3P1: E_b/E_Ry               0.249311969            relative difference from the Rust program: 5.706746186717737*^-11
g_I = 3, hard core 3/k_max: state 3P2-3F2: E_b/E_Ry           0.250498059            relative difference from the Rust program: 1.2059520049234607*^-11
g_I = 4, hard core 1/k_max: state 1P1: E_b/E_Ry               0.253810166            relative difference from the Rust program: 6.408301667093497*^-11
g_I = 4, hard core 1/k_max: state 3P0: E_b/E_Ry               64.346498024           relative difference from the Rust program: 7.226143601704305*^-10
g_I = 4, hard core 1/k_max: state 3P1: E_b/E_Ry               0.248404542            relative difference from the Rust program: 2.0398405187194157*^-11
g_I = 4, hard core 1/k_max: state 3P2-3F2: E_b/E_Ry           0.253127491            relative difference from the Rust program: 1.916627967446516*^-11
g_I = 4, hard core 1.5/k_max: state 1P1: E_b/E_Ry             0.253578174            relative difference from the Rust program: 2.2794355292177215*^-10
g_I = 4, hard core 1.5/k_max: state 3P0: E_b/E_Ry             0.550792993            relative difference from the Rust program: 6.616970971151659*^-9
g_I = 4, hard core 1.5/k_max: state 3P1: E_b/E_Ry             0.248391110            relative difference from the Rust program: 5.466113672802919*^-11
g_I = 4, hard core 1.5/k_max: state 3P2-3F2: E_b/E_Ry         0.252206226            relative difference from the Rust program: 8.472167412065801*^-12
g_I = 4, hard core 2/k_max: state 1P1: E_b/E_Ry               0.253224853            relative difference from the Rust program: 1.0553274920610534*^-10
g_I = 4, hard core 2/k_max: state 3P0: E_b/E_Ry               0.266005030            relative difference from the Rust program: 5.742539777031652*^-11
g_I = 4, hard core 2/k_max: state 3P1: E_b/E_Ry               0.248346093            relative difference from the Rust program: 5.6994353681005805*^-11
g_I = 4, hard core 2/k_max: state 3P2-3F2: E_b/E_Ry           0.251728076            relative difference from the Rust program: 3.2698510565865035*^-11
g_I = 4, hard core 3/k_max: state 1P1: E_b/E_Ry               0.252188519            relative difference from the Rust program: 1.6521278789483063*^-10
g_I = 4, hard core 3/k_max: state 3P0: E_b/E_Ry               0.257114099            relative difference from the Rust program: 1.590643727844565*^-10
g_I = 4, hard core 3/k_max: state 3P1: E_b/E_Ry               0.248078118            relative difference from the Rust program: 6.207326319618289*^-11
g_I = 4, hard core 3/k_max: state 3P2-3F2: E_b/E_Ry           0.250754316            relative difference from the Rust program: 9.166356562673172*^-11
g_I = 1, hard core 1.4/k_max: state 3P0: E_b/E_Ry             107.222778891          relative difference from the Rust program: 3.41254171065305*^-8
g_I = 1, hard core 1.3/k_max: state 3P0: E_b/E_Ry             1065.227072741         relative difference from the Rust program: 1.1987636100833271*^-8
g_I = 1, hard core 1.2/k_max: state 3P0: E_b/E_Ry             3153.318129560         relative difference from the Rust program: 6.327117385411948*^-9
g_I = 1, hard core 1.1/k_max: state 3P0: E_b/E_Ry             7264.253459986         relative difference from the Rust program: 3.0517716095691403*^-9
g_I = 2, hard core 1.4/k_max: state 3P0: E_b/E_Ry             12.559698200           relative difference from the Rust program: 2.7071805043202843*^-8
g_I = 2, hard core 1.3/k_max: state 3P0: E_b/E_Ry             75.688697546           relative difference from the Rust program: 8.081379447774691*^-9
g_I = 2, hard core 1.2/k_max: state 3P0: E_b/E_Ry             209.693679837          relative difference from the Rust program: 4.31895666918881*^-9
g_I = 2, hard core 1.1/k_max: state 3P0: E_b/E_Ry             470.781601369          relative difference from the Rust program: 2.543356423420247*^-9
largest relative difference from the Rust program: one state 6.616970971151659*^-9, two coupled states 1.0048850640487217*^-10, the state 3P0 below its critical radius 3.41254171065305*^-8

The radius of the hard core below which the forces of short range alone bind a state (units of 1/k_max)
g_I = 0.5   3P0   1.4132557   Rust program 1.4132557
g_I = 0.5   3D2   0.3739958   Rust program 0.3739958
g_I = 1   3P0   1.4082041   Rust program 1.4082041
g_I = 1   3D2   0.3735792   Rust program 0.3735792
g_I = 1.5   3P0   1.3984895   Rust program 1.3984895
g_I = 1.5   3D2   0.3729144   Rust program 0.3729144
g_I = 2   3P0   1.3846795   Rust program 1.3846795
g_I = 2   3D2   0.3720258   Rust program 0.3720258
g_I = 3   3P0   1.3484279   Rust program 1.3484279
g_I = 3   3D2   0.3696720   Rust program 0.3696720
g_I = 4   3P0   1.3059915   Rust program 1.3059915
g_I = 4   3D2   0.3666951   Rust program 0.3666951
largest relative difference of such a radius from the Rust program: 6.737035374015932*^-10
ALL EXACT CHECKS VERIFIED AND AGREES WITH THE RUST PROGRAM (one state: to 2 x 10^-8; two coupled states: to 10^-6; the state 3P0 below its critical radius: to 2 x 10^-7; critical radii: to 10^-6): True

RegisterFormat::interr: An internal error occurred: ImageMetadataTools could not be installed.
written figures/fig_pair_potential, fig_pair_density, fig_pair_binding, fig_pair_spin, fig_pair_orbital (.pdf and .png)
~~~~
<!-- GQ:END -->

The line "RegisterFormat::interr ... ImageMetadataTools could not be installed" in this output is printed by the
Wolfram kernel when it writes the image files. The files are written; the four figures were looked at after the run.

### 6.9 The programs that make the three versions of the document

<!-- GQ:FILE code/scripts/build_doc.sh -->
File `code/scripts/build_doc.sh`:

```
lines    59
bytes    2717
sha256   61601594989a8359dd02a4f6b8beac912a67114b20b7a5145ea3ae258d64acab
```

~~~~
#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# build_doc.sh  --  PROJECT gq: make the .tex and the .pdf of a gq document.
#
# USE (from the top folder of the repository):
#     code/scripts/build_doc.sh docs/NAME.md [docs/OTHER.md ...]
#
# WHAT IT DOES, for each NAME.md:
#   0. python3 code/python/fill_blocks.py NAME.md        (the program listings,
#      outputs and execution records printed inside NAME.md are made identical
#      to the files of the repository);
#   1. python3 code/python/md2tex.py NAME.md NAME.tex   (Markdown -> LaTeX)
#   2. latexmk -pdf in build/latex/NAME/ (auxiliary files stay out of docs/),
#      with a time limit of 360 seconds (HARD RULE 0 of the project);
#   3. copies the PDF next to NAME.md, as NAME.pdf;
#   4. checks the LaTeX log: it fails if there is an error, an undefined
#      reference, or an undefined control sequence, and reports the number of
#      overfull-box warnings so that a person can look at them.
# A file that is already a .tex master (a REVTeX manuscript) is compiled the
# same way without step 1.
#
# REQUIREMENTS: python3 (3.10 or later), a TeX Live with latexmk and pdflatex.
# -----------------------------------------------------------------------------
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"

status=0
for src in "$@"; do
  case "$src" in
    *.md)  base="${src%.md}"
           python3 code/python/fill_blocks.py "$src" || { status=1; continue; }
           python3 code/python/md2tex.py "$src" "$base.tex" || { status=1; continue; } ;;
    *.tex) base="${src%.tex}" ;;
    *) echo "build_doc: not a .md or .tex file: $src" >&2; status=1; continue ;;
  esac
  name="$(basename "$base")"
  dir="$(dirname "$base")"
  out="build/latex/$name"
  mkdir -p "$out"
  if ! TEXINPUTS="$root:$root/$dir:" timeout 360 latexmk -pdf -interaction=nonstopmode -halt-on-error \
        -output-directory="$out" "$base.tex" > "$out/latexmk.stdout" 2>&1; then
    echo "build_doc: LaTeX FAILED for $src (log: $out/$name.log)" >&2
    grep -n -A3 "^!" "$out/$name.log" | head -40 >&2 || true
    status=1
    continue
  fi
  cp "$out/$name.pdf" "$base.pdf"
  if grep -q -E "undefined references|Undefined control sequence|Reference .* undefined|Citation .* undefined" "$out/$name.log"; then
    echo "build_doc: undefined references or commands in $src:" >&2
    grep -E "undefined|Undefined" "$out/$name.log" | head -20 >&2
    status=1
  fi
  pages="$(pdfinfo "$base.pdf" 2>/dev/null | awk '/^Pages/{print $2}')"
  over="$(grep -c "Overfull" "$out/$name.log" || true)"
  echo "build_doc: $src -> $base.pdf ($pages pages, $over overfull-box warnings)"
done
exit $status
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/python/fill_blocks.py -->
File `code/python/fill_blocks.py`:

```
lines    239
bytes    9373
sha256   e2dda0ceb4c383aaf0001c855064231b8323391720f4abf5072e253eb479bfbe
```

~~~~
#!/usr/bin/env python3
"""
fill_blocks.py  --  PROJECT gq: keep the program listings, the program outputs,
the execution records and the file hashes that are printed INSIDE a gq
document identical to the files of the repository.

WHY THIS PROGRAM EXISTS
    Every document of project gq must be complete in itself: the source code
    of every program whose result it quotes, the command that runs the
    program, the complete output and the record of the execution are printed
    in the document.  Text copied by hand would silently go out of date when a
    program is changed.  So the documents carry marked blocks, and this
    program rewrites the inside of every block from the files of the
    repository.  Running it twice changes nothing the second time.

THE BLOCKS (the two marker lines are Markdown comments, each alone on a line)
    <!-- GQ:FILE path -->                 the complete text of the file `path`
    ...                                   (name, number of lines and SHA-256,
    <!-- GQ:END -->                       then the text in a ~~~~ listing)

    <!-- GQ:RUN name -->                  the execution record of the program
    ...                                   `name` (from reports/runs/RUNS.tsv)
    <!-- GQ:END -->                       and its complete output
                                          (reports/runs/<name>.out.txt)

    <!-- GQ:HASH path [path ...] -->      a table: SHA-256, size in bytes and
    ...                                   name of each file (a path may contain
    <!-- GQ:END -->                       the wildcard *)

    <!-- GQ:TOOLS -->                     the table of the tools (compilers,
    ...                                   interpreters) and their versions,
    <!-- GQ:END -->                       from reports/runs/TOOLS.tsv

    Everything between a marker and the next "<!-- GQ:END -->" is replaced.

SAFETY CHECKS (the program stops with a message, and writes nothing, if)
    - a named file or program record does not exist;
    - the output file of a program does not have the SHA-256 that was recorded
      when the program ran (the record and the output do not belong together);
    - a file to be listed contains a tab, a non-ASCII character, a line that
      is exactly the fence "~~~~", or a line that is exactly a block marker
      (the listing could not be printed, or the block could not be found again).

USE (from the top folder of the repository)
    python3 code/python/fill_blocks.py FILE.md [FILE.md ...]     rewrite the blocks
    python3 code/python/fill_blocks.py --check FILE.md [...]     write nothing; exit
                                          code 1 if a file is not up to date
    Python 3.10 or later, standard library only.
    (code/scripts/build_doc.sh calls this program before it makes the .tex.)
"""

from __future__ import annotations

import csv
import glob
import hashlib
import re
import sys
from pathlib import Path

FENCE = "~~~~"
RUNS = Path("reports/runs/RUNS.tsv")
TOOLS = Path("reports/runs/TOOLS.tsv")
TIME_LIMIT_S = 360          # rule 0 of the project: no stage may run longer


class BlockError(Exception):
    """A block cannot be filled; the message says why."""


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def read_listable(path: Path) -> tuple[list[str], bytes]:
    """The lines of a text file that can be printed in a listing, and its bytes."""
    if not path.is_file():
        raise BlockError(f"file not found: {path}")
    data = path.read_bytes()
    try:
        text = data.decode("ascii")
    except UnicodeDecodeError as e:
        raise BlockError(f"{path}: non-ASCII byte at offset {e.start}; a listing must be plain ASCII") from e
    lines = text.splitlines()
    for n, line in enumerate(lines, start=1):
        if "\t" in line:
            raise BlockError(f"{path}:{n}: tab character; a listing must not contain tabs")
        if line.strip() == FENCE:
            raise BlockError(f"{path}:{n}: the line is the listing fence itself")
        if line.strip() == END or MARK.fullmatch(line.strip()):
            raise BlockError(f"{path}:{n}: the line is a block marker of this program")
    return lines, data


def block_file(arg: str) -> list[str]:
    path = Path(arg.strip())
    lines, data = read_listable(path)
    return [f"File `{path}`:", "",
            "```",
            f"lines    {len(lines)}",
            f"bytes    {len(data)}",
            f"sha256   {sha256(data)}",
            "```", "",
            FENCE, *lines, FENCE]


def load_runs() -> dict[str, dict[str, str]]:
    if not RUNS.is_file():
        raise BlockError(f"{RUNS} not found; run code/scripts/run_all.sh first")
    with open(RUNS, newline="", encoding="ascii") as f:
        return {row["name"]: row for row in csv.DictReader(f, delimiter="\t")}


def block_run(arg: str) -> list[str]:
    name = arg.strip()
    runs = load_runs()
    if name not in runs:
        raise BlockError(f"no execution record for the program {name!r} in {RUNS}")
    r = runs[name]
    out_path = RUNS.parent / f"{name}.out.txt"
    lines, data = read_listable(out_path)
    if sha256(data) != r["sha256_stdout"]:
        raise BlockError(f"{out_path} does not have the SHA-256 recorded in {RUNS}; run code/scripts/run_all.sh again")
    return [f"Execution record of the program `{name}`:", "",
            "```",
            f"program         {name}",
            f"language        {r['language']}",
            f"command         {r['command']}",
            f"started (UTC)   {r['started_utc']}",
            f"run time        {r['seconds']} s   (limit of the project: {TIME_LIMIT_S} s)",
            f"exit code       {r['exit_code']}   (0 = the program ended without error)",
            f"output lines    {len(lines)}",
            f"output sha256   {r['sha256_stdout']}",
            "```", "",
            f"Complete output of this execution (standard output and error output):", "",
            FENCE, *lines, FENCE]


def block_hash(arg: str) -> list[str]:
    paths: list[Path] = []
    for pattern in arg.split():
        found = sorted(glob.glob(pattern))
        if not found:
            raise BlockError(f"no file matches {pattern!r}")
        paths.extend(Path(p) for p in found)
    rows = []
    for p in paths:
        if not p.is_file():
            raise BlockError(f"file not found: {p}")
        data = p.read_bytes()
        rows.append(f"{p}   ({len(data)} bytes)")
        rows.append(f"    sha256 {sha256(data)}")
    return ["```", *rows, "```"]


def block_tools(arg: str) -> list[str]:
    if arg.strip():
        raise BlockError("GQ:TOOLS takes no argument")
    if not TOOLS.is_file():
        raise BlockError(f"{TOOLS} not found; run code/scripts/run_all.sh first")
    with open(TOOLS, newline="", encoding="ascii") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    out = ["```"]
    for r in rows:
        out.append(f"{r['tool']}")
        out.append(f"    version  {r['version']}")
        out.append(f"    path     {r['path']}")
    out.append("```")
    return out


BLOCKS = {"FILE": block_file, "RUN": block_run, "HASH": block_hash, "TOOLS": block_tools}
MARK = re.compile(r"<!-- GQ:(FILE|RUN|HASH|TOOLS)(.*?)-->")
END = "<!-- GQ:END -->"


def fill(text: str, name: str) -> str:
    """Return the text of a document with the inside of every block rewritten."""
    lines = text.split("\n")
    out: list[str] = []
    i = 0
    while i < len(lines):
        m = MARK.fullmatch(lines[i].strip())
        if not m:
            if lines[i].strip().startswith("<!-- GQ:") and lines[i].strip() != END:
                raise BlockError(f"{name}:{i + 1}: marker not understood: {lines[i].strip()}")
            if lines[i].strip() == END:
                raise BlockError(f"{name}:{i + 1}: GQ:END without a block before it")
            out.append(lines[i])
            i += 1
            continue
        j = i + 1
        while j < len(lines) and lines[j].strip() != END:
            if MARK.fullmatch(lines[j].strip()):
                raise BlockError(f"{name}:{i + 1}: block not closed before the next block at line {j + 1}")
            j += 1
        if j == len(lines):
            raise BlockError(f"{name}:{i + 1}: block not closed by {END}")
        try:
            content = BLOCKS[m.group(1)](m.group(2))
        except BlockError as e:
            raise BlockError(f"{name}:{i + 1}: {e}") from e
        out.append(lines[i].strip())
        out.extend(content)
        out.append(END)
        i = j + 1
    return "\n".join(out)


def main() -> int:
    args = sys.argv[1:]
    check = bool(args) and args[0] == "--check"
    if check:
        args = args[1:]
    if not args:
        print(__doc__)
        return 2
    status = 0
    for a in args:
        path = Path(a)
        old = path.read_text(encoding="utf-8")
        try:
            new = fill(old, path.name)
        except BlockError as e:
            print(f"fill_blocks: {e}", file=sys.stderr)
            status = 1
            continue
        if new != old:
            if check:
                print(f"fill_blocks: NOT up to date: {path}")
                status = 1
            else:
                path.write_text(new, encoding="utf-8")
                print(f"fill_blocks: updated {path}")
    return status


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/python/md2tex.py -->
File `code/python/md2tex.py`:

```
lines    484
bytes    21866
sha256   ea54a98dbfa1b8e7992e734fcfd41439ab519225a42f142af241d107d478b18e
```

~~~~
#!/usr/bin/env python3
"""
md2tex.py  --  PROJECT gq: convert the Markdown of a gq document into LaTeX.

WHY THIS PROGRAM EXISTS
    Every document of project gq exists in three versions: Markdown (.md, the
    source that is written by hand), LaTeX (.tex) and PDF (.pdf, compiled from
    the .tex).  The converter pandoc is not installed on the project computer,
    so this small program does the conversion for the restricted Markdown that
    the gq documents use.  It uses the Python standard library only.

THE MARKDOWN THAT IS UNDERSTOOD (everything else is an error or plain text)
    line 1                 "# Title"                    -> the title
    lines "Author: ..."    and "Date: ..." right after  -> \\author, \\date
    "## ", "### ", "#### ", "##### "                    -> \\section ... \\paragraph
    a blank line                                        -> new paragraph
    $...$                  inline mathematics            (copied unchanged)
    $$ ... $$              displayed mathematics         -> \\[ ... \\]
                           (may span several lines; "$$" must start a line)
    \\begin{...} ... \\end{...} on lines of their own     (copied unchanged:
                           used for numbered or aligned equations)
    **bold**, *italic*, `code`   (a bold passage may contain $mathematics$ and `code`)
    "- " or "* " items     -> itemize (two-space indent = next level)
    "1. " items            -> enumerate
    pipe tables            | a | b |  with the line |---|---| under the header
                                                         -> longtable
    ``` fenced code ```    -> verbatim (short commands and outputs)
    ~~~~ fenced listing ~~~~  (four tildes, alone on the line, to open and to
                           close) -> a listing in small type with numbered
                           lines; lines that are too long are broken, and the
                           continuation is marked.  Used for the complete
                           source code of the programs and for their outputs.
    <!-- a comment -->     on a line of its own: left out (the program
                           fill_blocks.py uses such lines as markers)
    > quoted text          -> quote environment
    [text](url)            -> "text (url)"

    In ordinary text the characters  & % # _ { } ~ ^ \\  are escaped; inside
    mathematics nothing is changed.  Non-ASCII characters are allowed only if
    they are in the table UNICODE below, which maps them to LaTeX; any other
    non-ASCII character stops the conversion with an error message, so that
    nothing is silently lost.

USE
    python3 code/python/md2tex.py  input.md  output.tex
    Then compile with:  latexmk -pdf -interaction=nonstopmode output.tex
    (code/scripts/build_doc.sh does both and checks the log.)
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

PREAMBLE = r"""\documentclass[11pt,a4paper]{article}
\usepackage[T1]{fontenc}
\usepackage[utf8]{inputenc}
\usepackage{lmodern}
\usepackage[margin=2.2cm]{geometry}
\usepackage{amsmath,amssymb,amsfonts,mathrsfs,bm}
\usepackage{longtable,booktabs,array}
\usepackage{graphicx}
\usepackage{caption}
\usepackage{xcolor}
\usepackage[colorlinks=true,linkcolor=blue!50!black,urlcolor=blue!50!black]{hyperref}
\usepackage{fancyvrb}
\usepackage{fvextra}
\DefineVerbatimEnvironment{GQListing}{Verbatim}{fontsize=\footnotesize,frame=single,numbers=left,numbersep=4pt,xleftmargin=7mm,breaklines=true,breakanywhere=true}
\setlength{\parskip}{0.5ex}
\setlength{\parindent}{0pt}
\setlength{\emergencystretch}{3em}
\setcounter{tocdepth}{2}
\renewcommand{\arraystretch}{1.25}
"""

# Non-ASCII characters that may appear in ordinary text, and their LaTeX.
UNICODE = {
    "\u2014": "---", "\u2013": "--", "\u2019": "'", "\u2018": "`", "\u201c": "``", "\u201d": "''",
    "\u00d7": r"$\times$", "\u2192": r"$\to$", "\u2264": r"$\le$", "\u2265": r"$\ge$", "\u2248": r"$\approx$",
    "\u2026": r"\ldots{}", "\u00e9": r"\'e", "\u00e8": r"\`e", "\u00f6": r"\"o", "\u00fc": r"\"u", "\u00e4": r"\"a",
    "\u0141": r"\L{}", "\u0142": r"\l{}", "\u0144": r"\'n", "\u00f3": r"\'o", "\u00b0": r"$^\circ$", "\u00b1": r"$\pm$",
}

TEXT_ESCAPES = {
    "\\": r"\textbackslash{}", "&": r"\&", "%": r"\%", "#": r"\#", "_": r"\_",
    "{": r"\{", "}": r"\}", "~": r"\textasciitilde{}", "^": r"\textasciicircum{}",
}


class ConversionError(Exception):
    """Raised for Markdown that this converter does not understand."""


def escape_text(s: str, where: str) -> str:
    """Escape LaTeX specials in ordinary text and translate allowed Unicode."""
    out = []
    for ch in s:
        if ch in TEXT_ESCAPES:
            out.append(TEXT_ESCAPES[ch])
        elif ord(ch) < 128:
            out.append(ch)
        elif ch in UNICODE:
            out.append(UNICODE[ch])
        else:
            raise ConversionError(f"non-ASCII character {ch!r} (U+{ord(ch):04X}) in text at {where}; "
                                  "write it in LaTeX or add it to UNICODE")
    return "".join(out)


def inline(s: str, where: str) -> str:
    """Convert inline Markdown to LaTeX.

    The text is cut into pieces: inline mathematics $...$ and code `...` are
    copied (code is escaped and put in \\texttt); the rest is ordinary text in
    which **bold**, *italic* and [text](url) are translated and specials are
    escaped.
    """
    # A displayed formula $$...$$ that stands inside an item of a list reaches this function as part of the
    # text of the item.  It must be taken as one piece: if only $...$ were looked for, the second dollar sign
    # of its opening would be paired with the first of its closing, and every formula after it in the same
    # item would be taken for text and escaped (this happened in one item of one document until 5 December 2026).
    pieces = re.split(r"(\$\$.+?\$\$|\$[^$]+\$|`[^`]+`)", s)
    out = []
    bold = False        # ** ... ** may enclose mathematics and code, so the state is kept across the pieces
    for p in pieces:
        if not p:
            continue
        if p.startswith("$") and p.endswith("$") and len(p) >= 2:
            out.append(p)                                   # mathematics: unchanged
        elif p.startswith("`") and p.endswith("`"):
            # code (file names, commands): allow a line break after "_" and "/"
            # inside code a dollar sign is a literal character (as in "$InstallationDirectory"), never mathematics;
            # two hyphens stay two hyphens (as in "--release") and are not joined into a dash
            code = (escape_text(p[1:-1], where).replace("$", r"\$").replace("--", "-{}-")
                    .replace(r"\_", r"\_\allowbreak{}").replace("/", r"/\allowbreak{}"))
            out.append(r"\texttt{" + code + "}")
        else:
            for i, seg in enumerate(p.split("**")):
                if i > 0:
                    out.append("}" if bold else r"\textbf{")
                    bold = not bold
                out.append(text_markup(seg, where))
    if bold:
        raise ConversionError(f"a bold passage is opened with ** and not closed at {where}: {s[:80]}")
    return "".join(out)


def text_markup(p: str, where: str) -> str:
    """Bold, italic and links in a piece of text that has no math or code."""
    parts = re.split(r"(\[[^\]]+\]\([^)]+\))", p)
    out = []
    for q in parts:
        m = re.fullmatch(r"\[([^\]]+)\]\(([^)]+)\)", q)
        # a link only if the target looks like an address (as "https://..." or "docs/x.pdf");
        # text such as "item [7](iv)" is not a link
        if m and not re.search(r"://|/|\.[A-Za-z]{2,4}$", m.group(2)):
            m = None
        if m:
            out.append(text_markup(m.group(1), where) + r" (\url{" + m.group(2) + "})")
            continue
        # mark ** ** and * * with private characters, then escape and expand them
        q = re.sub(r"\*\*(.+?)\*\*", lambda mm: "\x01" + mm.group(1) + "\x02", q)
        q = re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", lambda mm: "\x03" + mm.group(1) + "\x04", q)
        out.append(escape_marked(q, where))
    return "".join(out)


def escape_marked(q: str, where: str) -> str:
    """Escape text that contains the private markers \\x01..\\x04 for bold/italic."""
    out = []
    for ch in q:
        if ch == "\x01":
            out.append(r"\textbf{")
        elif ch == "\x03":
            out.append(r"\emph{")
        elif ch in ("\x02", "\x04"):
            out.append("}")
        else:
            out.append(escape_text(ch, where))
    return "".join(out)


def table_to_latex(rows: list[str], where: str) -> str:
    """A pipe table (header, rule, body rows) -> a longtable with wrapped columns."""
    cells = [split_row(r) for r in rows]
    header, body = cells[0], cells[2:]
    n = len(header)
    for r in body:
        if len(r) != n:
            raise ConversionError(f"table row with {len(r)} cells instead of {n} at {where}: {r}")
    # Column widths: each column gets at least the width of its longest word
    # that cannot be broken (about 105 characters fill a line in \small type),
    # and the rest of the line is shared in proportion to the amount of text.
    def math_width(m: str) -> str:
        # an estimate of the printed width of a formula, as a word of x's:
        # font commands print nothing, other commands print about one glyph,
        # braces, ^ and _ print nothing, sub- and superscripts are small
        v = re.sub(r"\\(rm|mathbf|mathsf|mathcal|mathfrak|mathbb|mathrm|bm|left|right|begin\{pmatrix\}|end\{pmatrix\})", "", m)
        v = re.sub(r"\\[a-zA-Z]+", "x", v)
        v = re.sub(r"[{}^_\\&]", "", v)
        return "x" * max(1, int(0.85 * len(v)))

    def plain(c: str) -> str:
        return re.sub(r"\$([^$]*)\$", lambda mm: math_width(mm.group(1)), c)
    lengths = [max([len(plain(header[j]))] + [len(plain(r[j])) for r in body]) for j in range(n)]
    def words(c: str) -> list[str]:
        # the pieces between which LaTeX may break the line: spaces always; in a
        # cell without mathematics also hyphens and underscores (see cell() below)
        sep = r"\s+" if "$" in c else r"[\s\-_]+"
        return [w for w in re.split(sep, plain(c)) if w] or [""]
    longest = [max(len(w) for c in [header[j]] + [r[j] for r in body] for w in words(c)) for j in range(n)]
    # about 90 characters fill a line in \small type; 0.03 of the line is the column padding
    min_frac = [min(0.45, (w + 1) / 90.0 + 0.03) for w in longest]
    total = sum(lengths) or 1
    spare = 1.0 - sum(min_frac)
    if spare > 0:
        # every column gets its minimum; the rest of the line is shared in
        # proportion to the amount of text in each column
        widths = [min_frac[j] + spare * lengths[j] / total for j in range(n)]
    else:
        widths = list(min_frac)          # too many wide words: shrink all alike
    scale = 1.0 / sum(widths)
    # each column: its share of the line, minus the space LaTeX puts on both sides of it,
    # so that the table is exactly as wide as the line
    spec = "".join(r">{\raggedright\arraybackslash}p{\dimexpr " + f"{w * scale:.3f}"
                   + r"\linewidth-2\tabcolsep\relax}" for w in widths)

    def cell(c: str) -> str:
        # allow a line break after an underscore in long file names, and after a
        # hyphen in cells without mathematics (in mathematics "-" is a minus sign)
        out = inline(c, where).replace(r"\_", r"\_\allowbreak{}")
        if "$" not in c:
            out = out.replace("-", r"-\allowbreak{}")
        return out

    lines = [r"{\small", r"\begin{longtable}{" + spec + "}", r"\toprule"]
    lines.append(" & ".join(r"\textbf{" + cell(h) + "}" for h in header) + r" \\")
    lines.append(r"\midrule\endhead")
    for r in body:
        # "{}" in front of every row: a row that began with "[" would otherwise be
        # read by LaTeX as the optional argument of the "\\" that ends the row before
        lines.append("{}" + " & ".join(cell(c) for c in r) + r" \\")
    lines.append(r"\bottomrule")
    lines.append(r"\end{longtable}}")
    return "\n".join(lines)


def split_row(r: str) -> list[str]:
    """Split a table row at the bars that are not inside $...$ mathematics."""
    r = r.strip()
    if r.startswith("|"):
        r = r[1:]
    if r.endswith("|"):
        r = r[:-1]
    cells, cur, in_math = [], [], False
    for ch in r:
        if ch == "$":
            in_math = not in_math
        if ch == "|" and not in_math:
            cells.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    cells.append("".join(cur).strip())
    return cells


def convert(md: str, name: str) -> str:
    lines = md.splitlines()
    if not lines or not lines[0].startswith("# "):
        raise ConversionError(f"{name}: the first line must be '# Title'")
    title = lines[0][2:].strip()
    author, date = "", ""
    i = 1
    while i < len(lines) and (not lines[i].strip() or lines[i].startswith(("Author:", "Date:"))):
        if lines[i].startswith("Author:"):
            author = lines[i][7:].strip()
        elif lines[i].startswith("Date:"):
            date = lines[i][5:].strip()
        i += 1

    body: list[str] = []
    para: list[str] = []
    list_stack: list[str] = []

    def flush_para(where: str) -> None:
        if para:
            body.append(inline(" ".join(para), where) + "\n")
            para.clear()

    def close_lists(level: int = 0) -> None:
        while len(list_stack) > level:
            body.append(r"\end{" + list_stack.pop() + "}")

    sect = {"## ": "section", "### ": "subsection", "#### ": "subsubsection", "##### ": "paragraph"}

    while i < len(lines):
        line = lines[i]
        where = f"{name}:{i + 1}"
        stripped = line.strip()

        if re.fullmatch(r"<!--.*-->", stripped):                        # a comment line (marker): left out
            flush_para(where); close_lists()
            i += 1
            continue

        if re.fullmatch(r"~~~~+", stripped):                            # fenced listing (programs, outputs)
            flush_para(where); close_lists()
            j = i + 1
            code = []
            while j < len(lines) and lines[j].strip() != stripped:
                code.append(lines[j])
                j += 1
            if j == len(lines):
                raise ConversionError(f"unclosed listing at {where}")
            # The listing environment GQListing (defined in the preamble) numbers the lines;
            # a line that is too long is broken and continued after an arrow.  The words that
            # close the environment are put together from two pieces here, so that this program
            # can itself be printed in a listing; a listing must not contain them.
            closing = "\\end{" + "GQListing}"
            for c in code:
                if any(ord(ch) >= 128 for ch in c) or "\t" in c:
                    raise ConversionError(f"non-ASCII character or tab in listing at {where}: {c!r}")
                if closing in c:
                    raise ConversionError(f"a listing must not contain the words that close it, at {where}")
            body.append("\\begin{" + "GQListing}")
            body.extend(code)
            body.append(closing)
            i = j + 1
            continue

        if stripped.startswith("```"):                                  # fenced code
            flush_para(where); close_lists()
            j = i + 1
            code = []
            while j < len(lines) and not lines[j].strip().startswith("```"):
                code.append(lines[j])
                j += 1
            if j == len(lines):
                raise ConversionError(f"unclosed code block at {where}")
            for c in code:
                if any(ord(ch) >= 128 for ch in c):
                    raise ConversionError(f"non-ASCII character in code block at {where}: {c!r}")
                if "\\end{" + "Verbatim}" in c:
                    raise ConversionError(f"a code block must not contain the words that close it, at {where}")
            body.append("\\begin{" + "Verbatim}" + r"[fontsize=\small,frame=single,breaklines=true,breakanywhere=true]")
            body.extend(code)
            body.append("\\end{" + "Verbatim}")
            i = j + 1
            continue

        if stripped.startswith("$$"):                                   # displayed math
            flush_para(where); close_lists()
            content = stripped[2:]
            if content.endswith("$$") and len(content) >= 2:
                math, j = content[:-2], i
            else:
                buf = [content]
                j = i + 1
                while j < len(lines) and not lines[j].strip().endswith("$$"):
                    buf.append(lines[j])
                    j += 1
                if j == len(lines):
                    raise ConversionError(f"unclosed $$ at {where}")
                buf.append(lines[j].strip()[:-2])
                math = "\n".join(buf)
            body.append(r"\[" + math.strip() + r"\]")
            i = j + 1
            continue

        m = re.fullmatch(r"!\[(.*)\]\(([^)]+)\)", stripped)             # a figure: ![caption](path)
        if m:
            flush_para(where); close_lists()
            body.append(r"\begin{figure}[htbp]\centering")
            body.append(r"\includegraphics[width=0.82\linewidth]{" + m.group(2) + "}")
            body.append(r"\caption*{" + inline(m.group(1), where) + "}")
            body.append(r"\end{figure}")
            i += 1
            continue

        m = re.match(r"\\begin\{([a-zA-Z*]+)\}", stripped)              # raw LaTeX environment
        if m:
            flush_para(where); close_lists()
            env = m.group(1)
            j = i
            while j < len(lines) and not lines[j].strip().startswith(r"\end{" + env + "}"):
                body.append(lines[j])
                j += 1
            if j == len(lines):
                raise ConversionError(f"unclosed environment {env} at {where}")
            body.append(lines[j])
            i = j + 1
            continue

        mark = next((mk for mk in ("##### ", "#### ", "### ", "## ") if line.startswith(mk)), None)
        if mark:                                                        # headings
            # The gq documents number their sections by hand ("## 3. The input
            # files"), and the text refers to these numbers; so LaTeX must not
            # number them again: a starred section, entered in the contents by hand.
            flush_para(where); close_lists()
            head_tex = inline(line[len(mark):].strip(), where)
            body.append("\\" + sect[mark] + "*{" + head_tex + "}")
            if sect[mark] in ("section", "subsection"):
                body.append(r"\addcontentsline{toc}{" + sect[mark] + "}{" + head_tex + "}")
            i += 1
            continue
        if line.startswith("# "):
            raise ConversionError(f"a second '# ' title at {where}; use '## ' for sections")

        if stripped.startswith("|") and i + 1 < len(lines) and re.match(r"^\s*\|[\s:|-]+\|\s*$", lines[i + 1]):
            flush_para(where); close_lists()                            # tables
            j = i
            rows = []
            while j < len(lines) and lines[j].strip().startswith("|"):
                rows.append(lines[j])
                j += 1
            body.append(table_to_latex(rows, where))
            i = j
            continue

        if stripped.startswith("> "):                                   # quotes
            flush_para(where); close_lists()
            j = i
            q = []
            while j < len(lines) and lines[j].strip().startswith("> "):
                q.append(lines[j].strip()[2:])
                j += 1
            body.append(r"\begin{quote}" + inline(" ".join(q), where) + r"\end{quote}")
            i = j
            continue

        m = re.match(r"^( *)([-*]|\d+\.) (.*)$", line)                 # list items
        if m:
            flush_para(where)
            level = len(m.group(1)) // 2 + 1
            kind = "enumerate" if m.group(2)[0].isdigit() else "itemize"
            while len(list_stack) > level:
                body.append(r"\end{" + list_stack.pop() + "}")
            if len(list_stack) == level and list_stack[-1] != kind:
                body.append(r"\end{" + list_stack.pop() + "}")
            while len(list_stack) < level:
                body.append(r"\begin{" + kind + "}")
                list_stack.append(kind)
            text = [m.group(3)]
            j = i + 1
            while j < len(lines) and lines[j].startswith(" " * (2 * level)) and lines[j].strip() \
                    and not re.match(r"^ *([-*]|\d+\.) ", lines[j]):
                text.append(lines[j].strip())
                j += 1
            body.append(r"\item " + inline(" ".join(text), where))
            i = j
            continue

        if not stripped:
            flush_para(where); close_lists()
            i += 1
            continue

        para.append(stripped)
        i += 1

    flush_para(f"{name}:end"); close_lists()
    head = PREAMBLE + r"\title{" + inline(title, name + ":1") + "}\n"
    head += r"\author{" + inline(author, name) + "}\n" + r"\date{" + inline(date, name) + "}\n"
    return head + "\\begin{document}\n\\maketitle\n\\tableofcontents\n\\bigskip\n\n" + "\n".join(body) + "\n\\end{document}\n"


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    try:
        tex = convert(src.read_text(encoding="utf-8"), src.name)
    except ConversionError as e:
        print(f"md2tex: {e}", file=sys.stderr)
        return 1
    dst.write_text(tex, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

## 7. What is not verified by a program, said plainly

1. **The forces are those of the lowest order.** One exchange of a gauge boson, or one action of the term of fourth
   order of the potential, between two particles (states of positive energy) that move slowly. What the repeated
   action of the term of fourth order adds was not computed.
2. **The static field of a massive vector boson, Coulomb's law and Newton's law** are taken from the literature. The
   mass of the heavy bosons is taken as a constant, although it comes from a composite order parameter.
3. **The argument that, without orbital angular momentum, the lowest pair has spin one** (Section 2.5 of the document)
   is an argument in the text. It rests on the variational method and on the forces computed by the programs. The
   programs confirm its conclusion in every case that was computed; they do not prove it.
4. **The hard core.** In Section 5 of the document a hard core stands for the contact terms, and in Sections 6.2 and
   6.3 for the cutoff of the model. Both are models of what happens at distances of about one cutoff length. The
   binding energy of the pair of spin one, and the answer to the question which state is the lowest, depend on the
   radius of that core, and the document says so. For the pair of spin one the numbers for cores below the critical
   radius were computed by one program only.
5. **The statement that a force which attracts like the inverse cube of the distance has no lowest state without a
   cut** is from the literature, written from the assistant's knowledge; the book of Landau and Lifshitz was not
   opened.
6. **The comparison with the deuteron and with the exchange of a pion** is from the assistant's knowledge of the
   literature.
7. **Section 7 of the document** (many pairs at low density) is derived by hand. No program solves a gap equation
   with a coupling that depends on the momenta. The three effective potentials for such a coupling are written by
   analogy with those of the pairing model with a constant coupling.
8. **The states with orbital angular momentum.** Nine kinds of state were computed: all those in which a part of the
   wave function has the orbital angular momentum zero, one or two. The states in which every part has the orbital
   angular momentum three or more were not computed; what the document says about them is an expectation. That the
   contact terms do not act in a part with orbital angular momentum is the statement for slow particles; with the
   cutoff of the model a force of zero range acts weakly on such a part too, and this was not computed.
9. **Where the binding energy is of the order of the mass** (the state ${}^3{\rm P}_0$ for a hard core below about 1.3 cutoff
   lengths, the pair of spin one below about 0.8) the numbers of the document are what the equations for slow
   particles give. They do not describe the model there, and the document says so. Whether the model has such
   states is not known.
10. **The correction of first order in the speed** to the force of the heavy bosons, which check J4 found, is not
   included in any number of the document. Its form was not worked out.
11. **The remark on helium three** is from the assistant's knowledge of the literature.
12. **The cited works.** None of the works listed in the document under "References" was read during this work.

## 8. Corrections and incidents

| date (UTC) | what happened | what was done |
|:--|:--|:--|
| 5 December 2026 | **a false statement in the first draft of this document and in the earlier documents of the project (rule 2 of the project).** The first draft treated the pair of spin zero only, and said, as three earlier documents and the manuscript did since that morning, that at low density the forces of the model select the pair of the project. Only the three pairs of spin zero had been compared. A member $(+)$ and a member $(-)$ also have three states of spin one, which no document had examined. The assistant found this at about 11:05 UTC, while it checked the draft against the outputs of the programs, at the passage on the first excited states of a pair | the forces in the states of spin one were computed by three programs (Sections 6.3 to 6.5) and the binding energies by three programs (Sections 6.6 to 6.8); the document was written again around both pairs; the earlier documents and the manuscript were corrected; the owner was told at 11:15 UTC; a provenance note of the project, `provenance/deviations/D4_spin_one_pair`, records the fault |
| 5 December 2026 | the first form of the Rust program `pair_bound` used a uniform grid in the distance: the mean distance came out as 39 Bohr radii (the diverging tail of the numerical solution was not cut off correctly), and for a small hard core the series that starts the recurrence did not converge (check K3 failed) | rewritten with a grid that is uniform in the logarithm of the distance; check U4 compares its result for a hard core with an exact solution |
| 5 December 2026 | the first form of the Python program used basis functions that fall off as slowly as the wave function; for $g_{\rm I}=0.5$ the binding energy was $1.5\times10^{-7}$ too low with 48 functions | a basis that falls off faster, and up to 96 functions |
| 5 December 2026 | for the two coupled states that basis was tried in a scratch program and given up: with 64 functions the binding energy was still 0.005 too low for $g_{\rm I}=0.5$ | piecewise cubic functions of the logarithm of the distance (method B of the program) |
| 5 December 2026 | the first form of the Wolfram program asked the solver IDA for more accuracy than it can deliver; it returned wrong eigenvalues in six of eighteen cases | other tolerances; later a short list of tolerances that is tried in turn; the program stops if the solver does not reach the matching radius |
| 5 December 2026 | for the two coupled states the first form of the Wolfram program followed two solutions outward over the whole distance; they became almost parallel, the kernel reported a badly conditioned matrix, and two eigenvalues differed from those of the Rust program by $3.4\times10^{-4}$ and $1.1\times10^{-5}$ | the two solutions are made orthogonal after each of fourteen pieces of the way; the determinant is computed as a sum over permutations; agreement to $3.05\times10^{-9}$ |
| 5 December 2026 | the first form of check W5 demanded that the space factor of the heavy bosons vanish between the state of spin zero and the states of spin one; it does not vanish, but it is antisymmetric in its two indices and drops out of the force; the check failed | the check was restated as what is true |
| 5 December 2026 | the first form of check H2 used particles of the small momentum 0.00001 instead of particles at rest; a force that is linear in the momentum and couples spin zero to spin one made it fail by $4.6\times10^{-5}$ | the check uses particles exactly at rest |
| 5 December 2026 | in the Rust program the count of the bound states of the coupled problem gave nonsense for trial binding energies of a thousand Rydberg energies and more, because far outside the step of the recurrence was then too large | the count ends where that happens; the values of the tables did not change |
| 5 December 2026 | the first drawing of Figure 4 had two panels of different size, because the legend was attached to one of them | the legend is drawn inside the first panel |
| 5 December 2026 | checking the numbers of the document: a small script listed every number of the text that is not found, rounded in the same way, in a result table; the twenty that it listed are differences, ratios and bounds, which were recomputed by hand. One bound was wrong in the last digit ("at most $2.3\times10^{-10}$" where the program prints $2.33\times10^{-10}$) | corrected to $2.4\times10^{-10}$. A second script made every row of every table of the document again from the result tables and compared it with the document: all rows agree |
| 5 December 2026, version 2 | **six numbers of version 1 were wrong in their fifth and sixth decimals.** The critical radii of the hard core for the pair of spin one were printed by the Rust program, and copied into Section 5 of this file, as 0.936853, 0.917942, 0.896365, 0.874231, 0.831445, 0.792282. The search had followed the solution only to the distance $4000/m_{\mathcal Y}$; for a state with a part without orbital angular momentum the radius found depends on that distance. The assistant saw this when it wrote the same search for the states with orbital angular momentum and asked how far out it must go | the search goes to $4\times10^{7}/m_{\mathcal Y}$; the values are 0.936864, 0.917960, 0.896388, 0.874258, 0.831475, 0.792314; check K11 was added; the Python program confirms two of them. The body of the document gives three decimals, which did not change; the manuscript of the project gives two. No statement of the document depended on the wrong decimals |
| 5 December 2026, version 2 | the first form of check V9 compared two binding energies at the radius of equal binding found by the Rust program and failed with a difference of $4.8\times10^{-5}$: near that radius the binding energy of the state ${}^3{\rm P}_0$ changes by 0.07 Rydberg energies for a change of the radius by one part in a million ($g_{\rm I}=0.5$) | the check brackets the radius between 0.999999 and 1.000001 times the value of the Rust program |
| 5 December 2026, version 2 | the first comparison in the Wolfram program asked for $2\times10^{-8}$ also for the state ${}^3{\rm P}_0$ just below its critical radius, where the three programs agree to $4.4\times10^{-8}$; one root search did not reach the accuracy asked for and printed a warning; the search for the critical radii printed warnings because the function whose zero is sought jumps from one sign to the other within a very small interval | a tolerance of $2\times10^{-7}$ for those eight numbers; the accuracy asked of the root search lowered from ten to nine digits; plain bisection for the critical radii. No warning of these kinds is left in the output |
| 5 December 2026, version 2 | the first form of check J4 asked for a deviation below $10^{-4}$ at one speed and failed with $2.8\times10^{-4}$ | the deviation was measured at two speeds: it is of first order in the speed between an even and an odd combination of pair states, and of second order between two combinations of the same kind. The check now tests these orders, and the document reports the correction of first order as not included |
| 5 December 2026, version 2 | the first drawing of Figure 5 had a legend that ran out of the frame, and too few points where the curves rise steeply | the legend was shortened to the names of the states and moved into the second panel; the scan has 97 radii in place of 49 |
| 5 December 2026, version 2 | checking the new text: the tables of Section 6.3 were written by a script from the result table of the Rust program; the other numbers of the new sections were compared with the printed output one by one | no difference found |

**The letters of the document (rule 8 of the project).** A program of the project (`manuscript_symbols.py`, printed
below) listed every letter of the mathematics of the document: each Greek letter, each Latin letter in a special font
and each italic Latin letter, with the accents and signs in front of it, its labels, its subscripts and its
superscripts. The list, printed here, was read against the registry of the symbols of the project.

<!-- GQ:FILE reports/symbols/S9_pair_bound_state.txt -->
File `reports/symbols/S9_pair_bound_state.txt`:

```
lines    87
bytes    4956
sha256   12670eddf201b202471b3be61c92da01e95edb768e882cec4cbeadc1f106f492
```

~~~~
The letters of the mathematics of the document docs/S9_pair_bound_state.md
50 letters; 123 forms at the base level, 46 forms inside subscripts and superscripts.
Each entry: the form, and in brackets how often it occurs.
'base': the letter with what stands in front of it and behind it.
'script': the letter stands inside the subscript or superscript shown.

Greek alpha, base: \alpha_{\mathcal Z} [19]   \alpha_{\mathcal Z}^2 [1]
Greek chi, base: \chi_k [10]   \chi_{k'} [4]   \chi_k^2 [3]
Greek Delta, base: \Delta_k [7]   \Delta_k^2 [1]   \Delta_{k'} [1]
Greek delta, base: \delta^3 [10]   \delta_{ab} [1]
Greek epsilon, base: \epsilon_k [3]
Greek gamma, base: \gamma^{\rm ch}_{\rm LL} [5]   \gamma^0_{\rm LL} [2]
Greek iota, script: \tau_\iota [2]   \sum_{\iota=1} [1]
Greek kappa, base: \kappa_{\rm E} [4]
Greek mu, base: \mu_{\rm N} [12]   \mu_{\rm KS} [3]
Greek mu, script: \mathcal Y^1_\mu [4]   \mathcal Y^2_\mu [4]   \mathcal Z_\mu [3]
      \mathcal Y^3_\mu [2]
Greek pi, base: \pi [14]   \pi^2 [3]
Greek Psi, base: \hat\Psi_{\rm ds} [6]   \bar{\hat\Psi}_{\rm ds} [3]   \hat\Psi^{\mathsf
      T}_{\rm ds} [1]   \hat\Psi_{\rm ds}^\dagger [1]
Greek sigma, base: \vec\sigma_{(+)} [7]   \vec\sigma_{(-)} [7]
Greek tau, base: \tau_3 [4]   \tau_\iota [2]
Greek theta, base: \theta_\star [59]
Greek upsilon, base: \upsilon_\star [5]   \upsilon_\star^2 [1]
Greek varrho, base: \varrho [27]   \varrho^2 [16]
Greek varrho, script: e^{-m_{\mathcal Y}r_{\rm B}\varrho} [3]   e^{-\varrho/2} [1]
      e^{-\varrho} [1]   e^{-m_{\mathcal Y}r_{\rm B}\,\varrho} [1]
Greek xi, base: \xi^-_k [14]
sign hbar, base: \hbar [2]
sign nabla, base: \nabla^2 [1]
italic a, base: a [1]
italic a, script: \delta_{ab} [1]   r_a [1]
italic b, base: b [1]
italic b, script: \delta_{ab} [1]   r_b [1]
italic c, base: \hat c^{(\pm)}_{\vec k,s} [2]   \hat c^{(+)}_{\vec k,\downarrow} [1]   \hat
      c^{(+)}_{\vec k,\uparrow} [1]   \hat c^{(-)}_{-\vec k,\downarrow} [1]   \hat
      c^{(-)}_{-\vec k,\uparrow} [1]   \hat c^{(\pm)\dagger}_{\vec k,s} [1]   c [1]
italic d, base: d [5]   d^2 [5]   d^3 [1]
italic E, base: E_{\rm Ry} [36]   E_{\rm b} [31]   E^-_k [9]   E'_{\rm b} [5]
italic e, base: e^{-m_{\mathcal Y}r} [6]   e^{-m_{\mathcal Y}r_{\rm B}\varrho} [3]
      e^{-\varrho/2} [1]   e^{-\varrho} [1]   e^{-m_{\mathcal Y}r_{\rm B}\,\varrho} [1]
italic f, base: f^2 [9]   f [5]
italic G, base: G_{\rm P} [10]   G_{\rm pair} [7]   G_{\rm Newton} [3]   G_{\rm pair}^{-1}
      [2]   G_{\rm Newton}^{-1/2} [1]
italic g, base: g_{\rm I} [50]   g_{\rm I}^2 [13]   g_{\rm N} [4]   g_{\rm I}^4 [2]   g_{\rm
      N}^2 [2]
italic H, base: \hat H [2]
italic i, base: i [4]
italic J, base: J_3 [4]   J_5 [2]
italic k, base: \vec k [17]   \vec k' [13]   k^2 [6]   k [5]
italic k, script: \xi^-_k [14]   \chi_k [13]   E^-_k [9]   \Delta_k [8]   \int_k [8]
      \int_{k'} [5]   \chi_{k'} [4]   \epsilon_k [3]   \hat P_{\vec k} [2]   \hat
      c^{(\pm)}_{\vec k,s} [2]   \sum_{\vec k,\vec k'} [2]   \Delta_{k'} [1]   \hat
      P^\dagger_{\vec k} [1]   \hat P_{\vec k'} [1]   \hat c^{(+)}_{\vec k,\downarrow} [1]
      \hat c^{(+)}_{\vec k,\uparrow} [1]   \hat c^{(-)}_{-\vec k,\downarrow} [1]   \hat
      c^{(-)}_{-\vec k,\uparrow} [1]   \hat c^{(\pm)\dagger}_{\vec k,s} [1]   \sum_{\vec
      k,s,\pm} [1]
italic M, base: M_{\rm Pl}^2 [3]   M_{\rm Pl} [2]
italic m, base: m_\star [46]   m_{\mathcal Y} [28]   m_{\mathcal Y}^2 [8]   m_{\rm ds} [5]
      m_\star^2 [3]   m_{\rm ds}^2 [1]
italic m, script: e^{-m_{\mathcal Y}r} [6]   e^{-m_{\mathcal Y}r_{\rm B}\varrho} [3]
      e^{-m_{\mathcal Y}r_{\rm B}\,\varrho} [1]
italic n, base: n_{\rm N} [10]
italic P, base: \hat P_{\vec k} [2]   \hat P^\dagger_{\vec k} [1]   \hat P_{\vec k'} [1]
italic r, base: r [37]   r_{\rm B} [24]   \vec r [21]   r_{\rm c} [10]   r^3 [7]   r_{\rm
      B}^3 [7]   r^2 [6]   r_a [1]   r_b [1]   r_{\rm B}^2 [1]
italic r, script: e^{-m_{\mathcal Y}r} [6]   e^{-m_{\mathcal Y}r_{\rm B}\varrho} [3]
      e^{-m_{\mathcal Y}r_{\rm B}\,\varrho} [1]
italic s, base: s [1]
italic s, script: \hat c^{(\pm)}_{\vec k,s} [2]   \hat c^{(\pm)\dagger}_{\vec k,s} [1]
      \sum_{\vec k,s,\pm} [1]
italic V, base: V_{\rm ten} [19]   V_{\rm c} [15]   V_{(+)(-)} [6]   V_{\rm ds} [4]   V^{\rm
      CJT}_{\rm eff} [3]   V^{\rm HS}_{\rm eff} [3]   V_{(+)(+)} [2]
italic v, base: v_{\rm ten} [7]   v_{\rm cen} [4]
mathsf d, base: \mathsf d [7]
mathsf E, base: \mathsf E_{\rm LL} [2]
mathsf k, base: \mathsf k_{\max} [127]   \mathsf k_{\max}^2 [14]   \mathsf k_{\rm F} [3]
      \mathsf k_{\max}^3 [2]   \mathsf k_{\rm F}^3 [1]
mathsf q, base: \mathsf q^2 [8]   \mathsf q [2]
mathsf T, script: \hat\Psi^{\mathsf T} [1]
mathsf u, base: \mathsf u [24]
mathcal Y, base: \mathcal Y^1_\mu [4]   \mathcal Y^2_\mu [4]   \mathcal Y^3_\mu [2]
mathcal Y, script: m_{\mathcal Y} [46]
mathcal Z, base: \mathcal Z_\mu [3]
mathcal Z, script: \alpha_{\mathcal Z} [20]
word Sing, base: \mathsf{Sing} [2]
word Ten, base: \mathsf{Ten} [7]
~~~~
<!-- GQ:END -->

<!-- GQ:FILE code/python/manuscript_symbols.py -->
File `code/python/manuscript_symbols.py`:

```
lines    454
bytes    20287
sha256   baae0897778787f11c56e27bbc5b48ec8215ebe6cb8708588e6461415919727f
```

~~~~
#!/usr/bin/env python3
"""
manuscript_symbols.py -- PROJECT gq, rule 8: list every letter of the mathematics of the
manuscript "Toward Quantum Gravity" and of the other documents of the project, with all
its decorations.

WHY
    Rule 8 of the project: no symbol may stand for two different objects.  A person
    cannot find every such place by reading hundreds of pages; but a program can list,
    for each letter, every form in which a document uses it (the letter with its font,
    its accents, its labels and its subscripts and superscripts) and how often.  A
    person then reads that list letter by letter: a letter whose forms belong to two
    different objects is a collision.  The lists made by this program are the evidence
    for the paragraphs "collisions found and removed" of the MASTER provenance.

WHAT IT DOES
    For the manuscript (manuscript/toward_quantum_gravity.tex) and for every Markdown
    document of the list DOCUMENTS below:
    1. it collects the mathematics: the displayed equations and the text between $
       signs.  In the manuscript the comments are removed and the macros of the preamble
       are replaced by their definitions.  In a Markdown document the program listings
       (between fences) and the names of files and programs (between backquotes) are
       left out: they are not mathematics;
    2. it finds EVERY occurrence of
         (a) a Greek letter,
         (b) a Latin letter in a special font (bold, sans-serif, calligraphic, fraktur,
             blackboard), and a word in such a font (kind "word"),
         (c) an italic Latin letter,
         (d) the signs \\hbar and \\nabla (kind "sign"),
       wherever it stands.  Roman words inside the mathematics (\\mathrm{...},
       {\\rm ...}, \\text{...}, \\operatorname{...}) are labels: their letters are not
       counted as letters, but the label stays part of the form of the symbol that
       carries it, so that g_{\\rm I} and g_{\\rm Lord} are two forms;
    3. it records each occurrence in one of two ways (the column "place"):
         base    the letter does not stand inside a subscript or superscript.  Its form
                 is the letter with the accents and signs in front of it (bar, hat,
                 tilde, dot, vec, delta, partial, the font) and the primes, subscripts
                 and superscripts behind it;
         script  the letter stands inside a subscript or a superscript (it is an index,
                 or part of an exponent).  Its form is the symbol that carries that
                 subscript or superscript, together with it;
    4. it writes for each document a table with the columns
           kind, letter, place, form, count
       and the same list as plain text for reading, and prints a summary.

WHAT IT DOES NOT DO
    It does not decide what is a collision; that needs the meaning of each form, which
    only a reader of the text knows.  It does not see the letters inside the figures
    (they were read on the figures themselves), and it does not read the program
    listings (the programs keep their own names, and say so).  The MASTER provenance is
    not surveyed, because it must quote the symbols of the input files, which collide;
    the Markdown form of the manuscript is not surveyed, because it is made by a program
    from the LaTeX form, which is.

VERSIONS
    1 (5 December 2026): the manuscript only.  It listed an italic Latin letter only if
      no other letter stood directly in front of it or behind it and only outside
      subscripts and superscripts, and it wrote every roman label as the sign @.  So
      the w of v^Iw^J was not listed, a Latin letter used as an index was not listed,
      and two labels on one letter could not be told apart.  Its header claimed "every
      single italic Latin letter that is not inside a subscript or superscript", which
      was more than it did.  The gap was found on 5 December 2026, when the same method
      was applied to the earlier documents.
    2 (5 December 2026): every occurrence, as described above; labels kept; the
      Markdown documents as well.

USE
    python3 code/python/manuscript_symbols.py
    (standard library only; run from any folder, after manuscript_make.py)

OUTPUT
    reports/manuscript/symbols_used.tsv, .txt      the manuscript
    reports/symbols/NAME.tsv, .txt                 the document NAME.md
"""
from __future__ import annotations

import collections
import csv
import re
import sys
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TEX = ROOT / "manuscript" / "toward_quantum_gravity.tex"
OUT_MANUSCRIPT = ROOT / "reports" / "manuscript" / "symbols_used"
OUT_DOCUMENTS = ROOT / "reports" / "symbols"

DOCUMENTS = (
    "docs/S1_dark_sector.md",
    "docs/S4_superfluid.md",
    "docs/S5_superfluid_modes.md",
    "docs/S6_dark_matter_dark_energy.md",
    "docs/S7_Lord_gauge_theory.md",
    "docs/S8_gravity.md",
    "docs/S9_pair_bound_state.md",
    "docs/S1_dark_sector_provenance.md",
    "docs/S4_superfluid_provenance.md",
    "docs/S5_superfluid_modes_provenance.md",
    "docs/S6_dark_matter_dark_energy_provenance.md",
    "docs/S7_Lord_gauge_theory_provenance.md",
    "docs/S8_gravity_provenance.md",
    "docs/S9_pair_bound_state_provenance.md",
    "manuscript/toward_quantum_gravity_provenance.md",
    "manuscript/cover_letter.md",
    "manuscript/cover_letter_provenance.md",
    "manuscript/submission_information.md",
    "manuscript/submission_information_provenance.md",
    "TASK_RECORD.md",
    "HANDOFF.md",
    "provenance/deviations/D1_wolfram_kernel.md",
    "provenance/deviations/D2_made_up_value.md",
    "provenance/deviations/D3_pair_channel.md",
    "provenance/deviations/D4_spin_one_pair.md",
    "provenance/timeouts/T1_check_lord_part2.md",
    "provenance/timeouts/T2_check_gravity_metrics.md",
    "provenance/timeouts/HANDOFF_T1_check_lord_part2.md",
    "provenance/timeouts/HANDOFF_T2_check_gravity_metrics.md",
)

GREEK = ("alpha beta gamma delta epsilon varepsilon zeta eta theta vartheta iota kappa lambda mu nu xi pi varpi rho "
         "varrho sigma varsigma tau upsilon phi varphi chi psi omega Gamma Delta Theta Lambda Xi Pi Sigma Upsilon Phi "
         "Psi Omega ell").split()
SIGNS = ("hbar", "nabla")
FONTS = ("mathbf", "mathsf", "mathcal", "mathfrak", "mathbb")
ACCENTS = ("bar", "hat", "tilde", "dot", "ddot", "vec", "widehat", "widetilde", "overline")
BEFORE = ("delta", "partial")
ROMAN = ("mathrm", "text", "operatorname", "textrm", "mbox", "textit", "textbf", "emph")
KINDS = ("Greek", "sign", "italic") + FONTS + ("word",)

TOKEN = re.compile(r"\\[A-Za-z]+|\\.|.", re.S)
PREFIX = re.compile(r"((?:\\(?:" + "|".join(ACCENTS + BEFORE + FONTS) + r")\s*\{?\s*)+)$")
OPENER = re.compile(r"\\(?:" + "|".join(ACCENTS + BEFORE + FONTS) + r")\s*$")
ARGUMENT = re.compile(r"\\(?:" + "|".join(ACCENTS + FONTS + ROMAN + ("sqrt",)) + r")\s*$")
FONT_WORD = re.compile(r"\\(" + "|".join(FONTS) + r")\s*\{([A-Za-z]{2,})\}")

Forms = dict  # (kind, letter, place) -> Counter of forms


def clean(form: str) -> str:
    return re.sub(r"\s+", " ", form).strip()


def decoration(s: str, i: int, match: dict[int, int]) -> str:
    """The primes, subscripts and superscripts that follow position i."""
    out = ""
    while i < len(s):
        if s.startswith("{}", i) and i + 2 < len(s) and s[i + 2] in "_^":
            out += "{}"                        # the empty group that keeps the order of indices, as in e^I{}_mu
            i += 2
            continue
        if s[i] not in "_^'":
            break
        if s[i] == "'":
            out += "'"
            i += 1
            continue
        out += s[i]
        i += 1
        while i < len(s) and s[i] == " ":
            i += 1
        if i < len(s) and s[i] == "{" and i in match:
            out += s[i: match[i] + 1]
            i = match[i] + 1
        elif i < len(s) and s[i] == "\\":
            m = TOKEN.match(s, i)
            out += m.group(0)
            i = m.end()
        elif i < len(s):
            out += s[i]
            i += 1
    return out


def host_start(s: str, op: int, match: dict[int, int]) -> int:
    """Where the symbol begins that carries the subscript or superscript whose sign _ or ^ is at op."""
    j = op
    while j > 0:
        while j > 0 and s[j - 1] == " ":
            j -= 1
        if j == 0:
            break
        c = s[j - 1]
        if c == "'":
            j -= 1
            continue
        if c == "}" and (j - 1) in match:
            o = match[j - 1]
            k = o
            while k > 0 and s[k - 1] == " ":
                k -= 1
            if k > 0 and s[k - 1] in "_^" and not (k > 1 and s[k - 2] == "\\"):
                j = k - 1                      # an earlier subscript or superscript, in braces
                continue
            if s[o:j].replace(" ", "") == "{}":
                j = o                          # an empty group, as in e^I{}_mu
                continue
            j = o
            m = ARGUMENT.search(s[:j])         # the command whose argument this group is, with its accents
            if m:
                j = m.start()
                m = PREFIX.search(s[:j])
                if m:
                    j = m.start()
            break
        m = re.search(r"\\[A-Za-z]+$", s[:j])
        t0 = m.start() if m else j - 1
        k = t0
        while k > 0 and s[k - 1] == " ":
            k -= 1
        if k > 0 and s[k - 1] in "_^" and not (k > 1 and s[k - 2] == "\\"):
            j = k - 1                          # an earlier subscript or superscript, one sign long
            continue
        j = t0
        m = PREFIX.search(s[:j])
        if m:
            j = m.start()
        break
    return j


def survey_piece(s: str, forms: Forms) -> None:
    """Record every letter of one piece of mathematics."""
    n = len(s)
    toks = [(m.start(), m.group(0)) for m in TOKEN.finditer(s)]
    # the braces
    match: dict[int, int] = {}
    stack: list[int] = []
    for p, t in toks:
        if t == "{":
            stack.append(p)
        elif t == "}" and stack:
            o = stack.pop()
            match[o] = p
            match[p] = o
    # roman words: labels, not symbols
    roman = [False] * n
    stack = []
    for idx, (p, t) in enumerate(toks):
        if t == "{":
            stack.append(p)
        elif t == "}" and stack:
            stack.pop()
        elif t == "\\rm":
            end = match.get(stack[-1], n) if stack else n
            for x in range(p, end):
                roman[x] = True
        elif t[0] == "\\" and t[1:] in ROMAN:
            k = idx + 1
            while k < len(toks) and toks[k][1].isspace():
                k += 1
            if k < len(toks):
                q, u = toks[k]
                end = match[q] + 1 if (u == "{" and q in match) else q + len(u)
                for x in range(p, end):
                    roman[x] = True
    # words in a special font, such as \mathsf{Sing}
    words = []
    for m in FONT_WORD.finditer(s):
        if not roman[m.start()]:
            words.append(m)
            for x in range(m.start(), m.end()):
                roman[x] = True
    # the subscripts and superscripts: script[x] is the place of the sign _ or ^ whose argument contains x
    args: dict[int, tuple[int, int]] = {}
    for idx, (p, t) in enumerate(toks):
        if t not in ("_", "^") or roman[p]:
            continue
        k = idx + 1
        while k < len(toks) and toks[k][1].isspace():
            k += 1
        if k == len(toks):
            continue
        q, u = toks[k]
        if u == "{" and q in match:
            end = match[q] + 1
        elif u[0] == "\\" and u[1:] in FONTS + ACCENTS + ROMAN:
            k2 = k + 1
            while k2 < len(toks) and toks[k2][1].isspace():
                k2 += 1
            if k2 < len(toks):
                q2, u2 = toks[k2]
                end = match[q2] + 1 if (u2 == "{" and q2 in match) else q2 + len(u2)
            else:
                end = q + len(u)
        else:
            end = q + len(u)
        args[p] = (q, end)
    script = [-1] * n
    for op, (a, b) in sorted(args.items(), key=lambda kv: kv[1][0] - kv[1][1]):   # the longest first
        for x in range(a, b):
            script[x] = op
    # the occurrences
    found = [(m.start(), m.end(), "word", m.group(2)) for m in words]
    for p, t in toks:
        if roman[p]:
            continue
        if t[0] == "\\" and len(t) > 1 and t[1].isalpha():
            if t[1:] in GREEK:
                found.append((p, p + len(t), "Greek", t[1:]))
            elif t[1:] in SIGNS:
                found.append((p, p + len(t), "sign", t[1:]))
        elif len(t) == 1 and t.isascii() and t.isalpha():
            found.append((p, p + 1, "italic", t))
    for start, end, kind, letter in found:
        if kind == "word":
            prefix, symbol = "", clean(s[start:end])
        else:
            m = PREFIX.search(s[:start])
            prefix, symbol = (clean(m.group(1)) if m else ""), s[start:end]
            if kind == "italic":
                for font in FONTS:
                    if "\\" + font in prefix:
                        kind = font
                        break
        op = script[start]
        if op >= 0:
            form = clean(s[host_start(s, op, match): args[op][1]])
            forms[(kind, letter, "script")][form] += 1
            continue
        e, closing = end, ""
        while e < n and s[e] == "}" and e in match and OPENER.search(s[:match[e]]):
            e += 1
            closing += "}"
        gap = " " if (prefix and prefix[-1].isalpha() and symbol[0].isalpha()) else ""
        forms[(kind, letter, "base")][clean(prefix + gap + symbol + closing + decoration(s, e, match))] += 1


def manuscript_pieces() -> list[str]:
    """The mathematics of the manuscript, piece by piece."""
    tex = "\n".join(l for l in TEX.read_text(encoding="utf-8").split("\n") if not l.lstrip().startswith("%"))
    tex = re.sub(r"(?<!\\)%.*", "", tex)
    preamble, body = tex.split("\\begin{document}")
    macros = dict(re.findall(r"\\newcommand\{\\([A-Za-z]+)\}\{(.*)\}\s*$", preamble, flags=re.M))
    pattern = re.compile(r"\\(" + "|".join(sorted(macros, key=len, reverse=True)) + r")(?![A-Za-z])")
    for _ in range(8):
        body = pattern.sub(lambda m: macros[m.group(1)], body)
    display = r"\\begin\{(equation\*?|align\*?|eqnarray\*?)\}(.*?)\\end\{\1\}"
    pieces = [m.group(2) for m in re.finditer(display, body, flags=re.S)]
    rest = re.sub(display, " ", body, flags=re.S).replace("\\$", " ")
    pieces += rest.split("$")[1::2]
    return [tidy(p) for p in pieces]


def markdown_pieces(path: Path) -> tuple[list[str], int]:
    """The mathematics of a Markdown document, piece by piece, and the number of blocks with an odd number of $."""
    # The fences are read by the rules of the converter md2tex.py: a listing opens with a line of four or
    # more tildes and closes with the same line; a code block opens and closes with a line that begins
    # with three backquotes.  Comment lines (the markers of the filled blocks) are left out.
    keep, listing, code = [], None, False
    for line in path.read_text(encoding="utf-8").split("\n"):
        st = line.strip()
        if listing is not None:
            if st == listing:
                listing = None
            continue
        if code:
            if st.startswith("```"):
                code = False
            continue
        if re.fullmatch(r"~~~~+", st):
            listing = st
            continue
        if st.startswith("```"):
            code = True
            continue
        if re.fullmatch(r"<!--.*-->", st):
            continue
        keep.append(line)
    text = re.sub(r"`[^`\n]*`", " ", "\n".join(keep)).replace("\\$", " ")
    pieces, odd = [], 0
    for block in re.split(r"\n\s*\n", text):
        pieces += [m.group(1) for m in re.finditer(r"\$\$(.*?)\$\$", block, flags=re.S)]
        rest = re.sub(r"\$\$.*?\$\$", " ", block, flags=re.S)
        if rest.count("$") % 2:
            odd += 1
            continue
        pieces += rest.split("$")[1::2]
    return [tidy(p) for p in pieces], odd


def tidy(piece: str) -> str:
    """Remove what is not mathematics from a piece: labels of equations, names of environments, lengths."""
    piece = re.sub(r"\\(?:label|tag|ref|eqref|cite)\{[^}]*\}", " ", piece)
    piece = re.sub(r"\\begin\{array\}\{[^}]*\}", " ", piece)
    piece = re.sub(r"\\(?:begin|end)\{[a-z*]*\}", " ", piece)
    piece = re.sub(r"\\[hv]space\*?\{[^}]*\}", " ", piece)
    piece = re.sub(r"\\\\\[[^\]]*\]", r"\\\\ ", piece)          # the length in a line break such as \\[2pt]
    return re.sub(r"\s+", " ", piece)


def write(forms: Forms, out: Path, title: str) -> tuple[int, int, int]:
    """Write the table and the list for reading; return the numbers of letters, base forms and script forms."""
    out.parent.mkdir(parents=True, exist_ok=True)
    keys = sorted(forms, key=lambda k: (KINDS.index(k[0]), k[1].lower(), k[1], k[2]))
    base = script = 0
    with out.with_suffix(".tsv").open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, delimiter="\t", lineterminator="\n")
        w.writerow(["kind", "letter", "place", "form", "count"])
        for key in keys:
            for form, count in sorted(forms[key].items(), key=lambda kv: (-kv[1], kv[0])):
                w.writerow(list(key) + [form, count])
                base += key[2] == "base"
                script += key[2] == "script"
    letters = len({k[:2] for k in keys})
    lines = [title,
             f"{letters} letters; {base} forms at the base level, {script} forms inside subscripts and superscripts.",
             "Each entry: the form, and in brackets how often it occurs.",
             "'base': the letter with what stands in front of it and behind it.",
             "'script': the letter stands inside the subscript or superscript shown.", ""]
    for key in keys:
        entries = "   ".join(f"{form} [{count}]"
                             for form, count in sorted(forms[key].items(), key=lambda kv: (-kv[1], kv[0])))
        head = f"{key[0]} {key[1]}, {key[2]}: "
        lines += textwrap.wrap(head + entries, width=92, subsequent_indent="      ",          # 92: the width of a listing page
                               break_long_words=False, break_on_hyphens=False)
    out.with_suffix(".txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return letters, base, script


def main() -> int:
    if not TEX.exists():
        print(f"manuscript_symbols: {TEX.relative_to(ROOT)} does not exist; run manuscript_make.py first", file=sys.stderr)
        return 1
    forms: Forms = collections.defaultdict(collections.Counter)
    for piece in manuscript_pieces():
        survey_piece(piece, forms)
    letters, base, script = write(forms, OUT_MANUSCRIPT, "The letters of the mathematics of the manuscript \"Toward Quantum Gravity\"")
    print(f"manuscript_symbols: version 2: every letter, also next to another letter and inside subscripts and superscripts")
    print(f"manuscript_symbols: {'manuscript/toward_quantum_gravity.tex':52s} {letters:4d} letters "
          f"{base:5d} base forms {script:5d} script forms")
    status = 0
    for name in DOCUMENTS:
        path = ROOT / name
        if not path.exists():
            print(f"manuscript_symbols: {name} does not exist", file=sys.stderr)
            status = 1
            continue
        forms = collections.defaultdict(collections.Counter)
        pieces, odd = markdown_pieces(path)
        for piece in pieces:
            survey_piece(piece, forms)
        letters, base, script = write(forms, OUT_DOCUMENTS / path.stem, f"The letters of the mathematics of the document {name}")
        print(f"manuscript_symbols: {name:52s} {letters:4d} letters {base:5d} base forms {script:5d} script forms"
              + (f"   WARNING: {odd} blocks with an odd number of $ signs were left out" if odd else ""))
        if odd:
            status = 1
    print(f"manuscript_symbols: tables and lists: {OUT_MANUSCRIPT.relative_to(ROOT)}.tsv, .txt and "
          f"{OUT_DOCUMENTS.relative_to(ROOT)}/NAME.tsv, .txt")
    return status


if __name__ == "__main__":
    sys.exit(main())
~~~~
<!-- GQ:END -->

<!-- GQ:RUN manuscript_symbols_python -->
Execution record of the program `manuscript_symbols_python`:

```
program         manuscript_symbols_python
language        Python
command         timeout -k 10 360 python3 code/python/manuscript_symbols.py
started (UTC)   2026-12-05T13:52:06Z
run time        1 s   (limit of the project: 360 s)
exit code       0   (0 = the program ended without error)
output lines    32
output sha256   7d7ee563c6c61c16ca3b80f23e7c58f03f3545dea0f659f46e830ecf2e41580a
```

Complete output of this execution (standard output and error output):

~~~~
manuscript_symbols: version 2: every letter, also next to another letter and inside subscripts and superscripts
manuscript_symbols: manuscript/toward_quantum_gravity.tex                 138 letters   673 base forms   401 script forms
manuscript_symbols: docs/S1_dark_sector.md                                 66 letters   183 base forms    77 script forms
manuscript_symbols: docs/S4_superfluid.md                                  50 letters   133 base forms    38 script forms
manuscript_symbols: docs/S5_superfluid_modes.md                            53 letters   129 base forms    31 script forms
manuscript_symbols: docs/S6_dark_matter_dark_energy.md                     83 letters   252 base forms    60 script forms
manuscript_symbols: docs/S7_Lord_gauge_theory.md                           75 letters   420 base forms   544 script forms
manuscript_symbols: docs/S8_gravity.md                                     89 letters   393 base forms   329 script forms
manuscript_symbols: docs/S9_pair_bound_state.md                            50 letters   123 base forms    46 script forms
manuscript_symbols: docs/S1_dark_sector_provenance.md                      40 letters    82 base forms    17 script forms
manuscript_symbols: docs/S4_superfluid_provenance.md                       26 letters    65 base forms    16 script forms
manuscript_symbols: docs/S5_superfluid_modes_provenance.md                 51 letters   125 base forms    26 script forms
manuscript_symbols: docs/S6_dark_matter_dark_energy_provenance.md          57 letters   103 base forms    11 script forms
manuscript_symbols: docs/S7_Lord_gauge_theory_provenance.md                39 letters    93 base forms    73 script forms
manuscript_symbols: docs/S8_gravity_provenance.md                          64 letters   106 base forms    46 script forms
manuscript_symbols: docs/S9_pair_bound_state_provenance.md                 28 letters    46 base forms     4 script forms
manuscript_symbols: manuscript/toward_quantum_gravity_provenance.md        16 letters    27 base forms     1 script forms
manuscript_symbols: manuscript/cover_letter.md                              0 letters     0 base forms     0 script forms
manuscript_symbols: manuscript/cover_letter_provenance.md                   0 letters     0 base forms     0 script forms
manuscript_symbols: manuscript/submission_information.md                    1 letters     1 base forms     0 script forms
manuscript_symbols: manuscript/submission_information_provenance.md         1 letters     1 base forms     0 script forms
manuscript_symbols: TASK_RECORD.md                                         63 letters   117 base forms    41 script forms
manuscript_symbols: HANDOFF.md                                             92 letters   242 base forms   134 script forms
manuscript_symbols: provenance/deviations/D1_wolfram_kernel.md              0 letters     0 base forms     0 script forms
manuscript_symbols: provenance/deviations/D2_made_up_value.md              10 letters    13 base forms     2 script forms
manuscript_symbols: provenance/deviations/D3_pair_channel.md               29 letters    54 base forms    12 script forms
manuscript_symbols: provenance/deviations/D4_spin_one_pair.md              21 letters    35 base forms     7 script forms
manuscript_symbols: provenance/timeouts/T1_check_lord_part2.md             10 letters    10 base forms     7 script forms
manuscript_symbols: provenance/timeouts/T2_check_gravity_metrics.md         1 letters     1 base forms     0 script forms
manuscript_symbols: provenance/timeouts/HANDOFF_T1_check_lord_part2.md      4 letters     6 base forms     2 script forms
manuscript_symbols: provenance/timeouts/HANDOFF_T2_check_gravity_metrics.md    1 letters     1 base forms     0 script forms
manuscript_symbols: tables and lists: reports/manuscript/symbols_used.tsv, .txt and reports/symbols/NAME.tsv, .txt
~~~~
<!-- GQ:END -->

## 9. How the document meets the rules of the project

| rule (in brief) | how it is met, or where it is not |
|:--|:--|
| 0: the Wolfram applications of the folder `/Applications`; this computer; no stage longer than 360 seconds | met; the longest programs of this document ran about one minute (the two Wolfram programs `check_pair_spin1.wls` and `pair_bound.wls`) and about 40 seconds (the Python program of the bound pairs) |
| 1: written for first-year Ph.D. students; a provenance file | every term is defined in Section 1 of the document; this file is the provenance |
| 2: nothing invented; no shortcut | **broken once in the first draft, and corrected before the document was committed** (Section 8, first row). Version 1 printed six numbers with two decimals more than were right (Section 8); they are corrected. For version 2 the states with orbital angular momentum were computed by the three programs before a sentence about them was written. In the present version every number is the output of a program printed here or arithmetic that is shown; what is not verified is listed in Section 7 |
| 3: Markdown, LaTeX and PDF versions | the document and this file each exist as `.md`, `.tex` and `.pdf` |
| 4 and 10: complete in itself, no reference to other files | the document defines every symbol it uses and prints every program it quotes; it speaks of "the earlier documents of the project" only to say what it corrects; literature is cited for credit only |
| 5: pushed at once | the programs were pushed when they had run; the document when it was built |
| 8: unique symbols | the new symbols were entered in the registry of the project (its versions 10 and 11) before the document was built; the list of the letters of the document was read against it |
| 9: commented source code, instructions, execution, figures | seven programs in three languages (Rust, Python, Wolfram), each printed with its command and its output; five figures, made by a program |
| not met | item [4] asks for the condensation of the pair that the zeugon binds; the document shows that the pair of the project is not the state that the forces bind most strongly (that is the pair of spin one, or, for a small hard core, a state with orbital angular momentum one), it cannot decide between these two, and it does not work out the condensate of either |
