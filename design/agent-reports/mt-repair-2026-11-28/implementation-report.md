# mt repair — implementation report

Plan: `PLAN_mt_repair.md` revision 3. Branch `claude/project-thread-ddw4xm` in each of the three repos. Nothing was pushed and no PRs were opened.

## Commits

| Repo | Commit | Subject |
|---|---|---|
| mnemonic-engrave (from `origin/claude/project-thread-o57s2k`) | `3b5498f` | design: mt repair (Brian's ruling 2026-11-28) |
| mnemonic-transaction (from `origin/claude/project-thread-o57s2k`) | `3942e80` | design: SPEC_mt copy -- mt repair (decision 1f), passage by passage |
| | `395a66a` | test(mt repair): RED rows for SPEC_mt decision 1f |
| | `1dc97cb` | feat(mt repair): GREEN for SPEC_mt decision 1f |
| mnemonic-toolkit (from `origin/claude/project-thread-prs8y7`, now at 7dbf8fb) | `c17fd7a` | manual: mt repair (SPEC_mt decision 1f, Brian's ruling 2026-11-28) |

### mnemonic-engrave `3b5498f`

- **`SPEC_mt_v0_1.md`**:
  - Decision 1 now lists `repair`.
  - §1.1 has a new "`repair` prints the corrected strings" paragraph. The diffing refusal is unaffected.
  - New **decision 1f**. It covers:
    - the surface, input and output;
    - the layout flags, with elision by chunk number;
    - the flags `repair` does not take;
    - the bearer rules;
    - the shapes table (R0, then R1–R10);
    - the partial-length rule with cases (a), (b) and (c);
    - the padding rule;
    - what repair does not prove, and KEEP THE DAMAGED PLATES;
    - the normative notice wording;
    - verb ownership, pending confirmation.
  - §10.10 tables: the verbs row, the `qr` quote, and the `group-size`, `separator` and `elide-prefix` rows now cover repair. New `--out` and `--allow-world-readable` rows. The exit text records repair's exception.
  - §8.2h now reads "on `encode` and `repair` alone". §8.2i now covers repair's `--out`.
- **`SPEC_constellation_exit_codes.md`**:
  - The decision 6 shapes now include mt, with a bullet on how mt deviates.
  - Ruling 3 now includes mt.
  - §7d: on a partial repair, 16 or 0 means nothing was checked against the transaction.
- **`SPEC_constellation_cli_uniformity.md`**:
  - §5b mt row: `repair` (added 2026-11-28).
  - §5c: the repair row now includes mt, which keeps the verb until `mnemonic repair` takes mt1 (pending confirmation).
  - The D26 sentence is updated.
- **`FOLLOWUPS.md`**: two new entries, `[mt-repair-build]` and `[mt-repair-verify-satisfaction-check]` (that one is M7, plan §7).

### mnemonic-transaction

- **`3942e80`**: the engrave SPEC_mt diff applied passage by passage. One hunk (§8.2i) drifted and was applied by hand; its +/- lines match engrave's. This is **not a resync**, and the commit message says so.
- **`395a66a` (RED)**:
  - `crates/mt-cli/tests/repair.rs` (33 tests).
  - `crates/mt-codec/tests/partial.rs` (12 tests).
  - The existing verb loops now include `repair`: `exit_codes.rs` (including a `--help` exit-status row), `decode_verify.rs`, `bughunt.rs`, `declined_crate_items.rs`, `refusals.rs` and `history_purge.rs`.
  - `refusals.toml` has 7 new rows.
  - `check-refusal-coverage.sh` EXEMPT gains `repair_r5_partial_lengths_no_encoder_writes_are_2`. That refusal is held in the codec.
- **`1dc97cb` (GREEN)**:
  - **mt-codec**:
    - New `pipeline::decode_partial` and `PartialSet`, which provides `is_complete`, `missing` and `bytes`. They share helpers with `decode`: `read_all`, `group`, `complete_length_check` and `reassemble`. The partial length check (cases a, b and c) runs only in `decode_partial`.
    - New `Error::PartialChunkLength`.
    - `DecodedChunk` is now `#[non_exhaustive]` and holds a private `symbols` field. New accessors: `symbols()`, `corrected_string()`, `canonical_string()` and `is_canonical()`.
    - `decode` still raises its early MissingChunk before the shared grouping.
  - **mt-cli**:
    - New verb `Command::Repair`.
    - `validate::VERBS` now has 5 entries.
    - `world_readable_stdout_guard` now takes the verb.
    - `render` elides by a per-chunk mask.
    - New `separator_guard`, `set_notices`, `write_out_file`, `partial_unreadable_guard`, `padding_guard` and `repair_notice`.
    - The `--bitcoin-cli`/`--offline` block in main is limited to the four verbs that define those flags.
  - **Docs**:
    - README: "The five verbs", plus the repair paragraph.
    - CHANGELOG Unreleased: mt-cli Added `repair`. mt-codec has a BREAKING entry on the 0.X axis (the next release is 0.3.0). me-cli pins mt-codec at `eec7910` and is unaffected.
    - A note in CLI-Consistency-2026-11-25.md.
    - The `encode --out` doc comment now reads "On `encode` and `repair` alone".
  - **`scripts/journeys.sh`**: journey C has a new `mt repair < mistyped.txt` step. It asserts exit 16, the notice lines (CORRECTED, not verified; KEEP the damaged plates; the input-position map), and that stdout equals the set as `encode` wrote it.

### mnemonic-toolkit `c17fd7a`

- **`47-mt.md`**:
  - Lines 9–13 now say "Five verbs" and drop the "no repair" claim.
  - New `## mt repair` section, following the verify section's layout:
    - synopsis and flags table, quoting `-h`;
    - the flags it does not take (64) and the pre-read output-channel checks;
    - its own exit-code table, with the shared scheme's codes and the `rc & ~16` idiom;
    - a danger box with the keep-the-plates warning;
    - a worked example from the public `even` vector.
- **`51-format-decision.md`**:
  - mt row: `repair` moves "once `mnemonic repair` accepts `mt1`".
  - The repair paragraph now names `mt repair` and lists it among the verbs to be removed.
- **`cli-subcommands.list`**: new `mt repair` line.

## Plan rows and their tests

All tests below are in `crates/mt-cli/tests/repair.rs` unless another file is named.

**R0 — the output channel is checked before any input is read**

| Check | Exit | Test |
|---|---|---|
| Bearer material on argv | 8 | `repair_r0_argv_material_is_refused_naming_mt_repair` |
| `--out` is the input file | 8 | `repair_r0_output_onto_its_own_input_is_refused` |
| Separator mt cannot read back | 64 | `repair_r0_a_separator_mt_cannot_read_back_is_usage` |
| World-readable stdout | 8 | `repair_r0_world_readable_stdout_is_refused_naming_repair` |

**R1 — corrected complete set, exit 16**
- `repair_r1_corrected_complete_set_prints_canonical_strings_at_16`
- `repair_r1_map_names_the_input_place_of_a_shuffled_set`
- `repair_r1_damaged_duplicate_only_is_16_with_its_own_lines`

**R2 — clean complete set, exit 0**
- `repair_r2_clean_complete_set_exits_0`
- `repair_r2_reads_input_as_verify_does`
- `repair_r2_clean_notice_names_what_was_handled`

**R3 — 2, never 18**
- `repair_r3_content_id_failure_after_correction_is_2_not_18`
- `repair_r3_a_complete_set_that_is_no_transaction_is_2`

**R4 — partial sets**
- `repair_r4_clean_partial_set_leads_with_partial_and_exits_0`
- `repair_r4_partial_correction_outside_the_header_is_unconfirmed`
- `repair_r4_partial_correction_in_the_header_says_so`
- `repair_r4_the_final_chunk_alone_is_a_partial_set`
- `repair_r4_duplicates_in_a_partial_set`

**R5 — invalid sets, exit 2**
- `repair_r5_mixed_sets_are_2`
- `repair_r5_partial_lengths_no_encoder_writes_are_2`
- `refuses_a_string_whose_padding_does_not_round_trip`

**R6 — unreadable strings in a set that is complete without them**
- `repair_r6_an_unreadable_spare_keeps_the_sets_code`
- `repair_r6_a_chunk_number_beyond_the_count_is_unreadable`

**R7 — unreadable string in a partial set**
- `repair_r7_an_unreadable_string_in_a_partial_set_is_2`

**R8 — input that is no set**
- `repair_r8_input_that_is_no_set_is_2`

**R9 — write failures add 32**
- `repair_r9_a_failed_stdout_write_adds_io`
- `repair_r9_a_failed_out_write_adds_io`

**R10 — flags repair does not take**
- `repair_r10_flags_repair_does_not_take_are_usage`

**Output and layout**
- `--out` is 0600 and overwrites: `repair_out_writes_0600_and_overwrites`
- Layout matches `mt encode`: `repair_layout_flags_match_mt_encode`
- Elision by chunk number:
  - `repair_reads_an_elided_drawer_and_prints_it_elided`
  - `repair_partial_set_without_chunk_1_elides_every_line`

**Round trip and help**
- Every vector under up to 4 substitutions: `repair_round_trips_every_vector_under_up_to_4_substitutions` (seeded xorshift, 12 trials per vector).
- Help text:
  - `repair_help_says_corrected_not_verified`
  - the repair row in `each_verb_help_states_its_bits` (`exit_codes.rs`)

**Codec (M1–M4)** — tests in `mt-codec/tests/partial.rs`

The three partial-length cases with count = 2:
- `partial_count_2_with_only_chunk_1`
- `partial_count_2_with_only_chunk_2`
- `partial_with_non_final_and_final_chunks`
- `partial_non_final_chunks_must_agree_on_their_length`

The shared grouping:
- `partial_keeps_decodes_duplicate_rule`
- `partial_refuses_mixed_sets_as_decode_does`
- `partial_keeps_unreadable_strings_for_the_caller`

A complete set is the same as `decode`, and `decode` keeps its refusal order:
- `partial_on_a_complete_set_is_decode`
- `decode_keeps_its_refusal_order`

Canonical strings:
- `a_clean_strings_corrected_and_canonical_forms_are_itself`
- `a_corrected_string_is_the_original`
- `non_zero_padding_is_not_canonical`

**Notices (plan §4, normative wording in decision 1f)**

| Notice | Tests |
|---|---|
| CORRECTED (complete set) | r1 tests |
| no correction applied, plus what was handled | r2 tests |
| PARTIAL / UNCHECKED, with the per-string map | r4 tests |
| "String p was corrected: … unconfirmed" | r4 outside-header test |
| "A correction in string p landed in its header." | r4 header test |
| Duplicate-only lines (singular and plural) | `repair_r1_damaged_duplicate_only_is_16_with_its_own_lines`, `repair_r4_duplicates_in_a_partial_set` |
| Set-notices wording for repair ("re-cut it from the string mt printed for its chunk.") | r1 duplicate test |

**refusals.toml: 7 new rows**

| Spec | Check | Exit |
|---|---|---|
| §8.2f | `command_line_guard` | REFUSED |
| §8.2i | `same_file_guard` | REFUSED |
| §8.2h | `world_readable_stdout_guard` | REFUSED |
| §1.1e | `separator_guard` | USAGE |
| §1.1 | `content_id_guard` | INVALID |
| §1.1 | `partial_unreadable_guard` | INVALID |
| §1.1 | `padding_guard` | INVALID |

## Gates (mnemonic-transaction at `1dc97cb`; one run each, captured to files)

| Gate | Result |
|---|---|
| `cargo nextest run --locked` | 668 tests run: 668 passed, 0 skipped |
| `cargo test --locked --doc` | ok, 0 doctests |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| `bash scripts/check-refusal-coverage.sh` | "103 refusal tests over 19 ruled refusals, each with a test that exists and a check that resolves" |
| `scripts/journeys.sh` (runs offline) | rc 0, "journeys: A, B (both forms) and C all pass on what the operator SEES" |
| `scripts/mutate-refusals.sh` (extra; run on a throwaway clone) | "all 103 refusal tests go red when their check is removed", rc 0. This covers all 7 new repair rows. |

**Toolkit manual lint** (`docs/manual/tests/lint.sh`, run directly)
- Run with `MT_BIN=/home/user/mnemonic-transaction/target/debug/mt`. `MNEMONIC_BIN`, `MD_BIN`, `MS_BIN` and `MK_BIN` were stubbed because those CLIs were not built, so every failure on their lines is a stub artefact.
- markdownlint, cspell and lychee are not installed, so those steps were skipped.
- mt flag-coverage: `mt repair` passes. The only mt failures are four **pre-existing** ones: `--offline` is undocumented for encode, decode, verify and inspect. mt commit `9c85c94` added the flag before this work and the manual was never updated. I left them as unrelated.

**`make anchor-check`** (pandoc HTML build)
- `#mt-repair` resolves: one `id`, three `href`s.
- The check fails only on 9 "baseline shrunk" slugs. None is related to mt, so they are pre-existing or come from the local pandoc version.

## Deviations and decisions (safer behaviour chosen where the plan was open)

- **Where the padding check lives.** The CLI's `padding_guard` does the check, through the codec accessors. That gives `mutate-refusals.sh` a symbol to neuter. `decode_partial` itself does not refuse on padding.
- **Partial-length refusals** are codec errors, routed through `explain_failure`. Their test is EXEMPT in check-refusal-coverage because the codec holds the refusal.
- **R7** refuses through `explain_failure` with a MissingChunk naming the first missing chunk. It exits 2 and prints nothing.
- **World-readable stdout** is checked before any input is read, and only when stdout is a redirected file, not a terminal. A character device such as `/dev/null` is exempt, as for encode. This is stricter than verify (8, with nothing read).
- **R0 separator** exits 64, matching `encode`'s class.
- **The map.** The partial-set map lists every printed chunk in chunk order. The complete-set map lists corrected chunks only. A duplicate-only notice names chunks, not input positions, because the Duplicate struct is unchanged.
- **`redirected_output_warning`** gets no verb parameter, because its text names no verb.
- **Pending ownership.** Spec, README and manual say repair stays in mt "until `mnemonic repair` accepts `mt1`", pending confirmation. The exit code is written as 16.
- **Engrave journey docs.** JOURNEY_WALK and ACCEPTANCE are unchanged in engrave, because neither walks journey C. The mt `journeys.sh` step was added.
- **Cross-references.** In engrave's specs, cross-references to other specs are written as "section 5b/6b/7d" to satisfy `spec-structure-check`. Its other failures equal the base counts.
- **Architecture README.** In the toolkit, `docs/architecture/README.md:138` names no tool (its row is "repair first" → toolkit), so it was left unchanged.
- **Toolkit exit-code table.** The manual's chapter-level exit-code table still describes mt 0.2.0. The repair section carries its own table in the shared scheme, and the text says so.

## Pre-existing failures and environment

- **mt baseline:** 6 `history_purge` tests failed because zsh and fish were missing. I installed both with apt and the tests now pass; no code changed.
- **Engrave:** `followups-status.sh` reports an F-714 failure that predates this work.
- **Tooling:** `cargo-nextest` was not installed, and the binary download returned 403. I built it with `cargo install --locked` and removed the scratch build directory afterwards.

## Undone

- No PRs and no push, as instructed.
- The plan §8 whole-diff Opus review per PR is still to run.
- The toolkit manual's `--offline` gap for mt's other verbs is pre-existing and was not fixed.
- M7 (`satisfaction_guard` in repair and verify) and adding mt to mnemonic-gui are out of scope; M7 is filed in FOLLOWUPS.

## Fold (review-diff-r1-opus.md: 0 Critical, 1 Important, 9 Minor)

### Bases

| Repo | Base | Result |
|---|---|---|
| mnemonic-engrave | `origin/claude/project-thread-o57s2k` | unchanged (92a21d7) |
| mnemonic-transaction | `origin/claude/project-thread-o57s2k` | unchanged (b1d07a7) |
| mnemonic-toolkit | `origin/claude/project-thread-prs8y7` | moved to `a8a621f` (manual-gui only) |

The toolkit rebase was clean. The manual commit `c17fd7a` is now **`be420d6`**.

### Fold commits (spec first, then code)

| Repo | Commit | Subject |
|---|---|---|
| mnemonic-engrave | `f7d3cbe` | fold: mt repair spec, whole-diff review r1 (I1, M2, M3) |
| mnemonic-transaction | `5109adb` | fold: SPEC_mt copy -- review r1 (I1, M2, M3), from mnemonic-engrave f7d3cbe |
| | `b747ce7` | fold: mt repair, whole-diff review r1 (I1, M1, M4, M7, M8, M9) |
| mnemonic-toolkit | `bd6708d` | fold: manual mt repair, whole-diff review r1 (I1, M5, M6) |

The mt spec-copy commit is engrave's diff, which applied cleanly to mt's copy. mt has no copy of the exit-code spec, so M2's second half exists only in engrave.

### Findings

**I1 — bearer warning**
- `blocks::redirected_output_warning` takes a `Writer` (`Encode` or `Repair`).
- Under repair, the last paragraph reads: "If it landed in a FILE, keep it with the damaged plates: it is the record of what mt corrected. Destroy it only once the plates are re-cut and this transaction has confirmed: `shred -u` …". It never says "cut and verified". encode's text is unchanged.
- Decision 1f's stderr list now names the warning and its repair paragraph, in both spec copies. The manual describes it too.
- Tests:
  - `repair_bearer_warning_never_says_cut_and_verified`: clean, corrected and partial sets, each on stdout and with `--out`.
  - `encode_bearer_warning_still_says_cut_and_verified`.

**Minor findings**

| Finding | What changed |
|---|---|
| M1 | `validate::VERBS` moved above `utf8_argv_guard`'s doc comment. |
| M2 | A malformed chunk header (an unknown version, or an index out of range) is unreadable, clean or corrected. SPEC_mt R6 says so, and the exit-code spec's mt bullet now says "four rows that cannot occur", naming them. |
| M3 | The spec says the duplicate-only lines replace the second to fourth lines. |
| M4 | `journeys.sh` compares repair's stdout with `cmp -s` byte for byte (no `tr`). |
| M5 | The manual's worked example shows the full bearer WARNING (regenerated from a real run). |
| M6 | The verb table's mt cell is plain `repair`. 47-mt.md and 51-format-decision.md mark the move to `mnemonic repair` as pending confirmation of the 2026-11-28 ruling. |
| M7 | The R0 tests also feed input that is no set, so the guards are shown to run before any read. The separator case expects 64, and the same-file and world-readable cases expect 8, never 2. |
| M8 | New `repair_r5_differing_copies_in_a_complete_set_are_2`, clean and with a correction elsewhere: 2, empty stdout. `bughunt_mt_04`'s loop already asserted an empty stdout for repair (added in RED), so no change was needed there. |

**M9 — inherited behaviours**
- (b) Done. Under repair, `explain_failure`'s generic verdict reads "the strings do not form a set mt can repair", not "the set does not verify". Tests: `repair_r5_partial_lengths_no_encoder_writes_are_2` and `bughunt_mt_04`.
- (c) Done. The notices are buffered, and one blank line sets them off from the bearer warning. Test: `repair_notice_and_bearer_warning_are_separated_by_a_blank_line`.
- (a) Noted, not changed: on `> /dev/full`, "the strings just left this terminal" prints before the write fails, which ends 48. This order is shared with encode, and changing it would touch encode's output path.

### Gates after the fold (mt at `b747ce7`)

| Gate | Result |
|---|---|
| `cargo nextest run --locked` | 672 tests run: 672 passed, 0 skipped (668 plus 4 new) |
| `cargo test --locked --doc` | ok |
| `cargo fmt --check` | 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | 0 |
| `check-refusal-coverage.sh` | 103 refusal tests over 19 ruled refusals |
| `journeys.sh` | rc 0, the byte-exact repair step included |

Toolkit lint (with `MT_BIN`) and anchor-check give the same results as before the fold:
- the only mt failures are the 4 pre-existing `--offline` gaps;
- `#mt-repair` resolves;
- the 9 baseline-shrunk slugs are unrelated to mt.

Nothing was pushed.
