# FIX: the pre-parser argv guard refuses every ms1-shaped token (me-argv-guard-misses-bip93-v1)

- Source that binds: coordinator `agent-reports/architect-secret-rest-1208.md` "Q6" (persisted at coordinator
  `55b42a8b`). Its ruling is the fix: the shape rule, the exit code, the refusal text, the RED rows and the grade.
  Secret list row: coordinator `status/secret-criticals.md` row `me-argv-guard-misses-bip93-v1` (grade I, open).
- Base: master `642e8442` (the head the architect measured; re-checked, every cite below is `@642e8442`).
  Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.
- Track: small fix. No new flag, command or exit code. One new refusal sentence (§4, **MBG-W1**, wording
  DECIDED by the ruling). One code-comment correction (§2.3). One spec sentence (§3).
- Code shape: the architect's scratch patch `/scratch/cache/arch-secrest/logs/me-scratch.patch` (applies to
  `642e8442`), transcribed, then `cargo fmt` (the patch as written fails `cargo fmt --check`, layout only, §5.3).
- **Amended (r1, 2026-12-08):** coordinator `agent-reports/architect-me-bip93-r1-1208.md` amends the ruling (Q1 frame MBG-W2 and override, Q2 widened ms1 shape, Q3 RED rows and texts). §10 binds wherever it differs from §§1-9. Code shape is now `design/FIX_me_argv_guard_bip93.r1.patch` (byte copy of the architect's `me-r1.patch`; applies to `074701ee`; supersedes `me-scratch.patch`; already `cargo fmt`-clean, run `cargo fmt` anyway).
- **Amended (r2, 2026-12-08):** coordinator `agent-reports/architect-me-bip93-r2-1208.md` binds as §11 (MBG-W3 and the as-written override). §§1-8 record the pre-r1 ruling and are not folded; where they differ, §10 and §11 bind.

## 1. The defect (measured on master 642e8442)

- The guard asks only `classify` (`crates/me-cli/src/main.rs:801@642e8442`) and skips every candidate whose class
  is not argv-forbidden (`:802-803@642e8442`). `classify` decodes the constellation `ms1` profile (an `entr` id,
  profile lengths), so a valid BIP-93 secret outside that profile, any share of a split (`ms12...`, `ms13...`), and a
  card one character off (BCH-repairable, BIP-93 :161) all come back not-forbidden and reach clap.
- clap then refuses them at exit 64 and, on the positional and `--in X` shapes, echoes the value
  (`error: unexpected argument 'ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw' found`, RED row 2 below);
  `me bundle` and `me sysw show` reach their own readers and echo at exit 32. RED row 1: 180 of 180 rows are not guard refusals,
  72 of them echo the value.
- Pre-existing (released me 0.13.0 does the same).

### 1.1 BIP-93 facts the guard relies on (checked against the authoritative text)

Text: `bip-0093.mediawiki` from github `bitcoin/bips` master `0eb2775b`, fetched 2026-12-08, sha256
`c847c6e513b64ee6ab10975690757d64a875f77c0e75866a86b733f3985784ec` (identical to the architect's copy
`/scratch/cache/arch-secrest/ext/bip-0093.mediawiki`).

| fact | BIP-93 line |
| --- | --- |
| HRP `ms`, separator `1`, data part threshold + 4-char id + share index + payload + 13-char checksum | :70-78 |
| threshold `0` forces share index `s` (a lone secret); shares carry `2`-`9` | :73-74, :250 |
| a threshold of shares recovers the secret | :22, :542 |
| index `s` is "a codex32 secret" | :165 |
| all one case | :82 |
| charset `qpzry9x8gf2tvdw0s3jn54khce6mua7l` (the patch's `BECH32` constant, character for character) | :178 |
| valid lengths `(48, 54, 61, 67, 74, 127)`: 48 is the shortest | :179 |
| a string 4 or fewer substitutions from valid is suggested as a correction (a damaged copy is recoverable) | :161 |
| test vectors used by RED row 1: v1 secret :497, v2 share A :515, v3 share a :533, v4 secret :559; v1-v3 measure 48 characters, v4 74 (`${#s}`) | |

So a share is as spendable as a secret once enough are typed, and a damaged card as the card itself: the rule
refuses the shape, not a decoded class.

## 2. Fix shape (transcribe `me-scratch.patch`)

### 2.1 New predicate `argv_ms1_shaped(cand: &str) -> bool`

Inserted between `argv_candidates`'s doc comment and the function is the patch's placement; DECIDED: put it as
its own item **above** `argv_candidates`'s doc comment (`main.rs:599@642e8442`) instead, so `argv_candidates`
keeps its own doc comment. Reason: the patch's hunk at `:607-610` splices the new fn between that doc comment
(`:599-609`) and `fn argv_candidates` (`:610`), which makes rustdoc attach `argv_candidates`'s comment to the new
fn. True iff, on the already trimmed and lowercased candidate: `len >= 48`, starts with `ms1`, and every
character after the first three is in the BIP-93 charset. No upper length bound (ruling: "48 or more").

### 2.2 One arm in `argv_secret_guard`

In the per-candidate loop (`main.rs:800-803@642e8442`), when `classify` does **not** forbid the candidate and
`argv_ms1_shaped` is true, return `argv_refusal(argv, "argument {i} on ARGV (arguments count from 0, and 0 is
`me` itself) is", <MBG-W1 what>)`. Ordering (ruling): the shape arm runs only for a candidate `classify` leaves
out, so every ms-codec card, preimage plate and phrase keeps its current text and class wording. Exit 8 via the
existing `EXIT_REFUSED` path (`main.rs:571`, `:1132-1134@642e8442`; `exit::REFUSED = 8`,
`crates/mnemonic-io-lib/src/exit.rs:51@642e8442`). The override check (`argv_override_applies`, first statement of
the guard) still runs first, unchanged.

### 2.3 Code comment that becomes false (not holder-visible)

`main.rs:758-763@642e8442` says the guard "does not invent a recogniser" and "the classifier defines the set, so
there is no list to be short". After the fix it does add one shape. DECIDED replacement (reason: a doc comment
that the code contradicts is a defect for the next reader):

Old:

    /// **It does not invent a recogniser. It asks `me`'s own classifier** —
    /// `classify(token)`, then [`Class::is_argv_forbidden`], the union of
    /// `is_secret()` and `is_bearer()`, **five** classes with `pass:` among them.
    /// Two earlier drafts of this work enumerated first surfaces and then shapes,
    /// and both lists came up short; the classifier defines the set, so there is no
    /// list to be short.

New:

    /// **It asks `me`'s own classifier first** — `classify(token)`, then
    /// [`Class::is_argv_forbidden`], the union of `is_secret()` and `is_bearer()`,
    /// **five** classes with `pass:` among them. Two earlier drafts of this work
    /// enumerated first surfaces and then shapes, and both lists came up short; the
    /// classifier defines the set. **One shape is added on top** (architect Q6,
    /// me-argv-guard-misses-bip93-v1): the classifier decodes only the `ms1`
    /// profile, so a BIP-93 secret or share outside it, or a damaged card, would
    /// reach clap; [`argv_ms1_shaped`] refuses those by shape.

## 3. Spec delta (`design/SPEC_constellation_cli_uniformity.md` §6d, layer 2)

The spec already says `ms1` is caught "by HRP"; the code caught it by decode, which is narrower. DECIDED: make
the sentence state the shape the code now applies (reason: "by HRP" alone would also cover `ms1` plus a
filename, which the ruling does not refuse).

Old (`:888-891@642e8442`):

    2. **VALUE-SHAPE, additive.** For material arriving positionally, where no flag
       declares it: `tx:` by prefix, `mt1`/`ms1` by HRP, a BIP-39 mnemonic by
       wordlist. This is what `mt` and `me` have today, and it stays — it catches
       what layer 1 cannot, namely a bearer artifact pasted where no flag named it.

New:

    2. **VALUE-SHAPE, additive.** For material arriving positionally, where no flag
       declares it: `tx:` by prefix, `mt1` by HRP, `ms1` by shape (after trim and
       lowercase: `ms1` then bech32 characters only, 48 or more in all, so every
       BIP-93 secret and share and a damaged copy of one), a BIP-39 mnemonic by
       wordlist. This is what `mt` and `me` have today, and it stays — it catches
       what layer 1 cannot, namely a bearer artifact pasted where no flag named it.

No other spec sentence changes. No CHANGELOG exists in this repo.

## 4. Printed texts and exit codes

New refusal, exit 8, first line of stderr (the ruling's text verbatim; `<i>` is the argv position):

    me: argument <i> on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET key material -- an ms1 string (a codex32 secret or share, or a damaged copy of one). A secret, or enough of its shares, can spend everything derived from it, forever.

The rest of the block is `argv_refusal`'s existing text (`main.rs:689-706@642e8442`), unchanged, starting
`      Refused BEFORE the command line was parsed; nothing was read and nothing was written.` Nothing else printed
changes. Unchanged and re-measured with the scratch fix: `me sysw pack --allow-argv-secret --out p.bin <v>` and
`me seal --allow-argv-secret --seal-secret --out s.bin <v>` for v1, v2 and the damaged card all exit 2 with the
value absent from stderr; `me seal --allow-argv-secret <v1>` without `--out` exits 64, value absent.

### 4.1 Proposed WORDING_REVIEW row (listed, not committed; master list is mnemonic-refugium `design/WORDING_REVIEW.md`)

    ### FIX_me_argv_guard_bip93, me (3 wordings, MBG-W1..W3; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W1** (me pre-parser argv guard, ms1-shaped token `classify` does not forbid; source: coordinator agent-reports/architect-secret-rest-1208.md Q6; status: DECIDED by the architect, 2026-12-08): > "me: argument <i> on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET key material -- an ms1 string (a codex32 secret or share, or a damaged copy of one). A secret, or enough of its shares, can spend everything derived from it, forever."
    - **MBG-W2** (me pre-parser argv guard, ms1-shaped token no candidate of which `classify` forbids; source: coordinator agent-reports/architect-me-bip93-r1-1208.md Q1; status: DECIDED by the architect, 2026-12-08): > "No `me` command takes this string, by any channel: `me sysw pack` and `me seal` place only constellation `ms1` records, and `me`, `me ndef` and `me bundle` refuse every `ms1`. `--allow-argv-secret` does not lift this refusal. Keep it off argv."
    - **MBG-W3** (me pre-parser argv guard, token `classify` places only through a normalised candidate; source: coordinator agent-reports/architect-me-bip93-r2-1208.md Q1; status: DECIDED by the architect, 2026-12-08): > "As written it is not a record `me sysw pack` takes, so `--allow-argv-secret` does not lift this refusal. Write the record alone on a line of a file, in lowercase, with nothing added around it (no label, quotes or punctuation) and no spaces or hyphens inside it (a BIP-39 phrase keeps one space between words), and pass the file: me sysw pack --in records.txt --out p.bin"

### 4.2 Manual lockstep

- me has no `docs/manual`; the guard text appears only in `design/` notes and `demo/sh2/CLI_SPINE.md:218-219`
  (an `ms` example, not `me`). No me doc edit.
- Toolkit manual (tk origin/master 842e7fb3) `docs/manual/src/40-cli-reference/48-me.md:43`: replace "`--allow-argv-secret` (`sysw pack`, `seal`) proceeds; use it only where argv is not a public channel." with:
  > "`--allow-argv-secret` (`sysw pack`, `seal`) proceeds only for a record written as `sysw pack` takes it: a grouped, labelled, quoted or punctuated record, and an `ms1` string neither verb can place (a BIP-93 secret or share outside the constellation profile, or a damaged copy), are refused even with it. Use it only where argv is not a public channel."
  Not run through tk's manual lint (a tk PR gate). No `mr`/`md` text changes, so the RULES lockstep does not apply.

## 5. RED rows (run on master 642e8442, tests as a scratch change, reverted)

Both rows are in `crates/me-cli/tests/argv_secret_guard.rs`, appended after `a_run_shorter_than_twelve_words_is_not_refused`
(file ends `:373@642e8442`), transcribed from `me-scratch.patch` with the row names it gives. **The 180 rows of row 1
are one table-driven test** (6 values × 10 surfaces × 3 shapes, asserted `rows == 180`).

| # | test | expected after the fix |
| - | --- | --- |
| 1 | `every_ms1_shaped_token_is_refused_by_the_guard_on_every_surface` | for 6 values (BIP-93 v1 :497, v2 share A :515 uppercase, v3 share a :533, v4 secret :559, the `mnemonic ms-shares split` share `ms1282dwqjml279lm3qejaj3e4n8thsquwcyjw84vva0n6numm` of the public `abandon x11 about` seed, and the file's `MS1` card with its last character `f` changed to `g`) × 10 surfaces (`[]`, `ndef`, `bundle`, `sysw`, `sysw show`, `sysw wipe`, `help`, `seal`, `hash`, `sysw help`) × 3 shapes (positional, `--in X`, `--in=X`): exit 8, stderr contains `Refused BEFORE the command line was parsed`, and stderr never contains the value |
| 2 | `an_ms1_shaped_token_is_named_as_a_secret_or_share` | `me ndef <v1>`: exit 8, stderr starts with the MBG-W1 line for argument 2; `me ndef <MS1>` (an ms-codec card) still contains `is SECRET key material. It can spend everything derived from it, forever.` |

### 5.1 Commands run

Environment for every cargo call: `PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.85.0` (`cargo 1.85.0 (d73d2caf9
2024-12-31)`; the repo has no rust-toolchain file, `.github/workflows/release.yml:57` pins `1.85.0`),
`CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only`,
`TMPDIR=/scratch/cache/tmp/fix-me-bip93-guard-1208`, `. ~/bin/jobserver-env && env -u DISPLAY -u WAYLAND_DISPLAY
build-at-const-path`.

    git apply --include='crates/me-cli/tests/*' /scratch/cache/arch-secrest/logs/me-scratch.patch
    cargo nextest run --locked -p mnemonic-engrave --test argv_secret_guard --build-jobs 6 -j 6 --no-fail-fast

RED (log `/scratch/cache/fix-me-bip93-guard-1208/red.log`):

    Summary [   0.302s] 9 tests run: 7 passed, 2 failed, 0 skipped
        FAIL [   0.003s] (1/9) mnemonic-engrave::argv_secret_guard an_ms1_shaped_token_is_named_as_a_secret_or_share
        FAIL [   0.151s] (8/9) mnemonic-engrave::argv_secret_guard every_ms1_shaped_token_is_refused_by_the_guard_on_every_surface

Row 1's panic (`argv_secret_guard.rs:432`): `180 of 180 rows:`; of them 72 `echoed true`, 108 `echoed false`;
162 `rc Some(64)`, 18 `rc Some(32)` (12 `bundle` rows and the 6 positional `sysw show` rows). Excerpt:

    me  1 / BIP-93 vector 1 secret: rc Some(64), echoed true
    me  2 / BIP-93 vector 1 secret: rc Some(64), echoed false
    me bundle 2 / BIP-93 vector 1 secret: rc Some(32), echoed true
    me sysw help 1 / damaged card (last char): rc Some(64), echoed true

(The label's number is the shape's token count, so the positional and `--in=X` rows both print `1`.)
Row 2's panic (`:438`): `left: Some(64) right: Some(8)`, stderr `error: unexpected argument
'ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw' found` (clap echoing BIP-93 vector 1).

### 5.2 Scratch GREEN (architect's fix added, then both removed)

    git apply --include='crates/me-cli/src/*' /scratch/cache/arch-secrest/logs/me-scratch.patch
    cargo nextest run --locked -p mnemonic-engrave --test argv_secret_guard --build-jobs 6 -j 6 --no-fail-fast
    cargo nextest run --locked --workspace --build-jobs 6 -j 6 --no-fail-fast
    cargo clippy --locked -p mnemonic-engrave --all-targets -- -D warnings
    cargo fmt --check
    git checkout -- crates/me-cli/src/main.rs crates/me-cli/tests/argv_secret_guard.rs

    Summary [   0.299s] 9 tests run: 9 passed, 0 skipped                  (green.log)
    Summary [  34.019s] 1007 tests run: 1007 passed, 2 skipped            (full-green.log)
    clippy: Finished, exit 0                                                (clippy.log)
    fmt --check: exit 1, layout diffs in argv_ms1_shaped and MS1_SHAPED     (fmt.log)

### 5.3 Builder notes

- Run `cargo fmt` after transcribing; the gate's fmt check fails on the patch as written.
- No existing test changes: the full workspace suite passes with the fix (1007 of 1007), including
  `the_guard_refuses_nothing_it_should_not` (the guard's false-positive pins).

## 6. Tests

- New: rows 1 and 2 (§5), in `crates/me-cli/tests/argv_secret_guard.rs`, with the `MS1_SHAPED` table.
- Changed: none.
- Order: RED commit = the tests, after `cargo fmt` (§10 Q3 lists them). GREEN commit = §2 code, §2.3 comment, §3 spec
  sentence, `cargo fmt`; the suite passes.

## 7. Review class

`review-class.sh <wt> origin/master` on the scratch patch as a commit: `C other production` (main.rs) and `D tests`
(the script's path lists are mr and rw paths). Class **A** by judgement, overriding upward: the change adds a
holder-facing refusal (MBG-W1) on the secret-handling path, and it decides which argv values are refused before
the parser can echo them. Review: Opus slice on the guard's shape rule (false positives against
`the_guard_refuses_nothing_it_should_not`, false negatives against BIP-93 :70-78 and :179), plus a Sonnet static
read.

## 8. Points this document decides that the ruling does not literally state (DECIDED)

1. Placement of `argv_ms1_shaped` above `argv_candidates`'s doc comment, not between it and its fn (§2.1).
2. The doc-comment correction at `main.rs:758-763` (§2.3).
3. The spec sentence (§3).
4. No toolkit manual edit (§4.2).
5. Wording id `MBG-W1` (§4.1).
6. Toolchain `1.85.0` for the RED/GREEN runs (§5.1).
7. Review class A by judgement (§7).

## 9. FOLLOWUPS

No line is added by the PR. After it merges, the line below is direct-pushed with the GREEN sha filled in:

    - [me-argv-guard-misses-bip93-v1] status=closed@<GREEN sha> grade=I kind=secret owner=me-bip93-guard filed=2026-12-02 src=coordinator/agent-reports/architect-secret-rest-1208.md repo=mnemonic-engrave :: me's pre-parser argv guard now refuses every ms1-shaped token at exit 8 before clap can echo it: ms1, then only ASCII letters, digits or ?, 45 or more, read on the card form (whitespace, -, comma and non-ASCII dropped, edge punctuation other than ? trimmed) of each = or : piece of a token and of its tail from each later word; that covers BIP-93 secrets and shares outside the ms1 profile, split shares and grouped or damaged copies (MBG-W2), and a record classify places only through such a form gets MBG-W3; --allow-argv-secret lifts neither, only a record sysw pack admits as written (architect-secret-rest-1208 Q6, architect-me-bip93-r1-1208 Q2, architect-me-bip93-r2-1208 Q1)
    - [me-argv-override-normalised-echo] status=closed@<GREEN sha> grade=I kind=secret owner=me-bip93-guard filed=2026-12-08 src=coordinator/agent-reports/review-me89-s1-1208.md refs=me-argv-override-flag-slot-echo repo=mnemonic-engrave :: under --allow-argv-secret a constellation ms1 card glued to a flag (--in:<MS1>, --in=<MS1>, --seal-secret=<MS1>) was lifted and echoed by clap or the reader (rc 64 or 32); the override now lifts only a record sysw pack admits as written and refuses the rest at exit 8 with MBG-W3 (architect-me-bip93-r2-1208 Q1); flag slots written with a space stay open under me-argv-override-flag-slot-echo
    - [me-argv-guard-phrase-edge-punct-echo] status=open grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-bip93-r2-1208.md refs=me-argv-guard-ms1-residue repo=mnemonic-engrave :: a BIP-39 phrase passed as one argv token with edge punctuation or quotes (<phrase>. or <phrase>, or "<phrase>" with the quotes inside the token, or (<phrase>)) is placed by no guard candidate, because the card form drops the spaces a phrase needs, so clap echoes the whole phrase at rc 64 on me, me ndef and me bundle (measured on a99a5b90 and on the r2 scratch fix; sysw show and hash exit 64 without echo, sysw pack refuses at rc 2 without echo); pre-existing (642e8442 candidates were the token and its = pieces, trimmed and lowercased); fix direction: also classify each piece with edge punctuation trimmed and whitespace kept
    - [me-argv-word-run-override-remedy] status=open grade=I kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-bip93-r2-1208.md repo=mnemonic-engrave :: the unquoted-phrase refusal (12 or more BIP-39 words as separate argv tokens) prints "me sysw pack --allow-argv-secret proceeds", but under the override each word becomes a record and sysw pack refuses at rc 2 (not a form this container can place), so the printed remedy fails as printed (no echo, nothing written); pre-existing; fix direction: give the word run MBG-W3's remedy and do not lift it, as r2 Q1 does for a record placed only after normalising

After the merge, also direct-push these four lines (F, verbatim; fill <GREEN sha> in the first two):

    - [me-argv-guard-ms1-grouped-card] status=closed@<GREEN sha> grade=I kind=secret owner=me-bip93-guard filed=2026-12-08 src=coordinator/agent-reports/architect-me-bip93-r1-1208.md refs=me-argv-guard-misses-bip93-v1 repo=mnemonic-engrave :: a space-, tab-, NBSP-, hyphen- or comma-grouped ms1 card in one argv token is refused at exit 8: argv_candidates adds each piece's card form (whitespace, -, , and non-ASCII dropped), so classify and the ms1 shape see the card whole (pins every_grouped_damaged_or_punctuated_ms1_copy_is_refused_on_every_surface, a_grouped_ms_codec_card_keeps_the_classifier_wording)
    - [me-argv-guard-ms1-off-shape-damage] status=closed@<GREEN sha> grade=I kind=secret owner=me-bip93-guard filed=2026-12-08 src=coordinator/agent-reports/architect-me-bip93-r1-1208.md refs=me-argv-guard-misses-bip93-v1 repo=mnemonic-engrave :: the ms1 shape now takes ASCII letters, digits and ? after ms1, 45 or more (BIP-93 :157-159 b/i/o and ? repairs, :179 + :421 up to three dropped characters), on each = and : piece, with ASCII punctuation trimmed from its ends and from each later word on; trailing text, a label, quotes, a period and a zero-width space no longer hide it; the residue is filed as me-argv-guard-ms1-residue
    - [me-argv-guard-ms1-residue] status=open grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-bip93-r1-1208.md refs=me-argv-guard-ms1-off-shape-damage repo=mnemonic-engrave :: ms1 forms the shape rule leaves to clap, which echoes them whole at rc 64 (measured on the r1 scratch fix): text glued to the front with no separator (x<ms1>, seed<ms1>), punctuation inside other than ? and the group separators (. _ * / as erasures or separators), and copies under 45 characters (four or more dropped; a 35-character prefix already holds a 128-bit seed); catching them needs substring or path matching, which refuses public xpubs (about 1 in 2,800 random xpub-shaped strings contain ms1 early enough, measured) and the file names F-267 keeps readable
    - [me-argv-override-flag-slot-echo] status=open grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-bip93-r1-1208.md repo=mnemonic-engrave :: under --allow-argv-secret the guard is lifted for material classify recognises, so a constellation ms1 card put in a flag's slot is echoed whole: sysw pack --allow-argv-secret --out p.bin --in <MS1> (rc 32, "No such file"), --expect <MS1> and seal --iterations <MS1> (rc 64); pre-existing (same on the Q6 binary); the flag-name layer (F-268) is the natural owner

## 10. r1 amendments (coordinator agent-reports/architect-me-bip93-r1-1208.md; binds over §§1-9)

### Q1 (I-1): the shape arm gets its own text (MBG-W2), exit 8, and the override does not lift it
- **Text.** I amend the reviewer's text. Exact stderr below; `<purge>` is `history_purge_block(argv_surface(argv))`, unchanged:
  ```
  me: argument <i> on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET key material -- an ms1 string (a codex32 secret or share, or a damaged copy of one). A secret, or enough of its shares, can spend everything derived from it, forever.
        Refused BEFORE the command line was parsed; nothing was read and nothing was written.
        argv is public: /proc, `ps` and your shell history all keep a copy, so the argument parser must not be allowed to echo it back in an error message.
        No `me` command takes this string, by any channel: `me sysw pack` and `me seal` place only constellation `ms1` records, and `me`, `me ndef` and `me bundle` refuse every `ms1`. `--allow-argv-secret` does not lift this refusal. Keep it off argv.

        <purge>
  ```
  The code is a sibling fn `argv_refusal_ms1_shaped(argv, i)` (main.rs:769 of the patched file). `argv_refusal` and its callers are unchanged.
  Wording id **MBG-W2**. MBG-W1 is now MBG-W2's first line.
  Changed 2026-12-25 (Q1 of the me deep read): for a string whose checksum does not verify, before <purge>: "If it is the
  name of a file, give the file's full path, with its folder in front: /home/me/cards/NAME."
- **Exit code.** 8 (EXIT_REFUSED), unchanged.
- **Override: it does NOT bypass this arm.** It still bypasses the word run, and the
  classifier arm for a record placed as written: `classify` forbids the exact argv bytes and `sysw pack`'s spelling rule (SPEC
  §5.3.3) admits them. A token placed only through a normalised candidate gets MBG-W3, with or without it (r2 Q1).
- **Why.**
  - Each claim in the text was measured on the fixed binary (channels.log). 9 forms each went through a file to the 6 file channels:
    `sysw pack --in`, `seal --seal-secret --in`, `seal --in`, `ndef --in`, `--in` and `bundle --in`. The forms were BIP-93 v1, v2, v4,
    the split share, grouped v1, `o`, `?`, the 47-character copy and the damaged MS1 card. Result: 45 runs at rc 2 and 9 at rc 8
    (`seal` without `--seal-secret`). 0 of 54 echoed.
  - So the bypass buys nothing. It also leaks: on the Q6 binary, with the guard lifted, probe1.log measured 8 echo shapes for v1 and
    v2: `sysw pack … --in <v>` (rc 32), `--in=<v>` (rc 32), `--expect <v>` (rc 64), `--as <v>` (rc 64), `--passphrase-words <v>` (rc 64),
    `seal … --in <v>` (rc 32), `--iterations <v>` (rc 64) and `--seal-secret=<v>` (rc 64). The positional record reached the
    container at rc 2.
  - Refusing first removes every one of them. The sentence "`--allow-argv-secret` does not lift this refusal" spares the holder one
    failed retry.
  - The reviewer's "the converter" is replaced by "`me`, `me ndef`", because the holder can type those.
- **Existing test that changes (fold).** `seal_cli::refuses_an_ms1_too_long_for_the_seed_plate` passed its 91-character card on argv
  with `--allow-argv-secret`. Under r1 the guard answers first. The failing run (first ws.log, since overwritten) showed
  `Unexpected stderr, failed var.contains(91 characters) … var: me: argument 3 on ARGV … an ms1 string … No \`me\` command takes …`.
  - The patch moves the card into an `--in` file, which keeps seal's own check pinned. Measured: `me seal --seal-secret --in r.txt
    --out p.uf2` gives rc 2, "this codex32 secret is 91 characters; the machine can engrave at most 90".
- **Manual lockstep (changes Q6's "none").** In tk `docs/manual/src/40-cli-reference/48-me.md:43` (origin/master 842e7fb3), replace
  "`--allow-argv-secret` (`sysw pack`, `seal`) proceeds; use it" with:
  > "`--allow-argv-secret` (`sysw pack`, `seal`) proceeds, except for an `ms1` string neither verb can place (a BIP-93 secret or share outside the constellation profile, or a damaged copy), which is refused even with it; use it"

  It goes in a one-line tk PR, landed with or after the me PR.

### Q2 (S-1, S-2): yes, widen it. This is the rule, checked against BIP-93 (sha256 c847c6e5…84ec, re-fetched, identical)
- **Candidates** (`argv_candidates`, patched main.rs:643):
  - the token;
  - its `=` pieces, then the `:` pieces of each, so `pass:<hex>` stays whole. Splitting on both at once broke 24 rows of
    `no_argv_forbidden_class_reaches_stderr_on_any_surface`, because `--in=pass:…` and `--in=tx:…` were lost; the patch fixes that;
  - for each piece (trimmed and lowercased), its card form and the card form of its tail from each later whitespace word.
- **Card form** (`argv_card_form`, :620): drop whitespace, `-`, `,` and every non-ASCII character, then trim ASCII punctuation other
  than `?` from both ends.
- **Classification.** `classify` sees the token as written and every candidate. A record
  placed as written keeps `argv_refusal` (class wording and both remedies). A record placed only through a candidate (grouped,
  labelled, quoted, punctuated, padded, mis-spaced, uppercase, or an `=`/`:` piece) keeps the class wording and gets MBG-W3's
  remedy, which the override does not lift (r2 Q1; pinned).
- **Shape** (`argv_ms1_shaped`, :608): starts `ms1`; after that only ASCII letters, digits and `?`; length 45 or more.
- **The refusal.** The shape arm fires for a token when no candidate of it is argv-forbidden and some candidate is shaped. This holds
  with or without the override.
- **BIP-93 basis:**
  - :70 HRP `ms` and separator `1`; :82 one case. Lowercasing covers both, and mixed case too (:159, "incorrect case as erasures").
  - :157 repairs B/O/I misreads, so all letters are allowed. :158 `?` is an erasure. :159 other non-bech32 characters are erasures, so
    digits including `1` are allowed.
  - :179 the shortest valid length is 48. :421 there are six-character length gaps "for optional insert/delection correction". 45 is
    half that gap below 48, so a copy short by up to 3 characters still has 48 as its only target.
  - No upper bound (the 127-character long form, :179).
  - The toolkit prints groups with whitespace and its intake strips `-` and `,` (tk 41-mnemonic.md:456-457).
- **Measured, closing all 16 cases** (480 rows: 16 forms × 10 surfaces × 3 shapes): space and hyphen groups, `o`, `i`, `b`, `1`, `?`,
  47 and 45 characters, `<v>.`, `"<v>"`, `share:<v>`, `--in:<v>`, `<v>`+ZWSP, `<v> extra` and `share a <v>`. residue-r1.log also
  closes tab, newline and NBSP groups.
- **Legit argv it must not refuse, and does not:**
  - subcommand words, flags, paths (`<ms1>.txt` and `/x/<ms1>` stay readable, F-267), `ms1` tokens under 45 or with `.`, `_` or `/`
    inside, md1/mk1, `text:`, `pass:`/`tx:` (still class-refused), descriptors and numbers;
  - `the_guard_refuses_nothing_it_should_not` and `the_path_shape_out_of_reach_is_pinned` pass;
  - fp_probe.py ran every `me …` line in me's 2182 tracked `*.md`/`*.sh` files and in tk origin/master `docs/` (352 `.md`): 1431 distinct
    argvs, each run with a trailing unknown flag so clap stops before any side effect. **0 differ between the Q6 and r1 binaries.** 9
    are refused by both: historical agent reports that expected a refusal (fp2.log);
  - not covered by the probe: `\`-continued lines, variable expansion, and any text after a shell operator.
- **Left open (residue-r1.log, rc 64 with the value echoed):**
  - text glued to the front with no separator (`x<v>`, `seed<v>`);
  - punctuation inside other than `?` and the group separators (`.`, `_`, `*`, `/`);
  - copies under 45 characters (4 or more dropped). A 35-character prefix of v1 already holds the 128-bit seed (9 header + 26
    payload).
  - **Grade I** by the likelihood test: condition (1) fails because clap echoes the secret, as Q6 ruled. kind=secret, listed, not
    gating in alpha.
- **Rejected:**
  - Match `ms1` anywhere in a token: 142 of 400,000 random xpub-shaped strings (1 in 2,817) would be refused, and so would F-267 paths.
  - Minimum length 35: with `-` stripped it refuses hyphenated `ms1-…` names.
  - The reviewer's rule as written: it leaves `1`, `.`, label and ZWSP leaks that this rule closes at no measured false-positive
    cost.
- **FOLLOWUPS lines** (`/scratch/cache/arch-me-bip93-r1/logs/proposed-followups.md`, lint rc 0 with a 7-hex sha):
  - `me-argv-guard-ms1-grouped-card` and `-off-shape-damage` are filed `closed@<GREEN sha>`;
  - `me-argv-guard-ms1-residue` and `me-argv-override-flag-slot-echo` are filed open. The second is pre-existing: Q6 also lifts the
    whole guard under the override. Measured on r1 with the MS1 card: `--in` rc 32, `--expect` and `--iterations` rc 64, all echoed.
    The flag-name layer F-268 is its natural owner. **Owner: open question for the coordinator.**
- **secret-criticals rows:**
  - `| me-argv-guard-ms1-grouped-card | mnemonic-engrave | I | grouped ms1 card in one argv token passed the guard and clap echoed it | agent-reports/review-fixdoc-me-bip93-guard-1208.md S-1 | fixed by the me-bip93-guard PR (architect-me-bip93-r1-1208 Q2) |`
  - `| me-argv-guard-ms1-off-shape-damage | mnemonic-engrave | I | BIP-93-repairable damaged or punctuated ms1 copies were echoed at rc 64 | agent-reports/review-fixdoc-me-bip93-guard-1208.md S-2 | fixed by the me-bip93-guard PR; residue me-argv-guard-ms1-residue |`
  - `| me-argv-guard-ms1-residue | mnemonic-engrave | I | glued-prefix, inner-punctuation and <45-char ms1 copies still echoed at rc 64 | agent-reports/architect-me-bip93-r1-1208.md Q2 | open |`
  - `| me-argv-override-flag-slot-echo | mnemonic-engrave | I | under --allow-argv-secret an ms1 card in a flag slot is echoed (rc 32/64) | agent-reports/architect-me-bip93-r1-1208.md Q2 | open |`

### Q3: RED rows, and the §3 and §2.3 texts
- **Rows in argv_secret_guard.rs** (exact code in the patch at :193-522):
  - Updated row 2, `an_ms1_shaped_token_is_named_as_a_secret_or_share`: it also asserts MBG-W2's remedy sentence, and that neither
    `records.txt` nor `proceeds` appears.
  - New `every_grouped_damaged_or_punctuated_ms1_copy_is_refused_on_every_surface`: `MS1_COPIES` (16 forms) × 10 surfaces × 3 shapes,
    asserts `rows == 480`. Each row must be a guard refusal, and neither the value nor V1 may appear on stderr.
  - New `a_grouped_ms_codec_card_keeps_the_classifier_wording`: `me ndef "ms10e ntrsq … 34v7f"` gives a guard refusal with the
    classifier's sentence and nothing echoed.
  - New `the_override_does_not_lift_the_ms1_shape_refusal`: the 9 override argvs from Q1 must each give rc 8 with "an ms1 string", no
    V1 on stderr and no file written.
  - New `an_ms1_prefixed_path_or_short_token_is_not_refused_by_the_shape_rule`: M-1's test widened to `ms1qqqqqqq`, V1[..44], the
    `-`/`.txt` name, an `_` name and `<v1>/notes`, under `ndef --in` and `bundle --in`.
- **RED on the Q6 code plus these tests** (red-q6b.log): `13 tests run: 9 passed, 4 failed`.
  - Row 2: stderr still says "Use a private channel instead: me sysw pack --in records.txt".
  - Grouped card: `error: unexpected argument 'ms10e ntrsq qqqqq … 34v7f' found`.
  - Override: `9 rows`: 2 at rc 2, 2 at rc 32 echoed, 5 at rc 64 echoed.
  - Copies: `480 of 480 rows`, 197 echoed, 434 at rc 64 and 46 at rc 32.
- **The negative row passes on Q6**, so it is plant-proved. Under r1, plants P1 (`>= 44`) and P2 (charset `true`) each give
  `13 tests run: 12 passed, 1 failed` on that row.
- **GREEN (r1):**
  - `argv_secret_guard` + `seal_cli`: 31 of 31 passed;
  - `--workspace`: `1011 tests run: 1011 passed, 2 skipped`;
  - `cargo clippy --locked -p mnemonic-engrave --all-targets -- -D warnings`: 0;
  - `cargo fmt --check`: 0.
- **Plants, each killed** (plants2.log; `13 run: 12 passed, 1 failed` each):

  | plant | change | test that fails |
  | --- | --- | --- |
  | P1 | `len >= 44` | negative row |
  | P2 | charset `true` | negative row |
  | P3 | `len >= 46` | copies row |
  | P4 | no `?` | copies row |
  | P5 | keep `-` | copies row |
  | P6 | override returns None | override row |
  | P7 | no `:` split | copies row |
  | P8 | no end trim | copies row |
  | P9 | old frame on the shape arm | row 2 |
  | P10 | no word tails | copies row |

- **§3 spec sentence.** This replaces I-2's proposal. In SPEC_constellation_cli_uniformity.md:888-891, replace the 4-line item with:
  ```
  2. **VALUE-SHAPE, additive.** For material arriving positionally, where no flag
     declares it: `tx:` by prefix, `mt1` by HRP, `ms1` by shape, a BIP-39 mnemonic
     by wordlist. The `ms1` shape is read on each `=`- or `:`-separated piece of a
     token and on its tail from each later word, trimmed and lowercased, with
     whitespace, `-`, `,` and non-ASCII characters dropped and ASCII punctuation
     other than `?` trimmed from its ends: `ms1`, then only ASCII letters, digits
     and `?`, 45 or more in all. That is every BIP-93 secret and share, grouped or
     not, and a copy damaged by misreads, `?` erasures or up to three dropped
     characters; text glued to its front, other punctuation inside it and shorter
     copies are not caught (me-argv-guard-ms1-residue). `--allow-argv-secret`
     never lifts this shape for a token the classifier does not place. This is
     what `mt` and `me` have today, and it stays — it catches what layer 1
     cannot, namely a bearer artifact pasted where no flag named it.
  ```
- **§2.3 comment.** This replaces I-2's proposal; it is applied in the patch. The 6-line old block becomes:
  ```
  /// **It asks `me`'s own classifier first** — `classify(token)`, then
  /// [`Class::is_argv_forbidden`], the union of `is_secret()` and `is_bearer()`,
  /// **five** classes with `pass:` among them. Two earlier drafts of this work
  /// enumerated first surfaces and then shapes, and both lists came up short; the
  /// classifier defines the set. **One shape is added on top** (architect Q6 and
  /// r1 Q2, me-argv-guard-misses-bip93-v1): the classifier decodes only the `ms1`
  /// profile, so a BIP-93 secret or share outside it, or a grouped or damaged
  /// copy, would reach clap; [`argv_ms1_shaped`] refuses those by shape, even
  /// under `--allow-argv-secret`.
  ```
- **Other FIX-doc texts this changes (fold):**
  - §1.1:43-44 becomes "…and a damaged or grouped copy as the card itself (BIP-93 :157-161, :421; limits in
    me-argv-guard-ms1-residue): the rule refuses the shape, not a decoded class."
  - §2.1 and §2.2 follow the patch.
  - §4's override sentence becomes "exit 8, MBG-W2, value absent".
  - §4.1 adds an MBG-W2 row.
  - §4.2 takes the tk edit above.
  - §6 Changed: `seal_cli::refuses_an_ms1_too_long_for_the_seed_plate` moves to `--in`.
  - §9 text: "…ms1 then letters, digits or ?, 45 or more, after the card form".
  - M-2, M-3 and the Nits stand as transcription. M-3: the RED commit is formatted.
- **Fold needed:** yes, the FIX doc plus the tk one-line PR. The track stays small-fix, class A.

## 11. r2 amendments (coordinator agent-reports/architect-me-bip93-r2-1208.md; binds over §§1-10)

### Q1 (s1 I-1): the reviewer's direction, with a stricter "as written". New refusal MBG-W3, exit 8, not lifted by the override
- **Rule.** A token is placed *as written* when `classify(token)` (the exact argv bytes) is argv-forbidden AND
  `sysw::spelling_fault(token, class)` is None. That is SPEC §5.3.3, which `sysw pack` admission applies: no padding, no
  line break, and one space between a phrase's words. `spelling_fault` becomes `pub` (sysw/mod.rs:680).
  - Placed as written: `argv_refusal`, unchanged. The override lifts it.
  - Otherwise, if any `argv_candidates` form is argv-forbidden: MBG-W3, with or without the override.
  - Otherwise, if shaped: MBG-W2, unchanged.
  - The word run is unchanged (lifted by the override).
  - Code: patched main.rs:789-834 (`argv_refusal_unplaced`, `argv_forbidden_what`) and :913-972 (`argv_secret_guard`). The
    override's separate `find_map` branch is gone: one loop with `if overridden { continue }` on the as-written arm.
- **MBG-W3, exact stderr** (w3-exact.txt; `<purge>` is `history_purge_block(argv_surface(argv))`; `<what>` is the class wording
  `argv_refusal` already uses):
  ```
  me: argument <i> on ARGV (arguments count from 0, and 0 is `me` itself) is <what>.
        Refused BEFORE the command line was parsed; nothing was read and nothing was written.
        argv is public: /proc, `ps` and your shell history all keep a copy, so the argument parser must not be allowed to echo it back in an error message.
        As written it is not a record `me sysw pack` takes, so `--allow-argv-secret` does not lift this refusal. Write the record alone on a line of a file, in lowercase, with nothing added around it (no label, quotes or punctuation) and no spaces or hyphens inside it (a BIP-39 phrase keeps one space between words), and pass the file:
            me sysw pack --in records.txt --out p.bin

        <purge>
  ```
  Exit code 8 (EXIT_REFUSED).
- **Why this rule and this text (measured, base-probe.log vs r2-probe.log, `scripts/set1.sh`, 45 rows).**
  - `sysw pack` stores records "exactly as given".
  - On a99a5b90 under `-A` these all give rc 2, and the same text in records.txt gives rc 2 too, so both W1 remedies fail:
    - uppercase MS1, ` <MS1>` ("begins or ends with whitespace");
    - a doubled-space, tab or LF phrase (spelling-base.log, T_SEP/T_LF);
    - `seed: <MN>`, `<MT1>.`, upper `TX:` (rc 2).
  - So the reviewer's trim+lowercase `argv_raw_placed` would still print "proceeds" for uppercase and padded tokens. Plant B
    below is that rule, and it fails 4 rows.
  - The reviewer's text "one unbroken string" is wrong for a phrase (`seed: <MN>` goes through the same arm). Mine names the
    phrase spacing.
  - Each W3 instruction was run as printed: records.txt holding MS1, MNEMONIC, MT1 or lowercase TX gives rc 0 (control row, and
    the tx probe).
  - "`me sysw pack` takes" rather than "`me` takes": `seal -A` accepted a padded card at rc 0 on a99a5b90, so "`me`" would be
    false there.
- **Deltas, a99a5b90 → r2** (45 rows; rc pairs counted from the logs):
  - rc 2→8: 13 rows (`-A`: grouped, `.`, `share:`, upper, padded, `x=`, `seed:`, `<MT1>.`). rc 32/64→8: 3 rows, the 3 echoes
    (`--in=<MS1>`, `--in:<MS1>` ×2); now 0 echoes.
  - rc 0→8: 1 row, `seal -A … " <MS1>"`. This is the one working path lost; accepted, because W3 names a remedy that works.
  - Also `seal -A --seal-secret=<MS1>`: rc 64 echo → rc 8 (flag-slot.log).
  - Space-separated slots (`--in <MS1>` rc 32, `--iterations <MS1>` rc 64) are unchanged; me-argv-override-flag-slot-echo stays
    open.
  - Without the override the refused set is identical; only the text differs. fp_probe.py, 1435 doc argvs: **0 differ**.
- **s1's SECRET me-argv-override-normalised-echo** is fixed by this patch (`--in:`, `--in=`, `--seal-secret=` all rc 8, no echo).
  Its closing FOLLOWUPS line is below.
- **mt precedent, rejected.** mt's `admitted_form` hands the verb "the bytes `--in` would have read" (mt validate.rs:1307-1312
  @27d2dfe). me's `--in` reads a record as given (grouped and padded lines give rc 2, measured). So mt's own principle yields this
  rule. Handing a normalised form would make argv laxer than the file channel, and W1's file remedy would still fail.
- **§10 Q1 amended sentence** (FIX doc :258): "**Override: it does NOT bypass this arm.** It still bypasses the word run, and the
  classifier arm for a record placed as written: `classify` forbids the exact argv bytes and `sysw pack`'s spelling rule (SPEC
  §5.3.3) admits them. A token placed only through a normalised candidate gets MBG-W3, with or without it (r2 Q1)."
- **§10 Q2 amended sentence** (:290): "**Classification.** `classify` sees the token as written and every candidate. A record
  placed as written keeps `argv_refusal` (class wording and both remedies). A record placed only through a candidate (grouped,
  labelled, quoted, punctuated, padded, mis-spaced, uppercase, or an `=`/`:` piece) keeps the class wording and gets MBG-W3's
  remedy, which the override does not lift (r2 Q1; pinned)."
- **tk manual** (replaces r1's text; tk origin/master 842e7fb3 `docs/manual/src/40-cli-reference/48-me.md:43`). Replace
  "`--allow-argv-secret` (`sysw pack`, `seal`) proceeds; use it only where argv is not a public channel." with:
  > "`--allow-argv-secret` (`sysw pack`, `seal`) proceeds only for a record written as `sysw pack` takes it: a grouped, labelled, quoted or punctuated record, and an `ms1` string neither verb can place (a BIP-93 secret or share outside the constellation profile, or a damaged copy), are refused even with it. Use it only where argv is not a public channel."

  Not run through tk's manual lint (a tk PR gate).
- **M-1 and M-2 are unchanged.** The shape arm and `argv_candidates` are untouched, so both are filed as planned.

### Q2: texts
- **(a) §9 closing line** (replaces FIX doc :234; lint rc 0 with a placeholder sha; `logs/proposed-followups.md` line 1):
  `- [me-argv-guard-misses-bip93-v1] status=closed@<GREEN sha> grade=I kind=secret owner=me-bip93-guard filed=2026-12-02 src=coordinator/agent-reports/architect-secret-rest-1208.md repo=mnemonic-engrave :: me's pre-parser argv guard now refuses every ms1-shaped token at exit 8 before clap can echo it: ms1, then only ASCII letters, digits or ?, 45 or more, read on the card form (whitespace, -, comma and non-ASCII dropped, edge punctuation other than ? trimmed) of each = or : piece of a token and of its tail from each later word; that covers BIP-93 secrets and shares outside the ms1 profile, split shares and grouped or damaged copies (MBG-W2), and a record classify places only through such a form gets MBG-W3; --allow-argv-secret lifts neither, only a record sysw pack admits as written (architect-secret-rest-1208 Q6, architect-me-bip93-r1-1208 Q2, architect-me-bip93-r2-1208 Q1)`
- **(b) Spec** (SPEC_constellation_cli_uniformity.md:897-900@a99a5b90). Replace from "`--allow-argv-secret`" to the end of
  item 2 with (3-space list indent):
  "`--allow-argv-secret` lifts only a record `sysw pack` admits as written, so never this shape. `mt` has this layer today for its own material (a PSBT, an `mt1` string or chunk, hex) and `me` for the classes above; it stays — it catches what layer 1 cannot, namely a bearer artifact pasted where no flag named it."
  mt's shapes are quoted from mt origin/HEAD 27d2dfe `crates/mt-cli/src/argv.rs:7-11`.
- **(c) §2.3 comment** (in the patch, main.rs:884-895). After "…and both lists came up short; the classifier defines the set."
  it reads: "It sees the token as written and every [`argv_candidates`] form, so a grouped or labelled constellation card is still
  placed; one placed only that way gets its own remedy (MBG-W3). **One shape is added on top** (architect Q6 and r1 Q2,
  me-argv-guard-misses-bip93-v1): the classifier decodes only the `ms1` profile, so a BIP-93 secret or share outside it, or a
  damaged copy, would reach clap; [`argv_ms1_shaped`] refuses those by shape (MBG-W2). `--allow-argv-secret` lifts only a record
  `sysw pack` admits as written."
- **Fold decision.**
  - A header note suffices for §§1-3 and §§5-8 (narrative of the pre-r1 ruling). Text, added under the r1 note at :12:
    "**Amended (r2, 2026-12-08):** coordinator `agent-reports/architect-me-bip93-r2-1208.md` binds as §11 (MBG-W3 and the
    as-written override). §§1-8 record the pre-r1 ruling and are not folded; where they differ, §10 and §11 bind."
  - **But §4.1, §4.2 and §9 are replaced in place**, because later agents copy them verbatim. A header note does not stop a lander
    pushing the wrong line (M-3).
    - §9: (a) above, plus lines 2-4 of `logs/proposed-followups.md`.
    - §4.2: the tk text above.
    - §4.1: MBG-W1 kept. Add **MBG-W2** = the r1 remedy sentence ("No `me` command takes this string, by any channel: … Keep it
      off argv.") and **MBG-W3** = the "As written … pass the file:" sentence plus its command line. Source r1 Q1 / r2 Q1.
      Status: DECIDED by the architect, 2026-12-08.
  - The heading count changes to "3 wordings, MBG-W1..W3".

### Q3: RED rows (mine replace rv1-rv3) and existing tests
- **New rows** (argv_secret_guard.rs in the patch):
  - `unplaced_forms()` has 16 forms. MS1 in 11 spellings: space and hyphen groups, `.`, quoted, `share:`, `share a`, ZWSP,
    `--in:`, `--in=`, upper, padded. MNEMONIC in 4: `seed:`, upper, doubled space, LF. Plus `<MT1>.`.
  - `a_record_placed_only_after_normalising_gets_its_own_remedy`: 16 forms × {`sysw pack --out`, `ndef`}. Each must be a guard
    refusal with the class wording and the MBG_W3 sentence, without "proceeds", and with nothing echoed.
  - `the_override_lifts_only_a_record_placed_as_written`: 16 forms × {`sysw pack -A`, `seal -A --seal-secret`}. Each must be a
    guard refusal with MBG_W3 and nothing echoed, and no file is written.
  - Control `the_unplaced_remedy_works_as_printed_and_the_override_still_lifts`: MS1, MNEMONIC and MT1 in records.txt → rc 0;
    `sysw pack -A <record>` → rc 0; `seal -A --seal-secret MS1` → rc 0.
- **Existing tests that change:**
  - `a_grouped_ms_codec_card_keeps_the_classifier_wording`: adds MBG_W3 and no-"proceeds" asserts.
  - `the_override_does_not_lift_the_ms1_shape_refusal`: its message prints `args.join(" ")` (s2 N-2).
  - `sysw_cli::pack_refuses_a_wrapped_mnemonic_on_argv` R4: the `-A` half expects rc 8, MBG-W3, no echo, no wire. T_LF stays
    pinned by R11.
- **RED on a99a5b90 src with these tests** (red.log): `126 tests run: 122 passed, 4 failed`.
  - The grouped row: no MBG_W3.
  - Both new rows: `32 rows` each (every form). For example, `me sysw pack --allow-argv-secret "<grouped>": rc Some(2): … not a
    form this container can place`, and `--in:<MS1>` rc 64 echoed.
  - R4: rc 2 with T_LF.
  - The control passes on a99a5b90, as a control should. Plant C kills it.
- **GREEN** (final patch): argv_secret_guard+seal_cli+sysw_cli `144 tests run: 144 passed`; `--workspace` `1014 tests run:
  1014 passed, 2 skipped`; clippy `--all-targets -D warnings` rc 0; lib `--no-default-features` clippy rc 0; fmt --check rc 0.
- **Plants** (plants.log, `scripts/plants.py`). Each one is killed; the test that fails is named:

  | plant | change | fails |
  | --- | --- | --- |
  | A | override lifts every forbidden candidate (a99a5b90) | override row, 32 rows |
  | B | as-written = trim+lowercase (s1's rule) | both new rows, 4 rows each (upper MS1, upper phrase) |
  | C | override lifts nothing | control; allow_argv_secret_binds_only_where_it_is_declared |
  | D | unplaced arm prints `argv_refusal` | both new rows (32 each) and the grouped row |
  | E | no `spelling_fault` clause | both new rows, 6 rows each |
