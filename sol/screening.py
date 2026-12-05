"""Static RPA screening of the vector exchange and the screened pairing onset.

The committed onset test used unscreened static exchange. Here the finite-temperature
static polarization of the normal dark gas is computed, verified against its direct
two-dimensional form and its zero-momentum (compressibility) and zero-temperature
(Lindhard) limits, added to both vector propagators, and the pairing onset is
recomputed self-consistently: the polarization is evaluated at the same temperature
as the pair susceptibility.

Scaled units as in the committed calculation: momenta in cutoff units, energies in
cutoff^2/mass units, so the one-particle dispersion is xi = p^2/2 - mu. The screening
addition to a squared vector mass (in cutoff units) is C_SCR * chi0(q, T), where chi0
is the per-flavor static density response of the scaled gas (two spin states) and
C_SCR collects the gauge coupling, the summed squared charges and the unit conversion.
The exact one-dimensional reduction used as the primary form is
    chi0(q) = (1/(pi^2 q)) * int_0^inf dk k f(k) ln|(2k+q)/(2k-q)|,
whose q -> 0 limit (1/pi^2) int f dk equals dn/dmu by an integration by parts.
"""

from math import exp, log, pi, sqrt

from pairing import (CHARGED, CHARGED_MASS, FERMI_MOMENTUM, NEUTRAL, NEUTRAL_MASS,
                     TRIPLET_REPULSION, gauss, radius, report)

MU = FERMI_MOMENTUM**2 / 2
# g^2 in physical units times mass/cutoff equals 8 pi^2 a_Z s_Z^2; the summed
# squared t_3 charge over the two flavors is 1/2, and the same factor holds for
# each charged generator with degenerate flavors.
C_SCR = NEUTRAL * 8 * pi**2 * NEUTRAL_MASS**2 * 0.5


def occupation(k, temperature):
    x = (k * k / 2 - MU) / temperature
    if x > 500:
        return 0.0
    return 1 / (exp(x) + 1)


def segmented(points, counts):
    """Gauss-Legendre nodes and weights on consecutive segments of the k axis."""
    grid = []
    for (a, b), n in zip(zip(points, points[1:]), counts):
        grid += [(a + (b - a) * x, (b - a) * w) for x, w in gauss(n)]
    return grid


def radial_grid(extra_break=None):
    """Radial grid that resolves the occupation step near the Fermi momentum."""
    breaks = sorted({0.0, 0.06, 0.14, 1.5} | ({extra_break} if extra_break else set()))
    counts = [220 if 0.05 < a < 0.15 else 48 for a in breaks[:-1]]
    return segmented(breaks, counts)


def chi0(q, temperature, radial):
    """Static density response by the exact one-dimensional reduction, >= 0."""
    if q == 0:
        return sum(w * occupation(k, temperature) for k, w in radial) / pi**2
    total = 0.0
    for k, w in radial:
        if abs(2 * k - q) < 1e-300:
            continue
        ratio = abs((2 * k + q) / (2 * k - q))
        total += w * k * occupation(k, temperature) * log(ratio)
    return total / (pi**2 * q)


def chi0_direct(q, temperature, radial, angular):
    """Direct two-dimensional form of the same response, for cross-checking."""
    total = 0.0
    for k, w in radial:
        fk = occupation(k, temperature)
        inner = 0.0
        for x, wx in angular:
            cosine = 2 * x - 1
            kp = sqrt(k * k + q * q + 2 * k * q * cosine)
            inner += 2 * wx * (fk - occupation(kp, temperature)) / (q * q / 2 + k * q * cosine)
        total += w * k * k * inner
    return total / (2 * pi**2)


def lindhard(q):
    """Zero-temperature static Lindhard function (per flavor, two spins)."""
    x = q / (2 * FERMI_MOMENTUM)
    density_of_states = FERMI_MOMENTUM / pi**2
    if x == 1:
        return density_of_states / 2
    return density_of_states * (0.5 + (1 - x * x) / (4 * x) * log(abs((1 + x) / (1 - x))))


def polarization_table(temperature, qgrid):
    table = []
    for q in qgrid:
        # Splitting the radial integral at the logarithmic point keeps Gauss accurate.
        extra = q / 2 if 0 < q / 2 < 1.5 else None
        table.append((q, C_SCR * chi0(q, temperature, radial_grid(extra))))
    return table


def screened_kernels(grid, angular, table):
    """S-wave projected screened singlet and triplet attractions on the grid."""

    def delta(q):
        for (q0, d0), (q1, d1) in zip(table, table[1:]):
            if q0 <= q <= q1:
                return d0 + (d1 - d0) * (q - q0) / (q1 - q0)
        raise ValueError(f"Momentum transfer {q} outside the polarization grid")

    neutral_strength = NEUTRAL * NEUTRAL_MASS**2
    charged_strength = CHARGED * CHARGED_MASS**2
    singlet, triplet = [], []
    for p, _ in grid:
        row_s, row_t = [], []
        for k, _ in grid:
            z = w = 0.0
            for x, wx in angular:
                q2 = p * p + k * k - 2 * p * k * (2 * x - 1)
                shift = delta(sqrt(max(q2, 0.0)))
                # The angular average over the cosine is sum(wx * f(2x - 1)),
                # since the substitution c = 2x - 1 absorbs the half.
                z += wx * neutral_strength / (NEUTRAL_MASS**2 + shift + q2)
                w += wx * charged_strength / (CHARGED_MASS**2 + shift + q2)
            row_s.append(z - 2 * w)
            row_t.append(z + 2 * w - TRIPLET_REPULSION)
        singlet.append(row_s)
        triplet.append(row_t)
    return singlet, triplet


def thermal_weight(grid, temperature):
    result = []
    for p, w in grid:
        xi = (p * p - FERMI_MOMENTUM**2) / 2
        susceptibility = (1 - 2 * occupation(p, temperature)) / (2 * xi) if xi else \
            1 / (4 * temperature)
        result.append(w * p * p * susceptibility)
    return result


def bisect_onset(fn, low, high, steps=30):
    """Bisection for fn crossing one, with precision sized to this stage."""
    if not fn(low) > 1 > fn(high):
        raise ValueError("Onset not bracketed")
    for _ in range(steps):
        mid = (low + high) / 2
        if fn(mid) > 1:
            low = mid
        else:
            high = mid
    return (low + high) / 2


def main():
    print("id\tverdict\tdetail")
    grid = gauss(48)
    angular = gauss(48)
    qgrid = [0.025 * j for j in range(81)]

    # Internal identities of the polarization: the one-dimensional reduction against
    # the direct form, the Lindhard limit, and the compressibility limit.
    cold = radial_grid()
    ratio_cold = chi0(0.05, 2e-4, radial_grid(0.025)) / lindhard(0.05)
    direct_ratio = chi0(0.3, 0.005, radial_grid(0.15)) / \
        chi0_direct(0.3, 0.005, cold, gauss(160))
    compress = chi0(1e-7, 0.02, cold) / chi0(0.0, 0.02, cold)
    report("SR2-S1", abs(ratio_cold - 1) < 5e-3 and abs(direct_ratio - 1) < 1e-3 and
           abs(compress - 1) < 1e-5,
           f"Polarization reduction deviates from the direct form by "
           f"{abs(direct_ratio - 1):.3g}, from the Lindhard limit by "
           f"{abs(ratio_cold - 1):.3g}, and from the q->0 compressibility limit by "
           f"{abs(compress - 1):.3g}")

    def screened_root(temperature):
        singlet, _ = screened_kernels(grid, angular, polarization_table(temperature, qgrid))
        return radius(singlet, thermal_weight(grid, temperature))

    # Regression identity: with the polarization forced to zero the screened
    # builder must reproduce the committed unscreened kernel exactly.
    from pairing import kernels as unscreened_kernels
    zero_s, _ = screened_kernels(grid, angular, [(q, 0.0) for q in qgrid])
    committed_s, _ = unscreened_kernels(grid)
    mismatch = max(abs(a - b) for ra, rb in zip(zero_s, committed_s)
                   for a, b in zip(ra, rb))
    report("SR2-S5", mismatch < 1e-12,
           f"At zero polarization the screened builder reproduces the committed "
           f"unscreened kernel to {mismatch:.3g}")

    unscreened_tc = 0.018930888312  # committed value, repeated here as the bracket top
    tc = bisect_onset(screened_root, 1e-5, unscreened_tc)
    report("SR2-S2", 0 < tc < unscreened_tc,
           f"Self-consistently screened pairing onset Tc={tc:.10g}, reduced from the "
           f"unscreened {unscreened_tc:.6g}")

    table = polarization_table(tc, qgrid)
    singlet, triplet = screened_kernels(grid, angular, table)
    entrywise = min(s - t for rs, rt in zip(singlet, triplet) for s, t in zip(rs, rt))
    positive = min(min(row) for row in singlet)
    # An entrywise positive majorant bounds the largest positive eigenvalue from
    # above, by Perron-root monotonicity in the kernel entries.
    triplet_root = radius([[max(t, 1e-12) for t in row] for row in triplet],
                          thermal_weight(grid, tc))
    report("SR2-S3", entrywise > 0 and positive > 0 and triplet_root < 1,
           f"At the screened onset the singlet kernel exceeds the triplet entrywise by "
           f"at least {entrywise:.6g}, stays positive (minimum {positive:.6g}), and the "
           f"triplet root bound {triplet_root:.6g} stays below threshold")

    # Resolution control: halve the pair grid and the polarization momentum grid.
    coarse_grid = gauss(24)
    coarse_angular = gauss(24)
    coarse_q = [0.05 * j for j in range(41)]

    def coarse_root(temperature):
        singlet_c, _ = screened_kernels(coarse_grid, coarse_angular,
                                        polarization_table(temperature, coarse_q))
        return radius(singlet_c, thermal_weight(coarse_grid, temperature))

    tc_coarse = bisect_onset(coarse_root, 1e-5, unscreened_tc)
    report("SR2-S4", abs(tc - tc_coarse) / tc < 2e-3,
           f"Halving the grids moves the screened Tc by {abs(tc - tc_coarse) / tc:.3g} "
           f"relative; coarse value {tc_coarse:.10g}")
    with open("sol/results/screening_curve.tsv", "w", encoding="ascii") as stream:
        print("momentum_transfer\tmass_shift", file=stream)
        for q, shift in table:
            print(f"{q:.6g}\t{shift:.10g}", file=stream)


if __name__ == "__main__":
    main()
