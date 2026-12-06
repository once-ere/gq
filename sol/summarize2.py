"""Cross-check and normalize the continuation values cited by the document gate."""

import re
from pathlib import Path


def row(file, key):
    lines = (Path("sol/results") / (file + ".tsv")).read_text().splitlines()
    value, = [line.split("\t")[1:] for line in lines if line.startswith(key + "\t")]
    return value


def field(file, key, name):
    verdict, detail = row(file, key)
    if verdict != "verified":
        raise ValueError(f"Unverified source: {file} {key}")
    value = re.search(rf"{re.escape(name)}[= ](-?[\d.]+(?:[eE*^][+-]?[\d^]+)?)", detail)
    if value is None:
        raise ValueError(f"Missing scalar: {file} {key} {name}")
    return float(value.group(1).replace("*^", "e"))


def main():
    tc = field("screening_python", "SR2-S2", "Tc")
    tc_rust = field("screening_rust", "SR2-R1", "Tc")
    bound = field("relativistic_python", "SR2-V2", "bound")
    margin = field("screening_python", "SR2-S3", "at least")
    crossing = float(row("modes_values", "decoupled_amplitude_crossing")[0])
    threshold = float(row("modes_values", "pair_breaking_threshold")[0])
    crossing_wolfram = field("modes_wolfram", "SR2-W6", "at")
    weak = field("sourced_gravity_python", "SR2-F2", "radius")
    weak_mass = field("sourced_gravity_python", "SR2-F2", "mass")
    strong = field("sourced_gravity_python", "SR2-F3", "radius")
    strong_mass = field("sourced_gravity_python", "SR2-F3", "mass")
    wolfram_values = row("sourced_gravity_wolfram", "values")[0]
    w_weak, w_weak_mass, w_strong, w_strong_mass = (
        float(v) for v in wolfram_values.strip("{}").replace("*^", "e").split(",")
    )
    sound = float(row("sound_values", "sound_speed_extrapolated")[0])
    sound_predicted = float(row("sound_values", "sound_speed_predicted")[0])
    sound_difference = float(row("sound_values", "sound_relative_difference")[0])
    dilute_difference = float(row("sound_values", "dilute_relative_difference")[0])
    sound_wolfram = field("sound_wolfram", "SR2-Y2", "Extrapolated sound speed")
    peak_mass = float(row("maxmass_values", "peak_mass")[0])
    peak_density = float(row("maxmass_values", "peak_central_density")[0])
    peak_radius = float(row("maxmass_values", "peak_radius")[0])
    peak_compactness = float(row("maxmass_values", "peak_compactness")[0])
    mass_wolfram = field("maxmass_wolfram", "SR2-Z1", "peaks at mass")
    density_wolfram = field("maxmass_wolfram", "SR2-Z1", "central density")
    radius_wolfram = field("maxmass_wolfram", "SR2-Z1", "radius")
    comparisons = {
        "Python/Rust screened Tc": (tc, tc_rust, 6e-4 * tc),
        "Python/Wolfram decoupled crossing": (crossing, crossing_wolfram, 2e-4 * crossing),
        "CVODE/IDA weak sphere radius": (weak, w_weak, 1e-5 * w_weak),
        "CVODE/IDA weak sphere mass": (weak_mass, w_weak_mass, 1e-5 * w_weak_mass),
        "CVODE/IDA strong sphere radius": (strong, w_strong, 1e-5 * w_strong),
        "CVODE/IDA strong sphere mass": (strong_mass, w_strong_mass, 1e-5 * w_strong_mass),
        "Python/Wolfram sound speed": (sound, sound_wolfram, 1e-3 * sound),
        "CVODE/IDA peak mass": (peak_mass, mass_wolfram, 1e-4 * mass_wolfram),
        "CVODE/IDA peak radius": (peak_radius, radius_wolfram, 1e-4 * radius_wolfram),
        "CVODE/IDA peak density": (peak_density, density_wolfram, 1e-4 * density_wolfram),
    }
    for label, (a, b, tolerance) in comparisons.items():
        if abs(a - b) > tolerance:
            raise ArithmeticError(f"{label} disagreement: {a} versus {b}")
    print("quantity\tvalue")
    for key, value in {
        "relativistic_bound": bound,
        "screened_tc": tc,
        "screened_margin": margin,
        "decoupled_crossing": crossing,
        "pair_breaking_threshold": threshold,
        "weak_sphere_radius": weak,
        "strong_sphere_radius": strong,
        "sound_speed": sound,
        "sound_predicted": sound_predicted,
        "sound_relative_difference": sound_difference,
        "dilute_relative_difference": dilute_difference,
        "peak_mass": peak_mass,
        "peak_central_density": peak_density,
        "peak_compactness": peak_compactness,
    }.items():
        print(f"{key}\t{value:.15g}")


if __name__ == "__main__":
    main()
