#!/usr/bin/env bash
# check-picotool-order.sh -- no printed `picotool load` line may put the BIN
# offset option before the file name. picotool matches its option groups in
# order (`load [flags] <filename> [-t <type>] [-o <offset>]`), and 2.2.0-a4 and
# 2.3.1 both answer the other order with `ERROR: unexpected option: -o`.
#
# Scanned: every tracked file except third_party/, vendor/, the agent reports
# and design/FOLLOWUPS.md (which quote the refused line), and this script.
# Not covered: a command wrapped before its `-o`, and a command built from
# variables or an argv array.
#
#   demo/sh2/check-picotool-order.sh      # exit 0 = no such line
set -euo pipefail
cd "$(dirname "$0")/../.."

# `-o <offset>` reached through load's flags and `-t` alone (so no file name
# yet), then either a further word or the end of the line. A fragment that
# stops at the offset inside backticks names no file and is not a command.
BAD='picotool +load( +(--verify|--ignore-partitions|-[vxunN]|-t +[a-z0-9]+))* +-o +[^ `]+( +[^ #`|]| *$)'

# The pattern is tried on a refused and an accepted line first, so a pattern
# that matches nothing cannot pass the tree.
printf '%s\n' 'picotool load --verify -t bin -o 0x10D00000 a.bin' | grep -qE -- "$BAD" \
  || { echo "picotool order check: the pattern misses a refused line" >&2; exit 2; }
if printf '%s\n' 'picotool load --verify a.bin -t bin -o 0x10D00000' | grep -qE -- "$BAD"; then
  echo "picotool order check: the pattern flags an accepted line" >&2; exit 2
fi

rc=0
hits=$(git grep -nIE -e "$BAD" -- . ':!third_party' ':!vendor' ':!design/agent-reports' \
         ':!design/FOLLOWUPS.md' ':!demo/sh2/check-picotool-order.sh') || rc=$?
case $rc in
  1) echo "OK: no printed picotool load line puts -o before the file name." ;;
  0) printf '%s\n' "$hits"
     echo "FAIL: picotool refuses these. Write: picotool load [flags] <file> -t bin -o <offset>" >&2
     exit 1 ;;
  *) echo "picotool order check: git grep failed (exit $rc)" >&2; exit 2 ;;
esac
