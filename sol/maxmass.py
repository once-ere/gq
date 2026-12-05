"""Mass curve of the pair-fluid sphere: maximum mass and the stability turning point.

The fluid is the committed pair fluid, P = K rhoM^2 and rho = rhoM + P, in geometric
units K = G = 1. The TOV equations are integrated in the regular variable
y = sqrt(P) = rhoM across central densities spanning the weak-field Lane-Emden regime
into the relativistic regime. The gravitational mass has a maximum on this
one-parameter family; the standard static stability criterion makes the turning
point d M / d rho_c = 0 the onset of instability, so configurations beyond the peak
are unstable by that necessary condition. The dilute matching of this equation of
state holds only where the quartic pressure is small against the rest term; near the
peak the ratio is of order one, so the peak characterizes the extrapolated fluid,
not a derived property of the microscopic model.
"""

from math import pi, sqrt

from pairing import report
from sourced_gravity import sphere


def scan(densities, steps):
    return [(rho, *sphere(rho, steps)) for rho in densities]


def refine_peak(low, high, steps, iterations=14):
    """Golden-section maximization of the mass over the central density."""
    golden = (sqrt(5.0) - 1) / 2
    a, b = low, high
    x1 = b - golden * (b - a)
    x2 = a + golden * (b - a)
    f1 = sphere(x1, steps)[1]
    f2 = sphere(x2, steps)[1]
    for _ in range(iterations):
        if f1 < f2:
            a, x1, f1 = x1, x2, f2
            x2 = a + golden * (b - a)
            f2 = sphere(x2, steps)[1]
        else:
            b, x2, f2 = x2, x1, f1
            x1 = b - golden * (b - a)
            f1 = sphere(x1, steps)[1]
    peak_density = (a + b) / 2
    return peak_density, sphere(peak_density, steps)


def main():
    print("id\tverdict\tdetail")
    densities = [1e-4 * (10 ** (j / 6)) for j in range(25)]  # up to 1e0
    coarse = scan(densities, 8000)
    masses = [m for _, _, m in coarse]
    rising = [i for i in range(len(masses) - 1) if masses[i + 1] > masses[i]]
    report("SR2-T1", rising and rising[-1] + 1 < len(masses) - 1,
           f"The mass of the pair-fluid sphere rises and then falls across the "
           f"scanned central densities: an interior maximum exists on "
           f"[{densities[0]:.3g}, {densities[-1]:.3g}]")

    top = rising[-1] + 1
    peak_density, (radius, mass) = refine_peak(densities[top - 1], densities[top + 1], 16000)
    compactness = 2 * mass / radius
    report("SR2-T2", 0 < compactness < 1,
           f"Maximum mass {mass:.6g} at central rest-mass density {peak_density:.6g}, "
           f"radius {radius:.6g}, compactness 2M/R = {compactness:.6g}")

    # Resolution control on the peak quantities.
    peak_density_c, (radius_c, mass_c) = refine_peak(densities[top - 1], densities[top + 1], 8000)
    drift = max(abs(mass / mass_c - 1), abs(peak_density / peak_density_c - 1))
    report("SR2-T3", drift < 5e-3,
           f"Halving the integration steps moves the peak mass and density by at "
           f"most {drift:.3g} relative")

    # The turning point separates the rising branch from the falling branch: by
    # the standard static criterion the falling branch is unstable. The dilute
    # matching is quantified by the central pressure-to-rest ratio at the peak.
    validity = peak_density  # P/rhoM = K rhoM = rhoM in these units
    report("SR2-T4", validity > 0.1,
           f"At the peak the central quartic-to-rest pressure ratio is "
           f"{validity:.3g}: the maximum lies outside the dilute matching regime "
           f"and characterizes the extrapolated fluid")

    with open("sol/results/maxmass_curve.tsv", "w", encoding="ascii") as stream:
        print("central_density\tradius\tmass", file=stream)
        for rho, radius_i, mass_i in coarse:
            print(f"{rho:.8g}\t{radius_i:.8g}\t{mass_i:.8g}", file=stream)
    with open("sol/results/maxmass_values.tsv", "w", encoding="ascii") as stream:
        print("quantity\tvalue", file=stream)
        print(f"peak_central_density\t{peak_density:.8g}", file=stream)
        print(f"peak_mass\t{mass:.8g}", file=stream)
        print(f"peak_radius\t{radius:.8g}", file=stream)
        print(f"peak_compactness\t{compactness:.8g}", file=stream)


if __name__ == "__main__":
    main()
