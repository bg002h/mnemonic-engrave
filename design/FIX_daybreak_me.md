# FIX: Daybreak me fixes, PR-A (ME-03..ME-18 and ME-SH03)

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-14. Track: small-fix (one FIX doc, one PR, one Opus FIX review).
- Branch: `fix/daybreak-me`, base me `origin/master` `b69d41e5` (C = the coordinator repo
  `/scratch/code/shibboleth/refugium-coordinator/coordinator`).
- Rulings this document transcribes (decided there; not reopened here):
  - C `agent-reports/grade-daybreak-me-1214.md`: grade table, named changes R10, R15a, R15b, R15c, R16,
    rulings Q1-Q4, PR plan row PR-A, proposed FOLLOWUPS.
  - C `agent-reports/grade-daybreak-sh-1214.md` "Named changes", ME-SH03 (and order rule O1).
- Source patch (another AI's work, used as data): `me-current.patch`, sha256
  `c05705fa718feb4dbc234cfc343a78e11d91b48adbbdbbcfd2891d831499a974`, at
  `/scratch/code/codex-tmp/daybreak-2026-12-13/integration-2026-12-14/delivery/patches/me-current.patch`
  (1616 lines). "Patch lines a-b" below are line numbers in that file.
- Everything in §5-§9 was run on a scratch commit of exactly this document's change (§9 has the commands and rcs).
  That scratch diff is kept, as an aid only, at `/scratch/cache/fix-me-pra-1214/green.diff` (outside the repo).
  This document is normative; where the two differ, this document wins.
- The two open points of §12 were ruled by the coordinator on 2026-12-14 (OPEN-1: row id `DAYBREAK-me-W4`;
  OPEN-2: the four CHANGELOG bullets). Nothing in this document waits for a ruling.

## 1. What changes, per id

| Id | Grade | What changes | Why (ruling) |
|---|---|---|---|
| ME-03 | N | `container::decode_section` counts LF-separated records before splitting and refuses over `MAX_RECORDS` with `RecordCount(n)`. `open` calls the shared `check_total`. A public-only payload of 1025 records is refused as `RecordCount(1025)`, not as an unclassifiable record. | Grade table: as is. The refusal name changes; its text already exists. |
| ME-04 | N | New `container::check_total(public, secret)` (`pub(super)`); both writers and `open` call it in place of three inline copies. Unit test of the helper. | Grade table and Q3: as is; no writer seam. |
| ME-05 | M | New test: exactly 1024 records reach record validation (v2). | As is. |
| ME-06 | M | New test: all three writers accept an 8191-byte section and refuse 8192. | As is. |
| ME-07 | N | `arch_count_cap_is_above_any_byte_legal_payload` gains `assert_eq!(container::MAX_RECORDS, 1024)`. | Q4: take it. |
| ME-08 | N | `FIX_me_seal_record_cap.md` "Why 1024" gains the decodable-card bound (21-byte md1, 372 and 744). | As is. |
| ME-09 | M | New test: two unchunked copies of one template get plates [1] and [2]. | As is. |
| ME-10 | N | The partial-keys NOTE names "another md1 card that carries it" beside the mk1 card and ends with "`me bundle` does not check whether other md1 or mk1 cards supply those keys." Spec, FIX doc, 7 fixtures, unit test. | **R10** (Q1): keep the keep-directive, widen the source list. Astra's text is not taken. |
| ME-11 | N | `fix-me-checklist-partial-keys-gate.sh` prints `ok   <case>` only when both the NOTE lines and `missing_keys` match. | As is. |
| ME-12 | N | `FIX_me_recovery_checklist_partial_keys.md` gate paragraph: "the CLI cases listed in `cases.txt`" and "each test named in step D". | As is. |
| ME-13 | N | New pty row: Ctrl-C at the pack prompt exits 130, the terminal mode is unchanged, no file is written. | Q4: take it. |
| ME-14 | N | The pty helper waits for the prompt line instead of sleeping, holds stdin open, times out at 15 s. | Take it on its merits. |
| ME-15 | M | `identify::block`: when any key's origin disagrees with its xpub (`refusal::origin_agrees`), print the `wallet-id: none` line and, under `--as md1`, no `template:`/`keys:` lines. The `--as`-omitted menu is the generic one, unchanged. | **R15a** keep identify.rs and its spec sentence; **R15b** drop `gate::choice_block_for`, its `main.rs` call and the §5.1 sentence; **R15c** test. |
| ME-16 | N | `refusal::origin_agrees` requires child number 0 for a depth-0 key; `origin_clause` names that case. | As is, plus **R16** spec clause text. |
| ME-17 | N | `admit::md1_refusals` doc comment names the third row (md1-origin-mismatch); the SPEC E3 row names the root case. | As is. |
| ME-18 | N | Test comment of `bh1125_e3_md1_origin_depth_mismatch_refuses_and_the_controls_pack`. | As is. |
| ME-SH03 | **I** | `me seal` refuses a secret-section BIP-39 mnemonic that parses only after NFKD (a fullwidth or U+017F letter), with a new `RecordError::NonAsciiWord(pos)`. The public-section guard keeps its NFKD parse. | sh grade "Named changes" ME-SH03; spec MUST §4.4. |
| (no id) | - | `tests/cli.rs`: the two preview absence tests copy `me` into a fresh tempdir; new test `preview_never_overwrites_its_bundle_input`. | Grade "Base" (i) and PR-A row. |

## 2. The patch subset

Apply with one command from the worktree root (rc 0 on `b69d41e5`, measured):

    git apply --exclude=.github/workflows/release.yml --exclude=Cargo.lock \
      --exclude=crates/me-cli/fuzz/Cargo.lock --exclude=crates/me-cli/fuzz/Cargo.toml \
      --exclude=design/SPEC_mt_v0_1.md --exclude=crates/me-cli/src/descriptor/gate.rs \
      --exclude=crates/me-cli/src/main.rs <me-current.patch>

Then make the §3 changes. Hunk by hunk:

| Patch lines | File | Hunk | Disposition |
|---|---|---|---|
| 1-15 | `.github/workflows/release.yml` | detached-target check step | **out** (PR-L, ME-01) |
| 16-31 | `Cargo.lock` | rustix 1.1.6 | **out** (PR-L, ME-02) |
| 32-630 | `crates/me-cli/fuzz/Cargo.lock` | regenerated lock | **out** (PR-L) |
| 631-642 | `crates/me-cli/fuzz/Cargo.toml` | miniscript patch | **out** (PR-L) |
| 643-657 | `crates/me-cli/src/descriptor/admit.rs` | doc comment | in (ME-17) |
| 658-681 | `crates/me-cli/src/descriptor/gate.rs` | `choice_block_for` | **out** (R15b) |
| 682-721 | `crates/me-cli/src/descriptor/identify.rs` | 3 hunks | in (ME-15, R15a) |
| 722-751 | `crates/me-cli/src/descriptor/refusal.rs` | `origin_agrees`, `origin_clause` | in (ME-16) |
| 752-767 | `crates/me-cli/src/main.rs` | `choice_block_for` call | **out** (R15b) |
| 768-808 | `crates/me-cli/src/manifest.rs` | Astra's note text | **replaced** by R10 (§3.1) |
| 809-863 | `crates/me-cli/src/seal/container.rs` | `check_total`, `decode_section` count (836-840), test | in (ME-03, ME-04) |
| 864-985 | `crates/me-cli/src/seal/mod.rs` | call sites 868-907; tests 908-985 | in (ME-03, 04, 06, 07) |
| 986-1014 | `crates/me-cli/src/seal/v2_tests.rs` | `rv_exact_total_reaches_record_validation` | in (ME-05) |
| 1015-1095 | `crates/me-cli/tests/cli.rs` | comment, new test, 2 isolation hunks | in (no id) |
| 1096-1152 | `crates/me-cli/tests/descriptor_refusals.rs` | ME-15 test, ME-16 test, ME-18 comment | in; the ME-15 test is then changed by R15c (§3.3) |
| 1153-1190 | `crates/me-cli/tests/partial_keys.rs` | two new tests | in (ME-10, ME-09) |
| 1191-1316 | `crates/me-cli/tests/sysw_pack_tty_echo.rs` | helper + Ctrl-C row | in (ME-13, ME-14) |
| 1317-1329 | `design/FIX_me_recovery_checklist_partial_keys.md` | §3.1 bullet (`reports each policy separately`) | in (ME-10) |
| 1330-1361 | same | §3.2 template, clauses, rendered lines | **replaced** by R10 (§3.1) |
| 1362-1373 | same | T9 row; "Additional regressions" paragraph | T9 text **replaced** by R10; the paragraph in (ME-09/10) |
| 1374-1388 | same | §8 gate paragraph | in (ME-12) |
| 1389-1404 | `design/FIX_me_seal_record_cap.md` | decodable bound | in (ME-08) |
| 1409-1418 | `design/SPEC_descriptor_input.md` | §5.1 sentence "For an origin mismatch (E3), identify ..." | **out** (R15b) |
| 1419-1428 | same | wallet-id sentence | in (R15a) |
| 1429-1437 | same | E3 row: "or a root key has a nonzero child number" | in (ME-16/17), plus R16 (§3.4) |
| 1442-1450 | `design/SPEC_me_bundle_phaseA.md` | §6 bullet | in (ME-10) |
| 1451-1470 | same | §7 template and clauses | **replaced** by R10 (§3.1) |
| 1471-1527 | `design/SPEC_mt_v0_1.md` | mt spec | **out** (me#110) |
| 1528-1584 | `design/evidence/fix-me-checklist-partial-keys/{k02,k1,k1mk,k1nofp,k1only,mix,tr1}.notes` | Astra's text | **replaced** by R10 bytes (§3.1) |
| 1585-1616 | `scripts/fix-me-checklist-partial-keys-gate.sh` | `notes_ok`; two names in step D | in (ME-11, ME-12) |

After the `git apply` above, the §5.1 sentence (patch 1409-1418) is in the tree and must be removed: delete the three
added lines that begin "For an origin mismatch (E3), identify `--as md1` as unavailable for this", leaving
"...the build marking wins (r15's minor)." followed by the blank line, as on `b69d41e5`.

## 3. Named changes (exact texts)

### 3.1 R10 (ME-10)

Start from `b69d41e5`'s `crates/me-cli/src/manifest.rs` (after the §2 apply, run `git checkout b69d41e5 -- crates/me-cli/src/manifest.rs`; patch lines 768-808 are not used) and change three
strings in the partial-keys renderer and one in its unit test:

- one missing slot, the clause becomes
  `the xpub of key slot {}, and the wallet cannot be restored without it: keep an mk1 card or another md1 card that carries it (or the seed).`
- two or more, the clause becomes
  `the xpubs of key slots {}, and the wallet cannot be restored without them: keep, for each of them, an mk1 card or another md1 card that carries it (or the seed).`
- the line's tail `` `me bundle` does not match mk1 cards to key slots.`` becomes
  `` `me bundle` does not check whether other md1 or mk1 cards supply those keys.``
- `manifest::tests::partial_keys_note_single_plate_form`'s `want` becomes exactly:
  `` me: NOTE — the md1 policy on plate 2 carries the xpub of key slot @0 only. It does NOT carry the xpub of key slot @1, and the wallet cannot be restored without it: keep an mk1 card or another md1 card that carries it (or the seed). `me bundle` does not check whether other md1 or mk1 cards supply those keys.\n ``

The printed line is `me: NOTE — the md1 policy on <PLATES> carries the <XPUB> of key <SLOT> <PRESENT> only. It does
NOT carry <MISSING-CLAUSE> `me bundle` does not check whether other md1 or mk1 cards supply those keys.` (one line).
Measured bytes (equal to the grade's R10 bytes, compared by script):

- k02: `` me: NOTE — the md1 policy on plates 1-4 carries the xpubs of key slots @0, @2 only. It does NOT carry the xpub of key slot @1 [b8688df1], and the wallet cannot be restored without it: keep an mk1 card or another md1 card that carries it (or the seed). `me bundle` does not check whether other md1 or mk1 cards supply those keys. ``
- k1: `` me: NOTE — the md1 policy on plates 1-3 carries the xpub of key slot @0 only. It does NOT carry the xpubs of key slots @1 [b8688df1], @2 [28645006], and the wallet cannot be restored without them: keep, for each of them, an mk1 card or another md1 card that carries it (or the seed). `me bundle` does not check whether other md1 or mk1 cards supply those keys. ``
- k1nofp: `` me: NOTE — the md1 policy on plates 1-3 carries the xpub of key slot @0 only. It does NOT carry the xpubs of key slots @1, @2 [28645006], and the wallet cannot be restored without them: keep, for each of them, an mk1 card or another md1 card that carries it (or the seed). `me bundle` does not check whether other md1 or mk1 cards supply those keys. ``

Fixtures: regenerate the first line of the seven `.notes` files (`k02 k1 k1mk k1nofp k1only mix tr1`; for `mix` it is
the second line) from the built `me`: run `GATE_LOG_DIR=<dir> bash scripts/fix-me-checklist-partial-keys-gate.sh --cli`
and copy `<dir>/fix-partial-keys-gate/<case>.notes` over `design/evidence/fix-me-checklist-partial-keys/<case>.notes`
for those seven cases. `k0.notes` and `k3.notes` do not change. Then `--cli` prints `gate --cli: PASS`.

Docs (`SPEC_me_bundle_phaseA.md` §7 and `FIX_me_recovery_checklist_partial_keys.md` §3.2), in place of Astra's text:

- template line: `me: NOTE — the md1 policy on <PLATES> carries the <XPUB> of key <SLOT> <PRESENT> only. It does NOT carry <MISSING-CLAUSE> `me bundle` does not check whether other md1 or mk1 cards supply those keys.`
- one missing slot: `the xpub of key slot <M>, and the wallet cannot be restored without it: keep an mk1 card or another md1 card that carries it (or the seed).`
- two or more: `the xpubs of key slots <M>, and the wallet cannot be restored without them: keep, for each of them, an mk1 card or another md1 card that carries it (or the seed).`
- FIX doc only: the three "Rendered" lines (k1, k02, k1nofp) carry the measured bytes above after their labels, and
  T9's expected column carries the `want` text above without its `\n`.

No other file holds the old text (`git grep` for "does not match mk1 cards", "(or the seed) for it" and "(or the seed)
for each" outside `design/agent-reports` and `design/FOLLOWUPS.md`: no hit on the scratch GREEN).

### 3.2 R15a and R15b (ME-15)

- Keep patch lines 682-721 (identify.rs) and 1419-1428 (the wallet-id sentence, §4.2).
- Do not apply patch lines 658-681 and 752-767, and remove the §5.1 sentence (§2). `gate.rs` and `main.rs` are
  unchanged from `b69d41e5`.
- Resulting output, measured on the scratch GREEN with the E3 input `wpkh([73c5da0a/84h/0h/7h]<E3_XPUB>/<0;1>/*)`
  through `me sysw pack --no-passphrase --in e3.txt --out <file>`:
  - no `--as`: exit 8; stderr has `wallet-id: none -- this wallet has no md1 policy form; identify it by the checksum
    in the descriptor line and by address 0.`, `address 0: bc1qjh4xdrsry27enkk9fl7ujzyadrjkcw4p2uy76c`, and the
    generic `--as` block (with `--as md1          the HAND-COPYABLE plate.`), unchanged from `b69d41e5`;
  - `--as md1`: exit 2; the same `wallet-id: none` line, no `template:` or `keys:` line, then
    `me: md1 cannot carry this wallet as written: key @0 (...) is an xpub at depth 3 with child number 0h, but its origin `84h/0h/7h` ends in 7h. ...`;
  - `--as descriptor --no-now`: exit 0, the same `wallet-id: none` line.

### 3.3 R15c (ME-15 test)

In `crates/me-cli/tests/descriptor_refusals.rs`, after the patch:

- rename `e3_origin_mismatch_has_no_md1_id_or_unqualified_choice` to `e3_origin_mismatch_has_no_md1_id`;
- replace the body of its `if args.is_empty() { ... }` block with exactly two asserts:
  `assert!(err.contains("the HAND-COPYABLE plate"), "{err}");` and
  `assert!(!err.contains("is unavailable for this input"), "{err}");`
- add after that block: `if args == ["--as", "md1"] { assert!(!err.contains("template:"), "{err}"); }`;
- the `(args, code)` table (8 / 2 / 0) and the `wallet-id: none` and `address 0:` asserts are unchanged.

### 3.4 R16 (ME-16 spec)

In the SPEC_descriptor_input §6 E3 row (as amended by patch lines 1429-1437), right after the sentence that ends
`several offenders are joined with ", and ".`, insert one space and:
`For a root key (depth 0) with a nonzero child number it reads *"has child number `C`, but a depth-0 xpub requires child number 0"*.`
Leave the row's "Exit 3" as it is (FOLLOWUPS line `me-spec-descriptor-input-md1-exit-3`, §11). The code text is the
patch's (`refusal.rs`): `key <name> has child number <C>, but a depth-0 xpub requires child number 0`.

### 3.5 ME-SH03

- `crates/me-cli/src/seal/record.rs`: add `RecordError::NonAsciiWord(usize)` after `NonCanonicalSpace`, with a doc
  comment, and its `Display` arm (the text, with `{pos}` the byte offset):
  `record has a non-ASCII character at byte {pos} — BIP-39 English words are plain ASCII letters, and the machine refuses this record (§6.4)`
  (the dash is U+2014, as in the sibling `NotLowercase` text).
- `crates/me-cli/src/seal/mod.rs`, `record_or_mnemonic_err`: inside `if passphrase::is_valid(s) {`, before
  `return Ok(());`, return `Err(record::RecordError::NonAsciiWord(pos))` where `pos` is the byte offset
  (`char_indices`) of the first character of `s` that is not ASCII, if there is one. Order is unchanged otherwise:
  `validate_record`, then the uppercase check, then the separator check, then this. A fullwidth uppercase letter
  therefore still reports `NotLowercase` first.
- Not changed: `check_public` (mod.rs:214) keeps `passphrase::is_valid(r)` on the NFKD parse, so a lookalike phrase
  in the public section is still refused as secret material; the passphrase checks (`is_valid` on the generated
  passphrase) are unchanged.
- Reach: `me seal` (secret section) and `open`/`seal_v2` through `check_secret_section` (a payload `open` would refuse
  never leaves the writer). Printed through the existing prefix:
  `me: record 0 (records count from 0) in the secret section: record has a non-ASCII character at byte 32 — BIP-39 English words are plain ASCII letters, and the machine refuses this record (§6.4)`
  (U+017F record), exit 2, nothing written. Measured on the scratch GREEN; on `b69d41e5` the same input exits 0
  and writes 512 bytes.
- Tests (names are the TRACE names, §5 and §6):
  - `seal::tests::refuses_a_mnemonic_with_a_non_ascii_letter` (unit, seal/mod.rs tests): for the U+017F record
    `legal winner thank year wave sau\u{017f}age worth useful legal winner thank yellow` (byte 32) and the fullwidth
    record `\u{ff4c}\u{ff45}\u{ff47}\u{ff41}\u{ff4c} winner thank year wave sausage worth useful legal winner thank yellow`
    (byte 0), `record_or_mnemonic_err(m).unwrap_err().to_string()` equals the text above with that `pos`; and the
    ASCII phrase `legal winner thank year wave sausage worth useful legal winner thank yellow` is `Ok`. It must
    not name `NonAsciiWord` (so it compiles in the RED commit).
  - `seal::tests::public_guard_still_catches_a_non_ascii_mnemonic` (unit control): `check_public` on the U+017F
    record is `Err(SealError::SecretInPublic(0))`.
  - `seal::tests::a_non_ascii_record_that_is_not_a_mnemonic_keeps_its_own_refusal` (unit control):
    `let e = record_or_mnemonic_err("caf\u{e9}").unwrap_err(); assert!(!e.to_string().contains("non-ASCII"), "{e}");`.
    It must not name `NonAsciiWord` (RED compiles). It passes on both trees.
  - `seal_cli::seal_secret_refuses_an_nfkd_lookalike_mnemonic` (CLI): each of the two records, written with a
    trailing LF to a file, through `me seal --seal-secret --in <file> --out <dir>/p.uf2`: exit 2, stderr contains
    the full prefixed line above with its `pos`, and `p.uf2` does not exist. Then the ASCII phrase the same way:
    success and `p.uf2` exists.
  - `seal_cli::plaintext_lookalike_mnemonic_is_still_secret_material` (CLI control): `me seal --plaintext
    <fullwidth record> --out <dir>/p.uf2`: exit 2, stderr contains
    `me: record 0 is secret material and cannot ride in the public section`, no file.
  - The phrases are BIP-39 test vector `7f7f...` (test only). The fullwidth record is used for the CLI control because
    the U+017F record on argv is refused first by the argv secret guard (exit 8, measured), so the public-section
    guard is not reached from the CLI with it; the unit control covers the U+017F record.

## 4. Spec sentences (verbatim, after the change)

### 4.1 SPEC_descriptor_input §6 E3 row (patch 1429-1437 plus R16)

The row's first cell: "a key whose **origin contradicts its own depth or child number** under **`--as md1`** — the
origin does not have `depth` steps, or (depth ≥ 1) its last step is not the xpub's child number, or a root key has a
nonzero child number". The second cell is `b69d41e5`'s, with the R16 sentence of §3.4 inserted after `several
offenders are joined with ", and ".`; everything else in the row, including "Exit 3, as the other §5.3 md1 rows.", is
unchanged.

### 4.2 SPEC_descriptor_input wallet-id paragraph (R15a)

"**Emitted only when the wallet HAS an md1 policy form.** An origin mismatch suppresses the template and uses the
same `wallet-id: none` line below. For a wallet md1 cannot represent — ..." (the added sentence is the second one).

### 4.3 SPEC_me_bundle_phaseA §6 and §7 (ME-10, R10)

- §6 `missing_keys` bullet: "`me bundle` reports each policy separately. Other md1 or mk1 cards in the bundle do not
  remove a slot from `missing_slots`."
- §7 template and clauses: §3.1 above.

### 4.4 ME-SH03: the governing MUST (no new spec text)

SPEC_encrypted_payload_delivery.md:1261-1266 at `b69d41e5`, unchanged: "`me seal` MUST enforce **every** §6.4
constraint at seal time and refuse rather than emit: canonical unbroken records (no interior space or hyphen), no CR
in the emitted bundle (a CRLF line ending of the input is removed first, §6j J4), no empty record, `1..1024` records
naming the count and cap in the error, each record `1..512` bytes. A bundle the device will reject must never leave
the host." The sh grade rules the refusal as this MUST ("the refusal itself is the spec's MUST",
grade-daybreak-sh-1214.md:230); it names no new spec sentence, and this PR adds none.

## 5. RED rows (TRACE)

RED tree = the §2/§3 change with these source parts restored to `b69d41e5`: `identify.rs`, `refusal.rs`, `record.rs`,
the renderer strings of `manifest.rs` (keep the unit test's new `want`), the `decode_section` count check (patch lines
836-840) and the ME-SH03 check in `record_or_mnemonic_err`. Everything else (tests, fixtures, docs, `check_total` and
its call sites) is in the RED tree, so it compiles. GREEN = the full change.

Command (both trees), from the worktree root:
`cargo nextest run --locked --no-fail-fast --build-jobs 6 -j 6 -p mnemonic-engrave -E "$(cat rows.txt)"` with the
filter of §8. Measured: RED `32 tests run: 18 passed, 14 failed`, rc 100; GREEN `32 tests run: 32 passed`, rc 0.

| # | Row (binary, name) | Id | RED on b69d41e5 source (measured message) |
|---|---|---|---|
| 1 | lib `seal::tests::open_public_only_checks_count_before_record_admission` | ME-03 | panics; `e` is `Public(RecordAt { section: "public", index: 0, source: Unclassifiable("not a bech32 string (no '1' separator / empty HRP)") })` for n = 1025 |
| 2 | lib `manifest::tests::partial_keys_note_single_plate_form` | ME-10 | `partial-keys line missing:` (the old "keep an mk1 card (or the seed) for it" line) |
| 3 | partial_keys `partial_keys_one_of_three_names_two_missing_slots` | ME-10 | `k1: NOTE lines differ` |
| 4 | partial_keys `partial_keys_middle_slot_only_names_slots_zero_and_two` | ME-10 | `k1only: NOTE lines differ` |
| 5 | partial_keys `partial_keys_two_of_three_names_the_one_missing_slot` | ME-10 | `k02: NOTE lines differ` |
| 6 | partial_keys `partial_keys_missing_fingerprint_renders_bare_slot` | ME-10 | `k1nofp: NOTE lines differ` |
| 7 | partial_keys `template_and_partial_policies_are_reported_in_plate_order` | ME-10 | `mix: NOTE lines differ` |
| 8 | partial_keys `partial_keys_note_fires_with_the_mk1_card_present` | ME-10 | `k1mk: NOTE lines differ` |
| 9 | partial_keys `partial_keys_taproot_key_on_second_slot_names_slot_zero` | ME-10 | `tr1: NOTE lines differ` |
| 10 | partial_keys `partial_keys_note_is_local_to_the_card_with_a_fully_keyed_sibling` | ME-10 | `k1: NOTE lines differ` |
| 11 | descriptor_refusals `e3_origin_mismatch_has_no_md1_id` | ME-15 | fails at the `wallet-id: none` assert; stderr has `wallet-id: 64d48ef25f1a03bdf599e80312dc24b9` |
| 12 | descriptor_refusals `e3_root_envelope_requires_child_zero` | ME-16 | `assertion left == right failed`, left 0, right 1 (`rows.len()`) |
| 13 | lib `seal::tests::refuses_a_mnemonic_with_a_non_ascii_letter` | ME-SH03 | ``called `Result::unwrap_err()` on an `Ok` value: ()`` |
| 14 | seal_cli `seal_secret_refuses_an_nfkd_lookalike_mnemonic` | ME-SH03 | `Unexpected return code, failed var == 2`, `code=0` |

## 6. Rows that pass on both trees, and the plants that make them bite

These ids add pins for behaviour that is already right on `b69d41e5` (grade table: test gaps, false positives and
controls). A row that passes on both trees is proved by a plant: a fault put into the GREEN source with `sed`, the
row run, the file restored with `git checkout -- <file>`. Script: `/scratch/cache/fix-me-pra-1214/plants.sh <wt>`
(its header says what it does not cover). Measured on the scratch GREEN:

| Plant | Fault (GREEN source) | Rows | Result |
|---|---|---|---|
| P1 ME-05 | `container.rs` `check_total`: `total > MAX_RECORDS` to `>=` | `seal::container::tests::total_counts_each_section_once`, `seal::v2_tests::rv_rows::rv_exact_total_reaches_record_validation` | both FAIL (rc 100) |
| P2 ME-06 | `seal/mod.rs` both writers: `n > MAX_SECTION_LEN as usize` to `>=` | `seal::tests::seal_writers_accept_8191_and_refuse_8192_section_bytes` | FAIL (rc 100) |
| P3 ME-07 | `container.rs` `MAX_RECORDS` 1024 to 1023 | `seal::tests::record_count_refusal_text_is_exact`, `seal::tests::arch_count_cap_is_above_any_byte_legal_payload` | both FAIL (rc 100) |
| P4 ME-09 | `bundle.rs` unchunked `note_missing_keys(&mut missing_keys, &d, plates.len(), 1)` to `0` | `partial_keys::two_unchunked_templates_keep_separate_plate_numbers` | FAIL (rc 100) |
| P5 ME-11 | `echo changed >> design/evidence/fix-me-checklist-partial-keys/k1.notes` | `bash scripts/fix-me-checklist-partial-keys-gate.sh --cli` | rc 1; `FAIL k1: NOTE lines differ` and no `ok   k1` line. With `b69d41e5`'s script: `FAIL k1` then `ok   k1` (the defect) |
| P6 ME-13/14 | `main.rs` `read_stdin_raw`: `let _ = std::process::Command::new("stty").arg("-echo").status();` before `stdin_hint(what, true);` | `binary(sysw_pack_tty_echo)` (3 rows) | all 3 FAIL (rc 100) |
| P8 ME-SH03 | `seal/mod.rs` `check_public`: `passphrase::is_valid(r)` to `passphrase::is_valid(r) && r.is_ascii()` | `seal::tests::public_guard_still_catches_a_non_ascii_mnemonic`, `seal_cli::plaintext_lookalike_mnemonic_is_still_secret_material` | both FAIL (rc 100) |
| P9 ME-04 (known residue) | both writers' `container::check_total(...)?;` to `let _ = ();` | `test(/seal::/) \| test(/container/)` | 132 passed: survives, as the grade's Q3 rules (the guard is unreachable for any input the writers accept; FOLLOWUPS `seal-writer-total-untested` goes wontfix, §11) |
| P10 ME-SH03 | `seal/mod.rs` `record_or_mnemonic_err`: put the non-ASCII check before `if passphrase::is_valid(s) {` (so any non-ASCII record that fails `validate_record` gets `NonAsciiWord`) | `seal::tests::a_non_ascii_record_that_is_not_a_mnemonic_keeps_its_own_refusal` | FAIL (rc 100); panic text `record has a non-ASCII character at byte 3` |

Other rows in the §8 filter that pass on both trees, with no plant: `fully_keyed_policy_has_no_missing_keys`,
`keyless_template_lists_every_slot_and_keeps_the_template_note` (unchanged ME-10 fixtures k3/k0),
`bh1125_e3_md1_origin_depth_mismatch_refuses_and_the_controls_pack` (ME-18, comment only),
`seal::tests::still_accepts_a_canonical_mnemonic` (existing ME-SH03 control), `preview::preview_never_overwrites_its_bundle_input`,
`preview::absent_sidecar_degrades_exit_0_with_note_and_manifest`, `preview::planted_path_sidecar_ignored` (no id).

## 7. Tests that change

- New: rows 1, 10, 11, 12, 13, 14 of §5; `seal::container::tests::total_counts_each_section_once`,
  `seal::v2_tests::rv_rows::rv_exact_total_reaches_record_validation`,
  `seal::tests::seal_writers_accept_8191_and_refuse_8192_section_bytes`,
  `partial_keys::two_unchunked_templates_keep_separate_plate_numbers`,
  `sysw_pack_tty_echo::me_sysw_pack_ctrl_c_preserves_terminal_and_writes_nothing`,
  `seal::tests::public_guard_still_catches_a_non_ascii_mnemonic`, `seal::tests::a_non_ascii_record_that_is_not_a_mnemonic_keeps_its_own_refusal`,
  `seal_cli::plaintext_lookalike_mnemonic_is_still_secret_material`, `cli::preview::preview_never_overwrites_its_bundle_input`.
- Changed expectation (text): `manifest::tests::partial_keys_note_single_plate_form` and the seven fixture-driven
  `partial_keys` rows 3-9 (through the `.notes` fixtures).
- Changed mechanics, same expectation: `sysw_pack_tty_echo::me_sysw_pack_tty_typed_record_is_echoed` and
  `me_sysw_pack_tty_echo_is_restored_after_the_read` (prompt-synchronised helper),
  `cli::preview::absent_sidecar_degrades_exit_0_with_note_and_manifest` and `cli::preview::planted_path_sidecar_ignored`
  (copied binary), `seal::tests::arch_count_cap_is_above_any_byte_legal_payload` (one more assert).
- Comment only: `descriptor_refusals::bh1125_e3_md1_origin_depth_mismatch_refuses_and_the_controls_pack`.
- `scripts/fix-me-checklist-partial-keys-gate.sh` step D lists two more names
  (`partial_keys_note_is_local_to_the_card_with_a_fully_keyed_sibling`, `two_unchunked_templates_keep_separate_plate_numbers`).
- No test is deleted.

## 8. Build gate and review class

- Rows filter (`rows.txt`, one line; 32 rows). Write this line to `rows.txt` in your scratch directory outside the
  worktree, for example `/scratch/cache/<your-dir>/rows.txt`, and use that absolute path in §5's and this section's
  `$(cat rows.txt)`:
  `test(=seal::tests::open_public_only_checks_count_before_record_admission) | test(=manifest::tests::partial_keys_note_single_plate_form) | (binary(partial_keys) & test(/^partial_keys_|^template_and_partial|^two_unchunked|^fully_keyed|^keyless_template/)) | test(=e3_origin_mismatch_has_no_md1_id) | test(=e3_root_envelope_requires_child_zero) | test(=bh1125_e3_md1_origin_depth_mismatch_refuses_and_the_controls_pack) | test(=seal::tests::refuses_a_mnemonic_with_a_non_ascii_letter) | test(=seal::tests::public_guard_still_catches_a_non_ascii_mnemonic) | test(=seal::tests::still_accepts_a_canonical_mnemonic) | test(=seal_secret_refuses_an_nfkd_lookalike_mnemonic) | test(=plaintext_lookalike_mnemonic_is_still_secret_material) | test(=seal::container::tests::total_counts_each_section_once) | test(=seal::v2_tests::rv_rows::rv_exact_total_reaches_record_validation) | test(=seal::tests::seal_writers_accept_8191_and_refuse_8192_section_bytes) | test(=seal::tests::arch_count_cap_is_above_any_byte_legal_payload) | binary(sysw_pack_tty_echo) | test(=preview::preview_never_overwrites_its_bundle_input) | test(=preview::absent_sidecar_degrades_exit_0_with_note_and_manifest) | test(=preview::planted_path_sidecar_ignored) | test(=seal::tests::a_non_ascii_record_that_is_not_a_mnemonic_keeps_its_own_refusal)`
- Gate: `C/scripts/build-gate.sh <wt> origin/master --rows "$(cat rows.txt)" --rows-expect 32` (cargo env per
  C `briefs/cargo-env-standard-1124.md`), plus `bash scripts/fix-me-checklist-partial-keys-gate.sh --cli`
  (`gate --cli: PASS`) and the §6 plants. The gate's result on the scratch GREEN is in §9.
- Not covered by the gate: the CI jobs it does not run (see build-gate.sh's header: CI-only jobs, cross builds, the
  Go sidecar tests unless `go` is on PATH); wording quality; whether the plants are the only faults worth planting.
- `review-class.sh <wt> b69d41e5` on the scratch GREEN: `C other production (8 files)` (admit.rs, identify.rs,
  refusal.rs, manifest.rs, seal/container.rs, seal/mod.rs, seal/record.rs, seal/v2_tests.rs), `D tests/docs/evidence
  (17 files)`; this doc adds one D file. Computed C+D; **A+C by override** (R10 note, ME-15's `wallet-id: none` line for
  E3, R16's clause, ME-SH03's refusal), per the grade's PR-A row. Review: one Opus FIX review of this document;
  then, on the build, s1 Opus executed-advice review (produce every changed text on k1/k02/k1nofp/mix and the E3
  inputs) and s2 Sonnet tests-can-fail on mutation survivors.

## 9. Measured on the scratch commit (2026-12-14)

Scratch GREEN commit 2976158b on b69d41e5 (dropped; the build re-creates it from this document).

- `git apply --check` of §2: rc 0; apply rc 0.
- §5 RED run: rc 100, `31 tests run: 17 passed, 14 failed` (the 14 rows of §5). GREEN run: rc 0, `31 tests run: 31 passed, 1088 skipped`.
- `fix-me-checklist-partial-keys-gate.sh --cli` on GREEN: rc 0, `gate --cli: PASS`. §6 plants: P1-P4, P6, P8 caught (rc 100); P5 rc 1 as §6; P9 survives (132 passed), as ruled.
- `cargo fmt --check`: rc 0. `review-class.sh`: rc 0 (C 8, D 17).
- `build-gate.sh <wt> origin/master --rows "$(cat rows.txt)" --rows-expect 31`: gate rc=0. Summary lines:

    PASS toolchain no numeric pin (cargo 1.97.0-nightly (eb9b60f1f 2026-04-24))
    NOTE preflight rows: count-only proof (31 tests match the filter; identities are not compared)
    PASS fmt
    PASS clippy
    PASS nextest 1239 tests run, 1239 passed, 2 skipped
    PASS rows 31 matched
    PASS minisign-pin
    PASS docs-only-test
    PASS shared-ci
    PASS clippy-lib
    PASS shells
    PASS doc-tests
    PASS dev-gates
    PASS otp-e2e
    PASS picotool-patched
    PASS picotool-stock
    SKIP mutation (paused until 2099-12-31, Brian 2026-12-04: not incomplete)
    out: /scratch/cache/build-gate/wt-2976158b
    receipt: none (conf [mnemonic-engrave] has no 'receipt = full')

## 10. Collisions

- me#110 (`spec/mt-daybreak-p0`, head `e35eaf22`): touches `design/SPEC_mt_v0_1.md` only. Shared files: none (this PR
  drops patch lines 1471-1527).
- io-lib 0.1.7 (`fix/io-lib-0-1-7`, local, head `251ba435` plus uncommitted work): touches `Cargo.lock` (io-lib
  version), `crates/me-cli/tests/bughunt.rs`, `crates/mnemonic-io-lib/*`, `design/SPEC_constellation_cli_uniformity.md`,
  `design/SPEC_io_lib_safe_write.md`. Shared files: none. This PR does not touch the root `Cargo.lock` or the fuzz lock
  (those are PR-L), so the lockfile collision is PR-L's, not this PR's.
- U2 (`--replace`, no branch yet) rebases on this PR (grade PR plan): the gate script, `tests/cli.rs` preview tests,
  `tests/sysw_pack_tty_echo.rs`. This PR no longer touches `main.rs` (R15b).
- Order (sh O1): this PR (it carries ME-SH03) merges before or with me's re-pin of `third_party/seedhammer` to the
  sh-D merge. This PR does not move the submodule pin.
- Toolkit manual: no lockstep page (`git grep` of mnemonic-toolkit origin/master `docs` for the old and new texts:
  no me hit, measured).

## 11. FOLLOWUPS (listed, not appended; direct-pushed after this PR merges)

New or re-recorded lines (from the grade, `followups-lint.py` rc 0 on these three):

    - [me-spec-descriptor-input-md1-exit-3] status=open grade=N kind=docs owner=none filed=2026-12-14 src=agent-reports/grade-daybreak-me-1214.md repo=me :: SPEC_descriptor_input §6 md1 rows (the E3 md1-origin-mismatch row says "Exit 3, as the other §5.3 md1 rows") still give exit 3; the binary exits 2 (EXIT_INVALID, uniformity bitmask; measured on b69d41e5 with wpkh([73c5da0a/84h/0h/7h]E3_XPUB/<0;1>/*) --as md1); bring the rows to the shipped code.
    - [me-test-pack-pty-ctrl-c-restore] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-me92-1208.md#m1 repo=mnemonic-engrave :: the pty test covers only the Ctrl-D exit; the signal, read-error and echo-cannot-be-disabled paths are untested (2026-12-14: the Daybreak me PR adds the Ctrl-C row, exit 130, mode unchanged, no file; the read-error path stays untested).
    - [seal-writer-total-untested] status=wontfix@grade-daybreak-me-1214 grade=N kind=test owner=seal-record-cap filed=2026-12-13 src=agent-reports/review-fix-seal-cap-r1-1213.md#m2 repo=me :: seal mod.rs:323 and :677 cross-section count checks are unreachable guards with no test; decide keep or delete (2026-12-14: kept as the shared container::check_total; no writer-level seam, because every writer validates each record before the byte cap and arch_count_cap_is_above_any_byte_legal_payload pins 2*481 < 1024).

Closures after merge (`status=closed@<merge sha>`, other keys carried over): `me-open-public-count`,
`me-seal-total-cap-boundary-test`, `me-seal-byte-cap-boundary-test`, `me-seal-cap-value-pin`,
`me-seal-cap-doc-decodable-bound`, `me-checklist-two-singles-plate-numbers`, `me-partial-note-sibling-md1`,
`me-checklist-gate-ok-after-fail`, `me-checklist-fix-doc-count`, `me-test-pack-pty-sleep-timed`,
`bh1125-e3-identify-wallet-id` (text note: "the Fable N-1 menu part is by design, SPEC_descriptor_input :890-897 r14
new-M2"), `bh1125-e3-depth0-child-number`, `bh1125-e3-md1-refusals-doc`, `bh1125-e3-control-origin-wording`, and
`me-seal-record-nfkd-admits-device-refused` (ME-SH03). If `design/FOLLOWUPS.md` has no `[me-seal-record-nfkd-admits-device-refused]` line at merge, append the sh
grade's proposed line (grade-daybreak-sh-1214.md:201) with `status=open` replaced by `status=closed@<merge sha>` and
` (2026-12-14: fixed by me PR-A, ME-SH03, RecordError::NonAsciiWord.)` added at the end; otherwise close the existing line.

## 12. Holder texts, WORDING_REVIEW rows, CHANGELOG, open points

WORDING_REVIEW rows (mnemonic-refugium `design/WORDING_REVIEW.md`, direct push after merge; status PROPOSED,
auto-approved under Brian 2026-10-14):

- `DAYBREAK-me-W1` (me bundle checklist, the partial-keys NOTE, R10; source mnemonic-engrave design/FIX_daybreak_me.md §3.1): the template line and both clauses of §3.1.
- `DAYBREAK-me-W2` (me identify block, `wallet-id: none -- this wallet has no md1 policy form; identify it by the checksum in the descriptor line and by address 0.` now also printed for an origin mismatch (E3), R15a/R15c; source §3.2): text not new.
- `DAYBREAK-me-W3` (me `--as md1` md1-origin-mismatch key clause for a root key, R16; source §3.4): `key <name> has child number <C>, but a depth-0 xpub requires child number 0`.
- `DAYBREAK-me-W4` (me seal secret-section refusal, ME-SH03; source §3.5; id ruled by the coordinator 2026-12-14,
  OPEN-1): `record has a non-ASCII character at byte {pos} — BIP-39 English words are plain ASCII letters, and the machine refuses this record (§6.4)`.

CHANGELOG (`crates/me-cli/CHANGELOG.md`, `## [Unreleased]`; ruled by the coordinator 2026-12-14, OPEN-2): the build
adds exactly these four bullets, each pair after the last bullet of its section and in the order written here. Under `### Changed`:
"- **`me bundle`'s partial-keys note names another md1 card as a source** (Daybreak ME-10). For each key slot the
policy lacks, keep an mk1 card or another md1 card that carries it (or the seed); `me bundle` does not check whether
other cards supply those keys. Exit codes are unchanged." and "- **An origin mismatch (E3) prints `wallet-id: none`**
(ME-15), and `--as md1` prints no `template:` line for it. Exit codes are unchanged."; under `### Fixed`:
"- **`me seal` refuses a BIP-39 phrase written with lookalike letters** (ME-SH03). A fullwidth or U+017F letter
parsed as an English word on the host, and the machine refused the payload after the key derivation; `me seal` now
refuses it (exit 2) and names the byte." and "- **md1 refuses a root xpub with a nonzero child number** (ME-16)."

No toolkit manual page changes (§10).

## 13. Build order

0. Build the full GREEN tree first (§2, §3, the fixtures regenerated per §3.1, `--cli` PASS). Then restore the §5 source
   parts to b69d41e5 (identify.rs, refusal.rs, record.rs by `git checkout b69d41e5 -- <file>`; the manifest.rs renderer
   strings, the decode_section count lines and the ME-SH03 check by hand) for the RED commit.
1. RED commit: the §5 RED tree (tests, fixtures, docs including the four §12 CHANGELOG bullets, `check_total` and its
   call sites). Run the §5 command: 14
   FAIL, 18 PASS.
2. GREEN commit: the rest (identify.rs, refusal.rs, record.rs, the manifest.rs strings, the `decode_section` count
   check, the ME-SH03 check). Run the §5 command: 32 PASS. Run `--cli` and the §6 plants.
3. Gate (§8) once on the head, to a file; paste its summary lines into the PR body.
4. PR body: the ids, "no `.github/` change", the collisions of §10, the WORDING_REVIEW rows and FOLLOWUPS lines as
   lists (appended after merge, never in the PR).
