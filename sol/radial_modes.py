"""CVODE shooting tests for adiabatic radial pulsations of the pair-fluid spheres."""

from summarize2 import row
from pairing import report
from sundials import solve


FINE_SURFACE = 1e-6


def shoot(central, parameter, surface, tolerance, profile=False):
    flags = ("profile",) if profile else ()
    return solve(5, "radial", central, parameter, surface, tolerance, *flags)


def zero(function, low, high):
    left, right = function(low), function(high)
    if (left > 0) == (right > 0):
        raise ArithmeticError(f"Unbracketed radial shooting root: {low}: {left}, {high}: {right}")
    for _ in range(25):
        mid = (low + high) / 2
        if (function(mid) > 0) == (left > 0):
            low = mid
        else:
            high = mid
    return (low + high) / 2


def mode(central, low, high, surface, tolerance, check_shape=False):
    strength = zero(lambda trial: shoot(central, trial, surface, tolerance)[-1][-1], low, high)
    states = shoot(central, strength, surface, tolerance, profile=check_shape)
    radius, _, mass, _, _ = states[-1]
    zeta = [state[3] for state in states[:-1]]
    nodes = sum((a > 0) != (b > 0) for a, b in zip(zeta, zeta[1:]))
    # Rescale interior time to a lapse matched to the exterior Schwarzschild solution.
    return strength * (1 - 2 * mass / radius), nodes


def main():
    print("id\tverdict\tdetail")
    cases = ((0.2, 0.0, 0.5, 0), (0.45, -0.5, 0.0, 0),
             (0.2, 2.0, 4.0, 1), (0.45, 4.0, 5.0, 1))
    fine, drift = [], []
    for central, low, high, expected in cases:
        value, nodes = mode(central, low, high, FINE_SURFACE, 1e-11, check_shape=True)
        coarse, _ = mode(central, low, high, 2e-5, 1e-10)
        if nodes != expected:
            raise ArithmeticError(f"At rho={central}, root {value} has {nodes} sampled nodes, expected {expected}")
        fine.append(value)
        drift.append(abs(coarse / value - 1))

    report("SR2-J1", fine[0] > 0 > fine[1] and all(x > 0 for x in fine[2:]),
           f"Exterior-time fundamental squared frequencies {fine[0]:.9g} and "
           f"{fine[1]:.9g} on either side of the mass peak; first overtones "
           f"{fine[2]:.9g} and {fine[3]:.9g} are positive; sampled node counts zero and one")
    report("SR2-J2", max(drift) < 1e-4,
           f"Reducing the surface density cutoff and tightening CVODE "
           f"tolerances changes all four squared frequencies by at most {max(drift):.3g} relative")

    critical = zero(lambda central: shoot(central, 0.0, FINE_SURFACE, 1e-11)[-1][-1], 0.28, 0.36)
    peak = float(row("maxmass_values", "peak_central_density")[0])
    offset = abs(critical / peak - 1)
    report("SR2-J3", offset < 1e-4,
           f"Zero-frequency shooting root at central density {critical:.9g} agrees "
           f"with the separately maximized mass curve to {offset:.3g} relative")
    with open("sol/results/radial_values.tsv", "w", encoding="ascii") as out:
        print("quantity\tvalue", file=out)
        for name, value in zip(("fundamental_low", "fundamental_high", "overtone_low",
                                "overtone_high", "critical_density"), (*fine, critical)):
            print(f"{name}\t{value:.12g}", file=out)


if __name__ == "__main__":
    main()
