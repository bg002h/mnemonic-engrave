#!/usr/bin/env bash
#
# sign-firmware.sh -- sign an RP2350 UF2 with your own secp256k1 boot key and
# PROVE the signature is correct, entirely offline, before it ever touches a
# device.
#
# This is runbook step 5 (design/RUNBOOK_custom_boot_key.md) as an executable,
# self-checking procedure. Nothing here writes OTP; it is freely retryable.
#
# Usage:
#   ./sign-firmware.sh <image.uf2> <key.pem>
#
# Env:
#   SEEDHAMMER_DIR   path to the seedhammer fork (provides cmd/picosign).
#                    Default: ../seedhammer relative to this repo.
#
# Run it inside the fork's devshell so picotool/go are present:
#   cd $SEEDHAMMER_DIR && nix develop --command \
#     /path/to/mnemonic-engrave/scripts/sign-firmware.sh img.uf2 key.pem
#
# WHY THE ORDERING MATTERS
#   The RP2350 signed hash covers the image block INCLUDING the public key but
#   EXCLUDING the signature. So the real pubkey must be embedded BEFORE the
#   digest is computed. Step 5 below asserts this rather than assuming it: it
#   re-hashes after embedding the signature and requires the digest to be
#   unchanged. If that assertion ever fails, the signature is inside the hashed
#   region and this whole approach is wrong -- stop and re-derive.
#
set -euo pipefail

die()  { printf '\n\033[31mFAIL:\033[0m %s\n' "$*" >&2; exit 1; }
ok()   { printf '\033[32m  PASS:\033[0m %s\n' "$*"; }
info() { printf '\033[36m  ..\033[0m %s\n' "$*"; }
hdr()  { printf '\n\033[1m== %s ==\033[0m\n' "$*"; }

IMG="${1:-}"; KEY="${2:-}"
[ -n "$IMG" ] && [ -n "$KEY" ] || die "usage: $0 <image.uf2> <key.pem>"
[ -f "$IMG" ] || die "no such image: $IMG"
[ -f "$KEY" ] || die "no such key: $KEY"
# Absolute paths are mandatory: picosign runs after `cd $SEEDHAMMER_DIR`, so a
# relative image path would resolve against the fork and fail -- and step 1
# would misread that failure as "no SIGNATURE section" and re-seal the input.
IMG_IN="$(realpath "$IMG")"
KEY="$(realpath "$KEY")"

# Never mutate the input. Earlier versions signed in place, which meant one
# tab-complete onto the official seedhammerii-vX.Y.Z.uf2 -- which sits untracked
# in the same directory as the fork build -- silently destroyed the only local
# copy of the recovery image, and ended with a green "signature proven valid".
OUT="${OUT:-${IMG_IN%.uf2}.signed.uf2}"
[[ ! "$OUT" -ef "$IMG_IN" && ! "$OUT" -ef "$KEY" ]] || die "output aliases input or key"
[[ ! -L "$OUT" && ( ! -e "$OUT" || -f "$OUT" ) ]] || die "expected a regular output file"

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source-path=SCRIPTDIR
# shellcheck source=lib/seal-check.sh
. "$REPO_ROOT/scripts/lib/seal-check.sh"
# shellcheck source=lib/image-check.sh
. "$REPO_ROOT/scripts/lib/image-check.sh"
# shellcheck source=lib/key-hash.sh
. "$REPO_ROOT/scripts/lib/key-hash.sh"
SEEDHAMMER_DIR="${SEEDHAMMER_DIR:-$(cd "$REPO_ROOT/../seedhammer" 2>/dev/null && pwd || true)}"
[ -n "$SEEDHAMMER_DIR" ] && [ -d "$SEEDHAMMER_DIR" ] \
  || die "set SEEDHAMMER_DIR to the seedhammer fork (needs cmd/picosign)"

command -v picotool >/dev/null || die "picotool not found -- run inside 'nix develop'"
command -v openssl  >/dev/null || die "openssl not found"
command -v go       >/dev/null || die "go not found -- run inside 'nix develop'"

# picosign runs out of the fork's module.
picosign() { ( cd "$SEEDHAMMER_DIR" && go run seedhammer.com/cmd/picosign "$@" ); }
# hex without depending on host xxd; od comes from nix coreutils.
tohex() { od -An -v -tx1 "$@" | tr -d ' \n'; }

# Stage beside OUT so the verified file is published by one rename.
WORK="$(mktemp -d -- "$(dirname -- "$OUT")/.sign.XXXXXXXX")"
WORK="$(realpath "$WORK")"
trap 'rm -rf "$WORK"' EXIT

IMG="$WORK/candidate.uf2"
cp -- "$IMG_IN" "$IMG"
hdr "0 -- inputs"
info "image: $IMG_IN"
info "key:   $KEY"
info "fork:  $SEEDHAMMER_DIR"
openssl ec -in "$KEY" -noout -text 2>/dev/null | grep -qi 'secp256k1\|ASN1 OID: secp256k1' \
  || die "key is not secp256k1 -- RP2350 secure boot requires secp256k1"
ok "key is secp256k1"

hdr "0b -- refuse to re-sign an official SeedHammer release"
# The official release is the ONLY recovery path if a fork build fails to boot.
# Signing over it would be silent and green.
SH_SIGNKEY_HASH="c8314536d6af61ac2e62e5991e3e4711629c54696ba8c4af08965a1d319a473b"
# `|| true`: an unsigned image has no "public key:" line, so grep exits 1 and
# pipefail would abort the script at a guard that should simply not apply.
EXIST_PUB="$(picotool info -a "$IMG" 2>/dev/null | grep -iE '^ *public key:' | awk '{print $NF}' | tr 'A-F' 'a-f' || true)"
if [ -n "$EXIST_PUB" ] && [ "${#EXIST_PUB}" -eq 128 ]; then
  EXIST_HASH="$(pubkey_hash "$EXIST_PUB")" || die "could not hash the public key that $IMG_IN carries"
  [ "$EXIST_HASH" != "$SH_SIGNKEY_HASH" ] || die "REFUSING: $IMG_IN is an OFFICIAL SeedHammer release
(its embedded key hashes to $SH_SIGNKEY_HASH == signKeyHash).
Signing over it would destroy your only local recovery image. Keep it untouched
and sign your own build instead."
  ok "not an official SeedHammer release"
fi

hdr "0c -- refuse an image with a rollback version, TBYB flag or partition table"
# Before anything is signed: a signed rollback image burns OTP the first time it
# boots. Inspect the exact staged copy that will be signed.
WHY="$(image_reader_ok)" || { die "$WHY"; }
IN_INFO="$(picotool info -a "$IMG" 2>&1)" \
  || { die "picotool info failed on $IMG_IN: $IN_INFO"; }
FOUND="$(image_forbidden "$IN_INFO")" \
  || { die "REFUSING to sign $IMG_IN:
$FOUND"; }
image_metadata_ok "$IN_INFO" || die "picotool did not report complete image metadata"
ok "no OTP rollback version, TBYB flag or partition table"

hdr "1 -- ensure the image has a SIGNATURE section"
# Distinguish "no SIGNATURE section" from every other failure. Treating any
# error as "needs sealing" would silently re-seal a good image with a throwaway
# key, producing a double-sealed 3-metadata-block file.
if HASH_ERR="$(picosign hash "$IMG" 2>&1 >/dev/null)"; then
  ok "SIGNATURE section already present"
elif grep -qiE 'missing SIGNATURE section|missing HASH_DEF item' <<<"$HASH_ERR"; then
  info "no SIGNATURE section; sealing with a throwaway key to create the structure"
  openssl ecparam -name secp256k1 -genkey -noout -out "$WORK/seal.pem"
  picotool seal --sign --clear --quiet "$IMG" "$WORK/sealed.uf2" "$WORK/seal.pem" \
    || die "picotool seal failed"
  cp "$WORK/sealed.uf2" "$IMG"
  picosign sign -clear "$IMG"
  ok "SIGNATURE section created and zeroed"
else
  die "picosign could not read $IMG (this is NOT a missing-signature-section error,
so the image has deliberately been left untouched):
$HASH_ERR"
fi

hdr "2 -- embed the real public key (with a placeholder signature)"
PUB="$(openssl ec -in "$KEY" -pubout -conv_form compressed -outform DER 2>/dev/null \
       | tail -c 33 | od -An -v -tx1 | tr -d ' \n')"
[ ${#PUB} -eq 66 ] || die "expected a 33-byte compressed pubkey (66 hex chars), got ${#PUB}"
info "pubkey: $PUB"
ZEROSIG="$(printf '0%.0s' $(seq 1 128))"
picosign sign -pubkey "$PUB" -sig "$ZEROSIG" "$IMG"
ok "public key embedded"

hdr "3 -- compute the digest over the image"
picosign hash "$IMG" > "$WORK/digest1.bin"
[ "$(stat -c%s "$WORK/digest1.bin")" -eq 32 ] || die "digest is not 32 bytes -- unexpected"
D1="$(tohex "$WORK/digest1.bin")"
info "digest: $D1"
ok "32-byte SHA-256 digest extracted"

hdr "4 -- sign the digest"
openssl pkeyutl -sign -inkey "$KEY" -in "$WORK/digest1.bin" -out "$WORK/sig.der"
picosign sign -pubkey "$PUB" -sig "$(tohex "$WORK/sig.der")" -sigfmt der "$IMG"
ok "signature embedded"

hdr "5 -- ASSERT the signature is outside the hashed region"
picosign hash "$IMG" > "$WORK/digest2.bin"
D2="$(tohex "$WORK/digest2.bin")"
[ "$D1" = "$D2" ] || die "digest CHANGED after embedding the signature ($D1 -> $D2).
The signature is inside the hashed region, so no signature can ever be valid.
Do not flash this. Re-derive the signing procedure before going further."
ok "digest unchanged -- ordering assumption holds"

hdr "6 -- VERIFY the signature cryptographically (offline)"
openssl ec -in "$KEY" -pubout -out "$WORK/pub.pem" 2>/dev/null
openssl pkeyutl -verify -pubin -inkey "$WORK/pub.pem" \
  -in "$WORK/digest2.bin" -sigfile "$WORK/sig.der" >/dev/null \
  || die "signature does NOT verify against the image digest -- do not flash"
ok "signature verifies against the image digest"

# The check above validates the sig.der FILE. Confirm the bytes actually landed
# in the image: a DER->raw conversion bug (r/s order, padding) would otherwise
# pass every offline check and only fail on the device.
EMB="$(picosign extract "$IMG" | tr -d '\n' | tr 'A-F' 'a-f')"
# asn1parse strips leading zero bytes, so an r or s with a zero high byte prints
# fewer than 64 hex digits (~1 signature in 128). Left-pad each half to 32 bytes
# rather than silently skipping the comparison.
RS="$(openssl asn1parse -inform DER -in "$WORK/sig.der" 2>/dev/null \
      | grep -oiE ':[0-9A-F]+$' | tr -d ':' | tr 'A-F' 'a-f' \
      | while read -r half; do printf '%064s' "$half" | tr ' ' '0'; done)"
[ -n "$EMB" ] || die "could not extract the embedded signature"
if [ -n "$RS" ] && [ ${#RS} -eq 128 ]; then
  [ "$EMB" = "$RS" ] || die "embedded signature does not match the DER r||s bytes:
  embedded: $EMB
  from DER: $RS
A DER->raw conversion bug would pass the openssl check above but fail on device."
  ok "embedded signature bytes match the DER r||s conversion"
else
  info "could not normalise DER for byte comparison; relying on picotool's verdict below"
fi

hdr "7 -- structural check (asserted, not merely printed)"
INFO="$(picotool info -a "$IMG" 2>&1)"
image_metadata_ok "$INFO" || die "signed image metadata is incomplete"
FOUND="$(image_forbidden "$INFO")" || die "$FOUND"
printf '%s\n' "$INFO" | grep -iE 'image type|signature|metadata block'
BLOCKS="$(printf '%s' "$INFO" | grep -ci 'metadata block' || true)"
[ "$BLOCKS" -eq 2 ] \
  || die "expected exactly 2 metadata blocks, found $BLOCKS.
Three means the image was sealed twice -- rebuild from source and re-sign."
ok "exactly 2 metadata blocks"
# F-695: here-strings, never `printf | grep -q`, for captured output (pipefail + SIGPIPE).
grep -qi 'signature: *verified' <<<"$INFO" \
  || die "picotool does not report 'signature: verified' for this image -- do not flash"
ok "picotool independently reports: signature verified"
# F-701 (SP-M1): a verified signature is not enough. The point of `--clear` is
# signed load-map entry 0, which makes the bootrom zero all of main SRAM before
# this image runs. An image sealed elsewhere without --clear -- or resealed from
# an input that already had a load map, where picotool silently ignores --clear
# -- verifies just as well and wipes nothing. Step 1 skips sealing for any image
# that already has a SIGNATURE section, so this is the only place that catches
# it. The check is shared with scripts/test/seal-clear-test.sh, which proves it
# refuses such an image.
seal_has_clear_entry "$INFO" \
  || die "picotool does not report 'load map entry 0: Clear 0x20000000->0x20082000' for this
image: it is signed, but its load map does not make the bootrom wipe main SRAM
before it runs. Rebuild and seal it with 'picotool seal --clear' -- do not flash"
ok "load map entry 0 is Clear 0x20000000->0x20082000 (bootrom wipes main SRAM)"

mv -T -- "$IMG" "$OUT"
IMG="$OUT"
hdr "RESULT"
ok "$IMG is signed by $KEY and the signature is proven valid offline."
info "input left untouched: $IMG_IN"
info "Flash with:  picotool load --verify $IMG && picotool reboot"
info "It will only BOOT on a device whose OTP holds a valid slot for this key."
