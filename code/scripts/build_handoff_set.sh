#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# build_handoff_set.sh  --  PROJECT gq: build the handoff for GPT 6.2 Sol and the
# files that depend on it, in the only order in which every printed fact is
# up to date.
#
# WHY A SCRIPT. The table of the documents in the handoff prints the version and
# the number of pages of the other documents; the instructions for its use print
# the fingerprints of the handoff; the provenance files print the outputs of the
# checks of the handoff and of the test script. Each file must therefore be
# built after the files whose facts it prints.
#
# USE (from the top folder of the repository): code/scripts/build_handoff_set.sh
# It stops at the first step that fails. The last step runs the test script; its
# test T11 fails until the files are committed and pushed.
# -----------------------------------------------------------------------------
set -euo pipefail
cd "$(dirname "$0")/../.."
code/scripts/build_doc.sh NEW_HARD_RULES_provenance.md provenance/timeouts/T3_reviewers.md provenance/timeouts/HANDOFF_T3_reviewers.md
python3 code/python/handoff_assemble.py HANDOFF_GPT_6_2_Sol.md
python3 code/python/handoff_ledger.py HANDOFF_GPT_6_2_Sol.md
code/scripts/build_doc.sh HANDOFF_GPT_6_2_Sol.md
code/scripts/rules_fingerprints.sh > /dev/null
code/scripts/build_doc.sh HANDOFF_GPT_6_2_Sol_INSTRUCTIONS.md
git add -A
code/scripts/check_turnover.sh > reports/handoff/check_turnover_build.out.txt || true
code/scripts/build_doc.sh HANDOFF_GPT_6_2_Sol_INSTRUCTIONS_provenance.md
python3 code/python/handoff_check.py > reports/handoff/check.out.txt
python3 code/python/claims_gate.py HANDOFF_GPT_6_2_Sol.md > reports/handoff/gate.out.txt
code/scripts/build_doc.sh HANDOFF_GPT_6_2_Sol_provenance.md
git add -A
tail -1 reports/handoff/check.out.txt
code/scripts/check_turnover.sh || true
