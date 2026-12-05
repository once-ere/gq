(* ::Package:: *)
(* Rule 0 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by the
   wolframscript of /Applications/WolframScript.app.  Start it ONLY with: code/scripts/wolfram_run.sh <this file>
   Never start it with the bare command "wolframscript": without the name of a kernel that command chooses a
   kernel by itself.  (This file has no "#!" first line, so that it cannot be started as a command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_gravity_metrics.wls -- PROJECT gq, item [7](v): the dark spinor and
   Einstein's equations in two space-times, checked symbolically:
     (A) the spatially flat Friedmann-Lemaitre-Robertson-Walker (FLRW) universe
         ds^2 = dt^2 - a(t)^2 (dx1^2 + dx2^2 + dx3^2);
     (B) a static, spherically symmetric space-time
         ds^2 = exp(2 Phi(r)) dt^2 - exp(2 lam(r)) dr^2 - r^2 (dth^2 + sin(th)^2 dph^2).

   CONVENTIONS OF gq.  Signature (+,-,-,-); eta = diag(1,-1,-1,-1); tetrad e^I_mu with g_{mu nu} = eta_{IJ} e^I_mu e^J_nu;
   Christoffel symbol Gamma^l_{mu nu} of g (zero torsion in this program); spin connection from the tetrad postulate
   d_mu e^I_nu + omega^I_{J mu} e^J_nu - Gamma^l_{nu mu} e^I_l = 0; spinor connection Omega_mu = (1/4) omega_{IJ mu} gamma^I gamma^J;
   D_mu psi = d_mu psi + Omega_mu psi; gamma^I the chiral Dirac matrices of gq.  Riemann tensor
   R^r_{s mu nu} = d_mu Gamma^r_{s nu} - d_nu Gamma^r_{s mu} + Gamma^r_{mu l} Gamma^l_{s nu} - Gamma^r_{nu l} Gamma^l_{s mu};
   Ricci tensor R_{s nu} = R^r_{s r nu}; R = g^{s nu} R_{s nu}; Einstein tensor G_{mu nu} = R_{mu nu} - (1/2) g_{mu nu} R;
   Einstein's equations G_{mu nu} = kappa T_{mu nu}, kappa = kappa_E = 8 pi G_Newton (written GN in the code).
   A perfect fluid at rest has T^mu_nu = diag(rho, -P, -P, -P): rho = energy density, P = pressure.

   THE CHECKS
     M1  (A) and (B): the scalar curvature computed from the spin connection equals the one computed from the
         Christoffel symbols; in (A) it is -6 (a''/a + a'^2/a^2).
     M2  (A) and (B): the square of the Dirac operator.  For an arbitrary spinor field psi,
         (gamma^mu D_mu)(gamma^nu D_nu) psi = g^{mu nu} (d_mu D_nu psi + Omega_mu D_nu psi - Gamma^l_{nu mu} D_l psi) - (R/4) psi.
         (The coefficient -1/4 of R, with R as defined above.)
     M3  (A) Einstein tensor: G_tt = 3 H^2 and G_jj = -(2 a a'' + a'^2), H = a'/a; with the fluid they are the two
         Friedmann equations 3 H^2 = kappa rho and 2 a''/a + H^2 = -kappa P.
     M4  (A) the dark spinor as a classical field that depends on time only.  Its Lagrangian is
         L = (i/2)(Psibar gamma^mu DD_mu Psi - (DD_mu Psibar) gamma^mu Psi) - V,
         V = m Psibar Psi - (G_P/2) Sum_iota (Psibar i gammaCh tau_iota Psi)^2  (8 components, treated as ordinary complex
         functions).  The spin connection drops out of L (the sum over mu of gamma^mu Omega_mu + Omega_mu gamma^mu is 0), the
         field equation is i gamma^0 (d_t + 3H/2) Psi = dV/dPsibar, and with rho = V and P = Psibar dV/dPsibar - V
         the field equation implies d(rho)/dt = -3 H (rho + P): the energy-momentum tensor is conserved.
     M4b (A) the energy-momentum tensor of the dark spinor,
         T_{mu nu} = (i/4)[Psibar gamma_mu DD_nu Psi + Psibar gamma_nu DD_mu Psi - (DD_mu Psibar) gamma_nu Psi - (DD_nu Psibar) gamma_mu Psi] - g_{mu nu} L,
         evaluated for the homogeneous field with the field equation: T_tt = V, T_tj = 0 and T_jk = a^2 delta_jk (Psibar dV/dPsibar - V).
         So the general formula gives the energy density rho = V and the pressure P = Psibar dV/dPsibar - V used in M4.
     M5  (B) the Dirac operator is
         gamma^0 exp(-Phi) d_t + gamma^1 exp(-lam) (d_r + 1/r + Phi'/2) + gamma^2 (1/r)(d_th + cot(th)/2) + gamma^3 (1/(r sin th)) d_ph.
     M6  (B) Einstein's equations with exp(-2 lam) = 1 - 2 GN m(r)/r:
         G^t_t = 2 GN m'/r^2, so G^t_t = kappa rho is  m' = 4 pi r^2 rho;
         G^r_r = -kappa P  is  Phi' = GN (m + 4 pi r^3 P)/(r (r - 2 GN m));
         with these two and P' = -(rho + P) Phi' (conservation of the energy-momentum tensor), the remaining
         equation G^th_th = -kappa P holds identically.  These are the equations of hydrostatic equilibrium
         (Tolman, Oppenheimer and Volkoff).
   OUTPUT: reports/gravity/metrics_wolfram.tsv (id, what, verdict)
   RUN: code/scripts/wolfram_run.sh code/wolfram/check_gravity_metrics.wls   (from the top folder of the repository)
   =========================================================================== *)
results = {};
(* Each check may take at most 60 seconds, so that the whole program stays far below the limit of 360 seconds of
   the project; a check that does not finish is reported as "NOT FINISHED", never as verified. *)
SetAttributes[record, HoldAll];
record[id_, what_, okExpr_] := Module[{ok = TimeConstrained[okExpr, 60, "late"], verdict},
   verdict = Which[ok === "late", "NOT FINISHED in 60 s", TrueQ[ok], "verified", True, "FAILS"];
   AppendTo[results, {id, what, verdict}]; Print[StringPadRight[id, 5], StringPadRight[verdict, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};
zeroFQ[x_, assum_] := Union[Flatten[{FullSimplify[x, assum]}]] === {0};
eta = DiagonalMatrix[{1, -1, -1, -1}];
s0 = IdentityMatrix[2]; s = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]};
gam = Join[{ArrayFlatten[{{0, s0}, {s0, 0}}]}, Table[ArrayFlatten[{{0, s[[j]]}, {-s[[j]], 0}}], {j, 3}]];   (* gamma^I *)
gCh = I gam[[1]] . gam[[2]] . gam[[3]] . gam[[4]];
id2 = IdentityMatrix[2]; id4 = IdentityMatrix[4]; id8 = IdentityMatrix[8]; kp = KroneckerProduct;

(* A WARNING ABOUT NAMES.  In the Wolfram Language the variable of a Sum or a Table is a global symbol that is given
   values while the sum runs.  If a coordinate has the same name (for example r), then "D[f, r]" inside the sum
   becomes "D[f, 2]", which is an error.  The first version of this program did exactly that (iterators r and m,
   coordinate r, mass function m) and ran past the limit of 360 seconds.  All iterators below therefore carry names
   that are never used for a coordinate or a function: frame indices iI, iJ, iK, iL; coordinate indices mu, nu, la, rh, sg. *)
(* everything that follows from a tetrad e[[I, mu]] = e^I_mu in the coordinates X *)
geometry[e_, X_] := Module[{ei, g, gi, chr, om, omL, Om, riem, ric, scal, RmSpin, scalSpin, ein},
  ei = Simplify[Inverse[e]]; g = Simplify[Transpose[e] . eta . e]; gi = Simplify[Inverse[g]];
  chr = Simplify[Table[(1/2) Sum[gi[[la, rh]] (D[g[[rh, mu]], X[[nu]]] + D[g[[rh, nu]], X[[mu]]] - D[g[[mu, nu]], X[[rh]]]), {rh, 4}], {la, 4}, {mu, 4}, {nu, 4}]];   (* Gamma^la_{mu nu} *)
  om = Simplify[Table[-Sum[ei[[nu, iJ]] (D[e[[iI, nu]], X[[mu]]] - Sum[chr[[la, nu, mu]] e[[iI, la]], {la, 4}]), {nu, 4}], {iI, 4}, {iJ, 4}, {mu, 4}]];           (* omega^I_{J mu} *)
  omL = Table[Sum[eta[[iI, iK]] om[[iK, iJ, mu]], {iK, 4}], {iI, 4}, {iJ, 4}, {mu, 4}];
  Om = Simplify[Table[(1/4) Sum[omL[[iI, iJ, mu]] gam[[iI]] . gam[[iJ]], {iI, 4}, {iJ, 4}], {mu, 4}]];
  riem = Table[D[chr[[rh, sg, nu]], X[[mu]]] - D[chr[[rh, sg, mu]], X[[nu]]] + Sum[chr[[rh, mu, la]] chr[[la, sg, nu]] - chr[[rh, nu, la]] chr[[la, sg, mu]], {la, 4}], {rh, 4}, {sg, 4}, {mu, 4}, {nu, 4}];
  ric = Simplify[Table[Sum[riem[[rh, sg, rh, nu]], {rh, 4}], {sg, 4}, {nu, 4}]];
  scal = Simplify[Sum[gi[[sg, nu]] ric[[sg, nu]], {sg, 4}, {nu, 4}]];
  RmSpin = Table[D[om[[iI, iJ, nu]], X[[mu]]] - D[om[[iI, iJ, mu]], X[[nu]]] + Sum[om[[iI, iK, mu]] om[[iK, iJ, nu]] - om[[iI, iK, nu]] om[[iK, iJ, mu]], {iK, 4}], {iI, 4}, {iJ, 4}, {mu, 4}, {nu, 4}];
  scalSpin = Simplify[Sum[ei[[mu, iI]] ei[[nu, iJ]] Sum[eta[[iJ, iL]] RmSpin[[iI, iL, mu, nu]], {iL, 4}], {iI, 4}, {iJ, 4}, {mu, 4}, {nu, 4}]];
  ein = Simplify[ric - (1/2) g scal];
  <|"ei" -> ei, "g" -> g, "gi" -> gi, "chr" -> chr, "Om" -> Om, "R" -> scal, "Rspin" -> scalSpin, "G" -> ein, "omL" -> omL|>];
(* the two sides of the formula for the square of the Dirac operator *)
squareCheck[geo_, X_, assum_] := Module[{psi, ei = geo["ei"], gi = geo["gi"], chr = geo["chr"], Om = geo["Om"], dirac, Dpsi, lhs, rhs},
  psi = Table[fpsi[iK] @@ X, {iK, 4}];
  dirac[u_] := Sum[ei[[mu, iI]] gam[[iI]] . (D[u, X[[mu]]] + Om[[mu]] . u), {iI, 4}, {mu, 4}];
  Dpsi = Table[D[psi, X[[nu]]] + Om[[nu]] . psi, {nu, 4}];
  lhs = dirac[dirac[psi]];
  rhs = Sum[gi[[mu, nu]] (D[Dpsi[[nu]], X[[mu]]] + Om[[mu]] . Dpsi[[nu]] - Sum[chr[[la, nu, mu]] Dpsi[[la]], {la, 4}]), {mu, 4}, {nu, 4}] - (geo["R"]/4) psi;
  zeroFQ[lhs - rhs, assum]];

(* ======================= (A) the flat FLRW universe ======================= *)
XA = {t, x1, x2, x3};
geoA = geometry[DiagonalMatrix[{1, a[t], a[t], a[t]}], XA];
hub = a'[t]/a[t];
record["M1A", "FLRW: scalar curvature from the spin connection = from the Christoffel symbols = -6 (a''/a + a'^2/a^2)",
  zeroQ[geoA["R"] - geoA["Rspin"]] && zeroQ[geoA["R"] + 6 (a''[t]/a[t] + hub^2)]];
record["M2A", "FLRW: (gamma.D)^2 psi = g^{mu nu} (covariant second derivative) psi - (R/4) psi for an arbitrary spinor field", squareCheck[geoA, XA, a[t] > 0]];
record["M3", "FLRW: G_tt = 3 H^2, G_jj = -(2 a a'' + a'^2), G off-diagonal = 0 (Friedmann: 3 H^2 = kappa rho, 2 a''/a + H^2 = -kappa P)",
  zeroQ[geoA["G"][[1, 1]] - 3 hub^2] && zeroQ[Table[geoA["G"][[nu, nu]] + (2 a[t] a''[t] + a'[t]^2), {nu, 2, 4}]] &&
  zeroQ[geoA["G"] - DiagonalMatrix[Diagonal[geoA["G"]]]]];
(* M4: the homogeneous classical dark spinor *)
Module[{Om = geoA["Om"], ei = geoA["ei"], psi, psib, V, X8, rules, rho, P, spinPart, mds, GP, g0 = kp[gam[[1]], id2]},
  spinPart = Sum[ei[[mu, iI]] (gam[[iI]] . Om[[mu]] + Om[[mu]] . gam[[iI]]), {iI, 4}, {mu, 4}];
  psi = Table[pcomp[iK][t], {iK, 8}]; psib = Table[qcomp[iK][t], {iK, 8}];           (* Psi and Psi^dagger as independent functions *)
  X8 = Table[(psib . g0) . kp[I gCh, s[[iK]]] . psi, {iK, 3}];
  V = mds (psib . g0) . psi - (GP/2) Sum[X8[[iK]]^2, {iK, 3}];
  (* field equations from L = a^3 [ (i/2)(Psi^dag dPsi - dPsi^dag Psi) - V ]:  i (d_t + 3H/2) Psi = dV/dPsi^dag,  -i (d_t + 3H/2) Psi^dag = dV/dPsi *)
  rules = Join[Table[pcomp[iK]'[t] -> -(3/2) hub pcomp[iK][t] - I D[V, qcomp[iK][t]], {iK, 8}], Table[qcomp[iK]'[t] -> -(3/2) hub qcomp[iK][t] + I D[V, pcomp[iK][t]], {iK, 8}]];
  rho = V; P = Sum[qcomp[iK][t] D[V, qcomp[iK][t]], {iK, 8}] - V;
  record["M4", "FLRW: the spin connection drops out of the Lagrangian of a homogeneous dark spinor; with rho = V and P = Psibar dV/dPsibar - V the field equation gives d(rho)/dt = -3 H (rho + P), and d(a^3 Psi^dag Psi)/dt = 0",
   zeroQ[spinPart] && zeroQ[(D[rho, t] /. rules) + 3 hub (rho + P)] && zeroQ[D[a[t]^3 psib . psi, t] /. rules]]];

Module[{Om = geoA["Om"], ei = geoA["ei"], g = geoA["g"], e = DiagonalMatrix[{1, a[t], a[t], a[t]}], psi, psib, bar, V, X8, rules, mds, GP,
   g0 = kp[gam[[1]], id2], gLow, gUp, DPsi, DBar, Lag, T, dVdbar, target},
  psi = Table[pcomp[iK][t], {iK, 8}]; psib = Table[qcomp[iK][t], {iK, 8}]; bar = psib . g0;         (* Psi, Psi^dagger, Psibar *)
  X8 = Table[bar . kp[I gCh, s[[iK]]] . psi, {iK, 3}];
  V = mds bar . psi - (GP/2) Sum[X8[[iK]]^2, {iK, 3}];
  rules = Join[Table[pcomp[iK]'[t] -> -(3/2) hub pcomp[iK][t] - I D[V, qcomp[iK][t]], {iK, 8}], Table[qcomp[iK]'[t] -> -(3/2) hub qcomp[iK][t] + I D[V, pcomp[iK][t]], {iK, 8}]];
  gLow = Table[Sum[e[[iI, mu]] eta[[iI, iI]] kp[gam[[iI]], id2], {iI, 4}], {mu, 4}];                 (* gamma_mu = e^I_mu gamma_I *)
  gUp = Table[Sum[ei[[mu, iI]] kp[gam[[iI]], id2], {iI, 4}], {mu, 4}];                                (* gamma^mu = e_I^mu gamma^I *)
  DPsi = Table[D[psi, XA[[mu]]] + kp[Om[[mu]], id2] . psi, {mu, 4}];
  DBar = Table[D[bar, XA[[mu]]] - bar . kp[Om[[mu]], id2], {mu, 4}];
  Lag = (I/2) Sum[bar . gUp[[mu]] . DPsi[[mu]] - DBar[[mu]] . gUp[[mu]] . psi, {mu, 4}] - V;
  T = Table[(I/4) (bar . gLow[[mu]] . DPsi[[nu]] + bar . gLow[[nu]] . DPsi[[mu]] - DBar[[mu]] . gLow[[nu]] . psi - DBar[[nu]] . gLow[[mu]] . psi) - g[[mu, nu]] Lag, {mu, 4}, {nu, 4}] /. rules;
  dVdbar = Sum[qcomp[iK][t] D[V, qcomp[iK][t]], {iK, 8}];                                             (* Psibar dV/dPsibar = Psi^dagger dV/dPsi^dagger *)
  target = DiagonalMatrix[{V, a[t]^2 (dVdbar - V), a[t]^2 (dVdbar - V), a[t]^2 (dVdbar - V)}];
  record["M4b", "FLRW: the general energy-momentum tensor of the dark spinor gives T_tt = V, T_tj = 0, T_jk = a^2 delta_jk (Psibar dV/dPsibar - V) for the homogeneous field",
   zeroQ[T - target]]];

(* ======================= (B) the static, spherically symmetric space-time ======================= *)
XB = {t, r, th, ph};
assumB = {r > 0, 0 < th < Pi};
geoB = geometry[DiagonalMatrix[{Exp[Phi[r]], Exp[lam[r]], r, r Sin[th]}], XB];
record["M1B", "static metric: scalar curvature from the spin connection = from the Christoffel symbols", zeroFQ[geoB["R"] - geoB["Rspin"], assumB]];
record["M2B", "static metric: (gamma.D)^2 psi = g^{mu nu} (covariant second derivative) psi - (R/4) psi for an arbitrary spinor field", squareCheck[geoB, XB, assumB]];
Module[{psi = Table[fpsi[iK][t, r, th, ph], {iK, 4}], ei = geoB["ei"], Om = geoB["Om"], dirac, target},
  dirac = Sum[ei[[mu, iI]] gam[[iI]] . (D[psi, XB[[mu]]] + Om[[mu]] . psi), {iI, 4}, {mu, 4}];
  target = Exp[-Phi[r]] gam[[1]] . D[psi, t] + Exp[-lam[r]] gam[[2]] . (D[psi, r] + (1/r + Phi'[r]/2) psi) +
     (1/r) gam[[3]] . (D[psi, th] + (Cot[th]/2) psi) + (1/(r Sin[th])) gam[[4]] . D[psi, ph];
  record["M5", "static metric: Dirac operator = gamma^0 e^-Phi d_t + gamma^1 e^-lam (d_r + 1/r + Phi'/2) + gamma^2 (1/r)(d_th + cot(th)/2) + gamma^3 d_ph/(r sin th)",
   zeroFQ[dirac - target, assumB]]];
Module[{Gmix, sub, kap = 8 Pi GN, tov, GttMix, GrrMix, GthMix},
  Gmix = Simplify[geoB["gi"] . geoB["G"]];                                (* G^mu_nu *)
  sub = {lam -> Function[rr, -(1/2) Log[1 - 2 GN mass[rr]/rr]]};          (* exp(-2 lam) = 1 - 2 GN m/r; the mass function m(r) is written mass[r] *)
  GttMix = Simplify[Gmix[[1, 1]] /. sub]; GrrMix = Simplify[Gmix[[2, 2]] /. sub]; GthMix = Simplify[Gmix[[3, 3]] /. sub];
  (* the equations of hydrostatic equilibrium *)
  tov = {mass'[r] -> 4 Pi r^2 rhoE[r], Phi'[r] -> GN (mass[r] + 4 Pi r^3 PE[r])/(r (r - 2 GN mass[r]))};
  record["M6", "static metric with exp(-2 lam) = 1 - 2 GN m/r: G^t_t = 2 GN m'/r^2; G^r_r = -kappa P is Phi' = GN (m + 4 pi r^3 P)/(r (r - 2 GN m)); then G^th_th = G^ph_ph = -kappa P follows from P' = -(rho + P) Phi'",
   zeroQ[GttMix - 2 GN mass'[r]/r^2] &&
   zeroQ[(GrrMix + kap PE[r]) /. tov] &&
   zeroQ[((GthMix + kap PE[r]) /. {Phi''[r] -> D[tov[[2, 2]], r]}) //. Join[tov, {PE'[r] -> -(rhoE[r] + PE[r]) tov[[2, 2]]}]] &&
   zeroQ[Simplify[Gmix[[4, 4]] - Gmix[[3, 3]]]] && zeroQ[Gmix - DiagonalMatrix[Diagonal[Gmix]]]]];

Export["reports/gravity/metrics_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print["written reports/gravity/metrics_wolfram.tsv"];
