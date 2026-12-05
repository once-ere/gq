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
# THE MANUSCRIPT.  The manuscript "Toward Quantum Gravity" is the one document
# whose master is a LaTeX file and not a Markdown file: its Markdown form
# manuscript/toward_quantum_gravity.md is made FROM the LaTeX file.  So it is
# not given to build_doc.sh (which would overwrite the LaTeX file); it is built
# first, by code/scripts/build_manuscript.sh, so that the provenance file of
# the manuscript, built later, prints its current fingerprints.  The output of
# that script is kept in reports/manuscript/build_manuscript.out.txt, which the
# provenance file of the manuscript prints.
#
# USE (from any folder):   code/scripts/build_all.sh
# Each document is limited to 360 seconds by build_doc.sh.
# -----------------------------------------------------------------------------
set -uo pipefail
cd "$(dirname "$0")/../.."
status=0
# The hard rules E1 to E6 (5 December 2026): documents on the list claims/LEGACY.txt (the documents of the
# stopped first model, written before those rules) are frozen and are skipped; so is the manuscript of that
# model while its LaTeX file is on the list.
if [ -d manuscript/src ] && ! grep -qxF "manuscript/toward_quantum_gravity.tex" claims/LEGACY.txt; then
  mkdir -p reports/manuscript
  code/scripts/build_manuscript.sh 2>&1 | tee reports/manuscript/build_manuscript.out.txt || status=1
fi
first=(); second=()
while IFS= read -r f; do
  case "$f" in
    manuscript/toward_quantum_gravity.md) ;;       # made from the LaTeX file, see above
    "NEW HARD RULES.md") ;;                        # the owner's rules: built by build_rules_file.sh
    *_provenance.md|provenance/*) second+=("$f") ;;
    *) first+=("$f") ;;
  esac
done < <(git ls-files '*.md' | sort)
for f in "${first[@]}" "${second[@]}"; do
  if grep -qxF "$f" claims/LEGACY.txt; then
    echo "build_all: skipped (frozen, claims/LEGACY.txt): $f"
    continue
  fi
  code/scripts/build_doc.sh "$f" || status=1
done
code/scripts/build_rules_file.sh || status=1
exit $status
