#!/usr/bin/env python3
"""
pair_bound.py -- PROJECT gq: the pair of one member (+) and one member (-) of the dark spinor
as a bound state of two slow particles, computed by a method different from that of the Rust
program pair_bound (which follows the solution of the differential equation outward and counts
its nodes): here the wave function is expanded in a set of basis functions and the energy is
the lowest eigenvalue of a matrix (the variational method of Rayleigh and Ritz).

THE EQUATION (units of the pair: length = the Bohr radius r_B = 32 pi/(g_I^2 m_star), energy = the
Rydberg energy E_Ry = 1/(m_star r_B^2); rho = r/r_B; u(rho) = rho x wave function):
    -u'' + V(rho) u = -eps u,     V(rho) = -(2/rho) (1 - gamma exp(-sigma rho)),
    u(rho_c) = 0 (rho_c = 0, or the radius of the hard core that stands for the contact terms),
    eps = E_b/E_Ry (binding energy),  gamma = 2 (1 + sin^2 theta_star),  sigma = m_Y r_B.

METHOD.  With t = rho - rho_c and z = 2 beta t the basis functions are
    S_n(z) = z exp(-z/2) L_n(z),    n = 0, 1, ..., N-1,
where L_n is the Laguerre polynomial with upper index 1 (L_0 = 1, L_1 = 2 - z,
(n+1) L_{n+1} = (2n+2-z) L_n - (n+1) L_{n-1}).  They vanish at z = 0 and obey
    S_n'' = (1/4 - (n+1)/z) S_n,   Int S_m S_n dz/z = (n+1) delta_mn,
    O_mn = Int S_m S_n dz = (2n+2)(n+1) delta_mn - (n+1)(n+2) delta_{m,n+1} - n(n+1) delta_{m,n-1}.
In this basis  -u'' + V u = E u  becomes  (K + W) c = E O c  with
    K_mn = beta^2 (4 (n+1)^2 delta_mn - O_mn),      W_mn = Int S_m(z) S_n(z) V(rho_c + z/(2 beta)) dz.
W is computed by Gauss-Legendre quadrature on many panels; for rho_c = 0 the part -2/rho of V is
put in exactly, W = -4 beta (n+1) delta_mn.  The eigenvalues are found by bisection: the number of
eigenvalues below a trial value E is the number of negative pivots in the elimination of
K + W - E O (Sylvester's law of inertia).  The lowest eigenvalue of a variational calculation lies
above the true energy, so the binding energy found here is a LOWER bound that rises towards the
true value as N grows; the program prints it for three values of N.

CHECKS
  V1  hydrogen (gamma = 0, rho_c = 0): eps = 1 and 1/4, exactly in this basis for beta = 1 and 1/2
  V2  the binding energy grows with N (variational principle) and its last change is below 5e-8
  V3  the values agree with those of the Rust program to 5e-8 or better, and never exceed them by more
      than 1e-9 (the Rust values are not bounds; their own error estimate is 1e-11; the elements of the
      matrices here reach 10^6, so that rounding errors of the elimination of the size 1e-10 are expected)

The scale beta of the basis is 5 for the ground states and 2.5 for the next state: a basis function then
falls off faster than the wave function, which costs more functions at large distances but resolves the
small region near the origin in which the heavy bosons and the hard core act.  (With beta = 1.5 and 48
functions the binding energy for g_I = 0.5 was still 1.5e-7 too low; this was seen in the comparison
with the Rust program and is the reason for the larger scale.)

USE:    python3 code/python/pair_bound.py      (standard library only; about ten seconds)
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
