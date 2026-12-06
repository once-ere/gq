#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1

mkdir -p sol/results sol/figures build/sol-bin
timeout -k 5 340 code/scripts/check_wolfram_lock.sh
for stage in model gravity lord_torsion condensate axial figures relativistic modes sourced_gravity \
    figures2 sound maxmass cusp lord_rest relic radial_modes coupled_source relic_population; do
  file="sol/$stage.wls"
  if [ "$(head -c 2 "$file")" = '#!' ] ||
     ! grep -Fq 'If[$InstallationDirectory =!= "/Applications/Wolfram.app/Contents"' "$file"; then
    printf 'Kernel guard missing or an executable header found: %s\n' "$file" >&2
    exit 4
  fi
done

timeout -k 5 340 bash sol/build_sundials.sh
timeout -k 5 340 python3 sol/source_inventory.py > sol/results/source_inventory.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/model.wls > sol/results/model_wolfram.tsv
timeout -k 5 340 python3 sol/pairing.py > sol/results/pairing_python.tsv
timeout -k 5 340 rustc --edition=2021 -D warnings -O sol/pairing.rs -o build/sol-bin/pairing
timeout -k 5 340 build/sol-bin/pairing > sol/results/pairing_rust.tsv
timeout -k 5 340 python3 sol/condensation.py sol/results/condensate_curve.tsv > sol/results/condensation_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/condensate.wls > sol/results/condensate_wolfram.tsv
timeout -k 5 340 python3 sol/effective.py > sol/results/effective_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/gravity.wls > sol/results/gravity_wolfram.tsv
timeout -k 5 340 python3 sol/coupled_source.py > sol/results/coupled_source_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/coupled_source.wls > sol/results/coupled_source_wolfram.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/lord_torsion.wls > sol/results/lord_torsion_wolfram.tsv
timeout -k 5 340 python3 sol/independent.py > sol/results/independent_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/axial.wls > sol/results/axial_wolfram.tsv
timeout -k 5 340 python3 sol/axial.py > sol/results/axial_python.tsv
timeout -k 5 340 python3 sol/summarize.py > sol/results/scalars.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/figures.wls

# Continuation stages.
timeout -k 5 340 python3 sol/relativistic.py > sol/results/relativistic_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/relativistic.wls > sol/results/relativistic_wolfram.tsv
timeout -k 5 340 python3 sol/screening.py > sol/results/screening_python.tsv
timeout -k 5 340 rustc --edition=2021 -D warnings -O sol/screening.rs -o build/sol-bin/screening
timeout -k 5 340 build/sol-bin/screening > sol/results/screening_rust.tsv
timeout -k 5 340 python3 sol/modes.py > sol/results/modes_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/modes.wls > sol/results/modes_wolfram.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/sourced_gravity.wls > sol/results/sourced_gravity_wolfram.tsv
timeout -k 5 340 python3 sol/sourced_gravity.py > sol/results/sourced_gravity_python.tsv
timeout -k 5 340 python3 sol/sound.py > sol/results/sound_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/sound.wls > sol/results/sound_wolfram.tsv
timeout -k 5 340 python3 sol/maxmass.py > sol/results/maxmass_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/maxmass.wls > sol/results/maxmass_wolfram.tsv
timeout -k 5 340 python3 sol/radial_modes.py > sol/results/radial_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/radial_modes.wls > sol/results/radial_wolfram.tsv
timeout -k 5 340 python3 sol/cusp.py > sol/results/cusp_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/cusp.wls > sol/results/cusp_wolfram.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/lord_rest.wls > sol/results/lord_rest_wolfram.tsv
timeout -k 5 340 python3 sol/lord_rest.py > sol/results/lord_rest_python.tsv
timeout -k 5 340 python3 sol/dynamic.py > sol/results/dynamic_python.tsv
timeout -k 5 340 rustc --edition=2021 -D warnings -O sol/dynamic.rs -o build/sol-bin/dynamic
timeout -k 5 340 build/sol-bin/dynamic > sol/results/dynamic_rust.tsv
timeout -k 5 340 python3 sol/pair_frequency.py > sol/results/pair_frequency_python.tsv
timeout -k 5 340 rustc --edition=2021 -D warnings -O sol/pair_frequency.rs -o build/sol-bin/pair_frequency
timeout -k 5 340 build/sol-bin/pair_frequency > sol/results/pair_frequency_rust.tsv
timeout -k 5 340 python3 sol/relic.py > sol/results/relic_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/relic.wls > sol/results/relic_wolfram.tsv
timeout -k 5 340 python3 sol/relic_population.py > sol/results/relic_population_python.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/relic_population.wls > sol/results/relic_population_wolfram.tsv
timeout -k 5 340 python3 sol/summarize2.py > sol/results/scalars_continuation.tsv
timeout -k 5 340 code/scripts/wolfram_run.sh sol/figures2.wls

# Reproducibility gate: every tracked result table must match the committed
# state exactly. Figures are PDF and carry compile timestamps; their numerical
# sources are the tracked tables compared here.
git --no-pager diff --exit-code -- sol/results
printf 'All restart calculations passed and every tracked result reproduced byte-for-byte.\n'
