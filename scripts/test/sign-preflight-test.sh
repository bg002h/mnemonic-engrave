#!/usr/bin/env bash
# Synthetic output only. No key, device, signer or firmware image is used.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -f "$work"/{picotool,openssl,go,input.uf2,key,called,input.signed.uf2}; rmdir "$work"' EXIT
cd "$work"
export PATH="$work:$PATH" SEEDHAMMER_DIR="$work" MARKER="$work/called"
printf '%s\n' '#!/bin/sh' 'echo secp256k1' >openssl
printf '%s\n' '#!/bin/sh' 'touch "$MARKER"; exit 1' >go
cat >picotool <<'STUB'
#!/bin/sh
case "$1" in
 version) echo 'picotool v2.3.1' ;;
 info) printf '%s\n' "$REPORT" ;;
 *) exit 1 ;;
esac
STUB
chmod +x picotool openssl go
touch key
echo fixture >input.uf2
good=$'image type: EXE\nMetadata Block 1'
case_check() {
  export REPORT="$1"
  if bash "$root/scripts/sign-firmware.sh" input.uf2 key >/dev/null 2>&1; then exit 1; fi
  if [[ -e called ]]; then echo "invalid metadata reached signer"; exit 1; fi
}
case_check unknown
case_check 'Metadata Block 1'
case_check 'image type: EXE'
case_check "$good"$'\nError reading binary info'
case_check "$good"$'\nrollback version: 1'
case_check "$good"$'\ntbyb: yes'
case_check "$good"$'\npartition table: yes'
for REPORT in "$good" "$good"$'\nMetadata Block 2'; do
  export REPORT
  if bash "$root/scripts/sign-firmware.sh" input.uf2 key >/dev/null 2>&1; then exit 1; fi
  [[ -f called ]] || { echo "valid metadata did not reach stub"; exit 1; }
  rm -f called
done
[[ ! -e input.signed.uf2 ]] || { echo "failed signing left a signed output"; exit 1; }
echo previous >input.signed.uf2
case_check unknown
[[ $(cat input.signed.uf2) == previous ]]
echo 'metadata and output checks passed'
