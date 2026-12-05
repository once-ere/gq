(* ::Package:: *)
(* Hard rule A4 of PROJECT gq: this program may run only on the kernel of /Applications/Wolfram.app, started by
   the wolframscript of /Applications/WolframScript.app.  Start it ONLY with:
       code/scripts/wolfram_run.sh code/wolfram/check_model2_algebra.wls
   Never start it with the bare command "wolframscript".  (No "#!" first line, so that it cannot be started as a
   command.) *)
If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents",
  Print["STOP: this is not the kernel of /Applications/Wolfram.app. Start the program with code/scripts/wolfram_run.sh"]; Exit[3]];
(* ===========================================================================
   check_model2_algebra.wls  --  PROJECT gq, second model (order of the owner of 5 December 2026, 14:09:19 UTC:
   keep the superfluid of pairs of spin zero as a requirement; choose a new potential and/or gauge group).

   WHAT IS EXAMINED.  A candidate for the second model, chosen by the assistant as a hypothesis to be tested:
     - the dark spinor Psi: a quantized Dirac field (4 components) that is a doublet of a new charge with the
       members (+) and (-): 8 anticommuting components, Dirac index slower, member index faster;
     - the compact gauge group U(1)_V x U(1)_A with the generators
           T_V = 1_4 (x) tau_3/2      (vector: the same charge for both chiralities),
           T_A = gammaCh (x) tau_3/2  (axial: opposite charges for the two chiralities),
       and the global group U(1)_N of the dark fermion number (generator 1_8);
     - the potential V2 = -(G/2) [ (Psibar Psi)^2 + (Psibar i gammaCh tau_3 Psi)^2 ], with no mass term, and a
       second potential with the same symmetry,
           V2' = -(G/2) [ (Psibar Psi)^2 - (Psibar tau_3 Psi)^2 + (Psibar i gammaCh tau_3 Psi)^2 - (Psibar i gammaCh Psi)^2 ]
               = -2 G [ S+ S- - P+ P- ],
       with S+- = Psibar Pi+- Psi and P+- = Psibar i gammaCh Pi+- Psi, where Pi+ = 1_4 (x) diag(1,0) and
       Pi- = 1_4 (x) diag(0,1) project on the members (+) and (-).  V2' couples a member (+) only to a member (-);
       it contains no product of two bilinears of the same member.
   This program tests the algebra of the candidate exactly.  It decides nothing about the forces, the pairs or the
   superfluid: those are the work of later programs.

   CONVENTIONS (the same as in the programs of the first model):
     gamma^0 = [[0,1],[1,0]] (2x2 blocks), gamma^j = [[0,sigma_j],[-sigma_j,0]], gammaCh = i g0 g1 g2 g3
     = diag(-1,-1,1,1) (upper two components left-handed); Psibar = Psi^dagger gamma^0 (x) 1_2;
     C = i gamma^2 gamma^0; Sing = C gammaCh (the pairing matrix of two spinors to a Lorentz scalar);
     E = [[0,1],[-1,0]];  a bilinear Psibar M Psi is written by its 8x8 matrix M;
     a pair Psi^T K Psi by its 8x8 matrix K.
   A transformation Psi -> U Psi with U = Exp[i a T] changes a bilinear matrix M into  Ub.M.U  with
   Ub = g0 U^dagger g0  (g0 = gamma^0 (x) 1_2), and a pair matrix K into  U^T.K.U.

   CHECKS (each prints "verified" or "FAILS"; the table reports/model2/algebra_wolfram.tsv records them)
     MA1  T_V and T_A are Hermitian and commute; each has the eigenvalues +1/2 and -1/2, four times each.
     MA2  under U(1)_V the two bilinears S = Psibar Psi and P = Psibar i gammaCh tau_3 Psi are invariant; under
          U(1)_A with the angle a they turn as a vector of the plane:
              S -> Cos[a] S + Sin[a] P,   P -> -Sin[a] S + Cos[a] P;
          hence S^2 + P^2, and the potential V2, are invariant under both groups (exact, symbolic a).
     MA3  a mass term m Psibar Psi is invariant under U(1)_V and NOT invariant under U(1)_A (it turns into P):
          the axial symmetry requires the mass parameter m = 0.
     MA4  the anomaly coefficients vanish: for every choice of three generators among T_V, T_A the sum over the
          left-handed Weyl fields of the product of their charges, minus the same sum over the right-handed Weyl
          fields, is zero; and so is the sum of the charges of each generator (the mixed anomaly with gravity).
     MA5  with the mean field M = s 1_8 + i p (gammaCh (x) tau_3) (s = <S>-type, p = <P>-type order parameters),
          det(gamma.k (x) 1_2 - M) = (k^2 - s^2 - p^2)^4: the spectrum depends on s^2 + p^2 only.
     MA6  with the condensate M = s 1_8 (s nonzero), U(1)_V is unbroken (the bilinear of M is invariant: the
          derivative of Ub.M.U at a = 0 is zero) and U(1)_A is broken (that derivative is 2 i s T_A, nonzero
          when s is nonzero); U(1)_N is unbroken.
   NOTE ON A FIRST RUN.  In its first run (5 December 2026, about 17:00 UTC, not committed) the checks MA2, MA3 and
   MA6 failed because of faults of this program: MA2 expected the opposite sign of the angle of the rotation; MA3
   had a misplaced bracket; MA6 took the derivative before ComplexExpand had removed Conjugate[a].  The physics of
   the checks is unchanged; the program was corrected.
     MA7  the pair matrix K = Sing (x) (E tau_3) of one member (+) and one member (-) is antisymmetric (the pair
          of anticommuting fields does not vanish), is invariant under U(1)_V and under U(1)_A, and carries the
          dark fermion number 2 (U^T.K.U = Exp[2 i a] K for U = Exp[i a 1_8]).
     MA8  the pair matrix K is Lorentz invariant: S(g)^T.K.S(g) = K for the spinor matrices of Lorentz
          transformations of random rational parameters (S = Exp of a combination of the six generators,
          tested through the infinitesimal condition  X^T.K + K.X = 0  for the six generators X).
     MA9  the second potential: the identity V2' = -2 G [S+ S- - P+ P-] holds for the bilinear matrices
          (sM^2 - tM^2 + pM^2 - qM^2 = 4 (sP sM' - pP pM') as quadratic forms in the bilinears); under U(1)_V the
          four bilinears S+, S-, P+, P- are invariant; under U(1)_A with the angle a the pairs (S+, P+) and
          (S-, P-) turn by the angles a and -a, so that S+ S- - P+ P- is invariant.
   =========================================================================== *)

results = {};
record[id_, what_, ok_] := Module[{v = If[TrueQ[ok], "verified", "FAILS"]},
   AppendTo[results, {id, what, v}]; Print[StringPadRight[id, 5], StringPadRight[v, 10], what]];
zeroQ[x_] := Union[Flatten[{Simplify[x]}]] === {0};

s0 = IdentityMatrix[2]; sg = {PauliMatrix[1], PauliMatrix[2], PauliMatrix[3]}; z2 = ConstantArray[0, {2, 2}];
kp[a_, b_] := KroneckerProduct[a, b];
g0 = ArrayFlatten[{{z2, s0}, {s0, z2}}];
gs = Table[ArrayFlatten[{{z2, sg[[j]]}, {-sg[[j]], z2}}], {j, 3}];
gCh = I g0 . gs[[1]] . gs[[2]] . gs[[3]];
i4 = IdentityMatrix[4]; i8 = IdentityMatrix[8];
cC = I gs[[2]] . g0; sing = cC . gCh; eLL = {{0, 1}, {-1, 0}};
G0 = kp[g0, s0];
tV = kp[i4, sg[[3]]/2]; tA = kp[gCh, sg[[3]]/2]; tN = i8;
sM = kp[i4, s0]; pM = kp[I gCh, sg[[3]]];        (* the matrices of S = Psibar Psi and P = Psibar i gammaCh tau_3 Psi *)
uOf[t_, a_] := MatrixExp[I a t];
bar[u_] := G0 . ConjugateTranspose[u] . G0;
bil[m_, u_] := ComplexExpand[bar[u] . m . u];    (* the bilinear matrix after Psi -> u Psi; a is real *)
assum = Element[a, Reals];

(* MA1 *)
record["MA1", "T_V = 1(x)tau3/2 and T_A = gammaCh(x)tau3/2 are Hermitian and commute; eigenvalues +1/2, -1/2 four times each",
  tV === ConjugateTranspose[tV] && tA === ConjugateTranspose[tA] && zeroQ[tV . tA - tA . tV] &&
   Sort[Eigenvalues[tV]] === Join[ConstantArray[-1/2, 4], ConstantArray[1/2, 4]] &&
   Sort[Eigenvalues[tA]] === Join[ConstantArray[-1/2, 4], ConstantArray[1/2, 4]] && gCh === DiagonalMatrix[{-1, -1, 1, 1}]];

(* MA2 *)
Module[{uV = uOf[tV, a], uA = uOf[tA, a]},
 record["MA2", "under U(1)_V: S and P invariant; under U(1)_A: S -> Cos[a] S + Sin[a] P, P -> -Sin[a] S + Cos[a] P; so S^2+P^2 and V2 are invariant (symbolic a)",
  zeroQ[bil[sM, uV] - sM] && zeroQ[bil[pM, uV] - pM] &&
   zeroQ[bil[sM, uA] - (Cos[a] sM + Sin[a] pM)] && zeroQ[bil[pM, uA] - (-Sin[a] sM + Cos[a] pM)]]];

(* MA3 *)
Module[{uV = uOf[tV, a], uA = uOf[tA, a]},
 record["MA3", "the mass term m Psibar Psi is invariant under U(1)_V and not invariant under U(1)_A: its change is m[(Cos[a]-1) S + Sin[a] P], nonzero for a = Pi/2 (it becomes m P)",
  zeroQ[bil[sM, uV] - sM] && ! zeroQ[(bil[sM, uA] - sM) /. a -> Pi/2] && zeroQ[(bil[sM, uA] /. a -> Pi/2) - pM]]];

(* MA4: charges of the eight components = the four Weyl fields (+)L, (-)L, (+)R, (-)R, each with two components *)
Module[{left = {1, 2}, right = {3, 4}, qV, qA, weyl, anom, gens, combos, grav},
  (* component index (dirac d = 1..4, member i = 1..2) -> position 2 (d-1) + i; member 1 = (+), member 2 = (-) *)
  qV[d_, i_] := tV[[2 (d - 1) + i, 2 (d - 1) + i]]; qA[d_, i_] := tA[[2 (d - 1) + i, 2 (d - 1) + i]];
  (* one Weyl field per chirality and member: take the first component of each chirality block *)
  weyl[ch_] := Table[{qV[If[ch === "L", 1, 3], i], qA[If[ch === "L", 1, 3], i]}, {i, 2}];
  gens = {1, 2};  (* 1 = V, 2 = A *)
  combos = Tuples[gens, 3];
  anom = Table[Total[Times @@ (#[[c]] & /@ combo) & /@ weyl["L"] /. {c -> 1}] , {combo, {}}];
  anom = Table[Total[Map[Function[w, Times @@ (w[[#]] & /@ combo)], weyl["L"]]] - Total[Map[Function[w, Times @@ (w[[#]] & /@ combo)], weyl["R"]]], {combo, combos}];
  grav = Table[Total[Map[#[[g]] &, weyl["L"]]] - Total[Map[#[[g]] &, weyl["R"]]], {g, gens}];
  record["MA4", "anomaly coefficients: sum over left-handed Weyl fields minus right-handed of the products of three charges, for all 8 choices among (V, A): " <>
     ToString[anom] <> "; mixed with gravity (sum of charges): " <> ToString[grav] <> "; all zero",
   AllTrue[Join[anom, grav], # === 0 &] &&
    (* the two components of each chirality block carry the same charges *)
    And @@ Table[qV[1, i] === qV[2, i] && qV[3, i] === qV[4, i] && qA[1, i] === qA[2, i] && qA[3, i] === qA[4, i], {i, 2}]]];

(* MA5 *)
Module[{kk = {k0, k1, k2, k3}, gk, mm, det},
  gk = kp[kk[[1]] g0 - kk[[2]] gs[[1]] - kk[[3]] gs[[2]] - kk[[4]] gs[[3]], s0];
  mm = s i8 + I p kp[gCh, sg[[3]]];
  det = Det[gk - mm];
  record["MA5", "det(gamma.k (x) 1 - s - i p gammaCh(x)tau3) = (k0^2 - k1^2 - k2^2 - k3^2 - s^2 - p^2)^4: the spectrum depends on s^2+p^2 only",
   zeroQ[Expand[det - (k0^2 - k1^2 - k2^2 - k3^2 - s^2 - p^2)^4]]]];

(* MA6 *)
Module[{dV, dA, dN, m0 = s i8},
  dV = D[bil[m0, uOf[tV, a]], a] /. a -> 0;
  dA = D[bil[m0, uOf[tA, a]], a] /. a -> 0;
  dN = D[bil[m0, uOf[tN, a]], a] /. a -> 0;
  record["MA6", "with the condensate s 1_8: the derivative at a = 0 of the transformed mass matrix is 0 for U(1)_V and U(1)_N (unbroken) and 2 i s T_A for U(1)_A (broken when s is nonzero)",
   zeroQ[dV] && zeroQ[dN] && zeroQ[ComplexExpand[dA - 2 I s tA]]]];

(* MA7 *)
Module[{k = kp[sing, eLL . sg[[3]]], tr},
  tr[t_, a_] := Transpose[uOf[t, a]] . k . uOf[t, a];
  record["MA7", "pair matrix K = Sing(x)(E tau3): antisymmetric, nonzero; invariant under U(1)_V and U(1)_A; U(1)_N multiplies it by Exp[2 i a] (dark fermion number 2)",
   Transpose[k] === -k && k =!= ConstantArray[0, {8, 8}] &&
    zeroQ[ComplexExpand[tr[tV, a] - k]] && zeroQ[ComplexExpand[tr[tA, a] - k]] && zeroQ[ComplexExpand[tr[tN, a] - Exp[2 I a] k]]]];

(* MA8: Lorentz generators on Dirac spinors: X_{mu nu} = (1/4)[gamma_mu, gamma_nu] (x) 1_2 *)
Module[{gam = Prepend[gs, g0], k = kp[sing, eLL . sg[[3]]], xs},
  xs = Flatten[Table[kp[(gam[[m]] . gam[[n]] - gam[[n]] . gam[[m]])/4, s0], {m, 4}, {n, m + 1, 4}], 1];
  record["MA8", "the pair matrix K is Lorentz invariant: X^T.K + K.X = 0 for the six generators X = (1/4)[gamma_mu, gamma_nu](x)1",
   Length[xs] === 6 && AllTrue[xs, zeroQ[Transpose[#] . k + k . #] &]]];

(* MA9 *)
Module[{pp = kp[i4, {{1, 0}, {0, 0}}], pmn = kp[i4, {{0, 0}, {0, 1}}], sP, sMm, pP, pMm, uA = uOf[tA, a], uV = uOf[tV, a],
    tM = kp[i4, sg[[3]]], qM = kp[I gCh, s0], x, y, xs, quad},
  sP = pp; sMm = pmn; pP = I kp[gCh, s0] . pp; pMm = I kp[gCh, s0] . pmn;
  (* a bilinear is linear in its matrix: write each of S, tau3-S, P, gammaCh-P as a combination of S+-, P+- *)
  xs = {sP, sMm, pP, pMm};
  quad[m_] := Module[{c = Table[cc[j], {j, 4}], sol}, sol = Solve[Thread[Flatten[Sum[c[[j]] xs[[j]], {j, 4}] - m] == 0], c];
     If[sol === {}, $Failed, c /. First[sol]]];
  (* coefficients of S, tau3 S, P (= pM) and gammaCh P (= qM) in the basis S+, S-, P+, P- *)
  x = {quad[sM], quad[tM], quad[pM], quad[qM]};
  record["MA9", "V2' = -(G/2)[S^2 - (tau3 S)^2 + P^2 - (gCh P)^2] = -2G[S+ S- - P+ P-]; S+-, P+- invariant under U(1)_V; under U(1)_A (S+,P+) turn by a and (S-,P-) by -a, so S+S- - P+P- is invariant",
   FreeQ[x, $Failed] &&
    (* the quadratic form: sum of eps_n (c_n . v)^2 with v = (S+, S-, P+, P-) as symbols *)
    Expand[(x[[1]] . {u1, u2, u3, u4})^2 - (x[[2]] . {u1, u2, u3, u4})^2 + (x[[3]] . {u1, u2, u3, u4})^2 - (x[[4]] . {u1, u2, u3, u4})^2 -
       4 (u1 u2 - u3 u4)] === 0 &&
    AllTrue[xs, zeroQ[bil[#, uV] - #] &] &&
    zeroQ[bil[sP, uA] - (Cos[a] sP + Sin[a] pP)] && zeroQ[bil[pP, uA] - (-Sin[a] sP + Cos[a] pP)] &&
    zeroQ[bil[sMm, uA] - (Cos[a] sMm - Sin[a] pMm)] && zeroQ[bil[pMm, uA] - (Sin[a] sMm + Cos[a] pMm)] &&
    Expand[(Cos[a] w1 + Sin[a] w3) (Cos[a] w2 - Sin[a] w4) - (-Sin[a] w1 + Cos[a] w3) (Sin[a] w2 + Cos[a] w4) - (w1 w2 - w3 w4)] // Simplify // # === 0 &]];

Export["reports/model2/algebra_wolfram.tsv", Prepend[results, {"id", "what", "verdict"}], "TSV"];
Print[If[AllTrue[results, #[[3]] === "verified" &], "ALL CHECKS VERIFIED", "SOME CHECKS FAIL"]];
