# Submission information for the manuscript "Toward Quantum Gravity"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 6

## 0. What this file is

This file collects what the author, Patrick Lee Nash, Ph.D., needs at hand when he submits the manuscript "Toward
Quantum Gravity" to the journal Physical Review D: the title and the abstract in the form that a submission form
takes, subject headings that the assistant suggests, the list of the files to upload, the two statements that the
journal asks for, and a list of what remains for the author to do. It was written by the assistant of PROJECT gq, an
artificial-intelligence model.

**The assistant has not logged in to any server of the journal and has not submitted anything. The author does that
himself.** The postal address and the e-mail address of the author are not written in this file, by his instruction.

Three blocks of this file (the abstract, the counts, the table of the files) are not typed by hand: a program copies
them into this file from files that the programs of the manuscript write, each time the file is built.

## 1. Journal, kind of article, title, author

| item | value |
|:--|:--|
| journal | Physical Review D |
| kind of article | Regular Article |
| title | Toward Quantum Gravity |
| author | Patrick Lee Nash, Ph.D. (the only author) |
| affiliation | the manuscript carries the placeholder "PROJECT QuantumGravity"; the author replaces it by his affiliation in the line `\affiliation{...}` of the LaTeX file |
| form | REVTeX 4.2 with the options `aps`, `prd`, `twocolumn`, `superscriptaddress`, `nofootinbib`, `floatfix`, `longbibliography`; a table of contents; the list of references in the style `apsrev4-2`, already put into the LaTeX file |

## 2. The abstract

The abstract of the manuscript, as one paragraph. Formulas are in LaTeX notation between dollar signs, as the
submission form of the journal accepts them. It is copied here by a program from the manuscript.

<!-- GQ:FILE reports/manuscript/abstract.txt -->
File `reports/manuscript/abstract.txt`:

```
lines    25
bytes    2716
sha256   f4ac9fea8e11cb9477f2205d743b68314a30b8fcfaf86b6235fd6adf7d84f614
```

~~~~
We ask how far a quantized fermion field, the gauge principle and the condensates of that field carry toward a quantum
theory that contains gravitation, in a setting small enough for every statement to be checked by a computer program.
Flat space-time is the space M31 of the Hermitian bi-quaternions. Its Lorentz group $\mathrm{SL}(2,\mathbb{C})$ is the
group of the unit bi-quaternions, which lies inside the Moufang loop of the unit bi-octonions, the Lorentz super-loop;
the eight remaining directions of that loop turn as an isospin doublet of spinors. The hypothesis that these
directions are realized as an isodoublet of anticommuting Dirac fields defines the dark spinor, a field without
charges of the Standard Model. Its gauge group is
$\mathrm{SL}(2,\mathbb{C})\ltimes[\mathbb{R}^{3,1}\times\mathrm{SU}(2)_{\mathrm{I}}\times\mathrm{U}(1)_{\mathrm{N}}]$.
Making $\mathrm{SL}(2,\mathbb{C})$ local reproduces E. A. Lord's gauge derivation of general relativity; ten of its
printed relations are corrected here by exact computer algebra. With a Lagrangian the theory is that of Einstein and
Cartan, and torsion leaves the contact term
$+\tfrac{3}{16}\kappa_{\mathrm{E}}\,\mathcal{J}_{\mathrm{ax}}^{I}\,\mathcal{J}_{\mathrm{ax}\,I}$. A quartic
self-interaction breaks $\mathrm{SU}(2)_{\mathrm{I}}$ to a custodial $\mathrm{U}(1)$ whose massless gauge boson, the
zeugon, attracts the two members of the doublet and binds them. The condensation of their pairs of spin zero into a
superfluid is treated, in a model with one pairing coupling, by the methods of Hubbard and Stratonovich, of Cornwall,
Jackiw and Tomboulis, and of Kohn and Sham, which agree. The forces of the model between two dark spinors are
computed. They do not select the pair of spin zero: for slow particles a pair of spin one is bound more strongly, at
short distance a tensor force of the heavy gauge bosons makes the lowest state depend on the cutoff, and at the
density of our benchmark the self-interaction favours pairs of like members. That the pair of spin zero condenses is
an assumption. We compute the motion of the pair field, the masses given to the gauge bosons, the expanding universe
filled with the superfluid, and static balls with the largest mass $1.24\,M_{\mathrm{Pl}}^3/\mathsf{k}_{\max}^2$
($\mathsf{k}_{\max}$: the momentum cutoff). All vacuum energies of the first potential are negative. A second
potential has a light axial mode of twice the mass parameter of the dark spinor; for a cutoff near the Planck mass it
acts as thawing dark energy, compatible with the surveys of 2026 at stated costs. The gravitational field itself is
not quantized here; what is classical and what is quantum is stated for every result.
~~~~
<!-- GQ:END -->

## 3. The counts of the manuscript

Written by the program that makes the Markdown form of the manuscript, at the last build.

<!-- GQ:FILE reports/manuscript/build_summary.txt -->
File `reports/manuscript/build_summary.txt`:

```
lines    10
bytes    850
sha256   1ca939c97d8d69cffc3c3e9c000f9a65e0e69a234ca077c366d99f0871022949
```

~~~~
pages of the PDF                              43   (the line 'Output written on' of the LaTeX log)
sections                                      13   (counted by tex2md.py)
appendices                                     4   (counted by tex2md.py)
displayed equations                          136   (counted by tex2md.py)
figures                                       13   (counted by tex2md.py)
tables                                        13   (counted by tex2md.py)
references                                    63   (the entries \bibcite of the .aux file)
labels compared with the numbers of LaTeX    122   (tex2md.py; all agree, or nothing is written)
numbers put into the text by a program       658   (the rows of reports/manuscript/numbers_used.tsv)
exact checks named in the manuscript         164   (the alias nckexact of numbers_used.tsv)
~~~~
<!-- GQ:END -->

## 4. Subject headings (PhySH) that the assistant suggests

PhySH is the list of subject headings of the American Physical Society; the submission form asks the author to choose
a few of them. Each heading below was found in that list, on its public site, on 5 December 2026, under the heading
given in the second column. The choice is a suggestion; the author decides.

| suggested heading | where it stands in the list | why |
|:--|:--|:--|
| Quantum gravity | Research Areas, Gravitation | the question of the paper |
| Alternative gravity theories | Research Areas, Gravitation | the theory of Einstein and Cartan with torsion, and its contact interaction |
| General relativity formalism | Research Areas, Gravitation, General relativity | gravitation as a gauge theory of the local Lorentz group; tetrad and spin connection |
| Gauge theories | Research Areas, Quantum field theory | the gauge group of the dark spinor |
| Spontaneous symmetry breaking | Research Areas, Quantum field theory | the two symmetry breakings |
| Dynamical symmetry breaking models | Research Areas, Hypothetical particle physics models | the first breaking is produced by a four-fermion interaction |
| Dark matter | Research Areas, Cosmology | the candidates examined |
| Dark energy | Research Areas, Cosmology | the axial mode as thawing dark energy |
| Superfluidity | Research Areas | the condensate of pairs of spin zero |

Disciplines of the list that fit: "Gravitation, Cosmology & Astrophysics" and "Particles & Fields".

## 5. The files to upload

**The manuscript.** The folder `manuscript/submission/` of the repository holds the LaTeX file and the eleven figure
files, with simple names and without subfolders. The list of references is already inside the LaTeX file, so that no
file of BibTeX is needed. The folder was compiled by itself after it was made, with the same number of pages as the
manuscript. The table is written by the program that makes the folder.

<!-- GQ:FILE reports/manuscript/submission_files.txt -->
File `reports/manuscript/submission_files.txt`:

```
lines    42
bytes    2252
sha256   404fce70265024b08e593cbcecc2429e6a694165247c7a9fc5e01021e56d7f0f
```

~~~~
toward_quantum_gravity.tex
    made from: manuscript/toward_quantum_gravity.tex, with the list of references of manuscript/toward_quantum_gravity.bbl put in
    283010 bytes, sha256 97246729ca3cf9ecb3751c61c98b05c56d2be5a2c51f9bd5537a88ec6bb7a211
fig01.pdf
    made from: figures/ms_first_breaking.pdf (Figure 1)
    24701 bytes, sha256 9b2fc669cf27891ffc24bebb9166ad020b9d24e2e0f720010bc053ddbe02c0bc
fig02.pdf
    made from: figures/ms_pair_spin.pdf (Figure 2)
    21612 bytes, sha256 f0d8f428e2f5011d3e061c0212bee952d85b8b1cb080e04f8f2d16bf0a63ea38
fig03.pdf
    made from: figures/ms_pair_orbital.pdf (Figure 3)
    26860 bytes, sha256 0b46a7bbd876e1311d7455ca6d3ba4f98563b26fff52862be6720c4c47d6096e
fig04.pdf
    made from: figures/ms_superfluid_potentials.pdf (Figure 4)
    30245 bytes, sha256 b5f8ffdd2c3f15ffdb749ef37259c1d3b6f91888ce5f5e7ea69e81705d78681d
fig05.pdf
    made from: figures/ms_amplitude_kernel.pdf (Figure 5)
    20791 bytes, sha256 db4ac4c9d00f3435012d54dcdf643c36aa82b67a3ce97fdac8ee657ac80948ec
fig06.pdf
    made from: figures/ms_gap_oscillation.pdf (Figure 6)
    41341 bytes, sha256 3b438de36b8c6d64371b0e404564a9b2b40df7cda5a01794c510947e4da6604b
fig07.pdf
    made from: figures/ms_zeugon_pairing.pdf (Figure 7)
    22870 bytes, sha256 1eff4178a5d3be75eb0538df45a7b84c6a7bdd350cccafc7fb2099b785abfb3a
fig08.pdf
    made from: figures/ms_flrw_superfluid.pdf (Figure 8)
    19732 bytes, sha256 034141f61adf4d942b600b33aaa009b92357e2da29c577ea805633cc890bc6e1
fig09.pdf
    made from: figures/ms_mass_radius.pdf (Figure 9)
    27742 bytes, sha256 7971de15e87c2e8cb002f5a3fb624b680ea65903eff6c6b6fd3d75ba9f03cf65
fig10.pdf
    made from: figures/ms_ball_profile.pdf (Figure 10)
    21249 bytes, sha256 35573dd8abe3c3ed96206b2aa11239120f59494edcb8c9eeaafbee07584fa829
fig11.pdf
    made from: figures/ms_dark_energy_w.pdf (Figure 11)
    25665 bytes, sha256 29813c2ca5731eba50e9a41fa0780f5a2622ed346e546d75c10c27651ebc5a30
fig12.pdf
    made from: figures/ms_w0_wa.pdf (Figure 12)
    27014 bytes, sha256 9854e2bfe8b77ff7bc6777558f5cc070ab0eea2474b095c99be47ebb3b139d53
fig13.pdf
    made from: figures/ms_axial_start.pdf (Figure 13)
    24943 bytes, sha256 3d346db20b790d189a8310b541983c43355bbd8cc4f6a26a975d0d833dc439b1
~~~~
<!-- GQ:END -->

**The Supplemental Material.** The manuscript announces it in its reference list with the sentence that the journal
prescribes ("See Supplemental Material at [URL will be inserted by publisher] for ..."). The assistant suggests these
eight PDF files of the folder `docs/` of the repository:

| file | what it is |
|:--|:--|
| `S1_dark_sector.pdf` | the dark spinor, its gauge group, its potential, the first symmetry breaking, the zeugon and the pair of spin zero |
| `S4_superfluid.pdf` | the superfluid of pairs by the three methods |
| `S5_superfluid_modes.pdf` | the motion of the pair field, the amplitude mode, the gauge bosons in the superfluid, the strength of the pairing |
| `S6_dark_matter_dark_energy.pdf` | every field of the model as a candidate for dark matter and dark energy; the second potential and its axial mode |
| `S7_Lord_gauge_theory.pdf` | Lord's paper equation by equation, with the corrections |
| `S8_gravity.pdf` | the coupling to gravitation, torsion, the expanding universe, the balls |
| `S9_pair_bound_state.pdf` | two slow dark spinors held together by the zeugon: the bound pairs of spin zero and of spin one, the states with orbital angular momentum, and the regime of low density |
| `MASTER_provenance.pdf` | every symbol of the project and its one meaning |

Each of the first seven has a record of how it was made (the files `..._provenance.pdf` of the same folder; they are
long, because each prints every program and its complete output). They can be uploaded too, or left in the
repository, which the Data Availability statement names.

**The letters in these eight files.** Six of the documents were written before the manuscript, and when the manuscript
was written some letters were changed so that no letter stands for two things. Those six documents have since been
brought into line: each uses the letters of the manuscript, and each has a note of its new version that says what was
changed (no statement and no number changed by that). The document on the bound pairs was written after the
manuscript, with the letters of the registry. A reader who compares the documents with the manuscript finds the same
letter for the same object. The eighth file is the registry of these letters.

**The references of these documents (a point that version 5 named as open; closed in version 6).** When the first six
documents were chosen, nine references were added to the manuscript, because the journal asks that every reference
cited in the Supplemental Material be in the reference list of the article. The document on the bound pairs was
written later, and version 5 of this file said that its eleven references (the papers of Schroedinger, Numerov,
Johnson, Ritz, Rarita and Schwinger, Leggett (two), Nozieres and Schmitt-Rink, Comte and Nozieres, Balian and
Werthamer, and the book of Landau and Lifshitz on quantum mechanics) were not yet in the list. They now are: each
was compared with a record, as the other references were, and is cited in the manuscript where it belongs. The
manuscript has 63 references. For one of the eleven (Comte and Nozieres) the search found only a citation in a
later article; the author may wish to check it.

**The cover letter.** The text of Section 1 of the file `manuscript/cover_letter.pdf`, after the author has completed
it.

## 6. The two statements that the journal asks for

**Data availability.** The manuscript ends with the statement: "The data that support the findings of this article
are openly available in a public repository", followed by the address `https://github.com/once-ere/gq` and a
reference. In the submission form the author chooses the template for data that are openly available. The repository
is public; the assistant checked on 5 December 2026 that its address answers without a login. The author may wish to
give the version of the repository that belongs to the submitted manuscript a permanent mark (a tag or a release)
before he submits; the assistant has not created one.

**AI use disclosure.** The policy of the journals of the American Physical Society, in the form announced on 17 June
2026, asks authors to disclose substantive use of AI tools in the paper, with the name and the version of the tool,
how it assisted, how it was directed, and how its output was verified; an AI tool cannot be an author, and the author
is responsible for the content. (The assistant read this in summaries given by a search tool; the pages of the
journal could not be opened by the assistant. The author should read the policy himself.) The manuscript therefore
has a section "AI use disclosure" after the Data Availability statement. It says that the text, the programs and the
Supplemental Material were drafted by the assistant Claude, made by Anthropic, under the written direction of the
author, how the output was verified, and that the author has reviewed the article and is responsible for its content.
The author completes the version of the tool, and changes the section as he sees fit.

## 7. What remains for the author to do before he submits

1. **Read and review everything.** The manuscript states that he has reviewed it and is responsible for it. That
   sentence becomes true only when he has done so.
2. **Complete the affiliation** in the LaTeX file (the line that begins with `\affiliation` and contains the words PROJECT QuantumGravity), and the date
   (the line `\date{...}`), in the file of the folder `manuscript/submission/`.
3. **Complete the version of the AI tool** in the section "AI use disclosure" (the words in square brackets).
4. **Decide whether his own published papers are to be listed in the references.** The assistant asked him on 5
   December 2026 and has not searched for them. Until he answers they are not listed.
5. **Decide on the name of the group that the task calls XXX.** The manuscript writes it $G_{\rm XXX}$. It is produced
   by one macro, `\GXXX`, in the preamble of the LaTeX file; changing that one line changes the name everywhere.
6. **Complete the cover letter** (the places in square brackets) and confirm its statements.
7. **Choose the subject headings** (Section 4) and, if he wishes, name referees.
8. (Nothing to decide any more: the earlier supplementary documents have been brought into line with the letters of
   the manuscript, Section 5.)
9. **Decide what the paper should say about the pair that condenses** (added in version 3, rewritten in version 4).
   On 5 December 2026 the assistant found that a sentence of the manuscript about the forces between two dark
   spinors was false, and corrected it: the self-interaction of the dark spinor acts in the pair channels, and at
   the density of the benchmark it favours pairs of two like members over the pair of the two unlike members on
   which the superfluid of the paper is built. In that correction it wrote that at low density the forces of the
   model produce the pair of the paper. That was false as well, and it was corrected on the same day: the pair of
   the paper has spin zero, and at low density the forces bind a pair of spin one of the same two members more
   strongly. The manuscript now says that the forces of the model, as far as they are computed, do not select the
   pair of spin zero in either regime, and that its condensation is an assumption. The author may accept this; or
   have the condensate of pairs of spin one worked out and put in the place of the superfluid of the paper; or have
   the model changed so that its forces favour the pair of spin zero. The assistant has not decided this. It should
   be settled before the paper is submitted, because the abstract and the conclusions depend on it. Added in
   version 5: the states of two slow dark spinors with orbital angular momentum were computed as well. For a hard
   core that stands for the cutoff and is smaller than about 1.4 cutoff lengths, a state of spin one with orbital
   angular momentum one lies below the pair of spin one, with a binding energy of the order of the mass, where the
   equations for slow particles no longer describe the model. The manuscript now says that it cannot name the
   lowest state of two dark spinors, and that this is decided by the forces at the cutoff. The second of the three
   ways above therefore needs a further computation first (the two-body problem with the momentum cutoff of the
   model), which the assistant does next.

## 8. What the assistant did not do

It did not log in to the submission server and did not submit. It did not contact the journal. It did not create an
account, a tag or a release. It did not search the internet for papers of the author. It did not open the pages of
the journal that are protected against automated access.
