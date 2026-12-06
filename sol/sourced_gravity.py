"""Independent integration of the pair-fluid FLRW and static sphere.

Twin of sol/sourced_gravity.wls with the pure-Rust CVODE integrator. The fluid is
the dilute pair fluid: energy density rho = rhoM + P and pressure P = rhoM^2 in units
where the quartic coefficient and Newton's constant are one, with rhoM the rest-mass
density (so P = K rhoM^2 with K = 1). The flat FLRW with conserved pair number has the
closed form a^3 = (3A/4)(t + c)^2 - B/A; the weak-field sphere is the index-one
Lane-Emden polytrope with radius sqrt(pi/2) and mass 4 pi^2 rhoC/(2 pi)^(3/2).
"""

from math import pi, sin, sqrt

from pairing import report
from sundials import solve


def closed_form(t):
    c = 2 * sqrt(2.0 / 3.0)
    return ((3.0 / 4.0) * (t + c) ** 2 - 1.0) ** (1.0 / 3.0)


def sphere(central, tolerance, profile_path=None):
    """Return the CVODE surface radius, gravitational mass, and proper rest mass."""
    options = ("profile",) if profile_path else ()
    rows = solve(4, "sphere", central, tolerance, *options)
    if profile_path:
        a_le = sqrt(2 * pi)
        with open(profile_path, "w", encoding="ascii") as stream:
            print("radius\trest_mass_density\tenclosed_mass\tlane_emden_density", file=stream)
            print(f"0\t{central:.8g}\t0\t{central:.8g}", file=stream)
            for radius, density, mass, _ in rows:
                x = a_le * radius
                analytic = central * sin(x) / x
                print(f"{radius:.8g}\t{density:.8g}\t{mass:.8g}\t{max(analytic, 0):.8g}",
                      file=stream)
    radius, _, mass, proper_mass = rows[-1]
    return radius, mass, proper_mass


def main():
    print("id\tverdict\tdetail")
    coarse = max(abs(a - closed_form(t)) for t, a in solve(2, "flrw", 1e-7))
    worst = max(abs(a - closed_form(t)) for t, a in solve(2, "flrw", 1e-12))
    report("SR2-F1", worst < 1e-9 and worst < coarse / 10,
           f"Pure-Rust CVODE FLRW matches the closed form a^3 = (3/4)(t+c)^2 - 1 "
           f"to an absolute error of {worst:.3g} over the sampled times; "
           f"tightening the tolerance reduced it from {coarse:.3g}")

    radius, mass, _ = sphere(1e-4, 1e-11, "sol/results/sphere_profile.tsv")
    le_radius = sqrt(pi / 2)
    le_mass = 4 * pi**2 * 1e-4 / (2 * pi) ** 1.5
    report("SR2-F2", abs(radius / le_radius - 1) < 1e-3 and abs(mass / le_mass - 1) < 1e-3,
           f"Weak-field sphere radius {radius:.8g} and mass {mass:.8g} match the exact "
           f"Lane-Emden values (ratios {radius / le_radius:.6g}, {mass / le_mass:.6g})")

    strong_radius, strong_mass, _ = sphere(1e-2, 1e-11)
    report("SR2-F3", abs(strong_radius / 1.2198303957 - 1) < 1e-5 and
           abs(strong_mass / 0.023094568975 - 1) < 1e-5,
           f"Hundredfold central density gives radius {strong_radius:.8g} and mass "
           f"{strong_mass:.8g}, matching the independent IDA integration")


if __name__ == "__main__":
    main()
