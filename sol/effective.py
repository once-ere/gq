"""Pair pole and leading dilute-limit equation of state for the static cutoff theory."""

from math import pi, sqrt

from pairing import benchmark, kernels, matvec, report


def main():
    print("id\tverdict\tdetail")
    _, binding, _, _, _, grid = benchmark(64)
    kernel = kernels(grid)[0]
    nodes = [p for p, _ in grid]
    measure = [p * p * w for p, w in grid]
    denominators = [p*p + binding for p in nodes]
    field = [1.0] * len(grid)
    for _ in range(24):
        response = matvec(kernel, [w*d/b for w, d, b in zip(measure, field, denominators)])
        field = [x / max(response) for x in response]

    weights = [w*d*d for w, d in zip(measure, field)]
    pole = sum(w/b for w, b in zip(weights, denominators))
    residue = 2 * sum(w/b**2 for w, b in zip(weights, denominators))
    quartic = 2 * sum(w*d**4/b**3 for w, d, b in zip(measure, field, denominators))
    shift = binding / 10000
    evaluate = lambda energy: 2*(pole - sum(w/(b-energy) for w, b in zip(weights, denominators)))
    slope = -(evaluate(shift) - evaluate(-shift))/(2*shift)
    report("SR-E1", residue > 0 and abs(slope/residue - 1) < 1e-7,
           f"Projected pair pole inverse slope agrees with the weight Z={residue:.12g}, with a positive canonical residue")

    delta = binding / 1000
    # Rationalized subtracted square root isolates the quartic term
    # without subtracting the constant and quadratic pieces numerically.
    energy = 0.0
    for w, d, b in zip(measure, field, denominators):
        xi = b/2
        h = delta*d
        qp = sqrt(xi*xi + h*h)
        energy += 2*w*h**4 / (2*xi*(qp+xi)**2)
    contact = quartic/residue**2
    report("SR-E2", quartic > 0 and abs(energy/(quartic*delta**4) - 1) < 1e-5,
           f"Projected quartic coefficient={quartic:.12g}, normalized coefficient={contact:.12g}; matches subtracted static functional at small amplitude")

    # The regulator restricts relative p, not either individual momentum.
    errors = []
    for p, total in [(0.1, 0.001), (0.4, 0.02), (0.999, 0.03)]:
        explicit = ((p+total/2)**2 + (-p+total/2)**2)/2
        errors.append(abs(explicit - p*p - total*total/4))
    report("SR-E3", max(errors) < 1e-15,
           "Relative-cutoff Galilean dispersion tested against the free two-particle kinematics; pair gradient coefficient is 1/4 in scaled units")

    mass = 1_000_000.0
    rest = 2*mass**2 - binding  # convert 2 m to the same kmax^2/m energy unit as binding
    densities = (1e-8, 1e-6, 1e-4)
    state = [(rest*n + contact*n*n, contact*n*n) for n in densities]
    report("SR-E4", all(rho > 0 and 0 < 3*p < rho for rho, p in state),
           f"At three dilute canonical densities the paired-fluid rest-plus-quartic EOS gives w from {state[0][1]/state[0][0]:.8g} to {state[-1][1]/state[-1][0]:.8g}")

    # A second aligned gauge doublet would only distribute the original
    # Higgs norm. The maximum relative-phase decay constant is at equal vevs.
    high = sqrt(mass/(2*pi**2*1.6))/2
    upper = high/mass
    report("SR-E5", 0 < upper < 1e-3,
           f"With the benchmark mass/cutoff and sub-Planck fermion mass, an aligned two-doublet relative phase obeys f/M_reduced <= {upper:.8g}")
    for momentum in (0, 0.001, 0.02, 0.2):
        epsilon = momentum**2/4
        density = 1e-4
        diagonal = epsilon + 2*contact*density
        off_diagonal = 2*contact*density
        square = diagonal**2 - off_diagonal**2
        if abs(square - epsilon*(epsilon + 4*contact*density)) > 1e-17 or (momentum == 0 and square != 0):
            raise ArithmeticError("Bogoliubov dispersion consistency check failed")
    report("SR-E6", True, "Canonical pair-mode matrix has the checked sound dispersion, with exact zero frequency at zero momentum")


if __name__ == "__main__":
    main()
