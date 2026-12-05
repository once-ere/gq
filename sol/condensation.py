"""Three stationarity tests for the model-derived, static singlet kernel."""

import sys
from math import hypot, pi, sqrt

from pairing import benchmark, gauss, kernels, matvec, report


def solve(kernel, grid, xi, procedure):
    # Quasifree variable is the real anomalous density in each time-reversed block.
    weights = [p * p * w for p, w in grid]
    field = [0.1] * len(grid)
    if procedure == "CJT":
        # Coordinate minimization of the quasifree BCS energy on the negative-mu branch.
        anomalous = [0.08] * len(grid)
        for _ in range(1200):
            change = 0.0
            for i, row in enumerate(kernel):
                source = sum(k * w * f for k, w, f in zip(row, weights, anomalous))
                # Solve the scalar variational equation with the diagonal interaction retained.
                diag = row[i] * weights[i]
                fixed = source - diag * anomalous[i]
                lo, hi = 0.0, 0.5
                for _ in range(45):
                    f = (lo + hi) / 2
                    if 2 * xi[i] * f / sqrt(1 - 4 * f * f) - diag * f < fixed:
                        lo = f
                    else:
                        hi = f
                new = (lo + hi) / 2
                change = max(change, abs(new - anomalous[i]))
                anomalous[i] = new
            if change < 1e-12:
                return matvec(kernel, [w * f for w, f in zip(weights, anomalous)])
        raise ArithmeticError("CJT quasifree iteration did not converge")

    for _ in range(1200):
        pairs = []
        for x, d in zip(xi, field):
            energy = hypot(x, d)
            if procedure == "HS":
                pairs.append(d / (2 * energy))
            elif procedure == "KS":
                # Diagonalize the local 2x2 Kohn-Sham BdG matrix by its lower eigenvector.
                ratio = d / (energy + x)
                pairs.append(ratio / (1 + ratio * ratio))
            else:
                raise ValueError(f"Unknown pairing procedure: {procedure}")
        new = matvec(kernel, [w * f for w, f in zip(weights, pairs)])
        if max(abs(a - b) for a, b in zip(field, new)) < 1e-13:
            return new
        field = new
    raise ArithmeticError(f"{procedure} iteration did not converge")


def main():
    print("id\tverdict\tdetail")
    grid = gauss(48)
    kernel = kernels(grid)[0]
    _, binding, _, _, _, _ = benchmark(48)
    # Grand canonical benchmark on the BEC side: the one-particle dispersion is
    # positive, but a two-particle bound state can lower the grand potential.
    chemical_potential = -binding / 4
    xi = [p*p/2 - chemical_potential for p, _ in grid]
    methods = {name: solve(kernel, grid, xi, name) for name in ("HS", "CJT", "KS")}
    field = methods["HS"]
    error = max(abs(a - b) for other in methods.values() for a, b in zip(field, other))
    for name, solution in methods.items():
        report(f"SR-C-{name}", min(solution) > 0.01,
               f"{name} benchmark stationary field minimum={min(solution):.12g}, maximum={max(solution):.12g}")
    report("SR-C1", error < 1e-9,
           f"HS gap stationarity, CJT leading quasifree variational stationarity and pairing-only KS eigenvectors agree to {error:.8g}")

    weights = [p * p * w for p, w in grid]
    energies = [hypot(x, d) for x, d in zip(xi, field)]
    pair = [d / (2 * e) for d, e in zip(field, energies)]
    occupations = [(1 - x/e)/2 for x, e in zip(xi, energies)]
    hs = 2 * sum(w * (d*f + x - e) for w, d, f, x, e in zip(weights, field, pair, xi, energies))
    cjt = 2 * sum(w * (2*x*n - d*f) for w, d, f, x, n in zip(weights, field, pair, xi, occupations))
    density = 2 / pi**2 * sum(w * n for w, n in zip(weights, occupations))
    threshold = 2 * min(energies)
    report("SR-C2", abs(hs - cjt) < 1e-12 and hs < 0 and density > 0,
           f"Paired grand potential relative to normal={hs:.12g}; quasifree energy identity={cjt:.12g}; density in cutoff units={density:.12g}")
    report("SR-C3", threshold > 0,
           f"Minimum quasiparticle energy on grid={threshold/2:.12g}; two-quasiparticle threshold={threshold:.12g}; collective spectrum not tested")
    if len(sys.argv) == 2:
        with open(sys.argv[1], "w", encoding="ascii") as output:
            print("momentum\tgap\ttwo_quasiparticle_energy", file=output)
            for (p, _), d, e in zip(grid, field, energies):
                print(f"{p:.12g}\t{d:.12g}\t{2*e:.12g}", file=output)
    elif len(sys.argv) != 1:
        raise SystemExit("Usage: python3 sol/condensation.py [curve.tsv]")


if __name__ == "__main__":
    main()
