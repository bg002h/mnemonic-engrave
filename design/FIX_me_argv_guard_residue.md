# FIX: the me argv-guard leftovers after me#89 (phrase marks, ms1 residue, word-run remedy, phrase checksum)

- Sources that bind (seven rulings; each is the fix for its part: rules, exit codes, texts, RED rows, lockstep texts
  and grades; the later ruling wins where they overlap, and §9a lists every overlap):
  1. coordinator `agent-reports/architect-me-argv-residue-1208.md` Q1-Q4 (persisted at coordinator `ffe869d7`). It
     changes one prior ruling, architect-me-bip93-r2-1208 Q1, in two points: (a) the override no longer lifts the
     unquoted word run; (b) MBG-W3's parenthetical changes. `design/FIX_me_argv_guard_bip93.md` §11
     (`:427-516@f4882be1`) is superseded on those two points only (its `:434` "The word run is unchanged (lifted by
     the override)").
  2. coordinator `agent-reports/architect-me-phrase-checksum-1208.md` (**MBG-W4**, `argv_word_window`; § phrase-checksum
     residue below). It changes ruling 1's Q3: an unquoted run gets MBG-W3 only when one of its windows verifies,
     otherwise MBG-W4 (changed again by ruling 5: One, Several or None, § w3/w4 window).
  3. coordinator `agent-reports/architect-me-phrase-residue-1208.md` (**MBG-W6**, `argv_near_phrase`; § phrase residue
     below). It changes ruling 2's Q3 negative pin `eleven_wordlist_words_in_a_token_are_not_refused_as_a_phrase`.
  4. coordinator `agent-reports/architect-me-flag-slot-1208.md` (**MBG-W5**, `argv_option_slot`; § flag slot below). It
     changes architect-me-bip93-r2-1208 Q1 a second time: "Placed as written: `argv_refusal`, unchanged. The override
     lifts it" no longer holds for a record given as an option's value on `sysw pack` or `seal`.
  5. coordinator `agent-reports/architect-me-residue-w3w4-1208.md` (**MBG-W10**, `argv_phrase_cover`; § w3/w4 window
     below). It changes all four: (a) rulings 1 and 2 (phrase windows are no longer candidates; a BIP-39 phrase
     is read by `argv_phrase_cover` alone, One gives MBG-W3, Several MBG-W10, else MBG-W4); (b) ruling 3's wording
     order (the same One, Several, None, then W4 or W6); (c) ruling 4's "50 stay W1" (all 115 probe rows give W5, and
     the as-written arm says "proceeds" only when the override proceeds).
  6. coordinator `agent-reports/architect-me-residue-indel-1208.md` (patch 6; § w3/w4 window). It changes ruling 5:
     One holds every list word of the text (no slack; a run off the list is never a phrase word, so it may stand
     anywhere outside); Several tiles every list word; the run and cross-token arms judge the whole segment, not
     the nearest stretch, leaving out a flag's value token that has a run off the list; the subject names every
     argument of the text judged that holds a list word.
  7. coordinator `agent-reports/architect-me-residue-24word-1208.md` (patch 7, **MBG-W11**; § w3/w4 window). It
     changes ruling 5's One: 24 words that one window places and whose two 12-word halves are placed windows too
     read both ways and get MBG-W11, which gives the file for each reading (the 24 words on one line, or the
     halves on two lines); every other One keeps MBG-W3.
  The ids W4, W5, W6, W10 and W11 stay as ruled (W5 was taken before W4's patch landed; a gap or an order that
  differs from landing order is harmless; W10 and W11 follow clap-echo's W7..W9 and the coordinator may renumber).
- Rows (coordinator `status/secret-criticals.md`): `me-argv-guard-phrase-edge-punct-echo` (I, closed by this fix),
  `me-argv-guard-ms1-residue` (I, narrowed, stays open for three filed forms), and, closed by this PR (Brian
  2026-12-08), `me-argv-guard-phrase-checksum-residue` (I, MBG-W4), `me-argv-guard-phrase-residue` (I, MBG-W6) and
  `me-argv-override-flag-slot-echo` (I, MBG-W5). `me-argv-guard-phrase-residue-2` (I, filed by architect-me-phrase-residue-1208)
  is **not in this PR**: another architect is ruling on it separately.
  Also closes me FOLLOWUPS `me-argv-word-run-override-remedy` (ux I), `me-argv-word-run-bad-checksum-remedy` (ux I,
  non-secret, found by architect-me-phrase-checksum-1208), `me-argv-refusal-allow-flag-sysw-alone` (docs N) and,
  through the toolkit companion PR, tk FOLLOWUPS `tk-48me-allow-argv-flag-rows` (docs M).
- Base: me origin/master `f4882be1` (= `5def8520`, which the architect measured, plus one records commit that
  touches `design/FOLLOWUPS.md` only: `git diff --stat 5def8520 f4882be1` = 1 file, +15). Every code cite below
  holds at both; cites are written `@f4882be1`. Toolkit anchors: tk origin/master `3c0d2abe` (the architect cited
  `6e7cbc48`; `48-me.md` changed between them at `:43` only, so `:201` and `:333` hold, re-read below).
- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08. Folded with the three later rulings by Claude Sonnet 5.5
  (claude-sonnet-5-5), 2026-12-08 (an implementer fold, judgement only where §9 says so), and with the fifth ruling
  (architect-me-residue-w3w4-1208, § w3/w4 window) by Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-12-08.
- Track: small fix. No new flag, command or exit code (every new refusal is exit 8, EXIT_REFUSED). Five new wording
  ids: MBG-W4 (not a phrase whose checksum verifies), MBG-W5 (a record as an option's value), MBG-W6 (a shortened or
  mistyped copy of a phrase), MBG-W10 (two or more phrases side by side), MBG-W11 (24 words that read as one phrase
  and as two). Changed printed texts: MBG-W3's parenthetical, the word-run refusal (MBG-W3's block when
  `argv_phrase_cover` reads One phrase, MBG-W10 for Several, MBG-W11 for 24 words read both ways, else MBG-W4), one
  W1 clause, two `--help` strings (final text in §5.1).
- Code shape: seven architect scratch patches, applied in this order (coordinator-checked: each applies in turn on
  `5def8520`; combined on `f4882be1` re-checked in § combined GREEN, patches 5 to 7 included; patch 7 checked by
  its architect on `f4882be1` + patches 1-6):
  1. `/scratch/cache/arch-me-residue/logs/me-residue.patch` (462 lines, sha256
     `4467272549b72d8756f5c36e7e56afbf605b23ab94451af1523304f4ef17c0c0`; `git apply --check` on `f4882be1` rc 0;
     `cargo fmt --all -- --check` rc 0 with it applied);
  2. `/scratch/cache/arch-me-phrasesum/logs/me-phrasesum.patch` (306 lines, sha256
     `6d86b7eb5bb28629ca320969fe4594193d1af715e7b3e904e94a510aaa686de3`);
  3. `/scratch/cache/arch-me-phraseres/logs/me-phraseres.patch` (458 lines, sha256
     `55c42e8ebca4f616fbb4e568587d0449a2d89f3cbe90a3792ddd19f560ed2d87`);
  4. `/scratch/cache/arch-me-flagslot/logs/me-flagslot.patch` (280 lines, sha256
     `79339459921cc076b2e8824e78371ad7604cb1a9cb0ba110b84ac0bea587b5b6`);
  5. `/scratch/cache/arch-me-w3w4/logs/me-w3w4.patch` (908 lines, sha256
     `8928b51c4b33e3a0e6de005d0c18651064de3103dc43972930104f333723750a`; `git apply --check` on `f4882be1` after
     patches 1-4 rc 0; `cargo fmt --all -- --check` rc 0 with all five applied);
  6. `/scratch/cache/arch-me-indel/logs/me-indel.patch` (582 lines, sha256
     `9a438bdbaf7a8c2dc1f2f767be8aa227a007d71cfd1f267740ddcd19a135885f`; `git apply --check` on `f4882be1` after
     patches 1-5 rc 0; `cargo fmt --all -- --check` rc 0 with all six applied);
  7. `/scratch/cache/arch-me-24w/logs/me-24word.patch` (318 lines, sha256
     `a28d5652c1ad28150306f1f5bd9ce4c5418746581e30af811737828f068b7c14`; `git apply --check` on `f4882be1` after
     patches 1-6 rc 0; `cargo fmt --all -- --check` rc 0 with all seven applied).
  Transcribe them in that order (each patch touches `crates/me-cli/src/main.rs` and
  `crates/me-cli/tests/argv_secret_guard.rs` only; none adds a file).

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
5. **Phrase whose checksum fails (MBG-W4).** A one-token BIP-39 phrase that no checksum verifies is placed by no
   candidate, so clap echoes it at rc 64 on `me`, `me ndef` and `me bundle`, and `--in=<phrase>` echoes it in the read
   error at rc 32 (729 rows: base 513 echoed). The unquoted run of such words got MBG-W3, whose file command fails as
   printed (rc 2, "not a form this container can place"); on `5def8520` the run's `argv_refusal` printed the same
   command (the older defect; non-secret Important `me-argv-word-run-bad-checksum-remedy`). Source: § phrase-checksum
   residue.
6. **Phrase over several tokens, cut to four letters or with one word off (MBG-W6).** An unquoted comma list reaches
   clap as one word, two quoted halves as six, and an abbreviated or misspelled phrase whole (264 of 414 rows echoed
   on the W4 tree). Source: § phrase residue.
7. **A record as an option's value (MBG-W5).** Under `--allow-argv-secret` a record placed as written in an option's
   value slot of `sysw pack` or `seal` (`--in <ms1>`, `--out <ms1>`, `--expect <ms1>`) was lifted and then echoed by
   the reader (rc 32) or clap or the `--expect` parser (rc 64), or became a file name (rc 0): 80 of 115 rows. Without
   the override W1 printed "`me sysw pack --allow-argv-secret` proceeds" for `sysw pack --in <ms1>`, which echoed the
   card at rc 32: a printed remedy that fails as printed. Source: § flag slot.

## 2. Fix shape (transcribe the eight patches in order: `me-residue`, `me-phrasesum`, `me-phraseres`, `me-flagslot`, `me-w3w4`, `me-indel`, `me-24word`, `me90-i1`)

- New `argv_ms1_inside(cand)` (patch `:29-47`): true when the candidate with every non-ASCII-alphanumeric dropped
  starts `ms1` and verifies, or when for some `ms1` at index j>0 with only ASCII letters and digits before it,
  `cand[j..]` verifies. "Verifies" = `ms_codec::codex32::Codex32String::from_string(..).is_ok()` (BIP-93 length and
  13-character BCH checksum).
- New `argv_phrase_cover(text)` (patch 5, § w3/w4 window): reads every run of ASCII letters and gives One, Several
  or None. `argv_candidates` carries card forms only; a BIP-39 phrase is read by `argv_phrase_cover` alone.
- `argv_refusal_unplaced` takes a `subject` instead of `i` (patch `:111-139`); W3's parenthetical changes (§4).
- `argv_secret_guard`: the word run is no longer filtered by `overridden` and returns `argv_refusal_unplaced`
  (patch `:152-181`); the ms1 arm is `argv_ms1_shaped(c) || argv_ms1_inside(c)` (patch `:182-206`).
- Comments in the patch replace `:913-918@f4882be1` (the override comment) and the doc comment above the guard;
  they are not holder-visible.
- Patches 2-4 (§ phrase-checksum residue, § phrase residue, § flag slot) add, in this order: `argv_word_window`,
  `argv_refusal_not_a_phrase` (MBG-W4) and two guard arms (the run arm gives W3 or W4; the per-token arm is last);
  `argv_names_word`, `argv_near_phrase`, `argv_refusal_near_phrase` (MBG-W6) and a cross-token arm after the per-token
  loop; `argv_option_slot`, `argv_refusal_option_value` (MBG-W5) and a branch in the as-written arm before the
  `overridden` check; two help-string clauses.
- Patch 5 (§ w3/w4 window) adds `ARGV_PHRASE_SLACK`, `ArgvPhrases`, `argv_phrase_cover`, `argv_letter_runs` and
  `argv_refusal_phrases` (MBG-W10); removes `argv_phrase_windows`; renames `argv_near_phrase` to `argv_near_phrases`
  (it returns every stretch, in argv order); changes `argv_candidates` and `argv_secret_guard` (the one-token, run and
  cross-token arms read `argv_phrase_cover`; the as-written arm prints "proceeds" only when the override proceeds); doc
  comments only on `argv_word_window` and `argv_refusal_not_a_phrase`.
- Patch 6 (§ w3/w4 window, architect-me-residue-indel-1208) removes `ARGV_PHRASE_SLACK`; changes `argv_phrase_cover`
  (One: a window of every list word; Several: windows tiling every list word); adds `argv_segments` (the segments
  `argv_near_phrases` already built, now shared) and `argv_judged` (the run and cross-token arms' text and subject
  range); the run and cross-token arms call `argv_judged`. Tests: 5 added, 1 renamed and reworked
  (`a_phrase_with_a_label_off_the_list_keeps_the_unplaced_remedy`), 2 rows and 1 comment changed to labels off the
  list (`my wallet: `, `mnemonic `).
- Patch 7 (§ w3/w4 window, architect-me-residue-24word-1208) adds `ArgvPhrases::OneOrTwo` (One by a 24-word window
  whose two 12-word halves are placed windows too) and `argv_refusal_one_or_two` (MBG-W11); the one-token, run and
  cross-token arms give MBG-W11 for it; three comments name MBG-W11. Tests: 3 added (§ 6 patch 7 table), helpers
  `synthetic`, `twelve_and_twelve_that_verify_as_24`, `twenty_four_with_one_half_verifying`, consts `MBG_W11_WHAT`,
  `MBG_W11`; no existing test changed.
- Patch 8 (§ w3/w4 window Rows, coordinator `agent-reports/architect-me90-i1-1208.md`) adds `argv_rows` (Q1): the
  guard's lifted test, as-written arm, per-token cover and word window skip a row; `argv_near_phrases` names a
  stretch from its first to its last run that names a word. It adds `argv_foreign_run` and
  `argv_refusal_foreign_phrase` (Q2, MBG-W12), run after the cross-token arm; bip39 gains the `all-languages`
  feature (Cargo.lock unchanged) and every parse names `bip39::Language::English` (`sysw/mod.rs:489`,
  `sysw/passphrase.rs:76`, four test sites). Tests: 6 added (§ 6 patch 8 table), helpers `pack_as_printed`,
  `run_in_a_tempdir`, const `FOREIGN_WORDS`; one row of
  `the_as_written_refusal_says_proceeds_only_when_the_override_proceeds` changed (MBG-W3 "argument 4" becomes
  MBG-W10 "arguments 3 through 4": the two are rows of one text).

## 3. Spec delta (`design/SPEC_constellation_cli_uniformity.md` §6d, layer 2)

Old (the sentence spanning `:896-898@f4882be1`, from "characters;"; in the file each line is indented three
spaces, as list item 2's body; the architect rulings amend the replacement in turn: phrase-checksum Q2 replaces its
last two sentences, phrase-residue Q3 inserts one sentence and changes the last clause, flag-slot Q2 appends one,
w3/w4 Q1 changes the phrase sentence, indel Q1 rewrites it and 24word Q1 adds one clause to it):

    characters; text glued to its front, other punctuation inside it and shorter
    copies are not caught (me-argv-guard-ms1-residue). `--allow-argv-secret`
    lifts only a record `sysw pack` admits as written, so never this shape.

New (the seven architect texts applied in order; DECIDED: reflow the paragraph to its existing width, reason: layout only;
the sentence order is the one the rulings fix: residue Q4, then phrase-checksum Q2, phrase-residue Q3, flag-slot Q2,
w3/w4 Q1 (T8, one sentence changed), indel Q1 and 24word Q1 (the phrase sentence again)):

    characters. A card with text glued to its front or marks between its groups
    is caught when it verifies as BIP-93; such a copy that is also damaged, and
    shorter copies, are not (me-argv-guard-ms1-residue). A BIP-39 phrase is also
    read on a token's runs of ASCII letters: 12, 15, 18, 21 or 24 consecutive
    wordlist words, one space apart, that are every wordlist word of the text
    read, a run that is no wordlist word standing anywhere outside them (words
    typed as separate tokens, or as quoted rows that are not all such phrases,
    are read with the runs beside them, up to a flag,
    `me`'s own subcommand words or a record the override lifts); two or more
    such phrases side by side that together are every wordlist word of the text
    are refused as separate phrases, and 24 words that are one such phrase and
    also two 12-word ones are refused with the file for each reading (a 24-word record written exactly as `sysw pack` takes it is not read here: me-sysw-24-word-two-readings-notice). Twelve or
    more consecutive wordlist words that are no such
    phrase, in one token or as separate tokens, are refused as a damaged phrase.
    The runs are also read across tokens, up to a flag, `me`'s own subcommand
    words or a record the override lifts: twelve consecutive runs that are each
    a wordlist word or its first four or more letters, but for at most one, are
    refused as a phrase or a shortened or mistyped copy of one.
    `--allow-argv-secret` lifts only a record `sysw pack` admits as written, so
    never this shape, a phrase typed as separate words or rows, nor a damaged, shortened
    or mistyped phrase. It never lifts a record given as an option's value on
    `sysw pack` or `seal` (`--in <record>`); that is refused with or without it.
    Twelve or more consecutive words of one BIP-39 word list other than English
    (lowercased and NFKD-normalised, in one token or across tokens) are refused
    as a phrase in another language, with or without `--allow-argv-secret`; no
    `me` command takes one.

No other spec sentence changes. No CHANGELOG exists in this repo.

## 4. Printed texts and exit codes

All refusals exit 8 (EXIT_REFUSED), unchanged code.

1. **MBG-W3 parenthetical** (`main.rs:807-808@f4882be1`). Old: "(a BIP-39 phrase keeps one space between words)".
   New: "(a BIP-39 phrase is its words alone, one space apart)". Whole W3 sentence after the change:
   > "As written it is not a record `me sysw pack` takes, so `--allow-argv-secret` does not lift this refusal. Write the record alone on a line of a file, in lowercase, with nothing added around it (no label, quotes or punctuation) and no spaces or hyphens inside it (a BIP-39 phrase is its words alone, one space apart), and pass the file: me sysw pack --in records.txt --out p.bin"
2. **Word run** (`:924-933@f4882be1`): when `argv_phrase_cover` reads One phrase in the run's text (§ w3/w4 window;
   Several gives MBG-W10, None MBG-W4):
   first line unchanged ("me: arguments <a> through <b> on ARGV (arguments count from 0, and 0 is `me` itself) are
   SECRET key material. It can spend everything derived from it, forever."); the rest is MBG-W3's block instead of
   `argv_refusal`'s, with or without `--allow-argv-secret`. Exact stderr for `me sysw pack <12 words>` (a verifying
   phrase): `/scratch/cache/arch-me-residue/logs/q3-exact.txt` (first two lines: the subject line above, then
   "      Refused BEFORE the command line was parsed; nothing was read and nothing was written."). **Changed by
   architect-me-phrase-checksum-1208 Q1:** a run none of whose windows verifies gets MBG-W4 (item 7), never W3.
   **Changed again by architect-me-residue-w3w4-1208 Q1:** Several gives MBG-W10 (§ w3/w4 window). **Changed again
   by architect-me-residue-indel-1208 Q1:** the text judged is every run of the segment holding the run's last token
   (`argv_judged`), a flag's value token that has a run off the list left out (§ w3/w4 window). **And by
   architect-me-residue-24word-1208 Q1:** 24 words read both ways get MBG-W11 (item 10).
3. **Marked phrase:** "me: argument <i> on ARGV … is SECRET key material. It can spend everything derived from it,
   forever." plus MBG-W3 (the existing r2 arm; nothing new).
4. **Glued or marked ms1:** the existing MBG-W1 / MBG-W2 block (`argv_refusal_ms1_shaped`, `:769@f4882be1`),
   unchanged text.
5. **W1 clause** (`:760@f4882be1`). Old: "That flag is declared on `sysw pack` alone, so it does not buy past this
   refusal anywhere else." New: "That flag is declared on `sysw pack` and `seal` alone, so it does not buy past
   this refusal anywhere else."
6. **Marked phrase with a window that verifies, spread over tokens:** the same first line with the position(s) of the
   stretch ("argument <i> ... is" or "arguments <a> through <b> ... are") plus MBG-W3 (patch 3 uses the existing
   `argv_refusal_unplaced`). Nothing new in text.
7. **MBG-W4** (patch 2, `argv_refusal_not_a_phrase`; exit 8; not lifted by `--allow-argv-secret`). Used for: a token
   holding twelve or more consecutive wordlist runs that no window places as a phrase whose checksum verifies; an
   unquoted run of such words; twelve whole list words found by the cross-token rule (item 8);
   after patch 6 also a text where a window places a phrase but a wordlist word of the text lies outside it (None,
   § w3/w4 window). Exact stderr:
   `/scratch/cache/arch-me-phrasesum/logs/w4-exact.txt` (`<subject>` is "argument <i> on ARGV (arguments count from 0,
   and 0 is `me` itself) is" or "arguments <a> through <b> on ARGV (arguments count from 0, and 0 is `me` itself)
   are"):
   > "<subject> SECRET key material -- twelve or more BIP-39 words that are not a phrase whose checksum verifies (a damaged or mistyped copy of one). A phrase with a word wrong is easy to repair, and then it can spend everything derived from it, forever." then the shared "Refused BEFORE the command line was parsed; nothing was read and nothing was written." and "argv is public: ..." lines, then: "No `me` command takes these words, by any channel: `me sysw pack` and `me seal` place only a BIP-39 phrase whose checksum verifies, and `me`, `me ndef` and `me bundle` take no phrase. Check the words against your backup. `--allow-argv-secret` does not lift this refusal. Keep them off argv." then the existing purge block.
   Changed 2026-12-25 (me-argv-rows-beside-a-label-get-w4): the bracket now reads "(a copy of one that is damaged or
   mistyped, or has an extra word beside it)". The rest is as above.
8. **MBG-W6** (patch 3, `argv_refusal_near_phrase`; exit 8; not lifted). Used for: twelve consecutive letter runs of
   argv, read across tokens, each a BIP-39 word or its first four or more letters but for at most one, with no
   twelve whole list words among them (whole words: `argv_phrase_cover` gives W3 for One, W10 for Several, else W4). Exact stderr:
   `/scratch/cache/arch-me-phraseres/logs/w6-exact.txt`:
   > "<subject> SECRET key material -- twelve or more words, each a BIP-39 word or its first four or more letters, but for at most one (a shortened or mistyped copy of a phrase). Words cut short are easy to complete and one wrong word is easy to repair, and then it can spend everything derived from it, forever." then the shared "Refused BEFORE ..." and "argv is public: ..." lines, then: "No `me` command takes these words, by any channel: `me sysw pack` and `me seal` place only a BIP-39 phrase whose words are written in full and whose checksum verifies, and `me`, `me ndef` and `me bundle` take no phrase. Check the words against your backup. `--allow-argv-secret` does not lift this refusal. Keep them off argv." then the purge block. It prints no command (four-letter MN from a file gives rc 2).
9. **MBG-W5** (patch 4, `argv_refusal_option_value`; exit 8; with or without `--allow-argv-secret`). Used for a token
   `classify` places as written when argument i is the value of a long option that takes a value on `sysw pack` or
   `seal` (argv starts literally `seal` or `sysw pack`; argv[i-1] is exactly `--<name>`, read from `Cli::command()`;
   no bare `--` between the subcommand and i). It returns before the `overridden` check. Exact stderr:
   `/scratch/cache/arch-me-flagslot/logs/w5-exact.txt` (`<what>` is the existing class wording; `<option>` is the
   declared name from clap, never argv bytes):
   > "me: argument <i> on ARGV (arguments count from 0, and 0 is `me` itself) is <what>." then "Refused BEFORE ..." and "argv is public: ..." lines, then: "It was given as the value of `<option>`, and `--allow-argv-secret` lifts only a record given on its own, never an option's value, so it does not lift this refusal. Write the record alone on a line of a file and pass the file:" and "    me sysw pack --in records.txt --out p.bin" then the purge block.
   Options (read from `-h`): pack `--in --out --passphrase-words --expect --iterations --as`; seal `--in --plaintext
   --out --iterations`. Without the override all 115 probe rows give W5: 65 because the slot is the first
   forbidden token, and 50 because a positional record comes first and the override would not proceed for them (the
   as-written arm gives the refusal the override would reach, § flag slot Rule).
10. **MBG-W11** (patch 7, `argv_refusal_one_or_two`; exit 8; with or without `--allow-argv-secret`). Used where
   `argv_phrase_cover` reads One by a 24-word window whose two 12-word halves are placed windows too (one token, the
   unquoted run, across tokens; § w3/w4 window). Exact stderr: `/scratch/cache/arch-me-24w/logs/w11-exact.txt`
   (`me sysw pack --out p.bin` and 24 such words unquoted, so "arguments 5 through 28 ... are"):
   > "<subject> SECRET key material -- 24 BIP-39 words that read two ways, and both verify: as one 24-word phrase, and as two 12-word phrases, one after the other. Each can spend everything derived from it, forever." then the shared "Refused BEFORE ..." and "argv is public: ..." lines, then: "Check your backup: the words cannot tell which you hold, and written the other way they pack a different seed. If it is one 24-word phrase, write the 24 words alone on one line of a file; if it is two 12-word phrases, write the first 12 alone on one line and the last 12 alone on the next. Write them in lowercase, with nothing added around them (no label, quotes or punctuation; a BIP-39 phrase is its words alone, one space apart), and pass the file:" and "    me sysw pack --in records.txt --out p.bin" and "`--allow-argv-secret` does not lift this refusal." then the purge block. The one command runs as printed for both files (rc 0: one record, or two).

11. **MBG-W12** (patch 8, `argv_refusal_foreign_phrase`; exit 8; with or without `--allow-argv-secret`). Used where
   `argv_foreign_run` finds twelve or more consecutive words of one BIP-39 list other than English, after the
   English arms. Exact stderr: `/scratch/cache/arch-me90-i1/logs/w12-exact.txt` (`me sysw pack --out p.bin` and
   twelve French words quoted, so "argument 5 ... is"):
   > "<subject> SECRET key material -- twelve or more words of a BIP-39 word list other than English (a phrase in another language, or a copy of one). Such a phrase can spend everything derived from it, forever." then the shared "Refused BEFORE ..." and "argv is public ..." lines, then "No `me` command takes these words, by any channel: `me sysw pack` and `me seal` place only an English BIP-39 phrase, and `me`, `me ndef` and `me bundle` take no phrase. `--allow-argv-secret` does not lift this refusal. Keep them off argv." and the purge recipe.

### 4.1 Proposed WORDING_REVIEW rows (listed, not committed; master list mnemonic-refugium `design/WORDING_REVIEW.md`; seven entries, direct-pushed
in this order after the MBG-W1..W3 entry at `:3024-3027`)

    ### FIX_me_argv_guard_residue, me (1 wording changed, MBG-W3; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W3** (amended; me pre-parser argv guard, token `classify` places only through a normalised candidate or a phrase window, and the unquoted word run; source: coordinator agent-reports/architect-me-argv-residue-1208.md Q1, Q3; status: DECIDED by the architect, 2026-12-08): > "As written it is not a record `me sysw pack` takes, so `--allow-argv-secret` does not lift this refusal. Write the record alone on a line of a file, in lowercase, with nothing added around it (no label, quotes or punctuation) and no spaces or hyphens inside it (a BIP-39 phrase is its words alone, one space apart), and pass the file: me sysw pack --in records.txt --out p.bin"

The W1 clause (§4 item 5) and the two `--help` strings (§5) are wording changes without an MBG id; DECIDED: list
them in the same WORDING_REVIEW entry as plain lines under the MBG-W3 row (reason: the entry is per FIX doc, and
they are the architect's texts, not new wording).

    - (W1 clause, me argv_refusal; source: architect-me-argv-residue-1208 Q3 Nit; DECIDED by the architect): > "That flag is declared on `sysw pack` and `seal` alone, so it does not buy past this refusal anywhere else."
    - (me seal / sysw pack `--allow-argv-secret` help; source: architect-me-argv-residue-1208 Q3 and architect-me-flag-slot-1208 Q2; DECIDED by the architect): > "Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it and given on its own, not as an option's value." (sysw pack adds " (ruling 2026-08-26)" before the period)
    - (MBG-W3 note, no text change beyond the parenthetical above; source: architect-me-phrase-checksum-1208 Q1, changing architect-me-argv-residue-1208 Q3; DECIDED by the architect): the unquoted word run gets MBG-W3 only when one of its windows verifies, otherwise MBG-W4.

Five more entries (the architects' rows, verbatim; the ids W4, W5, W6, W10, W11 are kept as ruled):

    ### FIX_me_argv_guard_bip93, me, phrase checksum (1 wording, MBG-W4; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W4** (me pre-parser argv guard, twelve or more wordlist words no window places as a phrase whose checksum verifies, in one token or as an unquoted run; source: coordinator agent-reports/architect-me-phrase-checksum-1208.md Q1; status: DECIDED by the architect, 2026-12-08): > "me: argument <i> on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET key material -- twelve or more BIP-39 words that are not a phrase whose checksum verifies (a damaged or mistyped copy of one). A phrase with a word wrong is easy to repair, and then it can spend everything derived from it, forever. … No `me` command takes these words, by any channel: `me sysw pack` and `me seal` place only a BIP-39 phrase whose checksum verifies, and `me`, `me ndef` and `me bundle` take no phrase. Check the words against your backup. `--allow-argv-secret` does not lift this refusal. Keep them off argv."

    ### architect-me-flag-slot-1208, me (1 wording added, MBG-W5; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W5** (new; me pre-parser argv guard, a record `classify` places as written given as the value of an option of `sysw pack` or `seal` that takes a value, with or without `--allow-argv-secret`; source: coordinator agent-reports/architect-me-flag-slot-1208.md Q1; status: DECIDED by the architect, 2026-12-08): > "It was given as the value of `<option>`, and `--allow-argv-secret` lifts only a record given on its own, never an option's value, so it does not lift this refusal. Write the record alone on a line of a file and pass the file: me sysw pack --in records.txt --out p.bin"

    ### architect-me-phrase-residue-1208, me (1 wording added, MBG-W6; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W6** (new; me pre-parser argv guard, twelve consecutive letter runs of argv, read across tokens, each a BIP-39 word or its first four or more letters but for at most one, with no twelve whole words among them; exit 8, not lifted by `--allow-argv-secret`; source: coordinator agent-reports/architect-me-phrase-residue-1208.md Q1; status: DECIDED by the architect, 2026-12-08): > "me: arguments <a> through <b> on ARGV (arguments count from 0, and 0 is `me` itself) are SECRET key material -- twelve or more words, each a BIP-39 word or its first four or more letters, but for at most one (a shortened or mistyped copy of a phrase). Words cut short are easy to complete and one wrong word is easy to repair, and then it can spend everything derived from it, forever. … No `me` command takes these words, by any channel: `me sysw pack` and `me seal` place only a BIP-39 phrase whose words are written in full and whose checksum verifies, and `me`, `me ndef` and `me bundle` take no phrase. Check the words against your backup. `--allow-argv-secret` does not lift this refusal. Keep them off argv."

    ### architect-me-residue-w3w4-1208, me (1 wording added, MBG-W10; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W10** (me pre-parser argv guard, BIP-39 words holding two or more phrases whose checksums verify side by side and no one phrase, in one token, as an unquoted run or across tokens; source: coordinator agent-reports/architect-me-residue-w3w4-1208.md Q1; status: DECIDED by the architect, 2026-12-08): > "me: <position(s)> SECRET key material -- BIP-39 words that hold two or more phrases whose checksums verify, one after another, and no one phrase across them all. Each can spend everything derived from it, forever. … If they are separate phrases, write each alone on its own line of a file, in lowercase, with nothing added around it (a BIP-39 phrase is its words alone, one space apart), and pass the file: me sysw pack --in records.txt --out p.bin If they are one longer phrase, a word is wrong: check the words against your backup. `--allow-argv-secret` does not lift this refusal."
    - (MBG-W3 note, no text change; source: architect-me-residue-indel-1208 Q1, changing architect-me-residue-w3w4-1208 Q1 and architect-me-bip93-r2-1208 Q1's labelled rows; DECIDED by the architect): a phrase gets MBG-W3 only when one placed phrase holds every BIP-39 word of the text judged, so its printed command packs what the holder typed; a label off the list (`my wallet:`) keeps W3, a label holding a list word (`seed:`, `phrase`) gets MBG-W4; 24 words whose 12-word halves are placed phrases too get MBG-W11 (architect-me-residue-24word-1208 Q1); otherwise MBG-W10 or MBG-W4. The subject names every argument of the text judged that holds a BIP-39 word.
    - (W1 note, no text change; source: architect-me-residue-w3w4-1208 Q2; DECIDED by the architect): W1's "proceeds" is printed only when the guard would pass with the override; otherwise the refusal the override reaches is printed instead.

    ### architect-me-residue-24word-1208, me (1 wording added, MBG-W11; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W11** (new; me pre-parser argv guard, 24 BIP-39 words that one placed phrase holds and whose 12-word halves are placed phrases too, in one token, as an unquoted run or across tokens; exit 8, not lifted by `--allow-argv-secret`; source: coordinator agent-reports/architect-me-residue-24word-1208.md Q1; status: DECIDED by the architect, 2026-12-08): > "me: <position(s)> SECRET key material -- 24 BIP-39 words that read two ways, and both verify: as one 24-word phrase, and as two 12-word phrases, one after the other. Each can spend everything derived from it, forever. … Check your backup: the words cannot tell which you hold, and written the other way they pack a different seed. If it is one 24-word phrase, write the 24 words alone on one line of a file; if it is two 12-word phrases, write the first 12 alone on one line and the last 12 alone on the next. Write them in lowercase, with nothing added around them (no label, quotes or punctuation; a BIP-39 phrase is its words alone, one space apart), and pass the file: me sysw pack --in records.txt --out p.bin `--allow-argv-secret` does not lift this refusal."

The ids W10 and W11 follow clap-echo's W7..W9; the coordinator may renumber. --help and tk manual: no change (`48-me.md:43@3c0d2abe` names no refusal wording).

Example (one W10 refusal, arguments 5 through 28, `/scratch/cache/arch-me-w3w4/logs/w10-exact.txt` byte for byte; the entry above
quotes the family with placeholders and an elision, as the W4 to W6 rows do):

```
me: arguments 5 through 28 on ARGV (arguments count from 0, and 0 is `me` itself) are SECRET key material -- BIP-39 words that hold two or more phrases whose checksums verify, one after another, and no one phrase across them all. Each can spend everything derived from it, forever.
      Refused BEFORE the command line was parsed; nothing was read and nothing was written.
      argv is public: /proc, `ps` and your shell history all keep a copy, so the argument parser must not be allowed to echo it back in an error message.
      If they are separate phrases, write each alone on its own line of a file, in lowercase, with nothing added around it (a BIP-39 phrase is its words alone, one space apart), and pass the file:
          me sysw pack --in records.txt --out p.bin
      If they are one longer phrase, a word is wrong: check the words against your backup. `--allow-argv-secret` does not lift this refusal.

      TO PURGE WHAT ALREADY LEAKED -- match on the COMMAND, never on the secret, or you type it into history a second time. Run ALL of the steps: your shell is still holding that entry in MEMORY, so editing the history FILE alone changes nothing and the entry is written back when you exit.
          zsh:    fc -W; sed -i '/\bme sysw pack\b/d' "$HISTFILE"; h=$HISTSIZE; HISTSIZE=0; HISTSIZE=$h; fc -R
          bash:   history -w; sed -i '/\bme sysw pack\b/d' "$HISTFILE"; history -c; history -r
          fish:   history clear-session
          (fish's recipe clears the whole session's history, not just the leaked line -- unrelated commands from this shell go with it, and entries from EARLIER fish sessions are not reached, so run it in the shell that leaked. Every `history delete` spelling has to be handed the secret to match on at a prompt that records it, and --prefix blocks on that prompt without deleting anything.)
          and `shred -u` any file you pasted it from.
      (On zsh, `history -d` does NOT delete -- -d prints timestamps. It would report success and purge nothing. Editing the file on its own is the SAME trap, measured on stock zsh 5.9.2 and bash 5: the entry is only in memory, sed exits 0 having changed a file that never held it, and the shell saves it at exit anyway.)
```

    ### architect-me90-i1-1208, me (1 wording added, MBG-W12; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W12** (new; me pre-parser argv guard, twelve or more consecutive words of one BIP-39 word list other than English, lowercased and NFKD-normalised, in one token or across tokens; exit 8, not lifted by `--allow-argv-secret`; source: coordinator agent-reports/architect-me90-i1-1208.md Q2; status: DECIDED by the architect, 2026-12-08): > "me: <position(s)> SECRET key material -- twelve or more words of a BIP-39 word list other than English (a phrase in another language, or a copy of one). Such a phrase can spend everything derived from it, forever. … No `me` command takes these words, by any channel: `me sysw pack` and `me seal` place only an English BIP-39 phrase, and `me`, `me ndef` and `me bundle` take no phrase. `--allow-argv-secret` does not lift this refusal. Keep them off argv."

The W5, W6 and W10 entries sit under their architect headings (the architects' own); DECIDED: keep each heading as the
architect wrote it (reason: the rows are the architects' texts; no renaming).

## 5. Lockstep

### 5.1 me's own texts

- `crates/me-cli/src/main.rs:210@f4882be1` (seal). Old: `/// Proceed even though a record on ARGV is secret or bearer material.`
  New (final, with flag-slot Q2's clause): `/// Proceed even though a secret or bearer record was passed on argv, if it` /
  `/// is written exactly as \`sysw pack\` takes it and given on its own, not as an` / `/// option's value.`
- `crates/me-cli/src/main.rs:440@f4882be1` (sysw pack). Old: `/// Proceed even though a record was passed on argv (ruling 2026-08-26).`
  New (final): `/// Proceed even though a secret or bearer record was passed on argv, if it` /
  `/// is written exactly as \`sysw pack\` takes it and given on its own, not as an` / `/// option's value (ruling 2026-08-26).`
- Measured `-h` on the combined scratch-GREEN binary (four patches; patches 5 to 7 change no help text; clap drops the final period; identical to the
  flag-slot architect's `/scratch/cache/arch-me-flagslot/logs/help-h.txt`; the residue-only text, without the
  clause, is superseded):

      --allow-argv-secret        Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it and given on its own, not as an option's value
      --allow-argv-secret            Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it and given on its own, not as an option's value (ruling 2026-08-26)

- me docs: none. `README.md:172-174@f4882be1` ("a `tx:` record or secret material there is refused unless
  `--allow-argv-secret`") holds as the architect rules; me has no `docs/manual`.

### 5.2 Toolkit companion PR (mnemonic-toolkit, lands AFTER the me PR; anchors re-read at tk `3c0d2abe`)

The me builder opens it (or the coordinator dispatches it); it closes tk FOLLOWUPS `tk-48me-allow-argv-flag-rows`.

1. `docs/manual/src/40-cli-reference/48-me.md:201@3c0d2abe`.
   Old: ``| `--allow-argv-secret` | Proceed even though a record was passed on argv (ruling 2026-08-26) |``
   New (one final text; the residue text merged with flag-slot Q2's clause): ``| `--allow-argv-secret` | Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it and given on its own, not as an option's value (ruling 2026-08-26) |``
2. `docs/manual/src/40-cli-reference/48-me.md:333@3c0d2abe`.
   Old: ``| `--allow-argv-secret` | Proceed even though a record on ARGV is secret or bearer material |``
   New (final): ``| `--allow-argv-secret` | Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it and given on its own, not as an option's value |``
3. `docs/manual-gui/src/74-me/744-seal.md:20@3c0d2abe`.
   Old: "Checkbox. Proceed even though a record on ARGV is secret or bearer material. **Not shown in the form.** …"
   New (final): "Checkbox. Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it and given on its own, not as an option's value. **Not shown in the form.** …" (rest of the line unchanged)
4. `docs/manual-gui/src/74-me/745-sysw-pack.md:30@3c0d2abe`.
   Old: "Checkbox. Proceed even though a record was passed on argv (ruling 2026-08-26). **Not shown in the form.** …"
   New (final): "Checkbox. Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it and given on its own, not as an option's value (ruling 2026-08-26). **Not shown in the form.** …" (rest unchanged)
5. **DECIDED (not in the architect's list):** the two outline bullets that carry the same help text change too
   (reason: they mirror the flag's help line on the same page, and leaving them would contradict items 3-4).
   - `744-seal.md:11@3c0d2abe`. Old: ``- [`--allow-argv-secret`](#me-seal-allow-argv-secret) — Proceed even though a record on ARGV is secret or bearer material``
     New (final): ``- [`--allow-argv-secret`](#me-seal-allow-argv-secret) — Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it and given on its own, not as an option's value``
   - `745-sysw-pack.md:11@3c0d2abe`. Old: ``- [`--allow-argv-secret`](#me-sysw-pack-allow-argv-secret) — Proceed even though a record was passed on argv (ruling 2026-08-26)``
     New (final): ``- [`--allow-argv-secret`](#me-sysw-pack-allow-argv-secret) — Proceed even though a secret or bearer record was passed on argv, if it is written exactly as `sysw pack` takes it and given on its own, not as an option's value (ruling 2026-08-26)``
6. `48-me.md:43@3c0d2abe` (the "Secrets on argv" row): unchanged by Q1-Q3 (architect: "proceeds only for a record
   written as `sysw pack` takes it" already covers separate words) and by all six later rulings (phrase-checksum Q2,
   phrase-residue Q3, flag-slot Q2, w3/w4 Q1, indel Q1, 24word Q1: each ruled it unchanged, tie goes to the smaller text; flag-slot: "is a necessary
   condition and still true"). No other tk row changes.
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

### RED rows, patch 5 (§ w3/w4 window; coordinator `agent-reports/architect-me-residue-w3w4-1208.md`)

Run on base = `5def8520` + patches 1-4 (architect's scratch commit `aaf004bf`), tests added; GREEN on patch 5. The
numbers in the first column are this table's own (the architect's `fixtexts.md` T10, verbatim). RED log
`/scratch/cache/arch-me-w3w4/logs/red-base.log` (`39 tests run: 34 passed, 5 failed`: rows 1 to 5; rows 6 to 8 are
pins that pass on base); GREEN `green-guard.log` (`39 tests run: 39 passed`).

| # | test (new) | base result | GREEN |
|---|---|---|---|
| 1 | `a_damaged_long_phrase_is_refused_as_not_a_phrase_though_a_window_verifies` | `78 of 78 rows:` first `me ["sysw", "pack", "--out", ".../p.bin"] unquoted=false: rc Some(8): me: argument 5 on ARGV ... is SECRET key material. It can spend everything derived from it, forever.` | pass |
| 2 | `a_word_off_the_list_beside_a_run_counts_against_it` | `rc Some(8): me: arguments 9 through 22 on ARGV ...` (W3) | pass |
| 3 | `phrases_side_by_side_get_their_own_refusal_whose_command_runs` | `rc Some(8): me: arguments 5 through 28 ... are SECRET key material. It can spend everything derived from it,` (W3) | pass; printed command rc 0, p.bin written |
| 4 | `the_as_written_refusal_says_proceeds_only_when_the_override_proceeds` (Q2) | `me ["sysw", "pack", MN, "--in", MN]: rc Some(8): me: argument 3 on ARGV ...` (W1 with "proceeds") | pass |
| 5 | `a_damaged_phrase_split_by_a_colon_is_refused_as_not_a_phrase` | `rc Some(8): me: argument 5 on ARGV ... It can spend everything derived from it, forever.` (W3) | pass |
| 6 | `a_dash_prefixed_damaged_phrase_is_refused_by_its_own_token` (Q3 pin A) | pass (pin) | pass; killed by plant P5 |
| 7 | `the_override_does_not_lift_a_run_before_a_later_secret` (Q3 pin B) | pass (pin) | pass; killed by plant P3 |
| 8 | `a_phrase_with_a_label_of_two_words_keeps_the_unplaced_remedy` (renamed and reworked by patch 6: row 6 of the patch-6 table) | pass (pin) | pass; killed by slack 1 |

Plants (`plants.log`, each rc 100): 8 of 8 killed (P3-run-lifted, P5-no-token-W4, run-alone, slack-large, slack-1,
no-W10, no-I2, cands-mnemonic).

### RED rows, patch 6 (§ w3/w4 window; coordinator `agent-reports/architect-me-residue-indel-1208.md`)

Run on base = `f4882be1` + patches 1-5 (architect's scratch commit `4cf86b7d`), tests of patch 6 added; GREEN on
patch 6 (scratch commit `31a25edf`). RED log `/scratch/cache/arch-me-indel/logs/red-base.log` (`44 tests run: 38
passed, 6 failed`: rows 1 to 6); GREEN `guard-fix-final.log` (`44 tests run: 44 passed, 0 skipped`).

| # | test | base (patches 1-5) | patch 6 |
|---|---|---|---|
| 1 | `a_phrase_with_a_word_left_out_or_added_is_refused_as_not_a_phrase` (new; 133 copies, 532 rows) | `502 of 532 rows`, each MBG-W3 | every row MBG-W4, no W3, no W10, nothing echoed |
| 2 | `a_phrase_with_a_label_on_the_list_is_refused_as_not_a_phrase` (new) | `seed: abandon abando unquoted=false: rc Some(8)` (MBG-W3) | MBG-W4, one token and unquoted |
| 3 | `a_run_judged_whole_is_refused_as_not_a_phrase` (new) | `fem ale`: `arguments 12 through 23 ... are SECRET key material.` (W3); `M L abandon`: W10 | MBG-W4 for all three |
| 4 | `two_phrases_are_named_from_first_to_last_argument` (new; Q2) | `me: arguments 6 through 17` and `arguments 5 through 16` | `arguments 5 through 17` and `arguments 5 through 29` |
| 5 | `an_option_value_beside_a_phrase_is_not_read_as_its_words` (new) | `/home/seed/card.bin: ... twelve or more BIP-39 words that are not` (W4) | MBG-W3 |
| 6 | `a_phrase_with_a_label_off_the_list_keeps_the_unplaced_remedy` (renamed from `..._of_two_words_...`; `my cold storage backup words:` added) | `my bitcoin wallet: l: ... twelve or more BIP-39 words that are not` (W4) | MBG-W3 for every label |

Plants (`/scratch/cache/arch-me-indel/logs/plants.log`, each rc 100, main.rs restored byte for byte): 7 of 7 killed:
P1 old slack (4 fail), P2 tiling skips list words (6), P3 no `placed` guard (33), P4 One counts every run (5),
P5 text judged = near stretch (6), P6 subject not widened (1: row 4), P7 no option-value drop (4).

### RED rows, patch 7 (§ w3/w4 window; coordinator `agent-reports/architect-me-residue-24word-1208.md`)

Run on base = `f4882be1` + patches 1-6 (architect's scratch commit `f6d92720`), tests of patch 7 added; GREEN on
patch 7 (scratch commit `e10c65f3`). RED log `/scratch/cache/arch-me-24w/logs/red6.log` (`47 tests run: 45 passed,
2 failed`: rows 1 and 2; row 3 is a control that passes on base); GREEN `guard-green7b.log` (`47 tests run: 47
passed, 0 skipped`).

| # | test (new) | base (patches 1-6) | patch 7 |
|---|---|---|---|
| 1 | `a_24_word_text_that_is_also_two_12_word_phrases_gets_both_readings` (unquoted, quoted, off-list label, halves on two lines of one token, comma per word; 5 leads; 25 rows) | `25 of 25 rows:`, each MBG-W3 (`arguments 5 through 28 on ARGV ... are SECRET key material. It can spend everything derived from it,`) | every row MBG-W11 with its file line; no W3, W10 or W4; no "proceeds"; nothing echoed or written |
| 2 | `both_readings_of_a_24_word_text_pack_as_the_refusal_prints` | MBG-W3's block, no MBG-W11 | the printed command rc 0 with the 24 words on one line (one record) and with the halves on two lines (two records) |
| 3 | `a_24_word_phrase_without_two_verifying_halves_keeps_its_refusal` (control) | pass | pass: 24-word phrases with only the first or only the last half verifying, and the 4 public 24-word vectors, keep MBG-W3; `MNEMONIC` + `LEGAL12` keeps MBG-W10 |

Plants (`/scratch/cache/arch-me-24w/logs/plants.log`, each rc 100, main.rs restored byte for byte): 8 of 8 killed:
P1 no OneOrTwo (2 fail), P2 first half suffices (11), P3 second half suffices (1: row 3), P4 run arm gives W3 (2),
P5 one-token arm gives W10 (1), P6 cross-token arm gives W10 (1), P7 W11 drops the two-line reading (2), P8 W11
prints no command (2).

### RED rows, patch 8 (§ w3/w4 window Rows, MBG-W12; coordinator `agent-reports/architect-me90-i1-1208.md`)

Run on `5c487697` + `/scratch/cache/rv-me90-s2/added-tests.diff`, the tests of patch 8 added (and review-build-me90-s1's
RED2 row verbatim): `58 tests run: 51 passed, 7 failed` (`/scratch/cache/arch-me90-i1/logs/red-head-v8.log`); with
patch 8: `58 tests run: 58 passed` (`green-mine-v8.log`); toolchain 1.85.0.

| # | test | base | patch 8 |
|---|---|---|---|
| 1 | `a_phrase_typed_as_quoted_rows_is_judged_with_the_rows_beside_it` | MBG-W4 or a one-row MBG-W3 | MBG-W3/W10 naming both rows |
| 2 | `every_split_of_a_phrase_into_two_rows_names_both_rows` (rows >= 300) | MBG-W4 or a wrong-seed MBG-W3 | MBG-W3 "arguments 5 through 6"; the printed command packs, rc 0 |
| 3 | `phrases_as_written_beside_others_stay_records` | a mixed pair gets MBG-W1 naming one row | records stay records (rc 0 under the override); a mixed pair MBG-W10 |
| 4 | `a_verifying_row_and_the_rest_of_its_phrase_are_one_phrase` | MBG-W1 naming the 12-word row alone (argument 5) | MBG-W3 naming both rows; the 15 words pack |
| 5 | `a_phrase_in_another_bip39_list_is_refused` | no refusal; clap echoes | MBG-W12 on 6 surfaces × 6 shapes, no word echoed |
| 6 | `the_as_written_refusal_says_proceeds_only_when_the_override_proceeds` (row changed) | MBG-W3 argument 4 | MBG-W10 arguments 3 through 4 |
| 7 | `reviewer_s1_red2_verbatim` (scratch only, not in the patch) | fails | passes |

Control `eleven_words_of_another_list_pass_and_a_file_does_not_place_one` passes on both. Plants
(`/scratch/cache/arch-me90-i1/logs/plants.tsv`): 20 of 23 killed; the three survivors are graded in the architect
report (one-candidate rows, English read by the foreign arm, review-build-me90-s2's S4).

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

Logs under `/scratch/cache/fix-me-argv-residue-1208/`. These GREEN numbers are for Q1-Q3 only (patch 1); the six
later patches re-earn them: the RED rows of each are in its own section below (patches 5 to 7: the sub-sections above) and the combined run is § combined GREEN.

## 7. Tests

- New (appended after `the_printed_unplaced_remedy_command_runs_as_printed`, file ends
  `crates/me-cli/tests/argv_secret_guard.rs:875@f4882be1`): rows 1, 2, 3, 5 of §6, the negative pin, and the helper
  `marked_phrases()` (patch `:229-462`).
- Changed: `an_unquoted_run_of_twelve_words_is_refused` (`:323@f4882be1`) gains one assertion after `:346`
  (MBG_W3 present, "proceeds" absent).
- Unchanged and still passing with patch 1: every other test of the workspace (1020 of 1020; 1029 of 1029 with patches 1-4, 1037 of 1037 with patches 1-5, 1042 with patches 1-6 (1039 pass and the 3 Go oracles fail where `go` is not on PATH) and 1045 of 1045 with all seven and `go` on PATH, § combined GREEN), including
  `the_guard_refuses_nothing_it_should_not` (`:213`), `an_ms1_prefixed_path_or_short_token_is_not_refused_by_the_shape_rule`
  (`:833`) and `the_unplaced_remedy_works_as_printed_and_the_override_still_lifts` (`:746`).
- New by patches 2-7 (all appended to `crates/me-cli/tests/argv_secret_guard.rs`; patch 4's block sits before
  `marked_phrases`, the others at the end of the file; the test hunks of patches 2-5 and 7 add tests only, so they
  merge trivially; patch 6 also changes the rows named below):
  - patch 2: `a_phrase_whose_checksum_fails_is_refused_as_not_a_phrase` (`rows == 357`),
    `an_unquoted_run_whose_checksum_fails_gets_the_not_a_phrase_refusal`,
    `eleven_wordlist_words_in_a_token_are_not_refused_as_a_phrase` (negative pin; its final form is patch 3's),
    helpers `broken_phrases`, `broken_phrase_forms`, consts `MBG_W4`, `MBG_W4_WHAT`;
  - patch 3: `a_phrase_spread_over_several_tokens_is_refused` (`rows == 49`),
    `a_phrase_cut_to_four_letters_or_with_one_word_off_is_refused` (`rows == 189`),
    `the_override_keeps_phrases_written_as_records_apart` (control), helper `residue_surfaces`, consts `MBG_W6`,
    `MBG_W6_WHAT`; **changes** the pin above (two rows move out: twelve with one off the list, and a path holding eleven; three move in: `--in <eleven>`, ten with two runs off, twelve three-letter starts);
  - patch 4: `a_record_given_as_an_options_value_is_refused_with_or_without_the_override` (`rows == 250`),
    `a_record_given_on_its_own_after_a_flag_or_dashdash_is_still_lifted` (control),
    `the_printed_option_value_remedy_command_runs_as_printed`, helper `value_options`, const `MBG_W5`;
  - patch 5: the eight tests of the patch 5 RED table in § 6 (`a_damaged_long_phrase_is_refused_as_not_a_phrase_though_a_window_verifies`,
    `a_word_off_the_list_beside_a_run_counts_against_it`, `phrases_side_by_side_get_their_own_refusal_whose_command_runs`,
    `the_as_written_refusal_says_proceeds_only_when_the_override_proceeds`, `a_damaged_phrase_split_by_a_colon_is_refused_as_not_a_phrase`,
    `a_dash_prefixed_damaged_phrase_is_refused_by_its_own_token`, `the_override_does_not_lift_a_run_before_a_later_secret`,
    `a_phrase_with_a_label_of_two_words_keeps_the_unplaced_remedy`), helpers `verifies` and `damaged_with_a_verifying_window`,
    consts `VECTORS_24`, `VECTOR_NEEDLES`, `MBG_W10_WHAT`, `MBG_W10`, `LEGAL12`;
  - patch 6: the five new tests of the patch 6 RED table in § 6 (rows 1 to 5), helpers `echoes`, `long_phrases`,
    `left_out_or_added_with_a_verifying_window`, const `COPIES_LEFT_OUT_OR_ADDED`;
  - patch 7: the three tests of the patch 7 RED table in § 6, helpers `synthetic`, `twelve_and_twelve_that_verify_as_24`,
    `twenty_four_with_one_half_verifying`, consts `MBG_W11_WHAT`, `MBG_W11`.
- Changed existing tests across all seven patches (measured: patches 1-5 and 7 remove no line of the base test file;
  patch 6 removes one): `an_unquoted_run_of_twelve_words_is_refused` (one assertion added, patch 1), and by patch 6
  `a_record_placed_only_after_normalising_gets_its_own_remedy` (its `unplaced_forms()` row `seed: {MNEMONIC}`, base
  `:666`, becomes `my wallet: {MNEMONIC}`: `seed` is a list word, so that text now gets MBG-W4), patch 1's
  `marked_phrases()` row `("label, no colon", "phrase {MNEMONIC}")` becomes `"mnemonic {MNEMONIC}"`, and patch 5's
  `a_phrase_with_a_label_of_two_words_keeps_the_unplaced_remedy` is renamed and reworked
  `a_phrase_with_a_label_off_the_list_keeps_the_unplaced_remedy`. The word-run test that pins W3 uses the verifying
  `MNEMONIC`, which is why patch 2 changes none.
- Still passing in the combined run: all 1045 workspace tests (47 in this file), with `go` on PATH and
  `ME_REQUIRE_GO=1`; without `go` the 3 Go oracles fail (§ combined GREEN).
- Order: RED commit = the tests (after `cargo fmt`), then the GREEN commit = §2 code, §3 spec sentence, §5.1 help
  strings, `cargo fmt`. DECIDED: one RED/GREEN pair per patch, in patch order (residue, phrase-checksum,
  phrase-residue, flag-slot, w3w4, indel, 24word), so each pair's RED is the architect's measured RED (reason: the architects measured
  each on the tree its predecessors leave). The patches touch `crates/me-cli/src/main.rs` and `crates/me-cli/tests/argv_secret_guard.rs` only, so each GREEN commit is its patch's main.rs hunks (the help strings ride with patch 4). The SPEC §3 sentence is written once, in the GREEN commit of the last pair (24word), in its final form; no earlier commit changes a spec file. The combined result is the GREEN of the last pair.

## 8. Review class

`C/scripts/review-class.sh <wt> origin/master` with the scratch patch as a local commit (then reset):
`C other production (1 files): crates/me-cli/src/main.rs` and `D tests/docs/evidence (1 files):
crates/me-cli/tests/argv_secret_guard.rs` (the script's path lists are mr and rw paths). Class **A** by judgement,
overriding upward: it changes holder-facing refusal text (MBG-W3, W1, the word-run block, two `--help` strings) on
the secret-handling path, and it decides which argv values are refused before the parser can echo them. Review:
Opus slice on the new matchers (`argv_ms1_inside`, `argv_phrase_cover` (patch 5; it replaces `argv_phrase_windows`), `argv_word_window`, `argv_near_phrases` and
`argv_names_word`, `argv_option_slot`; false positives against `the_guard_refuses_nothing_it_should_not` and the
negative pins; false negatives against BIP-93 `:78` checksum and the BIP-39 wordlist, including BIP-39 `:73` for the
four-letter reading), plus a Sonnet static read. Class A is unchanged by patches 2-7: they add five more holder-facing
refusal texts (W4, W5, W6, W10, W11) on the same path. `review-class.sh` was not re-run on the combined patch (same two files).

## § phrase-checksum residue (MBG-W4; coordinator `agent-reports/architect-me-phrase-checksum-1208.md`, patch 2)

Changed prior ruling: architect-me-argv-residue-1208 Q3 ("the run gets MBG-W3"). An unquoted run gets MBG-W3 only when
one of its 12/15/18/21/24 windows verifies, otherwise MBG-W4 (changed again by architect-me-residue-w3w4-1208 Q1:
§ w3/w4 window). Reason (architect, C-class): for twelve `abandon` as
separate tokens W3 prints `me sysw pack --in records.txt --out p.bin`, which fails as printed (rc 2).

- **Row** `me-argv-guard-phrase-checksum-residue` (I, secret): closed by this PR (Brian 2026-12-08). A one-token BIP-39
  phrase whose checksum fails is placed by no candidate, so clap echoed it at rc 64 on `me`, `me ndef` and `me bundle`,
  and `--in=<phrase>` echoed it in the read error at rc 32. Non-secret I `me-argv-word-run-bad-checksum-remedy`
  (the unquoted run's printed command failed as printed) closed by the same patch.
- **Rule** (patch `:5-38`, `:84-133`). `argv_word_window(token)`: split the whole token on every non-ASCII-letter, as
  `argv_phrase_cover` does; true when 12 (`ARGV_PHRASE_RUN`) or more consecutive runs are words of the shipped list.
  It is the guard's last per-token arm, after as-written (W1), candidates (W3) and ms1 (W2), so a valid phrase keeps W1
  or W3, and an as-written record under `-A` is still lifted. Every form the residue windows read is covered (marks,
  comma and numbered lists, labels, UPPER, ZWSP, `--in=<v>`, `--in <v>`). The run arm judges its text by
  `argv_phrase_cover` (§ w3/w4 window): W3 for One, W10 for Several, else W4.
- **Text:** MBG-W4 (§4 item 7; exact stderr `/scratch/cache/arch-me-phrasesum/logs/w4-exact.txt`). Exit 8; the
  override does not lift it (no channel takes these words: from a file, twelve `abandon` gives rc 2 on pack, seal, ndef
  and bundle; a verifying phrase gives rc 0 on pack and seal and rc 2 on ndef, bundle and bare `me`).
- **Spec:** the §3 replacement (two sentences). **--help and manual:** no change from this ruling (`48-me.md:43`
  unchanged: its "proceeds only for a record written as `sysw pack` takes it" covers a damaged phrase). **WORDING_REVIEW:**
  the MBG-W4 entry (§4.1).
- **Measured** (architect, 9 surfaces: `me`, `me --out`, `ndef`, `ndef --out`, `bundle`, `pack`, `pack -A`, `seal`,
  `seal -A`): 27 one-token forms (Z12 and SW word-swapped, 11 mark forms each, plus Z15/18/21/24 and a Z24 comma list)
  x 9 surfaces x 3 shapes = 729 rows: base 0 refusals, 513 echoed (378 at rc 32, 135 at rc 64); fix 729 of 729 rc 8
  W4, 0 echoed, nothing written. Unquoted Z12/SW runs: 18 rows, W3 -> W4. MN controls unchanged (9 rows W3, file
  remedy rc 0). False positives: 1440 distinct doc argvs, 0 differ from base (`fp.log`); 670,799 doc lines read as one
  token each: 9 new lines, all test phrases or wordlist text, none an `me` argv (`phrase-fp2.log`); 800,000 random
  tokens, 0 hits. Cost unchanged (`ndef --in` with abandon x2000: 18.67 s -> 18.73 s; the cubic term pre-exists, filed as
  `me-argv-candidates-cubic`). Rejected: stop read errors echoing a missing path; reusing W3 or W2.
- **RED** (architect, `/scratch/cache/arch-me-phrasesum/logs/red.log`: tests as a scratch change on `5def8520` +
  `me-residue.patch`, `25 tests run: 23 passed, 2 failed`; log pastes the test names and first rows):

  | # | test | RED reason (pasted from red.log) | expected after the fix |
  | - | --- | --- | --- |
  | 6 | `a_phrase_whose_checksum_fails_is_refused_as_not_a_phrase` (new) | `357 of 357 rows:`; first `me  / broken 0, bare: rc Some(64): error: unrecognized subcommand 'abandon abandon … abandon'` | 17 forms (Z12 and SW x 8 marks, plus Z24) x 7 surfaces (with and without `-A`) x 3 shapes = `rows == 357`, each a guard refusal with MBG_W4_WHAT and MBG_W4, without MBG_W3 or "proceeds", no `abandon`/`ability` in any case, no file written; `parse_normalized` rejects both phrases |
  | 7 | `an_unquoted_run_whose_checksum_fails_gets_the_not_a_phrase_refusal` (new) | all 10 rows give W3: `rc Some(8): … arguments 5 through 16 on ARGV … As written it is not a record …` | Z12 and SW as tokens under pack, pack -A, seal -A, bundle and bare `me`: "through <last> on ARGV", W4, no W3 |
  | n | `eleven_wordlist_words_in_a_token_are_not_refused_as_a_phrase` (new; negative pin) | passes on base by design | not refused (final form: § phrase residue) |

  Plants (`plants.log`, each rc 100): all 9 killed (no one-token arm; `-A` lifts it; split on whitespace only; no case
  fold; run always W3; run always W4; window of 11; W4 drops "whose checksum verifies"; W4 arm before the as-written arm).
- Not run by the architect: `cargo test --doc`, go, e2e, cross jobs (the builder's gate).

## § phrase residue (MBG-W6; coordinator `agent-reports/architect-me-phrase-residue-1208.md`, patch 3)

Changed prior ruling: architect-me-phrase-checksum-1208 Q3, the pin
`eleven_wordlist_words_in_a_token_are_not_refused_as_a_phrase`: the rows "twelve with one off the list"
(`abandon` x11 + `abandn`) and "a path holding eleven" are now refused. Reason (architect): a phrase whose first or
last word is off the list is, letter for letter, eleven list words beside one other run, so no rule can refuse it and
keep that path readable; leaving it echoed is an unmet guarantee. The pin keeps: eleven alone, eleven after a flag, ten
with two runs off, twelve three-letter starts (final test text: patch 3 test hunk `@@ -1261`).

- **Row** `me-argv-guard-phrase-residue` (I, secret): closed by this PR. A phrase spread over argv tokens with marks
  (an unquoted comma list: clap echoes one word; two quoted halves: six words; numbered list), cut to its words' first
  four letters, or with one word off the list.
- **Rule** (`argv_near_phrase`, `argv_names_word`; patch 5 renames the first `argv_near_phrases` and has it return every
  stretch, in argv order, the arm judging the first; arm last, after the per-token loop, so every token keeps its
  wording). ASCII-letter runs of argv, lowercased, continue from token to token. A run *names* a word if it is a list
  word or has four or more letters and starts one (BIP-39 `bip-0039.mediawiki:73`, "enough to type the first four
  letters to unambiguously identify the word"). Refused: 12 consecutive runs with at most one naming no word; the
  stretch extends over following windows and names "argument i ... is" or "arguments a through b ... are". A stretch
  breaks at `me`'s leading subcommand words (`argv_surface`; `bundle` and `help` are list words), at a flag token (only
  the value after its first `=` is read) and at a token the override lifts as written.
- **Wording:** By `argv_phrase_cover` of the stretch's text: MBG-W3 for One, MBG-W10 for Several; for None, MBG-W4 if
  twelve whole list words in a row, else MBG-W6 (§4 item 8; exact stderr `/scratch/cache/arch-me-phraseres/logs/w6-exact.txt`). W4 is not used
  for the rest (its "not a phrase whose checksum verifies" is false for an abbreviated verifying phrase). Exit 8; no
  override: no channel takes these words split, shortened or damaged. A lifted token breaks the stretch: `-A`
  pack/seal + `"<MN>" "<abandon x23 art>"` rc 0 and writes, as on base.
- **Spec:** the §3 replacement (one inserted sentence, last clause changed). **--help and manual:** none (`48-me.md:43`
  unchanged; me README none). **WORDING_REVIEW:** the MBG-W6 entry (§4.1).
- **Measured** (architect, 13 multi-token + 11 one-token forms x 9 surfaces x {positional, `--in=`, `--in`} = 414 rows):
  base 264 echoed (154 rc 32, 110 rc 64); fix 414 of 414 rc 8 (63 W3, 18 W4, 333 W6), 0 echoed, nothing written. The
  `multi` rows of the checksum ruling: base echoes 10 of 45, fix 45 of 45 rc 8. `ctl` changes 2 rows, both now W6
  because a neighbour run is the twelfth (`pack --out p.bin "<abandon x11>"`: base rc 2; `ndef --in
  /x/<abandon-x11>.txt`: base rc 32). False positives: 1440 distinct doc argvs, 0 differ; 670,799 doc lines: 12 new
  lines, all prose or code, none an `me` argv (`phrase-fp3.log`); 800,000 random tokens, 0 hits; cost: at most +1.8 s at
  4000 tokens.
- **Left open (not in this PR):** `me-argv-guard-phrase-residue-2` (I, secret; clap echoes rc 64): two or more words off
  the list, words cut below four letters, words glued with no mark between them. Another architect is ruling on it
  separately; this PR neither fixes nor files it.
- **RED** (architect, `/scratch/cache/arch-me-phraseres/logs/red.log`: tests on `5def8520` + patches 1 and 2,
  `28 tests run: 26 passed, 2 failed`):

  | # | test | RED reason (pasted from red.log) | expected after the fix |
  | - | --- | --- | --- |
  | 8 | `a_phrase_spread_over_several_tokens_is_refused` (new) | `49 of 49 rows:`; first `me  / unquoted comma list: rc Some(64): error: unrecognized subcommand 'abandon,'` | 7 forms x 7 surfaces, `rows == 49`: W3 iff it verifies, else W4; "through <last>"; no "proceeds", no `abandon`; nothing written |
  | 9 | `a_phrase_cut_to_four_letters_or_with_one_word_off_is_refused` (new) | `189 of 189 rows:`; first `me ["aban aban … abou"] / four letters: rc Some(64): error: unrecognized subcommand 'aban aban … abou'` | (8 one-token forms x 3 shapes + 3 multi-token) x 7 = `rows == 189`: W6 exactly; no `aban`/`abnad`/`abuot`/`bitcoin`/`abnd` echoed |
  | c | `the_override_keeps_phrases_written_as_records_apart` (new; control) | passes on base by design | two phrases written as records, with `-A`, are two records (rc 0) |
  | n | `eleven_wordlist_words_in_a_token_are_not_refused_as_a_phrase` (changed) | passes on base (that tree refuses none of its four rows) | pin keeps eleven alone, eleven after a flag, ten with two runs off, twelve three-letter starts; the two refused rows move into row 9 |

  Plants (`plants.log`, each rc 100): 15 of 15 killed (no stream arm; a stretch per token; no four-letter reading; no off
  word; `=` value not read; override lifts W6; W6 drops "written in full"; subcommand words read; two off; three letters;
  flag read whole; no W3; no W4; no break at a lifted token; arm before the per-token arms).
- Not run by the architect: go, e2e, cross jobs (no input to them changes); `cargo test --doc` rc 0.

## § flag slot (MBG-W5; coordinator `agent-reports/architect-me-flag-slot-1208.md`, patch 4)

Changed prior ruling: architect-me-bip93-r2-1208 Q1, "Placed as written: `argv_refusal`, unchanged. The override lifts
it." On `sysw pack` and `seal`, a record placed as written in an option's value slot now gets MBG-W5, with or without
the override. Reason (architect, C-class): without the override W1 printed "`me sysw pack --allow-argv-secret` proceeds"
for `sysw pack --in <MS1>`, which echoed the card at rc 32. Brian 2026-12-08 ruled this row is fixed now; F-268 stays
the owner of the flag-name layer (this is not that layer).

- **Row** `me-argv-override-flag-slot-echo` (I, secret): closed by this PR (80 of 115 probe rows echoed or wrote a file
  on base under the override).
- **Rule** (`argv_option_slot`, patch `:25-80`; guard arm `:81-98`). Applies to a token `classify` places as written
  (the existing as-written arm). Argument i is an option's value when: (a) argv starts literally `seal` or `sysw pack`;
  (b) argv[i-1] is exactly `--<name>`, a long option of that subcommand whose clap action takes a value (read from
  `Cli::command()`, so a later option is covered); (c) no bare `--` between the subcommand and i. Such a token returns
  MBG-W5 before the `overridden` check. Options: every option that takes a value (pack `--in --out --passphrase-words
  --expect --iterations --as`; seal `--in --plaintext --out --iterations`); `--plaintext` is included though seal
  refuses all five forbidden classes in it (keeps the rule to one sentence). `Cli::command()` is built only for a token
  that already classifies argv-forbidden as written. The as-written arm says "`me sysw pack --allow-argv-secret`
  proceeds" only when the guard passes for argv with `--allow-argv-secret` appended; otherwise it returns the refusal
  that call gives (architect-me-residue-w3w4-1208 Q2; one level, since the appended flag is last and every position
  named is unchanged).
- **Text:** MBG-W5 (§4 item 9; exact stderr `/scratch/cache/arch-me-flagslot/logs/w5-exact.txt`); the printed command
  was run as printed and gives rc 0 (test 3). Exit 8.
- **Lockstep (--help, tk rows):** the two help strings and the four tk rows plus two outline bullets carry the clause
  " and given on its own, not as an option's value" (final text, merged with the residue text: §5). `48-me.md:43`
  unchanged. Not run through tk's doc-flag lint (a tk PR gate).
- **Spec:** the §3 replacement's last sentence. **WORDING_REVIEW:** the MBG-W5 entry (§4.1).
- **Measured** (architect, 2 verbs x 10 options x 5 classes x {before, after a positional record, alone for
  `--in`/`--plaintext`} = 115 rows, base = `5def8520` + residue): with the override, base 80 echoed (16 rc 0 file named
  after the secret; 14 rc 32; 50 rc 64), 35 failed closed; fix 115 of 115 rc 8 W5, 0 echoed, 0 files. Without the
  override: base 115 rc 8 W1; fix 65 W5 and 50 W1 (a positional record comes first; patch 5 moves the 50 to W5, §4 item 9). 80 positional controls identical.
  Working path lost: only `--out <secret>` (a file named after a seed). False positives: 1440 distinct doc argvs, 0
  differ. Rejected: "any token after a `-`-prefixed token" (refuses `seal -A --seal-secret <MS1>`); a hand-written
  option table; waiting for F-268.
- **RED** (architect, `/scratch/cache/arch-me-flagslot/logs/red.log`: `5def8520` + patch 1, `25 tests run: 23 passed,
  2 failed`):

  | # | test | RED reason (pasted from red.log) | expected after the fix |
  | - | --- | --- | --- |
  | 10 | `a_record_given_as_an_options_value_is_refused_with_or_without_the_override` (new) | `250 of 250 rows:`; e.g. `me sysw pack --in <cj9sxraq> override=true: rc Some(32), echoed true, wrote 0: me: ms10entr…: No such file or directory (os error 2)` | `rows == 250`: each a guard refusal containing "It was given as the value of `<option>`" and MBG_W5, without "proceeds", no class needle on stdout or stderr, nothing written in its cwd |
  | 11 | `the_printed_option_value_remedy_command_runs_as_printed` (new) | `rc Some(64): me: unknown --expect kind "ms10entr…"` | W5's command line run as printed gives rc 0, `p.bin` written |
  | c | `a_record_given_on_its_own_after_a_flag_or_dashdash_is_still_lifted` (new; control) | passes on base by design | pack -A with MS1 after `--now`, `--allow-weak`, `--no-passphrase` or `--`, and seal -A after `--seal-secret` or `--`: rc 0; `-- --in <MS1>`: no W5 and no echo |

  Plants (`plants.log`, each matched once, all 6 killed): rule only under the override; no takes-value check; no `--`
  check; seal only; only `--in`; W1 instead of W5.

## § w3/w4 window (MBG-W10, MBG-W11; coordinator `agent-reports/architect-me-residue-w3w4-1208.md`, patch 5; patches 6 and 7 amend it)

- **Rule** (`argv_phrase_cover`; changed by architect-me-residue-indel-1208 Q1, patch 6). The text's runs of ASCII
  letters, lowercased. A window is 12, 15, 18, 21 or 24 consecutive runs that are each a list word and that
  `classify` places as argv-forbidden. **One** (MBG-W3): some window holds every list-word run of the text (runs
  off the list may stand anywhere outside it); when that window is 24 long and its two 12-word halves are windows
  too, the text reads both ways and gets MBG-W11 instead (architect-me-residue-24word-1208 Q1, patch 7: a tiling of
  two or more windows holds 24 or more list words and a window at most 24, so 24 = 12 + 12 is the only such
  shape). **Several** (MBG-W10): otherwise, windows side by side that do not
  overlap hold every list-word run between them. **None**: otherwise (MBG-W4 if twelve list words in a row, else
  MBG-W6 in the cross-token arm).
- **Text judged.** Per token: the token, unless it is a row (below). Card candidates no longer place a BIP-39 phrase, and no phrase window is
  a candidate (`argv_candidates` loses `argv_phrase_windows`). The unquoted run and cross-token arms
  (`argv_judged`): every run of the segment holding the run's last token (the first stretch's last token,
  cross-token), a segment being the arguments after the subcommand words between flags and lifted tokens, a
  flag's `=` value included; a token that follows a flag written without `=` is left out when one of its runs is
  off the list (a path such as `--out /home/seed/card.bin`). If the segment is empty, the run's own tokens joined
  (trimmed, lowercased). The subject names from the first to the last argument of the text that holds a list
  word, the run's own range included (Q2).
- **Rows** (patch 8, architect-me90-i1-1208 Q1, `argv_rows`). In each segment (`argv_segments`; a record the
  override lifts ends one), the candidates are the arguments that hold a list word, are of class Unknown or Mnemonic
  and are no declared option's value (`argv_option_slot`) and are no flag token (`--name=value`). When there are two or more candidates and they are not
  all phrases as written (`as_written`), each candidate is a row: the per-token cover, the word window and the
  as-written arm skip it, the override never lifts it, and the cross-token arm judges the rows whole with the runs
  beside them (One MBG-W3, Several MBG-W10, OneOrTwo MBG-W11, None MBG-W4 or MBG-W6), naming every row. Phrases as
  written side by side stay records (MBG-W1; the override packs them). A stretch is named from its first to its
  last run that names a word, so `--out p.bin`'s `bin` is not named.
- **Why every list word.** MBG-W3 tells the holder to write the record alone, with nothing added around it; its
  command packs exactly the list words the window holds. Every word of a BIP-39 phrase is a list word, so a run off
  the list is never one of them and may be dropped; a list word outside the window cannot be told from a word of
  the phrase, so it may not. W3 is therefore printed only when the list words the holder typed are one placed
  phrase, and its command then runs (rc 0). For one damaged word of an L-word phrase this closes the class: a word
  left out (L-1 list words), a list word added or a word typed twice (L+1), an off-list substitute (L-1), a word
  split into two pieces off the list (L-1) or into two list words (L+1), and two words glued (L-2, or L-1 when the
  glued word is on the list) all leave a count that is not a multiple of 3, and every window or tiling holds a
  multiple of 3 (12, 15, ..., 24, 27, ...); a list-word substitute, a swap, a split leaving one list piece, or an
  off-list word added keep the count at L and reach W3 only when the typed list words themselves verify, for which
  the command packs them. A label on the list (`seed:`,
  `phrase`, `my seed:`) therefore gets MBG-W4; a label off the list, of any length, keeps W3. A 24-word text that
  verifies as one phrase and whose halves verify as two 12-word phrases (about 1 in 256 of either: measured 785 of
  200,000 pairs of valid 12-word phrases, 801 of 200,000 valid 24-word phrases) is both readings at once: MBG-W3
  would tell a holder of two phrases to write one line, which packs a 24-word seed that is neither of theirs, and
  MBG-W10's "no one phrase across them all" would be false for a holder of one. So it gets MBG-W11, which gives the
  file for each reading; its one command runs for both (patch 7). A 24-word text whose halves verify but whose 24
  words do not is no One, so it keeps MBG-W10.
- **Text:** MBG-W10 (§4.1 row). Exit 8; the override does not lift it.
- **Measured** (four public 24-word vectors, every 7th substitute, checksum-valid copies skipped, as
  `subwin.py`): base W3 3238/5699/5696/3380, after the rule W4 6980/7000/7004/7011, W3 0, W10 0, on one token,
  unquoted run, bare `me` and `<words 1-12>: <words 13-24>`; rc 8, nothing echoed, nothing written.
  Patch 6 (`/scratch/cache/arch-me-indel/scripts/indel_sweep.py`; 24 public english vectors and 75 synthetic valid
  phrases of 12-24 words; every word left out, a list word added at each position, each word doubled, `xyzzy`
  added, adjacent swaps, splits, glues; one token, unquoted, bare `me`, comma per word; 49512 rows): base W3 2702
  rows whose printed command fails rc 2, W10 12 rows with no tiling; patch 6 W3 848 rows and W10 8 rows, every
  printed command run as printed rc 0. The review's shape (one word left out, synthetic 15/18/21/24, one token,
  1170 rows): base W3 46/20/12/3, patch 6 W3 0.
  Patch 7 (`/scratch/cache/arch-me-24w/scripts/sweep24.py`: the patch 6 sweep plus a clean copy of each phrase and
  8 synthetic 24-word phrases whose halves verify, 55316 rows; `sweep6-summary.log`, `sweep7-summary.log`): 80 rows
  change, all W3 -> W11 (the 8 phrases clean as an unquoted run and comma per word, and with `xyzzy` at either edge
  in all four shapes); every W1, W3, W10 and W11 printed command run as printed gives rc 0 (W11: both files);
  nothing written; the 912 echo rows (bare `me`, rc 64, closed by the clap-echo PR) the same on both binaries. The
  review's fuzz (`fz.py`, seeds 1-7, 15,400 texts): 5 W11 rows, both files rc 0; 0 failing W3 or W10 commands; 0
  leaks.

## § combined GREEN (patches 1-4 on `7b754de1` first; patches 5, 6 and 7 in the paragraphs after it)

    git apply (me-residue, me-phrasesum, me-phraseres, me-flagslot, in this order)   rc 0 each (git apply --check first)
    cargo nextest run --locked -p mnemonic-engrave --test argv_secret_guard --build-jobs 6 -j 6 --no-fail-fast
    cargo nextest run --locked --workspace --build-jobs 6 -j 6 --no-fail-fast
    cargo clippy --all-targets --locked -- -D warnings
    cargo clippy -p mnemonic-engrave --lib --no-default-features --locked -- -D warnings
    cargo fmt --all -- --check
    git checkout -- .      (no patch adds a file)

    Summary [   0.592s] 31 tests run: 31 passed, 0 skipped               (guard.log)
    Summary [  34.847s] 1029 tests run: 1029 passed, 2 skipped           (ws.log)
    clippy (all-targets): exit 0; clippy (lib, no default features): exit 0
    fmt --check: exit 0

Environment: `PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.85.0` (`cargo 1.85.0 (d73d2caf9 2024-12-31)`),
`CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only`, no `--release`,
`. ~/bin/jobserver-env && env -u DISPLAY -u WAYLAND_DISPLAY build-at-const-path`. Logs `/scratch/cache/fix-me-argv-residue-1208/fold/`.
Counts: 22 tests in the file after patch 1; +3 (patch 2) +3 (patch 3) +3 (patch 4) = 31. The workspace count is 1020
(patch 1) + 3 + 3 + 3 = 1029. Not run: `cargo test --doc` (the phrase-residue architect ran it, rc 0), go, e2e, cross jobs
(no input to them changes); they stay the builder's CI gate. The me suite left `me-bundle-preview-*` directories in
`TMPDIR` (4 here; `crates/me-cli/tests/cli.rs:479`): FOLLOWUPS line in §10.

Patch 5 on top (added by the w3/w4 fold). Machine-checked by the fold: `git apply --check` then `git apply` of all five
patches in order on `f4882be1`, rc 0 each, and `cargo fmt --all -- --check` rc 0 on the result; the file has 39
`#[test]` functions. Measured by the architect (not re-run by the fold), `5def8520` + patches 1-4 + patch 5, logs under
`/scratch/cache/arch-me-w3w4/logs/`: guard suite `39 tests run: 39 passed, 0 skipped` (`green-guard.log`); workspace
`1037 tests run: 1037 passed, 2 skipped` (`gate-nextest.log`); clippy all-targets and clippy lib `--no-default-features`
clean (`gate-clippy.log`, `gate-clippy-lib.log`), `cargo test --doc` ok (`gate-doc.log`), `cargo fmt --check` empty
(`gate-fmt.log`). Counts: 31 tests in the file after patch 4, +8 (patch 5) = 39; workspace 1029 + 8 = 1037. Not run:
the go, e2e-otp, picotool and docs jobs (no file they read changed).

Patch 6 (`/scratch/cache/arch-me-indel/logs/`, on `f4882be1` + patches 1-6, 1.85.0): guard suite `44 tests run: 44
passed` (`guard-fix-final.log`); workspace nextest `1042 tests run: 1039 passed, 3 failed` with `ME_REQUIRE_GO=1`,
the 3 = Go oracles with no `go` on PATH (`cross_lang` x2, `preview_cross_lang`), untouched by the diff
(`ws-nextest.log`); clippy all-targets `-D warnings` rc 0, clippy lib `--no-default-features` rc 0, fmt rc 0, doc
tests rc 0. With `me-clapecho.patch` then `FIX_me_argv_echo_class.I1.patch` applied on top (each `git apply
--check` rc 0 in that order; I1 alone needs clapecho's `no_argv_echo.rs`): workspace nextest `1048 tests run:
1048 passed, 2 skipped` (`ws-nextest-stacked.log`).

Patch 7 (`/scratch/cache/arch-me-24w/logs/`, on `f4882be1` + patches 1-7, 1.85.0, scratch commit `e10c65f3`): guard
suite `47 tests run: 47 passed, 0 skipped` (`guard-green7b.log`); workspace nextest with `go` 1.26.7 on PATH and
`ME_REQUIRE_GO=1`: `1045 tests run: 1045 passed, 2 skipped` (`ws-nextest7.log`); clippy all-targets `-D warnings`
rc 0, clippy lib `--no-default-features` rc 0, fmt rc 0, doc tests rc 0. With `me-clapecho.patch` then
`FIX_me_argv_echo_class.I1.patch` applied on top (each `git apply --check` rc 0 in that order): workspace nextest
`1051 tests run: 1051 passed, 2 skipped` (`ws-nextest-stacked.log`), clippy all-targets rc 0.

## 9. Points this document decides that the rulings do not literally state (DECIDED)

1. The spec paragraph is reflowed to its existing width (§3). The seven architect texts apply in the order residue,
   phrase-checksum, phrase-residue, flag-slot, w3w4, indel, 24word (each names its predecessor's sentence); no word
   of any is changed.
2. The W1 clause and the two `--help` strings are listed under the MBG-W3 WORDING_REVIEW entry without new ids (§4.1).
3. The tk GUI outline bullets `744-seal.md:11` and `745-sysw-pack.md:11` change with their sections (§5.2 item 5).
4. Toolchain `1.85.0` for the RED/GREEN runs (§6).
5. Review class A by judgement (§8).
6. Closing FOLLOWUPS lines use `owner=none` (the brief's rule; the architects' `me-argv-residue` slug was a guess).
7. The six WORDING_REVIEW entries are direct-pushed in the order W3 amendment, W4, W5, W6, W10, W11, each under the heading its
   architect wrote (§4.1); the order and headings are layout only.
8. The commit order is one RED/GREEN pair per patch (§7).
9. The flag-slot clause is the architect's exact text, " and given on its own, not as an option's value", with no comma
   before "and" (patch 4, `help-h.txt`, flag-slot Q2). The fold brief writes the clause with a comma; the patch, the
   measured `-h` output and the ruling's tk rows have none, so the ruling binds.
10. The rows `me-argv-guard-phrase-residue-2` and the three ms1 forms of `me-argv-guard-ms1-residue` stay open and are
    not fixed here; `-residue-2` is being ruled by another architect (not in this PR; no line for it in §10).
11. The patch 5 RED table (§ 6) and the § w3/w4 window section are the architect's `fixtexts.md` T10 and T1 verbatim; the
    table keeps the architect's own row numbers 1 to 8 (the doc's other rows are numbered 1 to 11 across patches), and
    the W10 entry in §4.1 keeps the architect's template form with one example quoting `w10-exact.txt` byte for byte
    (coordinator ruling for the fold, 2026-12-08).

## 9a. Where a later ruling overrides an earlier one (every overlap; grep of this document, each copy updated)

| text | earlier | final |
| --- | --- | --- |
| word-run refusal | residue Q3: MBG-W3's block, always | W3 if a window verifies, else W4 (phrase-checksum Q1; §4 item 2, §6 row 3 uses the verifying `MNEMONIC`); then `argv_phrase_cover`: One W3, Several W10, None W4 (w3w4 Q1; § w3/w4 window); 24 words read both ways W11 (24word Q1) |
| a BIP-39 phrase in one token or a stretch | residue Q1/Q3: phrase windows are candidates; phrase-residue: W3 if a whole-word window classifies forbidden | `argv_phrase_cover` alone reads a phrase: One W3, Several W10, None W4 or W6 (w3w4 Q1; T2 to T5, T8) |
| negative pin `eleven_wordlist_words_in_a_token_are_not_refused_as_a_phrase` | phrase-checksum Q3: 11; 11 + `abandn`; 11-word path | 11; `--in <11>`; 10 + 2 off; 12 three-letter starts (phrase-residue Q1) |
| W4's "not a phrase whose checksum verifies" | phrase-checksum | stays for twelve whole list words; the rest of the cross-token rule gets W6 (phrase-residue Q1) |
| override lifts a record placed as written | bip93-r2 Q1 | not for an option's value on `sysw pack` or `seal` (flag-slot Q1; W5) |
| W1 for a record in an option's value, no override ("50 stay W1") | flag-slot Q1 measurement | all 115 probe rows give W5; the as-written arm says "proceeds" only when the override proceeds (w3w4 Q2; §4 item 9, § flag slot Rule) |
| `--allow-argv-secret` help (2 strings) and 4 tk manual rows + 2 outline bullets | residue Q3 text | residue text + " and given on its own, not as an option's value" (flag-slot Q2; §5) |
| SPEC §6d layer 2 sentence | residue Q4 | the §3 text (phrase-checksum Q2, phrase-residue Q3, flag-slot Q2, w3w4 Q1, indel Q1, 24word Q1 in order) |
| `48-me.md:43` | -- | unchanged by all seven rulings |
| 24 words that verify as one phrase and as two 12-word phrases | w3w4 and indel Q1: One is read first, MBG-W3 | MBG-W11, the file for each reading (24word Q1; § w3/w4 window, §4 item 10) |
| a phrase typed as quoted rows | w3w4 Q1 "Per token: the token": each row judged alone (MBG-W4 for a valid phrase, MBG-W3 packing another seed) | rows of a segment that are not all phrases as written are judged whole by the cross-token arm, never lifted (architect-me90-i1 Q1; § w3/w4 window Rows) |
| `[sysw, pack, MNEMONIC, MNEMONIC.]` in `the_as_written_refusal_says_proceeds_only_when_the_override_proceeds` | w3w4 Q2: MBG-W3, argument 4 | MBG-W10, arguments 3 through 4 (architect-me90-i1 Q1; the principle of Q2 is kept) |

## 10. FOLLOWUPS

No line is added by the PR (rule: a PR adds no FOLLOWUPS lines). After it merges, these are direct-pushed to me
`design/FOLLOWUPS.md` with `<merge-sha>` filled in (it is placeholder text; the lint needs hex there). Each line
was checked with `coordinator/scripts/followups-lint.py` after substituting `0000000` for `<merge-sha>`
(`/scratch/cache/fix-me-argv-residue-1208/fold/followups.lint`, rc 0). Every owner is `none`.

    - [me-argv-guard-phrase-edge-punct-echo] status=closed@<merge-sha> grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-argv-residue-1208.md repo=mnemonic-engrave :: a BIP-39 phrase in one argv token with marks around or between its words (quotes, brackets, a period or comma, smart quotes, commas, a numbered list, a label) now reaches classify through its phrase windows (12, 15, 18, 21 or 24 consecutive wordlist words of the token's ASCII-letter runs, one space apart) and is refused at exit 8 with MBG-W3 on every surface, with or without --allow-argv-secret; nothing is echoed
    - [me-argv-guard-phrase-checksum-residue] status=closed@<merge-sha> grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-phrase-checksum-1208.md repo=mnemonic-engrave :: twelve or more consecutive wordlist words in one argv token (the token's ASCII-letter runs, so with any marks, and as --in=<v> or --in <v>) that no window places as a phrase whose checksum verifies are now refused at exit 8 with MBG-W4 on every surface, with or without --allow-argv-secret, and nothing is echoed
    - [me-argv-word-run-bad-checksum-remedy] status=closed@<merge-sha> grade=I kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-phrase-checksum-1208.md refs=me-argv-word-run-override-remedy repo=mnemonic-engrave :: an unquoted run of twelve or more BIP-39 words none of whose windows verifies printed a file remedy (me sysw pack --in records.txt --out p.bin) that fails for it at rc 2 (MBG-W3 on the residue patch, the as-written remedies on 5def8520); it now gets MBG-W4, which prints no command
    - [me-argv-guard-phrase-residue] status=closed@<merge-sha> grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-phrase-residue-1208.md refs=me-argv-guard-phrase-checksum-residue repo=mnemonic-engrave :: a phrase spread over argv tokens with marks (unquoted comma list, numbered list, quoted halves), cut to its words' first four letters, or with one word off the list was echoed by clap (rc 64) or a reader (rc 32); letter runs are now read across tokens (a run of four or more letters that starts a list word names it) and twelve runs with at most one naming no word are refused at exit 8 with MBG-W3, MBG-W4 or the new MBG-W6, not lifted by --allow-argv-secret
    - [me-argv-override-flag-slot-echo] status=closed@<merge-sha> grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-flag-slot-1208.md repo=mnemonic-engrave :: on sysw pack and seal a record classify places as written but given as the value of a declared option that takes a value (--in, --out, --expect, --iterations, --passphrase-words, --as, --plaintext; read from the clap command, so a later option is covered; not after a bare --) is now refused at exit 8 with MBG-W5, with or without --allow-argv-secret; under the override it had been echoed by the reader (rc 32), by clap or the --expect parser (rc 64), or written as a file name (rc 0); nothing is echoed or written
    - [me-argv-guard-ms1-residue] status=open grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-argv-residue-1208.md refs=me-argv-guard-phrase-edge-punct-echo repo=mnemonic-engrave :: narrowed: an ms1 card glued to a word (x<ms1>, seed<ms1>) or split by marks (. _ / * between groups) is now refused at exit 8 with MBG-W2 when it verifies as BIP-93; still echoed at rc 64 or 32: such a copy that is also damaged (no checksum to find it), a word glued on through a mark (seed.<ms1>), and copies under 45 characters (2026-12-08: me-argv-residue Q2)
    - [me-argv-word-run-override-remedy] status=closed@<merge-sha> grade=I kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-argv-residue-1208.md repo=mnemonic-engrave :: twelve or more unquoted BIP-39 words are refused at exit 8, with MBG-W3 when one of their windows verifies as a phrase and with MBG-W4 otherwise, and --allow-argv-secret no longer lifts the run, so the refusal no longer prints a remedy that fails
    - [me-argv-refusal-allow-flag-sysw-alone] status=closed@<merge-sha> grade=N kind=docs owner=none filed=2026-12-02 src=coordinator/agent-reports/architect-me-argv-residue-1208.md repo=mnemonic-engrave :: the as-written refusal now says the flag is declared on sysw pack and seal alone
    - [me-sysw-pack-preimage-argv-help] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-tk304-1208.md#n-1 repo=mnemonic-engrave :: sysw pack --help says a phrase: record is admitted only through --in or stdin because the argv guard refuses it on the command line, but --allow-argv-secret --pack-preimage phrase:<hex> packs it from argv at rc 0, which the override is for; add "unless --allow-argv-secret" to that sentence
    - [me-test-bundle-preview-tmpdir-leak] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-flag-slot-1208.md repo=mnemonic-engrave :: the me test suite leaves me-bundle-preview-* directories in TMPDIR (crates/me-cli/tests/cli.rs:479 builds the names; 4 left after one guard-suite run and one workspace run under a private TMPDIR, beside 46 .tmp* directories); remove them in each test or put them under a tempfile TempDir
    - [me-argv-guard-quoted-rows-judged-alone] status=closed@<merge-sha> grade=I kind=funds owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-me90-s1.md#i-1 repo=mnemonic-engrave :: a phrase typed as quoted rows was judged one row at a time (main.rs:1483,1509@5c487697), so a valid phrase cut into two rows got MBG-W4 or an MBG-W3 that packed a seed other than the one typed; patch 8 (architect-me90-i1-1208 Q1) judges every row of a segment whole with the runs beside it when the rows are not all phrases as written: sweep 29355 rows, 0 W3 for a wrong seed, 0 W4 for a valid phrase, every printed command run rc 0
    - [me-argv-guard-non-english-phrase] status=closed@<merge-sha> grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-me90-s1.md#sm-1 repo=mnemonic-engrave :: twelve or more words of one BIP-39 list other than English (lowercased, NFKD, split at characters no such list uses, in one token or across tokens, a lifted record skipped) are now refused at exit 8 with MBG-W12 on every surface, with or without --allow-argv-secret, and nothing is echoed (architect-me90-i1-1208 Q2; probe5 240 of 240 rows rc 8)
    - [me-argv-rows-beside-a-label-get-w4] status=open grade=M kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me90-i1-1208.md#q1 repo=mnemonic-engrave :: a valid phrase typed as rows beside another list word outside the phrase (a note such as text:my cold wallet, a label, or --out seed) gets MBG-W4 (damaged, no command) instead of MBG-W3; it fails closed by the indel ruling (a list word outside the windows may be a phrase word), but the holder of a valid phrase is told it is damaged
    - [me-argv-guard-unspaced-phrase-echo] status=open grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me90-i1-1208.md#q2 repo=mnemonic-engrave :: a BIP-39 phrase typed with no separator between its words (Chinese or Japanese written unspaced, or English words run together) is no run of twelve words, so the guard passes it and clap echoes it whole at rc 64 on me and me ndef (measured with patch 8; the echo-class PR stops the echo); ms and the toolkit share the gap; refusing twelve or more characters of the Chinese lists in a row would also refuse Chinese file names and text (product point open)
    - [me-argv-nfc-foreign-word-gets-w6] status=open grade=M kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me90-i1-1208.md#q2 repo=mnemonic-engrave :: twelve copies of a precomposed (NFC) Spanish word whose ASCII-letter run starts an English word (ábaco, whose ASCII run baco starts bacon) reach the English near-phrase arm first and get MBG-W6 (a shortened or mistyped English phrase) instead of MBG-W12; exit 8 and no echo either way, only the wording is off
    - [me-argv-rows-plant-survivors] status=open grade=N kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me90-i1-1208.md#gate repo=mnemonic-engrave :: three plants survive the guard suite after patch 8: rows for one candidate (>=2 to >=1, only the first refusal's arm changes, rc 8 kept), the foreign arm reading English too (masked by the English arms and the lifted skip), and review-build-me90-s2's S4 (lifted without the spelling clause), now dominated by rows and reachable only by a faulted non-phrase record beside an unquoted list-word run

Not in this PR (no line here): `me-argv-guard-phrase-residue-2` (I, secret): another architect is ruling on it
separately; the open line the phrase-residue architect proposed is `/scratch/cache/arch-me-phraseres/logs/proposed-followups.md`.
`me-argv-guard-ms1-residue` above stays open (three forms).

After the toolkit companion PR merges, direct-push to tk `design/FOLLOWUPS.md` (fill `<merge-sha>` with the tk merge):

    - [tk-48me-allow-argv-flag-rows] status=closed@<merge-sha> grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-argv-residue-1208.md repo=mnemonic-toolkit :: 48-me.md:201 and :333 and the GUI manual's me seal and sysw pack --allow-argv-secret texts now say the flag proceeds for a secret or bearer record passed on argv only if it is written exactly as sysw pack takes it and given on its own, not as an option's value, matching me's --help after the me argv-residue fix
