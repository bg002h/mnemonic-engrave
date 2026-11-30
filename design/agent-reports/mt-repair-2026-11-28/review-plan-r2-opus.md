# Review R2 (opus, scoped re-review of folds): PLAN_mt_repair.md revision 2

Date: 2026-11-28. Scope: did each R1 fold fix its finding, and did any fold add a new defect. I did not re-audit facts settled in R1. Bases are unchanged: mnemonic-transaction and mnemonic-engrave `origin/claude/project-thread-o57s2k` (mt at b1d07a7), mnemonic-toolkit `origin/claude/project-thread-prs8y7`. Line numbers are on those refs. I changed no repo.

**Counts: 0 Critical, 4 Important, 10 Minor.**

## Fold status

| R1 | status | note |
| --- | --- | --- |
| C1 | fixed, with one gap | Both notices now say to keep the plates, and the complete-set notice says a re-cut verify is circular. The partial notice no longer says to run verify now. Gap: the R4 row with no correction gets the "clean" notice, which carries none of this (I-D). |
| I1 | fixed | Gating main.rs:414-426 on the subcommand name removes the panic. The exit-0 test pins it. |
| I2.1-I2.4 | fixed | `--out` overwrites; same-file guard; verb-aware world-readable guard; refuse rather than warn. Judging world-readable before the read is sound: `channel::destination` needs only `--out` and `isatty`. Limit it to the Stream destination, as encode does (main.rs:1022-1037). |
| I3 | fixed | |
| I4.1-I4.7 | fixed | One overlap was introduced between R3 and R5 (M-5). |
| I5 | partly fixed | The map is added. The header-warning trigger misses about half the cases it exists for (I-A). |
| I6 | partly fixed | The layout flags are added, but `--elide-prefix` gives the wrong layout on a partial set (I-B). The flags also skip encode's separator guard (I-C). |
| I7, I8 | fixed | The help line matches HELP_BITS_VERIFY's shape (main.rs:74-76) less the 1 bit. One caveat on verb ownership is in M-10. |
| M1-M9 | fixed | Wording points on M3, M2 and M5 are in M-1, M-3 and M-6. |

---

## Important

### I-A. The header warning fires only on a header correction, but a wrong header needs none (I5 fold)

§4: "when any correction position is < 11 (the header) in a partial set: 'A correction landed in the header of string N: its chunk number and set id are unconfirmed.'"

A miscorrection works like this:
- The true codeword is `c`, with header `H`.
- The damage `e` has weight above 4, so the typed string is `r = c + e`.
- The decoder returns some `c'` within distance 4 of `r`.

If `e` touched the header, `r` already carries a wrong header `H'`. Nothing forces `c'` to change it back: every correction can land in the payload or checksum, and `c'` keeps `H'`.

So a chunk can come out with a wrong index or set id while no `corrected_positions` entry is below 11. That is exactly I5's "chunk 3 becomes chunk 5" case: the damage sits in the index field, and BCH "repairs" elsewhere. The R1 fix text I wrote had the same hole. The plan copied it faithfully, but it does not close I5.

The warning's absence then reads as confirmation, and the map line "string N → chunk K of M" states K as a fact.

**Fix.** In a partial set, every string with `corrected > 0` gets the warning that its chunk number, count and set id are unconfirmed. When a correction also landed in the header (data-part index `< HEADER_SYMBOLS`), say so as well. Name the coordinate system (see M-8). Add a test where the correction lands outside the header.

### I-B. `--elide-prefix` on a partial set reproduces the wrong layout (I6 fold)

`render` elides by output position: `args.elide_prefix && i > 0` (main.rs:1125). In the drawer, only chunk 1's plate is full and plates 2..n are elided. A partial run that lacks chunk 1 (§4's own example: chunks 2 and 7 of 14) prints chunk 2 in full. An operator re-cutting plate 2 with `--elide-prefix` then cuts 11 extra characters. I6 was about exactly this mismatch.

**Fix.** Under `repair`, elide by chunk index (`header.index > 0`), not by line position. When chunk 1 is not in the output, every printed line is elided. Say in the spec that repair's output is for re-cutting, not a self-describing set. Add a test for a partial set without chunk 1, with `--elide-prefix`, checked against the matching lines of `mt encode --elide-prefix`.

Related, Minor: a partial drawer in elided layout that is missing plate 1 cannot be read at all. read_strings refuses "all N lines are elided; no prefix to restore" (read_strings.rs:625). Name it in R8 (2) so the table and the tests cover it.

### I-C. The layout flags skip encode's separator guard (I6 fold)

encode refuses a separator containing a newline or any non-whitespace, before input (`separator_guard`, main.rs:482 and 2944-2970). The reason is that read_strings strips only whitespace, so `--separator -` makes strings mt cannot read back. The guard sits in `encode`, not in `render`, so "through encode's `render`" does not inherit it. A repair run with `--separator -` would print steel-bound strings that mt's own verbs refuse, which is the exact sequence the guard's doc warns about.

Also, `render` takes `&EncodeArgs` (main.rs:1119), so it needs a narrower signature to be shared.

**Fix.**
- Call `separator_guard` in `repair` before input, and add it to R0 (a setting, so 64 or 8 as encode classes it; use encode's class).
- Refactor `render(strings, elide, group_size, sep)`, so encode and repair share one renderer.
- Add a test: `mt repair --separator -` is refused and prints nothing.

### I-D. A clean partial set (R4, exit 0) gets a notice with no partial or unchecked wording (C1/M6 folds)

§4: "Clean (R2, or R4 with no correction): 'mt repair: no correction applied — ...'", with mention of transliterations, duplicates or unreadable strings. The R4 clean case still prints a subset of a set whose transaction was never checked, and it exits 0. C1's fix asked that the partial variant say "until then these strings are unchecked" and "when every plate is found, run `mt verify` on the whole set". That wording now appears only on the corrected partial notice.

A partial run is also the one place where 0 does not mean "every check passed" (main.rs:430, the doc on `run`).

**Fix.**
- R4 always leads with the PARTIAL line ("chunks … of M … UNCHECKED … when every plate is found, run mt verify on the whole set"), corrected or not.
- Pin that sentence in a test for the clean R4 case.
- Extend the §7d sentence (I4.7) to say that 0 from a partial repair also means nothing was checked against the transaction.

---

## Minor

- **M-1. The partial length check needs an existential form (M3 fold).** "Some total `L` exists with `chunk::plan(L) == (count, b, last)`" leaves `b` unbound when only the final chunk is present, and `last` unbound when it is absent. Read literally, a final-only set has no `b` and an implementer may refuse it. State the three cases:
  - (a) both present: `L = (count-1)·b + last`, and `plan(L)` must equal `(count, b, last)`;
  - (b) non-final chunks only: some `L` with `plan(L).count == count` and `plan(L).bytes_per_chunk == b` (for count=2 that means `b ∈ 21..=40`);
  - (c) final chunk only: some `L` with `plan(L).count == count` and `last_chunk_bytes == last` (for count=2 that means `last ∈ 20..=40`).

  Add tests for final-only count=2, chunk-0-only count=2, and a refused case of each (chunk 0 of 20 bytes, final of 5 bytes, count=2).
- **M-2. Keep decode's refusal order (M3 fold).** decode's early `MissingChunk` (pipeline.rs:299-301) runs before set-id and count checks. If decode instead calls the shared grouping first, a set of final chunks with one foreign set id changes from MissingChunk to SetIdMismatch. Also, if the partial length check lives in the shared code, a complete non-conforming set refuses with the new error instead of `ChunkLengthMismatch`. Keep the early exit in `decode` ahead of the shared grouping. Run the partial length check only in `decode_partial`. Pin one test of each in `decode`.
- **M-3. The padding round-trip has no public encoder to call (M2 fold).** `encode_chunk` is private (pipeline.rs:31). Do the check inside mt-codec (`decode_partial` and `decode_chunk`'s caller), or expose the function. Name the refusal as "this correction may be wrong" rather than plain "malformed": after a miscorrection, non-zero padding is the likely cause, and it is a free extra check. Also state the divergence: `verify` accepts a BCH-valid string with non-zero padding at 0, while `repair` refuses it at 2.
- **M-4. The R1 notice does not fit two R1 cases.**
  - A damaged duplicate discarded with nothing corrected sets 16. The R1 notice then says "BCH repaired 0 chunks", "CORRECTED, not verified" and "if a correction was wrong", but no correction reached stdout. Give that case its own line: the printed copy is clean, and re-cut the discarded plate.
  - The example says "BCH repaired 3 chunks" but maps two strings. Fix it, since the spec's wording is normative.
- **M-5. R3 and R5 overlap on chunk lengths and padding in a complete set.** Both rows are 2 with empty stdout, but they differ on stderr ("ranked suspect list"). Scope R5's length and padding clauses to partial sets, or say which row a complete set falls in.
- **M-6. Correct the property test's wording (M5 fold).** "Data-part positions ≥ 3" should be "whole-string positions ≥ 3, i.e. any data-part symbol". Each substitution must change the symbol.
- **M-7. The pending card's blast radius is understated.** If Brian picks 20, the help bits line, §7d's text and the R4 wording also change, not "only row R1 and its tests".
- **M-8. Name the header threshold's coordinates.** It is the 0-based data-part index `corrected_positions[i] < HEADER_SYMBOLS`. It is not the margin report's printed position, which is `p + 4`, and on elided plates `p + 4 - 11` (main.rs:1505-1513).
- **M-9. World-readable "before reading" should copy encode's scope.** Apply it only on `Destination::Stream`, not on Terminal or with `--out`, and print `redirected_output_warning` as encode does.
- **M-10. Verb ownership is a reading, not a ruling (I7 fold).** The plan writes into the uniformity spec, and into the toolkit's 51-format-decision, that `mt repair` "joins the removal plan" on the basis of a reading it says it will state to Brian, not ask him about. Since that text is normative, either get the one-line ruling or mark the text as pending Brian.

## Summary

All 18 R1 findings were folded. Fourteen are fully fixed. Four folds open new defects or leave gaps:
- I5's header-warning trigger misses miscorrections that keep a damaged header;
- I6's `--elide-prefix` elides by line position, which is wrong for partial sets;
- I6's layout flags lack encode's `separator_guard`;
- C1's partial wording is missing from a clean partial run (exit 0).

None needs a design change. Each is a sentence or a guard plus a test.
