(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_gravity_flrw.wls -- PROJECT gq, item [7](v), first step: the spinor
   connection of the dark spinor in the spatially flat
   Friedmann-Lemaitre-Robertson-Walker (FLRW) universe, checked symbolically.

   SYMBOLS (MASTER provenance of gq).  Coordinates x^mu = (t, x1, x2, x3);
   metric g_{mu nu} = diag(1, -a^2, -a^2, -a^2) with the scale factor a = a_FL(t);
   Hubble rate H_FL = a'/a; tetrad e^I_mu = diag(1, a, a, a) (fraktur e of gq),
   g_{mu nu} = eta_{IJ} e^I_mu e^J_nu, eta = diag(1,-1,-1,-1);
   Christoffel symbol Gamma^l_{mu nu} of g (zero torsion in this check);
   spin connection omega^I_{J mu} from the tetrad postulate
       d_mu e^I_nu + omega^I_{J mu} e^J_nu - Gamma^l_{nu mu} e^I_l = 0;
   spinor connection Omega_mu = (1/8) omega_{IJ mu} [gamma^I, gamma^J], D_mu psi = d_mu psi + Omega_mu psi;
   gamma^I: the chiral Dirac matrices gamma^mu_LL of gq.
   CHECKS
     G1  omega_{IJ mu} is antisymmetric in I, J (metric compatibility).
     G2  the Dirac matrices are covariantly constant:
         [Omega_mu, gamma^K] + omega^K_{J mu} gamma^J = 0.
     G3  Omega_t = 0 and Omega_j = (a'/2) gamma^0 gamma^j (j = 1,2,3).  (A first version of this check stated gamma^j gamma^0, the opposite order, and failed; the order here is the correct one.)
     G4  the Dirac operator: gamma^I e_I^mu (d_mu + Omega_mu) = gamma^0 (d_t + (3/2) H_FL) + (1/a) gamma^j d_j.
     G5  the curvature of the spinor connection,
         d_mu Omega_nu - d_nu Omega_mu + [Omega_mu, Omega_nu] = (1/4) Rs_{mu nu IJ} (1/2)[gamma^I, gamma^J],
         where Rs_{mu nu}^{IJ} = d_mu omega^{IJ}_nu - d_nu omega^{IJ}_mu + omega^I_{K mu} omega^{KJ}_nu - omega^I_{K nu} omega^{KJ}_mu
         is the curvature of the spin connection: the coefficient is 1/4.  (Lord's equation (4.48), the same
         statement for his connection, is printed with the coefficient 1/2.)
     G6  Rs contracted to the scalar curvature gives |R| = 6 (a''/a + H_FL^2), the FLRW value.
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_gravity_flrw.wls   (from the top folder of the repository)
   OUTPUT: reports/gravity/flrw_wolfram.tsv (id, what, verdict)
   =========================================================================== *)
results = {};
record[id_, what_, ok_] := (AppendTo[results, {id, what, If[TrueQ[ok], "verified", "FAILS"]}]; Print[StringPadRight[id, 4], If[TrueQ[ok], "verified  ", "FAILS     "], what]);
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
X = {t, x1, x2, x3}; eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];   (* gamma^I *)
e = DiagonalMatrix[{1, a[t], a[t], a[t]}];          (* e[[I, mu]] = e^I_mu *)
ei = Inverse[e];                                      (* ei[[mu, I]] = e_I^mu *)
g = Transpose[e] . eta . e; gi = Inverse[g];
chr = Table[(1/2) Sum[gi[[l, r]] (D[g[[r, m]], X[[n]]] + D[g[[r, n]], X[[m]]] - D[g[[m, n]], X[[r]]]), {r, 4}], {l, 4}, {m, 4}, {n, 4}];  (* Gamma^l_{m n} *)
(* omega^I_{J mu} = - e_J^nu (d_mu e^I_nu - Gamma^l_{nu mu} e^I_l) *)
om = Table[-Sum[ei[[n, J]] (D[e[[I, n]], X[[m]]] - Sum[chr[[l, n, m]] e[[I, l]], {l, 4}]), {n, 4}], {I, 4}, {J, 4}, {m, 4}];
omL = Table[Sum[eta[[I, K]] om[[K, J, m]], {K, 4}], {I, 4}, {J, 4}, {m, 4}];           (* omega_{IJ mu} *)
comm[x_, y_] := x . y - y . x;
Om = Table[(1/8) Sum[omL[[I, J, m]] comm[gam[[I]], gam[[J]]], {I, 4}, {J, 4}], {m, 4}];
record["G1", "omega_{IJ mu} antisymmetric in I, J", zeroQ[omL + Transpose[omL, {2, 1, 3}]]];
record["G2", "[Omega_mu, gamma^K] + omega^K_{J mu} gamma^J = 0", zeroQ[Table[comm[Om[[m]], gam[[K]]] + Sum[om[[K, J, m]] gam[[J]], {J, 4}], {m, 4}, {K, 4}]]];
record["G3", "Omega_t = 0, Omega_j = (a'/2) gamma^0 gamma^j", zeroQ[Om[[1]]] && zeroQ[Table[Om[[j + 1]] - (a'[t]/2) gam[[1]] . gam[[j + 1]], {j, 3}]]];
psi = Table[f[c][t, x1, x2, x3], {c, 4}];
dirac = Sum[ei[[m, I]] gam[[I]] . (D[psi, X[[m]]] + Om[[m]] . psi), {I, 4}, {m, 4}];
target = gam[[1]] . (D[psi, t] + (3/2) (a'[t]/a[t]) psi) + (1/a[t]) Sum[gam[[j + 1]] . D[psi, X[[j + 1]]], {j, 3}];
record["G4", "Dirac operator = gamma^0 (d_t + 3 H_FL/2) + (1/a) gamma^j d_j", zeroQ[dirac - target]];
omUp = Table[Sum[om[[I, K, m]] eta[[K, J]], {K, 4}], {I, 4}, {J, 4}, {m, 4}];           (* omega^{IJ}_mu *)
Rs = Table[D[omUp[[I, J, n]], X[[m]]] - D[omUp[[I, J, m]], X[[n]]] + Sum[om[[I, K, m]] omUp[[K, J, n]] - om[[I, K, n]] omUp[[K, J, m]], {K, 4}], {m, 4}, {n, 4}, {I, 4}, {J, 4}];
RsL = Table[Sum[eta[[I, K]] eta[[J, L]] Rs[[m, n, K, L]], {K, 4}, {L, 4}], {m, 4}, {n, 4}, {I, 4}, {J, 4}];
F = Table[D[Om[[n]], X[[m]]] - D[Om[[m]], X[[n]]] + comm[Om[[m]], Om[[n]]], {m, 4}, {n, 4}];
record["G5", "spinor curvature = (1/4) Rs_{mu nu IJ} (1/2)[gamma^I, gamma^J]  (coefficient 1/4)",
  zeroQ[Table[F[[m, n]] - (1/4) Sum[RsL[[m, n, I, J]] comm[gam[[I]], gam[[J]]]/2, {I, 4}, {J, 4}], {m, 4}, {n, 4}]]];
scal = Simplify[Sum[ei[[m, I]] ei[[n, J]] Rs[[m, n, I, J]], {m, 4}, {n, 4}, {I, 4}, {J, 4}]];
record["G6", "scalar curvature from Rs: magnitude 6 (a''/a + H_FL^2); value found: " <> ToString[scal, InputForm],
  zeroQ[scal^2 - (6 (a''[t]/a[t] + a'[t]^2/a[t]^2))^2]];
Export["reports/gravity/flrw_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
