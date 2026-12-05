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
    strong = field("sourced_gravity_python", "SR2-F3", "radius")
    wolfram_values = row("sourced_gravity_wolfram", "values")[0]
    w_weak, _, w_strong, _ = (float(v) for v in
                              wolfram_values.strip("{}").replace("*^", "e").split(","))
    comparisons = {
        "Python/Rust screened Tc": (tc, tc_rust, 6e-4 * tc),
        "Python/Wolfram decoupled crossing": (crossing, crossing_wolfram, 2e-4 * crossing),
        "Python/Wolfram weak sphere radius": (weak, w_weak, 1e-4),
        "Python/Wolfram strong sphere radius": (strong, w_strong, 1e-4),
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
    }.items():
        print(f"{key}\t{value:.15g}")


if __name__ == "__main__":
    main()
