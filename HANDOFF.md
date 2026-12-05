# Handoff of PROJECT gq: how to continue
Author: PROJECT gq (for Patrick Lee Nash, Ph.D.)
Date: 5 December 2026, version 1

## 1. Where things stand

Repository `https://github.com/once-ere/gq.git`, branch `main`, folder `/Users/nsh/Developer/github/gq` on the computer
M5MAX. Done: the MASTER provenance of symbols (version 1); Lord's study with program checks and the dictionary (item [7]
(i)-(iv)); the task record `TASK_RECORD.md` (read it first: it states the task, the decisions and what must be remembered
about Lord's paper); the dark-sector document `docs/S1_dark_sector.md` (items [1]-[3], first part) and the superfluid
document `docs/S4_superfluid.md` (items [4], [5], first part), each with programs in Rust, Python and Wolfram that agree.
Not done: the rest of item [5] (amplitude-mode kinetic term, gauge-boson masses of the second breaking, time evolution,
derivation of the pairing coupling), items [3] and [6] (dark matter and dark energy), [7](v)-(vi), [8]. Steps 1 and 2 of
Section 2 below are therefore done in their first part; continue with what is listed here as not done.

State of the last two stages (5 December 2026). (a) Dark matter and dark energy: preliminary document
`docs/S6_dark_matter_dark_energy_preliminary.md` with the Rust program `code/rust/eos`; result: the dilute superfluid is a
dark matter candidate, and no viable dark energy candidate was found; the author was asked whether to change the potential
or the group now, with the recommendation to finish the gravity stage first; still to add: Python and Wolfram cross-checks
and a figure of the equation of state. (b) Gravity: `code/wolfram/check_gravity_flrw.wls` (6 exact checks verified: spin
connection, Dirac operator $\gamma^0(\partial_t+\tfrac32H_{\rm FL})+\tfrac1a\gamma^j\partial_j$ in the flat FLRW universe with scale factor $a$ and
Hubble rate $H_{\rm FL}$, spinor curvature coefficient $\tfrac14$); the gravity document itself (covariant derivative with the dark
gauge fields, field equation, square of the Dirac operator, energy-momentum tensors, Friedmann equations with the
superfluid as source, a static example, torsion) is not written yet.

## 2. Next steps, in order

1. Dark-sector document (items [1]-[3]): the dark spinor $\hat\Psi_{\rm ds}$ (a four-component Dirac field that is a doublet of
   dark isospin), the group cg $={\rm SU}(2)_{\rm I}\times{\rm U}(1)_{\rm N}$ and ncg $={\rm ISL}(2,\mathbb C)$, the potential $V_{\rm ds}$ with a mass
   term and a quartic term in the pseudoscalar isovector channel, the first breaking ${\rm SU}(2)_{\rm I}\to{\rm U}(1)_{\rm cust}$ (the
   zeugon is the surviving gauge field), the pairing channel $\hat\Psi^{\mathsf T}_{\rm ds}(\mathsf{Sing}\otimes\mathsf E_{\rm LL}\tau_3)\hat\Psi_{\rm ds}$
   (spin zero, dark-isospin triplet with third component zero), the second breaking of ${\rm U}(1)_{\rm N}$. Here $\mathsf{Sing}$ is the
   antisymmetric Lorentz-invariant $4\times4$ pairing matrix $C_{\rm LL}\gamma^{\rm ch}_{\rm LL}$, $\mathsf E_{\rm LL}=\begin{pmatrix}0&1\\-1&0\end{pmatrix}$ and
   $\tau_3$ the third Pauli matrix on dark isospin. A spin-zero, isospin-singlet pair of one doublet vanishes identically for
   anticommuting fields, so the pair must be an isospin triplet.
2. Condensation by CJT, HS and KS (item [4]); effective Lagrangians and code in Rust, Python and Wolfram (item [5]).
3. Dark matter and dark energy (items [3], [6]).
4. Coupling to gravity, the flat FLRW universe and a static example, torsion (item [7](v)-(vi)).
5. The manuscript and its supplements (item [8]); ask the author about his own papers in the bibliography.
6. After each step: add new symbols to `docs/MASTER_provenance.md` (raise its version), rebuild, commit, push.

## 3. Commands

```
code/scripts/build_doc.sh docs/NAME.md          # .md -> .tex -> .pdf (latexmk, 360 s limit)
code/scripts/wolfram_run.sh code/wolfram/FILE.wls   # the ONLY way to start a Wolfram program (never the bare command wolframscript)
cd code/rust/CRATE && cargo run --release        # each crate has its own [workspace] section
python3 code/python/audit_symbols.py             # symbol audit (needs build/ extracts)
git add ... && git commit && git push origin main
```

## 4. Quirks of this computer

1. `sed` is GNU sed (`sed -i 's/a/b/' file`, not `sed -i ''`); `stat` is GNU stat (`stat -c %s`).
2. A Wolfram kernel can ignore the plain stop signal: always use `timeout -k 10 360`.
3. A broken `Cargo.toml` lies in the folder above the repository; every crate therefore declares `[workspace]`.
4. `*.log` files are ignored by git; results are committed as `.tsv` tables.
5. The converter `code/python/md2tex.py` accepts only ASCII outside mathematics (plus a short list of characters);
   headings carry their numbers by hand.
6. A safety check of the assistant rejects some shell heredocs; edit files with the editor instead.

## 5. Working plan of 5 December 2026, and results derived by hand that no program has verified yet

**5.0 THE FIRST THING TO KNOW (instruction of the owner of the computer, 5 December 2026).** The computer holds another
copy of the Wolfram application, in the Documents folder of the home folder. It is not licensed and it is off limits:
it must NEVER be started, read, listed or probed, for any reason. The plain command `wolframscript` starts exactly that
copy, because without the name of a kernel it chooses one by itself. Therefore: (i) never type the bare command
`wolframscript`; start every Wolfram program with `code/scripts/wolfram_run.sh`, which names
`/Applications/WolframScript.app` and `/Applications/Wolfram.app` by their full paths; (ii) run
`code/scripts/check_wolfram_lock.sh` after any change of a script (`run_all.sh` does it first and runs nothing if it
fails); (iii) never write a "#!" first line into a Wolfram program; (iv) stay inside the folder of the project: no
listing, reading or searching of any other folder of the computer without the owner's explicit permission.

**5.1 Compliance with the hard rules (found on re-reading them).** (a) Rule 0: until 5 December 01:08 UTC the Wolfram
programs ran with the program `wolframscript` of `/Applications/WolframScript.app` (correct) but on the kernel of that
other copy (not `/Applications/Wolfram.app`). Every Wolfram program is now run by `code/scripts/wolfram_run.sh` and checks
its kernel; all programs were run again on the licensed kernel with identical results; the deviation and the complete
list of what the assistant did are recorded in a provenance note of their own. (b) Rules 1 and 3: every document needs
its own provenance file (.md, .tex, .pdf) beside it; these are to be generated from the execution records (a script that
runs every program and stores command, time, exit code, output) and must contain the complete source code and output.
(c) Rules 4 and 10: sentences that send the reader to another document are to be removed from every document, and the
needed statement written out in place.

**5.2 Conventions for gravity.** Signature $(+,-,-,-)$. Affine connection $\Gamma^\rho{}_{\mu\nu}$ with $\nu$ the derivative index;
torsion $\mathcal T^\rho{}_{\mu\nu}=\Gamma^\rho{}_{\mu\nu}-\Gamma^\rho{}_{\nu\mu}$. Curvature in the convention of Landau and Lifshitz (the same formula as
Misner, Thorne and Wheeler): $R^\rho{}_{\sigma\mu\nu}=\partial_\mu\Gamma^\rho{}_{\sigma\nu}-\partial_\nu\Gamma^\rho{}_{\sigma\mu}+\Gamma^\rho{}_{\lambda\mu}\Gamma^\lambda{}_{\sigma\nu}-\Gamma^\rho{}_{\lambda\nu}\Gamma^\lambda{}_{\sigma\mu}$
(for a symmetric connection), $R_{\sigma\nu}=R^\rho{}_{\sigma\rho\nu}$; Einstein's equations $R_{\mu\nu}-\tfrac12g_{\mu\nu}R=\kappa_{\rm E}T_{\mu\nu}$ with
$\kappa_{\rm E}=8\pi G_{\rm Newton}$; action $-\frac{1}{2\kappa_{\rm E}}\int\sqrt{-g}\,R$ plus matter. Flat FLRW: $R=-6(\ddot a/a+\dot a^2/a^2)$, $3H^2=\kappa_{\rm E}\rho$
(checked by `check_gravity_flrw.wls`). Tetrad postulate $\partial_\mu\mathfrak e^I{}_\nu+\omega^I{}_{J\mu}\mathfrak e^J{}_\nu-\Gamma^\lambda{}_{\nu\mu}\mathfrak e^I{}_\lambda=0$; spinor derivative
$\partial_\mu+\tfrac18\omega_{IJ\mu}[\gamma^I,\gamma^J]$; in flat FLRW the Dirac operator is $\gamma^0(\partial_t+\tfrac32H)+\tfrac1a\gamma^j\partial_j$ (checked).

**5.3 Torsion (hand derivation, to be verified).** In the Einstein-Cartan theory the torsion is fixed algebraically by the
axial current $J_5^\mu=\bar\Psi\gamma^\mu\gamma^{\rm ch}\Psi$ of the dark spinor, and eliminating it leaves the contact term
$-\tfrac{3}{16}\kappa_{\rm E}J_5^\mu J_{5\mu}$ in the Lagrangian (Hehl and Datta 1971; coefficient and sign to be re-derived by program).
In the vacuum after the first breaking the equal-point propagator is $I_1(m_{\rm ds}-i\gamma^{\rm ch}\tau_3\upsilon_\star)$ with
$I_1=\int\frac{d^4k}{(2\pi)^4}\frac{1}{k^2+m_\star^2}=\frac{1}{8G_{\rm P}}$ (gap equation), and Wick's theorem gives
$\langle J_5^\mu J_{5\mu}\rangle=32\,m_\star^2I_1^2>0$, hence a constant, positive vacuum energy density
$\rho_{\rm tors}=\tfrac{3}{16}\kappa_{\rm E}\cdot32m_\star^2I_1^2=\tfrac{3}{32}\kappa_{\rm E}m_\star^2/G_{\rm P}^2$ with equation of state $-1$: a dark energy
candidate. For the benchmark it is $1.91\times10^{-5}\kappa_{\rm E}\mathsf k_{\max}^6$; it equals the observed $(2.24\ {\rm meV})^4$ for
$\mathsf k_{\max}\approx140$ MeV. Caveat to state: the much larger energies of order $\mathsf k_{\max}^4$ must cancel (cosmological constant
problem). In the non-relativistic limit the same contact term between a member $(+)$ and a member $(-)$ is
$-\tfrac38\kappa_{\rm E}\,\vec\sigma_+\cdot\vec\sigma_-\,\delta^3(\vec r)$: repulsive ($+\tfrac98\kappa_{\rm E}\delta^3$) in the spin-zero pair, so torsion opposes the
pairing, with a strength smaller than the zeugon's by the factor $(\mathsf k_{\max}/M_{\rm Pl})^2$.

**5.4 Plan of the gravity programs.** (i) Wolfram, exact: covariance of the full covariant derivative; square of the
Dirac operator; elimination of torsion; the trace identity behind $32m_\star^2I_1^2$. (ii) FLRW with the superfluid: at zero
temperature $n_{\rm N}a^3$ is constant, so $a(\mu_{\rm N})$ is algebraic and $t(a)=\int da/(aH)$ is a quadrature: no differential
equation solver is needed. (iii) Static example: a ball of the superfluid in hydrostatic equilibrium; with the variable
$\mu_{\rm N}$ the equations are $d\mu_{\rm N}/dr=-\mu_{\rm N}G_{\rm Newton}(m+4\pi r^3P_{\rm E})/(r(r-2G_{\rm Newton}m))$, $dm/dr=4\pi r^2\rho_{\rm E}$; in units
$r=\hat r/(\sqrt{G_{\rm Newton}}\mathsf k_{\max}^2)$, $m=\hat m/(G_{\rm Newton}^{3/2}\mathsf k_{\max}^2)$ they contain no parameter. The author's earlier
instructions ask for the SUNDIALS integrators (IDA in Wolfram's NDSolve), never a fourth-order Runge-Kutta method.
