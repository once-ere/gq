#!/usr/bin/env python3
"""
modes.py -- PROJECT gq, item [5]: independent check of the Rust program "modes"
(the collective modes of the superfluid of pairs of dark spinors, its motion in
time after a small disturbance, and the pairing strength from zeugon exchange).

THE MODEL (units k_max = 1): see the header of the Rust program.  In short: for every
node k of the momentum integral there is a pair of particles (xi = eps - mu_N) and a pair
of antiparticles (xi = -(eps + mu_N); the sign is explained in the Rust program), each
with a pseudospin s = (sx, sy, sz) and the equation of motion
    ds/dt = s x b,   b = (2 Delta_1, -2 Delta_2, -2 xi),
    Delta_1 = G Sum_j W_j sx_j,   Delta_2 = -G Sum_j W_j sy_j,   W_j = 2 w_j k_j^2/(2 pi^2).

WHAT IS CHECKED
  Part I.   The gap, the curvature (1/2) V'' of the effective potential and the coefficient
            Z_amp of the kinetic term of the amplitude, with Simpson's rule in the momentum
            (the Rust program uses Gauss-Legendre nodes).
  Part II.  The motion of the small system (20 + 20 Gauss-Legendre nodes, the same nodes as in
            the Rust program) after the change of the coupling from 11.8 to 12, with a
            different method: the trapezoidal rule (the Rust program uses BDF2), each step
            solved by Newton's method for the two unknowns (Delta_1, Delta_2), with N and 2N
            steps and extrapolation.  No Runge-Kutta method.
  Part III. The pairing strength from zeugon exchange for one coupling, with the angular
            average done numerically (the Rust program uses the closed form), and the
            constant C0 of the weak-coupling gap equation by a different route (the gap
            equation itself at two small gaps).

USE:    python3 code/python/modes.py        (standard library only)
        Run the Rust program "modes" first: this program reads reports/modes/results_rust.tsv.
OUTPUT: reports/modes/results_python.tsv  (quantity, value)
"""
import math
import sys
from pathlib import Path

M_STAR, MU, G_PAIR = 0.428345287865, 0.6, 12.0
K_F = math.sqrt(MU * MU - M_STAR * M_STAR)


def gauss_legendre(n, a, b):
    """Nodes and weights of the n-point Gauss-Legendre rule on [a, b]."""
    xs, ws = [], []
    for i in range(n):
        x = math.cos(math.pi * (i + 0.75) / (n + 0.5))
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
        xs.append(0.5 * (a + b) + 0.5 * (b - a) * x)
        ws.append((b - a) / ((1.0 - x * x) * dp * dp))
    return xs, ws


def modes(n):
    """xi and W for n nodes on [0, k_F] and n on [k_F, 1], both branches (the order of the Rust program)."""
    xi, w = [], []
    for a, b in ((0.0, K_F), (K_F, 1.0)):
        ks, ws = gauss_legendre(n, a, b)
        for k, wk in zip(ks, ws):
            eps = math.sqrt(k * k + M_STAR * M_STAR)
            weight = 2.0 * wk * k * k / (2.0 * math.pi ** 2)
            xi += [eps - MU, -(eps + MU)]
            w += [weight, weight]
    return xi, w


def simpson_modes(n):
    """The same sums with Simpson's rule: n intervals on [0, k_F] and n on [k_F, 1] (n even)."""
    xi, w = [], []
    for a, b in ((0.0, K_F), (K_F, 1.0)):
        h = (b - a) / n
        for i in range(n + 1):
            k = a + i * h
            c = 1.0 if i in (0, n) else (4.0 if i % 2 == 1 else 2.0)
            eps = math.sqrt(k * k + M_STAR * M_STAR)
            weight = 2.0 * c * h / 3.0 * k * k / (2.0 * math.pi ** 2)
            xi += [eps - MU, -(eps + MU)]
            w += [weight, weight]
    return xi, w


def gap(xi, w, g):
    f = lambda d: sum(wj * 0.5 / math.sqrt(x * x + d * d) for x, wj in zip(xi, w)) - 1.0 / g
    lo, hi = 1e-14, 2.0
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if f(mid) > 0.0:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def evolve(xi, w, g_i, g_f, t_end, steps, every):
    """Trapezoidal rule from the ground state of g_i with the coupling g_f; |Delta| at every `every`-th step."""
    n = len(xi)
    h = t_end / steps
    beta = 0.5 * h
    d_i = gap(xi, w, g_i)
    sx = [0.5 * d_i / math.sqrt(x * x + d_i * d_i) for x in xi]
    sy = [0.0] * n
    sz = [-0.5 * x / math.sqrt(x * x + d_i * d_i) for x in xi]
    gw = [g_f * wj for wj in w]
    bz = [-2.0 * x for x in xi]
    d1 = sum(a * b for a, b in zip(gw, sx))
    d2 = -sum(a * b for a, b in zip(gw, sy))
    out = [math.hypot(d1, d2)]
    cx, cy, cz = [0.0] * n, [0.0] * n, [0.0] * n

    def solve(e1, e2):
        """New spins for the pair field (e1, e2) at the new time; returns the lists and the residual."""
        bx, by = 2.0 * e1, -2.0 * e2
        nx, ny, nz = [0.0] * n, [0.0] * n, [0.0] * n
        p1 = p2 = 0.0
        bb = beta * beta
        for j in range(n):
            z = bz[j]
            ax, ay, az = cx[j], cy[j], cz[j]
            bc = bx * ax + by * ay + z * az
            den = 1.0 + bb * (bx * bx + by * by + z * z)
            vx = (ax - beta * (by * az - z * ay) + bb * bc * bx) / den
            vy = (ay - beta * (z * ax - bx * az) + bb * bc * by) / den
            nx[j], ny[j] = vx, vy
            nz[j] = (az - beta * (bx * ay - by * ax) + bb * bc * z) / den
            p1 += gw[j] * vx
            p2 -= gw[j] * vy
        return nx, ny, nz, e1 - p1, e2 - p2

    for step in range(1, steps + 1):
        # right side c = s + (h/2) (s x b) with the old pair field
        bx, by = 2.0 * d1, -2.0 * d2
        for j in range(n):
            z = bz[j]
            cx[j] = sx[j] + beta * (sy[j] * z - sz[j] * by)
            cy[j] = sy[j] + beta * (sz[j] * bx - sx[j] * z)
            cz[j] = sz[j] + beta * (sx[j] * by - sy[j] * bx)
        e1, e2 = d1, d2
        for _ in range(50):
            nx, ny, nz, r1, r2 = solve(e1, e2)
            eps = 1e-7
            a1, a2 = solve(e1 + eps, e2)[3:]
            b1, b2 = solve(e1, e2 + eps)[3:]
            j11, j21, j12, j22 = (a1 - r1) / eps, (a2 - r2) / eps, (b1 - r1) / eps, (b2 - r2) / eps
            det = j11 * j22 - j12 * j21
            x1, x2 = (r1 * j22 - r2 * j12) / det, (j11 * r2 - j21 * r1) / det
            e1, e2 = e1 - x1, e2 - x2
            if abs(x1) < 1e-15 and abs(x2) < 1e-15:
                break
        sx, sy, sz = solve(e1, e2)[:3]
        d1, d2 = e1, e2
        if step % every == 0:
            out.append(math.hypot(d1, d2))
    return out


def main():
    root = Path(__file__).resolve().parents[2] / "reports" / "modes"
    rows, worst = [], 0.0

    def add(name, value):
        rows.append((name, value))

    def compare(name, value, reference, tol):
        nonlocal worst
        rel = abs(value / reference - 1.0)
        worst = max(worst, rel / tol)
        rows.append((name, value))
        rows.append((name + ": relative difference from the Rust program", rel))

    rust = {}
    for line in (root / "results_rust.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        k, v = line.split("\t")
        rust[k] = float(v)

    # ---- Part I (Simpson's rule) ----
    xi, w = simpson_modes(4000)
    d0 = gap(xi, w, G_PAIR)
    compare("I. gap Delta_0", d0, rust["I. gap Delta_0 (benchmark), from the gap equation on the fine set of modes"], 1e-8)
    e = [math.sqrt(x * x + d0 * d0) for x in xi]
    half_vpp = d0 * d0 * sum(wj * 0.5 / ej ** 3 for wj, ej in zip(w, e))
    compare("I. (1/2) V''", half_vpp, rust["I. (1/2) V'' = Delta_0^2 Sum W/(2 E^3): curvature of the effective potential at the minimum"], 1e-7)
    z_amp = sum(wj * x * x / (4.0 * ej ** 5) for wj, x, ej in zip(w, xi, e))
    compare("I. Z_amp", z_amp, rust["I. Z_amp = Sum W xi^2/(4 E^5): coefficient of the kinetic term of the amplitude"], 1e-7)
    compare("I. frequency sqrt(V''/Z_amp) in units of Delta_0", math.sqrt(2.0 * half_vpp / z_amp) / d0,
            rust["I. the same in units of Delta_0 (weak-coupling value: sqrt(12) = 3.4641)"], 1e-7)
    j0 = sum(wj / (8.0 * ej ** 3) for wj, ej in zip(w, e))
    m0 = sum(wj * x / (4.0 * ej ** 3) for wj, x, ej in zip(w, xi, e))
    compare("I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0))", d0 * d0 * j0 + m0 * m0 / (4.0 * j0),
            rust["I. kinetic coefficient of the phase from the kernels: Delta_0^2 J(0) + M(0)^2/(4 J(0))"], 1e-7)

    # ---- Part II (trapezoidal rule, small system) ----
    xi, w = modes(20)
    compare("II. small system: gap for G_i = 11.8", gap(xi, w, 11.8), rust["II. small system (20 + 20 nodes): gap for G_i = 11.8"], 1e-9)
    a = evolve(xi, w, 11.8, G_PAIR, 40.0, 4000, 500)
    b = evolve(xi, w, 11.8, G_PAIR, 40.0, 8000, 1000)
    for i, (x, y) in enumerate(zip(a, b)):
        t = 5.0 * i
        key = f"II. small system: |Delta| at t = {int(t)}"
        compare(key, (4.0 * y - x) / 3.0, rust[key], 2e-7)
    add("II. small system: largest difference between the runs with N and 2N steps, divided by 3", max(abs(y - x) for x, y in zip(a, b)) / 3.0)

    # ---- Part III ----
    n_f = K_F * MU / (2.0 * math.pi ** 2)
    dn_normal = 2.0 * K_F * MU / math.pi ** 2
    g_i = 3.0
    md2 = 0.25 * g_i * g_i * dn_normal
    # the average of 1/(q^2 + m_D^2) over the Fermi surface, q^2 = 2 k_F^2 (1 - c), done numerically
    cs, ws = gauss_legendre(200, -1.0, 1.0)
    avg = 0.5 * sum(wc / (2.0 * K_F * K_F * (1.0 - c) + md2) for c, wc in zip(cs, ws))
    compare("III. g_I = 3: G_zeugon with the angular average done numerically", g_i * g_i / 8.0 * avg, rust["III. g_I = 3: G_zeugon"], 1e-9)
    # C0 from the gap equation itself: F(Delta) - 2 N_F ln(1/Delta) at two small gaps
    xi, w = modes(1200)
    f = lambda d: sum(wj * 0.5 / math.sqrt(x * x + d * d) for x, wj in zip(xi, w))
    c0_a = f(1e-3) - 2.0 * n_f * math.log(1.0 / 1e-3)
    c0_b = f(5e-4) - 2.0 * n_f * math.log(1.0 / 5e-4)
    add("III. C0 from the gap equation at Delta = 1e-3", c0_a)
    add("III. C0 from the gap equation at Delta = 5e-4", c0_b)
    compare("III. C0, extrapolated to Delta = 0 (the error falls like Delta^2)", (4.0 * c0_b - c0_a) / 3.0,
            rust["III. constant C0 of the weak-coupling form 1/G = 2 N_F ln(1/Delta) + C0"], 2e-5)

    ok = worst <= 1.0
    with open(root / "results_python.tsv", "w", encoding="utf-8") as fh:
        fh.write("quantity\tvalue\n")
        for k, v in rows:
            print(f"{k:104s} {v:.10f}" if 1e-3 <= abs(v) < 1e6 else f"{k:104s} {v:.6e}")
            fh.write(f"{k}\t{v:.12e}\n")
        fh.write(f"agrees with the Rust values within the stated tolerances (1 = yes)\t{1 if ok else 0}\n")
    print("AGREES WITH THE RUST PROGRAM:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
