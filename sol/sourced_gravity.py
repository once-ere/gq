"""Independent integration of the pair-fluid FLRW and static sphere.

Twin of sol/sourced_gravity.wls with an implicit trapezoid integrator. The fluid is
the dilute pair fluid: energy density rho = rhoM + P and pressure P = rhoM^2 in units
where the quartic coefficient and Newton's constant are one, with rhoM the rest-mass
density (so P = K rhoM^2 with K = 1). The flat FLRW with conserved pair number has the
closed form a^3 = (3A/4)(t + c)^2 - B/A; the weak-field sphere is the index-one
Lane-Emden polytrope with radius sqrt(pi/2) and mass 4 pi^2 rhoC/(2 pi)^(3/2).
"""

from math import pi, sin, sqrt

from pairing import report


def trapezoid_step(state, r, dr, derivative):
    """One implicit trapezoid step with fixed-point iteration."""
    now = derivative(r, state)
    guess = [s + dr * d for s, d in zip(state, now)]
    for _ in range(50):
        nxt = derivative(r + dr, guess)
        new = [s + dr * (a + b) / 2 for s, a, b in zip(state, now, nxt)]
        change = max(abs(a - b) for a, b in zip(new, guess))
        guess = new
        if change < 1e-15:
            return guess
    raise ArithmeticError(f"Implicit step did not converge at {r}")


def flrw(a_final, steps):
    """Integrate the sourced flat FLRW (A = B = 1) and return a(t) samples."""

    def derivative(_, state):
        a = state[0]
        return [a * sqrt((a**-3 + a**-6) / 3)]

    samples = []
    state, t = [1.0], 0.0
    dt = 20.0 / steps
    while state[0] < a_final:
        samples.append((t, state[0]))
        state = trapezoid_step(state, t, dt, derivative)
        t += dt
    return samples


def closed_form(t):
    c = 2 * sqrt(2.0 / 3.0)
    return ((3.0 / 4.0) * (t + c) ** 2 - 1.0) ** (1.0 / 3.0)


def sphere(central, steps, profile_path=None):
    """Integrate the TOV equations in the regular variable y = sqrt(P) = rhoM."""

    def derivative(r, state):
        y, mass = state
        if y <= 0:
            return [0.0, 0.0]
        return [-(1 + 2 * y) * (mass + 4 * pi * r**3 * y * y) / (2 * r * (r - 2 * mass)),
                4 * pi * (y + y * y) * r * r]

    rows = []
    state, r = [central, 0.0], 1e-8
    dr = 1.4 / steps
    while state[0] > 1e-6 * central:
        rows.append((r, state[0], state[1]))
        # Near the surface y crosses zero inside a step; halve the step until
        # the implicit update converges and stays positive, then stop cleanly.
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
    if profile_path:
        a_le = sqrt(2 * pi)
        with open(profile_path, "w", encoding="ascii") as stream:
            print("radius\trest_mass_density\tenclosed_mass\tlane_emden_density", file=stream)
            for radius, density, mass in rows[:: max(1, len(rows) // 400)]:
                x = a_le * radius
                analytic = central * (1.0 if x < 1e-8 else sin(x) / x)
                print(f"{radius:.8g}\t{density:.8g}\t{mass:.8g}\t{max(analytic, 0):.8g}",
                      file=stream)
    return r, state[1]


def main():
    print("id\tverdict\tdetail")
    coarse_samples = flrw(3.0, 20000)
    worst_coarse = max(abs(a - closed_form(t)) for t, a in coarse_samples[1:])
    samples = flrw(3.0, 40000)
    worst = max(abs(a - closed_form(t)) for t, a in samples[1:])
    order = worst_coarse / worst
    report("SR2-F1", worst < 5e-8 and 3.3 < order < 4.7,
           f"Implicit-trapezoid FLRW with the pair fluid matches the closed form "
           f"a^3 = (3/4)(t+c)^2 - 1 to {worst:.3g}, and halving the step divides "
           f"the error by {order:.3g}: second-order convergence to the exact solution")

    radius, mass = sphere(1e-4, 60000, "sol/results/sphere_profile.tsv")
    le_radius = sqrt(pi / 2)
    le_mass = 4 * pi**2 * 1e-4 / (2 * pi) ** 1.5
    report("SR2-F2", abs(radius / le_radius - 1) < 1e-3 and abs(mass / le_mass - 1) < 1e-3,
           f"Weak-field sphere radius {radius:.8g} and mass {mass:.8g} match the exact "
           f"Lane-Emden values (ratios {radius / le_radius:.6g}, {mass / le_mass:.6g})")

    strong_radius, strong_mass = sphere(1e-2, 60000)
    report("SR2-F3", abs(strong_radius / 1.2198303957 - 1) < 1e-3 and
           abs(strong_mass / 0.023094568975 - 1) < 1e-3,
           f"Hundredfold central density gives radius {strong_radius:.8g} and mass "
           f"{strong_mass:.8g}, matching the independent IDA integration")


if __name__ == "__main__":
    main()
