"""First-Matsubara dynamic correction to the screened pairing onset.

The committed screened onset used the static polarization for every momentum
transfer. The exchanged boson in the pairing kernel also carries bosonic Matsubara
frequency transfers nu_n = 2 pi n T. Two scales separate exactly: in the boson
propagator the retardation enters as nu^2 in physical momentum-squared units and is
suppressed by (kmax/m)^2 = 10^-12 at the benchmark, while in the polarization the
fermion energies are of the same order as nu, so its frequency dependence is of
order one. The imaginary-frequency polarization follows the same one-dimensional
reduction as the static one with the regularized logarithm

  chi0(q, nu) = (1/(2 pi^2 q)) int dk k f(k) ln[((k+q/2)^2 + (nu/q)^2)
                                               /((k-q/2)^2 + (nu/q)^2)],

which reduces to the committed static form at nu = 0 and decreases monotonically in
nu. Less screening at nonzero frequency means a stronger kernel there, so the static
onset is the conservative end: the pair eigenvalue at the committed screened onset
temperature, evaluated with the first-Matsubara kernel, brackets the dynamic
sensitivity from above on that frequency.
"""

from math import log, pi

from pairing import gauss, radius, report
from screening import (C_SCR, chi0 as chi0_static, occupation, radial_grid, screened_kernels,
                       thermal_weight)


def chi0_dynamic(q, nu, temperature, radial):
    """Imaginary-frequency static-limit polarization, by the regularized logarithm."""
    total = 0.0
    ratio_scale = (nu / q) ** 2
    for k, w in radial:
        numerator = (k + q / 2) ** 2 + ratio_scale
        denominator = (k - q / 2) ** 2 + ratio_scale
        total += w * k * occupation(k, temperature) * log(numerator / denominator)
    return total / (2 * pi**2 * q)


def dynamic_table(temperature, nu, qgrid):
    table = []
    for q in qgrid:
        if q == 0:
            # The q -> 0 limit at nonzero nu vanishes (the logarithm closes).
            table.append((0.0, 0.0 if nu > 0 else None))
            continue
        extra = q / 2 if 0 < q / 2 < 1.5 else None
        table.append((q, C_SCR * chi0_dynamic(q, nu, temperature, radial_grid(extra))))
    if table[0][1] is None:
        table[0] = (0.0, table[1][1])
    return table


def main():
    print("id\tverdict\tdetail")
    tc = 0.008090938223  # the committed screened onset temperature
    nu1 = 2 * pi * tc
    grid = gauss(48)
    angular = gauss(48)
    qgrid = [0.025 * j for j in range(81)]

    # Consistency at zero frequency against the committed static reduction, and
    # monotone decrease of the polarization in the Matsubara frequency.
    pass
    checks = []
    for q in (0.05, 0.2, 0.6, 1.5):
        static = chi0_static(q, tc, radial_grid(q / 2 if q / 2 < 1.5 else None))
        at_zero = chi0_dynamic(q, 0.0, tc, radial_grid(q / 2 if q / 2 < 1.5 else None))
        checks.append(abs(at_zero / static - 1))
    report("SR2-D1", max(checks) < 1e-12,
           f"At zero frequency the dynamic polarization reduction reproduces the "
           f"committed static one exactly (largest relative deviation "
           f"{max(checks):.3g})")
    monotone = True
    for q in (0.05, 0.2, 0.6, 1.5):
        values = [chi0_dynamic(q, n * nu1, tc, radial_grid(q / 2 if q / 2 < 1.5 else None))
                  for n in range(4)]
        monotone &= all(a > b > 0 for a, b in zip(values, values[1:]))
    report("SR2-D2", monotone,
           f"The polarization decreases monotonically along the first Matsubara "
           f"frequencies at every sampled momentum transfer: nonzero-frequency "
           f"transfers are screened less than static ones")

    # The propagator retardation scale, recorded explicitly.
    retardation = (nu1 * 1e-6) ** 2 / 64  # (nu kmax/m)^2 against s_Z^2
    report("SR2-D3", retardation < 1e-15,
           f"The boson-propagator retardation enters squared-mass units suppressed "
           f"by (kmax/m)^2: its share of the neutral squared mass at the first "
           f"Matsubara frequency is {retardation:.3g}")

    static_singlet, _ = screened_kernels(grid, angular,
                                         [(q, C_SCR * chi0_static(
                                             q, tc, radial_grid(q / 2 if 0 < q / 2 < 1.5 else None)))
                                          for q in qgrid])
    weight = thermal_weight(grid, tc)
    r_static = radius(static_singlet, weight)
    dynamic_singlet, dynamic_triplet = screened_kernels(
        grid, angular, dynamic_table(tc, nu1, qgrid))
    r_dynamic = radius(dynamic_singlet, weight)
    report("SR2-D4", abs(r_static - 1) < 2e-3 and r_dynamic > r_static,
           f"At the committed screened onset the static eigenvalue is "
           f"{r_static:.6g} and the first-Matsubara kernel raises it to "
           f"{r_dynamic:.6g}: the static treatment is the conservative end, and "
           f"the dynamic sensitivity on the first frequency is "
           f"{r_dynamic - r_static:.4g}")
    entrywise = min(s - t for rs, rt in zip(dynamic_singlet, dynamic_triplet)
                    for s, t in zip(rs, rt))
    report("SR2-D5", entrywise > 0,
           f"The singlet kernel exceeds the triplet entrywise by at least "
           f"{entrywise:.6g} on the first-Matsubara kernel as well: the channel "
           f"ordering is insensitive to this dynamic correction")
    with open("sol/results/dynamic_values.tsv", "w", encoding="ascii") as stream:
        print("quantity\tvalue", file=stream)
        print(f"static_eigenvalue_at_onset\t{r_static:.10g}", file=stream)
        print(f"first_matsubara_eigenvalue\t{r_dynamic:.10g}", file=stream)
        print(f"dynamic_sensitivity\t{r_dynamic - r_static:.10g}", file=stream)


if __name__ == "__main__":
    main()
