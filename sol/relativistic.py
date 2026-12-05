"""Relativistic tree-level corrections to the static exchange kernel, with a scaling bound.

The committed pairing calculation uses the static one-vector-exchange kernel between
nonrelativistic fermions. Here the full positive-energy Dirac current-current tree
amplitude (including retardation in the propagator) is computed and compared with the
static amplitude, at several fermion masses, to measure the 1/m^2 scaling of the
deviation and bound it at the benchmark mass m = 10^6 cutoff units. All momenta are in
cutoff units; the vector mass is the neutral benchmark value in the same units.
"""

from itertools import product
from math import cos, pi, sin, sqrt

from pairing import NEUTRAL_MASS, gauss, report


def dirac_spinor(momentum, spin, mass):
    """Positive-energy Dirac spinor in the Dirac representation, u^dagger u = 2E."""
    px, py, pz = momentum
    energy = sqrt(mass * mass + px * px + py * py + pz * pz)
    chi = (1, 0) if spin == 0 else (0, 1)
    # (sigma.p) chi for the lower two components
    sp = (pz * chi[0] + (px - 1j * py) * chi[1], (px + 1j * py) * chi[0] - pz * chi[1])
    upper = sqrt(energy + mass)
    lower = 1 / upper  # sqrt(E+m) * (sigma.p)/(E+m) = (sigma.p)/sqrt(E+m)
    return (upper * chi[0], upper * chi[1], lower * sp[0], lower * sp[1]), energy


def current(out_momentum, out_spin, in_momentum, in_spin, mass):
    """Normalized current ubar(p') gamma^mu u(p) / sqrt(4 E E'), as a 4-tuple."""
    u_in, e_in = dirac_spinor(in_momentum, in_spin, mass)
    u_out, e_out = dirac_spinor(out_momentum, out_spin, mass)
    # ubar gamma^0 u = u^dagger u; ubar gamma^i u = u^dagger (gamma^0 gamma^i) u.
    # In the Dirac representation gamma^0 gamma^i is off-diagonal with sigma_i blocks:
    # u^dagger gamma^0 gamma^i u = chi_up^dagger sigma_i chi_low + chi_low^dagger sigma_i chi_up.
    a = [x.conjugate() for x in u_out]
    j0 = sum(x * y for x, y in zip(a, u_in))
    up_out, lo_out = a[:2], a[2:]
    up_in, lo_in = u_in[:2], u_in[2:]

    def sigma_dot(bra, ket):
        sx = bra[0] * ket[1] + bra[1] * ket[0]
        sy = -1j * bra[0] * ket[1] + 1j * bra[1] * ket[0]
        sz = bra[0] * ket[0] - bra[1] * ket[1]
        return sx, sy, sz

    s1 = sigma_dot(up_out, lo_in)
    s2 = sigma_dot(lo_out, up_in)
    norm = 1 / sqrt(4 * e_in * e_out)
    return tuple(norm * c for c in (j0, s1[0] + s2[0], s1[1] + s2[1], s1[2] + s2[2])), e_in, e_out


def deviation(p_vec, k_vec, mass, vector_mass):
    """Largest spin-channel deviation of the relativistic tree amplitude from static.

    Particle 1 scatters p_vec -> k_vec and particle 2 scatters -p_vec -> -k_vec.
    Both amplitudes are multiplied by (M^2 + q^2), so the static reference is the
    spin-diagonal identity and the deviation is dimensionless and O((p/m)^2).
    """
    q = tuple(a - b for a, b in zip(p_vec, k_vec))
    q2 = sum(c * c for c in q)
    m2 = vector_mass * vector_mass
    worst = 0.0
    for s1_in, s1_out, s2_in, s2_out in product(range(2), repeat=4):
        j1, e_p, e_k = current(k_vec, s1_out, p_vec, s1_in, mass)
        j2, _, _ = current(tuple(-c for c in k_vec), s2_out, tuple(-c for c in p_vec), s2_in, mass)
        q0 = e_p - e_k  # energy transfer; zero here by symmetry, kept for generality
        contraction = j1[0] * j2[0] - j1[1] * j2[1] - j1[2] * j2[2] - j1[3] * j2[3]
        amplitude = contraction * (m2 + q2) / (m2 + q2 - q0 * q0)
        static = 1.0 if (s1_in == s1_out and s2_in == s2_out) else 0.0
        worst = max(worst, abs(amplitude - static))
    return worst


def sample_kinematics():
    """Momentum pairs spanning the cutoff ball, including collinear and orthogonal."""
    samples = []
    for p_mag, k_mag in [(1.0, 1.0), (1.0, 0.3), (0.5, 0.5), (0.1, 1.0)]:
        for angle in (0.0, pi / 3, pi / 2, 2 * pi / 3, pi):
            samples.append(((0.0, 0.0, p_mag), (k_mag * sin(angle), 0.0, k_mag * cos(angle))))
    return samples


def main():
    print("id\tverdict\tdetail")
    masses = (100.0, 1000.0, 10000.0)
    worst = {m: max(deviation(p, k, m, NEUTRAL_MASS) for p, k in sample_kinematics())
             for m in masses}
    # The deviation must scale as 1/m^2: the products worst*m^2 must agree.
    scaled = [worst[m] * m * m for m in masses]
    spread = (max(scaled) - min(scaled)) / min(scaled)
    report("SR2-V1", all(w > 0 for w in worst.values()) and spread < 0.05,
           f"Tree deviations scale as 1/m^2: m^2-scaled values {scaled[0]:.6g}, "
           f"{scaled[1]:.6g}, {scaled[2]:.6g}; relative spread={spread:.3g}")
    # Bound at the benchmark mass with a 10 percent allowance on the measured constant.
    benchmark_mass = 1.0e6
    bound = 1.1 * max(scaled) / benchmark_mass**2
    report("SR2-V2", bound < 1e-11,
           f"Benchmark-mass deviation bound={bound:.6g} from the measured scaling constant")
    # Perron-root margins from the committed vacuum thresholds: an entrywise
    # fractional perturbation delta moves a positive kernel's root by at most
    # a factor (1 +/- delta). The committed margins are orders larger.
    singlet_root, triplet_root, higher_bound = 1.228522, 0.872168, 0.025618
    margins = (singlet_root - 1) / singlet_root, 1 - triplet_root, 1 - higher_bound
    report("SR2-V3", bound < 1e-9 * min(margins),
           f"Kernel perturbation bound {bound:.3g} versus channel margins "
           f"{margins[0]:.4g}, {margins[1]:.4g}, {margins[2]:.4g}: ordering unchanged")
    # Direct high-mass spot evaluation: at m = 10^5 the deviation is still resolvable
    # in double precision and must agree with the scaling prediction.
    spot = deviation((0.0, 0.0, 1.0), (1.0, 0.0, 0.0), 1.0e5, NEUTRAL_MASS)
    predicted = worst[10000.0] * (10000.0 / 1.0e5) ** 2
    report("SR2-V4", abs(spot / predicted - 1) < 0.5,
           f"Spot deviation at m=1e5 is {spot:.4g}; scaling predicts about {predicted:.4g}")

    # Convert the absolute amplitude bound into kernel-level bounds. The absolute
    # deviation multiplies each exchange integrand by at most the bound, so the
    # entrywise kernel perturbation is bounded by the bound times the magnitude
    # kernel (neutral plus twice charged). Dividing by the channel kernels, which
    # are positive, gives the fractional Perron bounds; spin-flip entries couple
    # the channels by at most the bound times the same magnitude kernel, which by
    # the symmetric eigenvalue inequality adds at most twice its weighted root.
    from pairing import CHARGED, CHARGED_MASS, NEUTRAL, kernels, radius, \
        vacuum_weight, yukawa_s
    grid = gauss(48)
    singlet, triplet = kernels(grid)
    magnitude = [[NEUTRAL * yukawa_s(p, k, NEUTRAL_MASS) +
                  2 * CHARGED * yukawa_s(p, k, CHARGED_MASS)
                  for k, _ in grid] for p, _ in grid]
    singlet_min = min(min(row) for row in singlet)
    triplet_min = min(min(row) for row in triplet)
    ratio = max(m / min(s, t) for rm, rs, rt in zip(magnitude, singlet, triplet)
                for m, s, t in zip(rm, rs, rt))
    report("SR2-V5", singlet_min > 0 and triplet_min > 0 and bound * ratio < 1e-10,
           f"Channel kernels are positive (minima {singlet_min:.6g}, {triplet_min:.6g}), "
           f"so the absolute bound converts to the fractional kernel bound "
           f"{bound * ratio:.3g}, far below the committed channel margins")
    flip_addition = 2 * bound * radius(magnitude, vacuum_weight(grid, 0.0))
    report("SR2-V6", flip_addition < 1e-10,
           f"Spin-flip couplings add at most {flip_addition:.3g} to any weighted "
           f"channel root, by the symmetric eigenvalue inequality on the magnitude "
           f"kernel majorant")


if __name__ == "__main__":
    main()
