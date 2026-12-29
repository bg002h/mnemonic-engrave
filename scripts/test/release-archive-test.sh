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

if grep -q '^ *mnemonic-engrave v9\.9\.9 SHA256SUMS$' "$T/x/VERIFY.txt"; then
  ok "VERIFY.txt names the trusted comment of its version"
else
  bad "VERIFY.txt names the trusted comment of its version"
fi

# The check can say no: one byte more in the archive.
echo x >> "$T/one/$A"
if (cd "$T/one" && sha256sum -c SHA256SUMS --ignore-missing) > /dev/null 2>&1; then
  bad "a changed archive passes"
else
  ok "a changed archive is refused"
fi
# Which run counts as a release: a version tag alone, in both jobs that ask.
if [ "$(grep -c 'IS_RELEASE:' "$ROOT/.github/workflows/release.yml")" = 2 ] \
  && [ "$(grep -cF "IS_RELEASE: \${{ startsWith(github.ref, 'refs/tags/v') }}" "$ROOT/.github/workflows/release.yml")" = 2 ]; then
  ok "only a version tag counts as a release"
else
  bad "only a version tag counts as a release"
fi

# What the signing steps sign, with the key made above: a tag's checksums, and in
# a rehearsal a note that names no program.
for s in "Sign with minisign" "Verify the signature against the pinned public key"; do
  python3 -I "$T/step.py" "$ROOT/.github/workflows/release.yml" "$s" | sed "s|$PIN|$KEY|"
done > "$T/sign.sh" || true
sign() { # folder is-release tag
  mkdir -p "$1"
  cp "$W/release/SHA256SUMS" "$1/"
  : > "$1.out"
  # Each step is a shell of its own in the job; here the outputs of the first are
  # the FILE and COMMENT of the others.
  (cd "$1" && export IS_RELEASE="$2" TAG="$3" RUN=https://example.invalid/run/1 GITHUB_SHA=0123abc \
    GITHUB_OUTPUT="$1.out" KEYFILE="$T/k.sec" MINISIGN_PASSWORD="" &&
    python3 -I "$T/step.py" "$ROOT/.github/workflows/release.yml" "Choose what to sign" | bash -e &&
    FILE="$(sed -n 's/^file=//p' "$1.out")" && COMMENT="$(sed -n 's/^comment=//p' "$1.out")" && export FILE COMMENT &&
    bash -e "$T/sign.sh") > "$1.log" 2>&1
}
if sign "$T/tag" true v9.9.9 && [ -s "$T/tag/SHA256SUMS.minisig" ] && [ ! -e "$T/tag/REHEARSAL.txt" ] \
  && grep -qx 'trusted comment: mnemonic-engrave v9.9.9 SHA256SUMS' "$T/tag/SHA256SUMS.minisig"; then
  ok "a tag's checksums are signed, with its version in the trusted comment"
else
  bad "a tag's checksums are signed, with its version in the trusted comment: $(tail -2 "$T/tag.log")"
fi
if sign "$T/dry" false some/branch && [ -s "$T/dry/REHEARSAL.txt.minisig" ] && [ ! -e "$T/dry/SHA256SUMS.minisig" ] \
  && grep -qx 'trusted comment: mnemonic-engrave REHEARSAL, not a release' "$T/dry/REHEARSAL.txt.minisig" \
  && ! grep -qE '[0-9a-f]{64}|\.(tar\.gz|zip)' "$T/dry/REHEARSAL.txt"; then
  ok "a rehearsal signs a note that names no program, and not the checksums"
else
  bad "a rehearsal signs a note that names no program, and not the checksums: $(tail -2 "$T/dry.log")"
fi

# The job that holds the signing key runs no Rust toolchain and no script that
# fetches crates: the licence texts are made in a job without secrets.
cat > "$T/jobs.py" <<'EOF'
import sys, yaml
jobs = yaml.safe_load(open(sys.argv[1]))["jobs"]
signs, made = jobs["assemble"], jobs.get("rust-licenses", {})
text = yaml.safe_dump(signs)
for word in ("rust-toolchain", "rustup", "cargo ", "rust-licenses.sh"):
    print("ok   " if word not in text else "FAIL ", f"the signing job has no '{word.strip()}'")
print("ok   " if made and "secrets." not in yaml.safe_dump(made) else "FAIL ", "the licence job names no secret")
print("ok   " if made.get("permissions") == {"contents": "read"} else "FAIL ", "the licence job may only read")
print("ok   " if made and not [s["uses"] for s in made["steps"] if not s.get("uses", "actions/").startswith("actions/")]
      else "FAIL ", "the licence job uses GitHub's own actions alone")
print("ok   " if "rust-licenses" in signs["needs"] else "FAIL ", "the signing job waits for the licence job")
print("ok   " if not [s["uses"] for s in signs["steps"] if not s.get("uses", "actions/").startswith("actions/")]
      else "FAIL ", "the signing job uses GitHub's own actions alone")
EOF
python3 -I "$T/jobs.py" "$ROOT/.github/workflows/release.yml" | tee "$T/jobs.out"
if grep -q '^FAIL' "$T/jobs.out"; then fail=1; fi

# No licence texts, no release: missing, empty, cut short, whole.
if python3 -I "$T/step.py" "$ROOT/.github/workflows/release.yml" \
  "Check the Rust licence texts" > "$T/check.sh" 2> /dev/null; then
  L="$T/licences"
  mkdir -p "$L/artifacts/rust-licenses"
  F="$L/artifacts/rust-licenses/rust-licenses.txt"
  gate() { (cd "$L" && GITHUB_WORKSPACE="$L" bash -e "$T/check.sh") > /dev/null 2>&1; }
  if gate; then bad "a missing licence text stops the release"; else ok "a missing licence text stops the release"; fi
  : > "$F"
  if gate; then bad "an empty licence text stops the release"; else ok "an empty licence text stops the release"; fi
  echo "secp256k1-sys 0.10.1 (CC0-1.0)" > "$F"
  if gate; then bad "a licence text cut short stops the release"; else ok "a licence text cut short stops the release"; fi
  printf 'secp256k1-sys 0.10.1 (CC0-1.0)\nThe Rust standard library\n-------- LICENSE-APACHE --------\n' > "$F"
  if gate; then ok "a whole licence text passes"; else bad "a whole licence text passes"; fi
else
  bad "the signing job checks the licence texts"
fi

# The step that publishes, with a stand-in for gh that writes down its calls: a new
# release gets every file at once, a release that is there already (a job run again)
# gets the files anew, and a call that fails stops the job.
P="$T/publish"
mkdir -p "$P/bin" "$P/w/release"
for f in mnemonic-engrave-v9.9.9-linux-amd64.tar.gz mnemonic-engrave-v9.9.9-windows-amd64.zip \
  SHA256SUMS SHA256SUMS.minisig other; do echo x > "$P/w/release/$f"; done
cat > "$P/bin/gh" <<'EOF'
#!/usr/bin/env bash
if [ "$2" = "$GH_FAILS" ]; then exit 1; fi
if [ "$2" = view ]; then exit "$GH_NONE"; fi
echo "$*" >> "$GH_LOG"
EOF
chmod +x "$P/bin/gh"
FILES="release/mnemonic-engrave-v9.9.9-linux-amd64.tar.gz release/mnemonic-engrave-v9.9.9-windows-amd64.zip release/SHA256SUMS release/SHA256SUMS.minisig"
publish() { # none? failing-verb
  : > "$P/log"
  (cd "$P/w" && PATH="$P/bin:$PATH" GH_LOG="$P/log" GH_NONE="$1" GH_FAILS="$2" GITHUB_REF_NAME=v9.9.9 bash -e "$P/step.sh") > /dev/null 2>&1
}
python3 -I "$T/step.py" "$ROOT/.github/workflows/release.yml" "Publish GitHub release" > "$P/step.sh" 2> /dev/null || true
if publish 1 "" && [ "$(cat "$P/log")" = "release create v9.9.9 --verify-tag --title v9.9.9 --notes  $FILES" ]; then
  ok "a new release gets the archives, the sums and the signature"
else
  bad "a new release gets the archives, the sums and the signature: $(cat "$P/log")"
fi
if publish 0 "" && [ "$(cat "$P/log")" = "release upload v9.9.9 --clobber $FILES
release edit v9.9.9 --draft=false" ]; then
  ok "a release that is there already gets the files anew"
else
  bad "a release that is there already gets the files anew: $(cat "$P/log")"
fi
if [ -s "$P/step.sh" ] && ! publish 1 create && ! publish 0 upload; then ok "a failed upload stops the job"; else bad "a failed upload stops the job"; fi
rm "$P/w/release/SHA256SUMS.minisig"
if [ -s "$P/step.sh" ] && ! publish 1 "" && [ ! -s "$P/log" ]; then ok "nothing is published without a signature"; else bad "nothing is published without a signature"; fi

exit "$fail"
