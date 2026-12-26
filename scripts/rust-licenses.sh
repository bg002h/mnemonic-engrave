#!/usr/bin/env bash
# Prints the licence texts of the Rust code that is linked into `me`: every
# normal dependency for every platform, with the C sources a crate carries, and
# the Rust standard library. The release puts them in THIRD_PARTY_LICENSES.
#
#   scripts/rust-licenses.sh > rust-licenses.txt
#
# Exit 1 with the crate's name when a crate states no licence. A crate that
# states one but ships no licence file is listed with what it states.
set -euo pipefail
cd "$(dirname "$0")/.."

META="$(mktemp)"
trap 'rm -f "$META"' EXIT
cargo metadata --locked --format-version 1 > "$META"

# name, version, licence as stated, folder of the manifest; `me`'s own crates
# are left out, their licence lies in the archive as LICENSE and UNLICENSE.
crates() {
  jq -r '
    (.resolve.nodes | map({key: .id, value: [.deps[]
        | select(any(.dep_kinds[]; .kind == null)) | .pkg]}) | from_entries) as $deps
    | (.packages | map({key: .id, value: .}) | from_entries) as $pkg
    | (.packages[] | select(.name == "mnemonic-engrave") | .id) as $me
    | def grow: . as $have
        | ($have + [$have[] | $deps[.][]] | unique) as $more
        | if ($more | length) == ($have | length) then $have else ($more | grow) end;
      [$me] | grow | map($pkg[.]) | map(select(.source != null)) | sort_by(.name, .version)[]
    | [.name, .version, (.license // .license_file // "-"), .manifest_path] | @tsv
  ' "$META"
}

licence_files() { # <folder of the crate>
  local dir="$1" found
  # The crate's own tree first: it also holds the licence of C sources
  # (secp256k1-sys/depend/secp256k1/COPYING).
  found="$(find "$dir" -type f \( -iname 'licen[cs]e*' -o -iname 'copying*' \
    -o -iname 'unlicense*' -o -iname 'notice*' \) ! -name '*.rs' | sort)"
  # A crate of a git workspace: the licence can stand at the top of the checkout.
  while [ -z "$found" ] && [ ! -e "$dir/.git" ] && [ ! -e "$dir/.cargo-ok" ] && [ "$dir" != / ]; do
    dir="$(dirname "$dir")"
    found="$(find "$dir" -maxdepth 1 -type f \( -iname 'licen[cs]e*' -o -iname 'copying*' \
      -o -iname 'unlicense*' \) | sort)"
  done
  printf '%s' "$found"
}

rule() { echo "================================================================"; }

echo "me statically links the following Rust crates."
echo
n=0
while IFS=$'\t' read -r name version licence manifest; do
  n=$((n + 1))
  if [ "$licence" = - ]; then
    echo "rust-licenses: $name $version states no licence" >&2
    exit 1
  fi
  rule
  echo "$name $version ($licence)"
  rule
  files="$(licence_files "$(dirname "$manifest")")"
  if [ -z "$files" ]; then
    echo "(the crate ships no licence file; it states: $licence)"
    echo "rust-licenses: $name $version ships no licence file, states $licence" >&2
  fi
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    echo "-------- $(basename "$f") --------"
    cat "$f"
    echo
  done <<< "$files"
done < <(crates)
[ "$n" -gt 0 ] || { echo "rust-licenses: no crate found" >&2; exit 1; }

rule
echo "The Rust standard library"
rule
doc="$(rustc --print sysroot)/share/doc/rust"
for f in COPYRIGHT LICENSE-MIT LICENSE-APACHE; do
  echo "-------- $f --------"
  cat "$doc/$f"
  echo
done
echo "rust-licenses: $n crates" >&2
