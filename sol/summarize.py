"""Cross-check and normalize the program table values used by the document gate."""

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
    value = re.search(rf"\b{re.escape(name)}=(-?[\d.]+(?:e[+-]?\d+)?)", detail)
    if value is None:
        raise ValueError(f"Missing scalar: {file} {key} {name}")
    return float(value.group(1))


def main():
    p, r, c, e = "pairing_python", "pairing_rust", "condensation_python", "effective_python"
    binding = field(p, "SR-P1", "binding")
    tc = field(p, "SR-P4", "Tc")
    ground = field(c, "SR-C2", "normal")
    gap = field(c, "SR-C-HS", "minimum")
    threshold = field(c, "SR-C3", "threshold")
    quartic = field(e, "SR-E2", "coefficient")  # first occurrence is the unnormalized value
    canonical = field(r, "SR-R6", "canonical quartic")
    wl, = row("condensate_wolfram", "values")
    b2, gap2, th2, g2 = map(float, wl.strip("{}").replace("*^", "e").split(","))
    comparisons = {
        "Python/Rust binding": (binding, field(r, "SR-R1", "binding"), 3e-8),
        "Python/Rust Tc": (tc, field(r, "SR-R3", "Tc"), 3e-8),
        "Python/Wolfram binding": (binding, b2, 3e-8),
        "Python/Wolfram sampled gap": (gap, gap2, 3e-6),
        "Python/Wolfram sampled threshold": (threshold, th2, 5e-6),
        "Python/Wolfram grand potential": (ground, g2, 1e-9),
        "Python/Rust grand potential": (ground, field(r, "SR-R5", "grand potential"), 1e-9),
        "Python/Rust quartic": (quartic / field(e, "SR-E1", "Z")**2, canonical, 1e-6),
    }
    for label, (a, b, tolerance) in comparisons.items():
        if abs(a-b) > tolerance:
            raise ArithmeticError(f"{label} disagreement: {a} versus {b}")
    _, w, omega, acceleration = row("axial_wolfram", "benchmark")
    print("quantity\tvalue")
    for key, value in {
        "binding": binding, "critical_temperature": tc, "minimum_sampled_gap": gap,
        "sampled_pair_breaking_threshold": threshold, "grand_potential": ground,
        "canonical_quartic": canonical, "w_today": float(w), "scalar_fraction_today": float(omega),
        "acceleration_test_today": float(acceleration),
    }.items():
        print(f"{key}\t{value:.15g}")


if __name__ == "__main__":
    main()
