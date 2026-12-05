# Submission information for the manuscript "Toward Quantum Gravity"
Author: PROJECT gq (prepared for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1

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
| form | REVTeX 4.2 with the options `aps,prd,twocolumn,superscriptaddress,nofootinbib,floatfix,longbibliography`; a table of contents; the list of references in the style `apsrev4-2`, already put into the LaTeX file |

## 2. The abstract

The abstract of the manuscript, as one paragraph. Formulas are in LaTeX notation between dollar signs, as the
submission form of the journal accepts them. It is copied here by a program from the manuscript.

<!-- GQ:FILE reports/manuscript/abstract.txt -->
File `reports/manuscript/abstract.txt`:

```
lines    21
bytes    2246
sha256   dedf8927c9f9e1688ffc839f26dc7b75fd8c97b4edff4754c314777afdbca6f4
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
zeugon, attracts the two members of the doublet into pairs of spin zero. Their condensation into a superfluid is
treated by the methods of Hubbard and Stratonovich, of Cornwall, Jackiw and Tomboulis, and of Kohn and Sham, which
agree. We compute the motion of the pair field, the masses given to the gauge bosons, the expanding universe filled
with the superfluid, and static balls with the largest mass $1.24\,M_{\mathrm{Pl}}^3/\mathsf{k}_{\max}^2$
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
sha256   e8a3448479b6a6e67c28ac1363d651e745b128fbfb091718d1d1769f57f71c26
```

~~~~
pages of the PDF                              38   (the line 'Output written on' of the LaTeX log)
sections                                      13   (counted by tex2md.py)
appendices                                     4   (counted by tex2md.py)
displayed equations                          129   (counted by tex2md.py)
figures                                       11   (counted by tex2md.py)
tables                                        11   (counted by tex2md.py)
references                                    52   (the entries \bibcite of the .aux file)
labels compared with the numbers of LaTeX    112   (tex2md.py; all agree, or nothing is written)
numbers put into the text by a program       584   (the rows of reports/manuscript/numbers_used.tsv)
exact checks named in the manuscript         134   (the alias nckexact of numbers_used.tsv)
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
sha256   8c01b714b18b8d5c9022a367e8901ce13ed14103290b361e14bcd94dcfe4904c
```

~~~~
toward_quantum_gravity.tex
    made from: manuscript/toward_quantum_gravity.tex, with the list of references of manuscript/toward_quantum_gravity.bbl put in
    244621 bytes, sha256 660d0ef6c73a9d8d3660e5f6108bfbd06b738ed596cf931055d8290d18b8b44c
fig01.pdf
    made from: figures/ms_first_breaking.pdf (Figure 1)
    24701 bytes, sha256 5ec35a967d8dfbce0ebc1c48466a88d7aab3e0c6f3d3cba547b13fe0f44d93c7
fig02.pdf
    made from: figures/ms_superfluid_potentials.pdf (Figure 2)
    30245 bytes, sha256 a655715dde2a62c6c63c461c8a9fc910c8fd77d6853f38eb8e0c063779ed6d78
fig03.pdf
    made from: figures/ms_amplitude_kernel.pdf (Figure 3)
    20791 bytes, sha256 5d22907f59791dad3e0493b77404fb7f1bb72210a15625c43427513f603b7891
fig04.pdf
    made from: figures/ms_gap_oscillation.pdf (Figure 4)
    41341 bytes, sha256 63a22f6069be837ca85a996d03d64d87ba0d73492ba373c38b9bcfd9436a321f
fig05.pdf
    made from: figures/ms_zeugon_pairing.pdf (Figure 5)
    22870 bytes, sha256 95a4b0fdc832d0bc81c0dcfca481e60a9b173c2a2aa13a775be50ae83f363b7f
fig06.pdf
    made from: figures/ms_flrw_superfluid.pdf (Figure 6)
    19732 bytes, sha256 e5561b69b413f2d505591e4698425bca05e922172bf6d716b9557d4c6df84d9c
fig07.pdf
    made from: figures/ms_mass_radius.pdf (Figure 7)
    27742 bytes, sha256 120e5d53b5e74dcae816d1659aa4266134607fcdd29f19d874c8efd686a4b3b2
fig08.pdf
    made from: figures/ms_ball_profile.pdf (Figure 8)
    21249 bytes, sha256 00b93afd0643e886828f81459c78653c3af879d032c19ffd9ab22002f6ee2a06
fig09.pdf
    made from: figures/ms_dark_energy_w.pdf (Figure 9)
    25665 bytes, sha256 98c68eb5c65e0cef62c996ca64c9a32d22f6009817fe3f04d445c1f7d7ee4e00
fig10.pdf
    made from: figures/ms_w0_wa.pdf (Figure 10)
    27014 bytes, sha256 f2887a39f4015bc38723cbbb44324ab6361a6c732eba3bcbb53633e76fcc0f35
fig11.pdf
    made from: figures/ms_axial_start.pdf (Figure 11)
    24943 bytes, sha256 7f33bc1ce0bc57d9723508f673fafb98ce6b4703713a848372db5161287cd896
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

**One thing to know about these seven files.** They were written before the manuscript. When the manuscript was
written, some letters were changed so that no letter stands for two things (the list is in the file
`MASTER_provenance.pdf`). The six earlier documents still use the old letters in some places, each with its own
definition, so no statement in them is wrong; but a reader who compares them with the manuscript will find, for
example, another letter for a two-component spinor. Bringing them into line is the next piece of work of the project.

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
2. **Complete the affiliation** in the LaTeX file (the line `\affiliation{PROJECT QuantumGravity}`), and the date
   (the line `\date{...}`), in the file of the folder `manuscript/submission/`.
3. **Complete the version of the AI tool** in the section "AI use disclosure" (the words in square brackets).
4. **Decide whether his own published papers are to be listed in the references.** The assistant asked him on 5
   December 2026 and has not searched for them. Until he answers they are not listed.
5. **Decide on the name of the group that the task calls XXX.** The manuscript writes it $G_{\rm XXX}$. It is produced
   by one macro, `\GXXX`, in the preamble of the LaTeX file; changing that one line changes the name everywhere.
6. **Complete the cover letter** (the places in square brackets) and confirm its statements.
7. **Choose the subject headings** (Section 4) and, if he wishes, name referees.
8. **Decide whether the earlier supplementary documents are to be brought into line with the letters of the
   manuscript before the submission** (Section 5).

## 8. What the assistant did not do

It did not log in to the submission server and did not submit. It did not contact the journal. It did not create an
account, a tag or a release. It did not search the internet for papers of the author. It did not open the pages of
the journal that are protected against automated access.
