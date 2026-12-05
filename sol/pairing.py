"""Cutoff partial-wave checks for the static, leading-order nonrelativistic model."""

from math import cos, log1p, pi, sqrt, tanh


# p and the vector masses are in cutoff units. Strengths include m*kmax/(2*pi^2).
NEUTRAL_MASS = 8.0
CHARGED_MASS = 24.0
NEUTRAL = 1.6
CHARGED = NEUTRAL * (NEUTRAL_MASS / CHARGED_MASS) ** 2
TRIPLET_REPULSION = 6 * CHARGED
FERMI_MOMENTUM = 0.1


def report(check, outcome, detail):
    print(f"{check}\t{'verified' if outcome else 'FAILED'}\t{detail}", flush=True)
    if not outcome:
        raise ArithmeticError(f"{check}: {detail}")


def gauss(n):
    """Gauss-Legendre nodes and weights on the model's fixed interval [0, 1]."""
    grid = []
    for j in range(1, n + 1):
        x = cos(pi * (j - 0.25) / (n + 0.5))
        for _ in range(20):
            a, b = 1.0, x
            for i in range(2, n + 1):
                a, b = b, ((2 * i - 1) * x * b - (i - 1) * a) / i
            derivative = n * (a - x * b) / (1 - x * x)
            dx = b / derivative
            if abs(dx) < 1e-15:
                grid.append(((x + 1) / 2, 1 / ((1 - x * x) * derivative**2)))
                break
            x -= dx
        else:
            raise ArithmeticError("Unconverged Legendre node")
    return sorted(grid)


def yukawa_s(p, k, mass):
    """Average of mass^2/(mass^2+|p-k|^2) over the relative angle."""
    a = mass * mass + (p - k) ** 2
    if p * k == 0:
        return mass * mass / a
    return mass * mass * log1p(4 * p * k / a) / (4 * p * k)


def kernels(grid, contact=TRIPLET_REPULSION):
    """Return attractions -V in the two allowed opposite-flavor S waves."""
    neutral = [[NEUTRAL * yukawa_s(p, k, NEUTRAL_MASS) for k, _ in grid] for p, _ in grid]
    charged = [[CHARGED * yukawa_s(p, k, CHARGED_MASS) for k, _ in grid] for p, _ in grid]
    singlet = [[a - 2 * b for a, b in zip(z, w)] for z, w in zip(neutral, charged)]
    triplet = [[a + 2 * b - contact for a, b in zip(z, w)] for z, w in zip(neutral, charged)]
    return singlet, triplet


def matvec(matrix, x):
    return [sum(a * b for a, b in zip(row, x)) for row in matrix]


def radius(positive_kernel, weight):
    """Collatz enclosure of the Perron root; weights are on the columns."""
    x = [1.0] * len(weight)
    for _ in range(100):
        y = matvec(positive_kernel, [a * b for a, b in zip(x, weight)])
        lo, hi = min(b / a for a, b in zip(x, y)), max(b / a for a, b in zip(x, y))
        if lo <= 0:
            raise ValueError("Perron enclosure requires a positive action")
        if hi - lo < 2e-12:
            return (lo + hi) / 2
        x = [a / max(y) for a in y]
    raise ArithmeticError("Perron enclosure did not converge")


def vacuum_weight(grid, binding):
    return [w * p * p / (p * p + binding) for p, w in grid]


def thermal_weight(grid, temperature):
    result = []
    for p, w in grid:
        xi = (p * p - FERMI_MOMENTUM**2) / 2
        susceptibility = tanh(xi / (2 * temperature)) / (2 * xi) if xi else 1 / (4 * temperature)
        result.append(w * p * p * susceptibility)
    return result


def crossing(fn, low, high):
    if not fn(low) > 1 > fn(high):
        raise ValueError("Root not bracketed")
    for _ in range(43):
        mid = (low + high) / 2
        if fn(mid) > 1:
            low = mid
        else:
            high = mid
    return (low + high) / 2


def competing_bounds():
    """Bounds before radial weights, uniform in all p,k in the cutoff.

    Each l>=1 kills the constant in angle. Since |P_l|<=1, subtract the
    kernel at cos(theta)=0 and bound by its slope times the mean |cos(theta)|.
    At l=0 the like-flavor and mediator-ablation matrices differ from a
    negative rank-one matrix by at most the following constant in sup norm.
    A positive eigenvalue of either is therefore bounded by that residual.
    """
    neutral_variation = 4 * NEUTRAL / NEUTRAL_MASS**2
    charged_variation = 8 * CHARGED / CHARGED_MASS**2
    return (
        NEUTRAL / NEUTRAL_MASS**2 + 2 * CHARGED / CHARGED_MASS**2,
        neutral_variation,
        charged_variation,
    )


def benchmark(n):
    grid = gauss(n)
    singlet, triplet = kernels(grid)
    ev0 = [radius(kernel, vacuum_weight(grid, 0)) for kernel in (singlet, triplet)]
    binding = crossing(lambda e: radius(singlet, vacuum_weight(grid, e)), 0, 0.1)
    tc = crossing(lambda t: radius(singlet, thermal_weight(grid, t)), 0.002, 0.08)
    temperature = 0.8 * tc
    weight = thermal_weight(grid, temperature)
    inst = [radius(kernel, weight) for kernel in (singlet, triplet)]
    return ev0, binding, tc, inst, sum(weight), grid


def main():
    print("id\tverdict\tdetail")
    ev0, binding, tc, inst, weight, grid = benchmark(80)
    coarse = benchmark(40)
    angular, like, off = competing_bounds()
    report("SR-P1", ev0[0] > 1.1 and ev0[1] < 0.95 and binding > 0,
           f"Vacuum l=0 thresholds singlet={ev0[0]:.12g}, triplet={ev0[1]:.12g}; singlet binding={binding:.12g}")
    report("SR-P2", max(angular, like, off) < 1 and 2 * CHARGED < TRIPLET_REPULSION,
           f"Vacuum positive-root bounds for l>=1, like l=0, and both opposite l=0 with neutral exchange removed: {angular:.8g}, {like:.8g}, {off:.8g}")
    singlet, original_triplet = kernels(grid, contact=0)
    unmodified = radius(original_triplet, vacuum_weight(grid, 0))
    report("SR-P3", unmodified > ev0[0],
           f"At zero repulsive contact the opposite triplet vacuum threshold exceeds singlet: {unmodified:.12g} versus {ev0[0]:.12g}")
    report("SR-P4", inst[0] > 1 and inst[1] < 1 and weight * max(angular, like, off) < 1,
           f"At fixed chemical potential and T=0.8 Tc, singlet root={inst[0]:.12g}, triplet={inst[1]:.12g}; Tc={tc:.12g}; other and ablation bounds at most {weight * max(angular, like, off):.8g}")
    error = max(abs(binding - coarse[1]), abs(tc - coarse[2]))
    report("SR-P5", error < 2e-8,
           f"Gauss-Legendre refinement 40 to 80 nodes; max absolute shift in binding or Tc={error:.8g}")
    # Cross-check the exact angular average directly at separated and forward momenta.
    errors = [abs(yukawa_s(p, k, NEUTRAL_MASS) - sum(
        w * NEUTRAL_MASS**2 / (NEUTRAL_MASS**2 + p*p + k*k - 2*p*k*(2*x-1))
        for x, w in grid)) for p, k in [(0, 0.7), (0.9, 1), (1, 1)]]
    report("SR-P6", max(errors) < 2e-13,
           f"Analytic S-wave angular projection agrees with direct Gauss integration; max error={max(errors):.8g}")

    # Recover the Schrödinger eigenfunction from the denominator-weighted
    # equation and check its residual, rather than only the crossing scalar.
    weights = vacuum_weight(grid, binding)
    state = [1.0] * len(grid)
    for _ in range(16):
        updated = matvec(singlet, [w*d for w, d in zip(weights, state)])
        norm = max(updated)
        state = [d/norm for d in updated]
    psi = [d/(p*p+binding) for d, (p, _) in zip(state, grid)]
    equation = matvec(singlet, [w*p*p*d for d, (p, w) in zip(psi, grid)])
    residual = max(abs((p*p+binding)*d - f) for d, f, (p, _) in zip(psi, equation, grid))
    report("SR-P7", residual < 3e-12,
           f"Reconstructed radial bound state satisfies the direct Schrödinger equation with residual={residual:.8g}")


if __name__ == "__main__":
    main()
