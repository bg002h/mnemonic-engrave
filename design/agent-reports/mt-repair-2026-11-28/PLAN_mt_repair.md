# Plan: `mt repair` (2026-11-28), revision 2

Brian's ruling (2026-11-28, "Find incomplete command line features" thread): mt gets a
`repair` verb that prints corrected `mt1` strings, reported as unverified. Order: the
normative spec in mnemonic-engrave first, then mt's spec copy, then mt-cli, then the
toolkit manual (and the GUI mirror, which does not exist for mt; §0).

Revision 2 folds review R1 (`review-plan-r1-opus.md`: 1C, 8I, 9M); revision 3 folds R2
(`review-plan-r2-opus.md`: 0C, 4I, 10M, tagged R2:I-A etc.). Each fold is tagged with its
finding id.

Pending card: exit code for a corrected complete set that re-derives its txid. A ruling
of 20 would also touch the help bits line, the notice wording and the exit-code spec rows
(R2 minor).
Planned: **16**, as the exit-code spec's §7d already argues ("So `mt` reports 16, never
20"), with stderr saying the strings are unverified. If Brian picks 20, only row R1 of
§3 and its tests change.

Verb ownership (I7): the toolkit's direction is that shared verbs move to `mnemonic`
(`51-format-decision.md:66,73,78`, architecture README:138), and `mnemonic repair` is
planned to accept `mt1`. The toolkit does not link mt-codec today. Reading of Brian's
ruling: `mt repair` ships in mt now, and it joins the md/mk/ms/mr repairs' removal plan
once `mnemonic repair` accepts `mt1`. The verb table and uniformity spec say exactly
that, marked **pending Brian's confirmation** (R2 minor): the spec text says "reading of
the 2026-11-28 ruling, pending confirmation" until he confirms in a line.

## 0. Bases (all stacked; nothing on a default branch)

| repo | base branch (PR) | new branch → PR into |
| --- | --- | --- |
| mnemonic-engrave | `claude/project-thread-o57s2k` (#69: the exit-code spec and SPEC_mt exit text) | `claude/project-thread-ddw4xm` → `o57s2k` |
| mnemonic-transaction | `claude/project-thread-o57s2k` (#33: `exit.rs`, `out::note`, REPAIRED 16, `--offline`) | `claude/project-thread-ddw4xm` → `o57s2k` |
| mnemonic-toolkit | `claude/project-thread-prs8y7` (#231: `47-mt.md`, mt lines in `cli-subcommands.list`) | `claude/project-thread-ddw4xm` → `prs8y7` |
| mnemonic-gui | none: there is no mt schema to mirror | — |

mt's spec copy has drifted from engrave's (mt #34; Brian has not ruled). No resync. The
new and changed passages are copied into mt's copy one by one, without pulling in
nearby drifted text (M9), and the commit says so.

## 1. Spec changes (mnemonic-engrave first)

`design/SPEC_mt_v0_1.md`:
1. §1 decision 1 (172-175, "same verbs as the others ..."): add `repair` and fix the claim
   that md and mk carry exactly this set (I7).
2. §1.1, after "`verify` LOCALISES every correction, and stops there": add "**`repair`
   prints the corrected strings.** Operator ruling 2026-11-28", with the rationale
   (recovery parity: an operator reaches for the same verb on every card; re-encoding was
   the only workaround and nothing told the operator). Say the refusal of "diffing
   against encode's original output" is unaffected: repair takes typed-back strings,
   never a retained file.
3. A new "`mt repair`" subsection: input, output, layout, codes (§3), what it does NOT
   prove, the notice text (§4, normative wording), and the "keep the damaged originals"
   rule (C1).
4. §10.10: verb table row and quote (3182, 3188); the flag table (3457-3469) gets rows for
   `--out`, `--allow-world-readable`, `--elide-prefix`, `--group-size`, `--separator` as
   they apply to `repair` (I7). Where `--out` is described, it overwrites, per the
   2026-08-26 ruling and uniformity §6b (I2.1).
5. The exit-code text at 3481-3482 ("a corrected set that then fails a check is 17 or
   18"): add the repair exception (it is 2 with nothing printed), per exit-code R1 (I4.4).

`design/SPEC_constellation_exit_codes.md`: decision 6's shape text and ruling 3 (:203,
:311) add `mt`, recording mt's deviation (identical copies of an index are accepted, as
SPEC_mt §1.1 rules; copies that differ are 2) and that mt sets are always chunked, so the
20 and 22 rows cannot occur (I4.3). §7d (:888-897): add that for `repair` on a partial
set, 16 does not mean the transaction re-derived (I4.7).

`design/SPEC_constellation_cli_uniformity.md`: :522 (mt row: repair yes), :569 (repair
row adds mt, STAYS until `mnemonic repair` takes mt1), :1135 (D26 sentence) (I7).

Journey docs: `JOURNEY_WALK_engrave_transaction.md`, `ACCEPTANCE_engrave_transaction.md`:
add the repair step to journey C where they walk it (I7).

`design/FOLLOWUPS.md`: one entry for the build, closed by the mt PR; one for M7 (§7).

## 2. Verb surface

```
mt repair [--in PATH | -] [--out PATH] [--elide-prefix] [--group-size N]
          [--separator S] [--allow-world-readable] [--allow-argv-secret]
```

- Input: as `verify` (stdin default, `--in`, `-`, `read_strings` with transliteration,
  grouping and elision).
- Own `RepairArgs`. **I1:** `main.rs:416,423` call `value_source("bitcoin_cli")` and
  `get_flag("offline")` on every subcommand's matches, which panics (exit 101) for a
  subcommand without those ids. Gate that block on the subcommand name. Add a test that
  `mt repair` on a clean set exits 0.
- **I3:** add `repair` to `utf8_argv_guard` (validate.rs:846) and `command_line_guard`
  (validate.rs:876), as one shared verb const; fix the "all four verbs" doc
  (validate.rs:756). Extend the verb loops: exit_codes.rs:195,220, decode_verify.rs:1424,
  1466, bughunt.rs:903, declined_crate_items.rs:144, `history_purge.rs` and the refusal
  grid. `mt repair mt1…` (the md/mk habit) must refuse as `mt repair`, 8.
- No `--json` (M1): `decode` and `inspect` have it, but repair's stdout is the strings
  themselves, like encode's. This differs on purpose from md/mk repair, which print a
  "# Repair report" on stdout and offer `--json`; the spec says so. No `--quiet`,
  `--transaction`, `--bitcoin-cli`, `--offline` (repair never asks a node).
- stdout: the corrected strings, one per line, in index order, one per index. Layout
  defaults to canonical (full `mt1`, lowercase, ungrouped, byte-equal to `mt encode`'s
  default output); `--elide-prefix`, `--group-size`, `--separator` reproduce a drawer's
  layout through encode's `render` (main.rs:1119) (I6). Under repair, elision is by
  **chunk index** (`header.index > 0`), not by output line, so a partial set without
  chunk 1 still prints elided lines (R2:I-B). `render` is narrowed to take the layout
  values rather than `&EncodeArgs`, and `separator_guard` (main.rs:2944) runs before any
  input is read, as a 64/R0 row like encode's (R2:I-C). These are bearer material like
  encode's output:
  - **Same-file guard (I2.2):** `validate::same_file_guard` of `--out` (else stdout)
    against `--in` (else stdin), before any read; refuses 8. Update its doc
    (validate.rs:1815-1821).
  - **World-readable stdout (I2.3, I2.4):** refused like encode, not warned like decode,
    because the output is what gets engraved. Give `world_readable_stdout_guard` a verb
    parameter and a repair noun (it hard-codes `"encode"` and an encode `Form` today,
    validate.rs:1297); same for `blocks::redirected_output_warning` (main.rs:1007,1028).
    Judged before reading, so 8 alone, and only where encode judges it (stdout
    redirected to a file; R2 minor).
  - `--out`: encode's writer, 0600, **overwrites** (I2.1), W2/W3 failure line.
- stderr: the margin report in plate coordinates (as typed), set notices, the
  string-to-chunk map (I5) and the notice (§4).

## 3. Shapes and exit codes

mt strings are always chunked, so every input is a set; a `count = 1` set is complete.
REPAIRED (16) is noted with `out::note` **only after every check below has passed**, so a
refusal after a correction is 2, not 18 (I4.4). Duplicates follow SPEC_mt §1.1 in both
complete and partial sets (I4.1): identical copies collapse to one output line; a damaged
copy discarded for a clean one sets 16 (§2b item 2); two valid copies that differ are 2.

| row | input | code | stdout |
| --- | --- | --- | --- |
| R0 | (before reading) argv material, same file, world-readable stdout | 8 | nothing |
| R1 | complete set, content id re-derives, ≥1 correction or damaged duplicate discarded | 16 | all strings |
| R2 | complete set, re-derives, nothing corrected | 0 | all strings |
| R3 | complete set (all checks of R5 passed) that fails reassembly (chunk lengths), does not parse as a transaction, has trailing bytes (`txid_partial`, `set_end_guard`), or fails the content id | 2 | nothing; stderr gets verify's ranked suspect list |
| R4 | partial set: one set id, one count, consistent chunk lengths (M3), fewer distinct indices than count, every string readable | 16 if corrected or damaged duplicate discarded, else 0 | each chunk, index order |
| R5 | malformed: set-id mismatch, count mismatch, differing valid copies of an index, chunk lengths no conforming encoder writes (M3), padding bits that do not round-trip (M2) | 2 | nothing |
| R6 | an unreadable string (uncorrectable, or an index ≥ count, which `header.rs:107` rejects, I4.2) in a set that is complete without it | per the set (unreadable spare keeps 0, Brian 2026-11-26) | the set |
| R7 | an unreadable string where the rest is partial | 2 | nothing |
| R8 | empty input; non-UTF-8 input, pasted txid, ms1 material (main.rs:1371-1375,1420-1431) | 2 | nothing |
| R9 | stdout or `--out` write failure after a printed repair | 16 + 32 = 48 (R1 rule 2); 32 if clean | — |
| R10 | usage (`--json`, clap errors) | 64 | nothing |

mt-codec:
- `pipeline::decode_partial(strings) -> Result<PartialSet>`, sharing the grouping code
  with `decode` (which then requires completeness), so `decode`'s refusals stay byte for
  byte. It must not inherit `decode`'s early MissingChunk for "no non-final chunk read"
  (pipeline.rs:299-301): a partial set of only the final chunk is valid (M3). Length
  checks for a partial set, three explicit cases (R2 minor): (a) non-final and final
  present: all non-final lengths equal `b`, and some `L` has `chunk::plan(L) == (count, b,
  last)`; (b) only non-final chunks: all equal `b`, and some `L` has
  `chunk::plan(L).count == count` and `bytes_per_chunk == b`; (c) only the final chunk:
  some `L` has `chunk::plan(L).count == count` and `last_chunk_bytes == last`. Tests for
  count = 2 with only chunk 1 and with only chunk 2. `decode` keeps its early MissingChunk
  ahead of the shared grouping, and the partial length check runs only in
  `decode_partial` (R2 minor).
- Corrected symbols on `DecodedChunk` through a private field and a `symbols()` /
  `corrected_string()` accessor, plus `#[non_exhaustive]` on `DecodedChunk`; CHANGELOG
  records the bump (M4). me-cli pins mt-codec at `eec7910` and does not break.
- The padding round-trip check lives in mt-codec (`encode_chunk` is private): a
  `DecodedChunk::canonical_string()` that re-encodes `(header, payload)`, and
  `decode_partial`/repair compare it with the corrected-symbol string; a mismatch
  (non-zero padding) is R5, 2 (M2). The spec records that `verify` accepts such a string
  at 0 while `repair` refuses it, because repair's output is what gets engraved (R2 minor).

## 4. The notice (stderr; normative wording lives in the spec)

Complete set, corrected (R1):

```
mt repair: CORRECTED — 14 chunks, set 0x0e17e, transaction re-derives its id.
  These strings are CORRECTED, not verified. BCH repaired 2 chunks. A string
  damaged in more than 4 places can be "repaired" into a different valid string,
  and the id check does not cover the witness (the signatures).
  KEEP the damaged plates. Do not discard or re-use them until this transaction
  has confirmed: they are the only evidence if a correction was wrong.
  Running mt verify on plates re-cut from these strings proves only that the
  re-cut matches these strings.

  string 3 of the input → chunk 2 of 14   (1 symbol corrected)
  string 9 of the input → chunk 7 of 14   (4 symbols corrected)
```

When the only repair was a damaged duplicate discarded (nothing corrected), the second
and third lines instead say which copy was discarded and that the kept copy needed no
correction; the KEEP and verify sentences stay (R2 minor).

Partial set, corrected or clean (R4): the PARTIAL line always leads, at 0 as at 16
(R2:I-D), with "These strings are UNCHECKED" and the "run mt verify on the whole set"
step; a clean partial set says "no correction applied" only after it (C1, I5):

```
mt repair: PARTIAL — chunks 2, 7 of 14, set 0x0e17e. These strings are UNCHECKED.
  The transaction cannot be checked until every chunk is present. KEEP the
  damaged plates. When every plate is found, run mt verify on the whole set.
  string 1 of the input → chunk 2 of 14 ...
```

plus, in a partial set, for **every corrected string** (wherever the correction landed,
because a miscorrection elsewhere can keep a damaged header, R2:I-A): "String N was
corrected: its chunk number, count and set id are unconfirmed until the set is
complete." Tests include a correction outside the header.

Clean complete set (R2): "mt repair: no correction applied — ...", and it
says when transliterations, duplicates or unreadable strings were handled (M6). Reused
notices get a verb-aware wording: `set_notices`' "re-cut it from the strings mt has just
verified" (main.rs ~1716) must not appear under repair (M6).

## 5. Tests (TDD, RED first)

- One CLI test per row R0-R10: exit code, exact stdout bytes, empty stdout on every
  non-printing row, and REPAIRED never set on R3/R5/R7 (pins 2, not 18).
- Notice sentences pinned for the R1 and R4 cases, the header warning, and the
  string-to-chunk map (C1, I5).
- Round trip: for every vector in `design/vectors/` (public data), canonical strings with
  up to 4 substitutions per string, at whole-string positions ≥ 3 (after `mt1`), fixed seed, repair to the
  canonical strings byte for byte. Elided inputs are deterministic cases, not random (M5).
- Layout: `--elide-prefix`/`--group-size`/`--separator` match `mt encode` with the same
  flags; `strings_elided` from the vectors (I6).
- Duplicates in complete and partial sets (I4.1); out-of-range index as unreadable (I4.2).
- Same-file refusal, world-readable refusal naming `repair`, `--out` 0600 and overwrite,
  argv refusal naming `mt repair`, `mt repair` on a clean set exits 0 (I1, I2, I3).
- `refusals.toml`: each new refusal gets a row (spec, test, check, class), a test in
  `tests/refusals.rs`, and a `check` symbol `scripts/mutate-refusals.sh` can neuter (M8).
- Help ends with "Exit status: 0, 64 or 101, or the sum of: 2 the input is invalid; 8
  refused; 16 a correction was applied or a damaged copy needs re-cutting; 32 a file or
  device failed." and `each_verb_help_states_its_bits` (exit_codes.rs:411) gets a repair
  row (I8).
- journeys.sh: a repair step in journey C, reusing the drawer fixtures (journeys.sh:93-108).
- mt docs: README:12 ("The four verbs") and :48, CHANGELOG Unreleased,
  CLI-Consistency-2026-11-25.md:95-97.

Gates: `cargo nextest run --locked`, `cargo test --locked --doc`, `cargo fmt --check`,
`cargo clippy --locked --all-targets -- -D warnings`, the repo's scripts
(`check-refusal-coverage.sh`, journeys).

## 6. Toolkit manual (on #231's branch)

- `47-mt.md`: fix :9-13 ("Four verbs ... There is no `repair` verb"); add a `repair`
  section in the `verify` section's layout, with the flag table, the §3 codes and the
  keep-the-plates warning.
- `51-format-decision.md:66,73,78` and `docs/architecture/README.md:138`: mt's row shows
  `mt repair`, planned to move with the others once `mnemonic repair` takes `mt1`.
- `cli-subcommands.list`: add `mt repair`. Run `docs/manual/tests/lint.sh` with `MT_BIN`
  set to the built `mt` (CI skips mt lines without it, M9).

## 7. Out of scope, filed

- M7: running encode's structural `satisfaction_guard` on the reassembled transaction in
  `repair` (and `verify`) to catch some witness miscorrections. A FOLLOWUP, not built.
- Adding mt to mnemonic-gui.

## 8. Process

Plan re-review on the folds → one Opus implementer, in order engrave → mt (spec copy,
codec, CLI) → toolkit → whole-diff Opus review per PR → fold → PRs assigned to bg002h.
