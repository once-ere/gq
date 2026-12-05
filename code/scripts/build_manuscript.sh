#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# build_manuscript.sh -- PROJECT gq, item [8]: make the manuscript
# "Toward Quantum Gravity" (REVTeX 4.2, for Physical Review D) in its three
# forms .tex, .pdf and .md, and the folder of the files to upload.
#
# USE (from any folder, after code/scripts/run_all.sh):
#     code/scripts/build_manuscript.sh
#
# WHAT IT DOES
#   1. python3 code/python/manuscript_numbers.py
#        reads every number of the manuscript from the result tables of the
#        programs and writes reports/manuscript/numbers_registry.tsv;
#   2. python3 code/python/manuscript_make.py
#        joins the source parts manuscript/src/part*.tex, puts the numbers in,
#        refuses any decimal number typed by hand, and writes
#        manuscript/toward_quantum_gravity.tex and
#        reports/manuscript/numbers_used.tsv;
#   3. latexmk (pdflatex and BibTeX, style apsrev4-2) in
#        build/latex/toward_quantum_gravity/, with a time limit of 360 seconds
#        (HARD RULE 0 of the project); the PDF and the list of references
#        (.bbl) are copied next to the .tex;
#   4. checks the LaTeX log: it fails if there is an error, an undefined
#        reference or citation, or an undefined control sequence, and reports
#        the number of pages and of overfull-box warnings;
#   5. python3 code/python/tex2md.py
#        writes manuscript/toward_quantum_gravity.md, the Markdown form of the
#        same text (numbers of sections, equations, tables, figures and
#        references are taken from the files that LaTeX wrote, so they are the
#        numbers of the PDF);
#   6. python3 code/python/manuscript_submission.py
#        makes the folder manuscript/submission/: the files that the author
#        uploads to the journal, with simple names (the .tex with the list of
#        references put in, fig01.pdf ... fig11.pdf); the script then compiles
#        that folder once by itself, as a test that nothing is missing, and
#        compares the number of pages.  Nothing is uploaded: the author
#        submits himself.
#
# REQUIREMENTS: python3 (3.10 or later), a TeX Live with latexmk, pdflatex,
# bibtex and REVTeX 4.2, and the program timeout.
# -----------------------------------------------------------------------------
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
name=toward_quantum_gravity
# The hard rules E1 to E6 (5 December 2026): the manuscript of the stopped first model was written before those
# rules.  While its LaTeX file is on the list claims/LEGACY.txt it is frozen, and this script builds nothing.
if grep -qxF "manuscript/$name.tex" claims/LEGACY.txt; then
  echo "build_manuscript: manuscript/$name.tex is on the list claims/LEGACY.txt (written before the hard rules E1 to E6): frozen, not built" >&2
  exit 1
fi
out="build/latex/$name"
mkdir -p "$out"

python3 code/python/manuscript_numbers.py > "$out/manuscript_numbers.stdout"
tail -1 "$out/manuscript_numbers.stdout"
python3 code/python/manuscript_make.py

compile() {   # compile() DIRECTORY-OF-THE-TEX OUTPUT-DIRECTORY
  local src="$1" dst="$2"
  TEXINPUTS="$root:$root/$src:" BIBINPUTS="$root/$dst:$root/$src:" \
    timeout -k 10 360 latexmk -pdf -bibtex -interaction=nonstopmode -halt-on-error \
    -output-directory="$dst" "$src/$name.tex" > "$dst/latexmk.stdout" 2>&1
}
check_log() { # check_log LOGFILE WHAT
  local log="$1" what="$2"
  if grep -q -E "undefined references|Undefined control sequence|Reference .* undefined|Citation .* undefined|multiply defined" "$log"; then
    echo "build_manuscript: undefined or multiply defined references or commands in $what:" >&2
    grep -E "undefined|Undefined|multiply" "$log" | sort | uniq | head -30 >&2
    return 1
  fi
}

if ! compile manuscript "$out"; then
  echo "build_manuscript: LaTeX FAILED (log: $out/$name.log)" >&2
  grep -n -A6 "^!" "$out/$name.log" | head -60 >&2 || true
  exit 1
fi
cp "$out/$name.pdf" "manuscript/$name.pdf"
cp "$out/$name.bbl" "manuscript/$name.bbl"
check_log "$out/$name.log" "the manuscript"
pages="$(pdfinfo "manuscript/$name.pdf" 2>/dev/null | awk '/^Pages/{print $2}')"
over="$(grep -c "Overfull" "$out/$name.log" || true)"
echo "build_manuscript: manuscript/$name.pdf ($pages pages, $over overfull-box warnings)"

python3 code/python/tex2md.py

# ---- the folder of the files to upload ----------------------------------------
sub="manuscript/submission"
mkdir -p "$sub"
rm -f "$sub"/fig??.pdf "$sub/$name.tex"
python3 code/python/manuscript_submission.py "$sub"
subout="build/latex/${name}_submission"
rm -rf "$subout"
mkdir -p "$subout"
if ! ( cd "$sub" && TEXINPUTS=".:" timeout -k 10 360 latexmk -pdf -interaction=nonstopmode -halt-on-error \
        -output-directory="$root/$subout" "$name.tex" > "$root/$subout/latexmk.stdout" 2>&1 ); then
  echo "build_manuscript: the folder $sub does NOT compile by itself (log: $subout/$name.log)" >&2
  grep -n -A6 "^!" "$subout/$name.log" | head -40 >&2 || true
  exit 1
fi
check_log "$subout/$name.log" "the folder $sub"
subpages="$(pdfinfo "$subout/$name.pdf" 2>/dev/null | awk '/^Pages/{print $2}')"
if [ "$subpages" != "$pages" ]; then
  echo "build_manuscript: the folder $sub gives $subpages pages, the manuscript $pages" >&2
  exit 1
fi
echo "build_manuscript: $sub compiles by itself ($subpages pages, the same as the manuscript); files:"
ls "$sub" | sed 's/^/    /'
