"""Two-sided Matsubara bounds for the projected, linearized pairing equation.

The even kernel between positive Matsubara labels n,m is S[|n-m|]+S[n+m+1],
weighted on the right by T k^2 w/(omega_m^2+xi_k^2). The odd kernel uses a
difference. The right weight makes each block similar to a real symmetric
operator. The core is a principal matrix; the omitted tail weight is known
from the scalar thermal Matsubara sum. A two-by-two norm bound includes that
tail without replacing the high-frequency interaction by its static limit.
"""

from math import hypot, log1p, pi, sqrt

from pairing import (CHARGED, CHARGED_MASS, NEUTRAL, NEUTRAL_MASS, TRIPLET_REPULSION,
                     gauss, radius, report)
from screening import C_SCR, MU, occupation, polarization_table, radial_grid, thermal_weight


MASS_TO_CUTOFF = 1e6
SINGLET_BOUND = NEUTRAL - 2 * CHARGED
TRIPLET_BOUND = max(abs(NEUTRAL + 2 * CHARGED - TRIPLET_REPULSION), TRIPLET_REPULSION)


def kernels(temperature, transfers, grid, q_intervals):
    qgrid = [2 * j / q_intervals for j in range(q_intervals + 1)]
    zero = [shift for _, shift in polarization_table(temperature, qgrid)]
    occupied = [(k, w * k * occupation(k, temperature)) for k, w in radial_grid()]
    geometry = []
    for p, _ in grid:
        for k, _ in grid:
            terms = []
            for x, w in grid:
                q2 = (p - k)**2 + 4 * p * k * x
                table_x = sqrt(q2) * q_intervals / 2
                j = int(table_x)
                terms.append((q2, j, table_x - j, w))
            geometry.append(terms)
    output = []
    for f in range(transfers):
        nu = 2 * pi * temperature * f
        if f:
            shift = [0.0]
            for q in qgrid[1:]:
                size = (nu / q)**2
                term = sum(w * log1p(2 * k * q / ((k - q / 2)**2 + size)) for k, w in occupied)
                shift.append(C_SCR * term / (2 * pi**2 * q))
        else:
            shift = zero
        retardation = (nu / MASS_TO_CUTOFF)**2
        angular = []
        for terms in geometry:
            total = 0.0
            for q2, j, alpha, w in terms:
                d = q2 + retardation + shift[j] + alpha * (shift[j + 1] - shift[j])
                total += w * (NEUTRAL * NEUTRAL_MASS**2 / (NEUTRAL_MASS**2 + d) -
                              2 * CHARGED * CHARGED_MASS**2 / (CHARGED_MASS**2 + d))
            angular.append(total)
        output.append(angular)
    return output


def weights(temperature, count, grid):
    return [w * p * p * temperature / (((2*m + 1) * pi * temperature)**2 + (p*p/2 - MU)**2)
            for m in range(count) for p, w in grid]


def even_matrix(core, count, nodes):
    return [[core[abs(n - m)][i * nodes + j] + core[n + m + 1][i * nodes + j]
             for m in range(count) for j in range(nodes)]
            for n in range(count) for i in range(nodes)]


def upper(core, bound, core_weight, tail_weight):
    tail = 2 * bound * tail_weight
    mixed = 2 * bound * sqrt(core_weight * tail_weight)
    return (core + tail + hypot(core - tail, 2 * mixed)) / 2


def evaluate(temperature, count, nodes, q_intervals):
    grid = gauss(nodes)
    core = kernels(temperature, 2 * count, grid, q_intervals)
    minimum, maximum = min(map(min, core)), max(map(max, core))
    if not 0 < minimum < maximum <= SINGLET_BOUND:
        raise ArithmeticError(f"Unexpected finite-core attraction bounds: {minimum}, {maximum}")
    w = weights(temperature, count, grid)
    core_weight = sum(w)
    all_weight = sum(thermal_weight(grid, temperature)) / 2
    tail_weight = all_weight - core_weight
    if not 0 < tail_weight < core_weight:
        raise ArithmeticError(f"Unresolved positive Matsubara tail at T={temperature}: {tail_weight}")
    root = radius(even_matrix(core, count, nodes), w)
    odd = upper((maximum - minimum) * core_weight, SINGLET_BOUND, core_weight, tail_weight)
    return (root - 1e-12, upper(root + 1e-12, SINGLET_BOUND, core_weight, tail_weight),
            odd, 2 * TRIPLET_BOUND * all_weight)


def main():
    print("id\tverdict\tdetail")
    temperature = 0.008090938223
    grid = gauss(12)
    zero, = kernels(temperature, 1, grid, 40)
    nodes = len(grid)
    static = radius([zero[i:i + nodes] for i in range(0, len(zero), nodes)],
                    thermal_weight(grid, temperature))
    sample = weights(temperature, 4, grid)
    summed = [2 * sum(sample[j::nodes]) for j in range(nodes)]
    base = radius([zero[i:i + nodes] for i in range(0, len(zero), nodes)], summed)
    flattened = radius(even_matrix([zero] * 8, 4, nodes), sample)
    report("SR2-K1", abs(static - 1) < 2e-3 and abs(base - flattened) < 1e-11,
           f"Static all-frequency root {static:.8g} at the committed static onset; "
           f"constant-transfer finite matrix reproduces the summed-weight root to {abs(base - flattened):.3g}")

    low, high = 0.011, 0.0135
    limits = []
    for temp in (low, high):
        fine = evaluate(temp, 112, 18, 80)
        coarse = evaluate(temp, 96, 14, 60)
        limits.append(fine)
        report(f"SR2-K{'2' if temp == low else '3'}",
               (fine[0] > 1 and coarse[0] > 1 if temp == low else fine[1] < 1 and coarse[1] < 1)
               and max(fine[2:]) < 1 and max(coarse[2:]) < 1,
               f"T={temp:g}: even singlet interval [{fine[0]:.8g}, {fine[1]:.8g}], "
               f"odd-singlet and triplet upper bounds {fine[2]:.8g}, {fine[3]:.8g}; "
               f"the coarser grids give the same threshold verdict")
    with open("sol/results/pair_frequency_values.tsv", "w", encoding="ascii") as stream:
        print("temperature\tcore_lower\tfull_upper\todd_upper\ttriplet_upper", file=stream)
        for temp, entries in zip((low, high), limits):
            print("\t".join(f"{x:.10g}" for x in (temp, *entries)), file=stream)


if __name__ == "__main__":
    main()
