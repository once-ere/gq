#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# build_rules_file.sh  --  PROJECT gq: make the LaTeX and the PDF form of the
# file "NEW HARD RULES.md" (the HARD RULES of the owner of the project).
#
# WHY A SCRIPT OF ITS OWN.  The file is the owner's text and must stay exactly
# as he adopted it.  It differs from the documents of the project in two ways
# that matter for the build: its last line is a second line of the form
# "# ...", which the converter code/python/md2tex.py refuses, and its name
# contains spaces.  This script therefore works on a copy with a name without
# spaces, in which only that last line is written as a line in bold type, and
# copies the results back under the name of the file.  The copy differs from the
# file only in that last line.  The file is not sent through the build gate of
# the claims: it is the text of the rules, not a document of the project's own
# statements.
#
# USE (from the top folder of the repository):  code/scripts/build_rules_file.sh
# -----------------------------------------------------------------------------
set -euo pipefail
cd "$(dirname "$0")/../.."
src="NEW HARD RULES.md"
out=build/rules
mkdir -p "$out"
test "$(tail -n 1 "$src")" = "# END OF HARD RULES"
sed '$s/^# END OF HARD RULES$/**END OF HARD RULES**/' "$src" > "$out/NEW_HARD_RULES.md"
python3 code/python/md2tex.py "$out/NEW_HARD_RULES.md" "$out/NEW_HARD_RULES.tex"
( cd "$out" && timeout -k 10 360 latexmk -pdf -interaction=nonstopmode -halt-on-error NEW_HARD_RULES.tex > latexmk.stdout 2>&1 )
cp "$out/NEW_HARD_RULES.tex" "NEW HARD RULES.tex"
cp "$out/NEW_HARD_RULES.pdf" "NEW HARD RULES.pdf"
pages="$(pdfinfo "NEW HARD RULES.pdf" | awk '/^Pages/{print $2}')"
over="$(grep -c "Overfull" "$out/NEW_HARD_RULES.log" || true)"
echo "build_rules_file: NEW HARD RULES.md -> NEW HARD RULES.tex, NEW HARD RULES.pdf ($pages pages, $over overfull-box warnings)"
