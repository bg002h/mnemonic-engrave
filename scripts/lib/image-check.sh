# shellcheck shell=bash
#
# image-check.sh -- what no v1 fork image may carry (F-707; refugium-wallet
# FOLLOWUPS mr-gui-f9-no-otp-rollback), read from `picotool info -a`. Shared by
# scripts/check-fork-image.sh and scripts/sign-firmware.sh; sourced, never
# executed.
#
# - An OTP rollback version: under secure boot the first boot of a signed image
#   that carries one burns OTP on the device, which cannot be undone.
# - The TBYB ("try before you buy") flag.
# - A partition table.
#
# The lines are printed by picotool 2.3.1 main.cpp: `tbyb:` at :3722,
# `partition table:` at :3736, `rollback version:` at :3793 and `rollback rows:`
# at :3796. `info -a` prints them for every metadata block and every UF2 family
# in the file.

# image_reader_ok -- picotool 2.2.0 is the first that prints `tbyb:`; an older
# one would pass a TBYB image unseen. Prints why when it returns 1.
image_reader_ok() {
  local v
  v="$(picotool version 2>/dev/null)"
  grep -qE '^picotool v(2\.([2-9]|[1-9][0-9])|[3-9])\.' <<<"$v" && return 0
  echo "picotool 2.2.0 or later is needed (nix build .#picotool); found: ${v:-unknown}"
  return 1
}

# image_forbidden <captured `picotool info -a` output>
# Prints one line for each forbidden thing the image carries. Returns 0 when it
# carries none, 1 otherwise. Here-strings, never `printf | grep -q` (F-695).
image_forbidden() {
  local found=0
  if grep -qE '^[[:space:]]*rollback (version|rows):' <<<"$1"; then
    echo "it carries an OTP rollback version: its first boot under secure boot burns OTP. Rebuild it without 'picotool seal --rollback'."
    found=1
  fi
  if grep -qE '^[[:space:]]*tbyb:' <<<"$1"; then
    echo "it carries the TBYB flag. Rebuild it without TBYB."
    found=1
  fi
  if grep -qE '^[[:space:]]*partition table:' <<<"$1"; then
    echo "it carries a partition table. Rebuild it without one."
    found=1
  fi
  return "$found"
}

# Empty or partial reports cannot establish that the image is safe.
image_metadata_ok() {
  grep -qE '^[[:space:]]*image type:[[:space:]]*[^[:space:]]' <<<"$1" &&
    grep -qE '^Metadata Block 1([^0-9]|$)' <<<"$1" &&
    ! grep -qF 'Error reading binary info' <<<"$1"
}
