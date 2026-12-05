#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# build_all.sh -- PROJECT gq: make the .tex and .pdf versions of every document
# of the repository, in the right order.
#
# WHY THE ORDER MATTERS.  The provenance file of a document prints the SHA-256
# fingerprints of the .md and .tex files of that document.  So each document
# is built before its provenance file.  (A provenance file is recognized by
# its name: it ends in "_provenance.md", or it lies in the folder provenance/.)
#
# WHEN TO RUN IT.  After code/scripts/run_all.sh (the documents print the
# records and outputs of the last execution of the programs), and after any
# change of a document or of a program.
#
# USE (from any folder):   code/scripts/build_all.sh
# Each document is limited to 360 seconds by build_doc.sh.
# -----------------------------------------------------------------------------
set -uo pipefail
cd "$(dirname "$0")/../.."
status=0
first=(); second=()
while IFS= read -r f; do
  case "$f" in
    *_provenance.md|provenance/*) second+=("$f") ;;
    *) first+=("$f") ;;
  esac
done < <(git ls-files '*.md' | sort)
for f in "${first[@]}" "${second[@]}"; do
  code/scripts/build_doc.sh "$f" || status=1
done
exit $status
