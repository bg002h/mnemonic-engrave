#!/usr/bin/env bash
# What a person gets with a downloaded archive: the step "Assemble per-platform
# archives" of .github/workflows/release.yml is run as it stands on stand-in
# binaries. Then the archive must hold the licences, and the commands printed in
# its VERIFY.txt must work in the folder that VERIFY.txt names.
#
# Needs minisign, zip, tar and python3 with yaml. Writes only under a fresh
# temporary folder; the signing key is made there for this run.
#
#   bash scripts/test/release-archive-test.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok    $1"; }
bad() { echo "FAIL  $1"; fail=1; }

cat > "$T/step.py" <<'EOF'
import sys, yaml
jobs = yaml.safe_load(open(sys.argv[1]))["jobs"]
steps = {s.get("name"): s for s in jobs["assemble"]["steps"]}
sys.stdout.write(steps[sys.argv[2]]["run"])
EOF
python3 -I "$T/step.py" "$ROOT/.github/workflows/release.yml" \
  "Assemble per-platform archives" > "$T/pack.sh"

W="$T/work"
mkdir -p "$W/artifacts/me-preview-binaries"
for t in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-unknown-linux-musl \
  aarch64-unknown-linux-musl x86_64-apple-darwin aarch64-apple-darwin; do
  mkdir -p "$W/artifacts/me-$t"
  echo "$t" > "$W/artifacts/me-$t/me-$t"
done
mkdir -p "$W/artifacts/me-x86_64-pc-windows-msvc"
echo win > "$W/artifacts/me-x86_64-pc-windows-msvc/me-x86_64-pc-windows-msvc.exe"
for p in linux-amd64 linux-arm64 darwin-amd64 darwin-arm64 windows-amd64.exe; do
  echo "$p" > "$W/artifacts/me-preview-binaries/me-preview-$p"
done
cp "$ROOT/LICENSE" "$ROOT/UNLICENSE" "$ROOT/minisign.pub" "$W/"
echo "third party" > "$W/THIRD_PARTY_LICENSES"
(cd "$W" && GITHUB_REF_NAME=v9.9.9 GITHUB_REF_TYPE=tag bash "$T/pack.sh" > "$T/pack.out")

# The download folder: archives, sums and signature side by side, as on the
# release page. The throwaway key stands in for the pinned one.
(cd "$W/release" && sha256sum mnemonic-engrave-* > SHA256SUMS)
minisign -G -W -f -p "$T/k.pub" -s "$T/k.sec" > /dev/null
minisign -S -s "$T/k.sec" -m "$W/release/SHA256SUMS" > /dev/null
PIN="$(sed -n 2p "$ROOT/minisign.pub")"
KEY="$(sed -n 2p "$T/k.pub")"

A=mnemonic-engrave-v9.9.9-linux-amd64.tar.gz
mkdir "$T/one" "$T/x"
cp "$W/release/$A" "$W/release/SHA256SUMS" "$W/release/SHA256SUMS.minisig" "$T/one/"
tar -xzf "$T/one/$A" -C "$T/x"

for f in LICENSE UNLICENSE THIRD_PARTY_LICENSES; do
  if [ -s "$T/x/$f" ]; then ok "the archive holds $f"; else bad "the archive holds no $f"; fi
done

# The commands of VERIFY.txt are its lines indented by five spaces or more.
# Before it names a folder they are run where the reader is: beside VERIFY.txt.
if grep -q 'folder' "$T/x/VERIFY.txt"; then at="$T/one"; else at="$T/x"; fi
n=0
while IFS= read -r cmd; do
  n=$((n + 1))
  cmd="${cmd//$PIN/$KEY}"
  if (cd "$at" && bash -c "$cmd") > "$T/cmd.out" 2>&1; then
    ok "VERIFY.txt: ${cmd%% -P*}"
  else
    bad "VERIFY.txt: ${cmd%% -P*}: $(tail -1 "$T/cmd.out")"
  fi
done < <(sed -n -E 's/^ {5,}((minisign|sha256sum) .*)$/\1/p' "$T/x/VERIFY.txt")
if [ "$n" -ge 2 ]; then ok "$n commands run"; else bad "only $n commands found"; fi

# The check can say no: one byte more in the archive.
echo x >> "$T/one/$A"
if (cd "$T/one" && sha256sum -c SHA256SUMS --ignore-missing) > /dev/null 2>&1; then
  bad "a changed archive passes"
else
  ok "a changed archive is refused"
fi
exit "$fail"
