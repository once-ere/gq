#!/usr/bin/env bash
# rules_fingerprints.sh -- PROJECT gq: write the SHA-256 fingerprints and sizes of the rule file in its two forms,
# whose names contain a space, to reports/handoff/rules_fingerprints.txt, for the instructions on the use of the
# handoff (the program that fills the blocks of a document cannot read a name with a space).
# USE (from the top folder of the repository): code/scripts/rules_fingerprints.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
{
  echo "SHA-256 fingerprints (first column) and sizes in bytes of the rule file, by: shasum -a 256 and wc -c"
  for f in "NEW HARD RULES.md" "NEW HARD RULES.pdf"; do
    printf '%s  %s bytes  %s\n' "$(shasum -a 256 "$f" | cut -d' ' -f1)" "$(wc -c < "$f" | tr -d ' ')" "$f"
  done
} > reports/handoff/rules_fingerprints.txt
cat reports/handoff/rules_fingerprints.txt
