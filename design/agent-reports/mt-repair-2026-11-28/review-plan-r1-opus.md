# Review R1 (opus, adversarial architect): PLAN_mt_repair.md

Date: 2026-11-28. Bases I read: mnemonic-transaction `origin/claude/project-thread-o57s2k` (b1d07a7), mnemonic-engrave `origin/claude/project-thread-o57s2k`, mnemonic-toolkit `origin/claude/project-thread-prs8y7`. Line numbers are on those refs. I changed no repo. One claim was checked by running code: a scratch crate on clap 4.6.1 (mt locks clap_builder 4.6.6).

**Counts: 1 Critical, 8 Important, 9 Minor.**

---

## Critical

### C1. The next step the notice gives can turn a miscorrection into permanent steel

Plan §4's notice ends: "Re-cut the damaged plates from these strings, type the new steel back, and run: mt verify < typed-from-plates.txt". Only line 1 changes for the PARTIAL variant, so this ending applies to every corrected run.

- **Incomplete set.** `mt verify` cannot run on an incomplete set. `pipeline::decode` returns `MissingChunk` (pipeline.rs:299-301, 361-365), and verify maps that to 2 (main.rs:1898). The operator has already re-cut the plate. The miscorrection the notice warns about ("damaged in more than 4 places can be repaired into a different valid string") is checked only when the set is complete. By then the original plate may be gone. That plate was the only evidence: it can be re-read by eye.
- **Complete set.** Running `mt verify` on the re-cut steel is circular. It proves the new plates match repair's output. It does not prove that output is right. A miscorrection in witness bytes passes the content id: the id is the top 20 bits of the txid, and the witness is not in the txid (main.rs:2474-2491). The notice's own "witness" line admits this. Exit-code spec §7d (line 890ff) puts the consequence as "a transaction that cannot be broadcast". So the advised step reports OK on the re-cut plates, and the operator's natural next act is to discard the damaged original.

**Fix.** Change the normative wording in engrave's spec first, then the code.
- Every corrected run says: KEEP the damaged original plate(s). Do not discard or re-use them until the transaction has confirmed, or until the full set verifies (for the partial variant).
- State that `mt verify` on re-cut steel proves only that the re-cut matches these strings.
- The partial variant needs its own next step: "when every plate is found, run `mt verify` on the whole set; until then these strings are unchecked". It must not say "run mt verify" now.
- Add CLI tests that pin these sentences for the complete case and the partial case.

---

## Important

### I1. A `RepairArgs` struct without `bitcoin_cli` and `offline` panics on every run (exit 101)

The plan says (§2): "Own `RepairArgs` struct, so no new 'refused flag' guards are needed." But `main` runs these lines on every subcommand's matches before dispatch:
- main.rs:416 `m.value_source("bitcoin_cli")`
- main.rs:423 `m.get_flag("offline")`

In clap 4 these calls panic for an id the subcommand does not define. I measured it on a scratch crate (clap 4.6.1): "`"bitcoin_cli"` is not an id of an argument or a group", exit 101.

**Fix.** Pick one of:
- gate the block on the subcommand name;
- use `m.try_get_one::<PathBuf>("bitcoin_cli")` and `m.try_get_one::<bool>("offline")`, and treat `Err` as absent;
- give `RepairArgs` hidden fields of those names.

Prefer the first: it keeps the "no surface to spoof" property. Also add a test that `mt repair` on a clean set exits 0, so this cannot regress.

### I2. The output channel: wrong claims about `--out`, a missing same-file guard, and a guard that names `encode`

1. **`--out` overwrites an existing target.** The plan says "same refusals for an existing target" and tests an "existing-target refusal". That is not what encode does. `--out` OVERWRITES, by operator ruling 2026-08-26 (main.rs:186-188), and uniformity spec §6b says the same ("`--out FILE` created 0600 and overwriting", quoted in CLI-Consistency-2026-11-25.md:92). The W2/W3 lines are real (main.rs:1000-1022), but there is no existing-target refusal. **Fix:** either drop the test, or have Brian rule a repair-specific refusal. That would diverge from §6b and needs a spec line.
2. **No same-file guard.** The plan has no `validate::same_file_guard`. `verify` has no output, so "input exactly as verify" leaves it out. Repair has an output, and `mt repair --in typed.txt --out typed.txt` (or `> typed.txt`) destroys the typed record of the damaged plates. That record is the evidence C1 needs. Encode calls the guard before reading (main.rs:486-493); decode does too (main.rs:1731-1735). **Fix:** call it with `--out`, or else stdout, against `--in`, before any read, and add a test.
3. **The world-readable guard needs work before reuse.** `world_readable_stdout_guard` hard-codes verb `"encode"` in its refusal (validate.rs:1297) and takes an encode-only `blocks::Form`. Reused as is, repair would print `mt encode:`. **Fix:** give it a `verb` parameter and a repair noun.
4. **decode only warns.** On world-readable stdout, decode prints a WARNING (F-275, main.rs:1746-1752 and 1867) and does not refuse. Refusing on repair matches encode, which is right because the output is the engraving. Say so explicitly. `blocks::redirected_output_warning(form, …)` is also encode-specific (main.rs:1007 and 1028).

### I3. The verb allowlists in `validate.rs` do not know `repair`

- `utf8_argv_guard` (validate.rs:846) and `command_line_guard` (validate.rs:876) both use `matches!(…, "encode" | "decode" | "verify" | "inspect")`.
- `argv_intake`'s doc says "Declared on all four verbs" (validate.rs:756).
- `mt repair mt1…` is the likeliest leak in the whole tool. `md repair` and `mk repair` take strings as positional arguments. The uniformity spec and main.rs:378-381 both name that habit as the route to this hole.
- With the lists unchanged, the refusal reads `mt encode: …` and the purge recipe falls back to bare `mt`. That still matches, so it is not a leak, but the message is wrong.

**Fix.** Add `repair` to both lists, ideally as one shared const. Add rows for `repair` to the argv/purge tests (`history_purge.rs` and the refusal grid). Extend the verb loops that should cover it: exit_codes.rs:195 and 220, decode_verify.rs:1424 and 1466, bughunt.rs:903, declined_crate_items.rs:144.

### I4. §3's table has gaps and overlaps, and some rows disagree with the specs

1. **Duplicates in an incomplete set are covered by no row.** Row 4 requires "distinct in-range indices". Identical copies, a damaged copy discarded for a clean one (16 by §2b item 2, SPEC_mt:264-269), and copies that differ (2) can all occur in an incomplete set. **Fix:** add rows: collapse to one line, add 16 for a damaged discard, refuse 2 for differing copies.
2. **"Index out of range" cannot reach the malformed row.** `ChunkHeader::from_symbols` rejects `index >= count` (header.rs:107-109), so `decode_chunk` fails and the string is *unreadable* (pipeline.rs:271-279). The check at pipeline.rs:321 is dead. So an out-of-range string is a spare (0) in a complete set and a 2 in an incomplete set. **Fix:** move it out of the malformed row and say why.
3. **mt's duplicate tolerance needs writing down.** Decision 6's table (exit-code spec:212) puts "a repeated index" in malformed → 2, "the same in md, mk, ms, mr and the toolkit" (:203, ruling 3 :311). mt accepts identical repeats (SPEC_mt:244-256). Plan §1.4 says only that rows 20 and 22 cannot occur. **Fix:** record mt's duplicate rule as its deviation in decision 6's table text.
4. **A content-id failure after a correction must be 2, not 18.** `verify` calls `note_corrections` (main.rs:1899) before `content_id_guard` (:1904), so verify gives 18. Repair must be 2 (R1's exception, exit-code spec:536-539). SPEC_mt:3481-3482 says "a corrected set that then fails a check is 17 or 18", with no repair exception. **Fix:**
   - add the exception to SPEC_mt;
   - in code, call `out::note(REPAIRED)` only after every check passes;
   - add a test that pins 2, not 18.
5. **Codes missing from the table:**
   - argv material: 8, before clap;
   - same-file: 8, before reading;
   - world-readable stdout: 8, or 24 if judged after a correction (R1 :530-536). The plan must choose, and stating it before the read is simpler: 8 alone, no work done;
   - `--out` write failure after a correction: 48;
   - non-UTF-8 input, pasted txid, ms1 material: 2 (main.rs:1371-1375, 1420-1431).
6. **Row 3 is broader than it says.** `content_id_guard` also refuses a set whose bytes do not parse as a transaction, or that has trailing bytes (`txid_partial`, `set_end_guard`, main.rs:2479 and 2492). Name both.
7. **The plan should cite §7d.** §7d's "So `mt` reports 16, never 20" (exit-code spec:890-893) already argues the pending card toward 16. But §7d's "16 means the reassembled transaction re-derives its id" is false for row 4, the partial set. Add a repair sentence there.

### I5. In an incomplete set, a corrected header is unchecked; repair must say so and map each output to its plate

In a partial set nothing checks a corrected chunk's **index**. In a lone chunk, nothing checks its set id or count either. A miscorrection that moves chunk 3 to index 5 (5 also missing) gives a consistent-looking partial set at 16. The operator would re-cut "plate 5", and the original chunk-3 plate becomes the odd one out.

The output is also reordered and normalised, so nothing tells the operator which printed line replaces which piece of steel. `DecodedChunk.input_position` already carries it (pipeline.rs:122-125).

**Fix.** For every corrected chunk, stderr prints "string N of the input → chunk K of M". When any correction position is `< HEADER_SYMBOLS` (11) in a partial set, add an explicit warning that the index and set id are unconfirmed. Test both.

### I6. Canonical output against elided plates: the coordinates do not match

The margin report prints **plate** positions for elided lines and skips prefix positions (main.rs:1505-1513). The plan prints full canonical strings. So "pos 29" in the report and character 29 of the printed line differ by 11 on every elided plate. Also, an operator who used `--elide-prefix` would re-cut an elided plate with 11 extra characters.

Canonical output is still the right default: it is byte-equal to `mt encode`'s default output, and the property test relies on that. But it should not be the only form.

**Fix.** Either:
- add encode's `--elide-prefix`, `--group-size` and `--separator` to repair, using the same `render` (main.rs:1119), so the drawer's layout can be reproduced; or
- have the margin report under `repair` give positions in the printed string's coordinates, with a sentence saying so.

Test with `strings_elided` from the vectors (journeys.sh:91 uses it).

### I7. The doc locations to update are incomplete, and the toolkit's direction contradicts the verb

The repo-wide direction is that **`repair` moves to the toolkit**, and per-format repairs are planned for removal:
- toolkit 51-format-decision.md:66 ("`repair` moves first"), :73 (the `mt` row: "none: `mt` has no `repair`"), :78 ("`mnemonic repair` is planned to accept `mr1` and `mt1`, and `ms repair`, `mk repair`, `md repair` and `mr repair` are planned for removal");
- architecture README:138 ("A user-facing verb that several formats share (repair first) → toolkit");
- mt README:48.

The plan adds `mt repair` without saying whether it is also planned for removal, or whether `mnemonic repair --mt1` stays planned. Record Brian's ruling on that, and update all of these.

Other places the plan misses or mislocates:
- **SPEC_mt.** The verb list is in §1 decision 1 (lines 172-175: "same verbs as the others … `md` and `mk` both carry exactly this set", false today and false after) and §10.10's table (3182 and the quote at 3188). §0a has no verb list: its "one verb" (line 68ff) is about engraving forms. §10.10's flag table (3457-3469) has no `--out` row at all, so repair's `--out` and `--allow-world-readable` need new rows there.
- **Uniformity spec.** The verbs-beyond-the-four table at :522 (`mt` | yes | **none**), the `repair` row at :569 (`md`, `mk`, `ms` → STAYS), and the D26 sentence at :1135. The plan cites :1128.
- **Exit-code spec.** Decision 6 and ruling 3 (:203, :311) and §7d (:888-897).
- **Toolkit manual.** 47-mt.md:9-13 ("Four verbs … There is no `repair` verb"), as well as the new section.
- **mt repo.** README:12 ("## The four verbs") and the block below it; CLI-Consistency-2026-11-25.md:95-97.
- **engrave journey docs.** Check JOURNEY_WALK_engrave_transaction.md and ACCEPTANCE_engrave_transaction.md, which walk journey C with `mt verify`.

There is no "four verbs" doc comment in main.rs to update. The live "four verbs" sites are the ones in validate.rs (I3).

### I8. The planned help bits line has the wrong format and leaves out bits repair can set

The plan writes "Exit: 0, 2, 16, 32, 64". The house format is "Exit status: 0, 64 or 101, or the sum of: 2 the input is invalid; 8 refused; 16 …; 32 …" (main.rs:67-78). The R11 test `each_verb_help_states_its_bits` (exit_codes.rs:411-445) asserts that exact shape.

Repair can set 8: argv material, world-readable stdout, same-file. 101 is always present.

**Fix.** Write "Exit status: 0, 64 or 101, or the sum of: 2 the input is invalid; 8 refused; 16 a correction was applied or a damaged copy needs re-cutting; 32 a file or device failed.", and add a repair row to that test.

---

## Minor

- **M1. mt does have `--json`.** The plan says "mt has no JSON anywhere". `decode --json` and `inspect --json` exist (main.rs:1781-1816; remedy text at main.rs:2811). Leaving `--json` off repair is fine, but say why. Also note the divergence from siblings: `md repair` and `mk repair` print a "# Repair report" on stdout and have `--json` (mk-cli repair.rs:544-562). The spec rationale claims "sibling parity", so state where mt's output differs on purpose.
- **M2. Padding is never checked.** Output built from corrected symbols can carry non-zero padding bits. `decode_chunk` never checks padding, and the duplicate rule compares payloads only (pipeline.rs:333), so two "identical" copies can still print differently. Assert `encode_chunk(header, payload) == symbols-rebuilt string` and refuse (2) on a mismatch. A conforming encoder never writes such a string, and the assertion makes "canonical" true by construction.
- **M3. `decode_partial` must not copy `decode`'s early exits.**
  - It must not inherit the early `MissingChunk` for "no non-final chunk read" (pipeline.rs:299-301). A partial set holding only the final chunk is a valid row-4 input.
  - The plan understates what a partial set can check. All non-final chunks must share one payload length `b` ≤ 40. Some total `L` must exist with `chunk::plan(L) == (count, b, last)` (chunk.rs `plan`), counting the final chunk's length if it is present. That catches mixed or non-conforming strings cheaply.
  - Keep `decode`'s refusal semantics byte for byte by having `decode` call the shared grouping and then require completeness.
- **M4. `DecodedChunk` is public with no `#[non_exhaustive]`.** It is re-exported at `mt_codec::DecodedChunk` (lib.rs). A new public field is a semver-breaking change for anyone who builds the struct literally. Today nobody does: the only literal is at pipeline.rs:232. me-cli pins mt-codec at git rev `eec7910…` (engrave Cargo.toml:104) and only calls `pipeline::decode`/`encode` and header/BCH items (sysw/mt.rs), so nothing breaks until that pin moves. Either add `#[non_exhaustive]` or a `symbols()` accessor over a private field, or record a 0.3.0 bump in CHANGELOG. Re-check me-cli's build when engrave next bumps the rev.
- **M5. The property test can fail at random.** Substitutions must land in the data part, positions ≥ 3. `to_symbols` refuses a damaged HRP outright (pipeline.rs:65-70), so "up to 4 random substitutions" anywhere fails. On elided input, a substitution at an elided line's first symbols can produce `mtl…` and reach the misread-separator path (read_strings.rs:540-563). Use a fixed seed, and keep elided-input cases deterministic.
- **M6. Reused notices contradict repair's own wording.**
  - `set_notices`' unreadable-string text says "re-cut it from the strings mt has just verified" (main.rs ~1716). Under repair that contradicts "CORRECTED, not verified".
  - The one-line clean notice ("nothing to correct") would be false when transliterations changed the output, or when duplicate or unreadable notices apply.
  - Give these a verb-aware wording.
- **M7. Optional: cheap structural checks on the witness.** On a complete set, repair could run encode's structural `satisfaction_guard` (validate.rs:1638-1700) on the reassembled transaction. That catches some witness miscorrections (a broken signature shape) that the content id cannot. verify does not do this today, so it is an option, not parity.
- **M8. The refusals gate is a test bijection, not a scan.** `check-refusal-coverage.sh` matches `refusals.toml` rows one-for-one against tests (with an EXEMPT list). It does not scan `Refusal::new` sites. Each new refusal needs a toml row with `spec`/`test`/`check`/`class`, a test in `tests/refusals.rs`, and a `check` symbol that `scripts/mutate-refusals.sh` can neuter.
- **M9. Smaller points.**
  - `same_file_guard`'s doc (validate.rs:1815-1821) lists which verbs' outputs it compares; add repair.
  - The plan cites "mt #34" for spec drift. Today the copies differ by 174 diff lines (one example: §1.1 line 224, "and the same `count`"). A "verbatim new sections only" copy must not pull in neighbouring drifted text.
  - journeys.sh's drawer fixtures (journeys.sh:93-108) already hold journey C's miscut and scrap cases, so repair steps can reuse them.
  - Run `lint.sh` with `MT_BIN` set, since CI skips `mt` lines when it is unset (cli-subcommands.list:104).

---

## Answers to the six questions, in short

1. **Factual claims.** These hold:
   - `pipeline::decode` refuses incomplete sets;
   - `decode_chunk(s, None)` works per string;
   - the `DecodedChunk` fields are as described, with no full symbol array (the BCH result includes the checksum: pipeline.rs:185-207);
   - `content_id_guard` re-derives the id;
   - `out.rs` has `note` and `exit_code`, and 48 = 16 + 32;
   - `read_strings` handles grouping, elision and transliteration.

   These are wrong:
   - the existing-target refusal on `--out` (I2);
   - "decode has the same refusal": it only warns (I2);
   - "no JSON" (M1);
   - the help-line format (I8);
   - the "no guards needed" claim, which leads straight to the panic in I1.
2. **Table against the specs.** Mostly consistent with decisions 6 and 7 and §2b. Gaps and overlaps are in I4: duplicates in a partial set; out-of-range is really unreadable; 2 versus 18; the refusal codes.
3. **Funds safety.** The main risk is the advice that follows a correction (C1), and unconfirmed headers in partial sets (I5). Picking between duplicates is safe: copies whose payloads differ refuse, and identical payloads print the same string apart from padding (M2). A wrong restored prefix is caught by each elided chunk's own checksum, which covers the prefix. Canonical output is acceptable, but positions must agree with what is printed, and layout should be reproducible (I6).
4. **The mt-codec seam.** `decode_partial` sharing the grouping code is the right seam (see M3 for what to keep and what to drop). me-cli does not break at its pinned rev (M4).
5. **Doc locations.** Incomplete, and the toolkit's "repair moves to the toolkit" direction needs a recorded ruling (I7).
6. **Traps for the implementer.** The clap panic (I1), the allowlists (I3), the verb hard-coded in the world-readable guard (I2), the order of `note_corrections` (I4.4), and the tests that loop over verbs (I3).
