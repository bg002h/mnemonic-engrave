# FIX: the me argv-guard leftovers after me#89 (phrase marks, ms1 residue, word-run remedy, phrase checksum)

- Source that binds: coordinator `agent-reports/architect-me-argv-residue-1208.md` Q1-Q4 (persisted at coordinator
  `ffe869d7`). Its ruling is the fix: rules, exit codes, texts, RED rows, lockstep texts and grades. It changes one
  prior ruling, architect-me-bip93-r2-1208 Q1, in two points: (a) the override no longer lifts the unquoted word run;
  (b) MBG-W3's parenthetical changes. `design/FIX_me_argv_guard_bip93.md` §11 (`:427-516@f4882be1`) is superseded
  on those two points only (its `:434` "The word run is unchanged (lifted by the override)").
- Rows (coordinator `status/secret-criticals.md`): `me-argv-guard-phrase-edge-punct-echo` (I, closed by this fix),
  `me-argv-guard-ms1-residue` (I, narrowed, stays open for three filed forms), `me-argv-guard-phrase-checksum-residue`
  (I, **to be fixed in this PR**, Brian 2026-12-08; texts pending, see "§ phrase-checksum residue" below).
  Also closes me FOLLOWUPS `me-argv-word-run-override-remedy` (ux I), `me-argv-refusal-allow-flag-sysw-alone`
  (docs N) and, through the toolkit companion PR, tk FOLLOWUPS `tk-48me-allow-argv-flag-rows` (docs M).
- Base: me origin/master `f4882be1` (= `5def8520`, which the architect measured, plus one records commit that
  touches `design/FOLLOWUPS.md` only: `git diff --stat 5def8520 f4882be1` = 1 file, +15). Every code cite below
  holds at both; cites are written `@f4882be1`. Toolkit anchors: tk origin/master `3c0d2abe` (the architect cited
  `6e7cbc48`; `48-me.md` changed between them at `:43` only, so `:201` and `:333` hold, re-read below).
- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.
- Track: small fix. No new flag, command or exit code; no new wording id. Changed printed texts: MBG-W3's
  parenthetical, the word-run refusal (now MBG-W3's block), one W1 clause, two `--help` strings.
- Code shape: the architect's scratch patch `/scratch/cache/arch-me-residue/logs/me-residue.patch` (462 lines,
  sha256 `4467272549b72d8756f5c36e7e56afbf605b23ab94451af1523304f4ef17c0c0`; `git apply --check` on `f4882be1`
  rc 0; `cargo fmt --all -- --check` rc 0 with it applied). Transcribe it; then the phrase-checksum patch on top
  (pending, below).

## 1. The defects (measured on f4882be1, tests as a scratch change, §6)

1. **Phrase with marks (Q1).** `argv_candidates` (`crates/me-cli/src/main.rs:643@f4882be1`) builds the card form
   (`argv_card_form`, `:620`), which drops whitespace, so a BIP-39 phrase with marks around or between its words in
   one token (`"<phrase>"`, `<phrase>.`, a comma list, a numbered list, a label before it) is placed by no
   candidate. clap echoes it at rc 64 or the reader at rc 32 (RED: 224 of 224 rows fail).
2. **ms1 residue (Q2).** `argv_ms1_shaped` (`:608@f4882be1`) needs `ms1` at the start of a candidate with only
   letters, digits and `?` after it, so `x<ms1>`, `seed<ms1>` and `<ms1>` split by `.` `_` `/` `*` reach clap
   (RED: 240 of 240 rows fail, rc 64).
3. **Word-run remedy (Q3).** `argv_secret_guard` lifts the word run under the override
   (`argv_word_run(argv).filter(|_| !overridden)`, `:924@f4882be1`) and answers it with `argv_refusal` (`:925`),
   whose text says "`me sysw pack --allow-argv-secret` proceeds" (`:759-760`). Under the override each word is its
   own record, so `sysw pack -A <12 words>` refuses at rc 2 ("record 0, as given … not a form this container can
   place"); the printed remedy fails as printed.
4. **W1 Nit.** `argv_refusal` says "That flag is declared on `sysw pack` alone" (`:760@f4882be1`); `seal`
   declares it too (`:210`).

## 2. Fix shape (transcribe `me-residue.patch`, then the phrase-checksum patch)

- New `argv_ms1_inside(cand)` (patch `:29-47`): true when the candidate with every non-ASCII-alphanumeric dropped
  starts `ms1` and verifies, or when for some `ms1` at index j>0 with only ASCII letters and digits before it,
  `cand[j..]` verifies. "Verifies" = `ms_codec::codex32::Codex32String::from_string(..).is_ok()` (BIP-93 length and
  13-character BCH checksum).
- New `argv_phrase_windows(cand)` (patch `:49-77`): split on every non-ASCII-letter; every 12, 15, 18, 21 or 24
  consecutive runs that are each in the shipped English list, joined by one space, deduplicated.
- `argv_candidates` appends the windows of each normalised piece after the card forms (patch `:82-101`).
- `argv_refusal_unplaced` takes a `subject` instead of `i` (patch `:111-139`); W3's parenthetical changes (§4).
- `argv_secret_guard`: the word run is no longer filtered by `overridden` and returns `argv_refusal_unplaced`
  (patch `:152-181`); the ms1 arm is `argv_ms1_shaped(c) || argv_ms1_inside(c)` (patch `:182-206`).
- Comments in the patch replace `:913-918@f4882be1` (the override comment) and the doc comment above the guard;
  they are not holder-visible.

## 3. Spec delta (`design/SPEC_constellation_cli_uniformity.md` §6d, layer 2)

Old (the sentence spanning `:896-898@f4882be1`, from "characters;"; in the file each line is indented three
spaces, as list item 2's body):

    characters; text glued to its front, other punctuation inside it and shorter
    copies are not caught (me-argv-guard-ms1-residue). `--allow-argv-secret`
    lifts only a record `sysw pack` admits as written, so never this shape.

New (the architect's Q4 fold text verbatim; DECIDED: reflow the paragraph to its existing width, reason: layout only):

    characters. A card with text glued to its front or marks between its groups
    is caught when it verifies as BIP-93; such a copy that is also damaged, and
    shorter copies, are not (me-argv-guard-ms1-residue). A BIP-39 phrase is also
    read on a token's runs of ASCII letters: 12, 15, 18, 21 or 24 consecutive
    wordlist words, one space apart. `--allow-argv-secret` lifts only a record
    `sysw pack` admits as written, so never this shape nor a phrase typed as
    separate words.

No other spec sentence changes here (the phrase-checksum spec text, if any, comes with its section). No CHANGELOG
exists in this repo.

## 4. Printed texts and exit codes

All refusals exit 8 (EXIT_REFUSED), unchanged code.

1. **MBG-W3 parenthetical** (`main.rs:807-808@f4882be1`). Old: "(a BIP-39 phrase keeps one space between words)".
   New: "(a BIP-39 phrase is its words alone, one space apart)". Whole W3 sentence after the change:
   > "As written it is not a record `me sysw pack` takes, so `--allow-argv-secret` does not lift this refusal. Write the record alone on a line of a file, in lowercase, with nothing added around it (no label, quotes or punctuation) and no spaces or hyphens inside it (a BIP-39 phrase is its words alone, one space apart), and pass the file: me sysw pack --in records.txt --out p.bin"
2. **Word run** (`:924-933@f4882be1`): first line unchanged ("me: arguments <a> through <b> on ARGV (arguments
   count from 0, and 0 is `me` itself) are SECRET key material. It can spend everything derived from it,
   forever."); the rest is now MBG-W3's block instead of `argv_refusal`'s, with or without `--allow-argv-secret`.
   Exact stderr for `me sysw pack <12 words>`: `/scratch/cache/arch-me-residue/logs/q3-exact.txt` (first two
   lines: the subject line above, then "      Refused BEFORE the command line was parsed; nothing was read and
   nothing was written.").
3. **Marked phrase:** "me: argument <i> on ARGV … is SECRET key material. It can spend everything derived from it,
   forever." plus MBG-W3 (the existing r2 arm; nothing new).
4. **Glued or marked ms1:** the existing MBG-W1 / MBG-W2 block (`argv_refusal_ms1_shaped`, `:769@f4882be1`),
   unchanged text.
5. **W1 clause** (`:760@f4882be1`). Old: "That flag is declared on `sysw pack` alone, so it does not buy past this
   refusal anywhere else." New: "That flag is declared on `sysw pack` and `seal` alone, so it does not buy past
   this refusal anywhere else."

### 4.1 Proposed WORDING_REVIEW row (listed, not committed; master list mnemonic-refugium `design/WORDING_REVIEW.md`)

    ### FIX_me_argv_guard_residue, me (1 wording changed, MBG-W3; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W3** (amended; me pre-parser argv guard, token `classify` places only through a normalised candidate or a phrase window, and the unquoted word run; source: coordinator agent-reports/architect-me-argv-residue-1208.md Q1, Q3; status: DECIDED by the architect, 2026-12-08): > "As written it is not a record `me sysw pack` takes, so `--allow-argv-secret` does not lift this refusal. Write the record alone on a line of a file, in lowercase, with nothing added around it (no label, quotes or punctuation) and no spaces or hyphens inside it (a BIP-39 phrase is its words alone, one space apart), and pass the file: me sysw pack --in records.txt --out p.bin"

The W1 clause (§4 item 5) and the two `--help` strings (§5) are wording changes without an MBG id; DECIDED: list
them in the same WORDING_REVIEW entry as plain lines under the MBG-W3 row (reason: the entry is per FIX doc, and
they are the architect's texts, not new wording).

    - (W1 clause, me argv_refusal; source: architect-me-argv-residue-1208 Q3 Nit; DECIDED by the architect): > "That flag is declared on `sysw pack` and `seal` alone, so it does not buy past this refusal anywhere else."
    - (me seal / sysw pack `--allow-argv-secret` help; source: architect-me-argv-residue-1208 Q3; DECIDED by the architect): > "Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it." (sysw pack adds " (ruling 2026-08-26)" before the period)

## 5. Lockstep

### 5.1 me's own texts

- `crates/me-cli/src/main.rs:210@f4882be1` (seal). Old: `/// Proceed even though a record on ARGV is secret or bearer material.`
  New: `/// Proceed even though a secret or bearer record was passed on argv, if it` / `/// is written exactly as \`sysw pack\` takes it.`
- `crates/me-cli/src/main.rs:440@f4882be1` (sysw pack). Old: `/// Proceed even though a record was passed on argv (ruling 2026-08-26).`
  New: `/// Proceed even though a secret or bearer record was passed on argv, if it` / `/// is written exactly as \`sysw pack\` takes it (ruling 2026-08-26).`
- Measured `-h` on the scratch-GREEN binary (clap drops the final period):

      --allow-argv-secret        Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it
      --allow-argv-secret            Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it (ruling 2026-08-26)

- me docs: none. `README.md:172-174@f4882be1` ("a `tx:` record or secret material there is refused unless
  `--allow-argv-secret`") holds as the architect rules; me has no `docs/manual`.

### 5.2 Toolkit companion PR (mnemonic-toolkit, lands AFTER the me PR; anchors re-read at tk `3c0d2abe`)

The me builder opens it (or the coordinator dispatches it); it closes tk FOLLOWUPS `tk-48me-allow-argv-flag-rows`.

1. `docs/manual/src/40-cli-reference/48-me.md:201@3c0d2abe`.
   Old: ``| `--allow-argv-secret` | Proceed even though a record was passed on argv (ruling 2026-08-26) |``
   New: ``| `--allow-argv-secret` | Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it (ruling 2026-08-26) |``
2. `docs/manual/src/40-cli-reference/48-me.md:333@3c0d2abe`.
   Old: ``| `--allow-argv-secret` | Proceed even though a record on ARGV is secret or bearer material |``
   New: ``| `--allow-argv-secret` | Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it |``
3. `docs/manual-gui/src/74-me/744-seal.md:20@3c0d2abe`.
   Old: "Checkbox. Proceed even though a record on ARGV is secret or bearer material. **Not shown in the form.** …"
   New: "Checkbox. Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it. **Not shown in the form.** …" (rest of the line unchanged)
4. `docs/manual-gui/src/74-me/745-sysw-pack.md:30@3c0d2abe`.
   Old: "Checkbox. Proceed even though a record was passed on argv (ruling 2026-08-26). **Not shown in the form.** …"
   New: "Checkbox. Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it (ruling 2026-08-26). **Not shown in the form.** …" (rest unchanged)
5. **DECIDED (not in the architect's list):** the two outline bullets that carry the same help text change too
   (reason: they mirror the flag's help line on the same page, and leaving them would contradict items 3-4).
   - `744-seal.md:11@3c0d2abe`. Old: ``- [`--allow-argv-secret`](#me-seal-allow-argv-secret) — Proceed even though a record on ARGV is secret or bearer material``
     New: ``- [`--allow-argv-secret`](#me-seal-allow-argv-secret) — Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it``
   - `745-sysw-pack.md:11@3c0d2abe`. Old: ``- [`--allow-argv-secret`](#me-sysw-pack-allow-argv-secret) — Proceed even though a record was passed on argv (ruling 2026-08-26)``
     New: ``- [`--allow-argv-secret`](#me-sysw-pack-allow-argv-secret) — Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it (ruling 2026-08-26)``
6. `48-me.md:43@3c0d2abe` (the "Secrets on argv" row): unchanged by Q1-Q3 (architect: "proceeds only for a record
   written as `sysw pack` takes it" already covers separate words). The phrase-checksum section may change it.
- tk's `docs/manual/tests/lint.sh` checks flag names against `me --help` (`:181`, `:226`), not help text, so it
  does not pin these rows; tk's doc-flag lint was not run (a tk PR gate). No `mr`/`md` text changes.

## 6. RED rows (run on f4882be1, tests as a scratch change, then removed)

Environment for every cargo call: `PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.85.0` (`cargo 1.85.0
(d73d2caf9 2024-12-31)`), `CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=line-tables-only
CARGO_PROFILE_TEST_DEBUG=line-tables-only`, `TMPDIR=/scratch/cache/tmp/fix-me-argv-residue-1208`,
`. ~/bin/jobserver-env && env -u DISPLAY -u WAYLAND_DISPLAY build-at-const-path`. No Go change, so no Go row.

    git apply --include='crates/me-cli/tests/*' /scratch/cache/arch-me-residue/logs/me-residue.patch
    cargo nextest run --locked -p mnemonic-engrave --test argv_secret_guard --build-jobs 6 -j 6 --no-fail-fast

RED (log `/scratch/cache/fix-me-argv-residue-1208/red.log`, rc 100):

    FAIL ( 6/22) mnemonic-engrave::argv_secret_guard an_unquoted_run_of_twelve_words_is_refused
    FAIL ( 9/22) mnemonic-engrave::argv_secret_guard the_as_written_refusal_names_both_verbs_that_declare_the_override
    FAIL (12/22) mnemonic-engrave::argv_secret_guard the_override_does_not_lift_an_unquoted_run
    FAIL (19/22) mnemonic-engrave::argv_secret_guard a_phrase_with_marks_around_or_between_its_words_gets_the_unplaced_remedy
    FAIL (20/22) mnemonic-engrave::argv_secret_guard an_ms1_string_glued_to_a_word_or_split_by_marks_is_refused_by_its_checksum
    Summary [   0.335s] 22 tests run: 17 passed, 5 failed, 0 skipped

| # | test | RED reason (pasted) | expected after the fix |
| - | --- | --- | --- |
| 1 | `a_phrase_with_marks_around_or_between_its_words_gets_the_unplaced_remedy` (new) | `224 of 224 rows:`; first `me  / trailing period: rc Some(64): error: unrecognized subcommand 'abandon … about.'` | 16 forms × 7 surfaces × 2 shapes = 224 rows, each a guard refusal (exit 8) with "is SECRET key material.", MBG_W3 and "a BIP-39 phrase is its words alone, one space apart", without "proceeds" or "abandon"; no file written |
| 2 | `an_ms1_string_glued_to_a_word_or_split_by_marks_is_refused_by_its_checksum` (new) | `240 of 240 rows:`; first `me  "xms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw" (1 args): rc Some(64)` | 10 forms × 8 surfaces × 3 shapes = 240 rows, each a guard refusal with "an ms1 string", the form, `4nzvca9` and `cj9sxraq` absent; no file written |
| 3 | `the_override_does_not_lift_an_unquoted_run` (new) | `rc Some(2): me: record 0, as given (records count from 0) is not a form this container can place` | `sysw pack -A` and `seal -A` + 12 words: guard refusal with MBG_W3, without "proceeds" or "abandon"; no file written |
| 4 | `an_unquoted_run_of_twelve_words_is_refused` (changed) | panics at `:349`: stderr is `argv_refusal`'s block ("Use a private channel instead:" … "`me sysw pack --allow-argv-secret` proceeds"), no MBG_W3 | also contains MBG_W3 and not "proceeds" |
| 5 | `the_as_written_refusal_names_both_verbs_that_declare_the_override` (new) | stderr says "That flag is declared on `sysw pack` alone" | contains "That flag is declared on `sysw pack` and `seal` alone" |

The patch adds a fifth new test, `a_path_holding_a_card_or_a_near_miss_is_not_refused_by_the_checksum_rule`; it is
the negative pin and passes on base by design (so "5 fail" is 4 new + 1 changed). The architect's plants P3 and P4
kill it (`/scratch/cache/arch-me-residue/logs/plants.log`, P1-P10 each rc 100).

### 6.1 Scratch GREEN (architect's fix added, then tests and fix removed)

    git apply --include='crates/me-cli/src/*' /scratch/cache/arch-me-residue/logs/me-residue.patch
    cargo nextest run --locked -p mnemonic-engrave --test argv_secret_guard --build-jobs 6 -j 6 --no-fail-fast
    cargo nextest run --locked --workspace --build-jobs 6 -j 6 --no-fail-fast
    cargo clippy --locked --workspace --all-targets -- -D warnings
    cargo fmt --all -- --check
    git checkout -- crates/me-cli

    Summary [   0.351s] 22 tests run: 22 passed, 0 skipped               (green.log)
    Summary [  34.218s] 1020 tests run: 1020 passed, 2 skipped           (ws-green.log)
    clippy: exit 0                                                       (clippy.log)
    fmt --check: exit 0                                                  (fmt.log)

Logs under `/scratch/cache/fix-me-argv-residue-1208/`. These GREEN numbers are for Q1-Q3 only; the phrase-checksum
patch re-earns them.

## 7. Tests

- New (appended after `the_printed_unplaced_remedy_command_runs_as_printed`, file ends
  `crates/me-cli/tests/argv_secret_guard.rs:875@f4882be1`): rows 1, 2, 3, 5 of §6, the negative pin, and the helper
  `marked_phrases()` (patch `:229-462`).
- Changed: `an_unquoted_run_of_twelve_words_is_refused` (`:323@f4882be1`) gains one assertion after `:346`
  (MBG_W3 present, "proceeds" absent).
- Unchanged and still passing with the fix: every other test of the workspace (1020 of 1020), including
  `the_guard_refuses_nothing_it_should_not` (`:213`), `an_ms1_prefixed_path_or_short_token_is_not_refused_by_the_shape_rule`
  (`:833`) and `the_unplaced_remedy_works_as_printed_and_the_override_still_lifts` (`:746`).
- Order: RED commit = the tests (after `cargo fmt`); GREEN commit = §2 code, §3 spec sentence, §5.1 help strings,
  `cargo fmt`; then the phrase-checksum RED/GREEN pair (below).

## 8. Review class

`C/scripts/review-class.sh <wt> origin/master` with the scratch patch as a local commit (then reset):
`C other production (1 files): crates/me-cli/src/main.rs` and `D tests/docs/evidence (1 files):
crates/me-cli/tests/argv_secret_guard.rs` (the script's path lists are mr and rw paths). Class **A** by judgement,
overriding upward: it changes holder-facing refusal text (MBG-W3, W1, the word-run block, two `--help` strings) on
the secret-handling path, and it decides which argv values are refused before the parser can echo them. Review:
Opus slice on the two new matchers (false positives against `the_guard_refuses_nothing_it_should_not` and the
negative pin; false negatives against BIP-93 `:78` checksum and the BIP-39 wordlist), plus a Sonnet static read.

## § phrase-checksum residue (texts pending: architect-me-phrase-checksum-1208)

- Row `me-argv-guard-phrase-checksum-residue` (I, secret): **to be fixed in this PR** (Brian 2026-12-08). Measured
  by architect-me-argv-residue-1208 on its scratch fix: a one-token BIP-39 phrase whose checksum fails is placed by
  no candidate, so clap echoes it at rc 64 on `me`, `me ndef` and `me bundle`, and `--in=<phrase>` echoes it in the
  read error at rc 32.
- Its rule, texts, exit code, RED rows, spec text, wording rows and lockstep come from coordinator
  `agent-reports/architect-me-phrase-checksum-1208.md` (patch on top of `me-residue.patch`:
  `/scratch/cache/arch-me-phrasesum/logs/me-phrasesum.patch`). This document invents none of them; the coordinator
  folds them in here before the FIX review.

## 9. Points this document decides that the ruling does not literally state (DECIDED)

1. The spec paragraph is reflowed to its existing width (§3).
2. The W1 clause and the two `--help` strings are listed under the MBG-W3 WORDING_REVIEW entry without new ids (§4.1).
3. The tk GUI outline bullets `744-seal.md:11` and `745-sysw-pack.md:11` change with their sections (§5.2 item 5).
4. Toolchain `1.85.0` for the RED/GREEN runs (§6).
5. Review class A by judgement (§8).
6. Closing FOLLOWUPS lines use `owner=none` (the brief's rule; the architect's `me-argv-residue` slug was a guess).

## 10. FOLLOWUPS

No line is added by the PR. After it merges, these are direct-pushed to me `design/FOLLOWUPS.md` with `<merge-sha>`
filled in (it is placeholder text; the lint needs hex there):

    - [me-argv-guard-phrase-edge-punct-echo] status=closed@<merge-sha> grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-argv-residue-1208.md repo=mnemonic-engrave :: a BIP-39 phrase in one argv token with marks around or between its words (quotes, brackets, a period or comma, smart quotes, commas, a numbered list, a label) now reaches classify through its phrase windows (12, 15, 18, 21 or 24 consecutive wordlist words of the token's ASCII-letter runs, one space apart) and is refused at exit 8 with MBG-W3 on every surface, with or without --allow-argv-secret; nothing is echoed
    - [me-argv-guard-ms1-residue] status=open grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-argv-residue-1208.md refs=me-argv-guard-phrase-edge-punct-echo repo=mnemonic-engrave :: narrowed: an ms1 card glued to a word (x<ms1>, seed<ms1>) or split by marks (. _ / * between groups) is now refused at exit 8 with MBG-W2 when it verifies as BIP-93; still echoed at rc 64 or 32: such a copy that is also damaged (no checksum to find it), a word glued on through a mark (seed.<ms1>), and copies under 45 characters (2026-12-08: me-argv-residue Q2)
    - [me-argv-word-run-override-remedy] status=closed@<merge-sha> grade=I kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-argv-residue-1208.md repo=mnemonic-engrave :: twelve or more unquoted BIP-39 words are refused with MBG-W3 (exit 8) and --allow-argv-secret no longer lifts the run, so the refusal no longer prints a remedy that fails
    - [me-argv-refusal-allow-flag-sysw-alone] status=closed@<merge-sha> grade=N kind=docs owner=none filed=2026-12-02 src=coordinator/agent-reports/architect-me-argv-residue-1208.md repo=mnemonic-engrave :: the as-written refusal now says the flag is declared on sysw pack and seal alone
    - [me-sysw-pack-preimage-argv-help] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-tk304-1208.md#n-1 repo=mnemonic-engrave :: sysw pack --help says a phrase: record is admitted only through --in or stdin because the argv guard refuses it on the command line, but --allow-argv-secret --pack-preimage phrase:<hex> packs it from argv at rc 0, which the override is for; add "unless --allow-argv-secret" to that sentence

`me-argv-guard-phrase-checksum-residue`: its line (closed by this PR) is pending with its texts (section above).

After the toolkit companion PR merges, direct-push to tk `design/FOLLOWUPS.md` (fill `<merge-sha>` with the tk merge):

    - [tk-48me-allow-argv-flag-rows] status=closed@<merge-sha> grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-argv-residue-1208.md repo=mnemonic-toolkit :: 48-me.md:201 and :333 and the GUI manual's me seal and sysw pack --allow-argv-secret texts now say the flag proceeds for a secret or bearer record passed on argv only if it is written exactly as sysw pack takes it, matching me's --help after the me argv-residue fix
