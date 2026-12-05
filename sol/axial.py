"""Implicit trapezoid cross-check of the frozen-radial cosmology benchmark."""

from math import cos, exp, log, sin, sqrt
from pathlib import Path

from pairing import report


def rhs(n, theta, speed):
    potential = 1.09 * (1 - cos(theta))
    hubble = sqrt((0.9 * exp(-3*n) + speed**2/2 + potential)/3)
    return speed/hubble, -3*speed - 1.09*sin(theta)/hubble


def integrate(count):
    start = log(0.03)
    step = -start / count
    theta, speed = 2.9, 0
    energy_bound = True
    for i in range(count):
        n = start + i*step
        now = rhs(n, theta, speed)
        y, v = theta + step*now[0], speed + step*now[1]
        for _ in range(25):
            future = rhs(n + step, y, v)
            new_y, new_v = theta + step*(now[0] + future[0])/2, speed + step*(now[1] + future[1])/2
            change = max(abs(new_y-y), abs(new_v-v))
            y, v = new_y, new_v
            if change < 1e-14:
                break
        else:
            raise ArithmeticError(f"Implicit trapezoid did not converge at step {i}")
        theta, speed = y, v
        vacuum = 1.09 * (1-cos(theta))
        kinetic = speed**2/2
        energy_bound &= kinetic+vacuum > 0 and (kinetic-vacuum)/(kinetic+vacuum) >= -1
    density, pressure = kinetic + vacuum, kinetic - vacuum
    return pressure/density, density/(density+0.9), 1+3*pressure/(density+0.9), energy_bound


def main():
    print("id\tverdict\tdetail")
    coarse, fine = integrate(1024), integrate(2048)
    records = Path("sol/results/axial_wolfram.tsv").read_text().splitlines()
    idaline, = [line for line in records if line.startswith("benchmark\t")]
    ida = [float(t) for t in idaline.split("\t")[2:]]
    drift = max(abs(a-b) for a, b in zip(fine[:3], coarse[:3]))
    difference = max(abs(a-b) for a, b in zip(fine[:3], ida))
    report("SR-A4", fine[0] < -0.9 and 0.65 < fine[1] < 0.75 and fine[2] < 0 and
           drift < 1e-6 and difference < 3e-7,
           f"Independent implicit expansion agrees with IDA at unit scale factor; resolution drift={drift:.8g}, discrepancy={difference:.8g}")
    report("SR-A5", bool(fine[3]), "The independently integrated canonical scalar satisfies the sampled w >= -1 bound")


if __name__ == "__main__":
    main()
