#!/usr/bin/env bash
#
# check-fork-image.sh -- release check: refuse a fork firmware image that
# carries an OTP rollback version, a TBYB flag or a partition table
# (scripts/lib/image-check.sh). Run it on every image before it is released.
#
# Usage: scripts/check-fork-image.sh <image.uf2>
#   picotool must be on PATH: the pinned one (`nix build .#picotool`).
# Exit: 0 passes, 1 refused, 2 the check could not run (treat as refused).
#
# What it does not cover: signature, load map and anything else about the image
# (scripts/sign-firmware.sh checks those); no device is touched.
#
set -uo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source-path=SCRIPTDIR
# shellcheck source=lib/image-check.sh
. "$REPO_ROOT/scripts/lib/image-check.sh"

die() { printf 'check-fork-image: could not check: %s\n' "$*" >&2; exit 2; }

IMG="${1:-}"
[ -n "$IMG" ] && [ "$#" -eq 1 ] || die "usage: $0 <image.uf2>"
[ -f "$IMG" ] || die "no such image: $IMG"
command -v picotool >/dev/null || die "picotool not found on PATH (nix build .#picotool)"

WHY="$(image_reader_ok)" || die "$WHY"

INFO="$(picotool info -a "$IMG" 2>&1)" || die "picotool info failed on $IMG: $INFO"
# Output with no image in it has none of the forbidden lines either: that is
# not a pass.
if ! FOUND="$(image_forbidden "$INFO")"; then
  while IFS= read -r line; do printf 'check-fork-image: REFUSED %s: %s\n' "$IMG" "$line" >&2; done <<<"$FOUND"
  exit 1
fi
grep -qE '^[[:space:]]*image type:' <<<"$INFO" && grep -qE '^Metadata Block 1' <<<"$INFO" \
  || die "picotool shows no image with metadata in $IMG"
grep -qF 'Error reading binary info' <<<"$INFO" && die "picotool could not read all of $IMG"
printf 'check-fork-image: OK %s: no OTP rollback version, TBYB flag or partition table\n' "$IMG"
