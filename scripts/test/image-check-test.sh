#!/usr/bin/env bash
#
# image-check-test.sh -- scripts/check-fork-image.sh and sign-firmware.sh
# refuse an image with an OTP rollback version, a TBYB flag or a partition
# table (F-707; refugium-wallet FOLLOWUPS mr-gui-f9-no-otp-rollback).
#
#   scripts/test/image-check-test.sh <picotool>
#
# Every image is made here from the seal fixture with the given picotool, and
# read back with its `info -a`. No device is touched.
#
set -uo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"

PT="${1:-}"
[ -n "$PT" ] && [ -x "$PT" ] || { echo "image-check-test: usage: $0 <picotool>"; exit 2; }
PT="$(realpath "$PT")"
FIXTURE="$HERE/fixtures/seal/blinky.uf2"
CHECK="$REPO/scripts/check-fork-image.sh"

PASS=0; FAIL=0
ok()  { printf '  ok   %s\n' "$*"; PASS=$((PASS + 1)); }
bad() { printf ' FAIL  %s\n' "$*"; FAIL=$((FAIL + 1)); }

DIR="$(mktemp -d "${TMPDIR:-/tmp}/image-check.XXXXXX")"
trap 'rm -rf "$DIR"' EXIT
export PATH="${PT%/*}:$PATH"

openssl ecparam -name secp256k1 -genkey -noout -out "$DIR/key.pem" 2>/dev/null \
  || { echo "image-check-test: openssl could not generate a secp256k1 key"; exit 2; }
make_or_die() { "$@" >"$DIR/make.log" 2>&1 || { cat "$DIR/make.log"; echo "image-check-test: could not make an image: $*"; exit 2; }; }

# The images.
make_or_die "$PT" seal --quiet --sign --clear "$FIXTURE" "$DIR/sealed.uf2" "$DIR/key.pem"
make_or_die "$PT" seal --quiet --sign --clear "$FIXTURE" "$DIR/rollback.uf2" "$DIR/key.pem" "$DIR/otp.json" --rollback 1 0x4e
# picotool has no option that sets TBYB on a plain seal: set bit 15 of the
# IMAGE_TYPE item (42 01 21 10 = RP2350 ARM Secure executable) in the fixture.
make_or_die python3 -I -c '
import sys
data = open(sys.argv[1], "rb").read()
old, new = bytes.fromhex("42012110"), bytes.fromhex("42012190")
if data.count(old) != 1:
    sys.exit("want exactly one IMAGE_TYPE item, found %d" % data.count(old))
open(sys.argv[2], "wb").write(data.replace(old, new))
' "$FIXTURE" "$DIR/tbyb.uf2"
cat >"$DIR/pt.json" <<'JSON'
{"version": [1, 0],
 "unpartitioned": {"families": ["absolute"],
   "permissions": {"secure": "rw", "nonsecure": "rw", "bootloader": "rw"}},
 "partitions": [{"name": "A", "id": 0, "start": "8K", "size": "1024K",
   "families": ["rp2350-arm-s"],
   "permissions": {"secure": "rw", "nonsecure": "rw", "bootloader": "rw"}}]}
JSON
make_or_die "$PT" partition create --quiet "$DIR/pt.json" "$DIR/table.uf2"
# A table carried beside the image, under its own UF2 family ID.
cat "$DIR/sealed.uf2" "$DIR/table.uf2" >"$DIR/image-and-table.uf2"
printf 'not a firmware image\n' >"$DIR/junk.uf2"
# A UF2 picotool reads but finds no metadata block in: every block start marker
# (d3 de ff ff) blanked.
make_or_die python3 -I -c '
import sys
data = open(sys.argv[1], "rb").read()
open(sys.argv[2], "wb").write(data.replace(bytes.fromhex("d3deffff"), bytes(4)))
' "$FIXTURE" "$DIR/bare.uf2"

# row <name> <image> <want exit> <want text>
row() {
  local name="$1" img="$2" want="$3" text="$4" out rc=0
  out="$("$CHECK" "$img" 2>&1)" || rc=$?
  if [ "$rc" -eq "$want" ] && [[ "$out" == *"$text"* ]]; then ok "$name"
  else bad "$name: exit $rc, want $want and '$text'; got: $out"; fi
}

row "sealed image passes"             "$DIR/sealed.uf2"          0 "no OTP rollback version, TBYB flag or partition table"
row "unsealed image passes"           "$FIXTURE"                 0 "no OTP rollback version, TBYB flag or partition table"
row "rollback version refused"        "$DIR/rollback.uf2"        1 "carries an OTP rollback version"
row "tbyb flag refused"               "$DIR/tbyb.uf2"            1 "carries the TBYB flag"
row "partition table refused"         "$DIR/table.uf2"           1 "carries a partition table"
row "table beside the image refused"  "$DIR/image-and-table.uf2" 1 "carries a partition table"
row "unreadable file is not a pass"   "$DIR/junk.uf2"            2 "could not check"
row "no metadata is not a pass"       "$DIR/bare.uf2"            2 "could not check"

# picotool 2.1 prints no `tbyb:` line. A stand-in that answers as 2.1.1 does:
# the check must not trust it.
mkdir "$DIR/old"
cat >"$DIR/old/picotool" <<OLD
#!/bin/sh
[ "\$1" = version ] && { echo "picotool v2.1.1 (stand-in)"; exit 0; }
"$PT" "\$@" | grep -v '^ *tbyb:'
OLD
chmod +x "$DIR/old/picotool"
rc=0
out="$(PATH="$DIR/old:$PATH" "$CHECK" "$DIR/tbyb.uf2" 2>&1)" || rc=$?
if [ "$rc" -eq 2 ] && [[ "$out" == *"2.2.0 or later"* ]]; then ok "an older picotool is not a pass"
else bad "older picotool: exit $rc; got: $out"; fi

# sign-firmware.sh refuses before it signs, and leaves no *.signed.uf2 behind.
# `go` is never reached; a stand-in satisfies the tool check where there is none.
mkdir "$DIR/fork" "$DIR/bin"
printf '#!/bin/sh\nexit 1\n' >"$DIR/bin/go"
chmod +x "$DIR/bin/go"
cp "$DIR/rollback.uf2" "$DIR/release.uf2"
rc=0
out="$(PATH="$PATH:$DIR/bin" SEEDHAMMER_DIR="$DIR/fork" "$REPO/scripts/sign-firmware.sh" "$DIR/release.uf2" "$DIR/key.pem" 2>&1)" || rc=$?
if [ "$rc" -ne 0 ] && [[ "$out" == *"carries an OTP rollback version"* ]]; then ok "sign-firmware.sh refuses a rollback image"
else bad "sign-firmware.sh: exit $rc; got: $out"; fi
if [ ! -e "$DIR/release.signed.uf2" ]; then ok "sign-firmware.sh leaves no signed file after the refusal"
else bad "sign-firmware.sh left $DIR/release.signed.uf2"; fi

echo
echo "image-check-test: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
