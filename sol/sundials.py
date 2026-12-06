"""Invoke the project's pure-Rust CVODE executable from the Python stages."""

import math
import subprocess
from pathlib import Path


SOLVER = Path(__file__).resolve().parents[1] / "build/sol-bin/sundials_solver"


def solve(columns, *args):
    if not SOLVER.is_file():
        raise FileNotFoundError(f"{SOLVER} is missing; run bash sol/build_sundials.sh")
    command = [str(SOLVER), *(str(arg) for arg in args)]
    output = subprocess.check_output(command, encoding="ascii", timeout=60)
    rows = [tuple(map(float, line.split("\t"))) for line in output.splitlines()]
    if not rows or any(len(row) != columns or not all(map(math.isfinite, row)) for row in rows):
        raise ValueError(f"Invalid CVODE output from {' '.join(command)}")
    return rows
