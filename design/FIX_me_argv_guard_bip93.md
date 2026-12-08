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

## 1. The defect (measured on master 642e8442)

- The guard asks only `classify` (`crates/me-cli/src/main.rs:801@642e8442`) and skips every candidate whose class
  is not argv-forbidden (`:802-803@642e8442`). `classify` decodes the constellation `ms1` profile (an `entr` id,
  profile lengths), so a valid BIP-93 secret outside that profile, any share of a split (`ms12...`, `ms13...`), and a
  card one character off (BCH-repairable, BIP-93 :161) all come back not-forbidden and reach clap.
- clap then refuses them at exit 64 and, on the positional and `--in X` shapes, echoes the value
  (`error: unexpected argument 'ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw' found`, RED row 2 below);
  `me bundle` reaches its own reader and echoes at exit 32. RED row 1: 180 of 180 rows are not guard refusals,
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

    ### FIX_me_argv_guard_bip93, me (1 wording, MBG-W1; one line; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W1** (me pre-parser argv guard, ms1-shaped token `classify` does not forbid; source: coordinator agent-reports/architect-secret-rest-1208.md Q6; status: DECIDED by the architect, 2026-12-08): > "me: argument <i> on ARGV (arguments count from 0, and 0 is `me` itself) is SECRET key material -- an ms1 string (a codex32 secret or share, or a damaged copy of one). A secret, or enough of its shares, can spend everything derived from it, forever."

### 4.2 Manual lockstep

- me has no `docs/manual`; the guard text appears only in `design/` notes and `demo/sh2/CLI_SPINE.md:218-219`
  (an `ms` example, not `me`). No me doc edit.
- Toolkit manual (tk origin/master `842e7fb3`) `docs/manual/src/40-cli-reference/48-me.md:43` already says "a
  secret or bearer record on the command line (a BIP-39 phrase, an `ms1`, ...) is refused **before** the parser
  runs ... (exit 8)". DECIDED: no tk edit (reason: the row over-promised before this fix and becomes true with it;
  it quotes no refusal text). No `mr`/`md` text changes, so the RULES lockstep does not apply.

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
162 `rc Some(64)`, 18 `rc Some(32)` (the `bundle` rows). Excerpt:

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
- Order: RED commit = the two tests (both fail as in §5.1). GREEN commit = §2 code, §2.3 comment, §3 spec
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

    - [me-argv-guard-misses-bip93-v1] status=closed@<GREEN sha> grade=I kind=secret owner=me-bip93-guard filed=2026-12-02 src=coordinator/agent-reports/architect-secret-rest-1208.md repo=mnemonic-engrave :: me's pre-parser argv guard now refuses every ms1-shaped token (ms1 then bech32 characters, 48 or more, after trim and lowercase) at exit 8 before clap can echo it: BIP-93 secrets and shares outside the ms1 profile, split shares and damaged cards (2026-12-08: architect-secret-rest-1208 Q6).
