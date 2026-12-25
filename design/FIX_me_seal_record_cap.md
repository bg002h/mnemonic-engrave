# FIX: `me seal` and the device accept up to 1024 records per payload (MAX_RECORDS 24 -> 1024)

- Ruling, quoted from the brief:

  > Ruling (Brian, 2026-12-13, AskUserQuestion answer "1024 (Recommended)"): MAX_RECORDS becomes 1024. Byte limits
  > are unchanged: 8191 bytes per section, 512 per record. This reopens his earlier "caps unchanged" ruling for the
  > record count only.

  The earlier ruling is recorded at C/agent-reports/kit-engrave-arch-sealed-extend.md:51 (C = the coordinator
  repo).
- Source: architect report C/agent-reports/architect-seal-record-cap-1213.md (Opus 5.5, finding **I F1**, with
  M F2 and M F3). Its code and test hunks, fixtures and measuring script are in /scratch/cache/arch-sealcap-1213/
  (fix-me.diff, fix-sh.diff, fixtures/, measure.sh). This document transcribes them and adds three exact-text rows.
- Bases: me master `529d3e41`; fork (`bg002h/seedhammer`) main `f45044b`, which is also me's submodule pin.
  Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-13.
- Track: one FIX document, one R0 round, then the fork build and the me build, each with a whole-diff review
  (the architect's routing: two repos and a normative container, risk set (c)).
- No new flag, command, exit code or type. Two me refusal texts change and one fork error string loses a clause
  (§4). The device screen text does not change.
- The toolkit manual has no cap text (`git grep -n -E '1\.\.=24|must be 1\.\.|2-of-3 multisig is 15|the cap is
  8191|24 records' origin/master -- docs/manual` in mnemonic-toolkit prints nothing), so there is no lockstep edit.
  mr is unchanged: its writer budget (`RECORDS_MAX` 23, titles block 253 B) binds before either cap.
- Gate: `scripts/fix-me-seal-record-cap-gate.sh` (committed with this document). Its header says what it does
  not cover.

## 1. The defect (measured on me 0.15.0 and on master 529d3e41)

`me seal --in out/rcw/tr/backup-strings.txt` (the rcw journey's own 7-key `tr` wrapper: 5 md1 + 21 mk1, 2,181 B)
prints `me: 26 records; must be 1..=24 (2-of-3 multisig is 15)` and exits 2. 24 records exit 0; 25 exit 2. The
number 24 has no source in any consumer: every real limit on the host and the device is a byte limit (the 8191-byte
section, the 512-byte record, the 64 KiB region) or none (the plate list pages any length). The count cap refuses
correct wallets of 7 keys and more while their sections are far below 8191 bytes.

Wallets measured with measure.sh (`tr(sortedmulti_a)`, the rcw journey's test xpubs, distinct fingerprints;
re-run for this document, every row identical):

| keys | records (md1 + mk1) | section bytes | under 24 | under 1024 and 8191 B |
|---|---|---|---|---|
| 3 (wsh gives the same) | 10 (1 + 9) | 823 | yes | yes |
| 7 | 22 (1 + 21) | 1,871 | yes | yes |
| 7, rcw journey `tr` | 26 (5 + 21) | 2,181 | **no** | yes |
| 11 | 35 (2 + 33) | 2,955 | no | yes |
| 15 | 48 (3 + 45) | 4,028 | no | yes |
| 20 | 63 (3 + 60) | 5,346 | no | yes |
| 24 | 76 (4 + 72) | 6,419 | no | yes |
| 30 | 95 (5 + 90) | 8,021 | no | yes |
| 31 | 98 (5 + 93) | 8,280 | no | **no: TooLarge** |
| 32 | 101 (5 + 96) | 8,545 | no | **no: TooLarge** |
| 33 | `md: codec error: key count 33 out of range; require 1 ≤ n ≤ 32` | | | |

The rcw journey's two wrappers together are 52 records and 4,363 bytes. Today `me seal` refuses them
(`me: 52 records; must be 1..=24 (2-of-3 multisig is 15)`, exit 2); with this FIX they seal as one payload (exit 0,
a 9,216-byte UF2).

The printed "2-of-3 multisig is 15" (M F2) no longer explains anything: a public 2-of-3 backup from today's md and
mk is 10 records. 15 is EPD vector F (three ms1, six mk1, six md1), which this FIX does not change.

## 2. Fix shape

**Why 1024.** The shortest record that classifies is 16 bytes (an md1 that is its 13-symbol checksum and no data;
fork codex32/mdmk.go). One 8191-byte section holds at most (8191 + 1) / (16 + 1) = 481 such records, two sections
at most 962. For fully decodable cards, the shortest md1 is 21 bytes. Allowing one LF between records gives
at most (8191 + 1) / (21 + 1) = 372 records per section and 744 across both sections
(`agent-reports/emu-seal-maxcount-walk-1213.md` in the coordinator repo).
1024 is the smallest power of two above 962. So the count cap never refuses a record set that is
valid and within the byte cap; it stays only as the guard on the pre-split scan and on the `AdmitSection`
preallocation (at most 1024 x 12 B of slice headers plus 1024 x 36 B of admitted records, about 48 KB, before
any record is classified). A section of up to 455 records that classify and group allocates more after that: on a
32-bit build about 100 KB is live at once when the public section's decode fails (no passphrase), and about 160 KB
while an authenticated encrypted section is labelled (measured with host Go, GOARCH=386; the TinyGo device figure
is not measured).
The byte cap is the one limit a holder can reach (31 keys or more), and its
refusal now names the remedy.

- **me** (`crates/me-cli`):
  - `src/seal/container.rs:10` `MAX_RECORDS` 24 -> 1024. The doc comment at :7-9 and the module comment at :1-3 drop
    "2-of-3 is 15" and `1..24` and say what bounds the cap (the 962 argument above, in the builder's words).
  - `src/seal/container.rs:31-34` `ContainerError::RecordCount` Display -> T-COUNT (§4).
  - `src/seal/mod.rs:155-157` `SealError::TooLarge` Display -> T-BYTES (§4).
  - Comments only: `src/seal/wire.rs:27-28` and `src/sysw/wire.rs:42-49` (the 8191 rationale, §3 row S1: a MNEMBLOB
    payload is never read through the NFC scan buffer, so "EPD's container really is scanned" is false);
    `src/seal/pubhash.rs:24` (`1..24`).
  - The three enforcement sites (`mod.rs:323`, `:550`, `:677`) use the constant and do not change.
- **fork** (`bg002h/seedhammer`):
  - `seal/wire.go:57` `MaxRecords` 24 -> 1024; its comment at :51-56 drops "a 2-of-3 is 15"; the `MaxSectionLen`
    comment at :39-44 gets the §3 S1 rationale.
  - `seal/open.go:259-262` `recordCountError` drops the clause `(a 2-of-3 multisig bundle is 15)` (T-FORK, §4);
    its comment at :252 quotes the amended §6.4 sentence (`max 1024`).
  - Comments only: `seal/container.go:15`, `seal/unlock_key.go:96`, `seal/pubhash.go:43`, `gui/unlock_flow.go:165`,
    `sysw/wire.go:62-63`, and the test comments the gate's stale-text check (E) names (`gui/seal_fixture_test.go:240`,
    `seal/unlock_key_test.go:301`, the tests of §6.2).
  - The device screen "This payload declares more records than the machine accepts." (gui/unlock_flow.go:74,
    gui/unlock_kdf.go:512) is unchanged; only a malformed or hostile blob can reach it now.
- **No version byte change.** The container's bytes are unchanged; only the bound moves. A firmware built before
  this FIX refuses a blob of 25 or more records with its existing too-many-records screen, not as tampering. The
  landing order (§8) keeps me from emitting such a blob before the fork accepts it.
- **Stale-text rule (gate section E).** After the build, these extended regexes match nothing in me
  `crates/**/*.rs` or in the fork's `*.go` files: `1\.\.=?24\b`, `max 24\b`, `2-of-3 (multisig )?(bundle )?is 15`,
  `MaxRecords is 24`, `cap of 24`, `24 public records`, `really is scanned`, `the cap is 8191\b`,
  `One below the device.s 8 KiB scan buffer`, `not 8192, because`, `the cap is \{MAX_SECTION_LEN\}`. On the bases
  they match 10 me lines and 19 fork lines (all listed above or in §6).

## 3. Spec delta (`design/SPEC_encrypted_payload_delivery.md` at 529d3e41)

Every "old" below is the exact current text (line numbers at 529d3e41); "new" replaces it exactly.

| row | where | old | new |
|---|---|---|---|
| S0 | after L8 (the "Amended 2026-11-22" paragraph), a new paragraph | — | `` **Amended 2026-12-13 by FIX_me_seal_record_cap (Brian 2026-12-13).** The record cap is 1024, not 24, for v1 and v2 payloads alike (§6.4, "Why `record_count <= 1024`"). The byte caps are unchanged. `` |
| S1 | §6.2 L594-598 | ``The `ct_len` and `pub_len` ceilings are 8191, not 8192, because `gui/scan.go:34` computes`` / `` `s.overflow = s.overflow \|\| s.n == len(s.buf)` against an `8*1024` buffer:`` / `overflow triggers when the buffer is exactly *full*. A payload of exactly 8192` / `bytes would pass every bound here, burn the full KDF, authenticate correctly,` / `and only then die in the classifier — a spec-legal blob that can never engrave.` | ``The `ct_len` and `pub_len` ceilings are 8191. The number comes from the NFC scan buffer (`gui/scan.go` flags overflow when its `8*1024` buffer is exactly *full*), but a MNEMBLOB payload never passes through that buffer: the device reads it from flash over XIP (`seal.XIPReader`, the only device `PayloadReader`) and classifies each record on its own. 8191 is kept as a conservative bound that every reader and writer already shares; it is not a scan limit (amended 2026-12-13, FIX_me_seal_record_cap).`` |
| S2 | §6.4 L786-787 | ``section and the encrypted section alike, and the `1..24` record cap is over the`` / `**total** across both.` | ``section and the encrypted section alike, and the `1..1024` record cap is over the`` / `**total** across both.` |
| S3 | §6.4 L855-857 | ``- **`1 <= record_count <= 24`**, counted across **both sections together**. See`` / `  below — derived from the widget actually used, and sized to admit real multisig` / ``  wallets. **Note this is NOT §6.6's `public_record_count`**, which counts the`` | ``- **`1 <= record_count <= 1024`**, counted across **both sections together**. See`` / `  below — set above the most records a byte-legal payload can hold, so that only the` / ``  byte cap refuses a real wallet. **Note this is NOT §6.6's `public_record_count`**, which counts the`` |
| S4 | §6.4 L868-870 | ``- Total still bounded by `ct_len <= 8191` (§6.2). A canonical six-record bip84`` / `  bundle is **472 bytes**; a 2-of-3 multisig bundle of 15 records is well under` / `  the ceiling.` | ``- Total still bounded by `ct_len <= 8191` (§6.2). A canonical six-record bip84`` / ``  bundle is **472 bytes**; a 30-key `tr` multisig backup (95 records) is 8,021`` / `  bytes and fits; a 31-key one (98 records, 8,280 bytes) does not.` |
| S5 | §6.4 L872 | ``**Count the `0x0A` separators and reject `record_count > 24` BEFORE splitting.**`` | ``**Count the `0x0A` separators and reject `record_count > 1024` BEFORE splitting.**`` |
| S6 | §6.4 L888 | ``#### Why `record_count <= 24`, and why it is not 7`` | ``#### Why `record_count <= 1024`, and why it is not 7 or 24`` |
| S7 | §6.4 L913-914 | ``24 admits 2-of-3 with headroom and stays far inside the `ct_len` ceiling. The`` / ``plate list MUST use the paged shape (`bundleReviewFlow`'s), not `ChoiceScreen`.`` | ``*Then 24 was too small* (amended 2026-12-13, FIX_me_seal_record_cap). The 24 that replaced 7 was sized for a 2-of-3 bundle and refused the next wallets up: this repository's own 7-key rcw journey wallet is 26 records, an 11-key `tr` wallet 35, a 30-key one 95, all far below the 8191-byte section. The cap is now 1024: the shortest record that classifies is 16 bytes (an `md1` that is its 13-symbol checksum), so one 8191-byte section holds at most 481 records and two sections at most 962, and 1024 is the smallest power of two above that. The count cap therefore never refuses a valid record set that fits the byte cap; it remains the bound on the pre-split scan below (at most 1024 slice headers). The byte cap is the limit a holder can reach, and its refusal names the remedy: seal the records as two or more payloads. The`` / ``plate list MUST use the paged shape (`bundleReviewFlow`'s), not `ChoiceScreen`.`` |
| S8 | §6.4 L918-919 | `**The device MUST distinguish "too many records (N, max 24)" from "payload` / `unreadable".**` | `**The device MUST distinguish "too many records (N, max 1024)" from "payload` / `unreadable".**` |
| S9 | §6.4, after the paragraph ending L923 "…that did not happen." | — | `With the cap at 1024, only a malformed or hostile blob reaches this refusal; the device keeps its screen text.` |
| S10 | §6.6 L978 | `` `1..24` cap, which is the total across both sections.** Vector D is exactly where`` | `` `1..1024` cap, which is the total across both sections.** Vector D is exactly where`` |
| S11 | L1264 | ``removed first, §6j J4), no empty record, `1..24` records naming the count and`` | ``removed first, §6j J4), no empty record, `1..1024` records naming the count and`` |
| S12 | L1566 | `cites that same 15-record bundle as the reason the cap is 24, so the two sections` | `then cited that same 15-record bundle as the reason the cap was 24, so the two sections` |
| S13 | L1832 | `  more than 24 records · a record over 512 bytes.` | `  more than 1024 records · a record over 512 bytes.` |
| S14 | L1916 | ``  `record_count > 24` and both reject, with the same reason. The *only*`` | ``  `record_count > 1024` and both reject, with the same reason. The *only*`` |
| S15 | §15 item 7, after L2245 "…not `ChoiceScreen`.", indented three spaces like the item | — | `` **Amended 2026-12-13 (FIX_me_seal_record_cap):** the cap is now 1024. 24 refused real wallets of 7 keys and more; §6.4 "Why `record_count <= 1024`" has the derivation. `` |
| S16 | §14 L2301 | ``…needs `iterations >= 600_000` (§14.2); `MaxRecords` 24 (both sections together, the titles`` | ``…needs `iterations >= 600_000` (§14.2); `MaxRecords` 1024 (both sections together, the titles`` |
| S17 | §14.3 L2380-2381 | `**Record budget.** The titles record is a record: it counts toward the 24 and must be at most 512 bytes. So a v2` / `` payload holds at most **23 seed records**, and its titles block (§14.4) at most **253 bytes** (5 for `text:`, 2 hex `` | ``**Record budget.** The titles record is a record: it counts toward `MaxRecords` and must be at most 512 bytes. A v2`` / ``payload from mr-sitting holds at most **23 seed records**, the writer's own budget (`RECORDS_MAX`, kept from when the cap was 24 and no longer derived from it), and its titles block (§14.4) at most **253 bytes** (5 for `text:`, 2 hex`` |
| S18 | §11.2 L1905 | `  25 records · a 513-byte record · a space-grouped record · a hyphenated` | `  1025 records · a 513-byte record · a space-grouped record · a hyphenated` |
| S19 | §11.2 L1946 | `- **Too many records is not "unreadable".** A 25-record bundle MUST report a` | `- **Too many records is not "unreadable".** A 1025-record bundle MUST report a` |

" / " separates the source lines of a cell; each quoted line is the whole source line, leading spaces included,
except S16, whose "…" stands for the unchanged start of L2301. In S1's old text `\|\|` is the markdown escape of
`||`. Everything else in the spec stays, including the "why not 7" history and table at L890-911, vector F's
15 records, and §15 item 7's heading.

## 4. Printed texts

| id | where | stream / exit | old | new |
|---|---|---|---|---|
| T-COUNT | me `ContainerError::RecordCount(n)` | `me: ` + text, stderr, exit 2 | `{n} records; must be 1..={MAX_RECORDS} (2-of-3 multisig is 15)` | ``{n} records; one payload holds at most {MAX_RECORDS}. Seal the records as two or more payloads (split the input file and run `me seal` on each part)`` |
| T-BYTES | me `SealError::TooLarge(n)` | `me: ` + text, stderr, exit 2 | `section is {n} bytes; the cap is {MAX_SECTION_LEN}` | ``section is {n} bytes; one payload holds at most {MAX_SECTION_LEN} bytes per section. Seal the records as two or more payloads (split the input file and run `me seal` on each part), or pack public md1/mk1 strings unsealed with `me sysw pack` `` |
| T-FORK | fork `recordCountError` | Go error (not a screen) | `%w: %d records (%d public + %d encrypted); the cap is %d across both sections (a 2-of-3 multisig bundle is 15)` | `%w: %d records (%d public + %d encrypted); the cap is %d across both sections` |

T-BYTES ends at `` `me sysw pack` `` (the backticks are printed). T-COUNT and T-BYTES are holder-visible and go to
`design/WORDING_REVIEW.md` (direct-push record). Rendered: T-COUNT for 1025 is
``1025 records; one payload holds at most 1024. Seal the records as two or more payloads (split the input file and run `me seal` on each part)``;
T-FORK for (1025, 5, 1020) is `seal: too many records: 1025 records (5 public + 1020 encrypted); the cap is 1024 across both sections`.
Through the CLI, T-COUNT is reached only by more than 1024 records, which are always over the byte cap too;
T-BYTES is what a holder sees for 31 keys or more.

## 5. RED rows (run 2026-12-13; RED = the bases with the new tests added, GREEN = with the architect's diffs)

Fixtures (new, `crates/me-cli/testdata/`, byte-for-byte copies of /scratch/cache/arch-sealcap-1213/fixtures/;
public test xpubs only): `arch-rcw-tr-26.txt` (26 lines, 2,181 B + LF, sha256 `3029f296…a8aa`, identical to the rcw
journey's `out/rcw/tr/backup-strings.txt`), `arch-tr-30key.txt` (95 lines, 8,021 B + LF, `1b10a9e1…8e0f`,
`measure.sh tr 30 2`), `arch-tr-31key.txt` (98 lines, 8,280 B + LF, `4b291672…98e5`, `measure.sh tr 31 2`).

**me library rows** (`cargo nextest run --locked -p mnemonic-engrave --lib -E 'test(/<name>/)'`):

| row = test | expected after the FIX | measured on the base |
|---|---|---|
| `arch_seven_key_rcw_wrapper_seals` | `seal` of the 26 records is `Ok` | panics `Some(Container(RecordCount(26)))` — RED |
| `arch_thirty_key_wallet_seals` | `seal` of the 95 records is `Ok` | panics `Some(Container(RecordCount(95)))` — RED |
| `arch_thirty_one_keys_hit_the_byte_cap_with_a_remedy` | `Err(SealError::TooLarge(8280))`; text contains `8280 bytes` and `two or more` | panics `Container(RecordCount(98))` — RED |
| `arch_count_cap_is_above_any_byte_legal_payload` | 481 per section; 962 < `MAX_RECORDS` | panics `24` — RED |
| `record_count_refusal_text_is_exact` | `RecordCount(1025).to_string()` == T-COUNT rendered for 1025 | left `"1025 records; must be 1..=24 (2-of-3 multisig is 15)"` — RED |
| `too_large_refusal_text_is_exact` | `TooLarge(8280).to_string()` == T-BYTES rendered for 8280 | left `"section is 8280 bytes; the cap is 8191"` — RED |
| `rv_record_cap_spans_both_sections` (changed, §6.1) | writer: `TooLarge(_)`; reader: `RecordCount(MAX_RECORDS + 1)` | panics `Container(RecordCount(25))` — RED |
| `refuses_bad_record_counts` (changed) | passes | passes (uses the constant) |
| `refuses_more_than_max_records_in_one_section` (replaces) | passes | passes (uses the constant) |

**me CLI rows** (`bash scripts/fix-me-seal-record-cap-gate.sh --cli`; `me seal --in <fixture> --out <f>.uf2
--iterations 100000`):

| row | fixture | expected after the FIX | measured on the base |
|---|---|---|---|
| C1 | arch-rcw-tr-26 | exit 0, UF2 written (4,608 B) | exit 2, `me: 26 records; must be 1..=24 (2-of-3 multisig is 15)` — RED |
| C2 | arch-tr-30key | exit 0, UF2 written (16,384 B) | exit 2, `me: 95 records; must be 1..=24 (2-of-3 multisig is 15)` — RED |
| C3 | arch-tr-31key | exit 2, stderr line `me: ` + T-BYTES for 8280 | exit 2, `me: 98 records; must be 1..=24 (2-of-3 multisig is 15)` — RED |

**fork rows** (`bash scripts/fix-me-seal-record-cap-gate.sh --fork`, Go 1.26.7):

| row = test | expected after the FIX | measured on the base |
|---|---|---|
| `TestCountCapIsAboveAnyByteLegalPayload` (seal, new) | passes | `MaxRecords = 24; a byte-legal payload can hold 962 classifiable records` — RED |
| `TestTotalRecordCapSpansBothSections` (seal, changed) | 25 valid records open; `MaxRecords + 1` refused with `ErrTooManyRecords`, message names 1025 and 1024 | `25 valid records across both sections is legal: seal: too many records: 25 records (20 public + 5 encrypted); the cap is 24 across both sections (a 2-of-3 multisig bundle is 15)` — RED |
| `TestRecordCountErrorNamesCountAndCap` (seal, new) | `recordCountError(1025, 5, 1020).Error()` == T-FORK rendered | `got "seal: too many records: 1025 records (5 public + 1020 encrypted); the cap is 24 across both sections (a 2-of-3 multisig bundle is 15)"` — RED |
| `TestRejectsMoreThanMaxRecords` (renamed) | passes | passes |
| `TestTotalCapAtExactlyMaxRecordsIsNotRefusedByCount` (seal, new) | exactly `MaxRecords` records across both sections is not refused with `ErrTooManyRecords` (it fails later, in admission) | passes on the base too; RED only by planting `total >= MaxRecords` at `seal/unlock_key.go:99`: `exactly 1024 records is at the cap, not past it: seal: too many records: 1024 records (20 public + 1004 encrypted); the cap is 1024 across both sections` |
| `TestUnlockTooManyRecordsIsNotReportedAsAWrongPassphrase`, `TestUnlockFlowWipesOnTheCtxDoneAndErrorExits`, `TestPlateLabelFitsThePanel`, `TestUnlockHashAndRetryBodiesWorstCase` (gui, changed) | pass | pass (they derive their counts from `MaxRecords`) |

GREEN, measured on scratch copies with the architect's diffs, the three rows above, and the rename: the gate's
A, B and F all `ok`; nextest `1171 tests run: 1171 passed, 2 skipped`; `go test ./seal/ ./sysw/` ok; D (doc-tests,
fmt, both clippy runs on 1.85.0, code-docs-check) ok. E is RED on that copy (the comment edits of §2 were not
drafted here): it lists 17 fork lines and 5 me lines, and is the builder's to clear. `TestPlateLabelFitsThePanel` logs
`"mk1 32/32 | 32/32"` 134 px and `"md1 481/481 | 64/64"` 155 px of 464 px.

## 6. Tests

### 6.1 me (`crates/me-cli`)

Changed (the three existing count tests):
- `src/seal/container.rs` `refuses_bad_record_counts` (:144-158): 25 and 24 become `MAX_RECORDS + 1` and
  `MAX_RECORDS`; the message "24 is legal — a 2-of-3 bundle is 15 records" becomes `"{MAX_RECORDS} is legal"`.
- `src/seal/mod.rs` `refuses_more_than_24_records_across_both_sections` (:1605-1626) is replaced by
  `refuses_more_than_max_records_in_one_section`: `MAX_RECORDS + 1` copies of one bip84 ms1 record, all secret,
  no public; asserts `Err(SealError::Container(RecordCount(m))) if m == MAX_RECORDS + 1`. (The reader's cross-section
  total stays covered by `rv_record_cap_spans_both_sections`. The writer's two total checks, `mod.rs:323` and `:677`,
  are unreachable guards with no test: more than 1024 records of at least 16 B each exceed the byte cap of one of the
  two sections, so `TooLarge` is returned first. They stay in place as defence in depth.)
- `src/seal/v2_tests.rs` `rv_record_cap_spans_both_sections` (:1251-1297): five public plus `MAX_RECORDS - 4` secret
  A16 records; the writer now refuses with `SealError::TooLarge(_)`; the reader is fed a raw blob of the five
  public plus `MAX_RECORDS - 4` secret records of `"x"` and refuses with `RecordCount(MAX_RECORDS + 1)`.

New, in `src/seal/mod.rs` `mod tests` (the first four exactly as fix-me.diff, with its helper `arch_lines`, then
`cargo fmt`, which rewraps the bodies of those arch tests):
`arch_seven_key_rcw_wrapper_seals`, `arch_thirty_key_wallet_seals`,
`arch_thirty_one_keys_hit_the_byte_cap_with_a_remedy`, `arch_count_cap_is_above_any_byte_legal_payload`,
`record_count_refusal_text_is_exact`, `too_large_refusal_text_is_exact` (each `assert_eq!` on the whole rendered
string of §4).

### 6.2 fork

Changed:
- `seal/container_test.go` `TestRejectsMoreThan24Records` (:68-88) is renamed `TestRejectsMoreThanMaxRecords`; its
  message `"%d records is legal (a 2-of-3 bundle is 15): n=%d err=%v"` becomes `"%d records is legal: n=%d err=%v"`.
  The logic already uses `MaxRecords`.
- `seal/open_test.go` `TestTotalRecordCapSpansBothSections` (:246-296): as fix-sh.diff (25 valid records open;
  `MaxRecords - len(public) + 1` records of `"x"` are refused; the message names `MaxRecords + 1` and `MaxRecords`).
  Its comment "the old cap of 24 refused it" is reworded without the number (E matches it).
- `gui/unlock_kdf_test.go` `TestUnlockTooManyRecordsIsNotReportedAsAWrongPassphrase` (:731-737) and
  `gui/unlock_wipe_test.go` `TestUnlockFlowWipesOnTheCtxDoneAndErrorExits` (:293-296): 20 encrypted records become
  `seal.MaxRecords - len(d.Public) + 1`; their "5 + 20 = 25" comments are reworded.
- `gui/unlock_platelist_test.go` `TestPlateLabelFitsThePanel` (:56-75): adds the labels `"mk1 32/32 | 32/32"` and
  `"md1 481/481 | 64/64"`; the comment "MaxRecords is 24" is reworded.
- `gui/s6b_p7_modal_fit_sweep_test.go` `TestUnlockHashAndRetryBodiesWorstCase` (:387-394): `make(…, 24)` becomes
  `make(…, seal.MaxRecords)`; the two labels "24 public records" become "MaxRecords public records".

New: `seal/container_test.go` `TestCountCapIsAboveAnyByteLegalPayload` (as fix-sh.diff);
`seal/open_test.go` `TestRecordCountErrorNamesCountAndCap` (compares the whole string of T-FORK for (1025, 5, 1020)).

## 7. The rcw journey (me `design/journeys/`)

`transcript_rcw.sh` section 13 gates on the refusal (L390-391: `fatal "sealing all 46 records SUCCEEDED -- the
24-record cap this section documents is gone, rewrite it"`), so this FIX must rewrite it:

- L383-386 (the heredoc paragraph from `IT IS SEALED PER WRAPPER` to `it took all 46.`) is replaced by these two
  lines, verbatim (the heredoc is `<<'TXT'`, so the backticks are plain and print as written):

  ```
  BOTH WRAPPERS SEAL AS ONE PAYLOAD. `me seal` holds up to 1024 records and 8191 bytes per section; the two
  bundles together are far inside both, and it takes the same set the unsealed `sysw pack` above took.
  ```

- L389-403 (the refused run, `Refused, as documented. Now per wrapper:` and the per-wrapper loop) are replaced by
  `rm -f "$OUT/sealed-both.uf2"`, then one `run "$ME" seal --in "$OUT/payload-strings.txt" --out "$OUT/sealed-both.uf2" --iterations 100000` (not
  `runcap`: `me seal` writes nothing to stdout, so `runcap` would print `CAPTURE FAILED` and `[exit 1]` for a seal
  that succeeded), then `[ -s "$OUT/sealed-both.uf2" ] || fatal "sealing both wrappers produced no UF2"`, then
  `echo "   records: $(grep -c . "$OUT/payload-strings.txt")   sealed UF2: $(wc -c < "$OUT/sealed-both.uf2") bytes"`.
- `build_pdf_rcw.py` L400 heading `The sealed route, and the limit it has` becomes `The sealed route`; the warn
  and note boxes at L403-410 are replaced by one note: `<div class="note"><code>me seal</code> sealed both bundles
  as one payload. It holds up to 1024 records and 8191 bytes per section, and this wallet is far inside both; the
  unsealed <code>sysw pack</code> took the same set.</div>`. The `must_show="sealed UF2"` guard stays.
- `transcript_rcw.sh` lines 13-16 become overridable, as `derive-rcw-keys.sh:38` already is:
  `MS="${MS:-$C/mnemonic-secret/target/release/ms}"`, `MD="${MD:-$C/descriptor-mnemonic/target/debug/md}"`,
  `MK="${MK:-$C/mnemonic-key/target/debug/mk}"`, `ME="${ME:-$C/mnemonic-engrave/target/debug/me}"`.
- `transcript_rcw.txt` and the PDF `SeedHammer-II-reasonably-complex-wallet-journey.pdf` are NOT rebuilt in this FIX.
  FOLLOWUPS `me-journey-rcw-seal-regen` owns that: a full run needs the me-preview sidecar
  (`scripts/build-preview.sh`) and the emulator walk (`capture_rcw.py --wrapper wsh --route seating`), and the
  committed transcript already predates today's mk (it shows 23 strings per wrapper and 46 in all; the tools now give
  26 and 52). Never redirect onto `transcript_rcw.txt`: a failed run would truncate the committed file.
- The builder checks section 13 alone, from the worktree root, after `cargo build --locked -p mnemonic-engrave --bin
  me`:

  ```
  (cd design/journeys && MS="$HOME/.cargo/bin/ms" ME="$(git rev-parse --show-toplevel)/target/debug/me" bash transcript_rcw.sh > "$TMPDIR/rcw.txt"); awk '/^=== 13\./,/^=== 14\./' "$TMPDIR/rcw.txt" | grep -E '^FATAL|^\[exit|records: 52   sealed UF2: 9216 bytes|CAPTURE'
  ```

  It must print exactly `[exit 0]` and `   records: 52   sealed UF2: 9216 bytes`: no `CAPTURE FAILED`, and no `FATAL`
  line in section 13. (The whole script still exits 1 on three FATALs that belong to the unrebuilt parts: the
  me-preview plates for `tr` and `wsh`, and the BSMS canary.)

## 8. Landing order

1. Fork PR (base fork main): §2 fork code, §6.2 tests, comments. Its own CI green, whole-diff review, merge. Also
   gate it from the me FIX branch with `FORK=<fork worktree> bash scripts/fix-me-seal-record-cap-gate.sh --fork`
   (without `FORK` the gate tests the pinned base `third_party/seedhammer`); E's fork half must be clean.
2. me PR (base me master, after step 1 merges): §2 me code, the three fixtures, §6.1 tests, §3 spec delta, §7
   journey, the CHANGELOG entry (§9), and the submodule bump of `third_party/seedhammer` to the merged fork
   commit. `bash scripts/fix-me-seal-record-cap-gate.sh` exits 0 on its head (A, B, F, E, D).
   Merging the fork first means me never emits a blob the pinned device refuses.
   After the §3 delta, this must print nothing (gate E runs it; on the base it prints 14 lines):

   ```
   grep -nE '\b25(-record| records)\b|record_count (<=|>) 24\b|1\.\.=?24\b|max 24\b|more than 24 records|cap is 24\b|toward the 24\b|`MaxRecords` 24\b' design/SPEC_encrypted_payload_delivery.md
   ```

## 9. CHANGELOG (`crates/me-cli/CHANGELOG.md`, `## [Unreleased]` -> `### Changed`, after the existing bullet)

> \- \*\*\`me seal\` accepts up to 1024 records\*\* (it accepted 24; Brian 2026-12-13). A 7-key wallet backup (26 records)
> was refused although its section was a quarter of the 8191-byte cap; the byte caps (8191 per section, 512 per
> record) are unchanged and are now the limit a wallet can reach. Both refusals name the remedy: seal the records as
> two or more payloads. The device firmware accepts the same count. Exit codes are unchanged.

(The bullet is quoted with markdown escapes; the CHANGELOG line starts ``- **`me seal` accepts`` and continues
with two-space indents, as the existing bullets do.)

## 10. Build impact

- Fork: `seal/wire.go`, `seal/open.go`, comment lines in `seal/container.go`, `seal/unlock_key.go`,
  `seal/pubhash.go`, `gui/unlock_flow.go`, `sysw/wire.go`; tests `seal/container_test.go`, `seal/open_test.go`,
  `seal/unlock_key_test.go` (comment), `gui/unlock_kdf_test.go`, `gui/unlock_wipe_test.go`,
  `gui/unlock_platelist_test.go`, `gui/s6b_p7_modal_fit_sweep_test.go`, `gui/seal_fixture_test.go` (comment).
  Firmware size: one constant changes; the pre-split and `AdmitSection` allocations can reach about 48 KB on a
  hostile blob before classification, and the whole open path about 100 KB with no passphrase and about 160 KB on
  an authenticated blob (32-bit host Go; were a few KB at 24).
- me: `crates/me-cli/src/seal/{container.rs,mod.rs,v2_tests.rs,wire.rs,pubhash.rs}`, `crates/me-cli/src/sysw/wire.rs`,
  `crates/me-cli/testdata/arch-{rcw-tr-26,tr-30key,tr-31key}.txt` (new), `crates/me-cli/CHANGELOG.md`,
  `design/SPEC_encrypted_payload_delivery.md`, `design/journeys/{transcript_rcw.sh,build_pdf_rcw.py}` (the
  transcript and the PDF are not rebuilt, §7),
  `third_party/seedhammer` (pin).
- Not touched: mr (blob.rs `RECORDS_MAX` 23 binds first), md, mk, ms, the toolkit manual, `.github/`.
- After merge (direct-push records): WORDING_REVIEW rows for T-COUNT and T-BYTES; the FOLLOWUPS lines the
  author report lists.

## 11. Points this document decides that the ruling and the architect report do not literally state (R0 confirms)

1. Three exact-text rows (`record_count_refusal_text_is_exact`, `too_large_refusal_text_is_exact`,
   `TestRecordCountErrorNamesCountAndCap`) are added; the architect's rows check only fragments.
2. The fork test `TestRejectsMoreThan24Records` is renamed `TestRejectsMoreThanMaxRecords`.
3. The architect's `arch_` test names and fixture names are kept as written in fix-me.diff.
4. No version byte change (§2).
5. The spec wording of S0-S19, the journey text of §7 and the CHANGELOG entry of §9.
6. §6.2's 8191 rationale (M F3) is corrected in this FIX (spec S1 and the comments of §2), not left for later.
7. The rcw transcript and PDF are not regenerated here (coordinator ruling 2026-12-13); FOLLOWUPS
   `me-journey-rcw-seal-regen` owns it. Section 13 is checked alone (§7).
