"""Coincidence of the mass and particle-number peaks of the pair-fluid spheres.

For a cold one-parameter family of relativistic stars the first law gives
dM = mu_surface dN along the family, so the gravitational mass M and the conserved
particle number N reach their extrema at the same central density; this coincidence
is the structural premise of the static turning-point criterion. Here both peaks are
located independently for the pair fluid (P = rhoM^2, rho = rhoM + P, units K = G = 1).
The rest-mass density rhoM is the conserved number density times the pair rest energy,
so the rest-mass count N = integral of 4 pi r^2 rhoM / sqrt(1 - 2 m(r)/r) dr over the
proper volume serves as the conserved number in those units.
"""

from math import pi, sqrt

from pairing import report
from sourced_gravity import trapezoid_step


def star(central, steps):
    """Radius, gravitational mass and proper rest-mass count of one configuration."""

    def derivative(r, state):
        y, mass, _ = state
        if y <= 0:
            return [0.0, 0.0, 0.0]
        metric = 1 - 2 * mass / r
        return [-(1 + 2 * y) * (mass + 4 * pi * r**3 * y * y) / (2 * r * r * metric),
                4 * pi * (y + y * y) * r * r,
                4 * pi * y * r * r / sqrt(metric)]

    state, r = [central, 0.0, 0.0], 1e-8
    dr = 1.4 / steps
    while state[0] > 1e-6 * central:
        step = dr
        candidate = None
        while step > dr / 2**24:
            try:
                attempt = trapezoid_step(state, r, step, derivative)
            except ArithmeticError:
                step /= 2
                continue
            if attempt[0] > 0:
                candidate = attempt
                break
            step /= 2
        if candidate is None:
            break
        state = candidate
        r += step
    return r, state[1], state[2]


def peak(values, densities):
    """Quadratic-fit location of the interior maximum of a sampled curve."""
    top = max(range(1, len(values) - 1), key=lambda i: values[i])
    x0, x1, x2 = densities[top - 1], densities[top], densities[top + 1]
    y0, y1, y2 = values[top - 1], values[top], values[top + 1]
    # Vertex of the parabola through the three points around the maximum.
    denominator = (x0 - x1) * (x0 - x2) * (x1 - x2)
    a = (x2 * (y1 - y0) + x1 * (y0 - y2) + x0 * (y2 - y1)) / denominator
    b = (x2 * x2 * (y0 - y1) + x1 * x1 * (y2 - y0) + x0 * x0 * (y1 - y2)) / denominator
    return -b / (2 * a)


def main():
    print("id\tverdict\tdetail")
    densities = [0.22 + 0.02 * j for j in range(11)]  # brackets the committed peak
    rows = [star(rho, 16000) for rho in densities]
    masses = [m for _, m, _ in rows]
    numbers = [n for _, _, n in rows]
    mass_peak = peak(masses, densities)
    number_peak = peak(numbers, densities)
    report("SR2-N1", abs(mass_peak / 0.3182 - 1) < 0.02,
           f"The quadratic-fit mass peak sits at central density {mass_peak:.6g}, "
           f"consistent with the committed golden-section value")
    separation = abs(mass_peak - number_peak) / mass_peak
    report("SR2-N2", separation < 5e-3,
           f"The particle-number peak sits at {number_peak:.6g}: the mass and "
           f"number extrema coincide within {separation:.3g} relative, the "
           f"structural premise of the static turning-point criterion")
    binding = [m - n for m, n in zip(masses, numbers)]
    report("SR2-N3", all(b < 0 for b in binding),
           f"Every sampled configuration is bound: the gravitational mass lies "
           f"below the rest-mass count by {-max(binding):.4g} to {-min(binding):.4g}")
    with open("sol/results/cusp_curve.tsv", "w", encoding="ascii") as stream:
        print("central_density\tmass\trest_mass_count", file=stream)
        for rho, (_, m, n) in zip(densities, rows):
            print(f"{rho:.6g}\t{m:.8g}\t{n:.8g}", file=stream)


if __name__ == "__main__":
    main()
