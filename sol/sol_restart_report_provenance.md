# Provenance of the restart calculation and its publication boundary
Author: PROJECT gq

## 1. Turnover and isolation

The user directed a fresh folder and continuation without a second go-ahead. The selected folder was `build/sol-restart/` inside the project, as a Git worktree on a separate `sol-restart` branch. The recorded starting object was `0007e2f463ce8bc94846ea4f3d7edc10d6b48b9a`. The original branch and its documents were kept in place. No history rewrite, permanent tag, release or journal action was taken.

The handoff instructions were read from Markdown. The rule file, handoff in both formats, first message, and takeover test matched the fingerprints printed in those instructions. The original turnover script passed every test except T9, which reported missing reviewer files for two documents already present on the original branch. A read-only rerun of that script was retained; the restart did not provide review attestations for those documents. The separate branch does not replace the script's original main-branch checks.

The input inventory compares source fingerprints and lengths, checks that the inputs are untracked in both checkouts, and checks that the original checkout ignores them. The prompt revision differed from the archive as the handoff anticipated. The source inventory reports status, not contents. No owner input, extracted source text or download copy was staged. The physics calculations use local Rust, Python and the authorized Wolfram kernel. No packages were installed. The physics documents contain original explanation, not source transcriptions.

## 2. Interim readings

The separate worktree resolves the location change. Open interpretive questions were kept open where stronger readings would require a different calculation. For constant internal transformations, the working group uses the spin cover of the connected Poincare transformations and a separate compact dark factor; XXX denotes the factor of translations and the compact internal group. In the condensate test, singlet means total spin zero. A scalar from contracting the internal pair with an adjoint field is tested separately for gauge invariance. Dark number is chosen as a global symmetry; superfluidity is tested only within the specified pairing and phase calculations. The custody check is for a residual global symmetry that distinguishes neutral and charged vectors, not numerical pole-mass protection. Gravitational effects of each candidate field need their own derivation. The stronger locality, discrete group and mass readings remain possible future requirements.

The eventual requested article title would be "Toward Quantum Gravity". No article, AI disclosure, author-paper bibliography decision, cover letter or submission bundle is represented as finished. The publication gate is that the scientific requirements and independent audit must support the article. This report explicitly retains the unmet tests.

## 3. How the calculations were made

The calculation started with the revised potential and model algebra. The binding and thermal onset used a fixed relative momentum cutoff. Python uses a Legendre quadrature and closed angular average; Rust uses a midpoint radial quadrature and an independent numerical angular average. The condensate program compares auxiliary-field stationarity, quasifree variational stationarity and pairing-only Kohn--Sham eigenvectors. The independent Rust and Wolfram calculations use the same truncation and model, with different radial quadratures. In one projected action the residue comes from differentiating the inverse pole term, the quartic from the subtracted static energy, and the gradient from the free center-of-mass shift. The scalar cosmology now uses Wolfram IDA and the independent pure-Rust CVODE implementation invoked by Python. The numerical cross-check also verifies the source scalars used in the ledger.

For the three-action comparison, the vacuum wave supplies one radial profile. The HS action uses its auxiliary
source; the CJT action uses the inverse pair response and the Legendre-transformed energy at fixed integrated
anomalous density. The KS check calculates the constrained quadratic orbital cost and the static occupation
energy at that same integrated density. All compare after normalizing to the same vacuum pole weight. The
programs refine the amplitude and compare the leading quartic, not the full actions at large density.

The restart ledger uses `39150b2a9afd835a76e791f5e4d68a6d3b21c16e` for the original checks and
`ba06d3b4471b69b1c99120698d08c2cae6cb64b8` for the scalar CVODE and projected-action checks.
The checks were committed before the corresponding report revisions. Claim IDs beginning `SRD-` distinguish this run; their cited execution checks begin `SR-`. The claims gate validates the ledger, source values and their revision before converting Markdown to LaTeX. A gate is mechanical and does not supply an independent reading of the claims.

## 4. Reproduce the calculations and build

Run from the primary checkout on the project computer. The shell script runs each calculation with a deadline
and rejects a Wolfram program without the exact kernel guard. The launcher pins `/Applications/WolframScript.app`
and `/Applications/Wolfram.app`. Differential equations use IDA in Wolfram NDSolve or the owner's pinned pure-Rust
CVODE in the Python stages. RK4 is prohibited. The separate PDF compilation step uses committed evidence.

~~~~
bash sol/reproduce.sh
PYTHONDONTWRITEBYTECODE=1 python3 sol/update_ledger.py
python3 code/python/claims_gate.py sol/sol_restart_report.md
timeout -k 5 340 code/scripts/build_doc.sh sol/sol_restart_report.md
~~~~

The two plots are generated by `sol/figures.wls` from the numerical output. The computed points are in `sol/results/condensate_curve.tsv` and `sol/results/axial_curve.tsv`; the rounded report values are extracted by `sol/summarize.py`. Available execution logs contain verdicts and measured values and can be read with a plain-text viewer.

## 5. Limits

The positive checks are about a static, leading nonrelativistic calculation and its local pole matching, not the fully screened relativistic many-body theory. [[n]]NOT COMPUTED: all-order custodial mass protection, full dynamical matching for the three methods, production and observational viability, and the sourced curved-space problem of the new condensate.[[/n]] The original main-branch turnover failure and those scientific gaps are kept distinct.
