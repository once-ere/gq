# Submission information for the manuscript "Toward Quantum Gravity"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 3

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
lines    24
bytes    2559
sha256   ead1e6a603c7e9cdac576ad0481f05e1361f617d56a5ac64928e23e42fbd6671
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
zeugon, attracts the two members of the doublet; for slow particles it is the force that selects their pair of spin
zero. The condensation of such pairs into a superfluid is treated, in a model with one pairing coupling, by the
methods of Hubbard and Stratonovich, of Cornwall, Jackiw and Tomboulis, and of Kohn and Sham, which agree. The forces
of the model in the pair channels are computed; at the density of our benchmark the self-interaction itself favours
pairs of like members, and the pair of the two unlike members is there an assumption. We compute the motion of the
pair field, the masses given to the gauge bosons, the expanding universe filled with the superfluid, and static balls
with the largest mass $1.24\,M_{\mathrm{Pl}}^3/\mathsf{k}_{\max}^2$ ($\mathsf{k}_{\max}$: the momentum cutoff). All
vacuum energies of the first potential are negative. A second potential has a light axial mode of twice the mass
parameter of the dark spinor; for a cutoff near the Planck mass it acts as thawing dark energy, compatible with the
surveys of 2026 at stated costs. The gravitational field itself is not quantized here; what is classical and what is
quantum is stated for every result.
~~~~
<!-- GQ:END -->

## 3. The counts of the manuscript

Written by the program that makes the Markdown form of the manuscript, at the last build.

<!-- GQ:FILE reports/manuscript/build_summary.txt -->
File `reports/manuscript/build_summary.txt`:

```
lines    10
bytes    850
sha256   cb51a2b636c112c7b015c7ce4670ef98241a2332567d89e623f9d7d90f6f2de0
```

~~~~
pages of the PDF                              40   (the line 'Output written on' of the LaTeX log)
sections                                      13   (counted by tex2md.py)
appendices                                     4   (counted by tex2md.py)
displayed equations                          134   (counted by tex2md.py)
figures                                       11   (counted by tex2md.py)
tables                                        12   (counted by tex2md.py)
references                                    52   (the entries \bibcite of the .aux file)
labels compared with the numbers of LaTeX    116   (tex2md.py; all agree, or nothing is written)
numbers put into the text by a program       603   (the rows of reports/manuscript/numbers_used.tsv)
exact checks named in the manuscript         143   (the alias nckexact of numbers_used.tsv)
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
lines    36
bytes    1947
sha256   3202c7836253daff38611ecf8a4e34c5d65b21a716973ed3cc983379abddfef1
```

~~~~
toward_quantum_gravity.tex
    made from: manuscript/toward_quantum_gravity.tex, with the list of references of manuscript/toward_quantum_gravity.bbl put in
    258578 bytes, sha256 fbf15a5cfb8d9ee6f857e7c7d35a1a0740b5c4c8c8667c51581192d1a5ae6899
fig01.pdf
    made from: figures/ms_first_breaking.pdf (Figure 1)
    24701 bytes, sha256 4cbc077fcbda4e859cc8a7ed453a28f00ac284e9a73c7c53ee2eda4dfccb6cae
fig02.pdf
    made from: figures/ms_superfluid_potentials.pdf (Figure 2)
    30245 bytes, sha256 019563575e7b329a807e4a9de916d44b29073a6d0b1150e31cf4081d0479fc5f
fig03.pdf
    made from: figures/ms_amplitude_kernel.pdf (Figure 3)
    20791 bytes, sha256 502b2f8ddf4be5a595ab7104efcfff976c397cec6f180055b024a74658efd788
fig04.pdf
    made from: figures/ms_gap_oscillation.pdf (Figure 4)
    41341 bytes, sha256 737d881307c006491987d2b7e3033730e39d61f61050607165fd8d7803065833
fig05.pdf
    made from: figures/ms_zeugon_pairing.pdf (Figure 5)
    22870 bytes, sha256 b7b14b3470d0900cf1a3e5544f56e2b3cce0d6259547be1e6cbd5740fd81af39
fig06.pdf
    made from: figures/ms_flrw_superfluid.pdf (Figure 6)
    19732 bytes, sha256 a5135c6c5eef17a97cb82c8e2c92598e5b2e183cdc641d8f46e7654890bd9338
fig07.pdf
    made from: figures/ms_mass_radius.pdf (Figure 7)
    27742 bytes, sha256 149dd3ff8ea5779079e30865a1ec586a210a3493ce1631b716c5c933ba1ab564
fig08.pdf
    made from: figures/ms_ball_profile.pdf (Figure 8)
    21249 bytes, sha256 ed67c18f831d0c59acd55ae534658c8312f1aa31ebdafa0db39dcb37a42bd8c5
fig09.pdf
    made from: figures/ms_dark_energy_w.pdf (Figure 9)
    25665 bytes, sha256 c2f9ec1e5ffeec6d0f64882f8fa60ba725f3581240d4728af1a5d7d11b69ebb6
fig10.pdf
    made from: figures/ms_w0_wa.pdf (Figure 10)
    27014 bytes, sha256 eda27fd3de8f31acbfd7f8a49e68b110df289b895ff4831e877e05b28af6869a
fig11.pdf
    made from: figures/ms_axial_start.pdf (Figure 11)
    24943 bytes, sha256 1e2a90d39b34477735636eda4c0091b4df472c04431882b0483e1ea2f1361282
~~~~
<!-- GQ:END -->

**The Supplemental Material.** The manuscript announces it in its reference list with the sentence that the journal
prescribes ("See Supplemental Material at [URL will be inserted by publisher] for ..."). The assistant suggests these
seven PDF files of the folder `docs/` of the repository:

| file | what it is |
|:--|:--|
| `S1_dark_sector.pdf` | the dark spinor, its gauge group, its potential, the first symmetry breaking, the zeugon and the pair of spin zero |
| `S4_superfluid.pdf` | the superfluid of pairs by the three methods |
| `S5_superfluid_modes.pdf` | the motion of the pair field, the amplitude mode, the gauge bosons in the superfluid, the strength of the pairing |
| `S6_dark_matter_dark_energy.pdf` | every field of the model as a candidate for dark matter and dark energy; the second potential and its axial mode |
| `S7_Lord_gauge_theory.pdf` | Lord's paper equation by equation, with the corrections |
| `S8_gravity.pdf` | the coupling to gravitation, torsion, the expanding universe, the balls |
| `MASTER_provenance.pdf` | every symbol of the project and its one meaning |

Each of the first six has a record of how it was made (the files `..._provenance.pdf` of the same folder; they are
long, because each prints every program and its complete output). They can be uploaded too, or left in the
repository, which the Data Availability statement names.

**The letters in these seven files.** The six documents were written before the manuscript, and when the manuscript
was written some letters were changed so that no letter stands for two things. The six documents have since been
brought into line: each uses the letters of the manuscript, and each has a note of its new version that says what was
changed (no statement and no number changed). A reader who compares them with the manuscript finds the same letter
for the same object. The seventh file is the registry of these letters.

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
9. **Decide what the paper should say about the pair that condenses** (added in version 3). On 5 December 2026 the
   assistant found that a sentence of the manuscript about the forces between two dark spinors was false, and
   corrected it: the self-interaction of the dark spinor acts in the pair channels, and at the density of the
   benchmark it favours pairs of two like members over the pair of the two unlike members on which the superfluid of
   the paper is built. The manuscript now says that this pair is an assumption at that density and is what the forces
   of the model produce at low density. The author may accept this, or have the superfluid computed at low density,
   or have the self-interaction changed; the assistant has not decided this. It should be settled before the paper
   is submitted.

## 8. What the assistant did not do

It did not log in to the submission server and did not submit. It did not contact the journal. It did not create an
account, a tag or a release. It did not search the internet for papers of the author. It did not open the pages of
the journal that are protected against automated access.
