#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# check_wolfram_lock.sh -- PROJECT gq: make sure that no file of the repository
# can start a Wolfram kernel other than the one of /Applications/Wolfram.app.
#
# WHY.  Rule 0 of the project allows two Wolfram applications only:
#     /Applications/WolframScript.app   and   /Applications/Wolfram.app .
# The program wolframscript, called without the name of a kernel, chooses a
# kernel by itself ("the most recent version of the Wolfram Language found on
# the local system", in the words of its own help text).  On the computer of the
# project that choice fell on another copy of the Wolfram application, which the
# owner of the computer has declared off limits: it must never be started, read
# or listed.  This script therefore refuses the repository if any of its
# programs could start a kernel that is not named explicitly.
#
# WHAT IT CHECKS (it only reads files of the repository; it starts nothing):
#   1. no Wolfram program (code/wolfram/*.wls) begins with a "#!" line, so that
#      none can be started as a command;
#   2. every Wolfram program contains the test of $InstallationDirectory that
#      stops it on any kernel other than the one of /Applications/Wolfram.app;
#   3. in the shell scripts (code/scripts/*.sh) every line that starts the
#      program wolframscript gives it the option -local with the kernel of
#      /Applications/Wolfram.app.
# EXIT CODE: 0 if all three hold, 1 otherwise.
# USE (from any folder):   code/scripts/check_wolfram_lock.sh
# -----------------------------------------------------------------------------
set -uo pipefail
cd "$(dirname "$0")/../.."
bad=0
for f in code/wolfram/*.wls; do
  if [ "$(head -c 2 "$f")" = "#!" ]; then echo "LOCK: $f begins with #! and could be started as a command"; bad=1; fi
  if ! grep -q 'If\[\$InstallationDirectory =!= "/Applications/Wolfram.app/Contents"' "$f"; then
    echo "LOCK: $f does not test the kernel"; bad=1; fi
done
for f in code/scripts/*.sh; do
  # lines that run the program: they contain the variable that holds its path ("$WS" or "$WSBIN") followed by an option
  while IFS= read -r line; do
    case "$line" in
      *'-version'*) ;;                                   # prints the version of WolframScript; starts no kernel
      *'-local "$WK"'*|*'-local "$WKBIN"'*) ;;           # the kernel is named
      *) echo "LOCK: $f starts wolframscript without naming the kernel: $line"; bad=1 ;;
    esac
  done < <(grep -E '"\$(WS|WSBIN)" +-' "$f" | grep -v '^[[:space:]]*#')
  # the bare command must not be used at all
  if grep -E '(^|[;&|(] *|timeout[^#]* )wolframscript +-' "$f" | grep -v '^[[:space:]]*#' | grep -q .; then
    echo "LOCK: $f uses the bare command wolframscript"; bad=1; fi
done
grep -q '^WK="/Applications/Wolfram.app/Contents/MacOS/WolframKernel"$' code/scripts/wolfram_run.sh || { echo "LOCK: wolfram_run.sh does not name the kernel of /Applications/Wolfram.app"; bad=1; }
grep -q '^WS="/Applications/WolframScript.app/Contents/MacOS/wolframscript"$' code/scripts/wolfram_run.sh || { echo "LOCK: wolfram_run.sh does not name the wolframscript of /Applications/WolframScript.app"; bad=1; }
if [ "$bad" -eq 0 ]; then echo "check_wolfram_lock: only /Applications/WolframScript.app and /Applications/Wolfram.app can be started"; fi
exit $bad
