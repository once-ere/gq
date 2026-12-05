"""Finite-momentum Goldstone branch at the condensed saddle, against the sound speed.

At total pair momentum Q the two quasiparticles of a fluctuation carry k+Q/2 and
-k+Q/2. With u_i^2 = (1+xi_i/E_i)/2, v_i^2 = (1-xi_i/E_i)/2 (all positive on this
negative-chemical-potential saddle) and the pair energy Omega = E_1 + E_2, the exact
quasiparticle-pair responses of the half-expectations generalize the committed
zero-momentum forms, to which they reduce exactly at Q = 0:

    chi_11 = (u1 u2 - v1 v2)^2 Omega / (Omega^2 - omega^2)
    chi_22 = (u1 u2 + v1 v2)^2 Omega / (Omega^2 - omega^2)
    chi_12 = -chi_21 = i (u1 u2 - v1 v2)(u1 u2 + v1 v2) omega / (Omega^2 - omega^2)

Because the kernel is an S-wave function of the relative momenta only, the gap
perturbation stays angle-independent and the self-consistency closes on the radial
grid with the responses averaged over the angle between k and Q. The Goldstone zero
moves to omega(Q) > 0; the projected-action prediction for its slope is the
Bogoliubov sound speed sqrt(lambda n) with 2 lambda n = e + 2 mu = e/2 at this
benchmark, that is c = sqrt(e)/2 with the committed vacuum binding e.
"""

from math import hypot, sqrt

from condensation import solve
from modes import determinant_sign
from pairing import NEUTRAL_MASS, CHARGED_MASS, NEUTRAL, CHARGED, benchmark, \
    gauss, kernels, report, yukawa_s


def build_saddle():
    grid = gauss(48)
    kernel = kernels(grid)[0]
    _, binding, _, _, _, _ = benchmark(48)
    mu = -binding / 4
    xi = [p * p / 2 - mu for p, _ in grid]
    field = solve(kernel, grid, xi, "HS")
    anomalous = [d / (2 * hypot(x, d)) for x, d in zip(xi, field)]
    return grid, kernel, binding, mu, field, anomalous


def gap_evaluator(grid, anomalous):
    """Smooth evaluator of the saddle gap at any momentum, via the gap equation."""
    measure = [p * p * w for p, w in grid]

    def gap_at(x):
        return sum((NEUTRAL * yukawa_s(x, k, NEUTRAL_MASS) -
                    2 * CHARGED * yukawa_s(x, k, CHARGED_MASS)) * m * f
                   for (k, _), m, f in zip(grid, measure, anomalous))

    return gap_at


def coherence_table(grid, angular, gap_at, mu, total_momentum):
    """Frequency-independent coherence factors and pair energies per (node, angle)."""
    table = []
    for k, _ in grid:
        entries = []
        for x, wx in angular:
            cosine = 2 * x - 1
            shift = total_momentum * total_momentum / 4
            k1 = sqrt(k * k + shift + k * total_momentum * cosine)
            k2 = sqrt(k * k + shift - k * total_momentum * cosine)
            pair = []
            for kk in (k1, k2):
                xi = kk * kk / 2 - mu
                gap = gap_at(kk)
                energy = hypot(xi, gap)
                pair.append((sqrt((1 + xi / energy) / 2), sqrt((1 - xi / energy) / 2), energy))
            (u1, v1, e1), (u2, v2, e2) = pair
            entries.append((wx, u1 * u2 - v1 * v2, u1 * u2 + v1 * v2, e1 + e2))
        table.append(entries)
    return table


def averaged_responses(table, omega):
    """Angle-averaged chi_11, chi_22 and the odd cross factor at each radial node."""
    rows = []
    for entries in table:
        a11 = a22 = a12 = 0.0
        minimum = float("inf")
        for wx, minus, plus, total in entries:
            minimum = min(minimum, total)
            denominator = total * total - omega * omega
            a11 += wx * minus * minus * total / denominator
            a22 += wx * plus * plus * total / denominator
            a12 += wx * minus * plus * omega / denominator
        rows.append((a11, a22, a12, minimum))
    return rows


def coupled_operator(kernel, grid, responses):
    n = len(grid)
    matrix = [[0.0] * (2 * n) for _ in range(2 * n)]
    for i in range(n):
        for j, (k, w) in enumerate(grid):
            coupling = kernel[i][j] * w * k * k
            a11, a22, a12, _ = responses[j]
            matrix[i][j] = (1.0 if i == j else 0.0) - coupling * a11
            # Real symmetric form: the cross block carries the same sign on both
            # sides, so the coupling lowers the determinant.
            matrix[i][n + j] = -coupling * a12
            matrix[n + i][j] = -coupling * a12
            matrix[n + i][n + j] = (1.0 if i == j else 0.0) - coupling * a22
    return matrix


def branch_frequency(grid, angular, kernel, gap_at, mu, total_momentum):
    """First zero of the coupled determinant above zero frequency at this momentum."""
    table = coherence_table(grid, angular, gap_at, mu, total_momentum)
    continuum = min(r[3] for r in averaged_responses(table, 0.0))

    def sign_at(omega):
        return determinant_sign(coupled_operator(kernel, grid,
                                                 averaged_responses(table, omega)))

    points = 25
    window = [continuum * (0.002 + 0.995 * step / (points - 1)) for step in range(points)]
    previous = sign_at(window[0])
    for low, high in zip(window, window[1:]):
        if sign_at(high) != previous:
            for _ in range(40):
                mid = (low + high) / 2
                if sign_at(mid) == previous:
                    low = mid
                else:
                    high = mid
            return (low + high) / 2, continuum
    raise ArithmeticError(f"No branch zero found below the continuum at Q={total_momentum}")


def saddle_at(grid, kernel, binding, mu):
    xi = [p * p / 2 - mu for p, _ in grid]
    field = solve(kernel, grid, xi, "HS")
    anomalous = [d / (2 * hypot(x, d)) for x, d in zip(xi, field)]
    return gap_evaluator(grid, anomalous), field


def speed_measurement(grid, angular, kernel, gap_at, mu, momenta):
    speeds = []
    for q in momenta:
        omega, continuum = branch_frequency(grid, angular, kernel, gap_at, mu, q)
        speeds.append(omega / q)
        report(f"SR2-Q-{mu:.6g}-{q}", 0 < omega < continuum,
               f"Goldstone branch at mu={mu:.8g}, Q={q}: omega={omega:.10g}, below "
               f"the continuum edge {continuum:.10g}; phase speed {omega / q:.8g}")
    return speeds


def main():
    print("id\tverdict\tdetail")
    grid, kernel, binding, mu, field, anomalous = build_saddle()
    angular = gauss(12)
    gap_at = gap_evaluator(grid, anomalous)

    # Consistency of the evaluator with the saddle on the grid itself.
    worst = max(abs(gap_at(p) - d) for (p, _), d in zip(grid, field))
    report("SR2-Q1", worst < 1e-10,
           f"The gap-equation evaluator reproduces the saddle gap on the grid to "
           f"{worst:.3g}")

    momenta = (0.002, 0.004, 0.008)
    speeds = speed_measurement(grid, angular, kernel, gap_at, mu, momenta)

    # The finite-momentum responses must reduce to the committed zero-momentum
    # forms: compare the angle-averaged responses at a vanishing momentum with
    # the direct two-level values on the grid.
    tiny = coherence_table(grid, angular, gap_at, mu, 1e-9)
    probe = 0.01
    reduced = averaged_responses(tiny, probe)
    worst_reduction = 0.0
    for (p, _), (a11, a22, a12, _) in zip(grid, reduced):
        x = p * p / 2 - mu
        e = hypot(x, gap_at(p))
        den = 4 * e * e - probe * probe
        worst_reduction = max(worst_reduction,
                              abs(a11 - (x / e) ** 2 * 2 * e / den),
                              abs(a22 - 2 * e / den),
                              abs(a12 - (x / e) * probe / den))
    report("SR2-Q5", worst_reduction < 1e-7,
           f"At vanishing total momentum the averaged responses reduce to the "
           f"committed zero-momentum forms within {worst_reduction:.3g}")

    # Richardson extrapolation of the speed to zero momentum against the
    # projected-action Bogoliubov prediction sqrt((e + 2 mu)/2).
    extrapolated = speeds[0] + (speeds[0] - speeds[1]) / 3
    predicted = sqrt((binding + 2 * mu) / 2)
    agreement = abs(extrapolated / predicted - 1)
    report("SR2-Q2", agreement < 0.05,
           f"Extrapolated sound speed {extrapolated:.8g} against the leading "
           f"projected-action prediction sqrt((e+2mu)/2) = {predicted:.8g}: "
           f"relative difference {agreement:.3g}, at the accuracy expected of "
           f"leading-order matching at this density")
    curvature = (speeds[2] - speeds[0]) / speeds[0]
    report("SR2-Q3", abs(curvature) < 0.2,
           f"The branch is close to linear on the sampled momenta: the phase speed "
           f"changes by the relative fraction {curvature:.3g} between Q=0.002 and "
           f"Q=0.008")

    # Closer to the dilute limit the leading matching must improve: at a more
    # negative chemical potential the condensate is thinner and the measured
    # speed approaches the prediction.
    dilute_mu = -0.4 * binding
    dilute_gap, _ = saddle_at(grid, kernel, binding, dilute_mu)
    dilute_speeds = speed_measurement(grid, angular, kernel, dilute_gap, dilute_mu,
                                      (0.002, 0.004))
    dilute_extrapolated = dilute_speeds[0] + (dilute_speeds[0] - dilute_speeds[1]) / 3
    dilute_predicted = sqrt((binding + 2 * dilute_mu) / 2)
    dilute_agreement = abs(dilute_extrapolated / dilute_predicted - 1)
    report("SR2-Q4", dilute_agreement < agreement,
           f"At the thinner condensate the measured speed {dilute_extrapolated:.8g} "
           f"against the prediction {dilute_predicted:.8g} differs by the relative "
           f"fraction {dilute_agreement:.3g}, smaller than at the benchmark: "
           f"consistent with the leading matching improving toward the dilute limit")
    with open("sol/results/sound_values.tsv", "w", encoding="ascii") as stream:
        print("quantity\tvalue", file=stream)
        print(f"sound_speed_extrapolated\t{extrapolated:.10g}", file=stream)
        print(f"sound_speed_predicted\t{predicted:.10g}", file=stream)
        print(f"sound_relative_difference\t{agreement:.10g}", file=stream)
        print(f"dilute_relative_difference\t{dilute_agreement:.10g}", file=stream)
        for q, c in zip(momenta, speeds):
            print(f"phase_speed_q_{q}\t{c:.10g}", file=stream)


if __name__ == "__main__":
    main()
