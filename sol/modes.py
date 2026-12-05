"""Collective pair response at the condensed saddle: Goldstone zero and coupled modes.

At the committed zero-temperature saddle (gap field d(p), dispersion xi_p, quasiparticle
energy E_p), each momentum is an independent two-level system of splitting 2 E_p. For a
perturbation of the pair field written as real (amplitude, index 1) and imaginary
(phase, index 2) parts, the exact two-level response of the half-expectations F_i at
zero total momentum is

    chi_11(p, omega) = (xi_p/E_p)^2 2 E_p / (4 E_p^2 - omega^2)   amplitude channel
    chi_22(p, omega) =              2 E_p / (4 E_p^2 - omega^2)   phase channel
    chi_12(p, omega) = -chi_21 = i (xi_p/E_p) omega / (4 E_p^2 - omega^2)

The normalization is fixed by chi_22(p, 0) = 1/(2 E_p), which turns the static phase
pole condition det(1 - K chi) = 0 into exactly the gap equation: the Goldstone zero of
the projected global-phase symmetry. The amplitude check chi_11(p, 0) = xi_p^2/(2E_p^3)
equals d(d_p/2E_p)/dd_p. The coupled 2x2-block determinant is real after conjugating
the phase block by the imaginary unit, and its zeros on (0, 2 min E_p) are the
collective modes of this projected, zero-momentum, collisionless linearization.
"""

from math import hypot

from condensation import solve
from pairing import benchmark, gauss, kernels, report


def build_saddle():
    grid = gauss(48)
    kernel = kernels(grid)[0]
    _, binding, _, _, _, _ = benchmark(48)
    xi = [p * p / 2 + binding / 4 for p, _ in grid]
    field = solve(kernel, grid, xi, "HS")
    return grid, kernel, xi, field


def coupled_operator(kernel, grid, xi, field, omega):
    """Real symmetric-form 2x2-block operator 1 - K chi(omega) with the measure.

    Conjugating the phase block by the imaginary unit turns the blocks
    [[A, iB], [-iB, C]] into [[A, -B], [-B, C]], with the cross block carrying
    the SAME sign on both sides, so that the determinant is det(AC - B^2)-like.
    An earlier form placed the cross blocks antisymmetrically, which flips the
    sign of the coupling contribution; the correction is recorded in the
    provenance and the committed conclusions were re-verified after it.
    """
    n = len(grid)
    energies = [hypot(x, d) for x, d in zip(xi, field)]
    amplitude, phase, cross = [], [], []
    for x, e in zip(xi, energies):
        denominator = 4 * e * e - omega * omega
        amplitude.append((x / e) ** 2 * 2 * e / denominator)
        phase.append(2 * e / denominator)
        cross.append((x / e) * omega / denominator)
    matrix = [[0.0] * (2 * n) for _ in range(2 * n)]
    for i in range(n):
        for j, (k, w) in enumerate(grid):
            coupling = kernel[i][j] * w * k * k
            matrix[i][j] = (1.0 if i == j else 0.0) - coupling * amplitude[j]
            matrix[i][n + j] = -coupling * cross[j]
            matrix[n + i][j] = -coupling * cross[j]
            matrix[n + i][n + j] = (1.0 if i == j else 0.0) - coupling * phase[j]
    return matrix, energies


def phase_operator(kernel, grid, xi, field, omega):
    """Decoupled phase-channel operator, used at and near zero frequency."""
    energies = [hypot(x, d) for x, d in zip(xi, field)]
    rows = []
    for i, row in enumerate(kernel):
        entries = []
        for j, (k, w) in enumerate(grid):
            e = energies[j]
            chi = 2 * e / (4 * e * e - omega * omega)
            entries.append((1.0 if i == j else 0.0) - row[j] * w * k * k * chi)
        rows.append(entries)
    return rows


def smallest_singular(matrix):
    """Smallest singular value by inverse power iteration on the Gram matrix."""
    n = len(matrix)
    gram = [[sum(matrix[k][i] * matrix[k][j] for k in range(n)) for j in range(n)]
            for i in range(n)]

    def solve_linear(a, b):
        a = [row[:] for row in a]
        b = b[:]
        for col in range(n):
            pivot = max(range(col, n), key=lambda r: abs(a[r][col]))
            a[col], a[pivot] = a[pivot], a[col]
            b[col], b[pivot] = b[pivot], b[col]
            for r in range(col + 1, n):
                factor = a[r][col] / a[col][col]
                for c in range(col, n):
                    a[r][c] -= factor * a[col][c]
        x = [0.0] * n
        for r in range(n - 1, -1, -1):
            x[r] = (b[r] - sum(a[r][c] * x[c] for c in range(r + 1, n))) / a[r][r]
        return x

    vector = [1.0] * n
    for _ in range(60):
        new = solve_linear(gram, vector)
        norm = max(abs(v) for v in new)
        new = [v / norm for v in new]
        if max(abs(a - b) for a, b in zip(new, vector)) < 1e-13:
            vector = new
            break
        vector = new
    rayleigh = sum(v * sum(g * u for g, u in zip(row, vector))
                   for v, row in zip(vector, gram)) / sum(v * v for v in vector)
    return max(rayleigh, 0.0) ** 0.5


def determinant_sign(matrix, with_magnitude=False):
    """Determinant sign (and log magnitude) by elimination with partial pivoting."""
    from math import log10
    a = [row[:] for row in matrix]
    n = len(a)
    sign = 1.0
    magnitude = 0.0
    for col in range(n):
        pivot = max(range(col, n), key=lambda r: abs(a[r][col]))
        if pivot != col:
            a[col], a[pivot] = a[pivot], a[col]
            sign = -sign
        value = a[col][col]
        if value == 0:
            return (0.0, float("-inf")) if with_magnitude else 0.0
        if value < 0:
            sign = -sign
        magnitude += log10(abs(value))
        for r in range(col + 1, n):
            factor = a[r][col] / value
            for c in range(col, n):
                a[r][c] -= factor * a[col][c]
    return (sign, magnitude) if with_magnitude else sign


def locate_modes(kernel, grid, xi, field, threshold):
    """Signed scan of the coupled determinant on the sub-threshold window."""
    points = 48
    window = [threshold * (0.02 + 0.9775 * step / (points - 1)) for step in range(points)]
    scan = []
    for omega in window:
        matrix, _ = coupled_operator(kernel, grid, xi, field, omega)
        scan.append(determinant_sign(matrix, with_magnitude=True))
    zeros = []
    for (w0, (s0, _)), (w1, (s1, _)) in zip(zip(window, scan), zip(window[1:], scan[1:])):
        if s0 * s1 < 0:
            low, high = w0, w1
            for _ in range(40):
                mid = (low + high) / 2
                matrix, _ = coupled_operator(kernel, grid, xi, field, mid)
                if determinant_sign(matrix) == s0:
                    low = mid
                else:
                    high = mid
            zeros.append((low + high) / 2)
    return zeros, min(magnitude for _, magnitude in scan)


def main():
    print("id\tverdict\tdetail")
    grid, kernel, xi, field = build_saddle()
    energies = [hypot(x, d) for x, d in zip(xi, field)]
    threshold = 2 * min(energies)

    smallest = smallest_singular(phase_operator(kernel, grid, xi, field, 0.0))
    report("SR2-M1", smallest < 1e-7,
           f"Static phase-channel operator has a null direction to saddle precision "
           f"(smallest singular value {smallest:.3g} against unit identity scale): "
           f"the Goldstone zero of the projected phase symmetry")

    above = smallest_singular(phase_operator(kernel, grid, xi, field, 0.3 * threshold))
    report("SR2-M2", above > 1e3 * smallest,
           f"At 0.3 of the pair-breaking threshold the decoupled phase operator is "
           f"regular (smallest singular value {above:.6g}): the zero sits at zero "
           f"frequency")

    zeros, floor = locate_modes(kernel, grid, xi, field, threshold)
    report("SR2-M3", not zeros and floor > -8,
           f"The coupled amplitude-phase determinant keeps one sign at the 48 sampled "
           f"frequencies up to 0.9975 of the pair-breaking threshold {threshold:.10g}, "
           f"with its log10 magnitude never below {floor:.4g}: no sign-crossing "
           f"collective zero beyond the Goldstone on the sampled window of this "
           f"projected zero-momentum linearization")

    # The decoupled amplitude channel alone does cross: locating that crossing
    # shows that the amplitude-phase coupling is what removes it.
    decoupled = []
    points = 48
    window = [threshold * (0.02 + 0.9775 * step / (points - 1)) for step in range(points)]
    previous = None
    for omega in window:
        matrix, _ = coupled_operator(kernel, grid, xi, field, omega)
        n = len(grid)
        amp_block = [row[:n] for row in matrix[:n]]
        sign = determinant_sign(amp_block)
        if previous is not None and sign * previous < 0:
            low, high = last_omega, omega
            for _ in range(40):
                mid = (low + high) / 2
                mid_matrix, _ = coupled_operator(kernel, grid, xi, field, mid)
                mid_sign = determinant_sign([row[:n] for row in mid_matrix[:n]])
                if mid_sign == previous:
                    low = mid
                else:
                    high = mid
            decoupled.append((low + high) / 2)
        previous, last_omega = sign, omega
    report("SR2-M4", len(decoupled) == 1 and 0 < decoupled[0] < threshold,
           f"The amplitude channel decoupled from the phase has one sub-threshold "
           f"sign change, at omega={decoupled[0]:.10g} (ratio "
           f"{decoupled[0] / threshold:.6g} of threshold); the coupling removes it")

    with open("sol/results/modes_values.tsv", "w", encoding="ascii") as stream:
        print("quantity\tvalue", file=stream)
        print(f"decoupled_amplitude_crossing\t{decoupled[0]:.10g}", file=stream)
        print(f"pair_breaking_threshold\t{threshold:.10g}", file=stream)
        print(f"decoupled_crossing_ratio\t{decoupled[0] / threshold:.10g}", file=stream)


if __name__ == "__main__":
    main()
