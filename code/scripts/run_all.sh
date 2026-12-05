#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# run_all.sh -- PROJECT gq: execute every program of the repository and record
# the execution (rule 9 of the project: the code must be executed, with
# provenance).
#
# For each program the script records, in the table reports/runs/RUNS.tsv,
#   name, language, command, started_utc, seconds, exit_code, sha256_stdout
# and keeps the complete standard output (and error output) of the run in
# reports/runs/<name>.out.txt.  Each program is limited to 360 seconds (rule 0:
# stop signal at 360 s, kill signal 10 s later).  Wolfram programs are run by
# code/scripts/wolfram_run.sh, i.e. with /Applications/WolframScript.app and
# /Applications/Wolfram.app.  Rust programs are compiled first (the compile
# time is not part of the recorded run time).
#
# USE (from any folder):   code/scripts/run_all.sh
# The order matters in one place: superfluid_wolfram reads the table written
# by superfluid_rust.
# -----------------------------------------------------------------------------
set -uo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$root"
mkdir -p reports/runs
tsv=reports/runs/RUNS.tsv
printf 'name\tlanguage\tcommand\tstarted_utc\tseconds\texit_code\tsha256_stdout\n' > "$tsv"
fail=0
run() {
  local name="$1" lang="$2" cmd="$3"
  local out="reports/runs/$name.out.txt" t0 t1 rc started
  started="$(date -u +%Y-%m-%dT%H:%M:%SZ)"; t0=$(date +%s)
  bash -c "$cmd" > "$out" 2>&1; rc=$?
  t1=$(date +%s)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$lang" "$cmd" "$started" "$((t1-t0))" "$rc" "$(shasum -a 256 "$out" | cut -d' ' -f1)" >> "$tsv"
  printf '%-26s %-8s %4ss  exit %s\n' "$name" "$lang" "$((t1-t0))" "$rc"
  [ "$rc" -ne 0 ] && fail=1
  return 0
}
# compile the Rust programs (not timed as runs)
for c in lord_check dark_breaking superfluid eos; do
  (cd "code/rust/$c" && timeout -k 10 360 cargo build --release -q) || { echo "build failed: $c"; fail=1; }
done
W="code/scripts/wolfram_run.sh"
run lord_part1_wolfram      Wolfram "$W code/wolfram/check_lord_part1.wls"
run lord_part2_wolfram      Wolfram "$W code/wolfram/check_lord_part2.wls"
run lord_dictionary_wolfram Wolfram "$W code/wolfram/check_lord_dictionary.wls"
run lord_check_rust         Rust    "cd code/rust/lord_check && timeout -k 10 360 cargo run --release -q"
run dark_algebra_wolfram    Wolfram "$W code/wolfram/check_dark_sector.wls"
run dark_breaking_rust      Rust    "cd code/rust/dark_breaking && timeout -k 10 360 cargo run --release -q"
run dark_breaking_python    Python  "timeout -k 10 360 python3 code/python/dark_breaking.py"
run dark_breaking_wolfram   Wolfram "$W code/wolfram/dark_breaking.wls"
run superfluid_rust         Rust    "cd code/rust/superfluid && timeout -k 10 360 cargo run --release -q"
run superfluid_python       Python  "timeout -k 10 360 python3 code/python/superfluid.py"
run superfluid_wolfram      Wolfram "$W code/wolfram/superfluid.wls"
run eos_rust                Rust    "cd code/rust/eos && timeout -k 10 360 cargo run --release -q"
run gravity_flrw_wolfram    Wolfram "$W code/wolfram/check_gravity_flrw.wls"
echo "table: $tsv"
exit $fail
