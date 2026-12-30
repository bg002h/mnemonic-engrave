#!/usr/bin/env bash
#
# sh2-flash-test.sh -- which file scripts/sh2-flash flashes, and what it refuses.
#
#   bash scripts/test/sh2-flash-test.sh
#
# sh2-flash and scripts/lib run as they stand. nix, picotool, lsusb and the
# signing script are stand-ins, the keys are made here, and no device is touched.
# An "image" is a text file; its stand-in signature is the public key written
# into it, which the picotool stand-in reports as `picotool info -a` does.
#
set -uo pipefail

REPO="$(cd "$(dirname "$0")/../.." && pwd)"
PASS=0; FAIL=0
ok()  { printf '  ok   %s\n' "$*"; PASS=$((PASS + 1)); }
bad() { printf ' FAIL  %s\n' "$*"; FAIL=$((FAIL + 1)); }

T="$(mktemp -d "${TMPDIR:-/tmp}/sh2-flash.XXXXXX")"
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/bin" "$T/engrave/scripts" "$T/fork"
git -C "$T/fork" init -q
cp -r "$REPO/scripts/lib" "$REPO/scripts/check-fork-image.sh" "$T/engrave/scripts/"

for k in mine other; do
  openssl ecparam -name secp256k1 -genkey -noout -out "$T/$k.pem" 2>/dev/null \
    || { echo "sh2-flash-test: openssl could not make a key"; exit 2; }
done
pub() { openssl ec -in "$1" -pubout -conv_form uncompressed -outform DER 2>/dev/null | tail -c 64 | od -An -v -tx1 | tr -d ' \n' | tr a-f A-F; }
FP="$(openssl ec -in "$T/mine.pem" -pubout -conv_form uncompressed -outform DER 2>/dev/null | tail -c 64 | sha256sum | cut -d' ' -f1)"

cat >"$T/bin/nix" <<'STUB'
#!/usr/bin/env bash
# nix run .#build-firmware, and nix develop --command <command...>
if [ "$1 $2" = "run .#build-firmware" ]; then
  echo "image picked" >seedhammerii-v1.uf2
  exit 0
fi
[ "$1 $2" = "develop --command" ] || exit 9
shift 2
exec "$@"
STUB
cat >"$T/bin/picotool" <<'STUB'
#!/usr/bin/env bash
case "$1" in
  version) echo "picotool v2.3.1" ;;
  info)
    printf 'Program Information\n image type:          ARM Secure\n\nMetadata Block 1\n block type:          image def\n'
    if grep -q '^key ' "$3"; then
      printf ' load map entry 0:    Clear 0x20000000->0x20082000\n signature:           verified\n'
      sed -n 's/^key /  public key:          /p' "$3"
    fi ;;
  load) cp "$3" "$FLASHED" ;;
  reboot) ;;
  *) exit 9 ;;
esac
STUB
printf '%s\n' '#!/bin/sh' 'echo "Bus 001 Device 002: ID 2e8a:000f Raspberry Pi RP2350 Boot"' >"$T/bin/lsusb"
# As the real one: <image> <key>, into $OUT or beside the image.
cat >"$T/engrave/scripts/sign-firmware.sh" <<STUB
#!/usr/bin/env bash
out="\${OUT:-\${1%.uf2}.signed.uf2}"
{ cat "\$1"; echo "key \$(cat "\$2.pub")"; } >"\$out"
STUB
chmod +x "$T/bin/"* "$T/engrave/scripts/sign-firmware.sh"
pub "$T/mine.pem" >"$T/mine.pem.pub"

# flash <image> [NAME=value...]: runs sh2-flash; RC, OUT_TEXT and $T/flashed.
flash() {
  local img="$1"; shift
  rm -f "$T/flashed"
  RC=0
  OUT_TEXT="$(env PATH="$T/bin:$PATH" FLASHED="$T/flashed" SH2_REPO="$T/fork" SH2_ENGRAVE="$T/engrave" \
    SH2_KEY="$T/mine.pem" SH2_BOOTKEY_FP="$FP" "$@" bash "$REPO/scripts/sh2-flash" -y "$img" 2>&1)" || RC=$?
}
image() { printf 'image %s\n' "$2" >"$1"; }
signed() { image "$1" "$2"; for k in "${@:3}"; do echo "key $(pub "$T/$k.pem")" >>"$1"; done; }

image "$T/new.uf2" new
flash "$T/new.uf2"
if [ "$RC" = 0 ] && grep -q '^image new$' "$T/flashed"; then ok "an unsigned image is signed and flashed"
else bad "an unsigned image is signed and flashed: exit $RC: $OUT_TEXT"; fi

signed "$T/new.signed.uf2" old mine
flash "$T/new.uf2" OUT="$T/elsewhere.uf2"
if [ "$RC" = 0 ] && grep -q '^image new$' "$T/flashed" && [ ! -e "$T/elsewhere.uf2" ]; then
  ok "an OUT in the environment does not change what is flashed"
else bad "an OUT in the environment does not change what is flashed: exit $RC, $(cat "$T/flashed" 2>/dev/null)"; fi

signed "$T/ready.signed.uf2" ready mine
flash "$T/ready.signed.uf2"
if [ "$RC" = 0 ] && grep -q '^image ready$' "$T/flashed" && [[ "$OUT_TEXT" == *"signed by the key burned into the OTP"* ]]; then
  ok "a ready image signed by the machine's key is flashed"
else bad "a ready image signed by the machine's key is flashed: exit $RC: $OUT_TEXT"; fi

# refused <name> <image> <want text>
refused() {
  flash "$2"
  if [ "$RC" != 0 ] && [ ! -e "$T/flashed" ] && [[ "$OUT_TEXT" == *"$3"* ]]; then ok "$1"
  else bad "$1: exit $RC, flashed $([ -e "$T/flashed" ] && echo yes || echo no): $OUT_TEXT"; fi
}
signed "$T/foreign.signed.uf2" foreign other
refused "a ready image signed by another key is refused" "$T/foreign.signed.uf2" "is signed by another key than the one burned into the device's OTP"
signed "$T/two.signed.uf2" two mine other
refused "an image with two public keys is refused" "$T/two.signed.uf2" "does not show one public key"
image "$T/bare.signed.uf2" bare
refused "an unsigned image named .signed.uf2 is refused" "$T/bare.signed.uf2" "does not carry a signature picotool will verify"

# A picked version is built in a temporary folder that goes away at exit. The
# file that -p -b names must still be there afterwards.
git -C "$T/fork" -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m v1
git -C "$T/fork" tag v1
rm -f "$T/flashed"
RC=0
OUT_TEXT="$(echo 1 | env PATH="$T/bin:$PATH" TMPDIR="$T" FLASHED="$T/flashed" SH2_REPO="$T/fork" \
  SH2_ENGRAVE="$T/engrave" SH2_KEY="$T/mine.pem" SH2_BOOTKEY_FP="$FP" \
  bash "$REPO/scripts/sh2-flash" -p -b 2>&1)" || RC=$?
NAMED="$(sed -n 's/.*flash it later with:.*sh2-flash \(.*\.signed\.uf2\).*/\1/p' <<<"$OUT_TEXT")"
if [ "$RC" = 0 ] && [ -n "$NAMED" ] && grep -q '^image picked$' "$NAMED" 2>/dev/null && [ ! -e "$T/flashed" ]; then
  ok "-p -b: the file that the printed command names exists after the exit"
else bad "-p -b: the file that the printed command names exists after the exit: exit $RC, named '$NAMED': $OUT_TEXT"; fi

# Neither script needs xxd: a computer without it.
printf '%s\n' '#!/bin/sh' 'echo "xxd was called" >&2; exit 127' >"$T/bin/xxd"
chmod +x "$T/bin/xxd"
flash "$T/ready.signed.uf2"
if [ "$RC" = 0 ] && grep -q '^image ready$' "$T/flashed"; then ok "sh2-flash needs no xxd"
else bad "sh2-flash needs no xxd: exit $RC: $OUT_TEXT"; fi
if grep -nE '^[^#]*\bxxd\b' "$REPO/scripts/sign-firmware.sh" "$REPO/scripts/sh2-flash"; then bad "a script calls xxd"
else ok "sign-firmware.sh and sh2-flash call no xxd"; fi

printf '\nsh2-flash-test: %d passed, %d failed\n' "$PASS" "$FAIL"
[ "$FAIL" -eq 0 ]
