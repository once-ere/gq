#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# run_one.sh -- PROJECT gq: run ONE program and record the run, in the same form
# as code/scripts/run_all.sh records all programs, so that a document can print
# the execution record and the complete output (blocks <!-- GQ:RUN name -->,
# filled by code/python/fill_blocks.py).
#
# WHAT IT DOES
#   1. runs the command (through bash, from the top folder of the repository),
#      with the time limit of rule A5 of the project: the stop signal after 360
#      seconds and the kill signal 10 seconds later;
#   2. writes the complete output (standard output and standard error) to
#      reports/runs/NAME.out.txt;
#   3. replaces the row NAME of reports/runs/RUNS.tsv (or appends it) with
#        name  language  command  started_utc  seconds  exit_code  sha256_stdout
#      (the SHA-256 is that of the output file).
#   The Wolfram lock (code/scripts/check_wolfram_lock.sh) must pass first.
#
# USE (from any folder):
#   code/scripts/run_one.sh NAME LANGUAGE "COMMAND"
#   for example
#   code/scripts/run_one.sh model2_dark_python Python "python3 code/python/model2_dark.py"
# EXIT CODE: that of the command (124 or 137 if the time limit stopped it).
# PROVENANCE: written by the assistant of PROJECT gq (an artificial-intelligence
# model) for Patrick Lee Nash, Ph.D., 5 December 2026.
# -----------------------------------------------------------------------------
set -uo pipefail
if [ "$#" -ne 3 ]; then echo "usage: run_one.sh NAME LANGUAGE \"COMMAND\"" >&2; exit 2; fi
name="$1"; lang="$2"; cmd="$3"
root="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$root"
code/scripts/check_wolfram_lock.sh > /dev/null || { echo "run_one: the Wolfram lock failed; nothing was run" >&2; exit 1; }
mkdir -p reports/runs
tsv=reports/runs/RUNS.tsv
[ -f "$tsv" ] || printf 'name\tlanguage\tcommand\tstarted_utc\tseconds\texit_code\tsha256_stdout\n' > "$tsv"
out="reports/runs/$name.out.txt"
started="$(date -u +%Y-%m-%dT%H:%M:%SZ)"; t0=$(date +%s)
timeout -k 10 360 bash -c "$cmd" > "$out" 2>&1; rc=$?
t1=$(date +%s)
sha="$(shasum -a 256 "$out" | cut -d' ' -f1)"
row="$(printf '%s\t%s\t%s\t%s\t%s\t%s\t%s' "$name" "$lang" "$cmd" "$started" "$((t1-t0))" "$rc" "$sha")"
tmp="$tsv.tmp.$$"          # next to the table, inside the repository
awk -F'\t' -v n="$name" '$1 != n' "$tsv" > "$tmp"
printf '%s\n' "$row" >> "$tmp"
mv "$tmp" "$tsv"
printf 'run_one: %-28s %-8s %4ss  exit %s  (%s)\n' "$name" "$lang" "$((t1-t0))" "$rc" "$out"
exit "$rc"
