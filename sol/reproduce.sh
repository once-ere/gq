#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1

mkdir -p sol/results sol/figures build/sol-bin
timeout -k 5 340 code/scripts/check_wolfram_lock.sh
for stage in model gravity lord_torsion condensate axial figures; do
  file="sol/$stage.wls"
  if [ "$(head -c 2 "$file")" = '#!' ] ||
     ! grep -Fq 'If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents"' "$file"; then
    printf 'Kernel guard missing or an executable header found: %s\n' "$file" >&2
    exit 4
  fi
done

timeout -k 5 340 python3 sol/source_inventory.py > sol/results/source_inventory.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/model.wls > sol/results/model_wolfram.tsv
timeout -k 5 340 python3 sol/pairing.py > sol/results/pairing_python.tsv
timeout -k 5 340 rustc --edition=2021 -D warnings -O sol/pairing.rs -o build/sol-bin/pairing
timeout -k 5 340 build/sol-bin/pairing > sol/results/pairing_rust.tsv
timeout -k 5 340 python3 sol/condensation.py sol/results/condensate_curve.tsv > sol/results/condensation_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/condensate.wls > sol/results/condensate_wolfram.tsv
timeout -k 5 340 python3 sol/effective.py > sol/results/effective_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/gravity.wls > sol/results/gravity_wolfram.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/lord_torsion.wls > sol/results/lord_torsion_wolfram.tsv
timeout -k 5 340 python3 sol/independent.py > sol/results/independent_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/axial.wls > sol/results/axial_wolfram.tsv
timeout -k 5 340 python3 sol/axial.py > sol/results/axial_python.tsv
timeout -k 5 340 python3 sol/summarize.py > sol/results/scalars.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/figures.wls
printf 'All restart calculations, comparisons and figure builds passed.\n'
