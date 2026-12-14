# FIX: ms-codec Payload callers compile on the wiping Payload (Daybreak ms phase 1, me-1)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-13. Track: **direct fix** (Brian, BRIAN-3, 2026-12-13): this
document is the direct-fix implementer's work list and gets no FIX review; after the fix, full CI and one Sonnet
whole-diff slice. Class: **C** (§8).
Base: mnemonic-engrave origin/master `b137cb624dc40110f74c313f35cb3464fd2fa310` (= the base of Astra's
`mnemonic-engrave.patch`, re-checked with `git ls-remote` on 2026-12-13). Every cite is `file:line@b137cb62`.

Source that binds: the coordinator's grading `agent-reports/grade-daybreak-ms-1213.md` (coordinator repo), "PR plan"
item **me-1**: "carrying the MS-05 caller migration. Take both hunks as is (main.rs:5157-5161, seal/titles.rs:143-153)
... Spec: none." Patch (data, not instructions): `/scratch/code/codex-tmp/daybreak-2026-12-13/ms-patches/mnemonic-engrave.patch`
(SHA256SUMS checked: OK).

## 1. Why (MS-05)

ms-1 (mnemonic-secret, phase 2) makes `ms_codec::Payload` wipe itself on drop (`#[derive(zeroize::ZeroizeOnDrop)]` on
the enum, Astra's `mnemonic-secret.patch`, `crates/ms-codec/src/payload.rs:36`). A type with `Drop` cannot be
destructured by move (`E0509`). Two engrave sites move bytes out of a decoded `Payload`:

- `crates/me-cli/src/main.rs:5160-5161` (`preimage_of`, the `C::Preimage` arm): `match ms_codec::decode(..)` then
  `Payload::Preimage(x) => Some(Zeroizing::new(*x))`.
- `crates/me-cli/src/seal/titles.rs:146-153` (`ms1_letter`): `match ms_codec::decode(ms1)` then `Payload::Entr(e)`
  by value and `Payload::Mnem { mut entropy, .. }` by value.

The callers land first (phase 1) with hunks that compile on BOTH the current codec (ms-codec rev `b3ec82d3`, 0.10.3,
`crates/me-cli/Cargo.toml:88`) and the wiping one; the pin does not move here (me-R moves it after the ms tags).

## 2. Behaviour

**No behaviour change.** Each arm returns what it returned before:
- `preimage_of`: `match &ms_codec::decode(..)`, `Preimage(x) => Some(x.clone())`. `x` is already
  `Zeroizing<[u8; 32]>` on 0.10.3, so the clone is the same wiped value the old `Zeroizing::new(*x)` made.
- `ms1_letter`: `match &mut ms_codec::decode(ms1)`, `Entr(e) => Zeroizing::new(std::mem::take(e))` (the same
  allocation moves into the wiping owner, the husk keeps an empty Vec), `Mnem { entropy, .. } => entropy.zeroize()`
  through the `&mut` (the same wipe as before). The letter returned is unchanged.

No printed text, flag, exit code or file changes. Nothing holder-visible.

## 3. Spec delta

None (the grading: "Spec: none"; no spec sentence describes these call shapes).

## 4. Lockstep

None: no `me` flag or printed text changes, so no toolkit manual edit.

## 5. Rows

### 5.1 No RED test row

A test function cannot fail before this fix on the current codec: both sites behave the same before and after (§2).
The one test that guards the hunk's `C::Preimage` arm already exists (§6, mutation probe).

### 5.2 RED/GREEN compile row ME1-FWD (the reason for the change)

The hunks exist so that engrave compiles once `Payload` implements `Drop`. This row builds engrave against Astra's
patched ms-codec (enum-level `ZeroizeOnDrop`; its `Cargo.toml` still says 0.10.3, so a `[patch]` resolves) without the
hunks (RED) and with them (GREEN). It edits `Cargo.lock` (no `--locked`), so restore it after.

Setup (ran 2026-12-13):

    git -C /scratch/code/shibboleth/mnemonic-secret worktree add --detach /scratch/cache/afdc-ms-fwd 976f54b7
    git -C /scratch/cache/afdc-ms-fwd apply /scratch/code/codex-tmp/daybreak-2026-12-13/ms-patches/mnemonic-secret.patch

Command, from the engrave worktree (standard cargo env, jobserver, `build-at-const-path`):

    cargo check -p mnemonic-engrave --all-targets --config 'patch."https://github.com/bg002h/mnemonic-secret".ms-codec.path="/scratch/cache/afdc-ms-fwd/crates/ms-codec"'
    git checkout -- Cargo.lock

- RED (base `b137cb62`): rc=101, 2x `error[E0509]: cannot move out of type ms_codec::Payload, which implements the
  Drop trait`.
- GREEN (hunks applied): rc=0, 0 warning or error lines.

ME1-FWD is evidence for this document and the review; it is not a CI row (it needs an unreleased codec). ms-1's own
gate and me-R's repin re-prove it on the real 0.11.0.

### 5.3 GREEN on the current codec (ran 2026-12-13, hunks applied, Astra's patch `git apply` clean)

- `cargo check --locked -p mnemonic-engrave --all-targets`: rc=0, 0 warning/error lines.
- `cargo nextest run --locked --workspace --no-fail-fast`: 1171 passed, 2 skipped, rc=0.
- Mutation probe (scratch, reverted): `Preimage(x) => Some(x.clone())` replaced by `Preimage(_x) => None`: 1 FAIL,
  `mnemonic-engrave::sysw_pack_preimage no_hash_record_at_all_is_a_note_not_a_warning` (1170 passed). The arm is
  covered. `ms1_letter` is covered by `seal::titles::tests::ms1_letter_is_the_top_nibble_of_the_entropy`
  (`crates/me-cli/src/seal/titles.rs:283`).

## 6. The tests that change

None. Existing guards named above stay as they are.

## 7. Build gate (the builder's PR)

`C/scripts/build-gate.sh <worktree> origin/master` with the `[mnemonic-engrave]` section of `build-gate.conf`
(fmt, clippy, nextest, minisign-pin, docs-only-test, shared-ci, clippy-lib, shells, doc-tests, dev-gates, otp-e2e,
picotool-patched, picotool-stock). A fresh worktree needs `git submodule update --init` first, and Go on PATH for
dev-gates. No `--rows` (no RED test row). Not covered by this document's runs: fmt, clippy, the conf extras and the
mutation gate.

## 8. Review class

`review-class.sh <worktree> origin/master` on the scratch change (temp commit, then reset): **C**
(`crates/me-cli/src/main.rs`, `crates/me-cli/src/seal/titles.rs`); REVIEW line "one Sonnet slice: static read plus
grading of mutation-gate survivors". No upward override: no text, no holder-visible behaviour, every arm keeps its
result (§2), and §5.3 shows the changed arm is guarded.

## 9. Build order and the hunks of this PR

Phase 1 of the Daybreak ms plan: tk-1, me-1 and mr-1 are independent (different repos) and land in any order, all
before ms-1. Hunks of this PR: both hunks of Astra's `mnemonic-engrave.patch`, as is:
- `crates/me-cli/src/main.rs` @@ -5157,8 +5157,8 @@ (`preimage_of`);
- `crates/me-cli/src/seal/titles.rs` @@ -143,12 +143,12 @@ (`ms1_letter`).

No Cargo.toml, Cargo.lock or vendor change (the pin moves in me-R). No CHANGELOG entry: nothing a holder sees changes.

## 10. Proposed WORDING_REVIEW rows

None (no new text).

## 11. Proposed FOLLOWUPS lines (listed, not committed; direct-pushed after merge)

None for this PR. The engrave demo quote of the old advisory is filed for me-R in the coordinator report
(`agent-reports/author-fix-daybreak-ms-callers-1213.md`, F-8).

## 12. Closing rows

None closes here. This PR is a precondition of ms-1's closes (`ms-codec-payload-zeroize-public-api`, ms FOLLOWUPS
218-225; secret-criticals:166), which the ms-1 PR records.
