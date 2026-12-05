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
