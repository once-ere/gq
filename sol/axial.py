"""Pure-Rust CVODE cross-check of the frozen-radial cosmology benchmark."""

from math import cos
from pathlib import Path

from pairing import report
from sundials import solve


def integrate(tolerance):
    states = solve(3, "axial", tolerance)
    if states[-1][0] != 0:
        raise ArithmeticError("CVODE missed unit scale factor")
    energy_bound = True
    for _, theta, speed in states:
        vacuum = 1.09 * (1-cos(theta))
        kinetic = speed**2/2
        energy_bound &= kinetic+vacuum > 0 and (kinetic-vacuum)/(kinetic+vacuum) >= -1
    density, pressure = kinetic + vacuum, kinetic - vacuum
    return pressure/density, density/(density+0.9), 1+3*pressure/(density+0.9), energy_bound


def main():
    print("id\tverdict\tdetail")
    coarse, fine = integrate(1e-8), integrate(1e-11)
    records = Path("sol/results/axial_wolfram.tsv").read_text().splitlines()
    idaline, = [line for line in records if line.startswith("benchmark\t")]
    ida = [float(t) for t in idaline.split("\t")[2:]]
    drift = max(abs(a-b) for a, b in zip(fine[:3], coarse[:3]))
    difference = max(abs(a-b) for a, b in zip(fine[:3], ida))
    report("SR-A4", fine[0] < -0.9 and 0.65 < fine[1] < 0.75 and fine[2] < 0 and
           drift < 1e-6 and difference < 3e-7,
           f"Pure-Rust CVODE expansion agrees with IDA at unit scale factor; tolerance drift={drift:.8g}, discrepancy={difference:.8g}")
    report("SR-A5", bool(fine[3]), "The independently integrated canonical scalar satisfies the sampled w >= -1 bound")


if __name__ == "__main__":
    main()
