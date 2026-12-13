#!/usr/bin/env bash
# fix-me-seal-record-cap-gate.sh — the build gate for design/FIX_me_seal_record_cap.md
# (MAX_RECORDS 24 -> 1024; Brian 2026-12-13).
#
#   bash scripts/fix-me-seal-record-cap-gate.sh --cli    # A only: CLI rows C1-C3 (fast; the RED demonstration)
#   bash scripts/fix-me-seal-record-cap-gate.sh --fork   # F and the fork half of E, in third_party/seedhammer
#   bash scripts/fix-me-seal-record-cap-gate.sh          # A, B, F, E, D
#
# What it runs:
#   A. CLI rows: builds `me` (--locked) and runs `me seal --in` on the three fixtures in
#      crates/me-cli/testdata (arch-rcw-tr-26, arch-tr-30key, arch-tr-31key). C1 and C2 need
#      exit 0 and a non-empty UF2; C3 needs exit 2 and T-BYTES as one whole stderr line.
#   B. the full nextest suite ONCE to a log (Go on PATH, ME_REQUIRE_GO=1, as CI); each named
#      FIX test must PASS exactly once, and no FAIL line may appear.
#   F. the fork rows: `go test ./seal/ ./sysw/` whole, then the named fork tests with -v; each
#      named test must print `--- PASS` exactly once. Runs in $FORK (default
#      third_party/seedhammer, i.e. the pinned fork commit after the pin bump).
#   E. stale cap text: the FIX doc's section 6.4 patterns (`1..24`, `max 24`, "2-of-3 ... is 15",
#      "really is scanned", the old TooLarge wording, ...) must match nothing in crates/*.rs
#      (me) or in the fork's *.go files. Runs inside F for the fork and after F for me. After
#      the me check, the spec check of FIX section 8 step 2 must print nothing for the spec.
#   D. doc-tests, cargo fmt --check, ci/code-docs-check.sh and both clippy runs of the CI
#      `test` job on the CI-pinned toolchain (1.85.0).
# NOT covered: the fork's whole gui suite and its other CI jobs (the fork PR's own CI runs
# them); the rcw journey (FIX section 7: section 13 is checked by the command printed there,
# the transcript and PDF are not rebuilt); the spec and comment text (reviewed, not
# machine-checked, apart from the E stale patterns); me CI jobs this change does not
# touch (me-preview Go tests, OTP e2e, shellcheck, cross builds). C1-C3 print a freshly
# generated passphrase for a throwaway container of public test xpubs to $LOG/*.err.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
export PATH="$HOME/.cargo/bin:$PATH"
GO=/scratch/code/shibboleth/.toolchain/go/bin
[ -d "$GO" ] && export PATH="$GO:$PATH"
LOG="${GATE_LOG_DIR:-target}/fix-seal-record-cap-gate"
FORK="${FORK:-third_party/seedhammer}"
mkdir -p "$LOG"
fail=0
bad() { echo "FAIL $*"; fail=1; }
case "${1:-}" in
    ""|--cli|--fork) ;;
    *) echo "usage: $0 [--cli|--fork]" >&2; exit 2 ;;
esac

fork_rows() {
    echo "== F. fork rows ($FORK)"
    [ -f "$FORK/go.mod" ] || { bad "F: no go.mod in $FORK (git submodule update --init third_party/seedhammer)"; return; }
    (cd "$FORK" && go test ./seal/ ./sysw/) >"$LOG/fork-pkgs.log" 2>&1 || bad "F: go test ./seal/ ./sysw/ (see $LOG/fork-pkgs.log)"
    (cd "$FORK" && go test ./seal/ -v -run '^(TestCountCapIsAboveAnyByteLegalPayload|TestTotalRecordCapSpansBothSections|TestRecordCountErrorNamesCountAndCap|TestRejectsMoreThanMaxRecords|TestTotalCapAtExactlyMaxRecordsIsNotRefusedByCount)$') \
        >"$LOG/fork-seal.log" 2>&1
    (cd "$FORK" && go test ./gui/ -v -run '^(TestUnlockTooManyRecordsIsNotReportedAsAWrongPassphrase|TestUnlockFlowWipesOnTheCtxDoneAndErrorExits|TestPlateLabelFitsThePanel|TestUnlockHashAndRetryBodiesWorstCase)$') \
        >"$LOG/fork-gui.log" 2>&1
    for t in TestCountCapIsAboveAnyByteLegalPayload TestTotalRecordCapSpansBothSections \
        TestRecordCountErrorNamesCountAndCap TestRejectsMoreThanMaxRecords \
        TestTotalCapAtExactlyMaxRecordsIsNotRefusedByCount \
        TestUnlockTooManyRecordsIsNotReportedAsAWrongPassphrase TestUnlockFlowWipesOnTheCtxDoneAndErrorExits \
        TestPlateLabelFitsThePanel TestUnlockHashAndRetryBodiesWorstCase; do
        c=$(cat "$LOG/fork-seal.log" "$LOG/fork-gui.log" | grep -cE "^--- PASS: $t ")
        [ "$c" = 1 ] && echo "ok   $t" || { bad "F: $t passed $c times, want 1"; grep -hE -B2 "^--- FAIL: $t " "$LOG/fork-seal.log" "$LOG/fork-gui.log" | sed 's/^/    /'; }
    done
    # E. stale cap text: none of these may remain in the fork's Go files.
    stale "$FORK" '*.go'
}

# stale <dir> <pathspec>: the FIX doc's section 6.4 patterns must find nothing.
STALE='1\.\.=?24\b|max 24\b|2-of-3 (multisig )?(bundle )?is 15|MaxRecords is 24|cap of 24|24 public records|really is scanned|the cap is 8191\b|One below the device.s 8 KiB scan buffer|not 8192, because|the cap is \{MAX_SECTION_LEN\}'
stale() {
    local hits
    hits=$(cd "$1" && grep -rnE --include="$2" "$STALE" . 2>/dev/null)
    [ -z "$hits" ] && echo "ok   E: no stale cap text in $1" || { bad "E: stale cap text in $1"; echo "$hits" | sed 's/^/    /' | head -20; }
}

# spec_stale: FIX section 8 step 2's spec grep; after the section 3 delta it must find nothing.
SPEC_STALE='\b25(-record| records)\b|record_count (<=|>) 24\b|1\.\.=?24\b|max 24\b|more than 24 records|cap is 24\b|toward the 24\b|`MaxRecords` 24\b'
spec_stale() {
    local hits
    hits=$(grep -nE "$SPEC_STALE" design/SPEC_encrypted_payload_delivery.md)
    [ -z "$hits" ] && echo "ok   E: no stale cap text in the spec" || { bad "E: stale cap text in the spec"; echo "$hits" | sed 's/^/    /' | head -20; }
}

if [ "${1:-}" = "--fork" ]; then
    fork_rows
    [ $fail = 0 ] && echo "gate --fork: PASS" || echo "gate --fork: FAIL"
    exit $fail
fi

echo "== A. CLI rows"
cargo build --locked -p mnemonic-engrave --bin me >"$LOG/build.log" 2>&1 || { bad "build (see $LOG/build.log)"; exit 1; }
ME="${CARGO_TARGET_DIR:-target}/debug/me"
TD=crates/me-cli/testdata
# seal <row> <fixture> <want exit>
seal() {
    rm -f "$LOG/$2.uf2"
    "$ME" seal --in "$TD/$2.txt" --out "$LOG/$2.uf2" --iterations 100000 >"$LOG/$2.out" 2>"$LOG/$2.err"
    local rc=$?
    [ "$rc" = "$3" ] || { bad "$1: exit $rc, want $3"; grep '^me:' "$LOG/$2.err" | sed 's/^/    got: /' | head -2; return 1; }
}
seal C1 arch-rcw-tr-26 0 && { [ -s "$LOG/arch-rcw-tr-26.uf2" ] && echo "ok   C1" || bad "C1: no UF2"; }
seal C2 arch-tr-30key 0 && { [ -s "$LOG/arch-tr-30key.uf2" ] && echo "ok   C2" || bad "C2: no UF2"; }
want='me: section is 8280 bytes; one payload holds at most 8191 bytes per section. Seal the records as two or more payloads (split the input file and run `me seal` on each part), or pack public md1/mk1 strings unsealed with `me sysw pack`'
if seal C3 arch-tr-31key 2; then
    grep -qxF -- "$want" "$LOG/arch-tr-31key.err" && echo "ok   C3" \
        || { bad "C3: stderr lacks T-BYTES"; grep '^me:' "$LOG/arch-tr-31key.err" | sed 's/^/    got: /' | head -2; }
fi

[ "${1:-}" = "--cli" ] && { [ $fail = 0 ] && echo "gate --cli: PASS" || echo "gate --cli: FAIL"; exit $fail; }

echo "== B. nextest (whole workspace, once)"
[ -f third_party/seedhammer/go.mod ] || { bad "B: run 'git submodule update --init third_party/seedhammer' first"; exit 1; }
ME_REQUIRE_GO=1 cargo nextest run --locked --no-fail-fast >"$LOG/nextest.log" 2>&1
echo "nextest exit $?; summary: $(grep -E '^ *Summary' "$LOG/nextest.log" | tail -1)"
grep -E '^ *(FAIL|SIGSEGV|TIMEOUT|LEAK) ' "$LOG/nextest.log" | sort -u | sed 's/^/    /' | grep . && bad "B: failing tests (above)"
for t in \
    arch_seven_key_rcw_wrapper_seals \
    arch_thirty_key_wallet_seals \
    arch_thirty_one_keys_hit_the_byte_cap_with_a_remedy \
    arch_count_cap_is_above_any_byte_legal_payload \
    record_count_refusal_text_is_exact \
    too_large_refusal_text_is_exact \
    refuses_bad_record_counts \
    refuses_more_than_max_records_in_one_section \
    rv_record_cap_spans_both_sections; do
    c=$(grep -cE "^ *PASS .*[ :]$t\$" "$LOG/nextest.log")
    [ "$c" = 1 ] && echo "ok   $t" || bad "B: $t passed $c times, want 1"
done

fork_rows
echo "== E. stale cap text (me)"
stale crates '*.rs'
spec_stale

echo "== D. doc-tests and lints"
cargo +1.85.0 test --locked --doc >"$LOG/doctest.log" 2>&1 || bad "D: doc-tests (see $LOG/doctest.log)"
cargo +1.85.0 fmt --check >"$LOG/fmt.log" 2>&1 || bad "D: cargo fmt --check (see $LOG/fmt.log)"
cargo +1.85.0 clippy --all-targets --locked -- -D warnings >"$LOG/clippy.log" 2>&1 || bad "D: clippy (see $LOG/clippy.log)"
cargo +1.85.0 clippy -p mnemonic-engrave --lib --no-default-features --locked -- -D warnings >"$LOG/clippy-nodef.log" 2>&1 \
    || bad "D: no-default-features clippy (see $LOG/clippy-nodef.log)"
bash ci/code-docs-check.sh >"$LOG/code-docs.log" 2>&1 || bad "D: ci/code-docs-check.sh (see $LOG/code-docs.log)"

[ $fail = 0 ] && echo "gate: PASS" || echo "gate: FAIL"
exit $fail
