"""Check dilute occupancy and the real-zeugon association threshold at the relic benchmark."""

from math import pi, sqrt

from pairing import FERMI_MOMENTUM, NEUTRAL_MASS, report
from summarize2 import row


HBAR_C = 1.973269804e-14  # GeV cm
RHO_MEAN = 0.12 * 1.0537e-5  # GeV/cm^3
RHO_HALO = 0.3  # Illustrative local mass density in GeV/cm^3
RMS_SPEED = 1e-3  # Illustrative thermalized halo in units of c
ZETA_3_OVER_2 = 2.612375348685488


def main():
    print("id\tverdict\tdetail")
    mass = float(row("relic_values", "viable_mass_gev")[0])
    binding = float(row("scalars", "binding")[0])
    cutoff = mass / 1e6
    pair_mass_ratio = 2 - binding * (cutoff / mass)**2
    pair_mass = mass * pair_mass_ratio
    vector_ratio = NEUTRAL_MASS * cutoff / mass
    # Factor the threshold square to avoid subtracting nearly equal numbers.
    excess = pair_mass_ratio - 2 + vector_ratio
    incoming_p = mass * sqrt(excess * (1 + excess / 4))
    cutoff_available = 2 * (cutoff / mass)**2 / (sqrt(1 + (cutoff / mass)**2) + 1)
    report("SR2-La1", incoming_p > 2000*cutoff and excess > cutoff_available,
           f"On-shell association into a bound dimer plus a real zeugon requires "
           f"center-of-mass momentum {incoming_p/cutoff:.7g} cutoff units, "
           f"beyond the regulated collision states")

    density_at_grid = 4 * (FERMI_MOMENTUM * cutoff / HBAR_C)**3 / (6 * pi**2)
    ratio_mean, ratio_halo = (density / (mass * density_at_grid) for density in (RHO_MEAN, RHO_HALO))
    report("SR2-La2", 0 < ratio_mean < ratio_halo < 1e-20,
           f"Unpaired number densities at the assumed mean and halo mass densities "
           f"are {ratio_mean:.3g} and {ratio_halo:.3g} of the screened onset benchmark "
           f"density for four fermion states")

    pair_number = RHO_HALO / pair_mass * HBAR_C**3
    bose_tc = (2*pi/pair_mass) * (pair_number/ZETA_3_OVER_2)**(2/3)
    thermal = pair_mass * RMS_SPEED**2 / 3
    report("SR2-La3", 0 < bose_tc/thermal < 1e-19,
           f"Even assigning all illustrative halo mass density to preformed ideal "
           f"pairs, the Bose critical temperature is {bose_tc/thermal:.3g} times "
           f"the Maxwell temperature at the assumed RMS speed")
    with open("sol/results/relic_population_values.tsv", "w", encoding="ascii") as out:
        print("quantity\tvalue", file=out)
        print(f"min_zeugon_association_p_over_cutoff\t{incoming_p/cutoff:.12g}", file=out)
        print(f"mean_density_over_onset\t{ratio_mean:.12g}", file=out)
        print(f"halo_density_over_onset\t{ratio_halo:.12g}", file=out)
        print(f"halo_pair_tc_over_temperature\t{bose_tc/thermal:.12g}", file=out)


if __name__ == "__main__":
    main()
