# shellcheck shell=bash
#
# key-hash.sh -- the boot-key fingerprint of a public key, shared by
# scripts/sh2-flash and scripts/sign-firmware.sh. Sourced, never executed.
#
# The fingerprint is sha256 of the 64 bytes X||Y of the uncompressed point: what
# the RP2350 keeps in OTP, and what design/RUNBOOK_custom_boot_key.md records.
# Needs od, sed, awk and sha256sum, and no xxd.

# pubkey_hash <128 hex characters, X||Y>
# Prints the fingerprint. Returns 1, and prints nothing, for any other text.
pubkey_hash() {
  local esc
  [[ "$1" =~ ^[0-9a-fA-F]{128}$ ]] || return 1
  esc="$(sed 's/../\\x&/g' <<<"$1")"
  printf '%b' "$esc" | sha256sum | cut -d' ' -f1
}

# image_key_hash <captured `picotool info -a` output>
# Prints the fingerprint of the public key the image carries. Returns 1 when it
# shows none, or two that differ.
image_key_hash() {
  pubkey_hash "$(awk 'tolower($0) ~ /^[[:space:]]*public key:/ { print tolower($NF) }' <<<"$1" | sort -u)"
}
