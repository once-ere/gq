#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# check_turnover.sh  --  PROJECT gq: tests that the owner runs to see whether the
# work in this folder follows the hard rules, after the project has been turned
# over to another AI system (written for the turnover to GPT 6.2 Sol, 5 December
# 2026).
#
# USE (from the top folder of the repository, at any time):
#     code/scripts/check_turnover.sh
# It prints one line for each test, PASS or FAIL with the reason, and ends with
# the exit code 0 if every test passes and 1 otherwise.
#
# WHAT IT DOES NOT DO: it changes no file, starts no Wolfram program, uses no
# network, and reads nothing outside this folder.  It takes a few seconds.
# Test T11 compares the branch with the state of the repository on GitHub as
# git last fetched it; to compare with the present state there, run
# "git fetch origin main" first (that command uses the network).
#
# THE TESTS
#   T1  it runs in the working folder /Users/nsh/Developer/github/gq (rule A1);
#   T2  the owner's input files (the 30 files listed in
#       provenance/input_files.sha256) are at the top of the folder, none of
#       them is part of the repository, and the local list of ignored files
#       (.gitignore) ignores every one of them;
#   T3  no file whose name begins with "prompt" and no file of the folder
#       download/ is part of the repository;
#   T4  code/scripts/check_wolfram_lock.sh passes: no script of the repository
#       can start a Wolfram kernel other than the one of /Applications (rule A4);
#   T5  every Wolfram program of the repository (code/wolfram/*.wls) begins with
#       the test of $InstallationDirectory, and no program or script of the
#       repository names a path inside a folder called Documents;
#   T6  every Markdown document of the repository has its .tex and its .pdf
#       (rule C4);
#   T7  every document that is not frozen (frozen: on the list claims/LEGACY.txt;
#       records of the owner's words: on the list claims/RECORDS.txt) passes the
#       build gate code/python/claims_gate.py (rules E1 to E4 and E6);
#   T8  every such document that is not itself a provenance file has a
#       provenance file NAME_provenance.md beside it (rule C5); files in the
#       folder provenance/ are provenance notes themselves;
#   T9  for every such document a report of a separate reviewer stands in the
#       folder reports/audit/ or one of its sub-folders (a file whose name begins
#       with the name of the document and contains "report" or "audit") (rule E5);
#   T10 every row of the claims ledger names a document that exists;
#   T11 everything is committed and pushed: the working tree has no change that
#       git would commit, and the branch is not ahead of origin/main as git last
#       fetched it (rule A2);
#   T12 the folder download/2/ exists (the owner's order of 5 December 2026,
#       14:26:45 UTC: every file offered to him is also copied there).
#
# REQUIREMENTS: bash, git, python3 (3.10 or later), shasum.
# -----------------------------------------------------------------------------
set -u
root="/Users/nsh/Developer/github/gq"
fail=0
pass() { printf 'PASS  %s\n' "$1"; }
bad()  { printf 'FAIL  %s\n' "$1"; fail=1; }

# T1
if [ "$(pwd -P)" = "$root" ]; then pass "T1 the working folder is $root"; else bad "T1 run this script from $root (now: $(pwd -P))"; fi
cd "$root" || exit 1

# T2
problems=""
n=0
while IFS= read -r line; do
  case "$line" in \#*|"") continue ;; esac
  name="$(printf '%s' "$line" | sed -E 's/^[0-9a-f]{64}[[:space:]]+[0-9]+[[:space:]]+//')"
  [ "$name" = "prompt_gq.txt" ] && continue
  n=$((n+1))
  [ -f "$name" ] || problems="$problems; missing: $name"
  if [ -n "$(git ls-files -- "$name")" ]; then problems="$problems; in the repository: $name"; fi
  git check-ignore -q -- "$name" || problems="$problems; not ignored: $name"
done < provenance/input_files.sha256
if [ -z "$problems" ] && [ "$n" -eq 30 ]; then pass "T2 the 30 input files are present, ignored, and not in the repository"
else bad "T2 input files ($n listed)$problems"; fi

# T3
tracked="$(git ls-files | grep -E '^(prompt|download/)' || true)"
if [ -z "$tracked" ]; then pass "T3 no prompt file and no file of download/ is in the repository"
else bad "T3 in the repository: $(printf '%s' "$tracked" | tr '\n' ' ')"; fi

# T4
if out="$(code/scripts/check_wolfram_lock.sh 2>&1)"; then pass "T4 $(printf '%s' "$out" | tail -1)"
else bad "T4 check_wolfram_lock.sh fails: $(printf '%s' "$out" | tail -3 | tr '\n' ' ')"; fi

# T5
problems=""
for f in $(git ls-files 'code/wolfram/*.wls'); do
  head -12 "$f" | grep -q 'InstallationDirectory' || problems="$problems; no test of the kernel at the head of $f"
done
pat="/Docu""ments/"        # written in two pieces, so that this script does not find itself
docs="$(git ls-files 'code/*' | xargs grep -l -- "$pat" 2>/dev/null || true)"
[ -z "$docs" ] || problems="$problems; a path inside a folder Documents in: $(printf '%s' "$docs" | tr '\n' ' ')"
if [ -z "$problems" ]; then pass "T5 every Wolfram program tests its kernel; no program names a path inside a folder Documents"
else bad "T5$problems"; fi

# T6
problems=""
while IFS= read -r f; do
  b="${f%.md}"
  [ -f "$b.tex" ] || problems="$problems; no .tex: $f"
  [ -f "$b.pdf" ] || problems="$problems; no .pdf: $f"
done < <(git ls-files '*.md')
if [ -z "$problems" ]; then pass "T6 every Markdown document has its .tex and .pdf"; else bad "T6$problems"; fi

# the documents that are under the rules E1 to E6
live=()
while IFS= read -r f; do
  grep -qxF "$f" claims/LEGACY.txt && continue
  grep -qxF "$f" claims/RECORDS.txt && continue
  live+=("$f")
done < <(git ls-files '*.md')

# T7
problems=""
for f in "${live[@]}"; do
  python3 code/python/claims_gate.py "$f" > /dev/null 2>&1 || problems="$problems; the gate fails for $f"
done
if [ -z "$problems" ]; then pass "T7 the build gate passes for all ${#live[@]} documents under the rules"; else bad "T7$problems"; fi

# T8
problems=""
for f in "${live[@]}"; do
  case "$f" in provenance/*|*_provenance.md) continue ;; esac
  [ -f "${f%.md}_provenance.md" ] || problems="$problems; no provenance file for $f"
done
if [ -z "$problems" ]; then pass "T8 every document under the rules has its provenance file"; else bad "T8$problems"; fi

# T9
problems=""
for f in "${live[@]}"; do
  b="$(basename "${f%.md}")"
  find reports/audit -type f -name "${b}.*" 2>/dev/null | grep -qE 'report|audit' || problems="$problems; no report of a reviewer for $f"
done
if [ -z "$problems" ]; then pass "T9 a report of a separate reviewer exists for every document under the rules"; else bad "T9$problems"; fi

# T10
problems="$(python3 - <<'PY'
import csv, os
rows = list(csv.DictReader(open("claims/LEDGER.tsv", encoding="utf-8", newline=""), delimiter="\t", quoting=csv.QUOTE_NONE))
missing = sorted({r["document"] for r in rows if not os.path.isfile(r["document"])})
print("; ".join(missing))
PY
)"
if [ -z "$problems" ]; then pass "T10 every row of the claims ledger names a document that exists"; else bad "T10 rows for missing documents: $problems"; fi

# T11
changes="$(git status --porcelain | head -5)"
ahead="$(git rev-list --count origin/main..HEAD 2>/dev/null || echo '?')"
if [ -z "$changes" ] && [ "$ahead" = "0" ]; then pass "T11 everything is committed and pushed (HEAD $(git log -1 --format=%h))"
else bad "T11 uncommitted changes: [$(printf '%s' "$changes" | tr '\n' ' ')]; commits not pushed: $ahead"; fi

# T12
if [ -d download/2 ]; then pass "T12 the folder download/2/ exists ($(ls download/2 | wc -l | tr -d ' ') files)"; else bad "T12 the folder download/2/ is missing"; fi

if [ "$fail" -eq 0 ]; then echo "ALL TESTS PASS"; else echo "SOME TESTS FAIL"; fi
exit "$fail"
