# mt repair — whole-diff adversarial review, round 1 (opus)

Date: 2026-11-28. Reviewer: an independent context. I did not take the implementer's report on trust.

Diffs reviewed:
- mnemonic-transaction `origin/claude/project-thread-o57s2k..claude/project-thread-ddw4xm` (3942e80, 395a66a, 1dc97cb)
- mnemonic-engrave `origin/claude/project-thread-o57s2k..claude/project-thread-ddw4xm` (3b5498f)
- mnemonic-toolkit `origin/claude/project-thread-prs8y7..claude/project-thread-ddw4xm` (c17fd7a)

Requirements: engrave `design/SPEC_mt_v0_1.md` decision 1f (normative), the exit-code and uniformity specs, and `PLAN_mt_repair.md` revision 3.

**Verdict: 0 Critical, 1 Important, 9 Minor.**

I found no path that prints a string other than the canonical engraved one. I found no path that exits 0 or 16 where the spec says to refuse, and none that prints anything on a refusal.

## What I ran

All runs were in /home/user/mnemonic-transaction at 1dc97cb, using the debug profile (opt-level 2). No tracked file was modified.

**Gates**
- `cargo nextest run --locked`: 668 tests run, 668 passed, 0 skipped. Captured once, to a file.
- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `bash scripts/check-refusal-coverage.sh`: rc 0, "103 refusal tests over 19 ruled refusals…".
- `bash scripts/journeys.sh`: rc 0. The repair step in journey C passes.

**Spec copy.** mt's copy must gain only the new passages. I diffed the +/- lines of `design/SPEC_mt_v0_1.md` in both repos: they are **identical** (214 lines each). The copy gains exactly engrave's passages and nothing else.

**Hand runs of `mt repair`** on the public `even` and `uneven` vectors, with damaged inputs crafted from them:

| Input | Result |
|---|---|
| 2 corrections, one of them in the header | 16; stdout byte-equal to the vector |
| A partial set (chunks 2 and 5) with a header correction | 16; the PARTIAL notice; the "unconfirmed" and "landed in its header" lines |
| The final chunk alone with `--elide-prefix` | 0; elided line |
| `> /dev/full` | 48 corrected, 32 clean |
| `>&-` and `1</dev/null` | 48 |
| `--out` into a missing directory | 48 corrected, 32 clean; "Nothing was written." |
| `--out` over an existing 0644 file | rewritten, mode 0600 |
| `--in f --out f`, a symlinked `--in`, `--out f < f`, `>> f < f` | all 8, nothing read |
| World-readable stdout (umask 022) | 8 |
| `--json`, `--offline`, `--bitcoin-cli`, `--in x -` | 64 |
| `--separator -`, `--separator $'\n'` | 64, including with empty stdin |
| argv `mt1…` | 8, naming `mt repair` |
| Mixed case | read as `verify` reads it, 0 |
| An `ms1` line inside a complete set | an unreadable spare, 0; the material is not echoed (same as `verify`) |
| The manual's worked example (`even` chunk 1 with `c`→`q` at 41 and `d`→`q` at 56) | reproduces exactly, apart from M5 |

**Fuzz** (`scratchpad/fuzz.py`, seed 7). I ran 800 trials: one string per set damaged in 5 to 8 places, in complete and partial shapes.
- Result: 419 complete-set runs gave 2; 369 partial-set runs gave 2; 12 gave 0 with stdout correct.
- No run exited 0 or 16 with stdout different from the clean strings.
- No run printed on a refusal.

## Verified correct (so the fold need not re-derive)

**Canonical output.** stdout is `canonical_string()` = `encode_chunk(header, payload)`, and `padding_guard` requires it to equal `corrected_string()`.
- Payload length with `plan=None` is exact: `floor(5·ceil(8P/5)/8) = P`.
- An extra symbol, non-zero padding, or a header that does not round-trip (version or reserved bits) all fail `is_canonical` and refuse (2).
- So repair prints exactly the corrected symbols, lowercase, and they are byte-equal to what `encode` writes (pipeline.rs:142-165, main.rs:2195-2202).

**Exit 16 is noted only after every check.** The order is: `decode_partial` → `partial_unreadable_guard` → `padding_guard` → `content_id_guard` (complete set only) → `out::note(REPAIRED)` (main.rs:2172-2187). Every refusal before that point exits 2 alone. Nothing writes to stdout before the last line.

**`content_id_guard` gives repair the same R3 coverage as `verify`.** It parses the transaction (`txid_partial`), refuses trailing bytes (`set_end_guard`), and checks the content id, with the ranked suspect list.

**R0 checks run before any read.** The separator (64), `in_with_dash`, `same_file_guard` (8) and the world-readable check (8, only on `Destination::Stream`) all run before `read_input` (main.rs:2156-2178).

**decode is unchanged.** `group()` and `complete_length_check()` are verbatim extractions. decode keeps its early MissingChunk ahead of grouping, so its refusal order and wording are unchanged. `explain_failure` is untouched. The only other change to decode, verify and inspect is `set_notices`' signature, plus a verb string that changes text only under `repair`.

**Partial length rule** (pipeline.rs:415-472). Cases (a), (b) and (c) match the spec. The candidate totals `lo..=hi` follow from `count = ceil(L/40)`. `plan` cannot underflow there, because `bpc ≤ 40`.

**Elision and layout.** Elision is by `header.index > 0`. A complete set is in index order, so it equals `encode`'s line-based elision. `render` is shared. `repair_layout_flags_match_mt_encode` compares against real `mt encode --offline` output for 5 flag combinations on both vectors.

**Pre-clap guards.** Both guards use the shared `VERBS` list. The node block in `main` is gated to the four verbs that define those flags, so `repair` cannot panic (101).

## Important

### I1. Every redirected or `--out` run of `repair` prints `encode`'s bearer warning, which tells the operator to verify the re-cut plates. Decision 1f forbids exactly that.

Evidence:
- main.rs:2210 (`write_out_file` → `redirected_output_warning(Form::Strings, Some(path))`) and main.rs:2213-2217 (Stream). Both print the text at blocks.rs:376-382: *"If it landed in a FILE, destroy it once the plates are cut and **verified**: `shred -u <file>` …"*
- Observed on every `mt repair > f` and `mt repair --out f` run above, directly after the notice.

The spec says the opposite:
- SPEC_mt decision 1f (engrave design/SPEC_mt_v0_1.md:1291-1295): *"Running `mt verify` on plates re-cut from repair's output proves only that the re-cut matches the output — it is circular. So `repair` never tells the operator to verify the re-cut."*
- The stderr contents list (:1238-1240) names the notice, the transliteration notices, the duplicate and unreadable notices, and the margin report. It does not name this block.
- The plan (§2, I2.3/I2.4) asked for a verb parameter on `blocks::redirected_output_warning` (main.rs:1007,1028 at the plan's baseline). The implementer declined it because "its text names no verb", but the problem is the advice, not the verb.

It is worse than a wording drift:
- The block tells the operator to **destroy** the output file once the plates are "cut and verified".
- Under repair, that file is the only canonical record of what BCH changed, apart from the damaged plates.
- The notice directly above it says to keep the evidence "until this transaction has confirmed". The two blocks give conflicting timelines for one run.

Fix:
- Give `redirected_output_warning` a verb, or a `Form`-like variant, and use a repair-specific last paragraph, for example: *"…destroy it once the plates are re-cut and the transaction has confirmed: `shred -u <file>` …"*.
- Add the block to decision 1f's stderr list, in both spec copies and the manual.
- Add a test asserting that `repair`'s stderr never contains "cut and verified" (or "verified:"), next to `repair_r1_…`'s existing `!err.contains("mt verify <")` check.

## Minor

**M1. The `VERBS` const was inserted inside `utf8_argv_guard`'s doc comment.**
- Evidence: validate.rs:820-838. Lines 820-833 are the guard's rustdoc, and they now attach to `pub const VERBS`, followed by VERBS' own lines 834-837.
- Effect: `utf8_argv_guard` (839) has no doc, and VERBS carries a merged doc that starts "§10.10, T22 (I24): the command line is read as text…".
- Fix: move the const and its four doc lines above line 820.

**M2. The exit-code spec's mt deviation bullet misses the shared table's "malformed chunk header" row.**
- Evidence: engrave SPEC_constellation_exit_codes.md:207-216 vs :227.
- mt's `ChunkHeader::from_symbols` rejects an unknown version as well as `index >= count` (header.rs:101-108). So any malformed header, clean or corrected, makes the string unreadable: a spare in a complete set (0 or 16, set printed), 2 in a partial one. The table says "clean: 2; corrected: 22".
- The bullet covers only an index out of range, and says "two rows cannot occur". The malformed-header row's 2/22 also cannot occur in mt, and the `ms` share row does not apply.
- SPEC_mt R6 (:1265) names only "uncorrectable, or a chunk number beyond the count".
- Fix: say "a malformed chunk header (an unknown version, or an index out of range) makes the string unreadable…". Extend R6 to name it, and correct "two rows" accordingly.

**M3. The spec's duplicate-only notice text understates what is replaced.**
- SPEC_mt :1312 says "the second and third lines instead read". The code (main.rs:2396-2413, `dup_lines`) replaces lines 2-4, the whole "These strings are CORRECTED … (the signatures)." sentence, with two lines.
- The test pins the code's version.
- Fix: say "the second to fourth lines", or state that the "CORRECTED, not verified … witness" sentence is dropped because no printed string was corrected.

**M4. The journey C repair assertion is weaker than its label.**
- scripts/journeys.sh:247 runs `diff -q <(tr -d ' ' <c4.out) <(cat typed.txt; echo)`.
- Stripping spaces means the check would pass even if `repair` grouped or space-padded its default output. The label claims "stdout is the set as encode wrote it".
- Fix: compare `c4.out` byte for byte, with no `tr`.

**M5. The manual's worked example presents a run's stderr as complete, but omits the bearer WARNING block.**
- toolkit 47-mt.md (repair "Worked example", ~:357-377). The real `mt repair --in … --out repaired.txt` prints "WARNING: the strings went into repaired.txt — …" after the margin report.
- Fix: include the block, or mark the excerpt as abridged. Folding I1 changes this text anyway.

**M6. The 51-format-decision.md verb table puts a qualifier in only mt's cell, and states as fact what the spec marks pending.**
- toolkit 51-format-decision.md:73. Only mt's "Moving to `mnemonic` (planned)" cell carries "`repair`, once `mnemonic repair` accepts `mt1`", although the condition applies equally to every row.
- 47-mt.md says "It stays in `mt` until …" as settled fact.
- The spec says "reading of the 2026-11-28 ruling, pending confirmation" (SPEC_mt :1351-1355, uniformity §5c).
- Fix: use plain `repair` in the cell, and carry the "pending confirmation" wording into the manual until Brian confirms.

**M7. The R0 tests do not show the checks run before any input is read.**
- `repair_r0_a_separator_mt_cannot_read_back_is_usage` feeds a valid set.
- `repair_r0_world_readable_stdout_is_refused_naming_repair` proves "8, not 24". But 16 is noted late anyway, so a guard moved after `read_input` and before the note would still pass.
- Fix: feed `garbage\n` (or invalid UTF-8) and assert 64 or 8, not 2.

**M8. Two duplicate and mismatch cases are tested only in one shape.**
- "Valid copies that differ → 2" is tested only for a partial set (`repair_r4_duplicates_in_a_partial_set`). The complete-set case is not looped in for `repair`.
- A count mismatch with an equal set id reaches repair only through `bughunt_mt_04`, which asserts 2 but not an empty stdout.
- Fix: add a complete-set differing-copies row, and an empty-stdout assertion in the bughunt loop for `repair`.

**M9. Pre-existing behaviours, inherited from `encode`, that matter more under `repair`.**
- (a) On `> /dev/full`, the Stream warning "the strings just left this terminal" is printed before the write fails. The run then ends 48, with a warning that says the output left (main.rs:2213-2218, the same order as `encode`).
- (b) A partial-set refusal for length reads "§1.1, the set does not verify" (`explain_failure`'s generic fallback), which is odd wording for a set nobody asked to verify.
- (c) A clean partial set's notice runs into the WARNING block with no blank line. This is cosmetic.
- None blocks the merge. (a) and (b) can be folded with I1.

## Not findings, checked

- **Witness miscorrection in a complete set passes the content id and prints at 16.** This is the spec's stated limit. The notice says so, and FOLLOWUP `mt-repair-verify-satisfaction-check` is filed.
- **A partial set prints an unconfirmed correction.** This is by spec. Every corrected string gets the "unconfirmed" line, and a header hit also gets the header line, which is tested both outside and inside the header.
- **A partial set whose chunk 1 is absent and whose input is entirely elided is refused (R8).** This is consistent with the spec.
- **`decode_partial` reports a header miscorrected into another set id or count as R5 (2).** It does not silently split the set.
- **Engrave's journey docs are unchanged.** Neither `JOURNEY_WALK_engrave_transaction.md` nor `ACCEPTANCE_engrave_transaction.md` walks journey C (grep). The plan's step was conditional.
- **The FOLLOWUPS entries `mt-repair-build` and `mt-repair-verify-satisfaction-check` are present.**
