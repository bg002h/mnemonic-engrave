#!/usr/bin/env bash
# push-via-staging-lookup.test.sh -- the run-lookup row of scripts/push-via-staging.sh.
#
#   bash scripts/test/push-via-staging-lookup.test.sh [path-to-push-via-staging.sh]
#
# Row pvs_lookup_branch_listing: a throwaway repo + bare origin, and a fake gh whose
# `run list --commit <sha>` answers [] (as it did on 2026-12-02 for run 46942303837)
# while `run list --branch ci/staging` lists the run with its exact headSha. The script
# must find the run through the branch listing, judge it green and push the branch.
# Row pvs_lookup_other_sha: the branch listing holds only a run of ANOTHER sha; the
# script must exit 1 with its "no workflow run appeared" FATAL and push nothing
# (the poll sleep is stubbed to 0; the test takes a few seconds).
# DOES NOT COVER: real GitHub behaviour (needs the network), the protected-branch path.
set -uo pipefail
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
S=${1:-$HERE/../push-via-staging.sh}
S=$(cd "$(dirname "$S")" && pwd)/$(basename "$S")
T=$(mktemp -d "${TMPDIR:-/tmp}/pvs-lookup.XXXXXX") || exit 2
trap 'rm -rf "$T"' EXIT
p=0; f=0
ok()  { echo "ok $1"; p=$((p+1)); }
bad() { echo "FAIL $1: $2"; f=$((f+1)); }

mkdir -p "$T/bin"
cat >"$T/bin/sleep" <<'EOS'
#!/bin/sh
exit 0
EOS
cat >"$T/bin/gh" <<'EOS'
#!/usr/bin/env bash
# fake gh. FAKE_RUN_SHA = headSha the branch listing reports. TIP file = real tip.
q=""; mode=""; limit=30; args=("$@")
for ((i=0;i<${#args[@]};i++)); do
  case "${args[i]}" in
    -q|--jq) q=${args[i+1]} ;;
    --commit) mode=commit ;;
    --branch) mode=branch ;;
    --limit) limit=${args[i+1]} ;;
  esac
done
emit() { if [ -n "$q" ]; then jq -r "$q"; else cat; fi; }
case "$1 $2" in
  "run list")
    if [ "$mode" = commit ]; then echo '[]' | emit; exit 0; fi
    jq -nc --arg sha "$FAKE_RUN_SHA" --argjson limit "$limit" --arg scenario "$SCENARIO" '
      def run($id;$head;$result): {databaseId:$id,name:"ci",status:"completed",conclusion:$result,headSha:$head};
      (if $scenario == "rerun" then [run(7;$sha;"success"),run(6;$sha;"failure")]
       elif $scenario == "older" then [range(99) | run(100+.;"old";"failure")] + [run(7;$sha;"success")]
       else [run(7;$sha;"success")] end)[:$limit]' | emit ;;
  "api repos/"*) exit 1 ;;
  "api --paginate")
    printf '{"check_runs":[{"name":"ci","status":"completed","conclusion":"success","id":7}]}' | emit ;;
  *) echo "fake gh: unexpected: $*" >&2; exit 9 ;;
esac
EOS
chmod +x "$T/bin/gh" "$T/bin/sleep"

run_case() { # name expect_rc use_real_sha
  local name=$1 want=$2 real=$3 d=$T/$1
  mkdir -p "$d" && git init -q --bare "$d/o.git" && git init -q -b master "$d/w" || { bad "$name" setup; return; }
  ( cd "$d/w" && git config user.email t@example.invalid && git config user.name t \
    && git remote add origin "$d/o.git" && mkdir scripts && cp "$S" scripts/push-via-staging.sh \
    && git add -A && git commit -qm base && git push -q origin master && git commit -q --allow-empty -m tip ) || { bad "$name" setup; return; }
  local tip; tip=$(git -C "$d/w" rev-parse HEAD)
  local sha=$tip; [ "$real" = 1 ] || sha=0000000000000000000000000000000000000000
  ( cd "$d/w" && PATH="$T/bin:$PATH" SCENARIO=$name FAKE_RUN_SHA=$sha bash scripts/push-via-staging.sh master >"$d/out" 2>"$d/err" ); local rc=$?
  local master; master=$(git -C "$d/o.git" rev-parse master)
  if [ "$rc" != "$want" ]; then bad "$name" "rc=$rc want $want: $(tail -n 3 "$d/err")"; return; fi
  if [ "$real" = 1 ] && [ "$master" != "$tip" ]; then bad "$name" "master not pushed"; return; fi
  if [ "$real" != 1 ] && { [ "$master" = "$tip" ] || ! grep -q "FATAL: no workflow run appeared for $tip" "$d/err"; }; then bad "$name" "wrong refusal"; return; fi
  ok "$name"
}
run_case pvs_lookup_branch_listing 0 1
run_case pvs_lookup_other_sha 1 0
run_case rerun 0 1
run_case older 0 1
echo "push-via-staging-lookup.test: $p passed, $f failed"
[ "$f" = 0 ] && [ "$p" = 4 ]
